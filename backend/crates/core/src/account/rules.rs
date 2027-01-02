//! What an account may be called and how it is found: the rules of `model.rs`.

use core::net::IpAddr;

use super::*;
use crate::kernel::{Duration, Kind, Result, Time, refusal};

const MAX_PASSWORD: usize = 200;
pub(super) const MAX_EMAIL: usize = 254;
const MAX_NAME: usize = 80;
/// For an account that ends.
const MAX_LENGTH: Duration = Duration::days(30);

impl Account {
    /// Nobody signs in to it any more.
    pub(super) fn ended(&self, now: Time) -> bool {
        self.ends_at.is_some_and(|at| now >= at)
    }

    /// Refuses one that was made for a while only: it is never connected with anything.
    pub(super) fn passing(&self) -> Result<()> {
        match self.ends_at {
            None => Ok(()),
            Some(_) => Err(refusal(
                Kind::Precondition,
                "this account was made for a while only; use one of your own",
            )),
        }
    }

    pub(super) fn may_move(&self) -> Result<()> {
        if !self.kept_by.is_empty() {
            return Err(refusal(
                Kind::Precondition,
                "this account is not kept here any more",
            ));
        }
        self.passing()
    }

    /// Whether there is another way into the account.
    pub fn opens_without_idp(&self, google: bool) -> bool {
        !self.password_hash.is_empty() || google && !self.google_sub.is_empty()
    }

    /// Takes over what somebody is called at idp, which keeps the account. What does not
    /// fit here stays as it was.
    pub fn called_as(&self, email: &str, name: &str) -> Account {
        let mut a = self.clone();
        if let Ok(email) = clean_email(email) {
            a.email = email;
        }
        let name = proposed_name(name, "");
        if !name.is_empty() {
            a.name = name;
        }
        a
    }
}

impl Identity {
    /// Whether Google knows who owns the address today. It does if it hosts the address.
    /// Any other address it has checked once, and the mailbox may belong to somebody else
    /// by now:
    /// <https://developers.google.com/identity/gsi/web/guides/verify-google-id-token>
    pub fn speaks_for_address(&self) -> bool {
        lower(&self.email).ends_with("@gmail.com")
            || self.verified && !self.hosted_domain.is_empty()
    }
}

/// The account that KataLab keeps itself, of those with one address.
pub(super) fn kept_here(list: &[Account]) -> Option<&Account> {
    list.iter().find(|a| a.kept_by.is_empty())
}

/// In small letters, one for one: `to_lowercase` of a whole text looks at what stands
/// around a letter.
pub(super) fn lower(s: &str) -> String {
    s.chars().filter_map(|c| c.to_lowercase().next()).collect()
}

pub(super) fn clean_email(s: &str) -> Result<String> {
    let s = lower(s.trim());
    match s.len() <= MAX_EMAIL && is_address(&s) {
        true => Ok(s),
        false => Err(refusal(Kind::Invalid, "enter a valid e-mail address")),
    }
}

/// An address as in RFC 5322, without quotes, comments and a name around it. Letters of
/// every language are fine.
fn is_address(s: &str) -> bool {
    let Some((local, domain)) = s.split_once('@') else {
        return false;
    };
    let literal = domain.strip_prefix('[').and_then(|d| d.strip_suffix(']'));
    is_dot_atom(local)
        && match literal.map(str::parse) {
            None => is_dot_atom(domain),
            Some(Ok(IpAddr::V4(_))) => true,
            Some(Ok(IpAddr::V6(ip))) => ip.to_ipv4_mapped().is_some(),
            Some(Err(_)) => false,
        }
}

fn is_dot_atom(s: &str) -> bool {
    let fits = |c: char| !r#"()<>[]:;@\,""#.contains(c) && (c.is_ascii_graphic() || !c.is_ascii());
    s.chars().all(fits) && s.split('.').all(|part| !part.is_empty())
}

