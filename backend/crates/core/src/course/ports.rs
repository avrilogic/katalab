//! What learning needs from outside.

use std::collections::HashMap;

use super::{Area, Concept, Course, Data, Exercise, Explainer, Work};
use crate::kernel::{Actor, Result, async_trait};

/// Keeps works. Every method is one transaction and sees only the actor's own. Of a guest
/// only what is solved is kept, never the source.
#[async_trait]
pub trait Store: Send + Sync {
    /// An untouched work if there is none.
    async fn get(&self, actor: &Actor, e: &Exercise) -> Result<Work>;
    /// Every work of the actor, by exercise id. Works of exercises that no longer exist are
    /// in it too.
    async fn list(&self, actor: &Actor) -> Result<HashMap<String, Data>>;
    /// Writes `w` if the stored version is still the one it was read with, and returns it
    /// with its new version; otherwise `Conflict`.
    async fn save(&self, actor: &Actor, w: &Work) -> Result<Work>;
    /// Removes what a guest has solved.
    async fn forget_guest(&self, guest: &Actor) -> Result<()>;
}

/// Knows the courses.
pub trait Catalogue: Send + Sync {
    fn courses(&self) -> &[Course];
    /// The areas and concepts in their order.
    fn concepts(&self) -> (&[Area], &[Concept]);
    /// The explainers with their concepts.
    fn explainers(&self) -> &[Explainer];
    fn exercise(&self, id: &str) -> Option<&Exercise>;
}

/// Tells the other pages of the account about a work that has changed. It must not wait for
/// them.
pub trait Announcer: Send + Sync {
    fn changed(&self, actor: &Actor, w: &Work);
}
