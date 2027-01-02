//! Passes reports to postgate, the operator's inbox for all tools (postgate.v1.ReportService,
//! Connect with JSON). It is small enough to do without postgate-kit, which would make every
//! build depend on a private registry (docu/reports.md).

use std::error::Error as _;
use std::time::Duration;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use katalab_core::kernel::{self, Error, Result, async_trait, fault, refusal};
use katalab_core::report::{Inbox, Kind, Report, Update};
use reqwest::{StatusCode, redirect};
use serde::de::{self, DeserializeOwned};
use serde::{Deserialize, Deserializer, Serialize};

/// Bytes of one answer.
const MOST: usize = 8 << 20;

pub struct Client {
    url: String,
    key: String,
    version: String,
    http: reqwest::Client,
}

#[derive(Serialize)]
struct Reporter {
    #[serde(skip_serializing_if = "String::is_empty")]
    r#ref: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    name: String,
}

#[derive(Serialize)]
struct Entry<'a> {
    name: &'static str,
    value: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Submit<'a> {
    request_id: String,
    kind: &'static str,
    source: &'static str,
    title: &'a str,
    text: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    reporter: Option<Reporter>,
    client: &'static str,
    #[serde(skip_serializing_if = "str::is_empty")]
    app_version: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    page: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    browser: &'a str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    context: Vec<Entry<'a>>,
    #[serde(skip_serializing_if = "String::is_empty")]
    screenshot: String,
}

#[derive(Deserialize)]
struct Submitted {
    #[serde(default)]
    number: i32,
}

#[derive(Serialize)]
struct Pull {
    after: String,
    limit: usize,
}

#[derive(Deserialize)]
struct Pulled {
    #[serde(default)]
    updates: Vec<News>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct News {
    #[serde(deserialize_with = "number")]
    seq: i64,
    number: i32,
    reporter_ref: String,
    text: String,
}

/// 64-bit numbers are strings in the JSON of protobuf.
fn number<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<i64, D::Error> {
    let text = String::deserialize(d)?;
    text.parse().map_err(de::Error::custom)
}

/// What Connect says if it does not work.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Refused {
    code: String,
    message: String,
}

impl Client {
    /// `key` is the API key of the tool, `version` that of this build.
    pub fn new(url: &str, key: &str, version: &str) -> Result<Client> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            // The key goes to the address the operator has set, nowhere else.
            .redirect(redirect::Policy::none())
            .build()?;
        Ok(Client {
            url: url.to_owned(),
            key: key.to_owned(),
            version: version.to_owned(),
            http,
        })
    }

    async fn call<Out: DeserializeOwned>(
        &self,
        method: &str,
        body: &impl Serialize,
    ) -> Result<Out> {
        let to = format!("{}/postgate.v1.ReportService/{method}", self.url);
        let call = self.http.post(to).bearer_auth(&self.key);
        let call = call.header("Connect-Protocol-Version", "1").json(body);
        let mut res = call.send().await.map_err(|e| later(words(&e)))?;
        let status = res.status();
        let mut raw = Vec::new();
        while let Some(part) = res.chunk().await.map_err(|e| later(words(&e)))? {
            raw.extend_from_slice(&part);
            if raw.len() > MOST {
                return Err(fault(format!(
                    "postgate: the answer to {method} is too long"
                )));
            }
        }
        if status == StatusCode::OK {
            return Ok(serde_json::from_slice(&raw)?);
        }
        // A proxy's error page is no JSON.
        let said: Refused = serde_json::from_slice(&raw).unwrap_or_default();
        let message: String = said.message.chars().take(300).collect();
        let (status, code) = (status.as_u16(), said.code.as_str());
        let why = format!("postgate: {method} answered {status} {code}: {message}");
        Err(match (code, status) {
            ("invalid_argument", _) => refusal(
                kernel::Kind::Invalid,
                format!("the inbox refuses this report: {message}"),
            ),
            ("unavailable" | "resource_exhausted" | "deadline_exceeded", _) | (_, 502..=504) => {
                later(why)
            }
            // A wrong key, for instance: the log says why, the person does not read it.
            _ => fault(why),
        })
    }
}

/// Says that trying again helps, and keeps the cause for the log.
fn later(cause: String) -> Error {
    let msg = "the report could not be sent right now; try again in a moment";
    refusal(kernel::Kind::Unavailable, msg).because(cause)
}

/// An error with everything behind it; the first words only say that it did not work.
fn words(e: &reqwest::Error) -> String {
    let mut all = e.to_string();
    let mut next = e.source();
    while let Some(e) = next {
        all.push_str(&format!(": {e}"));
        next = e.source();
    }
    all
}

#[async_trait]
impl Inbox for Client {
    async fn submit(&self, r: &Report) -> Result<i32> {
        let reporter = |id: String, name: &str| Reporter {
            r#ref: id,
            name: name.to_owned(),
        };
        let context = [("exercise", &r.exercise), ("last result", &r.last_result)];
        let context = context.into_iter().filter(|(_, value)| !value.is_empty());
        let body = Submit {
            request_id: r.request_id.to_string(),
            kind: match r.kind {
                Some(Kind::Bug) => "KIND_BUG",
                Some(Kind::Idea) => "KIND_IDEA",
                Some(Kind::Question) => "KIND_QUESTION",
                None => "",
            },
            source: "SOURCE_PERSON",
            title: &r.title,
            text: &r.text,
            reporter: match r.reporter {
                Some(id) => Some(reporter(id.to_string(), "")),
                None if !r.contact.is_empty() => Some(reporter(String::new(), &r.contact)),
                None => None,
            },
            client: "web",
            app_version: &self.version,
            page: &r.page,
            browser: &r.agent,
            context: context.map(|(name, value)| Entry { name, value }).collect(),
            screenshot: BASE64_STANDARD.encode(&r.screenshot),
        };
        let done: Submitted = self.call("SubmitReport", &body).await?;
        Ok(done.number)
    }

