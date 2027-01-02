//! Stores accounts and sessions in PostgreSQL.

mod rows;
mod state;
#[cfg(test)]
mod tests;

use katalab_core::account::{
    self, Account, Departures, Link, Person, Purpose, Session, Subject, Visit, Way,
};
use katalab_core::kernel::{Kind, Result, Time, Uuid, async_trait, refusal};
use sqlx::{PgPool, Postgres, Transaction};

use rows::*;
pub use state::StateStore;

/// Implements the accounts' `Store`.
#[derive(Clone)]
pub struct Store(pub PgPool);

/// Ends the sessions of an account except `keep` with what `tx` has done, all or nothing. It
/// returns those at idp that they hung on.
async fn ending(mut tx: Transaction<'_, Postgres>, id: Uuid, keep: &[u8]) -> Result<Vec<String>> {
    let ended = end_others(&mut tx, id, keep).await?;
    tx.commit().await?;
    Ok(ended)
}

#[async_trait]
impl account::Store for Store {
    async fn insert(&self, a: &Account) -> Result<()> {
        let mut tx = self.0.begin().await?;
        insert(&mut tx, a).await?;
        Ok(tx.commit().await?)
    }

    async fn by_email(&self, email: &str) -> Result<Vec<Account>> {
        let rows = sqlx::query(select_account!("WHERE a.email = $1 ORDER BY a.id"));
        accounts(rows.bind(email).fetch_all(&self.0).await?)
    }

    async fn by_session(&self, token_hash: &[u8], now: Time) -> Result<Visit> {
        let row = sqlx::query(select_account!(
            ", s.sid, s.created_at AS since",
            "JOIN sessions s ON s.account_id = a.id WHERE s.token_hash = $1 AND s.expires_at > $2"
        ));
        let row = row.bind(token_hash).bind(now).fetch_optional(&self.0);
        visit(row.await?)
    }

    async fn list(&self) -> Result<Vec<Account>> {
        let rows = sqlx::query(select_account!("ORDER BY a.email"));
        accounts(rows.fetch_all(&self.0).await?)
    }

    async fn by_id(&self, id: Uuid) -> Result<Account> {
        let row = sqlx::query(select_account!("WHERE a.id = $1")).bind(id);
        found(row.fetch_optional(&self.0).await?)
    }

    async fn start_session(&self, s: &Session) -> Result<()> {
        let mut tx = self.0.begin().await?;
        start_session(&mut tx, s).await?;
        Ok(tx.commit().await?)
    }

    async fn end_session(&self, token_hash: &[u8]) -> Result<()> {
        let done = sqlx::query("DELETE FROM sessions WHERE token_hash = $1").bind(token_hash);
        done.execute(&self.0).await?;
        Ok(())
    }

    async fn set_password(&self, id: Uuid, hash: &str, keep: Option<&[u8]>) -> Result<Vec<String>> {
        let mut tx = self.0.begin().await?;
        let set = sqlx::query("UPDATE accounts SET password_hash = $2 WHERE id = $1");
        set.bind(id).bind(hash).execute(&mut *tx).await?;
        ending(tx, id, keep.unwrap_or_default()).await
    }

    async fn by_google(&self, sub: &str) -> Result<Account> {
        let row = sqlx::query(select_account!("WHERE a.google_sub = $1")).bind(sub);
        found(row.fetch_optional(&self.0).await?)
    }

    async fn link_google(&self, id: Uuid, sub: &str) -> Result<()> {
        let set = sqlx::query("UPDATE accounts SET google_sub = $2 WHERE id = $1");
        let done = set.bind(id).bind(sub).execute(&self.0).await;
        free(done, google_taken)?;
        Ok(())
    }

    async fn unlink_google(&self, id: Uuid) -> Result<Vec<String>> {
        let mut tx = self.0.begin().await?;
        let set = sqlx::query("UPDATE accounts SET google_sub = NULL WHERE id = $1").bind(id);
        set.execute(&mut *tx).await?;
        ending(tx, id, &[]).await
    }

    async fn by_idp(&self, who: &Subject) -> Result<Account> {
        let row = sqlx::query(select_account!(
            "WHERE a.idp_issuer = $1 AND a.idp_sub = $2"
        ));
        let row = row.bind(&who.issuer).bind(&who.sub);
        found(row.fetch_optional(&self.0).await?)
    }

    async fn link_idp(&self, id: Uuid, who: &Subject, s: Option<&Session>) -> Result<()> {
        let mut tx = self.0.begin().await?;
        let done = sqlx::query(
            "UPDATE accounts SET idp_issuer = $2, idp_sub = $3 WHERE id = $1 AND idp_sub IS NULL",
        )
        .bind(id)
        .bind(&who.issuer)
        .bind(&who.sub)
        .execute(&mut *tx)
        .await;
        let taken = || refusal(Kind::Exists, "one of the two is connected already");
        if free(done, taken)? == 0 {
            return Err(taken());
        }
        if let Some(s) = s {
            start_session(&mut tx, s).await?;
        }
        Ok(tx.commit().await?)
    }

