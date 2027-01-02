//! The use cases, with a store in memory (`fakes.rs`). The rules have their tests beside
//! them, the real store and the real idp theirs in `crates/server`.

mod fakes;

use std::sync::Arc;
use std::sync::atomic::Ordering;

use super::*;
use crate::kernel::{Actor, Duration, Kind, Time, Uuid};
pub(super) use fakes::account;
use fakes::*;

fn kind<T>(r: crate::kernel::Result<T>) -> Option<Kind> {
    r.err().and_then(|e| e.kind())
}

fn typing(email: &str, password: &str) -> Typing {
    Typing {
        email: email.into(),
        password: password.into(),
        client: "net".into(),
        ..Typing::default()
    }
}

/// What a session is told whose owner idp has something to say about.
#[test]
fn how_a_session_stands() {
    for (is, want) in [
        (Is::Goes, None),
        (Is::Rests, Some(Kind::Unavailable)),
        (Is::Over, Some(Kind::Unauthenticated)),
        (Is::Closed, Some(Kind::Forbidden)),
    ] {
        let standing = Standing {
            is,
            sensitive: false,
        };
        assert_eq!(kind(standing.goes_on("id.test")), want, "{is:?}");
    }
}

/// While idp is silent nobody manages anything, admins least of all by mistake.
#[test]
fn who_manages() {
    for (admin, silent, want) in [
        (true, "", None),
        (true, "id.test", Some(Kind::Unavailable)),
        (false, "id.test", Some(Kind::Forbidden)),
        (false, "", Some(Kind::Forbidden)),
    ] {
        let c = Caller {
            account: Account {
                admin,
                ..account("a@example.test")
            },
            token: String::new(),
            silent: silent.into(),
            since: Time::UNIX_EPOCH,
            sid: String::new(),
            at: Subject::default(),
            idp: String::new(),
            connected: false,
        };
        assert_eq!(kind(c.actor().manages()), want, "{admin} {silent:?}");
    }
}

/// Whom idp asks for is who is linked with that very idp.
#[tokio::test]
async fn whom_idp_asks_for() {
    let t = Town::new().await;
    let ada = Account {
        admin: true,
        idp: subject("ada"),
        ..account("ada@example.test")
    };
    for (what, ended, issuer, sub, want) in [
        ("ada", false, ISSUER, "ada", None),
        ("a stranger", false, ISSUER, "eve", Some(Kind::NotFound)),
        (
            "another idp",
            false,
            "https://other.example.org",
            "ada",
            Some(Kind::NotFound),
        ),
        ("ended", true, ISSUER, "ada", Some(Kind::NotFound)),
        ("not connected", false, "", "ada", Some(Kind::Unavailable)),
    ] {
        t.store.rows().accounts = vec![Account {
            ends_at: ended.then(|| t.now()),
            ..ada.clone()
        }];
        t.line.set(|l| l.issuer = issuer.into());
        match t.s.asked_for(sub).await {
            Ok(who) => assert!(want.is_none() && who.admin && who.id == ada.id, "{what}"),
            Err(e) => assert_eq!(e.kind(), want, "{what}"),
        }
    }
}

/// Who is shut out hears of nothing any more.
#[tokio::test]
async fn whose_account_is_open() {
    let t = Town::new().await;
    let ada = Account {
        idp: subject("ada"),
        ..account("ada@example.test")
    };
    let (now, later) = (t.now(), t.now() + Duration::HOUR);
    for (what, a, is, want) in [
        ("like any", ada.clone(), Is::Goes, true),
        ("idp is away", ada.clone(), Is::Rests, true),
        ("closed at idp", ada.clone(), Is::Closed, false),
        (
            "closed, but not connected",
            account("ada@example.test"),
            Is::Closed,
            true,
        ),
        (
            "ends later",
            Account {
                ends_at: Some(later),
                ..ada.clone()
            },
            Is::Goes,
            true,
        ),
        (
            "ended",
            Account {
                ends_at: Some(now),
                ..ada.clone()
            },
            Is::Goes,
            false,
        ),
        (
            "waits to be deleted",
            Account {
                held_at: Some(now),
                ..ada.clone()
            },
            Is::Goes,
            false,
        ),
    ] {
        t.line.set(|l| l.is = is);
        t.store.rows().accounts = vec![a];
        assert_eq!(t.s.is_open(ada.id).await.unwrap(), want, "{what}");
    }
    assert!(!t.s.is_open(Uuid::from_u128(7)).await.unwrap(), "deleted");
}

