//! Translates between the rows and the core, and holds the statements that more than one
//! method of the store runs.

use katalab_core::account::{Account, Link, Person, Purpose, Session, Subject, Visit, Way, Wish};
use katalab_core::kernel::{Error, Kind, Result, Time, Uuid, fault, refusal};
use serde::{Deserialize, Serialize};
use sqlx::postgres::{PgQueryResult, PgRow};
use sqlx::{PgConnection, Row};

macro_rules! select_account {
    ($rest:literal) => {
        select_account!("", $rest)
    };
    ($more:literal, $rest:literal) => {
        concat!(
            "SELECT a.id, a.email, a.name, a.password_hash, a.is_admin, a.created_at, \
             a.google_sub, a.idp_issuer, a.idp_sub, a.kept_by, a.ends_at, a.held_at",
            $more,
            " FROM accounts a ",
            $rest
        )
    };
}
pub(super) use select_account;

/// JSON goes in and comes out as text: sqlx needs no feature for it.
macro_rules! way_columns {
    () => {
        "token_hash, wish, account_id, session_hash, next, trip::text AS trip, \
         person::text AS person, expires_at"
    };
}
pub(super) use way_columns;

fn account(r: &PgRow) -> Result<Account> {
    let text = |column| Ok::<String, Error>(r.try_get::<Option<_>, _>(column)?.unwrap_or_default());
    Ok(Account {
        id: r.try_get("id")?,
        email: r.try_get("email")?,
        name: r.try_get("name")?,
        password_hash: r.try_get("password_hash")?,
        google_sub: text("google_sub")?,
        idp: Subject {
            issuer: text("idp_issuer")?,
            sub: text("idp_sub")?,
        },
        kept_by: r.try_get("kept_by")?,
        admin: r.try_get("is_admin")?,
        created_at: r.try_get("created_at")?,
        ends_at: r.try_get("ends_at")?,
        held_at: r.try_get("held_at")?,
    })
}

pub(super) fn accounts(rows: Vec<PgRow>) -> Result<Vec<Account>> {
    rows.iter().map(account).collect()
}

pub(super) fn no_account() -> Error {
    refusal(Kind::NotFound, "there is no such account")
}

pub(super) fn found(row: Option<PgRow>) -> Result<Account> {
    account(&row.ok_or_else(no_account)?)
}

pub(super) fn visit(row: Option<PgRow>) -> Result<Visit> {
    let r = row.ok_or_else(no_account)?;
    Ok(Visit {
        account: account(&r)?,
        sid: r.try_get("sid")?,
        since: r.try_get("since")?,
    })
}

pub(super) fn link(row: Option<PgRow>, purpose: Purpose) -> Result<Link> {
    let r = row.ok_or_else(|| refusal(Kind::NotFound, "there is no such link"))?;
    Ok(Link {
        token_hash: r.try_get("token_hash")?,
        purpose,
        email: r.try_get("email")?,
        account: r.try_get("account_id")?,
        name: r.try_get("name")?,
        password_hash: r.try_get("password_hash")?,
        google_sub: r.try_get("google_sub")?,
        idp: Subject {
            issuer: r.try_get("idp_issuer")?,
            sub: r.try_get("idp_sub")?,
        },
        expires_at: r.try_get("expires_at")?,
    })
}

/// How somebody waits in idp_ways.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Waiting {
    issuer: String,
    sub: String,
    email: String,
    name: String,
    sid: String,
}

pub(super) fn person_to_json(who: &Person) -> Result<String> {
    Ok(serde_json::to_string(&Waiting {
        issuer: who.subject.issuer.clone(),
        sub: who.subject.sub.clone(),
        email: who.email.clone(),
        name: who.name.clone(),
        sid: who.sid.clone(),
    })?)
}

fn person(json: &str) -> Result<Person> {
    let who: Waiting = serde_json::from_str(json)?;
    Ok(Person {
        subject: Subject {
            issuer: who.issuer,
            sub: who.sub,
        },
        email: who.email,
        name: who.name,
        sid: who.sid,
        agreed: None,
    })
}

pub(super) fn way(row: Option<PgRow>) -> Result<Way> {
    let r = row.ok_or_else(|| refusal(Kind::NotFound, "there is no such way"))?;
    let wish: String = r.try_get("wish")?;
    let who: Option<String> = r.try_get("person")?;
    Ok(Way {
        token_hash: r.try_get("token_hash")?,
        wish: Wish::parse(&wish).ok_or_else(|| fault(format!("unknown wish {wish:?}")))?,
        account_id: r.try_get("account_id")?,
        session_hash: r.try_get("session_hash")?,
        next: r.try_get("next")?,
        trip: r.try_get("trip")?,
        person: who.as_deref().map(person).transpose()?,
        expires_at: r.try_get("expires_at")?,
    })
}

/// How many rows were written. If a value that must be unique is there already, it is what
/// `taken` says.
pub(super) fn free(
    done: std::result::Result<PgQueryResult, sqlx::Error>,
    taken: impl FnOnce() -> Error,
) -> Result<u64> {
    match done {
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => Err(taken()),
        done => Ok(done?.rows_affected()),
    }
}

/// An empty text is none.
fn or_null(s: &str) -> Option<&str> {
    Some(s).filter(|s| !s.is_empty())
}

