//! Stores the mails that wait in PostgreSQL, and whose turn it is to send them.

use blockify_mail::Letter;
use katalab_core::kernel::{Result, Time, Uuid, async_trait};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};

use super::{Mail, TURN, Waiting};
use crate::db::Step;

pub struct Store(pub PgPool);

/// A mail as JSON in the database.
#[derive(Deserialize, Serialize)]
struct Stored {
    to: String,
    subject: String,
    text: String,
    html: String,
}

async fn add(db: &mut PgConnection, m: &Waiting, now: Time) -> Result<()> {
    let letter = m.mail.letter.clone();
    let stored = Stored {
        to: m.mail.to.clone(),
        subject: letter.subject,
        text: letter.text,
        html: letter.html,
    };
    // Whoever is gone meanwhile gets none.
    sqlx::query(
        "INSERT INTO mails (id, account_id, letter, event, next_at, expires_at) \
         SELECT $1, $2::uuid, $3::text::jsonb, $4, $5, $6 \
         WHERE $2::uuid IS NULL OR EXISTS (SELECT FROM accounts WHERE id = $2::uuid) \
         ON CONFLICT (event) DO NOTHING",
    )
    .bind(m.id)
    .bind(m.mail.account)
    .bind(serde_json::to_string(&stored)?)
    .bind(Some(&m.event).filter(|name| !name.is_empty()))
    .bind(now)
    .bind(m.expires_at)
    .execute(db)
    .await?;
    Ok(())
}

#[async_trait]
impl super::Store for Store {
    async fn add(&self, m: &Waiting, now: Time) -> Result<()> {
        add(&mut *self.0.acquire().await?, m, now).await
    }

    async fn add_in(&self, step: &mut Step, m: &Waiting, now: Time) -> Result<()> {
        add(&mut step.0, m, now).await
    }

    async fn next(&self, sender: Uuid, now: Time) -> Result<Option<Waiting>> {
        let mut tx = self.0.begin().await?;
        // Whoever comes second waits here until the first one has looked for what is due, so
        // nothing falls between the two.
        let turn = sqlx::query(
            "INSERT INTO mail_turn AS t (sender, until) \
             VALUES ($1, clock_timestamp() + make_interval(secs => $2)) \
             ON CONFLICT (one) DO UPDATE SET sender = excluded.sender, until = excluded.until \
             WHERE t.sender = excluded.sender OR t.until < clock_timestamp()",
        );
        let turn = turn.bind(sender).bind(TURN.as_seconds_f64());
        if turn.execute(&mut *tx).await?.rows_affected() == 0 {
            return Ok(None);
        }
        // What runs out first: a code before news.
        let taken: Option<(Uuid, Option<Uuid>, String, i32, Time)> = sqlx::query_as(
            "UPDATE mails SET next_at = $2 WHERE id = \
             (SELECT due.id FROM mails due WHERE due.done_at IS NULL AND due.next_at <= $1 \
             ORDER BY due.expires_at, due.id LIMIT 1) \
             RETURNING id, account_id, letter::text, tries, expires_at",
        )
        .bind(now)
        .bind(now + TURN)
        .fetch_optional(&mut *tx)
        .await?;
        let Some((id, account, letter, tries, expires_at)) = taken else {
            let over = sqlx::query("DELETE FROM mail_turn");
            over.execute(&mut *tx).await?;
            tx.commit().await?;
            return Ok(None);
        };
        let Stored {
            to,
            subject,
            text,
            html,
        } = serde_json::from_str(&letter)?;
        tx.commit().await?;
        Ok(Some(Waiting {
            id,
            mail: Mail {
                to,
                account,
                letter: Letter {
                    subject,
                    text,
                    html,
                },
            },
            tries,
            expires_at,
            event: String::new(),
        }))
    }

    async fn put_off(&self, id: Uuid, until: Time) -> Result<()> {
        let sql = "UPDATE mails SET next_at = $2, tries = tries + 1 WHERE id = $1";
        let later = sqlx::query(sql).bind(id).bind(until);
        later.execute(&self.0).await?;
        Ok(())
    }

    async fn done(&self, id: Uuid, now: Time) -> Result<()> {
        let sql = "UPDATE mails SET letter = NULL, done_at = $2 WHERE id = $1 AND done_at IS NULL";
        let empty = sqlx::query(sql).bind(id).bind(now);
        empty.execute(&self.0).await?;
        Ok(())
    }

