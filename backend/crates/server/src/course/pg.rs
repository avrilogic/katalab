//! Stores works in PostgreSQL.

use std::collections::HashMap;

use katalab_core::course::{self, Data, Exercise, Work, newer};
use katalab_core::kernel::{Actor, Result, Time, async_trait, fault};
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};

pub struct Store(pub PgPool);

fn data(r: &PgRow) -> Result<Data> {
    Ok(Data {
        exercise_id: r.try_get("exercise_id")?,
        source: r.try_get("source")?,
        version: r.try_get("version")?,
        changed_at: Some(r.try_get("changed_at")?),
        solved_at: r.try_get("solved_at")?,
    })
}

#[async_trait]
impl course::Store for Store {
    async fn get(&self, actor: &Actor, e: &Exercise) -> Result<Work> {
        let found = if actor.guest {
            let solved = self.list(actor).await?.remove(&e.id);
            solved.map(|d| Data {
                source: e.source.clone(),
                ..d
            })
        } else {
            let sql = "SELECT exercise_id, source, version, changed_at, solved_at FROM works \
                 WHERE account_id = $1 AND exercise_id = $2";
            let row = sqlx::query(sql).bind(actor.id).bind(&e.id);
            let row = row.fetch_optional(&self.0).await?;
            row.as_ref().map(data).transpose()?
        };
        Ok(found.map_or_else(|| Work::new(e), |d| Work::restore(e, d)))
    }

    async fn list(&self, actor: &Actor) -> Result<HashMap<String, Data>> {
        if actor.guest {
            let sql = "SELECT exercise_id, solved_at FROM guest_solved WHERE guest_id = $1";
            let rows = sqlx::query_as(sql).bind(actor.id).fetch_all(&self.0);
            let solved = rows.await?.into_iter().map(|(id, at): (String, Time)| {
                let d = Data {
                    exercise_id: id.clone(),
                    changed_at: Some(at),
                    solved_at: Some(at),
                    ..Data::default()
                };
                (id, d)
            });
            return Ok(solved.collect());
        }
        let sql = "SELECT exercise_id, source, version, changed_at, solved_at FROM works \
             WHERE account_id = $1";
        let rows = sqlx::query(sql).bind(actor.id).fetch_all(&self.0).await?;
        let works = rows
            .iter()
            .map(|r| data(r).map(|d| (d.exercise_id.clone(), d)));
        works.collect()
    }

    async fn save(&self, actor: &Actor, w: &Work) -> Result<Work> {
        let (d, saved) = (w.data(), w.saved());
        if actor.guest {
            let Some(solved_at) = d.solved_at.filter(|_| saved.data().version == d.version) else {
                return Err(fault("the source of a guest is not stored"));
            };
            let sql = "INSERT INTO guest_solved (guest_id, exercise_id, solved_at) \
                 VALUES ($1, $2, $3) ON CONFLICT DO NOTHING";
            let row = sqlx::query(sql).bind(actor.id).bind(&d.exercise_id);
            row.bind(solved_at).execute(&self.0).await?;
            return Ok(saved);
        }
        // The version is compared in the same statement, so of two saves at the same time one
        // finds nothing to change. Noting a success does not raise the version; COALESCE keeps
        // it if a save that did not know of it comes next.
        let sql = "INSERT INTO works \
                 (account_id, exercise_id, source, version, changed_at, solved_at) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             ON CONFLICT (account_id, exercise_id) DO UPDATE \
             SET source = excluded.source, version = excluded.version, \
                 changed_at = excluded.changed_at, \
                 solved_at = COALESCE(works.solved_at, excluded.solved_at) \
             WHERE works.version = $7";
        let row = sqlx::query(sql).bind(actor.id).bind(&d.exercise_id);
        let row = row.bind(&d.source).bind(saved.data().version);
        let row = row.bind(d.changed_at).bind(d.solved_at).bind(d.version);
        if row.execute(&self.0).await?.rows_affected() == 0 {
            return Err(newer());
        }
        Ok(saved)
    }

