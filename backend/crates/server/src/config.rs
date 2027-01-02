//! Reads the settings from the environment.

use std::net::IpAddr;

use idp_kit::Secret;
use katalab_core::kernel::{Error, Kind, Result, refusal};
use url::Url;

/// Every setting; docu/configuration.md describes them. An empty text is one that is not set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub database_url: Secret,
    pub addr: String,
    pub cookie_secure: bool,
    pub trust_proxy: bool,
    /// The addresses of the runners; none means that no code runs.
    pub runners: Vec<String>,
    pub runner_token: Secret,

    /// The address people use, for links in mails and for coming back from Google or the
    /// identity provider.
    pub public_url: String,
    /// They may practise without an account.
    pub guests: bool,
    /// Lets people make an account by themselves.
    pub registration: bool,
    /// With port; empty means that no mails are sent.
    pub smtp_host: String,
    pub smtp_user: String,
    pub smtp_password: Secret,
    /// Allows a mail server without encryption, for tests.
    pub smtp_plain: bool,
    pub mail_from: String,
    pub google_id: String,
    pub google_secret: Secret,
    /// Another provider than Google, for tests.
    pub google_issuer: String,
    /// The operator's own identity provider whose client is configured by hand; empty means
    /// that there is none.
    pub idp_issuer: String,
    pub idp_id: String,
    pub idp_secret: Secret,
    /// Its name on the button.
    pub idp_label: String,
    /// Connects with idp instead: one line that it makes. `idp_label` may be empty then.
    pub idp_line: Secret,
    /// Holds imprint.md and privacy.md.
    pub legal_dir: String,

    /// Seals the keys of the tutor's providers; empty means that there is no tutor.
    pub secret_key: Secret,
    /// The addresses a provider may have.
    pub tutor_urls: Vec<String>,

    /// The operator's inbox for bug reports; empty means that there is none.
    pub postgate_url: String,
    pub postgate_key: Secret,

    /// Of this build, for reports. It is no setting: `main` sets it.
    pub version: String,
}

/// Where the service listens, also for `healthcheck`, which needs no more.
pub fn addr(get: impl Fn(&str) -> Option<String>) -> String {
    let addr = get("KATALAB_ADDR").unwrap_or_default();
    match addr.is_empty() {
        true => ":8820".into(),
        false => addr,
    }
}

fn wrong(msg: impl Into<String>) -> Error {
    refusal(Kind::Invalid, msg)
}

impl Config {
    /// Reads the process environment.
    pub fn from_env() -> Result<Config> {
        Config::load(|name| std::env::var(name).ok())
    }

