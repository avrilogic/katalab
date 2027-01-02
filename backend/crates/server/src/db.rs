//! Opens the PostgreSQL pool and applies the embedded migrations.

use std::sync::LazyLock;
use std::time::Duration;

use katalab_core::kernel::{Kind, Result, refusal};
use sqlx::migrate::Migrator;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{PgPool, Postgres, Transaction};

/// Connects and brings the database up to date. An applied file of
/// migrations/ is never edited; a change is a new one.
pub async fn open(url: &str) -> Result<PgPool> {
    let options: PgConnectOptions = url.parse().map_err(|_| {
        refusal(
            Kind::Invalid,
            "KATALAB_DATABASE_URL is not a PostgreSQL address",
        )
    })?;
    connect(options).await
}

async fn connect(options: PgConnectOptions) -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(options)
        .await?;
    take_over(&pool).await?;
    MIGRATIONS.run(&pool).await?;
    Ok(pool)
}

/// A step in which more than one module writes something down: all of it counts, or nothing.
/// Only the adapters for PostgreSQL look inside.
pub struct Step(pub(crate) Transaction<'static, Postgres>);

/// The files, built in. A program that is older than the database starts all the same: the image of
/// the version before is the way back, and it does not know the newest files.
static MIGRATIONS: LazyLock<Migrator> = LazyLock::new(|| {
    let mut all = sqlx::migrate!();
    all.set_ignore_missing(true);
    all
});

/// The first version of this service kept its own list of what it had done. Its files are the
/// same as the first ones here, so they count as applied. The list stays: that version finds
/// its way with it, should somebody go back to it. This can go once every installation has run
/// it (docu/updates.md).
async fn take_over(pool: &PgPool) -> Result<()> {
    let there = "SELECT to_regclass('schema_migrations') IS NOT NULL";
    if !sqlx::query_scalar(there).fetch_one(pool).await? {
        return Ok(());
    }
    let last = "SELECT max(version)::bigint FROM schema_migrations";
    let last: Option<i64> = sqlx::query_scalar(last).fetch_one(pool).await?;
    if last.is_some() {
        MIGRATIONS.skip(pool, last).await?;
    }
    Ok(())
}

#[cfg(test)]
pub mod testdb {
    //! Gives each test its own PostgreSQL schema with the migrations applied.

    use sqlx::{AssertSqlSafe, Connection, PgConnection};
    use uuid::Uuid;

    use super::*;

    /// The test database of compose.yml.
    const DEFAULT_URL: &str =
        "postgres://katalab:katalab@127.0.0.1:5436/katalab_test?sslmode=disable";

    /// Runs `test` on a fresh schema and drops it afterwards. Without a
    /// database the test is skipped, unless KATALAB_TEST_REQUIRE_DB=1 (CI).
    pub async fn with<F: Future<Output = ()>>(test: impl FnOnce(PgPool) -> F) {
        on_schema(false, test).await;
    }

    async fn on_schema<F: Future<Output = ()>>(empty: bool, test: impl FnOnce(PgPool) -> F) {
        let url =
            std::env::var("KATALAB_TEST_DATABASE_URL").unwrap_or_else(|_| DEFAULT_URL.to_owned());
        let mut admin = match PgConnection::connect(&url).await {
            Ok(c) => c,
            Err(e) if std::env::var("KATALAB_TEST_REQUIRE_DB").as_deref() == Ok("1") => {
                panic!("test database: {e}")
            }
            Err(e) => {
                eprintln!(
                    "skipped, no test database ({e}); start it with `docker compose up -d db`"
                );
                return;
            }
        };
        let schema = format!("t_{}", Uuid::now_v7().simple());
        let sql = format!("CREATE SCHEMA {schema}");
        sqlx::query(AssertSqlSafe(sql))
            .execute(&mut admin)
            .await
            .unwrap();

        let options: PgConnectOptions = url.parse().unwrap();
        let options = options.options([("search_path", schema.as_str())]);
        let pool = match empty {
            true => PgPool::connect_with(options).await.unwrap(),
            false => connect(options).await.unwrap_or_else(|e| panic!("{e}")),
        };
        test(pool.clone()).await;
        pool.close().await;

        let sql = format!("DROP SCHEMA {schema} CASCADE");
        sqlx::query(AssertSqlSafe(sql))
            .execute(&mut admin)
            .await
            .unwrap();
    }

    /// A database of the first version of this service is taken over as it is, and that version
    /// still finds its way in it.
    #[tokio::test]
    async fn the_first_version() {
        on_schema(true, async |pool| {
            let run = async |sql: &str| {
                let sql = sqlx::raw_sql(AssertSqlSafe(sql.to_owned()));
                sql.execute(&pool).await.unwrap();
            };
            for m in MIGRATIONS.iter().take_while(|m| m.version <= 17) {
                run(m.sql.as_str()).await;
            }
            run(
                "CREATE TABLE schema_migrations (version integer PRIMARY KEY, \
                 applied_at timestamptz NOT NULL DEFAULT now())",
            )
            .await;
            run("INSERT INTO schema_migrations (version) SELECT generate_series(1, 17)").await;
            for _ in 0..2 {
                take_over(&pool).await.unwrap();
                MIGRATIONS.run(&pool).await.unwrap();
            }
            let count = async |sql: &'static str| -> i64 {
                sqlx::query_scalar(sql).fetch_one(&pool).await.unwrap()
            };
            let ours = count("SELECT count(*) FROM _sqlx_migrations WHERE success").await;
            assert_eq!(ours, MIGRATIONS.iter().count().cast_signed() as i64);
            assert_eq!(count("SELECT count(*) FROM schema_migrations").await, 17);
        })
        .await;
    }

    /// A program starts on the database of a newer version: that is the way back.
    #[tokio::test]
    async fn the_way_back() {
        with(async |pool| {
            let newer = "INSERT INTO _sqlx_migrations \
                 (version, description, success, checksum, execution_time) \
                 VALUES (9999, 'of a newer version', true, ''::bytea, 0)";
            sqlx::query(newer).execute(&pool).await.unwrap();
            MIGRATIONS.run(&pool).await.unwrap();
        })
        .await;
    }
}
