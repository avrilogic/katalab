use idp_kit::KeyStore as _;
use katalab_core::account::Store as _;
use katalab_core::kernel::Duration;

use super::*;
use crate::db::testdb;
use crate::seal::Sealer;

const ISSUER: &str = "https://id.test";
const MINUTE: Duration = Duration::MINUTE;
const HOUR: Duration = Duration::HOUR;

fn now() -> Time {
    Time::from_unix_timestamp(1_767_323_045).unwrap()
}

fn account(email: &str, name: &str) -> Account {
    Account {
        id: Uuid::now_v7(),
        email: email.into(),
        name: name.into(),
        password_hash: "h".into(),
        google_sub: String::new(),
        idp: Subject::default(),
        kept_by: String::new(),
        admin: false,
        created_at: now(),
        ends_at: None,
        held_at: None,
    }
}

fn session(a: &Account, token: &str, sid: &str) -> Session {
    Session {
        token_hash: token.into(),
        account_id: a.id,
        created_at: now(),
        expires_at: now() + HOUR,
        sid: sid.into(),
    }
}

fn subject(sub: &str) -> Subject {
    Subject {
        issuer: ISSUER.into(),
        sub: sub.into(),
    }
}

/// A link without an account that is good for an hour.
fn link(purpose: Purpose, email: &str) -> Link {
    Link {
        token_hash: b"code".into(),
        purpose,
        email: email.into(),
        account: None,
        name: "A".into(),
        password_hash: String::new(),
        google_sub: String::new(),
        idp: Subject::default(),
        expires_at: now() + HOUR,
    }
}

async fn add(s: &Store, email: &str) -> Account {
    let a = account(email, "A");
    s.insert(&a).await.unwrap();
    a
}

/// The kind of the refusal; none: it went well.
fn refused<T>(done: Result<T>) -> Option<Kind> {
    match done {
        Ok(_) => None,
        Err(e) => Some(e.kind().unwrap_or_else(|| panic!("{e}"))),
    }
}

async fn signed_in(s: &Store, token: &str, at: Time) -> bool {
    refused(s.by_session(token.as_bytes(), at).await).is_none()
}

#[tokio::test]
async fn accounts_and_sessions() {
    testdb::with(async |pool| {
        let s = Store(pool);
        let a = add(&s, "a@example.test").await;
        let twin = account("a@example.test", "A");
        let twice = s.insert(&twin).await.unwrap_err();
        assert!(twice.is(Kind::Exists));
        assert_eq!(
            twice.to_string(),
            "there is already an account for a@example.test"
        );
        assert!(s.by_email("b@example.test").await.unwrap().is_empty());

        for token in ["one", "two"] {
            s.start_session(&session(&a, token, "")).await.unwrap();
        }
        // A session counts until it expires.
        let visit = s.by_session(b"one", now()).await.unwrap();
        assert_eq!(visit.account, a);
        assert!(!signed_in(&s, "one", now() + HOUR).await);
        assert!(!signed_in(&s, "other", now()).await);
        // A new password ends the other sessions and keeps this one.
        let ended = s.set_password(a.id, "new", Some(b"two")).await.unwrap();
        assert_eq!(ended, [""]);
        assert!(!signed_in(&s, "one", now()).await && signed_in(&s, "two", now()).await);
        let got = s.by_email(&a.email).await.unwrap();
        assert!(got.len() == 1 && got[0].password_hash == "new", "{got:?}");
        s.end_session(b"two").await.unwrap();
        assert!(!signed_in(&s, "two", now()).await);
    })
    .await;
}