/// Typing a password: what it opens, and that ten wrong ones shut the door for a while.
#[tokio::test]
async fn signing_in_with_a_password() {
    let t = Town::new().await;
    let (ada, password) =
        t.s.create("Ada@example.test", " Ada ", true, "")
            .await
            .unwrap();
    assert_eq!(
        (ada.email.as_str(), ada.name.as_str()),
        ("ada@example.test", "Ada")
    );
    let end =
        t.s.sign_in(&typing(" ADA@example.test ", &password), "/learn")
            .await
            .unwrap();
    assert_eq!(end.arrival.next, "/learn");
    let c = t.s.authenticate(&end.arrival.session).await.unwrap();
    assert!(c.account == ada && c.silent.is_empty() && c.actor().admin);
    assert_eq!(t.line.seen().typed, 0, "idp hears nothing of it");

    t.s.sign_out(&end.arrival.session).await.unwrap();
    let out = t.s.authenticate(&end.arrival.session).await;
    assert_eq!(kind(out), Some(Kind::Unauthenticated));

    for _ in 0..10 {
        let wrong = t.s.sign_in(&typing("ada@example.test", "wrong"), "").await;
        assert_eq!(
            wrong.unwrap_err().to_string(),
            "e-mail or password is wrong"
        );
    }
    let right = typing("ada@example.test", &password);
    assert_eq!(
        kind(t.s.sign_in(&right, "").await),
        Some(Kind::Exhausted),
        "also with the right one"
    );
    t.later(Duration::minutes(15));
    assert!(t.s.sign_in(&right, "").await.is_ok());
}

/// An address that nobody has here is asked for at idp, and what it says is put in words.
#[tokio::test]
async fn signing_in_with_a_password_from_idp() {
    let t = Town::new().await;
    let bob = typing("bob@example.test", "secret");
    for (says, want, words) in [
        (Problem::Wrong, Kind::Unauthenticated, "is wrong"),
        (Problem::NotAllowed, Kind::Unauthenticated, "is wrong"),
        (
            Problem::Offline,
            Kind::Unauthenticated,
            "or idp keeps this account",
        ),
        (Problem::SlowDown, Kind::Exhausted, "or sign in with idp"),
        (
            Problem::Unconfirmed,
            Kind::Unavailable,
            "idp has not confirmed",
        ),
    ] {
        t.line.set(|l| l.problem = Some(says));
        let e = t.s.sign_in(&bob, "").await.unwrap_err();
        assert!(e.is(want) && e.to_string().contains(words), "{says:?}: {e}");
    }
    t.line.set(|l| l.problem = None);

    // Nobody here knows them: the page asks.
    let end = t.s.sign_in(&bob, "/learn").await.unwrap();
    assert!(end.arrival.session.is_empty() && !end.arrival.newcomer.is_empty());
    let (who, opening) = t.s.newcomer(&end.arrival.newcomer).await.unwrap();
    assert_eq!((who.name.as_str(), opening), ("Bob", Opening::Closed));
    t.line.set(|l| l.elsewhere = true);
    let end = t.s.sign_in(&bob, "/learn").await.unwrap();
    assert_eq!(end.address, "https://id.example.org/go");
    assert!(!end.away.is_empty() && end.arrival.session.is_empty());
}

