//! What idp-kit keeps.

use std::sync::Arc;

use idp_kit::KeyStore;
use idp_kit::guard::StoreError;
use katalab_core::kernel::Error;
use sqlx::PgPool;

use crate::seal::Sealer;

/// Keeps one text of idp-kit, sealed: the connection holds a private key, and what the kit
/// knows of sessions, names and addresses. It is what the kit asks for.
#[derive(Clone)]
pub struct StateStore {
    pool: PgPool,
    sealer: Arc<Sealer>,
    name: String,
}

impl StateStore {
    /// Returns a store for the text with this name.
    pub fn new(pool: PgPool, sealer: Arc<Sealer>, name: &str) -> StateStore {
        let name = name.to_owned();
        StateStore { pool, sealer, name }
    }

    fn open(&self, value: Option<Vec<u8>>) -> Result<Option<String>, StoreError> {
        let Some(value) = value else { return Ok(None) };
        let wrong = |e: Error| format!("idp_state {:?}: {e}", self.name);
        let text = self.sealer.open(&self.name, &value).map_err(wrong)?;
        Ok(Some(String::from_utf8(text)?))
    }
}

impl KeyStore for StateStore {
    async fn load(&self) -> Result<Option<String>, StoreError> {
        let value = sqlx::query_scalar("SELECT value FROM idp_state WHERE name = $1");
        self.open(value.bind(&self.name).fetch_optional(&self.pool).await?)
    }

    /// It compares what is inside: sealed twice, one text looks like two.
    async fn swap(&self, before: Option<&str>, after: &str) -> Result<bool, StoreError> {
        let sealed = self.sealer.seal(&self.name, after.as_bytes());
        let Some(before) = before else {
            let done = sqlx::query(
                "INSERT INTO idp_state (name, value) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            );
            let done = done.bind(&self.name).bind(sealed).execute(&self.pool);
            return Ok(done.await?.rows_affected() == 1);
        };
        let mut tx = self.pool.begin().await?;
        let there = sqlx::query_scalar("SELECT value FROM idp_state WHERE name = $1 FOR UPDATE");
        let there = self.open(there.bind(&self.name).fetch_optional(&mut *tx).await?)?;
        if there.as_deref() != Some(before) {
            return Ok(false);
        }
        sqlx::query("UPDATE idp_state SET value = $2 WHERE name = $1")
            .bind(&self.name)
            .bind(sealed)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(true)
    }
}
