//! What matters to a member (story 3).

use std::collections::BTreeMap;

use super::MIDDLE;
use crate::kernel::{Kind, Result, refusal};

/// A language that a member wants to practise, or that an exercise is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Language {
    Rust,
    C,
    /// Only of a profile.
    Both,
    /// No profile may have it.
    Other(String),
}

impl Language {
    pub fn as_str(&self) -> &str {
        match self {
            Language::Rust => "rust",
            Language::C => "c",
            Language::Both => "both",
            Language::Other(name) => name,
        }
    }

    pub fn parse(name: &str) -> Language {
        match name {
            "rust" => Language::Rust,
            "c" => Language::C,
            "both" => Language::Both,
            other => Language::Other(other.to_owned()),
        }
    }
}

/// A day, as a member can choose it.
pub const MINUTES: [i32; 3] = [10, 20, 40];

/// The highest importance, 0 the lowest ("not at all").
pub const VERY: i32 = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    /// Per area id, from 0 to [`VERY`]; a missing area is [`MIDDLE`].
    pub importance: BTreeMap<String, i32>,
    pub minutes: i32,
    pub language: Language,
    /// For story 7.
    pub streak: bool,
    /// Grows with every save; 0 until the first.
    pub version: i64,
}

impl Profile {
    /// That of a member who has not saved one.
    pub fn fresh() -> Profile {
        Profile {
            importance: BTreeMap::new(),
            minutes: 20,
            language: Language::Both,
            streak: true,
            version: 0,
        }
    }

    /// Whether the member has saved one.
    pub fn saved(&self) -> bool {
        self.version > 0
    }

    /// Stands for what today's list is chosen by: importance, minutes and language. The
    /// streak is not part of it, so switching it changes no list. It is kept with every
    /// list, so it never changes: FNV-1a without the sign.
    pub fn key(&self) -> i64 {
        let importance = self.importance.iter().map(|(a, i)| format!("{a}={i};"));
        let text = importance.collect::<String>();
        let text = format!("{text}{};{}", self.minutes, self.language.as_str());
        let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        (hash >> 1).cast_signed()
    }

    /// The importance of an area.
    pub fn of(&self, area: &str) -> i32 {
        self.importance.get(area).copied().unwrap_or(MIDDLE)
    }

    /// Refuses a profile that cannot be.
    pub fn check(&self, areas: &[String]) -> Result<()> {
        let no = |msg: String| Err(refusal(Kind::Invalid, msg));
        for (a, i) in &self.importance {
            if !areas.contains(a) {
                return no(format!("there is no area {a:?}"));
            }
            if !(0..=VERY).contains(i) {
                return no(format!("the importance of {a:?} must be from 0 to {VERY}"));
            }
        }
        if !MINUTES.contains(&self.minutes) {
            let m = self.minutes;
            return no(format!("a day has 10, 20 or 40 minutes here, not {m}"));
        }
        if let Language::Other(name) = &self.language {
            return no(format!("the language is rust, c or both, not {name:?}"));
        }
        Ok(())
    }
}
