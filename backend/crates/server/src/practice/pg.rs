//! Stores the actions, profiles and lists of the concept map in PostgreSQL.

use katalab_core::kernel::{Actor, Kind, Result, Time, async_trait, fault, refusal};
use katalab_core::practice::{
    self, Action, Day, DayData, Entry, EntryKind, Language, Profile, State, Why, date,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use time::Date;

pub struct Store(pub PgPool);

/// How an entry is kept in the database.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct StoredEntry {
    kind: String,
    target: String,
    why: String,
    reason: String,
    concepts: Option<Vec<String>>,
    minutes: i32,
    state: String,
    #[serde(rename = "for", skip_serializing_if = "String::is_empty")]
    counts_for: String,
}

fn entries_to_text(all: &[Entry]) -> Result<String> {
    let stored = all.iter().map(|e| StoredEntry {
        kind: e.kind.as_str().to_owned(),
        target: e.target.clone(),
        why: e.why.as_str().to_owned(),
        reason: e.reason.clone(),
        concepts: Some(e.concepts.clone()),
        minutes: e.minutes,
        state: e.state.as_str().to_owned(),
        counts_for: e.counts_for.clone(),
    });
    Ok(serde_json::to_string(&stored.collect::<Vec<_>>())?)
}

fn entries_from_text(text: &str) -> Result<Vec<Entry>> {
    let stored: Vec<StoredEntry> = serde_json::from_str(text)?;
    let entry = |e: StoredEntry| {
        Ok(Entry {
            kind: known(EntryKind::parse, &e.kind)?,
            target: e.target,
            why: known(Why::parse, &e.why)?,
            reason: e.reason,
            concepts: e.concepts.unwrap_or_default(),
            minutes: e.minutes,
            state: known(State::parse, &e.state)?,
            counts_for: e.counts_for,
        })
    };
    stored.into_iter().map(entry).collect()
}

fn known<T>(parse: fn(&str) -> Option<T>, name: &str) -> Result<T> {
    parse(name).ok_or_else(|| fault(format!("unknown name {name:?} in the database")))
}

fn day_of(day: &str) -> Result<Date> {
    date(day).ok_or_else(|| fault(format!("{day:?} is no day")))
}

