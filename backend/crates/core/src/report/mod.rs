//! Passes bug reports, ideas and questions on to the operator's inbox (postgate) and brings
//! the answers back. It keeps nothing of what people write.

mod quota;

use std::sync::Arc;

use quota::{Limit, Quota};

use crate::kernel::{Actor, Clock, Kind as Why, Result, Uuid, async_trait, refusal};

/// Kind of a report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Bug,
    Idea,
    Question,
}

// Limits. A value over its limit is refused, not cut, so that the person sees what is missing.
pub const MAX_TITLE: usize = 200;
pub const MAX_TEXT: usize = 10_000;
pub const MAX_CONTACT: usize = 200;
pub const MAX_DETAIL: usize = 500;
/// The screenshot has to fit into a call of 1 MiB as base64.
pub const MAX_SCREENSHOT: usize = 600 << 10;

const PER_HOUR_MEMBER: usize = 10;
/// Guests count by network address, and all of them together, so that nobody fills the inbox
/// from many addresses.
const PER_HOUR_GUEST: usize = 3;
const PER_HOUR_GUESTS: usize = 30;

/// What a person writes, and what the page adds if they agree.
#[derive(Clone, Debug, Default)]
pub struct Report {
    /// Makes a retry of the same report safe.
    pub request_id: Uuid,
    /// None: they did not choose, which is refused.
    pub kind: Option<Kind>,
    pub title: String,
    pub text: String,
    /// How to reach a guest who wants an answer.
    pub contact: String,
    pub page: String,
    pub exercise: String,
    pub last_result: String,
    pub agent: String,
    pub screenshot: Vec<u8>,
    /// The account, none for a guest; the service sets it.
    pub reporter: Option<Uuid>,
}

/// News about a report.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Update {
    pub cursor: i64,
    pub number: i32,
    /// What [`Report::reporter`] was, empty for a guest.
    pub reporter: String,
    /// What the operator wrote; empty if only the state has changed.
    pub text: String,
}

/// Where the reports go.
#[async_trait]
pub trait Inbox: Send + Sync {
    /// Returns the number of the report. Unavailable: try again later; Invalid: the inbox
    /// refuses this report.
    async fn submit(&self, r: &Report) -> Result<i32>;
    /// What came after the cursor, oldest first.
    async fn updates(&self, after: i64) -> Result<Vec<Update>>;
}

/// Remembers how far the updates have been read.
#[async_trait]
pub trait Store: Send + Sync {
    async fn cursor(&self) -> Result<i64>;
    async fn save_cursor(&self, cursor: i64) -> Result<()>;
}

/// Tells a member of an answer. The same one can come twice. An account that is gone is no
/// error.
#[async_trait]
pub trait News: Send + Sync {
    async fn answered(&self, account: Uuid, u: &Update) -> Result<()>;
}

/// Takes reports and delivers answers.
pub struct Service {
    /// None if the operator has none.
    pub inbox: Option<Arc<dyn Inbox>>,
    pub store: Arc<dyn Store>,
    pub news: Arc<dyn News>,
    pub now: Clock,
    quota: Quota,
}

impl Service {
    /// A service without an inbox.
    pub fn new(store: Arc<dyn Store>, news: Arc<dyn News>, now: Clock) -> Service {
        Service {
            inbox: None,
            store,
            news,
            now,
            quota: Quota::default(),
        }
    }

    /// Passes a report on and returns its number. `client` is the network address of the
    /// caller.
    pub async fn submit(&self, actor: &Actor, client: &str, r: Report) -> Result<i32> {
        let Some(inbox) = &self.inbox else {
            return Err(refusal(
                Why::Precondition,
                "this installation takes no reports",
            ));
        };
        let mut r = clean(r)?;
        let limits: Vec<Limit> = if actor.guest {
            vec![
                (format!("guest {client}"), PER_HOUR_GUEST),
                ("guests".into(), PER_HOUR_GUESTS),
            ]
        } else {
            r.reporter = Some(actor.id);
            r.contact.clear();
            vec![(format!("member {}", actor.id), PER_HOUR_MEMBER)]
        };
        if !self.quota.take(&limits, (self.now)()) {
            let most = limits[0].1;
            return Err(refusal(
                Why::Exhausted,
                format!("at most {most} reports an hour; try again later"),
            ));
        }
        inbox.submit(&r).await
    }

    /// Brings the answers since the last time to the members who reported. Guests left an
    /// address if they wanted one, which the operator sees. One that did not get everywhere
    /// comes again at the next call; until then the ones after it wait, so that none is lost.
    pub async fn deliver(&self) -> Result<()> {
        let Some(inbox) = &self.inbox else {
            return Ok(());
        };
        let cursor = self.store.cursor().await?;
        for mut u in inbox.updates(cursor).await? {
            u.text = u.text.trim().to_owned();
            if let Ok(id) = Uuid::parse_str(&u.reporter)
                && !u.text.is_empty()
            {
                self.news.answered(id, &u).await?;
            }
            self.store.save_cursor(u.cursor).await?;
        }
        Ok(())
    }
}

/// Trims the values and checks them.
fn clean(mut r: Report) -> Result<Report> {
    let wrong = |msg: String| Err(refusal(Why::Invalid, msg));
    if r.request_id.is_nil() {
        return wrong("the report needs a request id".into());
    }
    if r.kind.is_none() {
        return wrong("choose what it is: a bug, an idea or a question".into());
    }
    let (needed, lines) = (true, true);
    for (name, value, max, needed, lines) in [
        ("title", &mut r.title, MAX_TITLE, needed, !lines),
        ("description", &mut r.text, MAX_TEXT, needed, lines),
        ("contact", &mut r.contact, MAX_CONTACT, !needed, !lines),
        ("page", &mut r.page, MAX_DETAIL, !needed, !lines),
        ("exercise", &mut r.exercise, MAX_DETAIL, !needed, !lines),
        (
            "last result",
            &mut r.last_result,
            MAX_DETAIL,
            !needed,
            !lines,
        ),
        ("browser", &mut r.agent, MAX_DETAIL, !needed, !lines),
    ] {
        let v = value.replace("\r\n", "\n").trim().to_owned();
        if needed && v.is_empty() {
            return wrong(format!("the {name} is missing"));
        }
        if v.chars().count() > max {
            return wrong(format!("the {name} may have at most {max} characters"));
        }
        let strange = |c: char| c.is_control() && !(lines && matches!(c, '\n' | '\t'));
        if v.contains(strange) {
            return wrong(format!(
                "the {name} has characters that do not belong there"
            ));
        }
        *value = v;
    }
    if r.screenshot.len() > MAX_SCREENSHOT {
        let most = MAX_SCREENSHOT >> 10;
        return wrong(format!("the screenshot may have at most {most} KB"));
    }
    if !r.screenshot.is_empty() && !is_image(&r.screenshot) {
        return wrong("the screenshot must be a PNG, JPEG or WebP image".into());
    }
    Ok(r)
}

fn is_image(b: &[u8]) -> bool {
    b.starts_with(b"\x89PNG\r\n\x1a\n")
        || b.starts_with(b"\xff\xd8\xff")
        || b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP")
}

#[cfg(test)]
mod tests;