/// A code as people type it: with or without the dash, in small letters, with a space at
/// the end.
pub(super) fn clean_code(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '-' && !c.is_whitespace())
        .flat_map(char::to_uppercase)
        .collect()
}

pub(super) fn clean_name(s: &str) -> Result<String> {
    let s = s.trim();
    match (1..=MAX_NAME).contains(&s.chars().count()) {
        true => Ok(s.to_owned()),
        false => Err(refusal(
            Kind::Invalid,
            format!("name must have 1 to {MAX_NAME} characters"),
        )),
    }
}

/// What an account is called whose owner was not asked.
pub(super) fn proposed_name(name: &str, email: &str) -> String {
    let name = match name.trim() {
        "" => email.split_once('@').map_or(email, |(local, _)| local),
        name => name,
    };
    if name.chars().count() <= MAX_NAME {
        return name.to_owned();
    }
    let short: String = name.chars().take(MAX_NAME).collect();
    short.trim().to_owned()
}

/// Reads how long an account is for: "24h", "30m" or "7d".
pub(super) fn length(s: &str) -> Result<Duration> {
    let one = match s.chars().next_back() {
        Some('s') => Duration::SECOND,
        Some('m') => Duration::MINUTE,
        Some('h') => Duration::HOUR,
        Some('d') => Duration::DAY,
        _ => Duration::ZERO,
    };
    let count = s
        .get(..s.len().saturating_sub(1))
        .filter(|count| count.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|count| count.parse::<i32>().ok());
    let lasts = count.and_then(|count| one.checked_mul(count));
    match lasts.filter(|lasts| *lasts > Duration::ZERO && *lasts <= MAX_LENGTH) {
        Some(lasts) => Ok(lasts),
        None => Err(refusal(
            Kind::Invalid,
            "write how long the account is for as 24h, 30m or 7d; 30 days at most",
        )),
    }
}

pub(super) fn check_new_password(s: &str) -> Result<()> {
    match (MIN_PASSWORD..=MAX_PASSWORD).contains(&s.chars().count()) {
        true => Ok(()),
        false => Err(refusal(
            Kind::Invalid,
            format!("password must have {MIN_PASSWORD} to {MAX_PASSWORD} characters"),
        )),
    }
}

