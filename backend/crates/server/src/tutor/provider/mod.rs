//! Asks language models over the network: Anthropic over its Messages API, all others over
//! the chat interface of OpenAI.

use std::error::Error as _;
use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::{Request, Response};
use tokio::time::{Instant, timeout, timeout_at};

use katalab_core::kernel::{Error, Result, async_trait, fault};
use katalab_core::tutor::{Answerer, Call, Kind, Tokens, Words};

mod anthropic;
mod lines;
mod openai;
#[cfg(test)]
mod tests;

/// Asks models.
pub struct Client {
    http: reqwest::Client,
    /// How long an answer may take altogether.
    patience: Duration,
}

/// How long a provider may take until it begins to answer.
const SILENCE: Duration = Duration::from_secs(60);

const TOO_LONG: &str = "the answer is longer than asked for";

impl Client {
    /// Redirects are not followed and no proxy of the environment is used: both would carry
    /// the key somewhere else.
    pub fn new() -> Result<Client> {
        let http = reqwest::Client::builder()
            .user_agent("reqwest/0.13")
            .redirect(Policy::none())
            .no_proxy()
            .connect_timeout(Duration::from_secs(10))
            .pool_idle_timeout(Duration::from_secs(60))
            .build()?;
        Ok(Client {
            http,
            patience: Duration::from_secs(3 * 60),
        })
    }
}

/// What is known of one question to a model, also if it ends in the middle.
struct Ask {
    /// No later than this.
    until: Instant,
    used: Tokens,
    /// The provider has said what the whole answer has used.
    known: bool,
}

/// Hands on what a model says.
struct Mouth<'a> {
    words: &'a mut dyn Words,
    /// So many bytes may still come.
    room: usize,
}

impl Mouth<'_> {
    async fn say(&mut self, w: &str) -> Result<()> {
        let left = self.room.checked_sub(w.len());
        self.room = left.ok_or_else(|| fault(TOO_LONG))?;
        self.words.say(w).await
    }
}

#[async_trait]
impl Answerer for Client {
    async fn answer(&self, c: &Call, words: &mut dyn Words) -> (Option<Tokens>, Result<()>) {
        let mut ask = Ask {
            until: Instant::now() + self.patience,
            used: Tokens::default(),
            known: false,
        };
        // No token is that long, so only a server that ignores the limit gets here.
        let room = usize::try_from(c.max_output).unwrap_or_default() * 32;
        let mut mouth = Mouth { words, room };
        let end = match c.kind {
            Kind::Anthropic => self.anthropic(&mut ask, c, &mut mouth).await,
            Kind::OpenAi | Kind::Unknown => self.openai(&mut ask, c, &mut mouth).await,
        };
        let end = end.map_err(|e| hide(e, &c.key));
        (ask.known.then_some(ask.used), end)
    }
}

/// Takes the key out of an error; some servers repeat it in theirs.
fn hide(e: Error, key: &str) -> Error {
    let text = e.to_string();
    match !key.is_empty() && text.contains(key) {
        true => fault(text.replace(key, "[key]")),
        false => e,
    }
}

/// Waits no longer than the answer may take.
async fn within<T>(until: Instant, what: impl Future<Output = T>) -> Result<T> {
    let done = timeout_at(until, what).await;
    done.map_err(|_| fault("the answer took too long"))
}

/// A request that got no answer.
struct Failed {
    why: String,
    /// The connection was there, and broke.
    broken: bool,
}

/// Sends a request and waits for the head of the answer.
async fn start(
    until: Instant,
    http: &reqwest::Client,
    request: Request,
) -> Result<Result<Response, Failed>> {
    let sent = timeout(SILENCE, http.execute(request));
    Ok(match within(until, sent).await? {
        Ok(Ok(response)) => Ok(response),
        Ok(Err(e)) => Err(Failed {
            why: reason(&e),
            broken: !e.is_connect() && !e.is_timeout() && !e.is_builder(),
        }),
        Err(_) => Err(Failed {
            why: "timeout awaiting response headers".into(),
            broken: false,
        }),
    })
}

/// What is behind an error of the network, in one line.
fn reason(e: &reqwest::Error) -> String {
    let mut all = Vec::new();
    let mut next = e.source();
    while let Some(e) = next {
        all.push(e.to_string());
        next = e.source();
    }
    match all.is_empty() {
        true => e.to_string(),
        false => all.join(": "),
    }
}
