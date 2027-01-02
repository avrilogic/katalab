use serde_json::{Value, json};

use super::super::oidc::tests::{Fake, query};
use super::*;

const SECRET: &str = "a+secret/with:signs";
const REDIRECT: &str = "https://kata.test/auth/google/callback";

/// A token as Google makes them. Nobody looks at its signature.
fn token(claims: &Value) -> String {
    format!("e30.{}.x", BASE64.encode(claims.to_string()))
}

fn claims(issuer: &str, nonce: &str, exp: i64) -> Value {
    json!({
        "iss": issuer, "aud": "us", "exp": exp, "nonce": nonce, "sub": "g-1",
        "email": "ada@example.org", "email_verified": true, "name": "Ada", "hd": "example.org",
    })
}

fn client(issuer: &str) -> Client {
    Client::new(issuer, "us", SECRET, REDIRECT).unwrap()
}

#[tokio::test]
async fn there_and_back() {
    let f = Fake::start().await;
    f.there().client = ("us".into(), SECRET.into(), REDIRECT.into());
    let google = client(&format!("{}/", f.url));
    let (to, a) = google.begin().await.unwrap();
    assert!(to.starts_with(&format!("{}/authorize?", f.url)), "{to}");
    let q = query(&to);
    for (field, value) in [
        ("client_id", "us"),
        ("redirect_uri", REDIRECT),
        ("response_type", "code"),
        ("scope", "openid email profile"),
        ("state", &a.state),
        ("nonce", &a.nonce),
        ("prompt", "select_account"),
        ("code_challenge_method", "S256"),
    ] {
        assert_eq!(q[field], value, "{field}");
    }
    assert!(a.verifier.len() >= 43 && a.state != a.nonce);

    f.there().challenge = q["code_challenge"].clone();
    let exp = Time::now_utc().unix_timestamp() + 60;
    f.there().token = token(&claims(&f.url, &a.nonce, exp));
    let who = google.finish(&a, &a.state, "x").await.unwrap();
    let want = Identity {
        sub: "g-1".into(),
        email: "ada@example.org".into(),
        name: "Ada".into(),
        verified: true,
        hosted_domain: "example.org".into(),
    };
    assert_eq!(who, want);
    assert_eq!(f.there().asked, 1, "its description is asked for once");

    let nobody = Attempt::default();
    for (a, state, code) in [
        (&a, "other", "x"),
        (&a, a.state.as_str(), ""),
        (&nobody, "", "x"),
    ] {
        let e = google.finish(a, state, code).await.unwrap_err();
        assert_eq!(e.cause(), Some(&Why::Interrupted));
    }
    let e = google.finish(&a, &a.state, "y").await.unwrap_err();
    assert!(e.is(Kind::Unavailable) && !format!("{e:?}").contains(SECRET));
}

#[tokio::test]
async fn out_of_reach() {
    let f = Fake::start().await;
    let google = client(&f.url);
    let about = std::mem::take(&mut f.there().about);
    assert!(google.begin().await.unwrap_err().is(Kind::Unavailable));
    f.there().about = about.clone();
    f.there().about["issuer"] = json!("https://evil.test");
    assert!(google.begin().await.unwrap_err().is(Kind::Unavailable));
    f.there().about = about;
    google.begin().await.unwrap();
}

#[test]
fn only_our_own_token_counts() {
    const NOW: i64 = 1_800_000_000;
    let now = Time::from_unix_timestamp(NOW).unwrap();
    let google = client(ISSUER);
    let good = claims(ISSUER, "n", NOW + 1);
    for (name, value, want) in [
        ("iss", json!("accounts.google.com"), ""),
        ("email_verified", json!(false), ""),
        ("iss", json!("https://evil.test"), "wrong issuer"),
        ("aud", json!("them"), "for somebody else"),
        ("aud", json!(["us", "them"]), "expected a string"),
        ("exp", json!(NOW), "expired"),
        ("nonce", json!("m"), "of another sign-in"),
        ("sub", json!(""), "without a person"),
        ("email_verified", json!("true"), "expected a boolean"),
    ] {
        let mut claims = good.clone();
        claims[name] = value.clone();
        let said = match google.identity(&token(&claims), "n", now) {
            Ok(who) => {
                assert_eq!(json!(who.verified), claims["email_verified"]);
                String::new()
            }
            Err(e) => e.to_string(),
        };
        assert!(said.contains(want), "{name}: {value}: {said}");
        assert_eq!(said.is_empty(), want.is_empty(), "{name}: {value}: {said}");
    }
    let unsaid = token(&claims(ISSUER, "", NOW + 1));
    assert!(google.identity(&unsaid, "", now).is_err(), "no nonce");
    for text in ["", "x", "a.b", "a.b.c.d", "e30.=.x"] {
        assert!(google.identity(text, "n", now).is_err(), "{text}");
    }
}
