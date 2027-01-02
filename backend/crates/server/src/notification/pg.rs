//! Stores what people are told in PostgreSQL, and which ways they chose.

use std::collections::BTreeMap;

use katalab_core::kernel::{Actor, Result, Time, Uuid, async_trait};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};

use super::{AtOnce, Entry, Filter, Kind, Mail, Preset, Way, Ways};
use crate::db::Step;

pub struct Store(pub PgPool);

macro_rules! select_entries {
    ($rest:literal) => {
        concat!(
            "SELECT id, account_id, kind, event, title, text, target, at, listed, \
             read_at IS NOT NULL AS read, daily FROM notifications ",
            $rest
        )
    };
}

fn entry(row: &PgRow) -> Result<Entry> {
    Ok(Entry {
        id: row.try_get("id")?,
        account: row.try_get("account_id")?,
        kind: row.try_get("kind")?,
        event: row.try_get::<Option<_>, _>("event")?.unwrap_or_default(),
        title: row.try_get("title")?,
        text: row.try_get("text")?,
        target: row.try_get("target")?,
        at: row.try_get("at")?,
        listed: row.try_get("listed")?,
        read: row.try_get("read")?,
        daily: row.try_get("daily")?,
    })
}

/// A [`Way`] as JSON in the database, by kind.
#[derive(Deserialize, Serialize)]
struct Stored {
    #[serde(default)]
    listed: bool,
    #[serde(default)]
    mail: String,
}

#[async_trait]
impl super::Store for Store {
    async fn entries(&self, actor: &Actor, f: &Filter, limit: usize) -> Result<Vec<Entry>> {
        let rows = sqlx::query(select_entries!(
            "WHERE account_id = $1 AND listed AND (NOT $2 OR read_at IS NULL) \
             AND ($3::uuid IS NULL OR id < $3) ORDER BY id DESC LIMIT $4"
        ))
        .bind(actor.id)
        .bind(f.only_new)
        .bind(f.before)
        .bind(i64::try_from(limit)?)
        .fetch_all(&self.0)
        .await?;
        rows.iter().map(entry).collect()
    }

    async fn count_new(&self, actor: &Actor) -> Result<i64> {
        let count = sqlx::query_scalar(
            "SELECT count(*) FROM notifications \
             WHERE account_id = $1 AND listed AND read_at IS NULL",
        );
        Ok(count.bind(actor.id).fetch_one(&self.0).await?)
    }

    async fn mark_read(&self, actor: &Actor, ids: &[Uuid], now: Time) -> Result<()> {
        sqlx::query(
            "UPDATE notifications SET read_at = $3 \
             WHERE account_id = $1 AND id = ANY ($2) AND listed AND read_at IS NULL",
        )
        .bind(actor.id)
        .bind(ids)
        .bind(now)
        .execute(&self.0)
        .await?;
        Ok(())
    }

    async fn mark_read_until(&self, actor: &Actor, last: Uuid, now: Time) -> Result<()> {
        sqlx::query(
            "UPDATE notifications SET read_at = $3 \
             WHERE account_id = $1 AND id <= $2 AND listed AND read_at IS NULL",
        )
        .bind(actor.id)
        .bind(last)
        .bind(now)
        .execute(&self.0)
        .await?;
        Ok(())
    }

    async fn save_ways(&self, actor: &Actor, w: &Ways) -> Result<()> {
        let stored = |(k, w): (&Kind, &Way)| {
            let way = Stored {
                listed: w.listed,
                mail: w.mail.as_str().to_owned(),
            };
            (k.as_str(), way)
        };
        let own: BTreeMap<_, _> = w.own().iter().map(stored).collect();
        sqlx::query(
            "INSERT INTO notification_ways (account_id, preset, own) \
             VALUES ($1, $2, $3::text::jsonb) ON CONFLICT (account_id) \
             DO UPDATE SET preset = excluded.preset, own = excluded.own",
        )
        .bind(actor.id)
        .bind(w.preset().as_str())
        .bind(serde_json::to_string(&own)?)
        .execute(&self.0)
        .await?;
        Ok(())
    }

