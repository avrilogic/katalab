//! Signs people in at Google with OpenID Connect: the authorisation code flow with PKCE.

use std::time::Duration;

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD as BASE64;
use http::StatusCode;
use katalab_core::account::{Attempt, Google, Identity, Why};
use katalab_core::kernel::{Error, Kind, Result, Time, async_trait, fault, refusal};
use reqwest::RequestBuilder;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use tokio::sync::OnceCell;

use super::flow::{answer, attempt, challenge, encoded, form, http};

/// Google. Tests use one of their own.
pub const ISSUER: &str = "https://accounts.google.com";

const PATIENCE: Duration = Duration::from_secs(10);

/// Implements [`Google`].
pub struct Client {
    issuer: String,
    id: String,
    secret: String,
    redirect: String,
    http: reqwest::Client,
    ends: OnceCell<Endpoints>,
}

/// Where things are there.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Endpoints {
    issuer: String,
    authorization_endpoint: String,
    token_endpoint: String,
}

fn away(why: String) -> Error {
    let msg = "Google cannot be reached; try again later";
    refusal(Kind::Unavailable, msg).because(why)
}

async fn json<T: DeserializeOwned>(request: RequestBuilder) -> Result<T, String> {
    let (status, body) = answer(request).await?;
    if status != StatusCode::OK {
        return Err(format!("it answered {}", status.as_u16()));
    }
    serde_json::from_slice(&body).map_err(|e| e.to_string())
}

impl Client {
    /// `redirect` is our address Google sends people back to. It opens no connection.
    pub fn new(issuer: &str, id: &str, secret: &str, redirect: &str) -> Result<Client> {
        Ok(Client {
            issuer: issuer.trim_end_matches('/').to_owned(),
            id: id.to_owned(),
            secret: secret.to_owned(),
            redirect: redirect.to_owned(),
            http: http(PATIENCE)?,
            ends: OnceCell::new(),
        })
    }

    /// Asks until it is known once. Of several at a time one asks.
    async fn discover(&self) -> Result<&Endpoints> {
        let ask = async || {
            let at = format!("{}/.well-known/openid-configuration", self.issuer);
            let e: Endpoints = json(self.http.get(at)).await?;
            let there = !e.authorization_endpoint.is_empty() && !e.token_endpoint.is_empty();
            match e.issuer == self.issuer && there {
                true => Ok(e),
                false => Err("the description of the provider does not fit".to_owned()),
            }
        };
        self.ends.get_or_try_init(ask).await.map_err(away)
    }

    /// Reads an ID token. Its signature is not checked: it came straight from the issuer
    /// over TLS, and OpenID Connect Core 3.1.3.7 accepts that instead.
    fn identity(&self, token: &str, nonce: &str, now: Time) -> Result<Identity> {
        #[derive(Default, Deserialize)]
        #[serde(default)]
        struct Claims {
            iss: String,
            aud: String,
            exp: i64,
            nonce: String,
            sub: String,
            email: String,
            email_verified: bool,
            name: String,
            hd: String,
        }
        let bad = |why: &str| Err(fault(format!("ID token: {why}")));
        let parts: Vec<&str> = token.split('.').collect();
        let [_, claims, _] = parts[..] else {
            return bad("not a token");
        };
        let Ok(raw) = BASE64.decode(claims) else {
            return bad("not base64");
        };
        let t: Claims = match serde_json::from_slice(&raw) {
            Ok(t) => t,
            Err(e) => return bad(&e.to_string()),
        };
        if t.iss != self.issuer && format!("https://{}", t.iss) != self.issuer {
            return bad("wrong issuer");
        }
        if t.aud != self.id {
            return bad("for somebody else");
        }
        if t.exp <= now.unix_timestamp() {
            return bad("expired");
        }
        if nonce.is_empty() || t.nonce != nonce {
            return bad("of another sign-in");
        }
        if t.sub.is_empty() {
            return bad("without a person");
        }
        Ok(Identity {
            sub: t.sub,
            email: t.email,
            name: t.name,
            verified: t.email_verified,
            hosted_domain: t.hd,
        })
    }
}

#[async_trait]
impl Google for Client {
    async fn begin(&self) -> Result<(String, Attempt)> {
        let e = self.discover().await?;
        let a = attempt()?;
        let asked = encoded(&[
            ("client_id", &self.id),
            ("code_challenge", &challenge(&a)),
            ("code_challenge_method", "S256"),
            ("nonce", &a.nonce),
            ("prompt", "select_account"),
            ("redirect_uri", &self.redirect),
            ("response_type", "code"),
            ("scope", "openid email profile"),
            ("state", &a.state),
        ]);
        Ok((format!("{}?{asked}", e.authorization_endpoint), a))
    }

    async fn finish(&self, a: &Attempt, state: &str, code: &str) -> Result<Identity> {
        #[derive(Deserialize)]
        struct Tokens {
            #[serde(default)]
            id_token: String,
        }
        if a.state.is_empty() || state != a.state || code.is_empty() {
            return Err(Why::Interrupted.refusal());
        }
        let e = self.discover().await?;
        let fields = [
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", &self.redirect),
            ("client_id", &self.id),
            ("client_secret", &self.secret),
            ("code_verifier", &a.verifier),
        ];
        let tokens = json::<Tokens>(form(&self.http, &e.token_endpoint, &fields));
        let tokens = tokens.await.map_err(away)?;
        self.identity(&tokens.id_token, &a.nonce, Time::now_utc())
    }
}

#[cfg(test)]
mod tests;