/// A registration, twice, and a new password with the link of a mail.
#[tokio::test]
async fn registering_by_mail() {
    let mut t = Town::new().await;
    let closed =
        t.s.register("Eve", "eve@example.test", PASSWORD, "net")
            .await;
    assert_eq!(closed.unwrap_err().cause(), Some(&Why::Closed));
    t.s.options.registration = true;
    t.s.register("Eve", "Eve@example.test", PASSWORD, "net")
        .await
        .unwrap();
    let l = t.mail.last();
    assert_eq!(
        (l.says, l.to.as_str()),
        (Says::ConfirmAddress, "eve@example.test")
    );
    let token = l
        .link
        .strip_prefix("https://katalab.test/confirm#")
        .unwrap();
    let (eve, session) = t.s.confirm(token).await.unwrap();
    assert_eq!(t.s.authenticate(&session).await.unwrap().account, eve);
    assert_eq!(kind(t.s.confirm(token).await), Some(Kind::NotFound));
    assert_eq!(t.news.whats(), [What::Opened]);

    t.s.register("Eve", "eve@example.test", PASSWORD, "net")
        .await
        .unwrap();
    assert_eq!(t.mail.last().says, Says::AccountExists);

    t.s.forgot_password("eve@example.test", "net")
        .await
        .unwrap();
    let l = t.mail.last();
    assert_eq!(l.says, Says::ChoosePassword);
    let token = l
        .link
        .strip_prefix("https://katalab.test/password#")
        .unwrap();
    assert_eq!(
        kind(t.s.reset_password(token, "short").await),
        Some(Kind::Invalid),
        "and the link is not used up"
    );
    t.s.reset_password(token, "another long password")
        .await
        .unwrap();
    assert_eq!(
        kind(t.s.authenticate(&session).await),
        Some(Kind::Unauthenticated),
        "every session ends"
    );
    let many = t.s.forgot_password("eve@example.test", "net").await;
    assert_eq!(many.unwrap_err().cause(), Some(&Why::ManyMails));

    t.mail.down.store(true, Ordering::Relaxed);
    let down = t.s.forgot_password("nobody@example.test", "net").await;
    let down = down.unwrap_err();
    assert!(down.is(Kind::Unavailable) && matches!(down.cause(), Some(Why::MailFailed(_))));
}

/// Google speaks for some addresses; for the others a code does.
#[tokio::test]
async fn signing_in_with_google() {
    let mut t = Town::new().await;
    t.s.options.registration = true;
    let at = Attempt::default();
    let (ada, _) = t.s.create("ada@gmail.com", "Ada", false, "").await.unwrap();
    let (session, proof) =
        t.s.finish_google(&at, "", "ada@gmail.com", "net")
            .await
            .unwrap();
    assert!(proof.is_empty());
    let c = t.s.authenticate(&session).await.unwrap();
    assert!(c.account.id == ada.id && !c.account.google_sub.is_empty());
    let l = t.mail.last();
    assert_eq!(l.says, Says::GoogleConnected);

    let (session, proof) =
        t.s.finish_google(&at, "", "bob@example.test", "net")
            .await
            .unwrap();
    assert!(session.is_empty() && !proof.is_empty());
    let code = t.mail.last().code;
    assert_eq!(code, "ABCDE-FGH23");
    assert_eq!(
        kind(t.s.confirm_google("other", &code).await),
        Some(Kind::Invalid),
        "the browser that began has to do it"
    );
    let typed = format!(" {} ", code.to_lowercase().replace('-', " "));
    let (bob, _) = t.s.confirm_google(&proof, &typed).await.unwrap();
    assert_eq!(bob.email, "bob@example.test");

    let (_, undo) = l.link.split_once('#').unwrap();
    t.s.disconnect_google(undo).await.unwrap();
    assert_eq!(
        kind(t.s.disconnect_google(undo).await),
        Some(Kind::NotFound)
    );
    assert_eq!(
        t.news.whats(),
        [What::Connected, What::Opened, What::Disconnected]
    );
}

/// Somebody comes from idp, opens an account, and idp ends their session.
#[tokio::test]
async fn coming_from_idp() {
    let mut t = Town::new().await;
    t.s.options.registration = true;
    let (address, token) = t.s.begin_way(true, "/learn", "net").await.unwrap();
    assert_eq!(address, "https://id.example.org/go");
    let (end, ended) = t.s.arrive(&token, "", "bob").await;
    ended.unwrap();
    assert!(end.problem.is_none() && end.next == "/learn" && end.wish == Some(Wish::SignUp));
    let bob = end.account.unwrap();
    assert_eq!((&bob.idp, &bob.kept_by), (&subject("bob"), &ISSUER.into()));
    assert_eq!(
        t.line.seen().forgotten,
        [""; 0],
        "its session hangs on idp's"
    );

    let (again, _) = t.s.arrive(&token, "", "bob").await;
    assert_eq!(again.problem, Some(Problem::Interrupted), "good for once");

    // What they are called there counts here from the next request.
    t.line
        .set(|l| l.shown = Some(("robert@example.test".into(), "Robert".into())));
    let c = t.s.authenticate(&end.session).await.unwrap();
    assert_eq!(c.account.email, "robert@example.test");

    t.line.set(|l| l.is = Is::Rests);
    let rests = t.s.authenticate(&end.session).await;
    assert_eq!(kind(rests), Some(Kind::Unavailable));
    assert!(t.s.ends(&c).await.is(Kind::Unavailable));
    t.line.set(|l| l.is = Is::Over);
    assert_eq!(
        kind(t.s.authenticate(&end.session).await),
        Some(Kind::Unauthenticated)
    );
    assert!(t.store.rows().sessions.is_empty());
}

