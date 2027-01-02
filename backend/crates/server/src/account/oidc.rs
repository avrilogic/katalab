//! Signs people in at an OpenID Connect provider: the authorisation code flow with PKCE.
//! It knows the provider by its issuer only, and says nothing about a person but what the
//! provider calls them.
//!
//! Not `idp_kit::Provider`: that one also asks for name and address, and lets the person
//! choose an account at every sign-in.

use std::sync::Arc;
use std::time::{Duration, Instant};

use http::StatusCode;
use jsonwebtoken::jwk::Jwk;
use jsonwebtoken::{Algorithm, DecodingKey, Header, Validation};
use katalab_core::account::{Answer, Attempt, Idp, Subject, Why};
use katalab_core::kernel::{Error, Kind, Result, Time, async_trait, fault, refusal};
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::Mutex;
use url::form_urlencoded;

use super::flow::{answer, attempt, challenge, encoded, form, http};

/// How long the provider's description counts. Short, because asking again is how the
/// button notices that the provider is gone.
const KEPT_FOR: Duration = Duration::from_secs(60);
/// How long a provider that did not answer is left alone: anybody may use the button.
const FAILED_FOR: Duration = Duration::from_secs(10);
const PATIENCE: Duration = Duration::from_secs(5);
/// How much the clocks may differ where a token says from when on it counts.
const EARLY: i64 = 5 * 60;

/// What a provider may sign with. No HMAC: with our own secret it proves nothing.
const ALGORITHMS: [Algorithm; 9] = [
    Algorithm::RS256,
    Algorithm::RS384,
    Algorithm::RS512,
    Algorithm::ES256,
    Algorithm::ES384,
    Algorithm::PS256,
    Algorithm::PS384,
    Algorithm::PS512,
    Algorithm::EdDSA,
];

/// Implements [`Idp`].
pub struct Client {
    issuer: String,
    id: String,
    secret: String,
    redirect: String,
    http: reqwest::Client,
    /// Held while asking, so that one visitor asks and the others wait for the same answer.
    known: Mutex<Option<Known>>,
}

struct Known {
    asked: Instant,
    /// Or why it cannot be reached.
    found: Result<Arc<Provider>, String>,
}

/// What the provider says about itself.
struct Provider {
    authorize: String,
    token: String,
    keys_at: String,
    algorithms: Vec<Algorithm>,
    /// Whether the secret goes into the header of a request at the token endpoint.
    basic: bool,
    /// Its answers say who sent them (RFC 9207).
    names_itself: bool,
    /// The ones it signs with, as they were fetched last.
    keys: Mutex<Vec<Jwk>>,
}

fn away(why: String) -> Error {
    let msg = "the identity provider cannot be reached; try again later";
    refusal(Kind::Unavailable, msg).because(why)
}

/// A foreign text for the log.
fn short(text: &str) -> String {
    format!("{:?}", text.chars().take(80).collect::<String>())
}

/// What stands in an ID token. That `exp` is missing is as if it was over long ago.
#[derive(Deserialize)]
struct Claims {
    #[serde(default)]
    iss: String,
    aud: Audience,
    #[serde(default)]
    exp: f64,
    nbf: Option<f64>,
    #[serde(default)]
    nonce: String,
    #[serde(default)]
    sub: String,
    azp: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Audience {
    One(String),
    Many(Vec<String>),
}

impl Audience {
    fn all(&self) -> &[String] {
        match self {
            Audience::One(one) => std::slice::from_ref(one),
            Audience::Many(all) => all,
        }
    }
}

impl Claims {
    /// Who it names, if it is from this issuer, for this client and for this sign-in.
    fn hold(self, issuer: &str, id: &str, nonce: &str, now: Time) -> Result<Subject, String> {
        // Google leaves out the scheme in some, and says so.
        let google = issuer == "https://accounts.google.com" && self.iss == "accounts.google.com";
        if self.iss != issuer && !google {
            let other = short(&self.iss);
            return Err(format!("issued by a different provider, {other}"));
        }
        let audience = self.aud.all();
        if !audience.iter().any(|a| a == id) {
            return Err(format!("the audience is {}", short(&audience.join(" "))));
        }
        let moment = |seconds: f64| i128::from(seconds as i64) * 1_000_000_000;
        let now = now.unix_timestamp_nanos();
        if moment(self.exp) < now {
            return Err("expired".into());
        }
        if self
            .nbf
            .is_some_and(|nbf| now + moment(EARLY as f64) < moment(nbf))
        {
            return Err("it does not count yet".into());
        }
        if nonce.is_empty() || self.nonce != nonce {
            return Err("of another sign-in".into());
        }
        let party = self.azp.as_deref().unwrap_or_default();
        if party != id && (!party.is_empty() || audience.len() > 1) {
            return Err("for somebody else".into());
        }
        if self.sub.is_empty() {
            return Err("without a person".into());
        }
        Ok(Subject {
            issuer: self.iss,
            sub: self.sub,
        })
    }
}

/// What a token says, if one of these keys has signed it.
fn signed(raw: &str, header: &Header, keys: &[Jwk]) -> Option<Value> {
    let mut rules = Validation::new(header.alg);
    // Only the signature; the claims are looked at in `Claims::hold`.
    rules.required_spec_claims.clear();
    (rules.validate_exp, rules.validate_aud) = (false, false);
    let kid = header.kid.as_deref().unwrap_or_default();
    let named = |key: &&Jwk| kid.is_empty() || key.common.key_id.as_deref() == Some(kid);
    keys.iter().filter(named).find_map(|key| {
        let key = DecodingKey::from_jwk(key).ok()?;
        let token = jsonwebtoken::decode::<Value>(raw, &key, &rules).ok()?;
        Some(token.claims)
    })
}

impl Client {
    /// `redirect` is our address the provider sends people back to. It opens no
    /// connection.
    pub fn new(issuer: &str, id: &str, secret: &str, redirect: &str) -> Result<Client> {
        Ok(Client {
            issuer: issuer.to_owned(),
            id: id.to_owned(),
            secret: secret.to_owned(),
            redirect: redirect.to_owned(),
            http: http(PATIENCE)?,
            known: Mutex::default(),
        })
    }

