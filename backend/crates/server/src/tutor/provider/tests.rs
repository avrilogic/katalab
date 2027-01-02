//! `recorded.json` holds what the service in Go, with the official client of Anthropic, sent
//! and understood: the replies of a provider, the requests, the words and the error. Key,
//! system and turns are made up.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{Request, State};
use axum::http::HeaderMap;
use axum::response::Response;
use futures_util::{StreamExt, stream};
use katalab_core::kernel::{Kind as Refusal, refusal};
use katalab_core::tutor::Turn;
use serde::Deserialize;
use serde_json::Value;
use tokio::net::TcpListener;

use super::*;

#[derive(Deserialize)]
struct Recorded {
    system: String,
    turns: Vec<Said>,
    model: String,
    max_output: i32,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Said {
    answer: bool,
    text: String,
}

#[derive(Deserialize)]
#[serde(default)]
#[derive(Default)]
struct Case {
    name: String,
    kind: String,
    host: String,
    base: String,
    key: String,
    effort: String,
    replies: Vec<Reply>,
    requests: Vec<Asked>,
    said: String,
    used: [i64; 4],
    known: bool,
    error: String,
}

#[derive(Clone, Deserialize)]
struct Reply {
    status: u16,
    #[serde(default)]
    headers: HashMap<String, String>,
    body: String,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Asked {
    method: String,
    path: String,
    headers: BTreeMap<String, String>,
    body: Value,
}

fn recorded() -> Recorded {
    serde_json::from_str(include_str!("recorded.json")).unwrap()
}

/// Plays a provider: one reply after the other.
#[derive(Clone, Default)]
struct Provider {
    replies: Arc<Mutex<VecDeque<Reply>>>,
    seen: Arc<Mutex<Vec<Asked>>>,
}

async fn reply(State(p): State<Provider>, req: Request) -> Response {
    let (head, body) = req.into_parts();
    let body = axum::body::to_bytes(body, 1 << 20).await.unwrap();
    let told = |h: &HeaderMap| {
        let told = h
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap().trim().to_owned()));
        told.collect()
    };
    p.seen.lock().unwrap().push(Asked {
        method: head.method.to_string(),
        path: head.uri.to_string(),
        headers: told(&head.headers),
        body: serde_json::from_slice(&body).unwrap(),
    });
    let reply = p.replies.lock().unwrap().pop_front();
    let reply = reply.expect("one request too many");
    let mut out = Response::builder().status(reply.status);
    for (k, v) in &reply.headers {
        out = out.header(k, v);
    }
    // In small pieces, which end anywhere.
    let pieces: Vec<Bytes> = reply
        .body
        .as_bytes()
        .chunks(37)
        .map(Bytes::copy_from_slice)
        .collect();
    let pieces = stream::iter(pieces).map(Ok::<_, std::io::Error>);
    out.body(Body::from_stream(pieces)).unwrap()
}

impl Provider {
    async fn start(replies: Vec<Reply>) -> (Provider, SocketAddr) {
        let p = Provider {
            replies: Arc::new(Mutex::new(replies.into())),
            ..Provider::default()
        };
        let router = Router::new().fallback(reply).with_state(p.clone());
        (p, serve(router).await)
    }
}

async fn serve(router: Router) -> SocketAddr {
    let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = socket.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(socket, router).await });
    address
}

/// Listens, until it has had `enough`.
#[derive(Default)]
struct Ear {
    heard: String,
    enough: bool,
    used: Option<Tokens>,
}

#[async_trait]
impl Words for Ear {
    async fn say(&mut self, w: &str) -> Result<()> {
        if self.enough {
            return Err(refusal(Refusal::Conflict, "enough"));
        }
        self.heard += w;
        Ok(())
    }

    fn used(&mut self, t: Tokens) {
        self.used = Some(t);
    }
}

fn kind(name: &str) -> Kind {
    match name {
        "anthropic" => Kind::Anthropic,
        "openai" => Kind::OpenAi,
        _ => panic!("{name}"),
    }
}

fn call(all: &Recorded, c: &Case, address: SocketAddr) -> Call {
    let host = match c.host.as_str() {
        "" => address.to_string(),
        host => format!("{host}:{}", address.port()),
    };
    Call {
        kind: kind(&c.kind),
        url: format!("http://{host}{}", c.base),
        key: c.key.clone(),
        model: all.model.clone(),
        effort: c.effort.clone(),
        max_output: all.max_output,
        system: all.system.clone(),
        turns: all
            .turns
            .iter()
            .map(|t| Turn {
                answer: t.answer,
                text: t.text.clone(),
            })
            .collect(),
    }
}

async fn ask(client: &Client, call: &Call, ear: &mut Ear) -> (Option<Tokens>, String) {
    let (used, end) = client.answer(call, ear).await;
    (used, end.err().map(|e| e.to_string()).unwrap_or_default())
}