    async fn forget_guest(&self, guest: &Actor) -> Result<()> {
        let sql = "DELETE FROM guest_solved WHERE guest_id = $1";
        sqlx::query(sql).bind(guest.id).execute(&self.0).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use katalab_core::course::{State, Store as _};
    use katalab_core::kernel::{Kind, Uuid};
    use time::macros::datetime;

    use super::*;
    use crate::db::testdb;

    const NOON: Time = datetime!(2026-12-13 12:00 UTC);

    fn ex() -> Exercise {
        Exercise {
            id: "rustlings/if1".into(),
            source: "original".into(),
            ..Exercise::default()
        }
    }

    fn with(version: i64, source: &str) -> Work {
        let e = ex();
        let d = Data {
            exercise_id: e.id.clone(),
            source: source.into(),
            version,
            ..Data::default()
        };
        Work::restore(&e, d)
    }

    async fn person(db: &PgPool, email: &str) -> Actor {
        let id = Uuid::now_v7();
        let sql = "INSERT INTO accounts (id, email, name, password_hash, is_admin, created_at) \
             VALUES ($1, $2, 'x', 'x', false, $3)";
        let row = sqlx::query(sql).bind(id).bind(email).bind(NOON);
        row.execute(db).await.unwrap();
        Actor {
            id,
            ..Actor::default()
        }
    }

    #[tokio::test]
    async fn what_is_kept() {
        testdb::with(async |db| {
            let (s, e) = (Store(db.clone()), ex());
            let me = person(&db, "a@example.test").await;
            let other = person(&db, "b@example.test").await;

            let mut w = s.get(&me, &e).await.unwrap();
            assert_eq!(w.state(), State::Untouched);
            w.write("mine", 0, NOON).unwrap();
            let mut w = s.save(&me, &w).await.unwrap();
            w.solve(NOON);
            let w = s.save(&me, &w).await.unwrap();
            let want = Data {
                exercise_id: e.id.clone(),
                source: "mine".into(),
                version: 1,
                changed_at: Some(NOON),
                solved_at: Some(NOON),
            };
            assert_eq!(s.get(&me, &e).await.unwrap().data(), &want);
            assert_eq!(w.data(), &want);

            // Nobody else sees or changes it.
            let mut theirs = s.get(&other, &e).await.unwrap();
            assert_eq!(theirs.state(), State::Untouched);
            assert!(s.list(&other).await.unwrap().is_empty());
            theirs.write("theirs", 0, NOON).unwrap();
            s.save(&other, &theirs).await.unwrap();
            let mine = s.list(&me).await.unwrap();
            assert_eq!(mine, HashMap::from([(e.id.clone(), want)]));

            // A save that was read before the success does not undo it.
            let mut late = with(1, "mine");
            late.write("late", 1, NOON).unwrap();
            s.save(&me, &late).await.unwrap();
            let got = s.get(&me, &e).await.unwrap();
            assert_eq!((got.state(), got.data().version), (State::Solved, 2));
            assert_eq!(got.data().source, "late");
        })
        .await;
    }

    /// Of many saves from the same version one gets through, also of first ones.
    #[tokio::test]
    async fn saves_at_the_same_time() {
        testdb::with(async |db| {
            let me = person(&db, "a@example.test").await;
            for version in 0..2 {
                let mut saves = tokio::task::JoinSet::new();
                for _ in 0..8 {
                    let (s, me) = (Store(db.clone()), me.clone());
                    saves.spawn(async move {
                        let mut w = with(version, "");
                        w.write("x", version, NOON).unwrap();
                        s.save(&me, &w).await.map(drop)
                    });
                }
                let done = saves.join_all().await;
                let refused = done.into_iter().filter_map(Result::err);
                let refused: Vec<_> = refused.map(|e| (e.kind(), e.to_string())).collect();
                let msg = "there is a newer version of your code".to_owned();
                assert_eq!(refused, vec![(Some(Kind::Conflict), msg); 7], "{version}");
            }
        })
        .await;
    }

    /// Of a guest only what is solved is kept, and never the source.
    #[tokio::test]
    async fn guests() {
        testdb::with(async |db| {
            let (s, e) = (Store(db.clone()), ex());
            let guest = Actor {
                id: Uuid::now_v7(),
                guest: true,
                ..Actor::default()
            };
            let sql = "INSERT INTO guests (id, token_hash, seen_at) VALUES ($1, 'x', $2)";
            let row = sqlx::query(sql).bind(guest.id).bind(NOON);
            row.execute(&db).await.unwrap();

            let mut typed = s.get(&guest, &e).await.unwrap();
            assert!(s.save(&guest, &typed).await.unwrap_err().kind().is_none());
            typed.write("mine", 0, NOON).unwrap();
            typed.solve(NOON);
            assert!(s.save(&guest, &typed).await.unwrap_err().kind().is_none());

            let mut w = s.get(&guest, &e).await.unwrap();
            w.solve(NOON);
            for _ in 0..2 {
                s.save(&guest, &w).await.unwrap();
            }
            let got = s.get(&guest, &e).await.unwrap();
            assert_eq!(got.data(), w.data());
            assert_eq!(s.list(&guest).await.unwrap()[&e.id].source, "");
            s.forget_guest(&guest).await.unwrap();
            assert!(s.list(&guest).await.unwrap().is_empty());
        })
        .await;
    }
}