/// Who needs nobody's word is never told that it ends.
#[tokio::test]
async fn what_hangs_on_nothing_does_not_end() {
    let t = Town::new().await;
    let c = t.member("ada@example.test").await;
    let waited = tokio::time::timeout(std::time::Duration::from_millis(20), t.s.ends(&c));
    assert!(waited.await.is_err());
}

/// A link that somebody else sent leads nowhere, and idp's session does not go on for it.
#[tokio::test]
async fn coming_back_in_another_browser() {
    let t = Town::new().await;
    let (ada, eve) = (
        t.member("ada@example.test").await,
        t.member("eve@example.test").await,
    );
    let (_, token) = t.s.begin_link(&eve, PASSWORD, "net").await.unwrap();
    let (end, ended) = t.s.arrive(&token, &ada.token, "ada").await;
    ended.unwrap();
    assert_eq!(end.problem, Some(Problem::SignedOut));
    assert_eq!(t.line.seen().forgotten, ["sid-ada"]);

    let wrong = t.s.begin_link(&eve, "wrong", "net").await;
    assert_eq!(kind(wrong), Some(Kind::Invalid));
    let (_, token) = t.s.begin_link(&eve, PASSWORD, "net").await.unwrap();
    let (end, _) = t.s.arrive(&token, &eve.token, "eve").await;
    assert!(end.problem.is_none() && end.session.is_empty());
    assert_eq!(t.news.whats(), [What::Connected]);
    let eve = t.s.authenticate(&eve.token).await.unwrap();
    assert_eq!(eve.account.idp, subject("eve"));

    t.s.disconnect_idp(&eve).await.unwrap();
    assert!(t.store.rows().accounts.iter().all(|a| a.idp.is_nobody()));
}

/// An error on the way back leaves what the page needs to show it.
#[tokio::test]
async fn an_arrival_that_fails() {
    let t = Town::new().await;
    let (_, token) = t.s.begin_way(true, "/learn", "net").await.unwrap();
    let (end, ended) = t.s.arrive(&token, "", "fault").await;
    assert!(ended.unwrap_err().kind().is_none());
    assert_eq!((end.wish, end.next), (Some(Wish::SignUp), "/learn".into()));
}

/// There and back again: one way in at any time, and never two.
#[tokio::test]
async fn an_account_moves() {
    let t = Town::new().await;
    let ada = t.member("ada@example.test").await;
    let (_, token) = t.s.begin_move(&ada, PASSWORD, "net").await.unwrap();
    let (end, ended) = t.s.arrive(&token, &ada.token, "ada yes").await;
    ended.unwrap();
    assert_eq!(
        (end.problem, end.next),
        (None, "/account?done=moved".into())
    );
    let ada = t.s.authenticate(&ada.token).await.unwrap();
    assert!(ada.account.kept_by == ISSUER && ada.account.password_hash.is_empty());
    assert_eq!(
        t.s.change_password(&ada, "a", "b", "", "").await.unwrap(),
        "https://id.example.org/password"
    );

    let (_, token) = t.s.begin_take_back(&ada, "net").await.unwrap();
    let (end, _) = t.s.arrive(&token, &ada.token, "ada yes").await;
    let back = end.take_back;
    assert_eq!(
        t.s.taking_back(&ada, &back).await.unwrap(),
        "ada@example.test"
    );
    assert_eq!(
        kind(t.s.take_back(&ada, &back, "short").await),
        Some(Kind::Invalid)
    );
    t.s.take_back(&ada, &back, PASSWORD).await.unwrap();
    assert_eq!(
        kind(t.s.taking_back(&ada, &back).await),
        Some(Kind::NotFound)
    );
    let ada = t.s.authenticate(&ada.token).await.unwrap();
    assert!(ada.account.kept_by.is_empty() && ada.sid.is_empty());
    assert_eq!(t.news.whats(), [What::PasswordSet]);
}

