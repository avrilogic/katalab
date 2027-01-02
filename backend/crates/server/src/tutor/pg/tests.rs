use std::sync::atomic::{AtomicUsize, Ordering};

use katalab_core::kernel::{Duration, fault};
use katalab_core::tutor::{KEEP, Parts, Store as _};
use time::{Date, Month};

use super::*;
use crate::db::testdb;

fn noon() -> Time {
    let day = Date::from_calendar_date(2026, Month::December, 14).unwrap();
    day.with_hms(12, 0, 0).unwrap().assume_utc()
}

async fn person(db: &PgPool, email: &str) -> Actor {
    let id = Uuid::now_v7();
    query(
        "INSERT INTO accounts (id, email, name, password_hash, is_admin, created_at) \
         VALUES ($1, $2, 'x', 'x', false, $3)",
    )
    .bind(id)
    .bind(email)
    .bind(noon())
    .execute(db)
    .await
    .unwrap();
    Actor {
        id,
        ..Actor::default()
    }
}

fn said(exercise: &str, text: &str, answer: bool, created_at: Time) -> Message {
    Message {
        id: Uuid::now_v7(),
        exercise_id: exercise.into(),
        text: text.into(),
        answer,
        incomplete: answer,
        reported: false,
        created_at,
        parts: Parts::default(),
    }
}

fn used(cost: i64) -> Usage {
    Usage {
        id: Uuid::now_v7(),
        function: "f".into(),
        model: "m".into(),
        cost,
        ..Usage::at(noon())
    }
}

fn limits(review_weight: i32) -> Settings {
    Settings {
        enabled: true,
        per_minute: 100,
        per_day: 100,
        per_address_day: 1,
        day_budget: 1000,
        month_budget: 5000,
        review_weight,
        ..Settings::default()
    }
}

fn from() -> Since {
    Since {
        minute: noon() - Duration::minutes(1),
        day: noon() - Duration::hours(12),
        month: noon() - Duration::days(13),
    }
}

fn free(_: &Settings, _: &Spent) -> Result<()> {
    Ok(())
}

#[tokio::test]
async fn conversations_are_private() {
    testdb::with(async |db| {
        let s = Store(db.clone());
        let me = person(&db, "a@example.test").await;
        let other = person(&db, "b@example.test").await;
        let at = Since {
            minute: noon(),
            day: noon(),
            month: noon(),
        };
        let q = said("rustlings/if1", "why?", false, noon());
        let a = said("rustlings/if1", "because", true, noon());
        s.add_message(&me, &q).await.unwrap();
        s.add_message(&me, &a).await.unwrap();

        let got = s.messages(&me, "rustlings/if1").await.unwrap();
        assert_eq!(got, [q.clone(), a.clone()]);
        let got = s.messages(&other, "rustlings/if1").await.unwrap();
        assert!(got.is_empty());
        for (who, id) in [(&other, a.id), (&me, q.id)] {
            assert!(s.report(who, id).await.unwrap_err().is(Kind::NotFound));
            assert!(s.message(who, id).await.unwrap_err().is(Kind::NotFound));
        }
        s.report(&me, a.id).await.unwrap();
        let reported = Message {
            reported: true,
            ..a.clone()
        };
        assert_eq!(s.message(&me, a.id).await.unwrap(), reported);
        let b = s.books(noon(), at).await.unwrap();
        let want = Report {
            message: reported,
            question: "why?".into(),
        };
        assert_eq!(b.reports, [want]);

        s.dismiss(a.id).await.unwrap();
        s.clear(&other, "").await.unwrap();
        let got = s.messages(&me, "rustlings/if1").await.unwrap();
        assert!(got.len() == 2 && !got[1].reported);
        s.clear(&me, "").await.unwrap();
        let got = s.messages(&me, "rustlings/if1").await.unwrap();
        assert!(got.is_empty());
    })
    .await;
}

