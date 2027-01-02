//! What every sign-in with an authorisation code does (RFC 6749, with PKCE): secrets that
//! nobody guesses, forms, and an HTTP client that goes nowhere else.

use std::time::Duration;

use aws_lc_rs::{digest, rand};
use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD as BASE64;
use http::{StatusCode, header};
use katalab_core::account::Attempt;
use katalab_core::kernel::Result;
use reqwest::RequestBuilder;
use url::form_urlencoded;

/// Bytes of one answer.
const MAX_ANSWER: usize = 1 << 20;

/// Talks with a provider. It follows no redirect: one could carry the secret somewhere
/// else.
pub(super) fn http(patience: Duration) -> Result<reqwest::Client> {
    let client = reqwest::Client::builder()
        .timeout(patience)
        .redirect(reqwest::redirect::Policy::none());
    Ok(client.build()?)
}

/// Sends it and reads the answer, whatever its status is.
pub(super) async fn answer(request: RequestBuilder) -> Result<(StatusCode, Vec<u8>), String> {
    let mut answer = request.send().await.map_err(|e| chain(&e))?;
    let mut body = Vec::new();
    while let Some(part) = answer.chunk().await.map_err(|e| chain(&e))? {
        body.extend_from_slice(&part);
        if body.len() > MAX_ANSWER {
            return Err("the answer is too long".into());
        }
    }
    Ok((answer.status(), body))
}

/// An error with what caused it: reqwest alone says "error sending request".
fn chain(e: &dyn std::error::Error) -> String {
    let more = std::iter::successors(e.source(), |e| e.source());
    more.fold(e.to_string(), |text, e| format!("{text}: {e}"))
}

/// The fields of a form, or of an address.
pub(super) fn encoded(fields: &[(&str, &str)]) -> String {
    let mut text = form_urlencoded::Serializer::new(String::new());
    text.extend_pairs(fields).finish()
}

/// Sends a form.
pub(super) fn form(
    http: &reqwest::Client,
    address: &str,
    fields: &[(&str, &str)],
) -> RequestBuilder {
    let form = "application/x-www-form-urlencoded";
    let request = http.post(address).header(header::CONTENT_TYPE, form);
    request.body(encoded(fields))
}

/// A new try to sign in.
pub(super) fn attempt() -> Result<Attempt> {
    Ok(Attempt {
        state: unguessable()?,
        nonce: unguessable()?,
        // It needs 43 characters at least.
        verifier: unguessable()? + &unguessable()?,
    })
}

/// 26 letters and digits, which are 130 bits.
fn unguessable() -> Result<String> {
    const LETTERS: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut random = [0; 26];
    rand::fill(&mut random)?;
    let letters = random.iter().map(|b| LETTERS[usize::from(b % 32)]);
    Ok(letters.map(char::from).collect())
}

/// What the browser may see of the verifier (RFC 7636).
pub(super) fn challenge(a: &Attempt) -> String {
    BASE64.encode(digest::digest(&digest::SHA256, a.verifier.as_bytes()))
}
