use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use aws_lc_rs::digest;
use aws_lc_rs::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair};
use axum::Router;
use axum::extract::State;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use base64::Engine;
use base64::prelude::{BASE64_STANDARD, BASE64_URL_SAFE_NO_PAD as BASE64};
use http::{HeaderMap, header};
use jsonwebtoken::EncodingKey;
use serde_json::json;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use url::Url;

use super::*;

const CLIENT: &str = "katalab";
const SECRET: &str = "a+secret/with:signs";
const REDIRECT: &str = "https://kata.test/auth/idp/callback";

/// An OpenID provider. It signs what the test gives it.
pub(crate) struct Fake {
    pub url: String,
    there: Arc<Mutex<There>>,
    server: JoinHandle<()>,
}

pub(crate) struct There {
    /// Its description of itself.
    pub about: Value,
    pub asked: usize,
    key: EncodingKey,
    /// What the token endpoint wants to see beside the code "x".
    pub client: (String, String, String),
    pub challenge: String,
    /// What it answers then.
    pub token: String,
}

impl Drop for Fake {
    fn drop(&mut self) {
        self.server.abort();
    }
}

impl Fake {
    pub async fn start() -> Fake {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let about = json!({
            "issuer": url,
            "authorization_endpoint": format!("{url}/authorize"),
            "token_endpoint": format!("{url}/token"),
            "jwks_uri": format!("{url}/keys"),
            "id_token_signing_alg_values_supported": ["ES256"],
            "authorization_response_iss_parameter_supported": true,
        });
        let there = Arc::new(Mutex::new(There {
            about,
            asked: 0,
            key: new_key(),
            client: (CLIENT.into(), SECRET.into(), REDIRECT.into()),
            challenge: String::new(),
            token: String::new(),
        }));
        let app = Router::new()
            .route("/.well-known/openid-configuration", get(describe))
            .route("/keys", get(keys))
            .route("/token", post(token))
            .with_state(there.clone());
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Fake { url, there, server }
    }

    pub fn there(&self) -> MutexGuard<'_, There> {
        self.there.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn client(&self) -> Client {
        Client::new(&self.url, CLIENT, SECRET, REDIRECT).unwrap()
    }
}

type Shared = State<Arc<Mutex<There>>>;

async fn describe(State(there): Shared) -> String {
    let mut there = there.lock().unwrap();
    there.asked += 1;
    there.about.to_string()
}

async fn keys(State(there): Shared) -> String {
    let key = Jwk::from_encoding_key(&there.lock().unwrap().key, Algorithm::ES256).unwrap();
    let mut key = serde_json::to_value(key).unwrap();
    key["kid"] = json!("one");
    json!({ "keys": [{"kty": "new", "kid": "strange"}, key] }).to_string()
}

async fn token(State(there): Shared, headers: HeaderMap, body: String) -> Response {
    let there = there.lock().unwrap();
    let read = |text: &str| -> HashMap<String, String> {
        form_urlencoded::parse(text.as_bytes())
            .into_owned()
            .collect()
    };
    let form = read(&body);
    let text = |name: &str| form.get(name).cloned().unwrap_or_default();
    let basic = headers.get(header::AUTHORIZATION).map(|sent| {
        let sent = sent.to_str().unwrap().strip_prefix("Basic ").unwrap();
        let sent = String::from_utf8(BASE64_STANDARD.decode(sent).unwrap()).unwrap();
        let (id, secret) = sent.split_once(':').unwrap();
        let plain = read(&format!("id={id}&secret={secret}"));
        (plain["id"].clone(), plain["secret"].clone())
    });
    let (id, secret) = basic.unwrap_or_else(|| (text("client_id"), text("client_secret")));
    let verifier = digest::digest(&digest::SHA256, text("code_verifier").as_bytes());
    if (id, secret, text("redirect_uri")) != there.client
        || text("grant_type") != "authorization_code"
        || text("code") != "x"
        || BASE64.encode(verifier) != there.challenge
    {
        let no = json!({ "error": "invalid_grant", "error_description": SECRET });
        return (StatusCode::BAD_REQUEST, no.to_string()).into_response();
    }
    let all = json!({ "access_token": "a", "token_type": "Bearer", "id_token": there.token });
    all.to_string().into_response()
}

