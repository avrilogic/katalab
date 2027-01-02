//! Sends mails: they wait in the database until the mail server has taken them, and of several
//! processes one sends (docu/mail.md). Other modules do not use it: a module that has something
//! to tell declares a small port of its own, and the wiring connects both. How a mail looks is
//! a building block (blockify-mail); how it waits and goes out is not, for its outbox knows
//! neither these tables nor whose turn it is.

mod outbox;

pub mod pg;
pub mod rpc;
pub mod smtp;

use std::sync::Arc;

pub use blockify_mail::Letter;
use blockify_mail::{House, Ink};
use katalab_core::kernel::{Actor, Clock, Ids, Kind, Result, Uuid, async_trait, refusal};

pub use outbox::*;

/// Those of the web app; `npm run gen` writes them.
const COLOURS: &str = include_str!("colours.json");

/// Who writes the mails. `origin` is where the pages are, such as
/// `https://katalab.example.org`; empty: a mail has no links.
pub fn house(origin: &str) -> Result<House> {
    let ink = Ink::read(COLOURS).map_err(|e| refusal(Kind::Invalid, e.to_string()))?;
    Ok(House {
        ink,
        ..House::new("KataLab", origin)
    })
}

/// A letter to one address.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mail {
    pub to: String,
    /// Whose address that is, if somebody's: what waits for them goes with it.
    pub account: Option<Uuid>,
    pub letter: Letter,
}

/// Hands mails to a mail server.
#[async_trait]
pub trait Mailer: Send + Sync {
    /// Ends well once the server has taken it. `id` stays the same when a mail is sent again.
    /// It gives up well within [`TURN`], or somebody else would send the same mail meanwhile.
    async fn send(&self, id: Uuid, m: &Mail) -> Result<()>;
}

/// How mail goes out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub configured: bool,
    pub host: String,
    pub from: String,
}

/// Sends mails and checks the mail setup.
pub struct Service {
    pub store: Arc<dyn Store>,
    /// None when no mail server is set. Then nothing waits either.
    pub mailer: Option<Arc<dyn Mailer>>,
    pub settings: Settings,
    /// What the test mail says.
    pub test: Letter,
    pub now: Clock,
    pub new_id: Ids,
}

impl Service {
    fn mailer(&self) -> Result<&dyn Mailer> {
        self.mailer.as_deref().ok_or_else(|| {
            let msg = "no mail server is set (KATALAB_SMTP_HOST)";
            refusal(Kind::Precondition, msg)
        })
    }

    /// Sends a mail past those that wait, and nothing of it is written down: for one with a
    /// code, or with a link that opens something. Whoever asked for it waits for it, so they
    /// hear at once if it does not go out.
    pub async fn send_now(&self, m: &Mail) -> Result<()> {
        self.mailer()?.send((self.new_id)(), m).await
    }

    /// Returns the settings.
    pub fn show(&self, actor: &Actor) -> Result<Settings> {
        actor.manages()?;
        Ok(self.settings.clone())
    }