    /// Reads `KATALAB_*` variables through `get`.
    pub fn load(get: impl Fn(&str) -> Option<String>) -> Result<Config> {
        let listen = addr(&get);
        let get = |name: &str| get(name).unwrap_or_default();
        let text = |name: &str| get(name).trim().to_owned();
        let secret = |name: &str| Secret::from(get(name));
        let boolean = |name: &str, default: bool| match get(name).as_str() {
            "" => Ok(default),
            "1" | "t" | "T" | "true" | "TRUE" | "True" => Ok(true),
            "0" | "f" | "F" | "false" | "FALSE" | "False" => Ok(false),
            v => Err(wrong(format!("{name} must be true or false, not {v:?}"))),
        };
        if get("KATALAB_DATABASE_URL").is_empty() {
            return Err(wrong("KATALAB_DATABASE_URL is missing"));
        }
        let mut c = Config {
            database_url: secret("KATALAB_DATABASE_URL"),
            addr: listen,
            cookie_secure: boolean("KATALAB_COOKIE_SECURE", true)?,
            trust_proxy: boolean("KATALAB_TRUST_PROXY", false)?,
            runners: runners(&get("KATALAB_RUNNERS"))?,
            runner_token: secret("KATALAB_RUNNER_TOKEN"),
            public_url: trimmed(&get("KATALAB_PUBLIC_URL")),
            guests: boolean("KATALAB_GUESTS", false)?,
            registration: boolean("KATALAB_REGISTRATION", false)?,
            smtp_host: get("KATALAB_SMTP_HOST"),
            smtp_user: get("KATALAB_SMTP_USER"),
            smtp_password: secret("KATALAB_SMTP_PASSWORD"),
            smtp_plain: boolean("KATALAB_SMTP_PLAIN", false)?,
            mail_from: get("KATALAB_MAIL_FROM"),
            google_id: get("KATALAB_GOOGLE_CLIENT_ID"),
            google_secret: secret("KATALAB_GOOGLE_CLIENT_SECRET"),
            google_issuer: get("KATALAB_GOOGLE_ISSUER"),
            idp_issuer: text("KATALAB_IDP_ISSUER"),
            idp_id: get("KATALAB_IDP_CLIENT_ID"),
            idp_secret: secret("KATALAB_IDP_CLIENT_SECRET"),
            idp_label: text("KATALAB_IDP_LABEL"),
            idp_line: text("KATALAB_IDP").into(),
            legal_dir: get("KATALAB_LEGAL_DIR"),
            secret_key: secret("KATALAB_SECRET_KEY"),
            tutor_urls: Vec::new(),
            postgate_url: trimmed(&text("KATALAB_POSTGATE_URL")),
            postgate_key: text("KATALAB_POSTGATE_KEY").into(),
            version: String::new(),
        };
        c.check_people()?;
        c.check_tutor(&get("KATALAB_TUTOR_URLS"))?;
        if is_set(&c.idp_line) && (!is_set(&c.secret_key) || c.public_url.is_empty()) {
            return Err(wrong(
                "KATALAB_IDP needs KATALAB_PUBLIC_URL, where idp sends people back to, and \
                 KATALAB_SECRET_KEY, which seals the connection",
            ));
        }
        c.check_reports()?;
        if !c.runners.is_empty() && c.runner_token.reveal().len() < 32 {
            return Err(wrong(
                "KATALAB_RUNNER_TOKEN must have at least 32 characters; runner and backend share it",
            ));
        }
        Ok(c)
    }

    /// What is about guests, registration and signing in.
    fn check_people(&mut self) -> Result<()> {
        let url = &self.public_url;
        if !url.is_empty() && address(url).is_none_or(|u| u.has_path) {
            return Err(wrong(format!(
                "KATALAB_PUBLIC_URL: {url:?} is no address like https://katalab.example.org"
            )));
        }
        let (mails, google) = (!self.smtp_host.is_empty(), !self.google_id.is_empty());
        if mails && self.mail_from.is_empty() {
            return Err(wrong("KATALAB_SMTP_HOST needs KATALAB_MAIL_FROM"));
        }
        if google != is_set(&self.google_secret) {
            return Err(wrong(
                "KATALAB_GOOGLE_CLIENT_ID and KATALAB_GOOGLE_CLIENT_SECRET belong together",
            ));
        }
        if self.public_url.is_empty() && (mails || google) {
            return Err(wrong("mails and Google need KATALAB_PUBLIC_URL"));
        }
        self.check_idp()?;
        if self.registration && !mails && !google && !is_set(&self.idp_line) {
            return Err(wrong(
                "KATALAB_REGISTRATION needs a mail server, Google or KATALAB_IDP",
            ));
        }
        Ok(())
    }

    /// The operator's identity provider.
    fn check_idp(&mut self) -> Result<()> {
        if self.idp_label.chars().count() > MAX_LABEL {
            return Err(wrong(format!(
                "KATALAB_IDP_LABEL has more than {MAX_LABEL} characters"
            )));
        }
        let set = [
            !self.idp_issuer.is_empty(),
            !self.idp_id.is_empty(),
            is_set(&self.idp_secret),
        ];
        if set == [false; 3] {
            // The label may also be for a line, or for one that somebody pastes.
            return Ok(());
        }
        if is_set(&self.idp_line) {
            return Err(wrong(
                "KATALAB_IDP connects with idp by itself; remove KATALAB_IDP_ISSUER, \
                 KATALAB_IDP_CLIENT_ID and KATALAB_IDP_CLIENT_SECRET",
            ));
        }
        if set != [true; 3] {
            return Err(wrong(
                "KATALAB_IDP_ISSUER, KATALAB_IDP_CLIENT_ID and KATALAB_IDP_CLIENT_SECRET belong \
                 together",
            ));
        }
        if self.public_url.is_empty() {
            return Err(wrong("the identity provider needs KATALAB_PUBLIC_URL"));
        }
        let issuer = address(&self.idp_issuer);
        let issuer = issuer.filter(|u| !u.has_user && !u.has_more && (u.safe || local(u.host)));
        let Some(issuer) = issuer else {
            return Err(wrong(
                "KATALAB_IDP_ISSUER is no address like https://id.example.org",
            ));
        };
        if self.idp_label.is_empty() {
            self.idp_label = issuer.host.to_owned();
        }
        Ok(())
    }