fn new_key() -> EncodingKey {
    let pair = EcdsaKeyPair::generate(&ECDSA_P256_SHA256_FIXED_SIGNING).unwrap();
    EncodingKey::from_ec_der(pair.to_pkcs8v1().unwrap().as_ref())
}

/// Makes a token; of another alg than ES256 it has no signature that holds.
pub(crate) fn sign(key: &EncodingKey, alg: &str, claims: &Value) -> String {
    let head = json!({ "alg": alg, "kid": "one" }).to_string();
    let text = format!(
        "{}.{}",
        BASE64.encode(head),
        BASE64.encode(claims.to_string())
    );
    let signature = match alg {
        "ES256" => jsonwebtoken::crypto::sign(text.as_bytes(), key, Algorithm::ES256).unwrap(),
        _ => BASE64.encode("x"),
    };
    format!("{text}.{signature}")
}

/// The fields of the address where the browser is sent.
pub(crate) fn query(to: &str) -> HashMap<String, String> {
    let to = Url::parse(to).unwrap();
    to.query_pairs().into_owned().collect()
}

struct Try {
    about: Value,
    answer: Answer,
    claims: Value,
    stranger: bool,
    alg: &'static str,
}

#[tokio::test]
async fn sign_in() {
    type Case = (&'static str, fn(&mut Try), &'static str);
    // The last one is a part of the error; empty: signed in.
    let cases: [Case; 21] = [
        ("as it should be", |_| {}, ""),
        (
            "several audiences, made for us",
            |t| {
                t.claims["aud"] = json!([CLIENT, "other"]);
                t.claims["azp"] = json!(CLIENT);
            },
            "",
        ),
        (
            "a provider that does not name itself",
            |t| {
                t.about["authorization_response_iss_parameter_supported"] = Value::Null;
                t.answer.issuer.clear();
            },
            "",
        ),
        (
            "a secret in the form",
            |t| t.about["token_endpoint_auth_methods_supported"] = json!(["client_secret_post"]),
            "",
        ),
        (
            "another nonce",
            |t| t.claims["nonce"] = json!("x"),
            "another sign-in",
        ),
        (
            "no nonce",
            |t| {
                t.claims.as_object_mut().unwrap().remove("nonce");
            },
            "another sign-in",
        ),
        (
            "another audience",
            |t| t.claims["aud"] = json!("other"),
            "audience",
        ),
        (
            "made for another",
            |t| t.claims["azp"] = json!("other"),
            "somebody else",
        ),
        (
            "audiences without azp",
            |t| t.claims["aud"] = json!([CLIENT, "other"]),
            "somebody else",
        ),
        (
            "another issuer",
            |t| t.claims["iss"] = json!("https://evil.test"),
            "issued by a different provider",
        ),
        ("expired", |t| t.claims["exp"] = json!(now() - 1), "expired"),
        (
            "not yet",
            |t| t.claims["nbf"] = json!(now() + 400),
            "not count yet",
        ),
        (
            "without a person",
            |t| t.claims["sub"] = json!(""),
            "without a person",
        ),
        (
            "a key of somebody else",
            |t| t.stranger = true,
            "ID token: none of",
        ),
        ("no signature", |t| t.alg = "none", "ID token"),
        ("signed with the secret", |t| t.alg = "HS256", "ID token"),
        ("another algorithm", |t| t.alg = "RS256", "ID token"),
        (
            "the answer of another",
            |t| t.answer.issuer = "https://evil.test".into(),
            "the answer comes from",
        ),
        (
            "an answer of nobody",
            |t| t.answer.issuer.clear(),
            "the answer comes from",
        ),
        ("no code", |t| t.answer.code.clear(), "did not sign you in"),
        (
            "another code",
            |t| t.answer.code = "y".into(),
            r#"400 "invalid_grant""#,
        ),
    ];
    for (name, change, want) in cases {
        let f = Fake::start().await;
        let client = f.client();
        let (to, at) = client.begin(false).await.unwrap();
        assert!(to.starts_with(&format!("{}/authorize?", f.url)), "{to}");
        let q = query(&to);
        for (field, value) in [
            ("response_type", "code"),
            ("client_id", CLIENT),
            ("scope", "openid"),
            ("code_challenge_method", "S256"),
            ("redirect_uri", REDIRECT),
            ("state", &at.state),
            ("nonce", &at.nonce),
        ] {
            assert_eq!(q[field], value, "{field}");
        }
        assert!(!q.contains_key("prompt"));

        let mut t = Try {
            about: f.there().about.clone(),
            answer: Answer {
                state: at.state.clone(),
                code: "x".into(),
                issuer: f.url.clone(),
                error: String::new(),
            },
            claims: json!({
                "iss": f.url, "sub": "s-1", "aud": CLIENT, "nonce": at.nonce, "exp": now() + 60,
            }),
            stranger: false,
            alg: "ES256",
        };
        change(&mut t);
        {
            let mut there = f.there();
            there.about = t.about;
            there.challenge = q["code_challenge"].clone();
            there.token = match t.stranger {
                true => sign(&new_key(), t.alg, &t.claims),
                false => sign(&there.key, t.alg, &t.claims),
            };
        }
        *client.known.lock().await = None; // the description may have changed

        match client.finish(&at, &t.answer).await {
            Ok(who) => {
                assert_eq!(want, "", "{name}");
                assert_eq!((who.issuer, who.sub.as_str()), (f.url.clone(), "s-1"));
            }
            Err(e) => {
                let text = e.to_string();
                assert!(!want.is_empty() && text.contains(want), "{name}: {text}");
                assert!(!text.contains(SECRET), "{name}: {text}");
                assert!(!e.is(Kind::Unavailable), "{name}: {text}");
            }
        }
    }
}

