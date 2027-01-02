use std::collections::BTreeMap;

use super::{Action, Concept, Day, DayData, Exercise, Explainer, Profile, Tag};
use crate::kernel::{Actor, Result, Time, async_trait};

/// Keeps the actions of members. Every method is one transaction and sees only the actor's
/// own.
#[async_trait]
pub trait Store: Send + Sync {
    async fn record(&self, actor: &Actor, a: &Action) -> Result<()>;
    /// Every action of the actor in the order of time.
    async fn actions(&self, actor: &Actor) -> Result<Vec<Action>>;
    /// The actor's profile, [`Profile::fresh`] if there is none.
    async fn profile(&self, actor: &Actor) -> Result<Profile>;
    /// Writes `p` if the stored version is still that of `p`, and returns the new version;
    /// otherwise a conflict.
    async fn save_profile(&self, actor: &Actor, p: &Profile) -> Result<i64>;
    /// The list of a day, if there is one yet.
    async fn day(&self, actor: &Actor, day: &str) -> Result<Option<Day>>;
    /// Writes `d` if the stored version is still the one `d` was read with, and returns it
    /// with its new version; otherwise a conflict.
    async fn save_day(&self, actor: &Actor, d: &Day) -> Result<Day>;
    /// Every list of the actor, oldest first, with day and entries only.
    async fn days(&self, actor: &Actor) -> Result<Vec<DayData>>;
    /// The review intervals in days.
    async fn intervals(&self) -> Result<Vec<i32>>;
    async fn save_intervals(&self, list: &[i32]) -> Result<()>;
}

/// Knows the concepts and which exercises train them.
pub trait Catalogue: Send + Sync {
    /// In their order.
    fn concepts(&self) -> &[Concept];
    /// Of every exercise that has some.
    fn tags(&self) -> &BTreeMap<String, Vec<Tag>>;
    /// Whether there is such an exercise, tagged or not.
    fn exists(&self, exercise: &str) -> bool;
    /// The exercise that work on this one counts for on the map: a problem in one language
    /// counts for the problem, everything else for itself.
    fn counts_for<'a>(&'a self, exercise: &'a str) -> &'a str;
    /// The ids of the areas that have concepts.
    fn areas(&self) -> &[String];
    /// Every exercise in the order of its course.
    fn exercises(&self) -> &[Exercise];
    fn explainers(&self) -> &[Explainer];
}

/// Knows what the actor has solved.
#[async_trait]
pub trait Progress: Send + Sync {
    /// When each solved exercise was solved first.
    async fn solved(&self, actor: &Actor) -> Result<BTreeMap<String, Time>>;
}