    /// What is about the tutor.
    fn check_tutor(&mut self, urls: &str) -> Result<()> {
        if !is_set(&self.secret_key) {
            return Ok(());
        }
        if self.secret_key.reveal().len() < 32 {
            return Err(wrong("KATALAB_SECRET_KEY needs at least 32 characters"));
        }
        let urls = match urls {
            "" => "https://api.anthropic.com,https://api.openai.com/v1",
            own => own,
        };
        for s in urls.split(',') {
            let s = trimmed(s.trim());
            if address(&s).is_none_or(|u| u.has_user || u.has_more) {
                return Err(wrong(format!(
                    "KATALAB_TUTOR_URLS: {s:?} is no address like https://api.example.org/v1"
                )));
            }
            self.tutor_urls.push(s);
        }
        Ok(())
    }

    /// Where bug reports go.
    fn check_reports(&self) -> Result<()> {
        let url = &self.postgate_url;
        if url.is_empty() == is_set(&self.postgate_key) {
            return Err(wrong(
                "KATALAB_POSTGATE_URL and KATALAB_POSTGATE_KEY belong together",
            ));
        }
        if !url.is_empty() && address(url).is_none_or(|u| u.has_user) {
            return Err(wrong(
                "KATALAB_POSTGATE_URL is no address like https://postgate.example.org",
            ));
        }
        Ok(())
    }
}

/// Fits on a button.
const MAX_LABEL: usize = 40;

fn is_set(s: &Secret) -> bool {
    !s.reveal().is_empty()
}

fn trimmed(url: &str) -> String {
    url.trim_end_matches('/').to_owned()
}

fn runners(list: &str) -> Result<Vec<String>> {
    let all = list.split(',').map(|one| trimmed(one.trim()));
    let check = |one: String| match address(&one) {
        Some(_) => Ok(one),
        None => Err(wrong(format!(
            "KATALAB_RUNNERS: {one:?} is no address like http://runner:8821"
        ))),
    };
    all.filter(|one| !one.is_empty()).map(check).collect()
}

/// An address of the web, taken apart as far as the rules above need it.
struct Address<'a> {
    /// It is https.
    safe: bool,
    /// As it stands there, without the port.
    host: &'a str,
    has_user: bool,
    has_path: bool,
    /// A query or a fragment.
    has_more: bool,
}

fn address(s: &str) -> Option<Address<'_>> {
    let url = Url::parse(s).ok()?;
    // `Url` repairs what is no address, such as `http:host` and `http:///host`, and shows a
    // path where there is none, so this looks at what stands there.
    let (scheme, rest) = s.split_once("://")?;
    let safe = scheme.eq_ignore_ascii_case("https");
    if !safe && !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, rest) = rest.split_at(end);
    let strange = |c: char| c == '\\' || c.is_whitespace();
    if authority.contains(strange) || s.contains(char::is_control) {
        return None;
    }
    let (user, at) = match authority.rsplit_once('@') {
        Some((user, at)) => (Some(user), at),
        None => (None, authority),
    };
    let host = match at.strip_prefix('[') {
        Some(v6) => v6.split(']').next(),
        None => at.split(':').next(),
    };
    let more = [url.query(), url.fragment()];
    Some(Address {
        safe,
        host: host.filter(|host| !host.is_empty())?,
        has_user: user.is_some(),
        has_path: rest.starts_with('/'),
        has_more: more.into_iter().flatten().any(|part| !part.is_empty()),
    })
}