    async fn ways(&self, account: Uuid) -> Result<Ways> {
        let chosen: Option<(String, String)> =
            sqlx::query_as("SELECT preset, own::text FROM notification_ways WHERE account_id = $1")
                .bind(account)
                .fetch_optional(&self.0)
                .await?;
        let Some((preset, own)) = chosen else {
            return Ok(Ways::default());
        };
        let own: BTreeMap<String, Stored> = serde_json::from_str(&own)?;
        // What this version does not know is left out.
        let known = own.into_iter().filter_map(|(kind, w)| {
            let (listed, mail) = (w.listed, Mail::parse(&w.mail)?);
            Some((Kind::parse(&kind)?, Way { listed, mail }))
        });
        let preset = Preset::parse(&preset).unwrap_or_default();
        Ok(Ways::restore(preset, known.collect()))
    }

    async fn tell(&self, e: &Entry, mail: Option<AtOnce<'_>>) -> Result<bool> {
        let mut step = Step(self.0.begin().await?);
        // One after the other, so that they count right. Whoever is gone needs none.
        let account = sqlx::query("SELECT FROM accounts WHERE id = $1 FOR NO KEY UPDATE");
        let account = account.bind(e.account).fetch_optional(&mut *step.0).await?;
        if account.is_none() {
            return Ok(false);
        }
        let (mut daily, mut now) = (e.daily, None);
        if let Some(mail) = mail {
            // A mail has the id of what it tells, and stays there without its words (mail/pg.rs).
            let sent: Vec<String> = sqlx::query_scalar(
                "SELECT n.kind FROM notifications n JOIN mails m ON m.id = n.id \
                 WHERE n.account_id = $1 AND n.at > $2",
            )
            .bind(e.account)
            .bind(mail.since)
            .fetch_all(&mut *step.0)
            .await?;
            match (mail.enough)(&sent) {
                true => daily = true,
                false => now = Some(mail.mail),
            }
        }
        let added = sqlx::query(
            "INSERT INTO notifications \
             (id, account_id, kind, event, title, text, target, at, listed, daily) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
             ON CONFLICT (account_id, event) DO NOTHING",
        )
        .bind(e.id)
        .bind(e.account)
        .bind(&e.kind)
        .bind(Some(&e.event).filter(|name| !name.is_empty()))
        .bind(&e.title)
        .bind(&e.text)
        .bind(&e.target)
        .bind(e.at)
        .bind(e.listed)
        .bind(daily)
        .execute(&mut *step.0)
        .await?;
        let now = now.filter(|_| added.rows_affected() > 0);
        if let Some(mail) = now {
            mail.post(&mut step, e.id).await?;
        }
        step.0.commit().await?;
        Ok(now.is_some())
    }

    async fn for_the_day(&self, before: Time) -> Result<Vec<Entry>> {
        let rows = sqlx::query(select_entries!(
            "WHERE daily AND at < $1 ORDER BY account_id, id"
        ))
        .bind(before)
        .fetch_all(&self.0)
        .await?;
        rows.iter().map(entry).collect()
    }

    async fn told_the_day(&self, account: Uuid, before: Time) -> Result<()> {
        let mut tx = self.0.begin().await?;
        // What is not listed was only there for the mail of the day.
        for sql in [
            "DELETE FROM notifications WHERE account_id = $1 AND daily AND at < $2 AND NOT listed",
            "UPDATE notifications SET daily = false WHERE account_id = $1 AND daily AND at < $2",
        ] {
            let change = sqlx::query(sql).bind(account).bind(before);
            change.execute(&mut *tx).await?;
        }
        Ok(tx.commit().await?)
    }