#[tokio::test]
async fn agreements() {
    testdb::with(async |db| {
        let s = Store(db.clone());
        let me = person(&db, "a@example.test").await;
        let other = person(&db, "b@example.test").await;
        let p = Provider {
            id: Uuid::now_v7(),
            name: "P".into(),
            kind: tutor::Kind::OpenAi,
            url: "http://a".into(),
            enabled: true,
            ..Provider::default()
        };
        s.save_provider(&p, false).await.unwrap();
        let both = [p.id, Uuid::now_v7()];
        s.agree(&me, &both, noon()).await.unwrap();
        s.agree(&me, &[p.id], noon()).await.unwrap();
        assert_eq!(s.agreed(&me).await.unwrap(), [p.id]);
        assert!(s.agreed(&other).await.unwrap().is_empty());
        s.save_provider(&p, false).await.unwrap();
        let agreed = s.agreed(&me).await.unwrap();
        assert_eq!(agreed, [p.id], "a new name is no new provider");
        s.save_provider(&p, true).await.unwrap();
        let agreed = s.agreed(&me).await.unwrap();
        assert!(agreed.is_empty(), "another address needs a new agreement");
    })
    .await;
}

#[tokio::test]
async fn what_is_in_use_stays() {
    testdb::with(async |db| {
        let s = Store(db);
        let p = Provider {
            id: Uuid::now_v7(),
            name: "P".into(),
            kind: tutor::Kind::Anthropic,
            url: "http://a".into(),
            sealed_key: vec![1],
            enabled: true,
        };
        let m = Model {
            id: Uuid::now_v7(),
            provider_id: p.id,
            name: "m".into(),
            price: Price {
                input: 1,
                cached: 2,
                output: 3,
            },
            effort: "low".into(),
            enabled: true,
        };
        let f = Function {
            id: "question".into(),
            name: "Ask".into(),
            place: Place::Question,
            instructions: "i".into(),
            former: vec!["h".into()],
            model: Some(m.id),
            max_output: 100,
            enabled: true,
            ..Function::default()
        };
        s.save_provider(&p, false).await.unwrap();
        s.save_model(&m).await.unwrap();
        s.save_function(&f).await.unwrap();
        let set = s.set().await.unwrap();
        assert!(!set.settings.enabled);
        assert_eq!(set.providers, std::slice::from_ref(&p));
        assert_eq!(set.models, std::slice::from_ref(&m));
        assert_eq!(set.functions, std::slice::from_ref(&f));
        let used = s.delete_provider(p.id).await.unwrap_err();
        assert!(used.is(Kind::Precondition), "{used}");
        let used = s.delete_model(m.id).await.unwrap_err();
        assert!(used.is(Kind::Precondition), "{used}");
        s.delete_function(&f.id).await.unwrap();
        s.delete_model(m.id).await.unwrap();
        s.delete_provider(p.id).await.unwrap();
    })
    .await;
}