/// Without idp: everybody gets a password, except who shares an address with somebody.
#[tokio::test]
async fn taking_all_back() {
    let t = Town::new().await;
    t.member("ada@example.test").await;
    for (name, email) in [("bob", "bob@example.test"), ("eve", "ada@example.test")] {
        t.store.rows().accounts.push(Account {
            id: (t.s.new_id)(),
            idp: subject(name),
            kept_by: ISSUER.into(),
            ..account(email)
        });
    }
    let (done, ended) = t.s.take_all_back().await;
    ended.unwrap();
    let done: Vec<_> = done
        .iter()
        .map(|a| (a.email.as_str(), a.password.is_empty()))
        .collect();
    assert_eq!(
        done,
        [("bob@example.test", false), ("ada@example.test", true)]
    );
}

/// A mistake at idp does not empty KataLab: from the sixth of a day on an admin says yes.
#[tokio::test]
async fn many_are_gone_at_idp() {
    let t = Town::new().await;
    let names = ["a", "b", "c", "d", "e", "f", "g"];
    for name in names {
        t.store.rows().accounts.push(Account {
            id: (t.s.new_id)(),
            idp: subject(name),
            kept_by: ISSUER.into(),
            ..account(&format!("{name}@example.test"))
        });
    }
    for (i, name) in names.iter().enumerate() {
        let gone = t.s.gone(&subject(name)).await;
        let want = (i >= GONE_A_DAY).then_some(Kind::Precondition);
        assert_eq!(kind(gone), want, "{name}");
    }
    assert_eq!(t.news.whats(), [What::Held], "told once");
    assert!(t.s.gone(&subject("a")).await.is_ok(), "told again by idp");
    let held: Vec<Uuid> = t.store.rows().accounts.iter().map(|a| a.id).collect();
    assert_eq!(held.len(), 2);
    let admin = Actor {
        admin: true,
        ..Actor::default()
    };
    assert_eq!(
        kind(t.s.let_go(&Actor::default(), &held).await),
        Some(Kind::Forbidden)
    );
    t.s.let_go(&admin, &held).await.unwrap();
    assert!(t.store.rows().accounts.is_empty());
}

/// The last admin stays.
#[tokio::test]
async fn deleting_an_account() {
    let t = Town::new().await;
    let ada = t.member("ada@example.test").await;
    t.store.rows().accounts[0].admin = true;
    let ada = t.s.authenticate(&ada.token).await.unwrap();
    for (email, password, want) in [
        ("eve@example.test", PASSWORD, Kind::Invalid),
        ("ada@example.test", "wrong", Kind::Invalid),
        ("ada@example.test", PASSWORD, Kind::Precondition),
    ] {
        let no = t.s.delete(&ada, email, password, "net").await;
        assert_eq!(kind(no), Some(want), "{email}");
    }
    t.s.create("eve@example.test", "Eve", true, "")
        .await
        .unwrap();
    t.s.delete(&ada, " Ada@example.test", PASSWORD, "net")
        .await
        .unwrap();
    assert_eq!(t.store.rows().accounts.len(), 1);
}

