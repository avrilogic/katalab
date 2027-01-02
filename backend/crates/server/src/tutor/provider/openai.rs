//! The chat interface of OpenAI, which all others speak.

use reqwest::{Response, StatusCode};
use serde::{Deserialize, Serialize};

use katalab_core::kernel::{Result, fault};
use katalab_core::tutor::{Call, Tokens};

use super::lines::{Lines, parse};
use super::{Ask, Client, Mouth, start, within};

#[derive(Serialize)]
struct Message<'a> {
    role: &'static str,
    content: &'a str,
}

#[derive(Serialize)]
struct Options {
    include_usage: bool,
}

#[derive(Serialize)]
struct Request<'a> {
    model: &'a str,
    messages: Vec<Message<'a>>,
    stream: bool,
    stream_options: Options,
    #[serde(skip_serializing_if = "str::is_empty")]
    reasoning_effort: &'a str,
    /// OpenAI knows the second name only, most others the first one only.
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_completion_tokens: Option<i32>,
}

/// Any part may be missing or null.
#[derive(Deserialize)]
struct Chunk {
    choices: Option<Vec<Option<Choice>>>,
    usage: Option<Usage>,
    error: Option<Problem>,
}

#[derive(Deserialize)]
struct Choice {
    delta: Option<Delta>,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct Delta {
    content: Option<String>,
}

#[derive(Deserialize)]
struct Usage {
    prompt_tokens: Option<i64>,
    completion_tokens: Option<i64>,
    prompt_tokens_details: Option<Details>,
}

#[derive(Deserialize)]
struct Details {
    cached_tokens: Option<i64>,
}

#[derive(Deserialize)]
struct Problem {
    message: Option<String>,
}

fn chunk(data: &str) -> serde_json::Result<Chunk> {
    parse(data).and_then(serde_json::from_value)
}

/// No line of an answer is longer.
const LINE: usize = 1 << 20;

/// What an error may be long.
const WHY: usize = 2000;

impl Client {
    /// Asks over POST <url>/chat/completions.
    pub(super) async fn openai(
        &self,
        ask: &mut Ask,
        call: &Call,
        mouth: &mut Mouth<'_>,
    ) -> Result<()> {
        let response = self.chat(ask, call).await?;
        if response.status() != StatusCode::OK {
            return Err(refused(ask, response).await);
        }
        let mut finish = String::new();
        let mut lines = Lines::new(response, ask.until, LINE);
        loop {
            let line = match lines.next().await {
                Ok(Some(line)) => line,
                Ok(None) => break,
                Err(e) => {
                    ask.known = false;
                    return Err(e);
                }
            };
            let Some(data) = line.strip_prefix("data:").map(str::trim) else {
                continue;
            };
            if data.is_empty() {
                continue;
            }
            if data == "[DONE]" {
                break;
            }
            let chunk = chunk(data).map_err(|e| {
                fault(format!(
                    "the provider sent something else than announced: {e}"
                ))
            })?;
            if let Some(e) = chunk.error {
                return Err(fault(e.message.unwrap_or_default()));
            }
            let first = chunk.choices.and_then(|c| c.into_iter().next()).flatten();
            let (delta, over) = first.map_or((None, None), |f| (f.delta, f.finish_reason));
            if let Some(f) = over.filter(|f| !f.is_empty()) {
                finish = f;
            }
            if let Some(u) = chunk.usage {
                let cached = u.prompt_tokens_details.and_then(|d| d.cached_tokens);
                let cached = cached.unwrap_or(0);
                ask.used = Tokens {
                    input: (u.prompt_tokens.unwrap_or(0) - cached).max(0),
                    cached,
                    output: u.completion_tokens.unwrap_or(0),
                    ..Tokens::default()
                };
                ask.known = true;
                // Some tell after every word what it was so far; that is not all of it.
                if !finish.is_empty() {
                    mouth.words.used(ask.used);
                }
            }
            let words = delta.and_then(|d| d.content);
            if let Some(w) = words.filter(|w| !w.is_empty())
                && let Err(e) = mouth.say(&w).await
            {
                ask.known = false;
                return Err(e);
            }
        }
        match finish.as_str() {
            "stop" => Ok(()),
            "" => Err(fault("the answer broke off")),
            "length" => Err(fault("the answer reached its longest length")),
            "content_filter" => Err(fault("the provider's safety check declined this question")),
            other => Err(fault(format!("the answer ended with {other:?}"))),
        }
    }

    async fn chat(&self, ask: &Ask, call: &Call) -> Result<Response> {
        let of_openai = url::Url::parse(&call.url)
            .is_ok_and(|u| u.host_str().is_some_and(|h| h == "api.openai.com"));
        let most = (call.max_output != 0).then_some(call.max_output);
        let mut messages = vec![Message {
            role: "system",
            content: &call.system,
        }];
        messages.extend(call.turns.iter().map(|t| Message {
            role: if t.answer { "assistant" } else { "user" },
            content: &t.text,
        }));
        let body = Request {
            model: &call.model,
            messages,
            stream: true,
            stream_options: Options {
                include_usage: true,
            },
            reasoning_effort: &call.effort,
            max_tokens: most.filter(|_| !of_openai),
            max_completion_tokens: most.filter(|_| of_openai),
        };
        let to = format!("{}/chat/completions", call.url);
        let mut request = self.http.post(&to).json(&body);
        if !call.key.is_empty() {
            request = request.bearer_auth(&call.key);
        }
        let request = request.build()?;
        let mut again = request.try_clone();
        let mut sent = start(ask.until, &self.http, request).await?;
        // Once more on a fresh connection: the server may just have closed the one that was
        // kept.
        if let (Err(e), Some(request)) = (&sent, again.take())
            && e.broken
        {
            sent = start(ask.until, &self.http, request).await?;
        }
        sent.map_err(|e| fault(format!("Post {to:?}: {}", e.why)))
    }
}

/// What the server says about its refusal.
async fn refused(ask: &Ask, mut response: Response) -> katalab_core::kernel::Error {
    let status = response.status().as_u16();
    let mut why = Vec::new();
    while why.len() < WHY {
        match within(ask.until, response.chunk()).await {
            Ok(Ok(Some(more))) => why.extend_from_slice(&more),
            Ok(_) => break,
            Err(e) => return e,
        }
    }
    why.truncate(WHY);
    let why = String::from_utf8_lossy(&why);
    let said = chunk(&why).ok().and_then(|c| c.error);
    let why = said.map_or(why.into_owned(), |e| e.message.unwrap_or_default());
    fault(format!("status {status}: {why}"))
}