#[tokio::test]
async fn as_it_was_in_go() {
    let all = recorded();
    for c in &all.cases {
        let name = format!("{}, {}", c.kind, c.name);
        let (provider, address) = Provider::start(c.replies.clone()).await;
        let mut client = Client::new().unwrap();
        if !c.host.is_empty() {
            let http = reqwest::Client::builder()
                .no_proxy()
                .resolve(&c.host, address);
            client.http = http.build().unwrap();
        }
        let mut ear = Ear::default();
        let (used, error) = ask(&client, &call(&all, c, address), &mut ear).await;
        assert_eq!(
            (ear.heard.as_str(), error.as_str()),
            (c.said.as_str(), c.error.as_str()),
            "{name}"
        );
        let [input, cache_write, cached, output] = c.used;
        let want = Tokens {
            input,
            cache_write,
            cached,
            output,
        };
        assert_eq!(used, c.known.then_some(want), "{name}");

        let mut seen = std::mem::take(&mut *provider.seen.lock().unwrap());
        assert_eq!(seen.len(), c.replies.len(), "{name}");
        for (got, want) in seen.iter_mut().zip(&c.requests) {
            // These belong to the library; what anything accepts was not said.
            got.headers.retain(|k, v| {
                !matches!(k.as_str(), "host" | "content-length" | "user-agent") && v != "*/*"
            });
            assert_eq!(got, want, "{name}");
        }
    }
}

/// One that says everything and then does not close the connection.
#[tokio::test]
async fn the_usage_is_told_before_the_end() {
    let all = recorded();
    for c in good(&all) {
        let body = c.replies[0].body.clone();
        // The mark of the end is missing as well.
        let body = body.replace("data: [DONE]\n\n", "");
        let lingers = move || async move {
            let said = stream::iter([Ok::<_, std::io::Error>(Bytes::from(body))]);
            Response::new(Body::from_stream(said.chain(stream::pending())))
        };
        let address = serve(Router::new().fallback(lingers)).await;
        let (client, call, mut ear) = (
            Client::new().unwrap(),
            call(&all, c, address),
            Ear::default(),
        );
        let answer = client.answer(&call, &mut ear);
        let dropped = tokio::time::timeout(Duration::from_millis(500), answer).await;
        assert!(dropped.is_err(), "{}", c.kind);
        let [input, cache_write, cached, output] = c.used;
        let want = Tokens {
            input,
            cache_write,
            cached,
            output,
        };
        assert_eq!(ear.used, Some(want), "{}", c.kind);
    }
}

/// The reply of a good answer, as both speak.
fn good(all: &Recorded) -> [&Case; 2] {
    let of = |kind| {
        all.cases
            .iter()
            .find(|c| c.kind == kind && c.name == "an answer")
            .unwrap()
    };
    [of("anthropic"), of("openai")]
}

#[tokio::test]
async fn who_listens_has_had_enough() {
    let all = recorded();
    for c in good(&all) {
        let (_, address) = Provider::start(c.replies.clone()).await;
        let call = call(&all, c, address);
        let mut ear = Ear {
            enough: true,
            ..Ear::default()
        };
        let (used, end) = Client::new().unwrap().answer(&call, &mut ear).await;
        assert!(
            end.unwrap_err().is(Refusal::Conflict) && used.is_none(),
            "{}",
            c.kind
        );
    }
}

#[tokio::test]
async fn a_server_that_does_not_keep_to_the_limit() {
    let all = recorded();
    for c in good(&all) {
        let (_, address) = Provider::start(c.replies.clone()).await;
        let short = Call {
            max_output: 0,
            ..call(&all, c, address)
        };
        let (used, error) = ask(&Client::new().unwrap(), &short, &mut Ear::default()).await;
        assert_eq!((used, error.as_str()), (None, TOO_LONG), "{}", c.kind);
    }
}

#[tokio::test]
async fn silence() {
    let all = recorded();
    // One that says nothing at all, and one that stops after its head.
    let mute = serve(Router::new().fallback(std::future::pending::<Response>)).await;
    let stuck = || async {
        Response::new(Body::from_stream(
            stream::pending::<std::io::Result<Bytes>>(),
        ))
    };
    let stuck = serve(Router::new().fallback(stuck)).await;
    let mut client = Client::new().unwrap();
    client.patience = Duration::from_millis(100);
    for c in good(&all) {
        for address in [mute, stuck] {
            let start = Instant::now();
            let (used, error) = ask(&client, &call(&all, c, address), &mut Ear::default()).await;
            assert_eq!(
                (used, error.as_str()),
                (None, "the answer took too long"),
                "{}",
                c.kind
            );
            assert!(start.elapsed() < Duration::from_secs(5));
        }
    }
}

/// A server that closes the connection without a word is asked once more.
#[tokio::test]
async fn broken_connections() {
    let all = recorded();
    for c in good(&all) {
        let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = socket.local_addr().unwrap();
        let count = tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            for _ in 0..2 {
                let (mut s, _) = socket.accept().await.unwrap();
                let mut all = Vec::new();
                while !all.ends_with(b"}") {
                    s.read_buf(&mut all).await.unwrap();
                }
                s.shutdown().await.unwrap();
            }
            drop(socket);
        });
        let (used, error) = ask(
            &Client::new().unwrap(),
            &call(&all, c, address),
            &mut Ear::default(),
        )
        .await;
        count.await.unwrap();
        assert!(used.is_none() && !error.contains(&c.key), "{error}");
        let host = match c.kind.as_str() {
            "anthropic" => format!("anthropic: connection to {address} failed: "),
            _ => format!("Post \"http://{address}/v1/chat/completions\": "),
        };
        assert!(
            error.starts_with(&host) && error.len() > host.len(),
            "{error}"
        );
    }
}