    async fn forget(&self, before: Time) -> Result<()> {
        let old = sqlx::query("DELETE FROM notifications WHERE at < $1").bind(before);
        old.execute(&self.0).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use katalab_core::kernel::Duration;
    use time::macros::datetime;

    use super::super::{A_DAY, Mailing, News, Service};
    use super::*;
    use crate::db::testdb;

    /// A mail without any words.
    struct Empty(Uuid);

    #[async_trait]
    impl Mailing for Empty {
        async fn post(&self, step: &mut Step, entry: Uuid) -> Result<()> {
            let add = "INSERT INTO mails (id, account_id, done_at, next_at, expires_at) \
                       VALUES ($1, $2, now(), now(), now())";
            let add = sqlx::query(add).bind(entry).bind(self.0);
            add.execute(&mut *step.0).await?;
            Ok(())
        }
    }

    struct Running {
        service: Service,
        db: PgPool,
        now: Arc<Mutex<Time>>,
    }

    fn start(db: PgPool) -> Running {
        let now = Arc::new(Mutex::new(datetime!(2026-01-02 05:00 UTC)));
        let clock = now.clone();
        let service = Service {
            store: Arc::new(Store(db.clone())),
            now: Arc::new(move || *clock.lock().unwrap()),
            new_id: Arc::new(Uuid::now_v7),
        };
        Running { service, db, now }
    }

    fn somebody() -> Actor {
        Actor {
            id: Uuid::now_v7(),
            ..Actor::default()
        }
    }

    impl Running {
        async fn person(&self, name: &str) -> Actor {
            let actor = somebody();
            sqlx::query(
                "INSERT INTO accounts (id, email, name, password_hash, is_admin, created_at) \
                 VALUES ($1, $2, $3, '', false, now())",
            )
            .bind(actor.id)
            .bind(format!("{name}@example.test"))
            .bind(name)
            .execute(&self.db)
            .await
            .unwrap();
            actor
        }

        async fn tell(&self, to: &Actor, kind: Kind, title: &str, event: &str) -> bool {
            let news = News {
                kind,
                event: event.into(),
                title: title.into(),
                text: "Words".into(),
                target: "/account".into(),
            };
            let mail = Empty(to.id);
            let told = self.service.tell(to.id, &news, Some(&mail));
            told.await.unwrap()
        }

        async fn list(&self, who: &Actor, f: Filter) -> Vec<Entry> {
            self.service.entries(who, &f).await.unwrap().0
        }

        async fn titles(&self, who: &Actor, f: Filter) -> Vec<String> {
            let list = self.list(who, f).await;
            list.into_iter().map(|e| e.title).collect()
        }

        async fn count(&self, who: &Actor) -> i64 {
            self.service.count(who).await.unwrap()
        }

        async fn choose(&self, who: &Actor, listed: bool, mail: Mail) {
            let chosen = self.service.choose(who, "answers", listed, Some(mail));
            let way = chosen.await.unwrap().way(Kind::Answers);
            assert_eq!(way, Way { listed, mail });
            assert_eq!(
                self.service.ways(who).await.unwrap().way(Kind::Answers),
                way
            );
        }

        fn later(&self, d: Duration) {
            *self.now.lock().unwrap() += d;
        }
    }

    #[tokio::test]
    async fn nobody_sees_what_is_for_somebody_else() {
        testdb::with(async |db| {
            let r = start(db);
            let (ada, bob) = (r.person("ada").await, r.person("bob").await);
            r.tell(&ada, Kind::Account, "first", "").await;
            r.tell(&ada, Kind::Account, "second", "").await;
            let list = r.list(&ada, Filter::default()).await;
            let titles: Vec<&str> = list.iter().map(|e| &*e.title).collect();
            assert_eq!(titles, ["second", "first"], "newest first");
            assert!(r.list(&bob, Filter::default()).await.is_empty());
            // Nor does he change anything about it.
            let newest = list[0].id;
            let mine = [newest];
            let marked = r.service.mark_read(&bob, &mine, Some(newest));
            marked.await.unwrap();
            assert_eq!((r.count(&ada).await, r.count(&bob).await), (2, 0));
            let all = r.service.choose_preset(&bob, Some(Preset::All)).await;
            assert_eq!(all.unwrap().preset(), Preset::All);
            let hers = r.service.ways(&ada).await.unwrap();
            assert_eq!(hers.preset(), Preset::Quiet, "she chose nothing");

            // What came after the one that she has seen stays new.
            let marked = r.service.mark_read(&ada, &[], Some(list[1].id));
            marked.await.unwrap();
            assert_eq!(r.count(&ada).await, 1);
            let new = Filter {
                only_new: true,
                before: None,
            };
            assert_eq!(r.titles(&ada, new).await, ["second"]);
            let next = Filter {
                only_new: false,
                before: Some(newest),
            };
            assert_eq!(r.titles(&ada, next).await, ["first"]);
        })
        .await;
    }

    #[tokio::test]
    async fn everybody_hears_on_the_ways_they_chose() {
        testdb::with(async |db| {
            let r = start(db);
            let ada = r.person("ada").await;
            r.choose(&ada, true, Mail::Daily).await;
            // Only what guards the account comes at once.
            assert!(r.tell(&ada, Kind::Account, "always", "").await);
            assert!(!r.tell(&ada, Kind::Answers, "later", "").await);
            r.choose(&ada, false, Mail::AtOnce).await;
            assert!(r.tell(&ada, Kind::Answers, "by mail only", "").await);
            r.choose(&ada, false, Mail::Daily).await;
            r.tell(&ada, Kind::Answers, "in the morning only", "").await;
            // Told by two processes, it is there once.
            r.choose(&ada, true, Mail::Never).await;
            r.tell(&ada, Kind::Answers, "twice", "event 1").await;
            r.tell(&ada, Kind::Answers, "twice", "event 1").await;
            let titles = r.titles(&ada, Filter::default()).await;
            assert_eq!(titles, ["twice", "later", "always"]);

            assert!(r.service.due().await.unwrap().is_empty(), "before the hour");
            r.later(Duration::hours(2));
            r.tell(&ada, Kind::Answers, "after the hour", "").await;
            let due = r.service.due().await.unwrap();
            assert_eq!(due.len(), 1);
            let told: Vec<&str> = due[0].entries.iter().map(|e| &*e.title).collect();
            assert_eq!(told, ["later", "in the morning only"]);
            r.service.told(&due[0]).await.unwrap();
            assert!(r.service.due().await.unwrap().is_empty(), "told once");
            r.later(Duration::days(91));
            r.service.tidy().await.unwrap();
            let left = r.list(&ada, Filter::default()).await;
            assert!(left.is_empty(), "after 90 days: {left:?}");
        })
        .await;
    }

    /// A day has an end for mails as well: what comes then waits for the morning. What guards
    /// the account does not wait for the others, and nobody waits for somebody else.
    #[tokio::test]
    async fn so_many_mails_a_day() {
        testdb::with(async |db| {
            let r = start(db);
            let (ada, bob) = (r.person("ada").await, r.person("bob").await);
            r.choose(&ada, false, Mail::AtOnce).await;
            for i in 0..A_DAY {
                assert!(r.tell(&ada, Kind::Answers, "one", "").await, "{i}");
            }
            assert!(!r.tell(&ada, Kind::Answers, "one more", "").await);
            assert!(!r.tell(&ada, Kind::People, "another kind", "").await);
            assert!(r.tell(&ada, Kind::Account, "the account", "").await);
            assert!(r.tell(&bob, Kind::Answers, "somebody else", "").await);
            r.later(Duration::hours(23));
            assert!(!r.tell(&ada, Kind::Answers, "late", "").await);
            let due = r.service.due().await.unwrap();
            let told = due.iter().flat_map(|s| &s.entries);
            let told: Vec<&str> = told.map(|e| &*e.title).collect();
            assert_eq!(told, ["one more"], "before the hour");
            r.later(Duration::HOUR);
            assert!(r.tell(&ada, Kind::Answers, "the next day", "").await);

            for i in 0..A_DAY {
                assert!(r.tell(&bob, Kind::Account, "guards", "").await, "{i}");
            }
            assert!(!r.tell(&bob, Kind::Account, "guards too", "").await);
            assert!(r.tell(&bob, Kind::Answers, "the others", "").await);
        })
        .await;
    }

    #[tokio::test]
    async fn what_was_read_is_not_in_the_mail_of_the_day() {
        testdb::with(async |db| {
            let r = start(db);
            let (ada, gone) = (r.person("ada").await, somebody());
            r.choose(&ada, true, Mail::Daily).await;
            r.tell(&ada, Kind::Answers, "seen", "").await;
            r.tell(&gone, Kind::Answers, "nobody is there any more", "")
                .await;
            let list = r.list(&ada, Filter::default()).await;
            assert_eq!(list.len(), 1);
            let first = [list[0].id];
            let marked = r.service.mark_read(&ada, &first, None);
            marked.await.unwrap();
            r.later(Duration::hours(2));
            let due = r.service.due().await.unwrap();
            assert_eq!((due.len(), due[0].entries.len()), (1, 0));
        })
        .await;
    }
}