/// Whether a host is this machine.
fn local(host: &str) -> bool {
    let ip = host.parse::<IpAddr>();
    host == "localhost" || ip.is_ok_and(|ip| ip.to_canonical().is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;

    type Env<'a> = &'a [(&'a str, &'a str)];

    /// The names without `KATALAB_`; of two with the same name the last one counts.
    fn load(env: &[Env<'_>]) -> Result<Config> {
        Config::load(|name| {
            let name = name.strip_prefix("KATALAB_").unwrap();
            let all = [("DATABASE_URL", "postgres://x")];
            let mut all = all.iter().chain(env.iter().copied().flatten());
            let found = all.rfind(|(n, _)| *n == name);
            found.map(|(_, v)| (*v).to_owned())
        })
    }

    const KEY: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn defaults() {
        let none = load(&[&[("DATABASE_URL", "")]]);
        assert!(none.is_err(), "the database address is required");
        let want = Config {
            database_url: "postgres://x".into(),
            addr: ":8820".into(),
            cookie_secure: true,
            trust_proxy: false,
            runners: Vec::new(),
            runner_token: "".into(),
            public_url: String::new(),
            guests: false,
            registration: false,
            smtp_host: String::new(),
            smtp_user: String::new(),
            smtp_password: "".into(),
            smtp_plain: false,
            mail_from: String::new(),
            google_id: String::new(),
            google_secret: "".into(),
            google_issuer: String::new(),
            idp_issuer: String::new(),
            idp_id: String::new(),
            idp_secret: "".into(),
            idp_label: String::new(),
            idp_line: "".into(),
            legal_dir: String::new(),
            secret_key: "".into(),
            tutor_urls: Vec::new(),
            postgate_url: String::new(),
            postgate_key: "".into(),
            version: String::new(),
        };
        assert_eq!(load(&[]).unwrap(), want);
        for (no, yes) in [("false", "true"), ("0", "1"), ("F", "T")] {
            assert!(!load(&[&[("COOKIE_SECURE", no)]]).unwrap().cookie_secure);
            assert!(load(&[&[("TRUST_PROXY", yes)]]).unwrap().trust_proxy);
        }
        let e = load(&[&[("COOKIE_SECURE", "maybe")]]).unwrap_err();
        let says = r#"KATALAB_COOKIE_SECURE must be true or false, not "maybe""#;
        assert_eq!(e.to_string(), says, "refused, not ignored");
    }

    #[test]
    fn runners() {
        let two: Env = &[("RUNNERS", "http://a:8821/, http://b:8821,")];
        assert!(load(&[two]).is_err(), "runners without a token");
        let token: Env = &[("RUNNER_TOKEN", KEY)];
        let c = load(&[two, token]).unwrap();
        assert_eq!(c.runners, ["http://a:8821", "http://b:8821"]);
        for bad in ["runner:8821", "http:runner", "http:///runner", "http://a b"] {
            let e = load(&[token, &[("RUNNERS", bad)]]);
            assert!(e.is_err(), "{bad} was accepted");
        }
    }

    #[test]
    fn people() {
        let base: Env = &[
            ("PUBLIC_URL", "https://kata.test/"),
            ("REGISTRATION", "true"),
            ("GUESTS", "true"),
            ("SMTP_HOST", "mx.test:587"),
            ("MAIL_FROM", "KataLab <k@kata.test>"),
        ];
        let c = load(&[base]).unwrap();
        assert!(c.guests && c.registration);
        assert_eq!(c.public_url, "https://kata.test");
        for bad in [
            ("PUBLIC_URL", ""),
            ("PUBLIC_URL", "kata.test"),
            ("PUBLIC_URL", "https://kata.test/sub"),
            ("MAIL_FROM", ""),
            ("SMTP_HOST", ""),
            ("GOOGLE_CLIENT_ID", "x"),
            ("GUESTS", "maybe"),
        ] {
            assert!(load(&[base, &[bad]]).is_err(), "{bad:?} was accepted");
        }
    }

    #[test]
    fn tutor() {
        let key: Env = &[("SECRET_KEY", KEY)];
        assert_eq!(load(&[key]).unwrap().tutor_urls.len(), 2);
        let own = "http://ollama:11434/v1/ , https://api.anthropic.com";
        let c = load(&[key, &[("TUTOR_URLS", own)]]).unwrap();
        let want = ["http://ollama:11434/v1", "https://api.anthropic.com"];
        assert_eq!(c.tutor_urls, want);
        for bad in [
            "ollama:11434",
            "file:///etc",
            "https://user:pw@a",
            "https://a?x=1",
            "https://a,",
        ] {
            let e = load(&[key, &[("TUTOR_URLS", bad)]]);
            assert!(e.is_err(), "{bad} was accepted");
        }
        let short = load(&[&[("SECRET_KEY", "short")]]);
        assert!(short.is_err(), "a short secret was accepted");
    }

    #[test]
    fn reports() {
        for (url, key, ok) in [
            ("", "", true),
            ("https://postgate.example.org/", "pgk_x", true),
            ("https://postgate.example.org", "", false),
            ("", "pgk_x", false),
            ("postgate:8790", "pgk_x", false),
            ("https://user:pw@a", "pgk_x", false),
        ] {
            match load(&[&[("POSTGATE_URL", url), ("POSTGATE_KEY", key)]]) {
                Ok(c) => assert_eq!(
                    (true, c.postgate_url.as_str()),
                    (ok, url.trim_end_matches('/'))
                ),
                Err(e) => assert!(!ok, "{url:?} {key:?}: {e}"),
            }
        }
    }

    const BY_HAND: Env<'static> = &[
        ("PUBLIC_URL", "https://kata.test"),
        ("IDP_ISSUER", "https://id.test"),
        ("IDP_CLIENT_ID", "katalab"),
        ("IDP_CLIENT_SECRET", "hush-hush"),
    ];

    #[test]
    fn idp() {
        let none: Env = &[
            ("IDP_ISSUER", ""),
            ("IDP_CLIENT_ID", ""),
            ("IDP_CLIENT_SECRET", ""),
        ];
        let changes: [(&str, Env); 6] = [
            ("id.test", &[]),
            ("My ID", &[("IDP_LABEL", " My ID ")]),
            ("ID.test", &[("IDP_ISSUER", "https://ID.test:443/x")]),
            ("127.0.0.1", &[("IDP_ISSUER", "http://127.0.0.1:4000")]),
            ("::1", &[("IDP_ISSUER", "http://[::1]:4000")]),
            ("", none),
        ];
        for (want, change) in changes {
            let c = load(&[BY_HAND, change]);
            assert_eq!(c.unwrap().idp_label, want, "{change:?}");
        }
        let (long, key) = ("x".repeat(41), "k".repeat(32));
        let bad: [Env; 9] = [
            &[("IDP_ISSUER", "")],
            &[("IDP_CLIENT_ID", "")],
            &[("IDP_CLIENT_SECRET", "")],
            &[("PUBLIC_URL", "")],
            &[("IDP_ISSUER", "http://id.test")],
            &[("IDP_ISSUER", "id.test")],
            &[("IDP_ISSUER", "https://id.test?x=1")],
            &[("IDP_LABEL", &long)],
            // By one line, or by hand.
            &[("IDP", "idp1"), ("SECRET_KEY", &key)],
        ];
        for bad in bad {
            let e = load(&[BY_HAND, bad]).expect_err("it was accepted");
            assert!(!e.to_string().contains("hush-hush"), "{bad:?}: {e}");
        }
    }

    #[test]
    fn idp_by_one_line() {
        let line = "https://id.test/#key=hush-hush";
        let (padded, key) = (format!(" {line} "), "k".repeat(32));
        let url = ("PUBLIC_URL", "https://kata.test");
        let cases: [(Env, bool); 3] = [
            // idp opens accounts, so nobody needs mails for that.
            (&[url, ("SECRET_KEY", &key), ("REGISTRATION", "true")], true),
            (&[url], false),
            (&[("SECRET_KEY", &key)], false),
        ];
        for (env, ok) in cases {
            match load(&[env, &[("IDP", &padded)]]) {
                Ok(c) => assert_eq!((true, c.idp_line.reveal()), (ok, line), "{env:?}"),
                Err(e) => assert!(!ok && !e.to_string().contains("hush-hush"), "{env:?}: {e}"),
            }
        }
    }

    #[test]
    fn secrets_stay_secret() {
        let secret = format!("hush-hush{KEY}");
        let c = load(&[
            BY_HAND,
            &[
                ("DATABASE_URL", &format!("postgres://x:{secret}@db")),
                ("RUNNER_TOKEN", &secret),
                ("SMTP_PASSWORD", &secret),
                ("GOOGLE_CLIENT_ID", "x"),
                ("GOOGLE_CLIENT_SECRET", &secret),
                ("SECRET_KEY", &secret),
                ("POSTGATE_URL", "https://postgate.test"),
                ("POSTGATE_KEY", &secret),
            ],
        ]);
        let shown = format!("{:?}", c.unwrap());
        assert!(!shown.contains("hush-hush"), "{shown}");
    }
}