    async fn unlink_idp(&self, id: Uuid, keep: &[u8]) -> Result<Vec<String>> {
        let mut tx = self.0.begin().await?;
        let set =
            sqlx::query("UPDATE accounts SET idp_issuer = NULL, idp_sub = NULL WHERE id = $1");
        set.bind(id).execute(&mut *tx).await?;
        hang_session(&mut tx, keep, "").await?;
        ending(tx, id, keep).await
    }

    async fn linked_with(&self, issuer: &str) -> Result<Vec<Account>> {
        let rows = sqlx::query(select_account!("WHERE a.idp_issuer = $1 ORDER BY a.id"));
        accounts(rows.bind(issuer).fetch_all(&self.0).await?)
    }

    async fn other_admins(&self, id: Uuid) -> Result<u64> {
        let n: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM accounts \
             WHERE is_admin AND ends_at IS NULL AND held_at IS NULL AND id <> $1",
        )
        .bind(id)
        .fetch_one(&self.0)
        .await?;
        Ok(n.try_into()?)
    }

    async fn delete(&self, a: &Account, gone: Option<Time>) -> Result<Vec<String>> {
        let mut tx = self.0.begin().await?;
        // Those of an account go with it.
        sqlx::query("DELETE FROM mail_links WHERE email = $1 AND account_id IS NULL")
            .bind(&a.email)
            .execute(&mut *tx)
            .await?;
        forget_ways_of(&mut tx, &a.idp).await?;
        let ended = end_others(&mut tx, a.id, &[]).await?;
        // Works, mails and all the others go along.
        let done = sqlx::query("DELETE FROM accounts WHERE id = $1").bind(a.id);
        let n = done.execute(&mut *tx).await?.rows_affected();
        if let (Some(gone), 1..) = (gone, n) {
            let note = sqlx::query("INSERT INTO accounts_gone (at) VALUES ($1)").bind(gone);
            note.execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(ended)
    }

    async fn forget_ways_of(&self, who: &Subject) -> Result<()> {
        forget_ways_of(&mut *self.0.acquire().await?, who).await
    }

    async fn separate(&self, who: &Subject) -> Result<()> {
        let mut tx = self.0.begin().await?;
        // Nothing waits because of idp then, either.
        let id: Option<Uuid> = sqlx::query_scalar(
            "UPDATE accounts SET idp_issuer = NULL, idp_sub = NULL, held_at = NULL \
             WHERE idp_issuer = $1 AND idp_sub = $2 RETURNING id",
        )
        .bind(&who.issuer)
        .bind(&who.sub)
        .fetch_optional(&mut *tx)
        .await?;
        let id = id.ok_or_else(no_account)?;
        let ended = sqlx::query("DELETE FROM sessions WHERE account_id = $1 AND sid <> ''");
        ended.bind(id).execute(&mut *tx).await?;
        Ok(tx.commit().await?)
    }

    async fn hold(&self, id: Uuid, now: Time) -> Result<()> {
        let set = sqlx::query("UPDATE accounts SET held_at = $2 WHERE id = $1 AND held_at IS NULL");
        set.bind(id).bind(now).execute(&self.0).await?;
        Ok(())
    }

    async fn departures(&self, since: Time) -> Result<Departures> {
        let mut tx = self.0.begin().await?;
        let old = sqlx::query("DELETE FROM accounts_gone WHERE at <= $1").bind(since);
        old.execute(&mut *tx).await?;
        let (gone, held): (i64, i64) = sqlx::query_as(
            "SELECT (SELECT count(*) FROM accounts_gone), \
             (SELECT count(*) FROM accounts WHERE held_at IS NOT NULL)",
        )
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(Departures {
            gone: gone.try_into()?,
            held: held.try_into()?,
        })
    }

    async fn join(&self, a: &Account, s: &Session) -> Result<()> {
        let mut tx = self.0.begin().await?;
        insert(&mut tx, a).await?;
        start_session(&mut tx, s).await?;
        Ok(tx.commit().await?)
    }

    async fn call_as(&self, a: &Account) -> Result<()> {
        call_as(&mut *self.0.acquire().await?, a).await
    }

    /// All or nothing: an account with two keepers would have two passwords.
    async fn hand_over(&self, id: Uuid, who: &Person, keep: &[u8]) -> Result<Vec<String>> {
        let mut tx = self.0.begin().await?;
        let a = lock_kept(&mut tx, id, "").await?;
        let taken = || {
            let msg = "one of the two is connected with somebody else";
            refusal(Kind::Exists, msg)
        };
        if !a.idp.is_nobody() && a.idp != who.subject {
            return Err(taken());
        }
        let done = set_keeper(&mut tx, id, &who.subject, "").await;
        free(done, taken)?;
        call_as(&mut tx, &a.called_as(&who.email, &who.name)).await?;
        hang_session(&mut tx, keep, &who.sid).await?;
        ending(tx, id, keep).await
    }

    async fn take_back(&self, a: &Account, hash: &str, keep: Option<&[u8]>) -> Result<Vec<String>> {
        let keep = keep.unwrap_or_default();
        let mut tx = self.0.begin().await?;
        lock_kept(&mut tx, a.id, &a.kept_by).await?;
        let done = set_keeper(&mut tx, a.id, &Subject::default(), hash).await;
        free(done, || {
            let msg = format!(
                "another account here has the address {}; change yours there first",
                a.email
            );
            refusal(Kind::Exists, msg)
        })?;
        hang_session(&mut tx, keep, "").await?;
        ending(tx, a.id, keep).await
    }

    async fn forget_idp(&self) -> Result<()> {
        // The sessions that began at idp hang on nothing any more, so they go, too.
        let done = sqlx::query(
            "WITH gone AS (DELETE FROM idp_state) DELETE FROM sessions WHERE sid <> ''",
        );
        done.execute(&self.0).await?;
        Ok(())
    }

    async fn count_kept_here(&self) -> Result<u64> {
        let n = sqlx::query_scalar("SELECT count(*) FROM accounts WHERE kept_by = ''");
        let n: i64 = n.fetch_one(&self.0).await?;
        Ok(n.try_into()?)
    }

    async fn keep_way(&self, w: &Way, now: Time) -> Result<()> {
        let person = w.person.as_ref().map(person_to_json).transpose()?;
        let mut tx = self.0.begin().await?;
        let old = sqlx::query("DELETE FROM idp_ways WHERE expires_at <= $1").bind(now);
        old.execute(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO idp_ways \
             (token_hash, wish, account_id, session_hash, next, trip, person, expires_at) \
             VALUES ($1, $2, $3, $4, $5, $6::text::jsonb, $7::text::jsonb, $8)",
        )
        .bind(&w.token_hash)
        .bind(w.wish.as_str())
        .bind(w.account_id)
        .bind(&w.session_hash)
        .bind(&w.next)
        .bind(&w.trip)
        .bind(person)
        .bind(w.expires_at)
        .execute(&mut *tx)
        .await?;
        Ok(tx.commit().await?)
    }

    async fn way_by_token(&self, token_hash: &[u8], now: Time) -> Result<Way> {
        let row = sqlx::query(concat!(
            "SELECT ",
            way_columns!(),
            " FROM idp_ways WHERE token_hash = $1 AND expires_at > $2"
        ));
        way(row
            .bind(token_hash)
            .bind(now)
            .fetch_optional(&self.0)
            .await?)
    }

    async fn take_way(&self, token_hash: &[u8], now: Time) -> Result<Way> {
        let row = sqlx::query(concat!(
            "DELETE FROM idp_ways WHERE token_hash = $1 AND expires_at > $2 RETURNING ",
            way_columns!()
        ));
        way(row
            .bind(token_hash)
            .bind(now)
            .fetch_optional(&self.0)
            .await?)
    }

    async fn put_link(&self, l: &Link, now: Time) -> Result<()> {
        let mut tx = self.0.begin().await?;
        let old = sqlx::query("DELETE FROM mail_links WHERE expires_at <= $1").bind(now);
        old.execute(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO mail_links (token_hash, purpose, email, name, password_hash, \
             google_sub, idp_issuer, idp_sub, expires_at, account_id) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(&l.token_hash)
        .bind(l.purpose.as_str())
        .bind(&l.email)
        .bind(&l.name)
        .bind(&l.password_hash)
        .bind(&l.google_sub)
        .bind(&l.idp.issuer)
        .bind(&l.idp.sub)
        .bind(l.expires_at)
        .bind(l.account)
        .execute(&mut *tx)
        .await?;
        Ok(tx.commit().await?)
    }

    async fn take_link(&self, token_hash: &[u8], p: Purpose, now: Time) -> Result<Link> {
        let row = sqlx::query(
            "DELETE FROM mail_links WHERE token_hash = $1 AND purpose = $2 AND expires_at > $3 \
             RETURNING token_hash, email, name, password_hash, expires_at, google_sub, \
             idp_issuer, idp_sub, account_id",
        )
        .bind(token_hash)
        .bind(p.as_str())
        .bind(now)
        .fetch_optional(&self.0)
        .await?;
        link(row, p)
    }

    async fn put_guest(&self, id: Uuid, token_hash: &[u8], now: Time, before: Time) -> Result<()> {
        let mut tx = self.0.begin().await?;
        let old = sqlx::query("DELETE FROM guests WHERE seen_at <= $1").bind(before);
        old.execute(&mut *tx).await?;
        sqlx::query("INSERT INTO guests (id, token_hash, seen_at) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(token_hash)
            .bind(now)
            .execute(&mut *tx)
            .await?;
        Ok(tx.commit().await?)
    }

    async fn guest(&self, token_hash: &[u8], now: Time, before: Time) -> Result<Uuid> {
        let id = sqlx::query_scalar(
            "UPDATE guests SET seen_at = $2 WHERE token_hash = $1 AND seen_at > $3 RETURNING id",
        )
        .bind(token_hash)
        .bind(now)
        .bind(before)
        .fetch_optional(&self.0)
        .await?;
        id.ok_or_else(|| refusal(Kind::NotFound, "there is no such guest"))
    }
}
