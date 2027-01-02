//! The few calls of Docker's API that the runner needs: HTTP/1.1 on the socket of the
//! daemon. Every call has a connection of its own, which ends with it: a caller who gives up
//! leaves nothing behind.

use std::fmt;
use std::io;
use std::time::Duration;

use http::{HeaderMap, Method, Request, StatusCode, header};
use http_body_util::{BodyExt, Full};
use hyper::body::{Bytes, Incoming};
use hyper::client::conn::http1;
use hyper::upgrade::Upgraded;
use hyper_util::rt::TokioIo;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tokio::sync::OnceCell;
use tokio::task::JoinSet;
use tokio::time::timeout;
use url::form_urlencoded::Serializer;

/// The newest version of the API whose requests these are, and the oldest daemon that
/// understands them.
const NEWEST: Version = Version(1, 57);
const OLDEST: Version = Version(1, 40);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Version(u32, u32);

impl Version {
    fn parse(s: &str) -> Option<Version> {
        let (major, minor) = s.trim().split_once('.')?;
        Some(Version(major.parse().ok()?, minor.parse().ok()?))
    }
}

/// What the daemon refused, or why it does not answer.
#[derive(Debug)]
pub struct Problem {
    /// None if there was no answer.
    pub status: Option<StatusCode>,
    text: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::error::Error for Problem {}

impl Problem {
    /// Without an answer.
    pub fn new(text: impl Into<String>) -> Problem {
        Problem {
            status: None,
            text: text.into(),
        }
    }
}

fn broken(e: impl fmt::Display) -> Problem {
    Problem::new(format!("error during connect: {e}"))
}

type Answer<T> = Result<T, Problem>;

/// A connection, whatever it goes over.
trait Stream: AsyncRead + AsyncWrite + Send + Unpin {}

impl<T: AsyncRead + AsyncWrite + Send + Unpin> Stream for T {}

enum Address {
    /// The path of a socket.
    Unix(String),
    /// Host and port.
    Tcp(String),
}

/// A daemon.
pub struct Engine {
    /// As configured.
    host: String,
    address: Address,
    /// Before the path of every call; nearly always empty.
    base: String,
    /// What both sides understand, once the daemon has said what it does.
    version: OnceCell<Version>,
}

impl Engine {
    /// `host` is `unix:///run/docker.sock` or `tcp://127.0.0.1:2375`.
    pub fn new(host: &str) -> Answer<Engine> {
        let (address, base) = match host.split_once("://") {
            Some(("unix", path)) if !path.is_empty() => (Address::Unix(path.into()), ""),
            Some(("tcp", rest)) if !rest.is_empty() => {
                let end = rest.find('/').unwrap_or(rest.len());
                let (authority, base) = rest.split_at(end);
                (Address::Tcp(authority.into()), base.trim_end_matches('/'))
            }
            _ => {
                let why = format!("unable to parse docker host `{host}`");
                return Err(Problem::new(why));
            }
        };
        Ok(Engine {
            host: host.to_owned(),
            address,
            base: base.to_owned(),
            version: OnceCell::new(),
        })
    }