fn now() -> i64 {
    Time::now_utc().unix_timestamp()
}

#[tokio::test]
async fn connecting_signs_in_anew() {
    let f = Fake::start().await;
    let (to, _) = f.client().begin(true).await.unwrap();
    assert_eq!(query(&to)["prompt"], "login");
}

/// The person may not use KataLab, or has turned back.
#[tokio::test]
async fn refused() {
    let f = Fake::start().await;
    let answer = Answer {
        error: "access_denied".into(),
        issuer: f.url.clone(),
        ..Answer::default()
    };
    let e = f.client().finish(&Attempt::default(), &answer).await;
    assert_eq!(e.unwrap_err().cause(), Some(&Why::IdpRefused));
}

/// So much time passes.
async fn later(client: &Client, time: Duration) {
    let mut known = client.known.lock().await;
    let known = known.as_mut().unwrap();
    known.asked = known.asked.checked_sub(time).unwrap();
}

#[tokio::test]
async fn out_of_reach() {
    let f = Fake::start().await;
    let client = f.client();
    client.begin(false).await.unwrap();
    // It answers, but with nonsense.
    let about = std::mem::take(&mut f.there().about);
    client.begin(false).await.unwrap();
    assert_eq!(f.there().asked, 1, "within the minute it is not asked");
    later(&client, KEPT_FOR).await;
    for _ in 0..2 {
        let e = client.begin(false).await.unwrap_err();
        assert!(e.is(Kind::Unavailable), "gone: {e}");
    }
    assert_eq!(f.there().asked, 2, "one that failed is left alone");
    f.there().about = about;
    later(&client, FAILED_FOR).await;
    client.begin(false).await.unwrap();

    later(&client, KEPT_FOR).await;
    // The browser gives up before there is an answer, which says nothing about the
    // provider.
    let gone = tokio::select! {
        biased;
        _ = client.begin(false) => false,
        () = tokio::task::yield_now() => true,
    };
    assert!(gone);
    client.begin(false).await.unwrap();
}

/// Nothing goes to an endpoint in the clear when the provider is not in the clear itself,
/// and nothing follows a redirect.
#[tokio::test]
async fn safe_endpoints() {
    let f = Fake::start().await;
    f.there().about["token_endpoint"] = json!("ftp://evil.test/token");
    let e = f.client().begin(false).await.unwrap_err();
    assert!(e.is(Kind::Unavailable), "{e}");

    let good = Fake::start().await;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let moved = format!("http://{}", listener.local_addr().unwrap());
    let to = format!("{}/.well-known/openid-configuration", good.url);
    good.there().about["issuer"] = json!(moved);
    let app = Router::new().fallback(async move || Redirect::temporary(&to));
    let server = tokio::spawn(async move { axum::serve(listener, app).await });
    let client = Client::new(&moved, CLIENT, SECRET, REDIRECT).unwrap();
    let e = client.begin(false).await.unwrap_err();
    assert!(e.is(Kind::Unavailable), "{e}");
    assert_eq!(good.there().asked, 0);
    server.abort();
}