    async fn forget(&self, before: Time) -> Result<()> {
        let old = sqlx::query("DELETE FROM mails WHERE done_at < $1").bind(before);
        old.execute(&self.0).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use katalab_core::kernel::{Duration, fault};
    use time::macros::datetime;
    use tokio::sync::Semaphore;

    use super::super::{Mailer, People, Service, Settings, Store as _};
    use super::*;
    use crate::db::testdb;

    /// Takes mails, unless it is down. One that hangs says that it began, and waits until it
    /// may go on.
    #[derive(Default)]
    struct Server {
        got: Mutex<Vec<(Uuid, String)>>,
        down: Mutex<bool>,
        hangs: Option<(Semaphore, Semaphore)>,
    }

    #[async_trait]
    impl Mailer for Server {
        async fn send(&self, id: Uuid, m: &Mail) -> Result<()> {
            let subject = m.letter.subject.clone();
            self.got.lock().unwrap().push((id, subject));
            if let Some((began, go_on)) = &self.hangs {
                began.add_permits(1);
                let _ = go_on.acquire().await?;
            }
            match *self.down.lock().unwrap() {
                true => Err(fault("421 come back later")),
                false => Ok(()),
            }
        }
    }

    impl Server {
        fn took(&self, want: &[&str]) {
            let got = self.got.lock().unwrap();
            let got: Vec<&str> = got.iter().map(|(_, subject)| &**subject).collect();
            assert_eq!(got, want);
        }
    }

    #[derive(Clone)]
    struct Hands(Arc<Mutex<Time>>);

    impl Hands {
        fn new() -> Hands {
            Hands(Arc::new(Mutex::new(datetime!(2026-01-02 03:04:05 UTC))))
        }
        fn now(&self) -> Time {
            *self.0.lock().unwrap()
        }
        fn later(&self, d: Duration) {
            *self.0.lock().unwrap() += d;
        }
    }

    /// One of several on the same database.
    fn process(db: &PgPool, to: &Arc<Server>, now: &Hands) -> Service {
        let now = now.clone();
        Service {
            store: Arc::new(Store(db.clone())),
            mailer: Some(to.clone()),
            settings: Settings::default(),
            test: Letter::default(),
            now: Arc::new(move || now.now()),
            new_id: Arc::new(Uuid::now_v7),
        }
    }

    async fn post(s: &Service, subject: &str, length: Duration, event: &str) {
        let mail = Mail {
            to: "ada@example.test".into(),
            account: None,
            letter: Letter {
                subject: subject.into(),
                text: "Words".into(),
                html: "<p>Words</p>".into(),
            },
        };
        s.post(mail, length, event).await.unwrap();
    }

    /// Nobody is shut out.
    struct Everybody;

    #[async_trait]
    impl People for Everybody {
        async fn is_open(&self, _: Uuid) -> Result<bool> {
            Ok(true)
        }
    }

    async fn deliver(s: &Service) -> Vec<String> {
        let (failed, done) = s.deliver(&Everybody, &|| true).await;
        done.unwrap();
        failed
    }

    #[tokio::test]
    async fn a_mail_waits_for_the_server() {
        testdb::with(async |db| {
            let (now, s) = (Hands::new(), Arc::new(Server::default()));
            *s.down.lock().unwrap() = true;
            let p = process(&db, &s, &now);
            post(&p, "news", Duration::hours(3), "").await;
            post(&p, "a code", Duration::minutes(5), "").await;
            let none = p.deliver(&Everybody, &|| false).await;
            assert!(none.0.is_empty() && none.1.is_ok(), "it shall stop");
            let failed = deliver(&p).await;
            let why = [
                "\"a code\": 421 come back later",
                "\"news\": 421 come back later",
            ];
            assert_eq!(failed, why, "what runs out first goes first");
            assert!(deliver(&p).await.is_empty(), "not again at once");
            now.later(Duration::MINUTE);
            deliver(&p).await;
            s.took(&["a code", "news", "a code", "news"]);
            // The code is worth nothing any more, the news still is.
            now.later(Duration::minutes(10));
            *s.down.lock().unwrap() = false;
            let failed = deliver(&p).await;
            assert_eq!(failed, ["\"a code\": given up, it is too old"]);
            let all = ["a code", "news", "a code", "news", "news"];
            s.took(&all);
            let got = s.got.lock().unwrap().clone();
            assert_eq!(got[1].0, got[4].0, "the same mail has the same id");
            now.later(Duration::hours(2));
            deliver(&p).await;
            s.took(&all);
        })
        .await;
    }

    #[tokio::test]
    async fn two_processes_tell_an_event_once() {
        testdb::with(async |db| {
            let now = Hands::new();
            let s = Arc::new(Server {
                hangs: Some((Semaphore::new(0), Semaphore::new(0))),
                ..Server::default()
            });
            let (one, two) = (process(&db, &s, &now), process(&db, &s, &now));
            let (title, event) = ("the certificate runs out", "certificate 7");
            post(&one, title, Duration::HOUR, event).await;
            post(&two, title, Duration::HOUR, event).await;
            post(&two, "something else", Duration::HOUR, "").await;

            let (began, go_on) = s.hangs.as_ref().unwrap();
            tokio::join!(deliver(&one), async {
                began.acquire().await.unwrap().forget();
                // While one sends, two does not, not even the other mail.
                deliver(&two).await;
                s.took(&[title]);
                go_on.add_permits(1000);
            });
            s.took(&[title, "something else"]);

            // It stays told, until nobody can notice it any more.
            post(&two, title, Duration::HOUR, event).await;
            deliver(&two).await;
            s.took(&[title, "something else"]);
            now.later(Duration::days(31));
            one.tidy().await.unwrap();
            post(&two, title, Duration::HOUR, event).await;
            deliver(&two).await;
            s.took(&[title, "something else", title]);
        })
        .await;
    }

    #[tokio::test]
    async fn another_one_goes_on_when_the_sender_is_gone() {
        testdb::with(async |db| {
            let (now, s) = (Hands::new(), Arc::new(Server::default()));
            let (gone, other) = (process(&db, &s, &now), process(&db, &s, &now));
            post(&gone, "news", Duration::hours(3), "").await;
            // It takes the mail, and is never heard of again.
            let taken = Store(db.clone()).next(Uuid::now_v7(), now.now()).await;
            assert!(taken.unwrap().is_some());
            now.later(TURN * 2);
            deliver(&other).await;
            s.took(&[]); // it is still the turn of the first, by the clock of the database
            let over = "UPDATE mail_turn SET until = clock_timestamp() - interval '1 second'";
            sqlx::query(over).execute(&db).await.unwrap();
            deliver(&other).await;
            s.took(&["news"]);
        })
        .await;
    }
}
