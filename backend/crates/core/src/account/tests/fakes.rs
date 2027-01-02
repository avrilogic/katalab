//! A small town: a store in memory, and an idp, a Google and a mailbox that do what the
//! tests say.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::super::*;
use crate::kernel::{Duration, Error, Kind, Result, Time, Uuid, async_trait, fault, refusal};

pub const ISSUER: &str = "https://id.example.org";
pub const PASSWORD: &str = "a long password";

/// Ada's or whose it is, without any way in.
pub fn account(email: &str) -> Account {
    Account {
        id: Uuid::from_u128(1),
        email: email.into(),
        name: "Ada".into(),
        password_hash: String::new(),
        google_sub: String::new(),
        idp: Subject::default(),
        kept_by: String::new(),
        admin: false,
        created_at: Time::UNIX_EPOCH,
        ends_at: None,
        held_at: None,
    }
}

pub fn subject(sub: &str) -> Subject {
    Subject {
        issuer: ISSUER.into(),
        sub: sub.into(),
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct Town {
    pub s: Service,
    pub store: Arc<Memory>,
    pub line: Arc<FakeLine>,
    pub mail: Arc<Mailbox>,
    pub news: Arc<Paper>,
    /// How many passwords were checked.
    pub checks: Arc<AtomicU64>,
    seconds: Arc<AtomicU64>,
}

impl Town {
    pub async fn new() -> Town {
        let store = Arc::new(Memory::default());
        let line = Arc::new(FakeLine::default());
        let (mail, news) = (Arc::new(Mailbox::default()), Arc::new(Paper::default()));
        let seconds = Arc::new(AtomicU64::new(1000));
        let (clock, ids) = (seconds.clone(), AtomicU64::new(100));
        let secrets = Plain::default();
        let checks = secrets.checks.clone();
        let mut s = Service::new(
            store.clone(),
            Arc::new(secrets),
            Arc::new(move || at(&clock)),
            Arc::new(move || Uuid::from_u128(ids.fetch_add(1, Ordering::Relaxed).into())),
        )
        .await;
        s.options.url = "https://katalab.test".into();
        s.mailer = Some(mail.clone());
        s.news = Some(news.clone());
        s.google = Some(Arc::new(FakeGoogle));
        s.line = Some(line.clone());
        s.line_from = LineFrom::Page;
        Town {
            s,
            store,
            line,
            mail,
            news,
            checks,
            seconds,
        }
    }

    pub fn now(&self) -> Time {
        at(&self.seconds)
    }

    pub fn later(&self, by: Duration) {
        self.seconds
            .fetch_add(by.whole_seconds().unsigned_abs(), Ordering::Relaxed);
    }

    /// Somebody with an account here and [`PASSWORD`], signed in.
    pub async fn member(&self, email: &str) -> Caller {
        let (mut a, _) = self.s.create(email, "Somebody", false, "").await.unwrap();
        a.password_hash = format!("hash of {PASSWORD}");
        *self.store.rows().accounts.last_mut().unwrap() = a.clone();
        let (_, token) = self.s.start(a, "").await.unwrap();
        self.s.authenticate(&token).await.unwrap()
    }
}

fn at(seconds: &AtomicU64) -> Time {
    Time::UNIX_EPOCH + std::time::Duration::from_secs(seconds.load(Ordering::Relaxed))
}

/// Secrets that say what they are.
#[derive(Default)]
struct Plain {
    made: AtomicU64,
    checks: Arc<AtomicU64>,
}

#[async_trait]
impl Secrets for Plain {
    async fn hash_password(&self, password: &str) -> String {
        format!("hash of {password}")
    }
    async fn verify_password(&self, hash: &str, password: &str) -> bool {
        self.checks.fetch_add(1, Ordering::Relaxed);
        tokio::task::yield_now().await; // it takes a while
        hash == format!("hash of {password}")
    }
    fn new_password(&self) -> String {
        format!("password {}", self.made.fetch_add(1, Ordering::Relaxed))
    }
    fn new_token(&self) -> String {
        format!("token{}", self.made.fetch_add(1, Ordering::Relaxed))
    }
    fn hash_token(&self, token: &str) -> Vec<u8> {
        format!("hash of {token}").into_bytes()
    }
    fn new_code(&self) -> String {
        "ABCDEFGH23".into()
    }
}

#[derive(Default)]
pub struct Mailbox {
    letters: Mutex<Vec<Letter>>,
    pub down: AtomicBool,
}

impl Mailbox {
    pub fn last(&self) -> Letter {
        lock(&self.letters).last().cloned().unwrap()
    }
}

#[async_trait]
impl Mailer for Mailbox {
    async fn send(&self, l: &Letter) -> Result<()> {
        if self.down.load(Ordering::Relaxed) {
            return Err(fault("no answer"));
        }
        lock(&self.letters).push(l.clone());
        Ok(())
    }
}

#[derive(Default)]
pub struct Paper(Mutex<Vec<What>>);

impl Paper {
    pub fn whats(&self) -> Vec<What> {
        lock(&self.0).clone()
    }
}

#[async_trait]
impl News for Paper {
    async fn tell(&self, h: Happened) {
        assert_eq!(h.account.is_none(), h.what == What::Held);
        lock(&self.0).push(h.what);
    }
}

/// Google knows whoever the code names.
struct FakeGoogle;

#[async_trait]
impl Google for FakeGoogle {
    async fn begin(&self) -> Result<(String, Attempt)> {
        Ok(("https://google.test".into(), Attempt::default()))
    }
    async fn finish(&self, _: &Attempt, _: &str, code: &str) -> Result<Identity> {
        Ok(Identity {
            sub: format!("google {code}"),
            email: code.into(),
            name: "Somebody".into(),
            verified: true,
            hosted_domain: String::new(),
        })
    }
}

/// An idp, where the answer names who comes back, and whether they say yes.
pub struct FakeLine {
    state: Mutex<IdpState>,
    seen: Mutex<Seen>,
}

pub struct IdpState {
    pub issuer: String,
    pub is: Is,
    pub problem: Option<Problem>,
    pub elsewhere: bool,
    pub shown: Option<(String, String)>,
    wish: Option<Wish>,
}

#[derive(Clone, Default)]
pub struct Seen {
    pub typed: usize,
    pub forgotten: Vec<String>,
}

impl Default for FakeLine {
    fn default() -> FakeLine {
        FakeLine {
            state: Mutex::new(IdpState {
                issuer: ISSUER.into(),
                is: Is::Goes,
                problem: None,
                elsewhere: false,
                shown: None,
                wish: None,
            }),
            seen: Mutex::default(),
        }
    }
}

impl FakeLine {
    pub fn set(&self, change: impl FnOnce(&mut IdpState)) {
        change(&mut lock(&self.state));
    }
    pub fn seen(&self) -> Seen {
        lock(&self.seen).clone()
    }
    fn standing(&self) -> Standing {
        let is = lock(&self.state).is;
        Standing {
            is,
            sensitive: is == Is::Goes,
        }
    }
}

fn person(name: &str, agreed: Option<Wish>) -> Person {
    Person {
        subject: subject(name),
        email: format!("{name}@example.test"),
        name: format!("{}{}", name[..1].to_uppercase(), &name[1..]),
        sid: format!("sid-{name}"),
        agreed,
    }
}

#[async_trait]
impl Line for FakeLine {
    fn state(&self) -> Connection {
        Connection::default()
    }
    fn there(&self) -> Option<There> {
        let issuer = lock(&self.state).issuer.clone();
        (!issuer.is_empty()).then(|| There {
            issuer,
            label: "idp".into(),
        })
    }
    async fn connect(&self, _: &str) -> Result<Connection> {
        Ok(Connection::default())
    }
    async fn try_again(&self) -> Result<Connection> {
        Ok(Connection::default())
    }
    async fn begin(&self, e: &Errand) -> Result<(String, String)> {
        lock(&self.state).wish = Some(e.wish);
        Ok(("https://id.example.org/go".into(), "{}".into()))
    }
    async fn finish(&self, _: &str, answer: &str) -> Result<Person> {
        if answer == "fault" {
            return Err(fault("something else"));
        }
        let wish = lock(&self.state).wish;
        Ok(match answer.strip_suffix(" yes") {
            Some(name) => person(name, wish),
            None => person(answer, None),
        })
    }
    async fn sign_in(&self, t: &Typing) -> Result<Typed> {
        lock(&self.seen).typed += 1;
        let state = lock(&self.state);
        if let Some(problem) = state.problem {
            return Err(problem.into());
        }
        Ok(match state.elsewhere {
            true => Typed::Elsewhere {
                address: "https://id.example.org/go".into(),
                trip: "{}".into(),
            },
            false => Typed::Who(person(t.email.split('@').next().unwrap(), None)),
        })
    }
    async fn change_password(&self, _: &Change) -> Result<Option<String>> {
        Ok(Some("https://id.example.org/password".into()))
    }
    async fn session(&self, _: &str) -> Standing {
        self.standing()
    }
    async fn account(&self, _: &str) -> Standing {
        self.standing()
    }
    async fn session_ends(&self, _: &str) -> Standing {
        self.standing()
    }
    async fn account_ends(&self, _: &str) -> Standing {
        self.standing()
    }
    fn shown(&self, _: &str) -> Option<(String, String)> {
        lock(&self.state).shown.clone()
    }
    fn heard(&self) -> bool {
        true
    }
    async fn forget(&self, sid: &str) {
        lock(&self.seen).forgotten.push(sid.into());
    }
    fn changed(&self) {}
}

/// The rows, without what the database refuses by itself.
#[derive(Default)]
pub struct Memory(Mutex<Rows>);

#[derive(Default)]
pub struct Rows {
    pub accounts: Vec<Account>,
    pub sessions: Vec<Session>,
    links: Vec<Link>,
    ways: Vec<Way>,
    guests: HashMap<Vec<u8>, (Uuid, Time)>,
    gone: Vec<Time>,
    /// Somebody else connects it in the last moment.
    pub google_is_taken: bool,
}

fn none() -> Error {
    refusal(Kind::NotFound, "there is none")
}

fn exists() -> Error {
    refusal(Kind::Exists, "there is one already")
}

impl Memory {
    pub fn rows(&self) -> MutexGuard<'_, Rows> {
        lock(&self.0)
    }
}

impl Rows {
    fn find(&self, is: impl Fn(&Account) -> bool) -> Result<Account> {
        self.accounts
            .iter()
            .find(|a| is(a))
            .cloned()
            .ok_or_else(none)
    }
    fn change(&mut self, id: Uuid, change: impl FnOnce(&mut Account)) {
        if let Some(a) = self.accounts.iter_mut().find(|a| a.id == id) {
            change(a);
        }
    }
    /// Ends the sessions of an account except one and returns what they hung on.
    fn end(&mut self, id: Uuid, keep: Option<&[u8]>) -> Vec<String> {
        let ends = |s: &mut Session| s.account_id == id && keep != Some(&s.token_hash[..]);
        let ended = self.sessions.extract_if(.., ends);
        ended.map(|s| s.sid).filter(|sid| !sid.is_empty()).collect()
    }
    fn hang(&mut self, keep: Option<&[u8]>, sid: &str) {
        for s in &mut self.sessions {
            if keep == Some(&s.token_hash[..]) {
                s.sid = sid.into();
            }
        }
    }
    fn kept_here(&self, email: &str) -> bool {
        self.accounts
            .iter()
            .any(|a| a.email == email && a.kept_by.is_empty())
    }
}

#[async_trait]
impl Store for Memory {
    async fn insert(&self, a: &Account) -> Result<()> {
        let mut rows = self.rows();
        if rows.kept_here(&a.email) {
            return Err(exists());
        }
        rows.accounts.push(a.clone());
        Ok(())
    }
    async fn by_email(&self, email: &str) -> Result<Vec<Account>> {
        let all = self.rows().accounts.clone();
        Ok(all.into_iter().filter(|a| a.email == email).collect())
    }
    async fn by_session(&self, token_hash: &[u8], now: Time) -> Result<Visit> {
        let rows = self.rows();
        let s = rows
            .sessions
            .iter()
            .find(|s| s.token_hash == token_hash && s.expires_at > now)
            .ok_or_else(none)?;
        Ok(Visit {
            account: rows.find(|a| a.id == s.account_id)?,
            sid: s.sid.clone(),
            since: s.created_at,
        })
    }
    async fn list(&self) -> Result<Vec<Account>> {
        Ok(self.rows().accounts.clone())
    }
    async fn by_id(&self, id: Uuid) -> Result<Account> {
        self.rows().find(|a| a.id == id)
    }
    async fn start_session(&self, s: &Session) -> Result<()> {
        self.rows().sessions.push(s.clone());
        Ok(())
    }
    async fn end_session(&self, token_hash: &[u8]) -> Result<()> {
        self.rows().sessions.retain(|s| s.token_hash != token_hash);
        Ok(())
    }
    async fn set_password(&self, id: Uuid, hash: &str, keep: Option<&[u8]>) -> Result<Vec<String>> {
        let mut rows = self.rows();
        rows.change(id, |a| a.password_hash = hash.into());
        Ok(rows.end(id, keep))
    }
    async fn by_google(&self, sub: &str) -> Result<Account> {
        self.rows().find(|a| a.google_sub == sub)
    }
    async fn link_google(&self, id: Uuid, sub: &str) -> Result<()> {
        let mut rows = self.rows();
        if rows.google_is_taken {
            return Err(exists());
        }
        rows.change(id, |a| a.google_sub = sub.into());
        Ok(())
    }
    async fn unlink_google(&self, id: Uuid) -> Result<Vec<String>> {
        let mut rows = self.rows();
        rows.change(id, |a| a.google_sub.clear());
        Ok(rows.end(id, None))
    }
    async fn by_idp(&self, who: &Subject) -> Result<Account> {
        self.rows().find(|a| a.idp == *who)
    }
    async fn link_idp(&self, id: Uuid, who: &Subject, s: Option<&Session>) -> Result<()> {
        let mut rows = self.rows();
        let theirs = rows.find(|a| a.id == id)?;
        if !theirs.idp.is_nobody() || rows.find(|a| a.idp == *who).is_ok() {
            return Err(exists());
        }
        rows.change(id, |a| a.idp = who.clone());
        rows.sessions.extend(s.cloned());
        Ok(())
    }
    async fn unlink_idp(&self, id: Uuid, keep: &[u8]) -> Result<Vec<String>> {
        let mut rows = self.rows();
        rows.change(id, |a| a.idp = Subject::default());
        rows.hang(Some(keep), "");
        Ok(rows.end(id, Some(keep)))
    }
    async fn linked_with(&self, issuer: &str) -> Result<Vec<Account>> {
        let all = self.rows().accounts.clone();
        Ok(all.into_iter().filter(|a| a.idp.issuer == issuer).collect())
    }
    async fn other_admins(&self, id: Uuid) -> Result<u64> {
        let goes_on = |a: &&Account| a.ends_at.is_none() && a.held_at.is_none();
        let rows = self.rows();
        let others = rows.accounts.iter().filter(|a| a.admin && a.id != id);
        Ok(others.filter(goes_on).count() as u64)
    }
    async fn delete(&self, a: &Account, gone: Option<Time>) -> Result<Vec<String>> {
        let mut rows = self.rows();
        rows.accounts.retain(|other| other.id != a.id);
        rows.gone.extend(gone);
        Ok(rows.end(a.id, None))
    }
    async fn forget_ways_of(&self, who: &Subject) -> Result<()> {
        let theirs = |w: &Way| w.person.as_ref().is_some_and(|p| p.subject == *who);
        self.rows().ways.retain(|w| !theirs(w));
        Ok(())
    }
    async fn separate(&self, who: &Subject) -> Result<()> {
        let mut rows = self.rows();
        let a = rows.find(|a| a.idp == *who)?;
        rows.change(a.id, |a| a.idp = Subject::default());
        rows.sessions
            .retain(|s| s.account_id != a.id || s.sid.is_empty());
        Ok(())
    }
    async fn hold(&self, id: Uuid, now: Time) -> Result<()> {
        self.rows().change(id, |a| a.held_at = Some(now));
        Ok(())
    }
    async fn departures(&self, since: Time) -> Result<Departures> {
        let mut rows = self.rows();
        rows.gone.retain(|at| *at > since);
        Ok(Departures {
            gone: rows.gone.len(),
            held: rows.accounts.iter().filter(|a| a.held_at.is_some()).count(),
        })
    }
    async fn join(&self, a: &Account, s: &Session) -> Result<()> {
        let mut rows = self.rows();
        if rows.find(|other| other.idp == a.idp).is_ok() {
            return Err(exists());
        }
        rows.accounts.push(a.clone());
        rows.sessions.push(s.clone());
        Ok(())
    }
    async fn call_as(&self, a: &Account) -> Result<()> {
        self.rows().change(a.id, |old| {
            old.email = a.email.clone();
            old.name = a.name.clone();
        });
        Ok(())
    }
    async fn hand_over(&self, id: Uuid, who: &Person, keep: &[u8]) -> Result<Vec<String>> {
        let mut rows = self.rows();
        rows.change(id, |a| {
            a.password_hash.clear();
            a.idp = who.subject.clone();
            a.kept_by = who.subject.issuer.clone();
        });
        rows.hang(Some(keep), &who.sid);
        Ok(rows.end(id, Some(keep)))
    }
    async fn take_back(&self, a: &Account, hash: &str, keep: Option<&[u8]>) -> Result<Vec<String>> {
        let mut rows = self.rows();
        if rows.kept_here(&a.email) {
            return Err(exists());
        }
        rows.change(a.id, |a| {
            a.password_hash = hash.into();
            a.idp = Subject::default();
            a.kept_by.clear();
        });
        rows.hang(keep, "");
        Ok(rows.end(a.id, keep))
    }
    async fn forget_idp(&self) -> Result<()> {
        self.rows().sessions.retain(|s| s.sid.is_empty());
        Ok(())
    }
    async fn count_kept_here(&self) -> Result<u64> {
        let rows = self.rows();
        Ok(rows
            .accounts
            .iter()
            .filter(|a| a.kept_by.is_empty())
            .count() as u64)
    }
    async fn keep_way(&self, w: &Way, _: Time) -> Result<()> {
        self.rows().ways.push(w.clone());
        Ok(())
    }
    async fn way_by_token(&self, token_hash: &[u8], now: Time) -> Result<Way> {
        let fits = |w: &&Way| w.token_hash == token_hash && w.expires_at > now;
        self.rows().ways.iter().find(fits).cloned().ok_or_else(none)
    }
    async fn take_way(&self, token_hash: &[u8], now: Time) -> Result<Way> {
        let fits = |w: &mut Way| w.token_hash == token_hash && w.expires_at > now;
        self.rows()
            .ways
            .extract_if(.., fits)
            .next()
            .ok_or_else(none)
    }
    async fn put_link(&self, l: &Link, _: Time) -> Result<()> {
        self.rows().links.push(l.clone());
        Ok(())
    }
    async fn take_link(&self, token_hash: &[u8], p: Purpose, now: Time) -> Result<Link> {
        let fits =
            |l: &mut Link| l.token_hash == token_hash && l.purpose == p && l.expires_at > now;
        self.rows()
            .links
            .extract_if(.., fits)
            .next()
            .ok_or_else(none)
    }
    async fn put_guest(&self, id: Uuid, token_hash: &[u8], now: Time, _: Time) -> Result<()> {
        self.rows().guests.insert(token_hash.into(), (id, now));
        Ok(())
    }
    async fn guest(&self, token_hash: &[u8], _: Time, before: Time) -> Result<Uuid> {
        match self.rows().guests.get(token_hash) {
            Some((id, seen)) if *seen > before => Ok(*id),
            _ => Err(none()),
        }
    }
}
