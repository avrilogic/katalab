//! Remembers in PostgreSQL how far the answers have been read.

use katalab_core::kernel::{Result, async_trait};
use katalab_core::report;
use sqlx::PgPool;

pub struct Store(pub PgPool);

#[async_trait]
impl report::Store for Store {
    async fn cursor(&self) -> Result<i64> {
        let cursor = sqlx::query_scalar("SELECT cursor FROM report_feed");
        Ok(cursor.fetch_one(&self.0).await?)
    }

    async fn save_cursor(&self, cursor: i64) -> Result<()> {
        let save = sqlx::query("UPDATE report_feed SET cursor = $1").bind(cursor);
        save.execute(&self.0).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use report::Store as _;

    use super::*;
    use crate::db::testdb;

    #[tokio::test]
    async fn cursor() {
        testdb::with(async |pool| {
            let s = Store(pool);
            assert_eq!(s.cursor().await.unwrap(), 0);
            s.save_cursor(42).await.unwrap();
            assert_eq!(s.cursor().await.unwrap(), 42);
        })
        .await;
    }
}