    /// The provider's description of itself.
    async fn discover(&self) -> Result<Arc<Provider>> {
        let mut known = self.known.lock().await;
        let counts = |k: &&Known| match k.found {
            Ok(_) => k.asked.elapsed() < KEPT_FOR,
            Err(_) => k.asked.elapsed() < FAILED_FOR,
        };
        let found = match known.as_ref().filter(counts) {
            Some(known) => known.found.clone(),
            None => {
                // A browser that gives up ends this here. It says nothing about the
                // provider, and nothing is kept of it.
                let found = self.ask().await.map(Arc::new);
                let asked = Instant::now();
                *known = Some(Known {
                    asked,
                    found: found.clone(),
                });
                found
            }
        };
        found.map_err(away)
    }

    async fn get(&self, address: &str) -> Result<Vec<u8>, String> {
        match answer(self.http.get(address)).await? {
            (StatusCode::OK, body) => Ok(body),
            (status, _) => Err(format!("{address} answered {}", status.as_u16())),
        }
    }

    async fn ask(&self) -> Result<Provider, String> {
        #[derive(Deserialize)]
        struct Description {
            issuer: Option<String>,
            authorization_endpoint: Option<String>,
            token_endpoint: Option<String>,
            jwks_uri: Option<String>,
            token_endpoint_auth_methods_supported: Option<Vec<String>>,
            id_token_signing_alg_values_supported: Option<Vec<String>>,
            authorization_response_iss_parameter_supported: Option<bool>,
        }
        let base = self.issuer.strip_suffix('/').unwrap_or(&self.issuer);
        let at = format!("{base}/.well-known/openid-configuration");
        let d: Description = serde_json::from_slice(&self.get(&at).await?)
            .map_err(|e| format!("its description cannot be read: {e}"))?;
        let issuer = d.issuer.unwrap_or_default();
        if issuer != self.issuer {
            return Err(format!("it calls itself {}", short(&issuer)));
        }

        let endpoint = |address: Option<String>| {
            let address = address.unwrap_or_default();
            // In the clear only if the provider itself is, which is one on this machine
            // (config).
            let clear = address.starts_with("http://") && !self.issuer.starts_with("https://");
            match address.starts_with("https://") || clear {
                true => Ok(address),
                false => Err(format!("its endpoint {address:?} is not https")),
            }
        };
        let methods = d.token_endpoint_auth_methods_supported.unwrap_or_default();
        let offered = d.id_token_signing_alg_values_supported.unwrap_or_default();
        let offered = offered.iter().filter_map(|a| a.parse::<Algorithm>().ok());
        let mut algorithms: Vec<_> = offered.filter(|a| ALGORITHMS.contains(a)).collect();
        if algorithms.is_empty() {
            algorithms.push(Algorithm::RS256); // the one that everybody must have
        }
        Ok(Provider {
            authorize: endpoint(d.authorization_endpoint)?,
            token: endpoint(d.token_endpoint)?,
            keys_at: endpoint(d.jwks_uri)?,
            algorithms,
            // Said outright: trying both would show the provider the code twice, and it
            // works once.
            basic: methods.is_empty() || methods.iter().any(|m| m == "client_secret_basic"),
            names_itself: d
                .authorization_response_iss_parameter_supported
                .unwrap_or_default(),
            keys: Mutex::default(),
        })
    }

