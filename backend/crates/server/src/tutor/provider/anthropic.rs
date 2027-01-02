//! The Messages API of Anthropic. There is no official client for Rust; this asks and tries
//! again as the one for Go does (v2.21).

use std::collections::HashMap;
use std::time::Duration;

use reqwest::header::{ACCEPT, HeaderMap, RETRY_AFTER};
use reqwest::{Response, StatusCode};
use serde_json::value::RawValue;
use serde_json::{Value, json};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc2822;
use tokio::time::sleep;
use uuid::Uuid;

use katalab_core::kernel::{Result, fault};
use katalab_core::tutor::{Call, Tokens};

use super::lines::{Lines, parse};
use super::{Ask, Client, Mouth, start, within};

const VERSION: &str = "2026-10-21";

/// So often it asks once more if the provider is overloaded or does not answer.
const RETRIES: u32 = 1;

/// No line of an answer is longer.
const LINE: usize = 32 << 20;

/// So much of an error is read.
const WHY: usize = 1 << 20;

/// An event of the stream.
#[derive(Default)]
struct Event {
    name: String,
    data: String,
}

/// The next event; `None` after the last one. One without an empty line behind it does not
/// count.
async fn next(lines: &mut Lines) -> Result<Option<Event>> {
    let mut event = Event::default();
    while let Some(line) = lines.next().await? {
        if line.is_empty() {
            if event.name.is_empty() && event.data.is_empty() {
                continue;
            }
            return Ok(Some(event));
        }
        let (name, value) = line.split_once(':').unwrap_or((&line, ""));
        let value = value.strip_prefix(' ').unwrap_or(value);
        match name {
            "event" => event.name = value.to_owned(),
            "data" => {
                event.data.push_str(value);
                event.data.push('\n');
            }
            _ => {}
        }
    }
    Ok(None)
}

fn number(v: &Value) -> i64 {
    v.as_i64().unwrap_or(0)
}

