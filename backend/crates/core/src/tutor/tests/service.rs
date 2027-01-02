//! What is paid and kept of an answer, also if nobody waits for it any more.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use tokio::sync::Notify;

use super::*;
use crate::kernel::{Result, async_trait, fault};

const URL: &str = "https://models.test";

/// What a model does.
enum Does {
    /// Says it and tells what it has used.
    Answers(&'static str),
    Refuses,
    /// Says it and then nothing any more.
    Hangs(&'static str),
    /// The same, after it has told what it has used.
    Lingers(&'static str),
}

/// Everything around the service: store, catalogue, models and the page.
#[derive(Default)]
struct World {
    set: Mutex<Set>,
    models: Mutex<VecDeque<Does>>,
    /// Cost, weight and whether it is the second model, of each entry.
    books: Mutex<Vec<(i64, i32, bool)>>,
    messages: Mutex<Vec<Message>>,
    heard: Mutex<String>,
    /// How many requests ended before their end.
    dropped: Mutex<usize>,
    /// The page closes after the first word, or as soon as it is asked.
    leaves: Option<bool>,
    left: Notify,
}

struct Request<'a>(&'a World);

impl Drop for Request<'_> {
    fn drop(&mut self) {
        *self.0.dropped.lock().unwrap() += 1;
    }
}

#[async_trait]
impl Answerer for World {
    async fn answer(&self, c: &Call, words: &mut dyn Words) -> (Option<Tokens>, Result<()>) {
        assert_eq!((c.url.as_str(), c.key.as_str()), (URL, "sealed"));
        let does = self.models.lock().unwrap().pop_front().unwrap();
        let used = Tokens {
            output: 7,
            ..Tokens::default()
        };
        match does {
            Does::Answers(text) => {
                if let Err(e) = words.say(text).await {
                    return (None, Err(e));
                }
                (Some(used), Ok(()))
            }
            Does::Lingers(text) => {
                let _request = Request(self);
                let _ = words.say(text).await;
                words.used(used);
                std::future::pending().await
            }
            Does::Refuses => (None, Err(fault("status 500"))),
            Does::Hangs(text) => {
                let _request = Request(self);
                if !text.is_empty() {
                    let _ = words.say(text).await;
                }
                std::future::pending().await
            }
        }
    }
}

#[async_trait]
impl Events for World {
    async fn asked(&self, m: &Message) -> Result<()> {
        self.heard
            .lock()
            .unwrap()
            .push_str(&format!("<{}>", m.text));
        if self.leaves == Some(false) {
            self.left.notify_one();
        }
        Ok(())
    }
    async fn words(&self, w: &str) -> Result<()> {
        self.heard.lock().unwrap().push_str(w);
        if self.leaves == Some(true) {
            self.left.notify_one();
        }
        Ok(())
    }
    async fn checking(&self) -> Result<()> {
        Ok(())
    }
    async fn gone(&self) {
        self.left.notified().await;
        self.left.notify_one(); // and it stays so
    }
}

impl Catalogue for World {
    fn exercise(&self, id: &str) -> Option<Exercise> {
        (id == "if1").then(|| Exercise {
            id: id.into(),
            source: CODE.into(),
            ..Exercise::default()
        })
    }
}

struct Plain;

impl Sealer for Plain {
    fn seal(&self, _: &str, secret: &str) -> Vec<u8> {
        secret.into()
    }
    fn open(&self, _: &str, sealed: &[u8]) -> Result<String> {
        Ok(String::from_utf8(sealed.to_vec())?)
    }
}

#[async_trait]
impl Store for World {
    async fn set(&self) -> Result<Set> {
        Ok(self.set.lock().unwrap().clone())
    }
    async fn agreed(&self, _: &Actor) -> Result<Vec<Uuid>> {
        let set = self.set.lock().unwrap();
        Ok(set.providers.iter().map(|p| p.id).collect())
    }
    async fn agree(&self, _: &Actor, _: &[Uuid], _: Time) -> Result<()> {
        unimplemented!()
    }
    async fn messages(&self, _: &Actor, _: &str) -> Result<Vec<Message>> {
        Ok(self.messages.lock().unwrap().clone())
    }
    async fn add_message(&self, _: &Actor, m: &Message) -> Result<()> {
        self.messages.lock().unwrap().push(m.clone());
        Ok(())
    }
    async fn message(&self, _: &Actor, _: Uuid) -> Result<Message> {
        unimplemented!()
    }
    async fn clear(&self, _: &Actor, _: &str) -> Result<()> {
        unimplemented!()
    }
    async fn report(&self, _: &Actor, _: Uuid) -> Result<()> {
        unimplemented!()
    }
    async fn pictures(&self, _: bool) -> Result<Vec<SavedPicture>> {
        Ok(Vec::new())
    }
    async fn add_picture(&self, _: &SavedPicture, _: Uuid, _: i32) -> Result<()> {
        unimplemented!()
    }
    async fn save_picture(&self, _: &SavedPicture) -> Result<()> {
        unimplemented!()
    }
    async fn delete_picture(&self, _: Uuid) -> Result<()> {
        unimplemented!()
    }
    async fn shown(&self, _: Uuid) -> Result<()> {
        unimplemented!()
    }
    async fn reserve(&self, _: &Actor, u: &Usage, _: Since, allow: Allow<'_>) -> Result<()> {
        let mut books = self.books.lock().unwrap();
        let spent = Spent {
            day: books.len() as i64,
            ..Spent::default()
        };
        allow(&self.set.lock().unwrap().settings, &spent)?;
        books.push((u.cost, u.weight(), u.again));
        Ok(())
    }
    async fn spent(&self, _: &Actor, _: Since) -> Result<Spent> {
        unimplemented!()
    }
    async fn settle(&self, _: Uuid, cost: i64, _: Time) -> Result<i64> {
        self.books.lock().unwrap().last_mut().unwrap().0 = cost;
        Ok(cost)
    }
    async fn warned(&self, _: &str) -> Result<bool> {
        unimplemented!()
    }
    async fn forget(&self, _: Time) -> Result<()> {
        Ok(())
    }
    async fn save_settings(&self, _: &Settings) -> Result<()> {
        unimplemented!()
    }
    async fn save_provider(&self, p: &Provider, _: bool) -> Result<()> {
        self.set.lock().unwrap().providers = vec![p.clone()];
        Ok(())
    }
    async fn delete_provider(&self, _: Uuid) -> Result<()> {
        unimplemented!()
    }
    async fn save_model(&self, _: &Model) -> Result<()> {
        unimplemented!()
    }
    async fn delete_model(&self, _: Uuid) -> Result<()> {
        unimplemented!()
    }
    async fn save_function(&self, _: &Function) -> Result<()> {
        unimplemented!()
    }
    async fn delete_function(&self, _: &str) -> Result<()> {
        unimplemented!()
    }
    async fn block(&self, _: Uuid, _: bool) -> Result<()> {
        unimplemented!()
    }
    async fn dismiss(&self, _: Uuid) -> Result<()> {
        unimplemented!()
    }
    async fn books(&self, _: Time, _: Since) -> Result<Books> {
        unimplemented!()
    }
}

/// A tutor with two models, of which a token costs a millionth of a dollar.
fn tutor(models: Vec<Does>, leaves: Option<bool>) -> (Arc<World>, Service) {
    let provider = Provider {
        id: new_id(),
        url: URL.into(),
        sealed_key: b"sealed".to_vec(),
        enabled: true,
        ..Provider::default()
    };
    let model = || Model {
        id: new_id(),
        provider_id: provider.id,
        price: Price {
            input: DOLLAR,
            cached: DOLLAR,
            output: DOLLAR,
        },
        enabled: true,
        ..Model::default()
    };
    let both = vec![model(), model()];
    let ask = Function {
        id: "question".into(),
        name: "Ask".into(),
        model: Some(both[0].id),
        second: Some(both[1].id),
        max_output: 1000,
        enabled: true,
        ..at(Place::Question)
    };
    let world = Arc::new(World {
        set: Mutex::new(Set {
            settings: Settings {
                enabled: true,
                per_minute: 5,
                per_day: 2,
                per_address_day: 5,
                day_budget: DOLLAR,
                month_budget: DOLLAR,
                review_weight: 3,
                ..Settings::default()
            },
            providers: vec![provider],
            models: both,
            functions: vec![ask],
        }),
        models: Mutex::new(models.into()),
        leaves,
        ..World::default()
    });
    let mut s = Service::new(
        world.clone(),
        world.clone(),
        world.clone(),
        Arc::new(|| NOON),
        Arc::new(new_id),
    );
    s.sealer = Some(Arc::new(Plain));
    s.allowed = vec![URL.into()];
    (world, s)
}

async fn ask(world: &World, s: &Service) -> Result<Message> {
    let q = Question {
        text: "why?".into(),
        source: CODE.into(),
        ..Question::default()
    };
    let actor = Actor {
        id: Uuid::from_u128(1),
        ..Actor::default()
    };
    s.ask(&actor, "192.0.2.1", "if1", "question", q, world)
        .await
}

#[tokio::test]
async fn an_answer_is_paid_and_kept() {
    let (world, mut s) = tutor(vec![Does::Refuses, Does::Answers("So.")], None);
    let counted = Arc::new(Mutex::new(Vec::new()));
    let told = counted.clone();
    s.counted = Some(Arc::new(move |_, exercise| {
        told.lock().unwrap().push(exercise);
        Box::pin(async {})
    }));
    let m = ask(&world, &s).await.unwrap();
    assert!(m.answer && !m.incomplete && m.text == "So.");
    assert_eq!(*world.heard.lock().unwrap(), "<why?>So.");
    // Who refuses gets nothing, and the second model is no second question.
    assert_eq!(*world.books.lock().unwrap(), [(0, 1, false), (7, 1, true)]);
    assert_eq!(world.messages.lock().unwrap().len(), 2);
    assert_eq!(*counted.lock().unwrap(), ["if1"]);

    // The day is over: a refused question leaves no trace.
    let e = ask(&world, &s).await.unwrap_err();
    assert!(e.is(kernel::Kind::Exhausted), "{e}");
    assert_eq!(world.messages.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn nobody_answers() {
    let (world, s) = tutor(vec![Does::Refuses, Does::Refuses], None);
    let e = ask(&world, &s).await.unwrap_err();
    assert!(e.is(kernel::Kind::Unavailable), "{e}");
    assert!(
        world
            .books
            .lock()
            .unwrap()
            .iter()
            .all(|(cost, ..)| *cost == 0)
    );
}

#[tokio::test]
async fn nobody_waits_for_the_rest() {
    let (world, s) = tutor(vec![Does::Hangs("It is")], Some(true));
    let m = ask(&world, &s).await.unwrap();
    assert!(m.incomplete && m.text == "It is");
    assert_eq!(world.messages.lock().unwrap().last(), Some(&m));
    assert_eq!(*world.dropped.lock().unwrap(), 1, "the request goes on");
    // Nobody knows what it has cost, so the most it can cost stays.
    let cost = world.books.lock().unwrap()[0].0;
    assert!(cost > 1000, "{cost}");
}

/// The page closes after the last word, before the connection to the provider does.
#[tokio::test]
async fn nobody_waits_for_the_end() {
    let (world, s) = tutor(vec![Does::Lingers("So.")], Some(true));
    let m = ask(&world, &s).await.unwrap();
    assert_eq!(m.text, "So.");
    assert_eq!(*world.books.lock().unwrap(), [(7, 1, false)]);
}

#[tokio::test]
async fn nobody_waits_for_the_first_word() {
    let (world, s) = tutor(vec![Does::Hangs("")], Some(false));
    let e = ask(&world, &s).await.unwrap_err();
    assert!(e.cause::<Gone>().is_some(), "{e}");
    assert_eq!(*world.dropped.lock().unwrap(), 1);
    // The question stays, as it was paid for.
    assert_eq!(world.messages.lock().unwrap().len(), 1);
    assert!(world.books.lock().unwrap()[0].0 > 1000);
}

#[tokio::test]
async fn a_key_stays_with_its_address() {
    let (world, mut s) = tutor(Vec::new(), None);
    s.allowed.push("https://other.test".into());
    let admin = Actor {
        admin: true,
        ..Actor::default()
    };
    let p = Provider {
        name: "P".into(),
        kind: Kind::OpenAi,
        url: "https://other.test".into(),
        ..world.set.lock().unwrap().providers[0].clone()
    };
    for nothing in ["", "  \t"] {
        let e = s.save_provider(&admin, p.clone(), nothing).await;
        let e = e.unwrap_err().to_string();
        assert!(e.contains("enter the key again"), "{nothing:?}: {e}");
    }
    let nobody = Actor::default();
    let e = s
        .save_provider(&nobody, p.clone(), "new")
        .await
        .unwrap_err();
    assert!(e.is(kernel::Kind::Forbidden), "{e}");
    s.save_provider(&admin, p, " new ").await.unwrap();
    let key = world.set.lock().unwrap().providers[0].sealed_key.clone();
    assert_eq!(key, b"new");
}