    /// The code for an ID token.
    async fn redeem(&self, p: &Provider, code: &str, verifier: &str) -> Result<String> {
        let mut fields = vec![
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", &self.redirect),
            ("code_verifier", verifier),
        ];
        let request = if p.basic {
            // Both are encoded like a form first (RFC 6749, 2.3.1).
            let plain = |s: &str| form_urlencoded::byte_serialize(s.as_bytes()).collect::<String>();
            let request = form(&self.http, &p.token, &fields);
            request.basic_auth(plain(&self.id), Some(plain(&self.secret)))
        } else {
            fields.extend([
                ("client_id", self.id.as_str()),
                ("client_secret", &self.secret),
            ]);
            form(&self.http, &p.token, &fields)
        };
        let (status, body) = answer(request).await.map_err(away)?;
        let said = serde_json::from_slice::<Value>(&body);
        let text = |name: &str| match &said {
            Ok(said) => said[name].as_str().unwrap_or_default(),
            Err(_) => "",
        };
        if !status.is_success() || !text("error").is_empty() {
            // Without its body, which may repeat what we sent.
            let (status, error) = (status.as_u16(), short(text("error")));
            let why = format!("the token endpoint answered {status} {error}");
            return Err(match status {
                ..500 => fault(why),
                _ => away(why),
            });
        }
        if let Err(e) = &said {
            return Err(away(format!("the tokens cannot be read: {e}")));
        }
        if text("access_token").is_empty() {
            return Err(away("there is no access token".into()));
        }
        Ok(text("id_token").to_owned())
    }

    /// What an ID token says, if the provider has signed it.
    async fn claims(&self, p: &Provider, raw: &str) -> Result<Claims, String> {
        let header = jsonwebtoken::decode_header(raw).map_err(|e| e.to_string())?;
        if !p.algorithms.contains(&header.alg) {
            return Err(format!("{:?} is not accepted", header.alg));
        }
        let mut keys = p.keys.lock().await;
        let mut said = signed(raw, &header, &keys);
        if said.is_none() {
            // It may have a new one.
            *keys = self.keys(p).await?;
            said = signed(raw, &header, &keys);
        }
        let said = said.ok_or("none of the provider's keys has signed it")?;
        serde_json::from_value(said).map_err(|e| e.to_string())
    }

    async fn keys(&self, p: &Provider) -> Result<Vec<Jwk>, String> {
        #[derive(Deserialize)]
        struct Published {
            keys: Vec<Value>,
        }
        let all: Published = serde_json::from_slice(&self.get(&p.keys_at).await?)
            .map_err(|e| format!("the provider's keys cannot be read: {e}"))?;
        // One that nobody here can read is skipped: there may be others.
        let all = all.keys.into_iter();
        Ok(all.filter_map(|k| serde_json::from_value(k).ok()).collect())
    }
}

#[async_trait]
impl Idp for Client {
    /// "openid" is all we ask for: no name and no address.
    async fn begin(&self, again: bool) -> Result<(String, Attempt)> {
        let p = self.discover().await?;
        let a = attempt()?;
        let challenge = challenge(&a);
        let mut asked = vec![
            ("client_id", self.id.as_str()),
            ("redirect_uri", &self.redirect),
            ("response_type", "code"),
            ("scope", "openid"),
            ("state", &a.state),
            ("nonce", &a.nonce),
            ("code_challenge", &challenge),
            ("code_challenge_method", "S256"),
        ];
        if again {
            asked.push(("prompt", "login"));
        }
        let mark = if p.authorize.contains('?') { '&' } else { '?' };
        Ok((format!("{}{mark}{}", p.authorize, encoded(&asked)), a))
    }

    async fn finish(&self, a: &Attempt, answer: &Answer) -> Result<Subject> {
        let p = self.discover().await?;
        let from = &answer.issuer;
        if *from != self.issuer && (!from.is_empty() || p.names_itself) {
            return Err(fault(format!("the answer comes from {}", short(from))));
        }
        if !answer.error.is_empty() || answer.code.is_empty() {
            tracing::warn!(error = short(&answer.error), "identity provider");
            return Err(Why::IdpRefused.refusal());
        }
        let raw = self.redeem(&p, &answer.code, &a.verifier).await?;
        let who = self.claims(&p, &raw).await;
        let who = who.and_then(|c| c.hold(&self.issuer, &self.id, &a.nonce, Time::now_utc()));
        who.map_err(|why| fault(format!("ID token: {why}")))
    }
}

#[cfg(test)]
pub(super) mod tests;