    /// Sends a test mail, past those that wait, and returns the address that it went to.
    pub async fn send_test(&self, actor: &Actor, to: &str) -> Result<String> {
        actor.manages()?;
        self.mailer()?;
        let to = to.trim();
        if to.is_empty() {
            let no = "enter the address the test mail goes to";
            return Err(refusal(Kind::Invalid, no));
        }
        let m = Mail {
            to: to.to_owned(),
            account: None,
            letter: self.test.clone(),
        };
        self.send_now(&m).await.map_err(|e| match e.kind() {
            Some(_) => e,
            // The admin needs the server's answer to fix the settings.
            None => refusal(Kind::Precondition, format!("sending failed: {e}")),
        })?;
        Ok(m.to)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use blockify_mail::{Block, Paper, Thing};
    use katalab_core::kernel::{Time, fault};

    use super::*;

    #[derive(Default)]
    struct Fake {
        sent: Mutex<Vec<Mail>>,
        fails: Option<&'static str>,
    }

    #[async_trait]
    impl Mailer for Fake {
        async fn send(&self, _: Uuid, m: &Mail) -> Result<()> {
            self.sent.lock().unwrap().push(m.clone());
            self.fails.map_or(Ok(()), |why| Err(fault(why)))
        }
    }

    /// Nothing waits here.
    struct Nowhere;

    #[async_trait]
    impl Store for Nowhere {
        async fn add(&self, _: &Waiting, _: Time) -> Result<()> {
            unreachable!()
        }
        async fn add_in(&self, _: &mut crate::db::Step, _: &Waiting, _: Time) -> Result<()> {
            unreachable!()
        }
        async fn next(&self, _: Uuid, _: Time) -> Result<Option<Waiting>> {
            unreachable!()
        }
        async fn put_off(&self, _: Uuid, _: Time) -> Result<()> {
            unreachable!()
        }
        async fn done(&self, _: Uuid, _: Time) -> Result<()> {
            unreachable!()
        }
        async fn forget(&self, _: Time) -> Result<()> {
            unreachable!()
        }
    }

    fn service(mailer: Option<Arc<dyn Mailer>>) -> Service {
        Service {
            store: Arc::new(Nowhere),
            mailer,
            settings: Settings::default(),
            test: Letter::default(),
            now: Arc::new(|| Time::UNIX_EPOCH),
            new_id: Arc::new(Uuid::now_v7),
        }
    }

    #[tokio::test]
    async fn a_test_mail() {
        let person = Actor::default();
        let admin = Actor {
            admin: true,
            ..Actor::default()
        };
        let to = "a@b.test";
        for to in [to, " "] {
            let no = service(None).send_test(&admin, to).await.unwrap_err();
            assert!(no.is(Kind::Precondition), "without a server: {no}");
        }
        let fake = Arc::new(Fake::default());
        let s = service(Some(fake.clone()));
        let no = s.send_test(&person, to).await.unwrap_err();
        assert!(no.is(Kind::Forbidden), "without the right: {no}");
        assert!(s.show(&person).is_err() && s.show(&admin).is_ok());
        let no = s.send_test(&admin, " ").await.unwrap_err();
        assert!(no.is(Kind::Invalid), "no address: {no}");
        assert_eq!(s.send_test(&admin, " a@b.test ").await.unwrap(), to);
        let sent: Vec<String> = fake
            .sent
            .lock()
            .unwrap()
            .iter()
            .map(|m| m.to.clone())
            .collect();
        assert_eq!(sent, [to]);
        let fails = Fake {
            fails: Some("550 relay denied"),
            ..Fake::default()
        };
        // A server's refusal reaches the admin.
        let no = service(Some(Arc::new(fails))).send_test(&admin, to).await;
        let no = no.unwrap_err();
        assert!(no.is(Kind::Precondition));
        assert_eq!(no.to_string(), "sending failed: 550 relay denied");
    }

    // How a mail looks is the building block's, and it has tests of its own. Here it is ours:
    // with our name, our colours, and everything that we use.

    fn ours() -> House {
        House {
            name: "Example <House>".into(),
            ..house("https://katalab.example.org").unwrap()
        }
    }

    fn with(text: &str) -> Paper {
        let t = || text.to_owned();
        Paper {
            subject: "A key was made".into(),
            below: t(),
            foot: "Why it came.".into(),
            choose: true,
            blocks: vec![
                Block::Text(t()),
                Block::Quiet(t()),
                Block::Facts(vec![("Browser".into(), t())]),
                Block::Quote(t()),
                Block::Things(vec![Thing {
                    title: t(),
                    text: t(),
                    at: t(),
                    to: "/things".into(),
                }]),
                Block::Button("Look".into(), "/account#keys".into()),
                Block::Link(
                    "Open".into(),
                    format!("https://katalab.example.org/join#{text}"),
                ),
                Block::Warn("Was it not you?".into(), t()),
            ],
            ..Paper::default()
        }
    }

    #[test]
    fn both_say_the_same() {
        let l = with("Zebra").letter(&ours(), "");
        // In HTML also below the title, in the preview, and in the link to press and to read.
        for (part, times) in [(&l.text, 9), (&l.html, 13)] {
            assert_eq!(part.matches("Zebra").count(), times, "{part}");
            for word in [
                "https://katalab.example.org/account#keys",
                "https://katalab.example.org/account/notifications",
                "https://katalab.example.org/join#Zebra",
                "https://katalab.example.org/things",
                "Was it not you?",
                "Browser",
                "Why it came.",
            ] {
                assert!(part.contains(word), "{word} is missing in\n{part}");
            }
            assert!(!part.contains("{{"), "a place that nobody fills:\n{part}");
        }
        assert!(l.html.contains("#304369") && l.html.contains("#204538"));
        let thing = |title: &str| Thing {
            title: title.into(),
            ..Thing::default()
        };
        let things = Paper {
            subject: "Two things".into(),
            blocks: vec![Block::Things(vec![thing("One"), thing("Two")])],
            ..Paper::default()
        };
        let things = things.letter(&ours(), "");
        assert!(things.html.contains(">One, Two</div>"), "{}", things.html);
        assert_eq!(things.text, "- One\n\n- Two\n\n-- \nkatalab.example.org\n");
        let code = Paper {
            subject: "1234 is your code".into(),
            code: "4821 7390".into(),
            ..Paper::default()
        };
        let code = code.letter(&ours(), "");
        let begins = "Your code for Example <House>:\n\n    4821 7390\n";
        assert!(code.text.starts_with(begins), "{}", code.text);
        assert!(code.html.contains(">4821 7390</p>"), "{}", code.html);
        // To look at it, or to compare it with what the other backend makes.
        if let Ok(to) = std::env::var("KATALAB_WRITE_MAIL") {
            std::fs::write(to, l.text + &l.html).unwrap();
        }
    }

    #[test]
    fn nothing_from_outside_becomes_html() {
        let bad = "<img src=x onerror=alert(1)>\"'&<!-- {{light.fg}} {{body}}";
        let mut p = with(bad);
        (p.subject, p.foot) = (bad.into(), bad.into());
        let html = p.letter(&ours(), "").html;
        let calm = with("calm").letter(&ours(), "").html;
        for wrong in ["<img", "&<", "Example <House>"] {
            assert!(!html.contains(wrong), "{wrong} in\n{html}");
        }
        for sign in ["<", ">", "\""] {
            let times = |html: &str| html.matches(sign).count();
            assert_eq!(times(&html), times(&calm), "{sign}");
        }
        let as_it_was = "{{light.fg}} {{body}}";
        assert!(html.contains(as_it_was), "it was looked through again");
        // And no link leads anywhere else.
        let p = Paper {
            subject: "s".into(),
            blocks: vec![Block::Button("Look".into(), "javascript:alert(1)".into())],
            ..Paper::default()
        };
        let l = p.letter(&ours(), "");
        assert!(!format!("{}{}", l.html, l.text).contains("javascript"));
    }

    #[test]
    fn nothing_is_fetched() {
        let html = with("x").letter(&ours(), "").html;
        for word in [
            "src=",
            "url(",
            "@import",
            "<link",
            "<img",
            "<script",
            "@font-face",
        ] {
            assert!(!html.contains(word), "{word} in\n{html}");
        }
        let own = "href=\"https://katalab.example.org/";
        let (links, own) = (html.matches("href=\"").count(), html.matches(own).count());
        assert_eq!((links, own), (5, 5));
    }

    #[test]
    fn without_an_address_it_has_no_links() {
        let p = Paper {
            subject: "s".into(),
            choose: true,
            blocks: vec![
                Block::Text("Words".into()),
                Block::Button("Look".into(), "/account".into()),
            ],
            ..Paper::default()
        };
        let l = p.letter(&house("").unwrap(), "");
        assert!(!l.html.contains("href=") && l.html.contains("Words"));
        assert_eq!(l.text, "Words\n");
    }
}