fn word(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

fn request(call: &Call) -> Value {
    let messages = call.turns.iter().map(|t| {
        json!({
            "role": if t.answer { "assistant" } else { "user" },
            "content": [{"type": "text", "text": t.text}],
        })
    });
    let mut body = json!({
        "model": call.model,
        "max_tokens": call.max_output,
        "system": [{"type": "text", "text": call.system, "cache_control": {"type": "ephemeral"}}],
        "messages": messages.collect::<Vec<_>>(),
        "stream": true,
    });
    // Thinking is left as the model does it by itself; effort says how much.
    if !call.effort.is_empty() {
        body["output_config"] = json!({"effort": call.effort});
    }
    body
}

impl Client {
    pub(super) async fn anthropic(
        &self,
        ask: &mut Ask,
        call: &Call,
        mouth: &mut Mouth<'_>,
    ) -> Result<()> {
        let response = self.messages(ask, call).await?;
        let (status, headers) = (response.status(), response.headers().clone());
        let path = response.url().path().to_owned();
        let mut stop = String::new();
        let mut lines = Lines::new(response, ask.until, LINE);
        while let Some(event) = next(&mut lines).await? {
            let data = event.data.strip_suffix('\n').unwrap_or(&event.data);
            match event.name.as_str() {
                "" | "ping" => continue,
                "error" => return Err(fault(problem(status, &headers, &path, data))),
                _ if data.is_empty() => continue,
                _ => {}
            }
            let event = parse(data)?;
            match word(&event["type"]) {
                "message_start" => {
                    let u = &event["message"]["usage"];
                    ask.used = Tokens {
                        input: number(&u["input_tokens"]),
                        cache_write: number(&u["cache_creation_input_tokens"]),
                        cached: number(&u["cache_read_input_tokens"]),
                        ..Tokens::default()
                    };
                }
                "content_block_delta" if event["delta"]["type"] == "text_delta" => {
                    let words = word(&event["delta"]["text"]);
                    if words.is_empty() {
                        continue;
                    }
                    if let Err(e) = mouth.say(words).await {
                        ask.known = false;
                        return Err(e);
                    }
                }
                "message_delta" => {
                    // The last word about the usage: the sum of the whole answer.
                    ask.used.output = number(&event["usage"]["output_tokens"]);
                    ask.known = true;
                    mouth.words.used(ask.used);
                    stop = word(&event["delta"]["stop_reason"]).to_owned();
                }
                _ => {}
            }
        }
        if !ask.known {
            return Err(fault("the answer broke off"));
        }
        match stop.as_str() {
            "end_turn" | "stop_sequence" => Ok(()),
            "refusal" => Err(fault("the provider's safety check declined this question")),
            "max_tokens" => Err(fault("the answer reached its longest length")),
            other => Err(fault(format!("the answer ended with {other:?}"))),
        }
    }

    /// Asks over POST <url>/v1/messages until there is an answer worth reading.
    async fn messages(&self, ask: &Ask, call: &Call) -> Result<Response> {
        let request = self
            .http
            .post(format!("{}/v1/messages", call.url))
            .header(ACCEPT, "application/json")
            .header("anthropic-version", VERSION)
            .bearer_auth(&call.key)
            .json(&request(call))
            .build()?;
        for tried in 0.. {
            let again = request.try_clone().filter(|_| tried < RETRIES);
            let once = request.try_clone();
            let Some(once) = once else { break };
            let sent = start(ask.until, &self.http, once).await?;
            let wait = match &sent {
                Ok(r) if !worth_it(r) => None,
                Ok(r) => Some(asked_to_wait(r.headers())),
                Err(_) => Some(None),
            };
            if let (Some(_), Some(wait)) = (again, wait) {
                // Closes the connection of an answer that nobody reads.
                drop(sent);
                within(ask.until, sleep(wait.unwrap_or_else(|| pause(tried)))).await?;
                continue;
            }
            let response = sent.map_err(|e| {
                let host = request.url().authority();
                fault(format!("anthropic: connection to {host} failed: {}", e.why))
            })?;
            return match response.status().as_u16() {
                400.. => Err(refused(ask, response).await),
                _ => Ok(response),
            };
        }
        Err(fault("anthropic: the request cannot be sent"))
    }
}

/// Reports whether the same request may go better next time.
fn worth_it(r: &Response) -> bool {
    match r.headers().get("x-should-retry").map(|v| v.as_bytes()) {
        Some(b"true") => true,
        Some(b"false") => false,
        _ => matches!(r.status().as_u16(), 408 | 409 | 429 | 500..),
    }
}

/// How long the provider wants to be left alone.
fn asked_to_wait(headers: &HeaderMap) -> Option<Duration> {
    let of = |name: &str| headers.get(name)?.to_str().ok().filter(|v| !v.is_empty());
    let length = |v: f64| Duration::try_from_secs_f64(v).unwrap_or_default();
    if let Some(ms) = of("retry-after-ms").and_then(|v| v.parse::<f64>().ok()) {
        return Some(length(ms / 1000.0));
    }
    let after = of(RETRY_AFTER.as_str())?;
    if let Ok(seconds) = after.parse::<f64>() {
        return Some(length(seconds));
    }
    let at = OffsetDateTime::parse(after, &Rfc2822).ok()?;
    Some(
        (at - OffsetDateTime::now_utc())
            .try_into()
            .unwrap_or_default(),
    )
}

/// Half a second, then twice as long each time, and a little less by chance, so that not all
/// come back at once.
fn pause(tried: u32) -> Duration {
    let most = Duration::from_millis(500 << tried.min(4)).min(Duration::from_secs(8));
    let chance = (Uuid::new_v4().as_u128() % 1000) as u32;
    most - most / 4 * chance / 1000
}

async fn refused(ask: &Ask, mut response: Response) -> katalab_core::kernel::Error {
    let mut body = Vec::new();
    while body.len() < WHY {
        match within(ask.until, response.chunk()).await {
            Ok(Ok(Some(more))) => body.extend_from_slice(&more),
            // The status says what failed, also if the rest was cut off.
            Ok(_) => break,
            Err(e) => return e,
        }
    }
    let body = String::from_utf8_lossy(&body);
    let path = response.url().path();
    fault(problem(response.status(), response.headers(), path, &body))
}

/// The words of Anthropic's own clients about an error.
fn problem(status: StatusCode, headers: &HeaderMap, path: &str, raw: &str) -> String {
    let body: Value = serde_json::from_str(raw).unwrap_or_default();
    let error = &body["error"];
    let message = word(&error["message"]);
    let text = if message.is_empty() { raw } else { message };
    let code = status.as_u16();
    let mut out = match code {
        _ if text.is_empty() => format!("anthropic: {code} status code (no body)"),
        ..400 => format!("anthropic: {text}"),
        _ => format!("anthropic: {code} {text}"),
    };
    let header = headers.get("request-id").and_then(|v| v.to_str().ok());
    let id = header.filter(|v| !v.is_empty());
    let items = [
        ("error_code", word(&error["details"]["error_code"])),
        (
            "request_id",
            id.unwrap_or_else(|| word(&body["request_id"])),
        ),
        ("path", path),
        ("type", word(&error["type"])),
    ];
    let items = items.iter().filter(|(_, v)| !v.is_empty());
    let items: Vec<_> = items.map(|(k, v)| format!("{k}: {v}")).collect();
    if !items.is_empty() {
        out += &format!(" ({})", items.join(", "));
    }
    let more = match &error["details"] {
        Value::Null => false,
        Value::Object(d) => d.keys().any(|k| k != "error_code"),
        _ => true,
    };
    if !message.is_empty() && more {
        out += "\n\n";
        out += &indent(&part(raw, &["error", "details"]).unwrap_or_default());
    }
    out
}

/// A part of a JSON text as it stands there.
fn part(raw: &str, path: &[&str]) -> Option<String> {
    let Some((first, rest)) = path.split_first() else {
        return Some(raw.to_owned());
    };
    let map: HashMap<String, Box<RawValue>> = serde_json::from_str(raw).ok()?;
    part(map.get(*first)?.get(), rest)
}

/// Writes valid JSON with a line for each value, in its own order.
fn indent(raw: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    let (mut quoted, mut escaped, mut opened) = (false, false, false);
    let line = |out: &mut String, depth: usize| {
        out.push('\n');
        out.push_str(&"  ".repeat(depth));
    };
    for c in raw.chars() {
        if quoted {
            out.push(c);
            quoted = escaped || c != '"';
            escaped = !escaped && c == '\\';
            continue;
        }
        if c.is_ascii_whitespace() {
            continue;
        }
        let closes = matches!(c, ']' | '}');
        if closes && !opened {
            depth -= 1;
            line(&mut out, depth);
        } else if !closes && opened {
            depth += 1;
            line(&mut out, depth);
        }
        opened = matches!(c, '[' | '{');
        quoted = c == '"';
        out.push(c);
        match c {
            ',' => line(&mut out, depth),
            ':' => out.push(' '),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_long_to_wait() {
        let asked = |pairs: &[(&'static str, &str)]| {
            let headers = pairs.iter().map(|(k, v)| {
                let name = reqwest::header::HeaderName::from_static(k);
                (name, v.parse().unwrap())
            });
            asked_to_wait(&headers.collect())
        };
        assert_eq!(asked(&[]), None);
        assert_eq!(asked(&[("retry-after", "soon")]), None);
        let second = Some(Duration::from_secs(1));
        assert_eq!(asked(&[("retry-after", "1")]), second);
        let both = [("retry-after", "7"), ("retry-after-ms", "1000")];
        assert_eq!(asked(&both), second);
        for now in ["-3", "0", "Mon, 02 Jan 2006 15:04:05 GMT"] {
            assert_eq!(asked(&[("retry-after", now)]), Some(Duration::ZERO));
        }
        let soon = OffsetDateTime::now_utc() + Duration::from_secs(60);
        let wait = asked(&[("retry-after", &soon.format(&Rfc2822).unwrap())]).unwrap();
        assert!((50..=60).contains(&wait.as_secs()), "{wait:?}");
        for (tried, most) in [(0, 500), (1, 1000), (9, 8000)] {
            let (wait, most) = (pause(tried), Duration::from_millis(most));
            assert!(wait <= most && wait > most * 3 / 4, "{wait:?}");
        }
    }
}