#[tokio::test]
async fn google() {
    testdb::with(async |pool| {
        let s = Store(pool);
        let a = account("a@example.test", "A");
        let mut other = account("b@example.test", "B");
        other.password_hash = String::new();
        other.google_sub = "sub-b".into();
        for v in [&a, &other] {
            s.insert(v).await.unwrap();
            s.start_session(&session(v, &v.name, "")).await.unwrap();
        }
        s.link_google(a.id, "sub-a").await.unwrap();
        assert_eq!(s.by_google("sub-a").await.unwrap().id, a.id);
        s.unlink_google(a.id).await.unwrap();
        assert_eq!(refused(s.by_google("sub-a").await), Some(Kind::NotFound));
        assert!(!signed_in(&s, "A", now()).await, "its sessions must end");
        let theirs = s.by_session(b"B", now()).await.unwrap();
        assert_eq!(theirs.account.google_sub, "sub-b");

        let code = Link {
            google_sub: "sub-a".into(),
            ..link(Purpose::ProvingGoogle, &a.email)
        };
        s.put_link(&code, now()).await.unwrap();
        for (purpose, at, why) in [
            (Purpose::UndoingGoogle, now(), "for another purpose"),
            (code.purpose, code.expires_at, "too late"),
        ] {
            let took = s.take_link(&code.token_hash, purpose, at).await;
            assert_eq!(refused(took), Some(Kind::NotFound), "{why}");
        }
        let took = s.take_link(&code.token_hash, code.purpose, now()).await;
        assert_eq!(took.unwrap(), code);
        let twice = s.take_link(&code.token_hash, code.purpose, now()).await;
        assert_eq!(refused(twice), Some(Kind::NotFound));
    })
    .await;
}

#[tokio::test]
async fn idp() {
    testdb::with(async |pool| {
        let s = Store(pool);
        let (a, b) = (
            account("a@example.test", "A"),
            account("b@example.test", "B"),
        );
        for v in [&a, &b] {
            s.insert(v).await.unwrap();
            for browser in ["1", "2"] {
                let token = format!("{}{browser}", v.name);
                s.start_session(&session(v, &token, "")).await.unwrap();
            }
        }
        let who = subject("s");
        s.link_idp(a.id, &who, None).await.unwrap();
        let got = s.by_idp(&who).await.unwrap();
        assert!(got.id == a.id && got.idp == who, "{got:?}");
        // The same name at another provider is somebody else.
        let elsewhere = Subject {
            issuer: "https://other.test".into(),
            sub: "s".into(),
        };
        assert_eq!(refused(s.by_idp(&elsewhere).await), Some(Kind::NotFound));
        // One person at the provider opens one account.
        let second = s.link_idp(b.id, &who, None).await;
        assert_eq!(refused(second), Some(Kind::Exists));
        s.unlink_idp(a.id, b"A1").await.unwrap();
        assert_eq!(refused(s.by_idp(&who).await), Some(Kind::NotFound));
        for (token, want) in [("A1", true), ("A2", false), ("B1", true), ("B2", true)] {
            assert_eq!(signed_in(&s, token, now()).await, want, "session {token}");
        }

        let code = Link {
            idp: who,
            ..link(Purpose::ProvingIdp, &a.email)
        };
        s.put_link(&code, now()).await.unwrap();
        let took = s.take_link(&code.token_hash, code.purpose, now()).await;
        assert_eq!(took.unwrap(), code);
    })
    .await;
}