/// Many questions at once never take more than the budget.
#[tokio::test]
async fn the_budget_holds() {
    testdb::with(async |db| {
        let s = Store(db.clone());
        s.save_settings(&limits(3)).await.unwrap();
        let me = person(&db, "a@example.test").await;
        let other = person(&db, "b@example.test").await;
        let through = AtomicUsize::new(0);
        let asks = (0..40).map(|i| {
            let who = [&me, &other][i % 2];
            let (s, through) = (&s, &through);
            async move {
                let u = used(150);
                let allow = |set: &Settings, b: &Spent| set.allow(&u, b);
                match s.reserve(who, &u, from(), &allow).await {
                    Ok(()) => _ = through.fetch_add(1, Ordering::Relaxed),
                    Err(e) => assert!(e.is(Kind::Exhausted), "{e}"),
                }
            }
        });
        futures_util::future::join_all(asks).await;
        // That many for 150 each have room in a budget of 1000.
        assert_eq!(through.into_inner(), 6);

        // The real cost takes the place of the highest one.
        let u = used(100);
        s.block(me.id, true).await.unwrap();
        let look = |_: &Settings, b: &Spent| {
            assert!(b.today == 900 && b.blocked, "{b:?}");
            Ok(())
        };
        s.reserve(&me, &u, from(), &look).await.unwrap();
        assert_eq!(s.settle(u.id, 7, from().month).await.unwrap(), 907);
        // Who was refused has no entry.
        let no = |_: &Settings, _: &Spent| Err(fault("no"));
        let refused = s.reserve(&me, &used(100), from(), &no).await;
        assert_eq!(refused.unwrap_err().to_string(), "no");

        // With the account goes the person, not the number.
        let gone = query("DELETE FROM accounts WHERE id = $1").bind(me.id);
        gone.execute(&db).await.unwrap();
        let b = s.books(from().day, from()).await.unwrap();
        assert_eq!(b.today, 907);
        let day = Sum {
            name: "2026-12-14".into(),
            cost: 907,
            answers: 7,
        };
        assert_eq!(b.days, [day]);
        assert_eq!(b.accounts.len(), 1);
        assert_eq!(b.accounts[0].email, "b@example.test");
    })
    .await;
}

#[tokio::test]
async fn forgetting() {
    testdb::with(async |db| {
        let s = Store(db.clone());
        let me = person(&db, "a@example.test").await;
        let old = noon() - KEEP - Duration::hours(1);
        for (exercise, at) in [("gone", old), ("alive", old), ("alive", noon())] {
            let m = said(exercise, "x", false, at);
            s.add_message(&me, &m).await.unwrap();
        }
        let long_ago = Since {
            minute: old,
            day: old,
            month: old,
        };
        let u = Usage {
            id: Uuid::now_v7(),
            cost: 5,
            ..Usage::at(old)
        };
        s.reserve(&me, &u, long_ago, &free).await.unwrap();
        s.forget(noon() - KEEP).await.unwrap();
        for (exercise, want) in [("gone", 0), ("alive", 2)] {
            let got = s.messages(&me, exercise).await.unwrap();
            assert_eq!(got.len(), want, "{exercise}");
        }
        let b = s.books(old, long_ago).await.unwrap();
        assert!(b.month == 5 && b.accounts.is_empty(), "{b:?}");
    })
    .await;
}

/// A review counts as several questions (spec 010, FR-009), for whom it was.
#[tokio::test]
async fn weight() {
    testdb::with(async |db| {
        let s = Store(db.clone());
        s.save_settings(&limits(4)).await.unwrap();
        assert_eq!(s.set().await.unwrap().settings, limits(4));
        let me = person(&db, "a@example.test").await;
        let other = person(&db, "b@example.test").await;
        let review = Usage {
            weight: 3,
            ..used(1)
        };
        s.reserve(&me, &review, from(), &free).await.unwrap();
        let plain = Usage {
            weight: 0,
            ..used(1)
        };
        s.reserve(&me, &plain, from(), &free).await.unwrap();
        let b = s.spent(&me, from()).await.unwrap();
        assert!(b.day == 4 && b.minute == 4 && b.today == 2, "{b:?}");
        let b = s.spent(&other, from()).await.unwrap();
        assert!(b.day == 0 && b.today == 2, "{b:?}");
    })
    .await;
}

/// The admins hear once a month of the budget, and again if it changes.
#[tokio::test]
async fn one_warning_a_month() {
    testdb::with(async |db| {
        let s = Store(db);
        let other = Settings {
            month_budget: 6000,
            ..limits(1)
        };
        for (settings, month, want) in [
            (limits(1), "2026-12", true),
            (limits(1), "2026-12", false),
            (limits(1), "2027-01", true),
            (other, "2027-01", true),
        ] {
            s.save_settings(&settings).await.unwrap();
            assert_eq!(s.warned(month).await.unwrap(), want, "{month}");
        }
    })
    .await;
}
