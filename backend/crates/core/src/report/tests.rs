use std::sync::Mutex;

use super::*;
use crate::kernel::{Duration, Time, fault};

const NOON: Time = Time::UNIX_EPOCH;

/// An inbox and a store in memory, and who hears of answers unless that is broken.
#[derive(Default)]
struct Desk(Mutex<Inside>);

#[derive(Default)]
struct Inside {
    got: Vec<Report>,
    updates: Vec<Update>,
    cursor: i64,
    told: Vec<String>,
    broken: bool,
}

#[async_trait]
impl Inbox for Desk {
    async fn submit(&self, r: &Report) -> Result<i32> {
        let got = &mut self.0.lock().unwrap().got;
        got.push(r.clone());
        Ok(got.len().try_into().unwrap())
    }

    async fn updates(&self, after: i64) -> Result<Vec<Update>> {
        let all = self.0.lock().unwrap().updates.clone();
        Ok(all.into_iter().filter(|u| u.cursor > after).collect())
    }
}

#[async_trait]
impl Store for Desk {
    async fn cursor(&self) -> Result<i64> {
        Ok(self.0.lock().unwrap().cursor)
    }

    async fn save_cursor(&self, cursor: i64) -> Result<()> {
        self.0.lock().unwrap().cursor = cursor;
        Ok(())
    }
}

#[async_trait]
impl News for Desk {
    async fn answered(&self, account: Uuid, u: &Update) -> Result<()> {
        let mut inside = self.0.lock().unwrap();
        if inside.broken {
            return Err(fault("no database"));
        }
        let told = format!("{account} #{} {}", u.number, u.text);
        inside.told.push(told);
        Ok(())
    }
}

fn service(b: &Arc<Desk>, now: impl Fn() -> Time + Send + Sync + 'static) -> Service {
    let mut s = Service::new(b.clone(), b.clone(), Arc::new(now));
    s.inbox = Some(b.clone());
    s
}

fn good() -> Report {
    Report {
        request_id: Uuid::new_v4(),
        kind: Some(Kind::Bug),
        title: " It breaks ".into(),
        text: "line one\r\nline two".into(),
        contact: "me@example.test".into(),
        ..Report::default()
    }
}

fn guest() -> Actor {
    Actor {
        guest: true,
        ..Actor::default()
    }
}

fn member() -> Actor {
    Actor {
        id: Uuid::new_v4(),
        ..Actor::default()
    }
}

#[tokio::test]
async fn submit() {
    let b = Arc::new(Desk::default());
    let mut s = service(&b, || NOON);
    let member = member();
    for a in [&member, &guest()] {
        s.submit(a, "10.0.0.1", good()).await.unwrap();
    }
    let got = b.0.lock().unwrap().got.clone();
    let of_member = &got[0];
    assert_eq!(of_member.title, "It breaks");
    assert_eq!(of_member.text, "line one\nline two");
    assert_eq!(
        (of_member.contact.as_str(), of_member.reporter),
        ("", Some(member.id))
    );
    let of_guest = &got[1];
    assert_eq!(
        (of_guest.contact.as_str(), of_guest.reporter),
        ("me@example.test", None)
    );
    s.inbox = None;
    let e = s.submit(&member, "", good()).await.unwrap_err();
    assert!(e.is(Why::Precondition), "without an inbox: {e}");
}

#[tokio::test]
async fn rules() {
    type Change = fn(&mut Report);
    let png = b"\x89PNG\r\n\x1a\n";
    let cases: [(&str, Change, &str); 13] = [
        ("as it is", |_| {}, ""),
        ("no id", |r| r.request_id = Uuid::nil(), "request id"),
        ("no kind", |r| r.kind = None, "bug, an idea"),
        ("no title", |r| r.title = " ".into(), "title is missing"),
        (
            "no text",
            |r| r.text = "\n".into(),
            "description is missing",
        ),
        ("long title", |r| r.title = "ä".repeat(201), "at most 200"),
        ("longest title", |r| r.title = "ä".repeat(200), ""),
        (
            "title of lines",
            |r| r.title = "a\nb".into(),
            "do not belong",
        ),
        (
            "control",
            |r| r.agent = "a\0b".into(),
            "browser has characters",
        ),
        ("picture", |r| r.screenshot = b"\xff\xd8\xff".to_vec(), ""),
        (
            "another picture",
            |r| r.screenshot = b"RIFF1234WEBP".to_vec(),
            "",
        ),
        (
            "page as image",
            |r| r.screenshot = b"<svg>".to_vec(),
            "must be a PNG",
        ),
        (
            "large picture",
            |r| r.screenshot.resize(MAX_SCREENSHOT + 8, b'x'),
            "600 KB",
        ),
    ];
    for (name, change, says) in cases {
        let mut r = good();
        r.screenshot = png.to_vec();
        change(&mut r);
        let s = service(&Arc::new(Desk::default()), || NOON);
        match s.submit(&guest(), "", r).await {
            Ok(_) => assert_eq!(says, "", "{name} was accepted"),
            Err(e) => {
                let right = !says.is_empty() && e.is(Why::Invalid) && e.to_string().contains(says);
                assert!(right, "{name}: {e}, want {says:?}");
            }
        }
    }
}

#[tokio::test]
async fn limits() {
    let now = Arc::new(Mutex::new(NOON));
    let clock = now.clone();
    let s = service(&Arc::new(Desk::default()), move || *clock.lock().unwrap());
    let many = async |a: &Actor, client: &str| {
        for n in 0..100 {
            match s.submit(a, client, good()).await {
                Ok(_) => {}
                Err(e) if e.is(Why::Exhausted) => return n,
                Err(e) => panic!("{e}"),
            }
        }
        100
    };
    assert_eq!(many(&guest(), "10.0.0.1").await, 3, "a guest");
    let mut others = 0;
    for i in 0..20 {
        others += many(&guest(), &format!("10.0.1.{i}")).await;
    }
    assert_eq!(others, 27, "all other guests");
    // Guests use nothing up for the members.
    assert_eq!(many(&member(), "10.0.0.1").await, 10, "a member");
    *now.lock().unwrap() += Duration::HOUR;
    assert_eq!(many(&guest(), "10.0.0.1").await, 3, "an hour later");
}

#[tokio::test]
async fn deliver() {
    let member = Uuid::new_v4().to_string();
    let update = |cursor, number, reporter: &str, text: &str| Update {
        cursor,
        number,
        reporter: reporter.into(),
        text: text.into(),
    };
    let b = Arc::new(Desk::default());
    *b.0.lock().unwrap() = Inside {
        updates: vec![
            update(3, 7, &member, ""),          // only a new state
            update(4, 8, "", "to a guest"),     // no account
            update(5, 7, &member, " Fixed.\n"), // an answer
            update(6, 7, &member, "Really."),
        ],
        broken: true,
        ..Inside::default()
    };
    let s = service(&b, || NOON);
    let e = s.deliver().await.unwrap_err();
    assert_eq!(
        (e.to_string().as_str(), b.0.lock().unwrap().cursor),
        ("no database", 4),
        "while nobody can be told"
    );
    b.0.lock().unwrap().broken = false;
    // The second time there is nothing new.
    for _ in 0..2 {
        s.deliver().await.unwrap();
    }
    let inside = b.0.lock().unwrap();
    let want = [
        format!("{member} #7 Fixed."),
        format!("{member} #7 Really."),
    ];
    assert_eq!(inside.told, want);
    assert_eq!(inside.cursor, 6);
}