async fn delete_ended_accounts(db: &mut PgConnection, now: Time) -> Result<()> {
    let ended = sqlx::query("DELETE FROM accounts WHERE ends_at <= $1").bind(now);
    ended.execute(db).await?;
    Ok(())
}

pub(super) async fn insert(db: &mut PgConnection, a: &Account) -> Result<()> {
    delete_ended_accounts(db, a.created_at).await?;
    let done = sqlx::query(
        "INSERT INTO accounts (id, email, name, password_hash, is_admin, created_at, \
         google_sub, idp_issuer, idp_sub, kept_by, ends_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(a.id)
    .bind(&a.email)
    .bind(&a.name)
    .bind(&a.password_hash)
    .bind(a.admin)
    .bind(a.created_at)
    .bind(or_null(&a.google_sub))
    .bind(or_null(&a.idp.issuer))
    .bind(or_null(&a.idp.sub))
    .bind(&a.kept_by)
    .bind(a.ends_at)
    .execute(db)
    .await;
    // Each of the three names somebody, and it may be another one than the address does.
    let taken = match &done {
        Err(sqlx::Error::Database(e)) => e.constraint().unwrap_or_default().to_owned(),
        _ => String::new(),
    };
    free(done, || match taken.as_str() {
        "accounts_google_sub_key" => google_taken(),
        "accounts_idp_key" => {
            let msg = "this account of the identity service is connected with another one here";
            refusal(Kind::Exists, msg)
        }
        _ => {
            let msg = format!("there is already an account for {}", a.email);
            refusal(Kind::Exists, msg)
        }
    })?;
    Ok(())
}

pub(super) fn google_taken() -> Error {
    let msg = "this Google account is connected with another account";
    refusal(Kind::Exists, msg)
}

/// Stores a session and forgets expired ones, and accounts that have ended.
pub(super) async fn start_session(db: &mut PgConnection, s: &Session) -> Result<()> {
    let expired = sqlx::query("DELETE FROM sessions WHERE expires_at <= $1").bind(s.created_at);
    expired.execute(&mut *db).await?;
    delete_ended_accounts(db, s.created_at).await?;
    sqlx::query(
        "INSERT INTO sessions (token_hash, account_id, created_at, expires_at, sid) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(&s.token_hash)
    .bind(s.account_id)
    .bind(s.created_at)
    .bind(s.expires_at)
    .bind(&s.sid)
    .execute(db)
    .await?;
    Ok(())
}

/// Ends the sessions of an account except `keep`, and returns those at idp that nothing
/// hangs on any more.
pub(super) async fn end_others(
    db: &mut PgConnection,
    id: Uuid,
    keep: &[u8],
) -> Result<Vec<String>> {
    let ended = sqlx::query_scalar(
        "DELETE FROM sessions WHERE account_id = $1 AND token_hash <> $2 RETURNING sid",
    );
    Ok(ended.bind(id).bind(keep).fetch_all(db).await?)
}

/// Lets a session hang on the one with this name at idp.
pub(super) async fn hang_session(db: &mut PgConnection, token: &[u8], sid: &str) -> Result<()> {
    let set = sqlx::query("UPDATE sessions SET sid = $2 WHERE token_hash = $1");
    set.bind(token).bind(sid).execute(db).await?;
    Ok(())
}

/// Stores what an account is called.
pub(super) async fn call_as(db: &mut PgConnection, a: &Account) -> Result<()> {
    let set = sqlx::query("UPDATE accounts SET email = $2, name = $3 WHERE id = $1");
    let set = set.bind(a.id).bind(&a.email).bind(&a.name);
    set.execute(db).await?;
    Ok(())
}

/// Locks an account that is still kept as it was.
pub(super) async fn lock_kept(db: &mut PgConnection, id: Uuid, by: &str) -> Result<Account> {
    let row = sqlx::query(select_account!("WHERE a.id = $1 FOR UPDATE")).bind(id);
    let a = found(row.fetch_optional(db).await?)?;
    if a.kept_by != by {
        let msg = "this account has moved in the meantime";
        return Err(refusal(Kind::Conflict, msg));
    }
    Ok(a)
}

/// Whoever it is (nobody: KataLab), there is no other password then, and nothing waits
/// because of idp.
pub(super) async fn set_keeper(
    db: &mut PgConnection,
    id: Uuid,
    who: &Subject,
    password_hash: &str,
) -> std::result::Result<PgQueryResult, sqlx::Error> {
    sqlx::query(
        "UPDATE accounts SET kept_by = $2, password_hash = $3, idp_issuer = $4, idp_sub = $5, \
         held_at = NULL WHERE id = $1",
    )
    .bind(id)
    .bind(&who.issuer)
    .bind(password_hash)
    .bind(or_null(&who.issuer))
    .bind(or_null(&who.sub))
    .execute(db)
    .await
}

/// Those that ask somebody something know their name and address, and perhaps no account.
pub(super) async fn forget_ways_of(db: &mut PgConnection, who: &Subject) -> Result<()> {
    let ways = sqlx::query(
        "DELETE FROM idp_ways WHERE person ->> 'issuer' = $1 AND person ->> 'sub' = $2",
    );
    ways.bind(&who.issuer).bind(&who.sub).execute(db).await?;
    Ok(())
}