    /// Asks for something.
    pub async fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, &str)]) -> Answer<T> {
        decoded(&self.call(Method::GET, path, query, None).await?)
    }

    /// Makes something; the answer says what.
    pub async fn make<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
        body: &Value,
    ) -> Answer<T> {
        decoded(&self.call(Method::POST, path, query, Some(body)).await?)
    }

    pub async fn post(&self, path: &str) -> Answer<()> {
        self.call(Method::POST, path, &[], None).await.map(drop)
    }

    pub async fn delete(&self, path: &str, query: &[(&str, &str)]) -> Answer<()> {
        self.call(Method::DELETE, path, query, None).await.map(drop)
    }

    /// A call after which the connection belongs to the command that it starts.
    pub async fn attach(&self, path: &str, body: &Value) -> Answer<TokioIo<Upgraded>> {
        let mut req = self.request(Method::POST, path, &[], Some(body)).await?;
        let headers = req.headers_mut();
        headers.insert(
            header::CONNECTION,
            header::HeaderValue::from_static("Upgrade"),
        );
        headers.insert(header::UPGRADE, header::HeaderValue::from_static("tcp"));
        let (answer, mut link) = self.send(req).await?;
        let status = answer.status();
        if status != StatusCode::SWITCHING_PROTOCOLS {
            let why = match refused(answer).await {
                Ok(_) => String::new(),
                Err(p) => format!(": {p}"),
            };
            return Err(Problem {
                status: Some(status),
                text: format!(
                    "unable to upgrade to tcp, received {}{why}",
                    status.as_u16()
                ),
            });
        }
        let stream = hyper::upgrade::on(answer).await.map_err(broken)?;
        link.join_next().await;
        Ok(TokioIo::new(stream))
    }

    async fn call(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Answer<Bytes> {
        let req = self.request(method, path, query, body).await?;
        let (answer, _link) = self.send(req).await?;
        let answer = refused(answer).await?;
        Ok(answer.collect().await.map_err(broken)?.to_bytes())
    }

    async fn request(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Answer<Request<Full<Bytes>>> {
        let Version(major, minor) = self.version().await;
        let mut uri = format!("{}/v{major}.{minor}{path}", self.base);
        if !query.is_empty() {
            uri.push('?');
            uri.push_str(&Serializer::new(String::new()).extend_pairs(query).finish());
        }
        let mut req = self.plain(method, &uri);
        if body.is_some() {
            req = req.header(header::CONTENT_TYPE, "application/json");
        }
        let body = body.map(Value::to_string).unwrap_or_default();
        req.body(body.into()).map_err(broken)
    }

    fn plain(&self, method: Method, uri: &str) -> http::request::Builder {
        let host = match &self.address {
            Address::Unix(_) => "api.moby.localhost",
            Address::Tcp(authority) => authority,
        };
        Request::builder()
            .method(method)
            .uri(uri)
            .header(header::HOST, host)
            .header(header::USER_AGENT, "katalab-runner")
    }

    /// The version to speak. A daemon that does not say it gets the newest, and is asked
    /// again next time.
    async fn version(&self) -> Version {
        let agreed = self.version.get_or_try_init(|| self.negotiated()).await;
        *agreed.unwrap_or(&NEWEST)
    }

    async fn negotiated(&self) -> Answer<Version> {
        let uri = format!("{}/_ping", self.base);
        let ping = async |method| {
            let req = self.plain(method, &uri).body(Full::default());
            self.send(req.map_err(broken)?).await
        };
        let headers: HeaderMap = match ping(Method::HEAD).await {
            Ok((answer, _)) if answer.status() == StatusCode::OK => answer.headers().clone(),
            _ => {
                let (answer, _link) = ping(Method::GET).await?;
                refused(answer).await?.headers().clone()
            }
        };
        let Some(theirs) = headers.get("api-version").filter(|v| !v.is_empty()) else {
            return Ok(NEWEST);
        };
        let theirs = theirs.to_str().ok().and_then(Version::parse);
        match theirs {
            Some(v) if v >= OLDEST => Ok(v.min(NEWEST)),
            _ => Err(broken("the daemon speaks another version")),
        }
    }

    /// Sends it on a connection of its own, which lasts as long as what comes back with the
    /// answer.
    async fn send(
        &self,
        req: Request<Full<Bytes>>,
    ) -> Answer<(http::Response<Incoming>, JoinSet<()>)> {
        let stream = timeout(Duration::from_secs(10), self.connect()).await;
        let stream = stream
            .unwrap_or_else(|_| Err(io::ErrorKind::TimedOut.into()))
            .map_err(|e| {
                let host = &self.host;
                Problem::new(format!(
                    "failed to connect to the docker API at {host}; \
                     check if the path is correct and if the daemon is running: {e}"
                ))
            })?;
        let shaken = http1::handshake(TokioIo::new(stream)).await;
        let (mut sender, connection) = shaken.map_err(broken)?;
        let mut link = JoinSet::new();
        link.spawn(async move {
            // What goes wrong there is told to the one who waits for the answer.
            let _ = connection.with_upgrades().await;
        });
        let answer = sender.send_request(req).await.map_err(broken)?;
        Ok((answer, link))
    }

    async fn connect(&self) -> io::Result<Box<dyn Stream>> {
        match &self.address {
            Address::Unix(path) => unix(path).await,
            Address::Tcp(authority) => Ok(Box::new(TcpStream::connect(authority).await?)),
        }
    }
}

#[cfg(unix)]
async fn unix(path: &str) -> io::Result<Box<dyn Stream>> {
    Ok(Box::new(tokio::net::UnixStream::connect(path).await?))
}

#[cfg(not(unix))]
async fn unix(_: &str) -> io::Result<Box<dyn Stream>> {
    Err(io::ErrorKind::Unsupported.into())
}

fn decoded<T: DeserializeOwned>(body: &[u8]) -> Answer<T> {
    let made = serde_json::from_slice(body);
    made.map_err(|e| Problem::new(format!("the daemon's answer makes no sense: {e}")))
}

/// An answer that is a refusal becomes a [`Problem`] with the daemon's words.
async fn refused(answer: http::Response<Incoming>) -> Answer<http::Response<Incoming>> {
    #[derive(serde::Deserialize)]
    struct Said {
        #[serde(default)]
        message: String,
    }
    let status = answer.status();
    if status.is_success() || status.is_redirection() {
        return Ok(answer);
    }
    let body = http_body_util::Limited::new(answer.into_body(), 1 << 20);
    let text = match body.collect().await {
        Ok(body) => String::from_utf8_lossy(&body.to_bytes()).into_owned(),
        Err(e) => e.to_string(),
    };
    let said = serde_json::from_str(&text).map_or(text, |s: Said| s.message);
    let said = match said.trim() {
        "" => format!("API returned a {status} but provided no error-message"),
        said => said.to_owned(),
    };
    Err(Problem {
        status: Some(status),
        text: format!("Error response from daemon: {said}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts() {
        let unix = Engine::new("unix:///run/sandbox/docker.sock").unwrap();
        assert!(matches!(unix.address, Address::Unix(p) if p == "/run/sandbox/docker.sock"));
        let tcp = Engine::new("tcp://127.0.0.1:2375/below/").unwrap();
        assert!(matches!(tcp.address, Address::Tcp(a) if a == "127.0.0.1:2375"));
        assert_eq!(tcp.base, "/below");
        for host in ["", "unix://", "tcp://", "/run/docker.sock", "https://a:1"] {
            let no = Engine::new(host).err().unwrap();
            let want = format!("unable to parse docker host `{host}`");
            assert_eq!(no.to_string(), want);
        }
    }

    #[test]
    fn versions() {
        assert_eq!(Version::parse("1.57"), Some(NEWEST));
        assert!(Version(1, 9) < OLDEST && Version(2, 0) > NEWEST);
        for no in ["", "1", "v1.50", "1.x"] {
            assert_eq!(Version::parse(no), None, "{no}");
        }
    }
}