#[async_trait]
impl practice::Store for Store {
    async fn record(&self, actor: &Actor, a: &Action) -> Result<()> {
        if actor.guest {
            return Err(fault("guests leave no actions"));
        }
        sqlx::query(
            "INSERT INTO practice_actions \
             (account_id, at, exercise_id, kind, concept_id, for_exercise) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(actor.id)
        .bind(a.at)
        .bind(&a.exercise)
        .bind(a.kind.as_str())
        .bind(&a.concept)
        .bind(&a.counts_for)
        .execute(&self.0)
        .await?;
        Ok(())
    }

    async fn actions(&self, actor: &Actor) -> Result<Vec<Action>> {
        if actor.guest {
            return Ok(Vec::new());
        }
        let rows: Vec<(Time, String, String, String, String)> = sqlx::query_as(
            "SELECT at, exercise_id, kind, concept_id, for_exercise FROM practice_actions \
             WHERE account_id = $1 ORDER BY at, kind",
        )
        .bind(actor.id)
        .fetch_all(&self.0)
        .await?;
        let action = |(at, exercise, kind, concept, counts_for): (_, _, String, _, _)| {
            Ok(Action {
                at,
                exercise,
                kind: known(practice::Kind::parse, &kind)?,
                concept,
                counts_for,
            })
        };
        rows.into_iter().map(action).collect()
    }

    async fn profile(&self, actor: &Actor) -> Result<Profile> {
        let row: Option<(String, i32, String, bool, i64)> = sqlx::query_as(
            "SELECT importance::text, minutes, language, streak, version \
             FROM practice_profiles WHERE account_id = $1",
        )
        .bind(actor.id)
        .fetch_optional(&self.0)
        .await?;
        let Some((importance, minutes, language, streak, version)) = row else {
            return Ok(Profile::fresh());
        };
        Ok(Profile {
            importance: serde_json::from_str(&importance)?,
            minutes,
            language: Language::parse(&language),
            streak,
            version,
        })
    }

    /// The version is compared in the same statement: of two saves at once, one finds
    /// nothing to change.
    async fn save_profile(&self, actor: &Actor, p: &Profile) -> Result<i64> {
        // It comes from the caller, whatever it is.
        let next = p.version.wrapping_add(1);
        let done = sqlx::query(
            "INSERT INTO practice_profiles \
             (account_id, importance, minutes, language, streak, version) \
             VALUES ($1, $2::text::jsonb, $3, $4, $5, $6) \
             ON CONFLICT (account_id) DO UPDATE \
             SET importance = excluded.importance, minutes = excluded.minutes, \
                 language = excluded.language, streak = excluded.streak, \
                 version = excluded.version \
             WHERE practice_profiles.version = $7",
        )
        .bind(actor.id)
        .bind(serde_json::to_string(&p.importance)?)
        .bind(p.minutes)
        .bind(p.language.as_str())
        .bind(p.streak)
        .bind(next)
        .bind(p.version)
        .execute(&self.0)
        .await?;
        if done.rows_affected() == 0 {
            let msg = "your profile was changed in the meantime; please look at it again";
            return Err(refusal(Kind::Conflict, msg));
        }
        Ok(next)
    }

    async fn day(&self, actor: &Actor, day: &str) -> Result<Option<Day>> {
        let row: Option<(String, i64, String, i64, Time)> = sqlx::query_as(
            "SELECT entries::text, profile_version, note, version, made_at \
             FROM practice_days WHERE account_id = $1 AND day = $2",
        )
        .bind(actor.id)
        .bind(day_of(day)?)
        .fetch_optional(&self.0)
        .await?;
        let Some((entries, profile_version, note, version, made_at)) = row else {
            return Ok(None);
        };
        Ok(Some(Day::restore(DayData {
            day: day.to_owned(),
            entries: entries_from_text(&entries)?,
            profile_version,
            note,
            version,
            made_at: Some(made_at),
        })))
    }

    async fn save_day(&self, actor: &Actor, day: &Day) -> Result<Day> {
        let (d, saved) = (day.data(), day.saved());
        let done = sqlx::query(
            "INSERT INTO practice_days \
             (account_id, day, entries, profile_version, note, version, made_at) \
             VALUES ($1, $2, $3::text::jsonb, $4, $5, $6, $7) \
             ON CONFLICT (account_id, day) DO UPDATE \
             SET entries = excluded.entries, profile_version = excluded.profile_version, \
                 note = excluded.note, version = excluded.version \
             WHERE practice_days.version = $8",
        )
        .bind(actor.id)
        .bind(day_of(&d.day)?)
        .bind(entries_to_text(&d.entries)?)
        .bind(d.profile_version)
        .bind(&d.note)
        .bind(saved.data().version)
        .bind(d.made_at)
        .bind(d.version)
        .execute(&self.0)
        .await?;
        if done.rows_affected() == 0 {
            let msg = "the list has changed in the meantime; please look at it again";
            return Err(refusal(Kind::Conflict, msg));
        }
        Ok(saved)
    }

    async fn days(&self, actor: &Actor) -> Result<Vec<DayData>> {
        let rows: Vec<(Date, String)> = sqlx::query_as(
            "SELECT day, entries::text FROM practice_days WHERE account_id = $1 ORDER BY day",
        )
        .bind(actor.id)
        .fetch_all(&self.0)
        .await?;
        let day = |(day, entries): (Date, String)| {
            Ok(DayData {
                day: day.to_string(),
                entries: entries_from_text(&entries)?,
                profile_version: 0,
                note: String::new(),
                version: 0,
                made_at: None,
            })
        };
        rows.into_iter().map(day).collect()
    }

    async fn intervals(&self) -> Result<Vec<i32>> {
        let list = sqlx::query_scalar("SELECT intervals FROM practice_settings");
        Ok(list.fetch_one(&self.0).await?)
    }

    async fn save_intervals(&self, list: &[i32]) -> Result<()> {
        sqlx::query("UPDATE practice_settings SET intervals = $1")
            .bind(list)
            .execute(&self.0)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use katalab_core::kernel::{Duration, Uuid};
    use katalab_core::practice::{DEFAULT_INTERVALS, Kind as Did, Store as _};

    use super::*;
    use crate::db::testdb;

    fn noon() -> Time {
        let noon = day_of("2026-12-17").unwrap().with_hms(12, 0, 0);
        noon.unwrap().assume_utc()
    }

    async fn person(db: &PgPool, email: &str) -> Actor {
        let id = Uuid::now_v7();
        let insert = "INSERT INTO accounts (id, email, name, password_hash, is_admin, created_at) \
                      VALUES ($1, $2, 'x', 'x', false, $3)";
        let insert = sqlx::query(insert).bind(id).bind(email).bind(noon());
        insert.execute(db).await.unwrap();
        Actor {
            id,
            ..Default::default()
        }
    }

    fn action(seconds: i64, exercise: &str, kind: Did, concept: &str) -> Action {
        Action {
            at: noon() + Duration::seconds(seconds),
            exercise: exercise.into(),
            kind,
            concept: concept.into(),
            counts_for: String::new(),
        }
    }

    #[tokio::test]
    async fn actions() {
        testdb::with(async |db| {
            let s = Store(db.clone());
            let me = person(&db, "a@example.test").await;
            let other = person(&db, "b@example.test").await;

            let mut review = action(3, "rustlings/if2", Did::ReviewPassed, "");
            review.counts_for = "rustlings/if1".into();
            let mine = [
                action(0, "rustlings/if1", Did::RunFailed, ""),
                action(1, "rustlings/if1", Did::RunPassed, ""),
                action(2, "", Did::Reset, "control-flow"),
                review,
            ];
            for a in mine.iter().rev() {
                s.record(&me, a).await.unwrap();
            }
            let theirs = action(0, "clings/x", Did::Hint, "");
            s.record(&other, &theirs).await.unwrap();
            assert_eq!(s.actions(&me).await.unwrap(), mine);

            // Nobody sees another account's actions, and guests have none.
            assert_eq!(s.actions(&other).await.unwrap(), [theirs]);
            let guest = Actor {
                guest: true,
                ..me.clone()
            };
            assert_eq!(s.actions(&guest).await.unwrap(), []);
            assert!(s.record(&guest, &mine[0]).await.is_err());

            // Deleting the account deletes its actions.
            let delete = sqlx::query("DELETE FROM accounts WHERE id = $1").bind(me.id);
            delete.execute(&db).await.unwrap();
            assert_eq!(s.actions(&me).await.unwrap(), []);
        })
        .await;
    }

    #[tokio::test]
    async fn profiles_and_days() {
        testdb::with(async |db| {
            let s = Store(db.clone());
            let me = person(&db, "c@example.test").await;
            let other = person(&db, "d@example.test").await;

            let mut p = s.profile(&me).await.unwrap();
            assert_eq!(p, Profile::fresh());
            p.importance = [("memory".to_owned(), 4)].into();
            (p.minutes, p.language) = (40, Language::C);
            assert_eq!(s.save_profile(&me, &p).await.unwrap(), 1);
            let twice = s.save_profile(&me, &p).await.unwrap_err();
            assert!(twice.is(Kind::Conflict), "{twice}");
            p.version = 1;
            assert_eq!(s.profile(&me).await.unwrap(), p);
            assert!(!s.profile(&other).await.unwrap().saved());

            let today = "2026-12-17";
            assert_eq!(s.day(&me, today).await.unwrap(), None);
            let entries = vec![Entry {
                kind: EntryKind::Exercise,
                target: "rustlings/if1".into(),
                why: Why::Path,
                reason: "r".into(),
                concepts: vec!["control-flow".into()],
                minutes: 4,
                state: State::Open,
                counts_for: String::new(),
            }];
            let first = Day::new(today, entries.clone(), 1, noon());
            let d = s.save_day(&me, &first).await.unwrap();
            assert_eq!(d.data().version, 1);
            let second = s.save_day(&me, &first).await.unwrap_err();
            assert!(second.is(Kind::Conflict), "{second}");
            assert_eq!(s.day(&me, today).await.unwrap(), Some(d));
            assert_eq!(s.day(&other, today).await.unwrap(), None);

            let days = s.days(&me).await.unwrap();
            assert_eq!(days.len(), 1);
            assert_eq!((&*days[0].day, &days[0].entries), (today, &entries));
            assert_eq!(s.days(&other).await.unwrap(), []);
            assert_eq!(s.intervals().await.unwrap(), DEFAULT_INTERVALS);
            s.save_intervals(&[2, 5]).await.unwrap();
            assert_eq!(s.intervals().await.unwrap(), [2, 5]);
        })
        .await;
    }
}