    async fn updates(&self, after: i64) -> Result<Vec<Update>> {
        let body = Pull {
            after: after.to_string(),
            limit: 100,
        };
        let pulled: Pulled = self.call("PullUpdates", &body).await?;
        let update = |u: News| Update {
            cursor: u.seq,
            number: u.number,
            reporter: u.reporter_ref,
            text: u.text,
        };
        Ok(pulled.updates.into_iter().map(update).collect())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use axum::Router;
    use axum::http::{HeaderMap, Uri};
    use katalab_core::kernel::Uuid;
    use serde_json::{Value, json};

    use super::*;

    /// What the server answers next, and what it got last: path, key and body.
    #[derive(Default)]
    struct There {
        answer: (u16, &'static str),
        got: (String, String, String),
    }

    #[tokio::test]
    async fn client() {
        let there = Arc::new(Mutex::new(There::default()));
        let hears = there.clone();
        let app = Router::new().fallback(async move |at: Uri, head: HeaderMap, body: String| {
            let key = head["authorization"].to_str().unwrap().to_owned();
            let mut there = hears.lock().unwrap();
            there.got = (at.path().to_owned(), key, body);
            let (status, answer) = there.answer;
            let status = StatusCode::from_u16(status).unwrap();
            (status, [("location", "/elsewhere")], answer)
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async { axum::serve(listener, app).await });
        let answers = |status, answer| there.lock().unwrap().answer = (status, answer);
        let got = || there.lock().unwrap().got.clone();

        let c = Client::new(&url, "pgk_secret", "sha-1234567").unwrap();
        let account = Uuid::new_v4();
        let r = Report {
            request_id: Uuid::new_v4(),
            kind: Some(Kind::Idea),
            title: "t".into(),
            text: "x".into(),
            page: "/rustlings/if1".into(),
            exercise: "rustlings/if1".into(),
            last_result: "Tests failed".into(),
            agent: "Firefox".into(),
            screenshot: b"\xff\xd8\xff".to_vec(),
            reporter: Some(account),
            contact: String::new(),
        };
        answers(200, r#"{"ticketId":"a","number":12,"somethingNew":true}"#);
        assert_eq!(c.submit(&r).await.unwrap(), 12);
        let (path, key, body) = got();
        assert_eq!(path, "/postgate.v1.ReportService/SubmitReport");
        assert_eq!(key, "Bearer pgk_secret");
        let want = json!({
            "requestId": r.request_id, "kind": "KIND_IDEA", "source": "SOURCE_PERSON",
            "title": "t", "text": "x", "reporter": {"ref": account}, "client": "web",
            "appVersion": "sha-1234567", "page": "/rustlings/if1", "browser": "Firefox",
            "context": [
                {"name": "exercise", "value": "rustlings/if1"},
                {"name": "last result", "value": "Tests failed"},
            ],
            "screenshot": "/9j/",
        });
        assert_eq!(serde_json::from_str::<Value>(&body).unwrap(), want);

        let of_guest = Report {
            request_id: r.request_id,
            kind: Some(Kind::Bug),
            contact: "me@example.test".into(),
            ..Report::default()
        };
        c.submit(&of_guest).await.unwrap();
        let want = json!({
            "requestId": r.request_id, "kind": "KIND_BUG", "source": "SOURCE_PERSON",
            "title": "", "text": "", "reporter": {"name": "me@example.test"}, "client": "web",
            "appVersion": "sha-1234567",
        });
        assert_eq!(serde_json::from_str::<Value>(&got().2).unwrap(), want);

        answers(
            200,
            r#"{"updates":[{"seq":"5","kind":"UPDATE_KIND_REPLY","number":12,"reporterRef":"me","text":"Fixed.","createdAt":"2026-12-18T12:00:00Z"}],"cursor":"5"}"#,
        );
        let want = Update {
            cursor: 5,
            number: 12,
            reporter: "me".into(),
            text: "Fixed.".into(),
        };
        assert_eq!(c.updates(4).await.unwrap(), [want]);
        assert_eq!(got().2, r#"{"after":"4","limit":100}"#);
        answers(200, "{}");
        assert_eq!(c.updates(5).await.unwrap(), []);

        for (status, answer, kind) in [
            (
                400,
                r#"{"code":"invalid_argument","message":"title: too long"}"#,
                Some(kernel::Kind::Invalid),
            ),
            (
                429,
                r#"{"code":"resource_exhausted"}"#,
                Some(kernel::Kind::Unavailable),
            ),
            (503, "<html>", Some(kernel::Kind::Unavailable)),
            (401, r#"{"code":"unauthenticated"}"#, None),
            (302, "", None),
        ] {
            answers(status, answer);
            let e = c.submit(&r).await.unwrap_err();
            assert_eq!(e.kind(), kind, "{status}: {e}");
            assert!(!format!("{e:?}").contains("pgk_"), "the key is in {e:?}");
        }
        server.abort();
        let _ = server.await;
        let e = c.submit(&r).await.unwrap_err();
        assert!(e.is(kernel::Kind::Unavailable), "unreachable: {e}");
    }
}