/// An account moves to idp and back, all or nothing.
#[tokio::test]
async fn moves_there_and_back() {
    testdb::with(async |pool| {
        let s = Store(pool);
        let a = add(&s, "a@example.test").await;
        let b = add(&s, "b@example.test").await;
        for (token, sid) in [("this", ""), ("other", "sid-other")] {
            s.start_session(&session(&a, token, sid)).await.unwrap();
        }
        // At idp somebody can have the address of another account here.
        let who = Person {
            subject: subject("s"),
            email: b.email.clone(),
            name: "There".into(),
            sid: "sid-new".into(),
            agreed: None,
        };
        let ended = s.hand_over(a.id, &who, b"this").await.unwrap();
        assert_eq!(ended, ["sid-other"]);
        let moved = s.by_session(b"this", now()).await.unwrap();
        assert_eq!(moved.sid, "sid-new");
        let there = Account {
            email: b.email.clone(),
            name: "There".into(),
            password_hash: String::new(),
            idp: who.subject.clone(),
            kept_by: ISSUER.into(),
            ..a.clone()
        };
        assert_eq!(moved.account, there);
        assert!(!signed_in(&s, "other", now()).await);
        let twice = s.hand_over(a.id, &who, b"this").await;
        assert_eq!(refused(twice), Some(Kind::Conflict));
        // One person there keeps one account.
        let second = s.hand_over(b.id, &who, &[]).await;
        assert_eq!(refused(second), Some(Kind::Exists));
        assert_eq!(s.by_email(&b.email).await.unwrap().len(), 2);
        let linked = s.linked_with(ISSUER).await.unwrap();
        assert!(linked.len() == 1 && linked[0].id == a.id, "{linked:?}");
        assert_eq!(s.count_kept_here().await.unwrap(), 1);

        // Here one address is one account.
        let taken = s.take_back(&there, "new", Some(b"this")).await;
        let taken = taken.unwrap_err();
        assert!(taken.is(Kind::Exists));
        assert_eq!(
            taken.to_string(),
            "another account here has the address b@example.test; change yours there first"
        );
        let called = Account {
            email: "c@example.test".into(),
            ..there
        };
        s.call_as(&called).await.unwrap();
        let third = session(&a, "third", "sid-third");
        s.start_session(&third).await.unwrap();
        let ended = s.take_back(&called, "new", Some(b"this")).await;
        assert_eq!(ended.unwrap(), ["sid-third"]);
        let back = s.by_session(b"this", now()).await.unwrap();
        assert_eq!(back.sid, "");
        let here = Account {
            password_hash: "new".into(),
            idp: Subject::default(),
            kept_by: String::new(),
            ..called.clone()
        };
        assert_eq!(back.account, here);
        let twice = s.take_back(&called, "again", None).await;
        assert_eq!(refused(twice), Some(Kind::Conflict));
    })
    .await;
}

#[tokio::test]
async fn joins_and_ends() {
    testdb::with(async |pool| {
        let s = Store(pool);
        let here = add(&s, "a@example.test").await;
        let kept = Account {
            password_hash: String::new(),
            kept_by: ISSUER.into(),
            idp: subject("s"),
            ..account(&here.email, "B")
        };
        s.join(&kept, &session(&kept, "kept", "sid")).await.unwrap();
        let v = s.by_session(b"kept", now()).await.unwrap();
        let want = Visit {
            account: kept.clone(),
            sid: "sid".into(),
            since: now(),
        };
        assert_eq!(v, want);
        // One person at idp has one account.
        let twin = Account {
            id: Uuid::now_v7(),
            ..kept.clone()
        };
        let twice = s.join(&twin, &session(&twin, "twin", "")).await;
        assert_eq!(refused(twice), Some(Kind::Exists));
        let second = s.link_idp(kept.id, &subject("x"), None).await;
        assert_eq!(refused(second), Some(Kind::Exists), "a second connection");
        let linked = session(&here, "linked", "sid-2");
        let done = s.link_idp(here.id, &subject("y"), Some(&linked)).await;
        done.unwrap();
        assert_eq!(s.delete(&here, None).await.unwrap(), ["sid-2"]);

        // An account that ends does not count as the last admin, and goes with the next
        // session of anybody.
        let ends = now() + MINUTE;
        let rescue = Account {
            admin: true,
            ends_at: Some(ends),
            ..account("r@example.test", "R")
        };
        s.insert(&rescue).await.unwrap();
        assert_eq!(s.other_admins(kept.id).await.unwrap(), 0);
        let later = Session {
            created_at: ends,
            expires_at: ends + HOUR,
            ..session(&kept, "later", "")
        };
        s.start_session(&later).await.unwrap();
        assert!(s.by_email(&rescue.email).await.unwrap().is_empty());
    })
    .await;
}