/// None for what is not there; every other error stays one.
pub(super) fn found<T>(r: Result<T>) -> Result<Option<T>> {
    match r {
        Err(e) if e.is(Kind::NotFound) => Ok(None),
        r => r.map(Some),
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::account;
    use super::*;

    /// What Google says about the address, by its own rule.
    #[test]
    fn when_google_speaks_for_an_address() {
        for (email, verified, hosted_domain, want) in [
            ("a@gmail.com", true, "", true),
            ("A@Gmail.COM", true, "", true),
            ("a@gmail.com", false, "", true), // Google hosts it, whatever else it says
            ("a@company.example", true, "company.example", true),
            ("a@second.example", true, "company.example", true),
            ("a@company.example", true, "", false), // hd is missing: checked once, long ago
            ("a@company.example", false, "company.example", false),
            ("a@company.example", false, "", false),
            ("a@googlemail.com", true, "", false), // not in Google's rule
            ("a@notgmail.com", true, "", false),
            ("a@gmail.com.example", true, "", false),
            ("gmail.com", true, "", false),
            ("", true, "", false),
        ] {
            let who = Identity {
                email: email.into(),
                verified,
                hosted_domain: hosted_domain.into(),
                ..Identity::default()
            };
            assert_eq!(who.speaks_for_address(), want, "{who:?}");
        }
    }

    /// The identity provider may be taken away only from who has another way in.
    #[test]
    fn what_opens_without_idp() {
        for (password_hash, google_sub, google, want) in [
            ("h", "", false, true),
            ("", "g", true, true),
            ("", "g", false, false), // Google is switched off
            ("", "", true, false),
        ] {
            let a = Account {
                password_hash: password_hash.into(),
                google_sub: google_sub.into(),
                ..account("a@example.test")
            };
            assert_eq!(a.opens_without_idp(google), want, "{a:?}, Google {google}");
        }
    }

    #[test]
    fn called_as_at_idp() {
        let a = account("old@example.test");
        let new = a.called_as("New@Example.test", " New ");
        assert_eq!(
            (new.email.as_str(), new.name.as_str()),
            ("new@example.test", "New")
        );
        // What idp does not say, or what does not fit here, stays as it was.
        assert_eq!(a.called_as("", ""), a);
        let long = a.called_as("no address", &"x".repeat(200));
        assert_eq!((long.email, long.name.len()), (a.email, MAX_NAME));
    }

    #[test]
    fn how_long_an_account_is_for() {
        for (s, want) in [
            ("24h", Some(Duration::hours(24))),
            ("30m", Some(Duration::minutes(30))),
            ("7d", Some(Duration::days(7))),
            ("30d", Some(MAX_LENGTH)),
            ("31d", None),
            ("", None),
            ("h", None),
            ("0h", None),
            ("-1h", None),
            ("+1h", None),
            ("24", None),
            ("1.5h", None),
            ("7ä", None),
            ("99999999999d", None),
            ("2147483647d", None),
            // So many that they once came out as a few minutes.
            ("213504d", None),
        ] {
            assert_eq!(length(s).ok(), want, "{s:?}");
        }
    }

    /// An account that ends is no way in afterwards, and is never connected.
    #[test]
    fn an_account_for_a_while() {
        let now = Time::UNIX_EPOCH;
        for (ends_at, ended, passing) in [
            (None, false, false),
            (Some(now + Duration::SECOND), false, true),
            (Some(now), true, true),
        ] {
            let a = Account {
                ends_at,
                ..account("a@example.test")
            };
            assert_eq!(a.ended(now), ended, "{ends_at:?}");
            assert_eq!(a.passing().is_err(), passing, "{ends_at:?}");
            assert_eq!(a.may_move().is_err(), passing, "{ends_at:?}");
        }
        let there = Account {
            kept_by: "https://id.test".into(),
            ..account("a@example.test")
        };
        assert!(there.may_move().is_err(), "an account moves there once");
    }

    /// The same addresses as before, when Go's net/mail read them.
    #[test]
    fn which_addresses_are_valid() {
        for (s, want) in [
            (" Ada@Example.ORG ", Some("ada@example.org")),
            ("a+b.c_d'e@x", Some("a+b.c_d'e@x")),
            ("Ärger@ÖBB.example", Some("ärger@öbb.example")),
            ("a@[192.0.2.1]", Some("a@[192.0.2.1]")),
            ("a@[::ffff:192.0.2.1]", Some("a@[::ffff:192.0.2.1]")),
            ("a@[2001:db8::1]", None),
            ("a@[192.0.2.300]", None),
            ("", None),
            ("a", None),
            ("@x", None),
            ("a@", None),
            ("a@b@c", None),
            ("a b@x", None),
            (".a@x", None),
            ("a.@x", None),
            ("a..b@x", None),
            ("a@x.", None),
            ("a@ x", None),
            ("a@x (home)", None),
            ("<a@x>", None),
            ("Ada <a@x>", None),
            ("\"a\"@x", None),
            ("a@x,b@x", None),
        ] {
            assert_eq!(clean_email(s).ok().as_deref(), want, "{s:?}");
        }
        assert!(clean_email(&format!("{}@x", "a".repeat(252))).is_ok());
        assert!(clean_email(&format!("{}@x", "a".repeat(253))).is_err());
    }

    #[test]
    fn a_code_as_people_type_it() {
        assert_eq!(clean_code(" ab1cd-ef2gh\u{a0}"), "AB1CDEF2GH");
    }
}
