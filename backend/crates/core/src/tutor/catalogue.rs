//! Finished pictures: those that come with KataLab and those that were found helpful.

use std::sync::LazyLock;

use serde::Deserialize;
use serde_json::value::RawValue;

use super::*;
use crate::kernel::{self, Actor, Result, Time, Uuid, refusal};

/// A picture of the catalogue: made by the tutor and found helpful by a learner, or by an
/// admin. Learners get it once it is published.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedPicture {
    pub id: Uuid,
    /// Where it was made; empty for one by an admin.
    pub exercise_id: String,
    /// "rust", "c", or empty for both.
    pub language: String,
    /// Says in a line when it fits; the model chooses by it.
    pub about: String,
    pub picture: Picture,
    pub published: bool,
    /// Counts the answers it was in.
    pub shown: i32,
    pub created_at: Time,
}

/// A finished picture the model can choose.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Offered {
    pub id: String,
    pub about: String,
    pub language: String,
    pub picture: Picture,
    /// The id in the store; none for those that come with KataLab.
    pub saved: Option<Uuid>,
}

/// The pictures that come with KataLab.
pub(super) static PREPARED: LazyLock<Vec<Offered>> = LazyLock::new(|| {
    #[derive(Deserialize)]
    struct Given<'a> {
        id: String,
        about: String,
        #[serde(default)]
        language: String,
        #[serde(borrow)]
        picture: &'a RawValue,
    }
    let all: Vec<Given> = serde_json::from_str(include_str!("catalogue.json"))
        .expect("catalogue.json is part of the program");
    let read = |p: Given| Offered {
        picture: read_data(p.picture.get()).unwrap_or_else(|| panic!("catalogue.json: {}", p.id)),
        id: p.id,
        about: p.about,
        language: p.language,
        saved: None,
    };
    all.into_iter().map(read).collect()
});

/// Bounds what the list adds to every question.
pub(super) const MAX_OFFERED: usize = 60;

/// The finished pictures for an exercise: those that come with KataLab, then the published
/// ones, those of the same exercise first.
pub(super) fn offered(published: &[SavedPicture], e: &Exercise) -> Vec<Offered> {
    let fits = |language: &str| language.is_empty() || language == e.language;
    let mut list = PREPARED.clone();
    list.retain(|p| fits(&p.language));
    let mut published: Vec<_> = published.iter().filter(|p| fits(&p.language)).collect();
    published.sort_by_key(|p| p.exercise_id != e.id);
    let room = MAX_OFFERED.saturating_sub(list.len());
    list.extend(published.into_iter().take(room).map(|p| {
        let id = p.id.to_string();
        Offered {
            id: format!("p-{}", &id[id.len() - 10..]),
            about: p.about.clone(),
            language: p.language.clone(),
            picture: p.picture.clone(),
            saved: Some(p.id),
        }
    }));
    list
}

pub(super) fn list_of(saved: &[Offered]) -> String {
    let Some(first) = saved.first() else {
        return String::new();
    };
    let list = saved.iter().map(|p| format!("- {}: {}\n", p.id, p.about));
    format!(
        "\n\nFinished pictures\nThese are checked. If one fits the question, take it instead of making your own, and say in your words how it applies to the learner's code:\n```picture\n{{\"kind\":\"saved\",\"picture\":\"{}\"}}\n```\n{}",
        first.id,
        list.collect::<String>()
    )
}

impl Service {
    /// Puts a picture of one of the actor's answers on the list of those an admin looks
    /// at. Nobody is named there. Pressing twice changes nothing.
    pub async fn keep(&self, actor: &Actor, message: Uuid, index: i32) -> Result<()> {
        let m = self.store.message(actor, message).await?;
        let at = usize::try_from(index).ok();
        let Some(p) = at.and_then(|i| m.parts.pictures.get(i)) else {
            return Err(refusal(kernel::Kind::NotFound, "there is no such picture"));
        };
        if p.page.is_some() || p.saved {
            return Ok(()); // it is in the catalogue already
        }
        let e = self.catalogue.exercise(&m.exercise_id);
        let kept = SavedPicture {
            id: (self.new_id)(),
            language: e.map(|e| e.language).unwrap_or_default(),
            about: p.title.clone(),
            picture: p.clone().alone(),
            published: false,
            shown: 0,
            created_at: (self.now)(),
            exercise_id: m.exercise_id,
        };
        self.store.add_picture(&kept, message, index).await
    }
}