/// What is taken may be something else than the address, and the message says what.
#[tokio::test]
async fn what_is_taken() {
    testdb::with(async |pool| {
        let s = Store(pool);
        let first = Account {
            google_sub: "google-a".into(),
            idp: subject("a"),
            ..account("a@example.test", "A")
        };
        s.insert(&first).await.unwrap();
        let other = || account("b@example.test", "B");
        for (what, second) in [
            (
                "there is already an account for a@example.test",
                account("a@example.test", "B"),
            ),
            (
                "this Google account is connected with another account",
                Account {
                    google_sub: "google-a".into(),
                    ..other()
                },
            ),
            (
                "this account of the identity service is connected with another one here",
                Account {
                    idp: subject("a"),
                    ..other()
                },
            ),
        ] {
            let no = s.insert(&second).await.unwrap_err();
            assert!(no.is(Kind::Exists));
            assert_eq!(no.to_string(), what);
        }
        let b = add(&s, "b@example.test").await;
        let no = s.link_google(b.id, "google-a").await;
        assert_eq!(refused(no), Some(Kind::Exists));
    })
    .await;
}

/// Counting and forgetting are one step: whoever counts again must not find less than
/// whoever was interrupted.
#[tokio::test]
async fn departures_are_counted_in_one_step() {
    testdb::with(async |pool| {
        let s = Store(pool.clone());
        let a = add(&s, "a@example.test").await;
        s.delete(&a, Some(now())).await.unwrap();
        // The second half has to wait, and then its caller is gone.
        let mut busy = pool.begin().await.unwrap();
        let lock = sqlx::query("LOCK TABLE accounts IN ACCESS EXCLUSIVE MODE");
        lock.execute(&mut *busy).await.unwrap();
        let count = s.departures(now());
        let waits = tokio::time::timeout(std::time::Duration::from_millis(300), count);
        assert!(waits.await.is_err(), "it does not wait");
        busy.rollback().await.unwrap();
        let gone: i64 = sqlx::query_scalar("SELECT count(*) FROM accounts_gone")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(gone, 1, "half of it is done");
    })
    .await;
}

/// Who waits for the yes of an admin, and who is gone at idp.
#[tokio::test]
async fn departures() {
    testdb::with(async |pool| {
        let s = Store(pool);
        let (a, b) = (
            add(&s, "a@example.test").await,
            add(&s, "b@example.test").await,
        );
        s.link_idp(a.id, &subject("s"), None).await.unwrap();
        let hanging = session(&a, "hanging", "sid");
        s.start_session(&hanging).await.unwrap();
        s.start_session(&session(&a, "here", "")).await.unwrap();
        s.hold(a.id, now()).await.unwrap();
        s.hold(a.id, now() + HOUR).await.unwrap();
        assert_eq!(s.by_id(a.id).await.unwrap().held_at, Some(now()));
        s.delete(&b, Some(now())).await.unwrap();
        // It was gone already, so it does not count again.
        s.delete(&b, Some(now())).await.unwrap();
        let (gone, held) = (1, 1);
        let count = s.departures(now() - MINUTE).await.unwrap();
        assert_eq!(count, Departures { gone, held });

        s.separate(&subject("s")).await.unwrap();
        assert_eq!(s.by_id(a.id).await.unwrap(), a);
        assert!(!signed_in(&s, "hanging", now()).await && signed_in(&s, "here", now()).await);
        let twice = s.separate(&subject("s")).await;
        assert_eq!(refused(twice), Some(Kind::NotFound));
        let count = s.departures(now()).await.unwrap();
        assert_eq!(count, Departures::default());
    })
    .await;
}

