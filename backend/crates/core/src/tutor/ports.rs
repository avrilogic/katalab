//! What the tutor needs from outside.

use super::*;
use crate::kernel::{Actor, Result, Time, Uuid, async_trait};

/// Decides, between the look into the books and the entry, whether an answer may start.
pub type Allow<'a> = &'a (dyn Fn(&Settings, &Spent) -> Result<()> + Send + Sync);

/// Keeps what the tutor needs. Every method is one transaction. Those with an actor see
/// only what belongs to the actor.
#[async_trait]
pub trait Store: Send + Sync {
    /// Everything an admin has set up.
    async fn set(&self) -> Result<Set>;

    /// The providers the actor has agreed to. `agree` ignores those that do not exist.
    async fn agreed(&self, actor: &Actor) -> Result<Vec<Uuid>>;
    async fn agree(&self, actor: &Actor, providers: &[Uuid], now: Time) -> Result<()>;

    /// A conversation, the oldest first.
    async fn messages(&self, actor: &Actor, exercise: &str) -> Result<Vec<Message>>;
    async fn add_message(&self, actor: &Actor, m: &Message) -> Result<()>;
    /// One answer of the actor; `NotFound` if there is none.
    async fn message(&self, actor: &Actor, id: Uuid) -> Result<Message>;
    /// Deletes a conversation, with an empty exercise all of them.
    async fn clear(&self, actor: &Actor, exercise: &str) -> Result<()>;
    /// Marks an answer; `NotFound` if there is none.
    async fn report(&self, actor: &Actor, id: Uuid) -> Result<()>;

    /// The catalogue: all of it, those that wait first, or the published ones only.
    async fn pictures(&self, published_only: bool) -> Result<Vec<SavedPicture>>;
    /// Adds one, unless there is one from this place of this answer already.
    async fn add_picture(&self, p: &SavedPicture, message: Uuid, position: i32) -> Result<()>;
    /// Replaces all but where and when it was made; `NotFound` if there is none.
    async fn save_picture(&self, p: &SavedPicture) -> Result<()>;
    async fn delete_picture(&self, id: Uuid) -> Result<()>;
    /// Counts that a picture was in an answer.
    async fn shown(&self, id: Uuid) -> Result<()>;

    /// Enters `u` if `allow` lets it, and else returns what `allow` said. No other
    /// `reserve` happens between the look into the books and the entry.
    async fn reserve(&self, actor: &Actor, u: &Usage, from: Since, allow: Allow<'_>) -> Result<()>;
    /// What the books say of the actor, as `reserve` sees it.
    async fn spent(&self, actor: &Actor, from: Since) -> Result<Spent>;
    /// Replaces the cost of an entry and returns the cost since `month`.
    async fn settle(&self, id: Uuid, cost: i64, month: Time) -> Result<i64>;
    /// Notes the month of the warning; false if it was noted already.
    async fn warned(&self, month: &str) -> Result<bool>;
    /// Deletes conversations without a message since then, and takes the person out of
    /// older usage.
    async fn forget(&self, before: Time) -> Result<()>;

    async fn save_settings(&self, s: &Settings) -> Result<()>;
    /// Adds or replaces one. If `moved`, every agreement to it ends.
    async fn save_provider(&self, p: &Provider, moved: bool) -> Result<()>;
    /// This and `delete_model` refuse what is in use, with `Precondition`.
    async fn delete_provider(&self, id: Uuid) -> Result<()>;
    async fn save_model(&self, m: &Model) -> Result<()>;
    async fn delete_model(&self, id: Uuid) -> Result<()>;
    async fn save_function(&self, f: &Function) -> Result<()>;
    async fn delete_function(&self, id: &str) -> Result<()>;
    async fn block(&self, account: Uuid, blocked: bool) -> Result<()>;
    async fn dismiss(&self, message: Uuid) -> Result<()>;
    /// Sums up the usage since `from`.
    async fn books(&self, from: Time, s: Since) -> Result<Books>;
}

/// Sum of some answers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sum {
    pub name: String,
    pub cost: i64,
    pub answers: i64,
}