/// A session that somebody else got hold of is no place to guess the password: wrong ones
/// count wherever it is asked, all together, and only for whoever is at the same address.
#[tokio::test]
async fn guessing_with_a_session() {
    let t = Town::new().await;
    let ada = t.member("ada@example.test").await;
    for _ in 0..5 {
        let no =
            t.s.change_password(&ada, "wrong", PASSWORD, "net", "")
                .await;
        assert_eq!(kind(no), Some(Kind::Invalid));
        let no = t.s.delete(&ada, "ada@example.test", "wrong", "net").await;
        assert_eq!(kind(no), Some(Kind::Invalid));
    }
    let next = "another password";
    for client in ["net", "elsewhere"] {
        let want = (client == "net").then_some(Kind::Exhausted);
        let no = t.s.change_password(&ada, PASSWORD, next, client, "").await;
        assert_eq!(kind(no), want, "changing it from {client}");
    }
    let gone = t.s.delete(&ada, "ada@example.test", next, "net").await;
    assert_eq!(kind(gone), Some(Kind::Exhausted), "deleting the account");
    let no = t.s.sign_in(&typing("ada@example.test", next), "").await;
    assert_eq!(kind(no), Some(Kind::Exhausted), "signing in");
    let owner = Typing {
        client: "home".into(),
        ..typing("ada@example.test", next)
    };
    assert!(t.s.sign_in(&owner, "").await.is_ok(), "the owner at home");
    let ada = t.s.authenticate(&ada.token).await.unwrap();
    t.s.delete(&ada, "ada@example.test", next, "home")
        .await
        .unwrap();
}

/// Many at the same moment are no way round the limit, and a wrong address is no faster way
/// to an answer than a wrong password.
#[tokio::test]
async fn guessing_all_at_once() {
    let t = Arc::new(Town::new().await);
    t.member("ada@example.test").await;
    t.line.set(|l| l.problem = Some(Problem::NotAllowed));
    for email in ["ada@example.test", "nobody@example.test"] {
        let before = t.checks.load(Ordering::Relaxed);
        // They take turns: all have begun before the first one is through.
        let mut all = tokio::task::JoinSet::new();
        for _ in 0..30 {
            let t = t.clone();
            all.spawn(async move { kind(t.s.sign_in(&typing(email, "wrong"), "").await) });
        }
        let ends = all.join_all().await;
        let refused = ends.iter().filter(|k| **k == Some(Kind::Exhausted));
        assert_eq!(refused.count(), 20, "{email}");
        let checked = t.checks.load(Ordering::Relaxed) - before;
        assert_eq!(checked, 10, "{email}: each of the others was checked");
    }
}

/// What idp could not decide is no wrong password.
#[tokio::test]
async fn an_idp_that_is_away_shuts_nobody_out() {
    let t = Town::new().await;
    let typed = typing("eve@example.test", "right");
    for problem in [Problem::Offline, Problem::SlowDown, Problem::Interrupted] {
        t.line.set(|l| l.problem = Some(problem));
        for _ in 0..10 {
            assert!(t.s.sign_in(&typed, "").await.is_err());
        }
    }
    t.line.set(|l| l.problem = Some(Problem::Wrong));
    for _ in 0..10 {
        let no = t.s.sign_in(&typed, "").await;
        assert_eq!(kind(no), Some(Kind::Unauthenticated));
    }
    t.line.set(|l| l.problem = None);
    assert_eq!(kind(t.s.sign_in(&typed, "").await), Some(Kind::Exhausted));
}

/// Two sign-ins with the same Google account at the same moment want to connect it with two
/// accounts: the second one is told so.
#[tokio::test]
async fn a_google_account_that_is_taken() {
    let t = Town::new().await;
    for email in ["ada@gmail.com", "eve@gmail.com"] {
        t.member(email).await;
    }
    let (_, proof) = t.s.begin_google().await.unwrap();
    t.store.rows().google_is_taken = true;
    let back = t.s.finish_google(&proof, "", "ada@gmail.com", "net");
    let no = back.await.unwrap_err();
    assert_eq!(no.cause::<Why>(), Some(&Why::GoogleTaken), "{no}");
}

#[tokio::test]
async fn guests_are_remembered() {
    let mut t = Town::new().await;
    assert_eq!(kind(t.s.guest("").await), Some(Kind::Unauthenticated));
    t.s.options.guests = true;
    let nobody = t.s.guest("unknown").await.unwrap();
    assert!(nobody.guest && nobody.id.is_nil());
    let (guest, token) = t.s.welcome("net").await.unwrap();
    assert_eq!(t.s.guest(&token).await.unwrap(), guest);
    for _ in 1..100 {
        t.s.welcome("net").await.unwrap();
    }
    assert_eq!(kind(t.s.welcome("net").await), Some(Kind::Exhausted));
    assert!(t.s.welcome("another net").await.is_ok());
    t.later(GUEST_LENGTH + Duration::SECOND);
    assert!(t.s.guest(&token).await.unwrap().id.is_nil());
}