#[tokio::test]
async fn ways() {
    testdb::with(async |pool| {
        let s = Store(pool);
        let a = add(&s, "a@example.test").await;
        let w = Way {
            token_hash: b"way".into(),
            wish: account::Wish::Move,
            account_id: Some(a.id),
            session_hash: Some(b"s".into()),
            next: "/account".into(),
            trip: r#"{"state": "x"}"#.into(),
            person: Some(Person {
                subject: subject("s"),
                email: "e".into(),
                name: "n".into(),
                sid: "sid".into(),
                agreed: None,
            }),
            expires_at: now() + MINUTE,
        };
        s.keep_way(&w, now()).await.unwrap();
        let late = s.way_by_token(&w.token_hash, w.expires_at).await;
        assert_eq!(refused(late), Some(Kind::NotFound));
        assert_eq!(s.way_by_token(&w.token_hash, now()).await.unwrap(), w);
        assert_eq!(s.take_way(&w.token_hash, now()).await.unwrap(), w);
        let twice = s.take_way(&w.token_hash, now()).await;
        assert_eq!(refused(twice), Some(Kind::NotFound));

        // One that asks nobody anything, and one of somebody who is gone.
        let bare = Way {
            token_hash: b"bare".into(),
            account_id: None,
            session_hash: None,
            person: None,
            ..w.clone()
        };
        s.keep_way(&bare, now()).await.unwrap();
        s.keep_way(&w, now()).await.unwrap();
        s.forget_ways_of(&subject("s")).await.unwrap();
        assert_eq!(s.way_by_token(b"bare", now()).await.unwrap(), bare);
        let gone = s.way_by_token(&w.token_hash, now()).await;
        assert_eq!(refused(gone), Some(Kind::NotFound));
    })
    .await;
}

#[tokio::test]
async fn guests() {
    testdb::with(async |pool| {
        let s = Store(pool);
        let (one, other) = (Uuid::now_v7(), Uuid::now_v7());
        let before = now() - HOUR;
        s.put_guest(one, b"one", now(), before).await.unwrap();
        let later = now() + MINUTE;
        assert_eq!(s.guest(b"one", later, before).await.unwrap(), one);
        // It was seen later than it came, and is forgotten after that.
        assert_eq!(s.guest(b"one", later, now()).await.unwrap(), one);
        s.put_guest(other, b"other", later, later).await.unwrap();
        let gone = s.guest(b"one", later, before).await;
        assert_eq!(refused(gone), Some(Kind::NotFound));
    })
    .await;
}

/// What idp-kit keeps is sealed, and whoever comes second does not write over it.
#[tokio::test]
async fn state_store() {
    testdb::with(async |pool| {
        let sealer = |secret| std::sync::Arc::new(Sealer::new(secret).unwrap());
        let sealed = sealer("0123456789abcdef0123456789abcdef");
        let s = StateStore::new(pool.clone(), sealed.clone(), "connection");
        assert_eq!(s.load().await.unwrap(), None);
        for (before, after, want) in [
            (None, "one", true),
            (None, "two", false),
            (Some("two"), "three", false),
            (Some("one"), "two", true),
        ] {
            let swapped = s.swap(before, after).await.unwrap();
            assert_eq!(swapped, want, "{before:?} {after}");
        }
        assert_eq!(s.load().await.unwrap().as_deref(), Some("two"));
        let value = sqlx::query_scalar("SELECT value FROM idp_state");
        let value: Vec<u8> = value.fetch_one(&pool).await.unwrap();
        assert!(!value.windows(3).any(|w| w == b"one" || w == b"two"));
        let watch = StateStore::new(pool.clone(), sealed, "watch");
        assert_eq!(watch.load().await.unwrap(), None, "the other text");
        // It must not look like no connection at all.
        let other = sealer("another key, another key, another");
        let other = StateStore::new(pool.clone(), other, "connection");
        let error = other.load().await.unwrap_err().to_string();
        assert_eq!(
            error,
            "idp_state \"connection\": a sealed key does not open; was KATALAB_SECRET_KEY changed?"
        );

        let a = add(&Store(pool.clone()), "a@example.test").await;
        let s = Store(pool.clone());
        for (token, sid) in [("hanging", "sid"), ("here", "")] {
            s.start_session(&session(&a, token, sid)).await.unwrap();
        }
        s.forget_idp().await.unwrap();
        assert!(!signed_in(&s, "hanging", now()).await && signed_in(&s, "here", now()).await);
        let connection = StateStore::new(pool, sealer("any"), "connection");
        assert_eq!(connection.load().await.unwrap(), None);
    })
    .await;
}