/// The same of one person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccountSum {
    pub id: Uuid,
    pub email: String,
    pub cost: i64,
    pub answers: i64,
    pub blocked: bool,
}

/// What the administration shows of the usage.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Books {
    pub today: i64,
    pub month: i64,
    pub days: Vec<Sum>,
    pub functions: Vec<Sum>,
    pub models: Vec<Sum>,
    pub accounts: Vec<AccountSum>,
    pub reports: Vec<Report>,
}

/// What a model learns about an exercise. The solution is left out on purpose, also the
/// example design of a task.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Exercise {
    pub id: String,
    pub name: String,
    pub language: String,
    pub description: String,
    pub hint: String,
    pub intro: String,
    pub source: String,
    /// Set for a design task of the system design course (spec 010).
    pub design: Option<Design>,
}

/// Knows the exercises.
pub trait Catalogue: Send + Sync {
    fn exercise(&self, id: &str) -> Option<Exercise>;
}

/// One part of a conversation as a model reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Turn {
    pub answer: bool,
    pub text: String,
}

/// One question to a model. It holds the key, so it has no `Debug`.
#[derive(Clone, Default)]
pub struct Call {
    pub kind: Kind,
    pub url: String,
    /// Empty for a server that needs none.
    pub key: String,
    pub model: String,
    /// Empty for the provider's default.
    pub effort: String,
    pub max_output: i32,
    /// The same for every question to a function about an exercise.
    pub system: String,
    /// They end with the question.
    pub turns: Vec<Turn>,
}

/// Takes the words of an answer as they come. An error of it ends the answer.
#[async_trait]
pub trait Words: Send {
    async fn say(&mut self, w: &str) -> Result<()>;
    /// What the whole answer has used, as soon as the provider has said so: whoever drops
    /// the answer after that still has to pay no more.
    fn used(&mut self, t: Tokens);
}

/// Asks models.
#[async_trait]
pub trait Answerer: Send + Sync {
    /// Hands over the words as they come, and returns what the answer has used and how it
    /// ended. What it has used is none if the provider has not said so, because the answer
    /// ended before its end. An error of `words` ends the answer and is returned. Dropping
    /// it ends the request: the core does that when nobody listens any more.
    async fn answer(&self, c: &Call, words: &mut dyn Words) -> (Option<Tokens>, Result<()>);
}

/// Runs code in the sandboxes.
#[async_trait]
pub trait Checker: Send + Sync {
    /// Whether the exercise passes with this source. It solves nothing, and it takes no
    /// run of the actor away.
    async fn passes(
        &self,
        actor: &Actor,
        address: &str,
        exercise: &str,
        source: &str,
    ) -> Result<bool>;
}

/// Keeps keys unreadable in the database. The name binds a sealed key to its provider.
pub trait Sealer: Send + Sync {
    fn seal(&self, name: &str, secret: &str) -> Vec<u8>;
    fn open(&self, name: &str, sealed: &[u8]) -> Result<String>;
}

/// Hears of what the admins should know. It does not fail: an answer must not be spoiled
/// by it.
#[async_trait]
pub trait News: Send + Sync {
    /// 80 % of what this month has are used.
    async fn budget_low(&self);
}

/// Who waits for an answer: the page that asked. An error of it ends the answer; what
/// there is of it is kept.
#[async_trait]
pub trait Events: Send + Sync {
    /// Gets the question as it was kept.
    async fn asked(&self, m: &Message) -> Result<()>;
    async fn words(&self, w: &str) -> Result<()>;
    /// Comes before the run of a change.
    async fn checking(&self) -> Result<()>;
    /// Returns as soon as nobody waits any more, at once if that is so already. Then the
    /// request to the model ends ([`Service::ask`]).
    async fn gone(&self);
}

/// Nobody waits for the answer any more. [`Events`] return it when they reach nobody, and
/// [`Service::ask`] if there were no words until then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gone;

impl std::fmt::Display for Gone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("nobody waits for the answer any more")
    }
}

impl std::error::Error for Gone {}
