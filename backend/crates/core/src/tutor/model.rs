//! What the tutor can do, who answers, and what was said.

use super::text::{quoted, text};
use super::*;
use crate::kernel::{self, Actor, Duration, Result, Time, Uuid, refusal};

/// How long conversations stay after their last message, and how long the usage knows its
/// person.
pub const KEEP: Duration = Duration::days(30);

/// Where a function shows up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    /// None of the others; [`Function::change`] refuses it.
    #[default]
    Unknown,
    Error,
    Selection,
    Exercise,
    Question,
    Solved,
    /// On the For You page (spec 008): instead of an exercise the model gets the
    /// learner's concept map, what matters to them and today's list.
    ForYou,
    /// Reviews the design of a design task against its rubric (spec 010); its answer
    /// carries one entry per rubric point.
    Review,
}

impl Place {
    /// Its name in the database.
    pub fn as_str(self) -> &'static str {
        match self {
            Place::Unknown => "",
            Place::Error => "error",
            Place::Selection => "selection",
            Place::Exercise => "exercise",
            Place::Question => "question",
            Place::Solved => "solved",
            Place::ForYou => "for_you",
            Place::Review => "design_review",
        }
    }

    pub fn parse(s: &str) -> Place {
        match s {
            "error" => Place::Error,
            "selection" => Place::Selection,
            "exercise" => Place::Exercise,
            "question" => Place::Question,
            "solved" => Place::Solved,
            "for_you" => Place::ForYou,
            "design_review" => Place::Review,
            _ => Place::Unknown,
        }
    }
}

/// The language a provider speaks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// None of the others; [`Provider::check`] refuses it.
    #[default]
    Unknown,
    Anthropic,
    OpenAi,
}

impl Kind {
    /// Its name in the database.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Unknown => "",
            Kind::Anthropic => "anthropic",
            Kind::OpenAi => "openai",
        }
    }

    pub fn parse(s: &str) -> Kind {
        match s {
            "anthropic" => Kind::Anthropic,
            "openai" => Kind::OpenAi,
            _ => Kind::Unknown,
        }
    }
}

/// Runs models.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Provider {
    /// Nil for a new one.
    pub id: Uuid,
    pub name: String,
    pub kind: Kind,
    /// Without a slash at the end.
    pub url: String,
    /// Empty for a server that needs none.
    pub sealed_key: Vec<u8>,
    pub enabled: bool,
}

/// A model of a provider.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Model {
    /// Nil for a new one.
    pub id: Uuid,
    pub provider_id: Uuid,
    /// What the provider calls it.
    pub name: String,
    pub price: Price,
    /// How much it thinks; empty for the provider's default.
    pub effort: String,
    pub enabled: bool,
}

/// One thing the tutor does.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Function {
    /// Empty for a new one.
    pub id: String,
    pub name: String,
    pub place: Place,
    pub instructions: String,
    /// Former instructions, the newest first.
    pub former: Vec<String>,
    /// Answers, and `second` if that fails.
    pub model: Option<Uuid>,
    pub second: Option<Uuid>,
    /// In tokens, thinking included.
    pub max_output: i32,
    pub admins_only: bool,
    pub enabled: bool,
    /// It may offer a change of the code.
    pub may_change: bool,
    /// It may add pictures.
    pub may_draw: bool,
}

/// A message of a conversation.
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub id: Uuid,
    pub exercise_id: String,
    pub text: String,
    pub answer: bool,
    pub incomplete: bool,
    pub reported: bool,
    pub created_at: Time,
    pub parts: Parts,
}

/// An answer a learner has shown to the admins.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub message: Message,
    pub question: String,
}

/// Everything an admin has set up.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Set {
    pub settings: Settings,
    pub providers: Vec<Provider>,
    pub models: Vec<Model>,
    /// Those that were saved. [`Set::all_functions`] has the others as well.
    pub functions: Vec<Function>,
}

/// The functions that come with KataLab, with their original instructions.
pub fn built_in() -> Vec<Function> {
    let function = |id: &str, name: &str, place, max_output, instructions: &str| Function {
        id: id.into(),
        name: name.into(),
        place,
        instructions: instructions.into(),
        max_output,
        enabled: true,
        ..Function::default()
    };
    vec![
        Function {
            may_draw: true,
            ..function(
                "explain-error",
                "Explain this error",
                Place::Error,
                3000,
                "The learner's last run failed. Explain the first error that matters: what the compiler, the test or the program complains about, and why this code causes it. Point at the lines. Say in general terms what kind of change is needed and end with one question or one hint that lets the learner find the change. Do not write the corrected code.",
            )
        },
        Function {
            may_draw: true,
            ..function(
                "explain-selection",
                "Explain",
                Place::Selection,
                2500,
                "Explain the selected lines: what they do, and the one idea of the language that is needed to read them. If they contain the mistake of this exercise, say that it is worth a second look, not what it is.",
            )
        },
        Function {
            may_draw: true,
            ..function(
                "next-step",
                "Show me the next step",
                Place::Exercise,
                2000,
                "The learner does not know how to go on. Give the smallest next step that moves them forward, in two or three sentences, and the line where it belongs. If something already works, say so first, in a few words and only if it is true. Do not write the solution.",
            )
        },
        Function {
            may_change: true,
            ..function(
                "change",
                "Show me the change",
                Place::Exercise,
                4000,
                "The learner has tried and now wants to see how it is done. Show the change that makes this exercise work, and name the one idea of the language behind it, so that they can do the next one alone.",
            )
        },
        function(
            "review",
            "What was good?",
            Place::Solved,
            1500,
            "The learner has just solved this exercise. Look at their code in code_now. Say in one or two sentences what is good about this solution; be concrete and true, no flattery. Then name one thing worth a look next: a shorter way, a habit of people who write this language every day, or the question that follows from this idea. Here you may show a few lines of code. At most 90 words.",
        ),
        function(
            "coach",
            "What should I work on?",
            Place::ForYou,
            2000,
            r#"This question comes from the For You page, not from an exercise. Instead of an exercise you get the learner's progress: the concept map with levels and their reasons, what matters to them, and today's list with why each entry is on it. Answer their question from this, for example what to work on next or why something is on the list. Name the weak concepts that matter to them and lead to entries of today's list. You may link to KataLab with Markdown links, and only to the addresses in the progress: exercises as [name](/course/exercise), concepts as [name](/concepts/id), explainers as [question](/explained/id). Never invent a level, an exercise or an address. You cannot change the list or the map; if they want that, tell them about "Not now", "Too easy" and the sliders on the account page. At most 150 words."#,
        ),
        function(
            "design-review",
            "Review my design",
            Place::Review,
            4000,
            "The learner has submitted their design for review. Go through the rubric point by point and judge what design_now really contains, not what it could mean. Be concrete: name the boxes, the numbers or the sentences you mean. Where a point is missing or partly there, say what is missing as a hint or a question, not as the finished answer.",
        ),
        Function {
            may_draw: true,
            ..function(
                "question",
                "Ask",
                Place::Question,
                3000,
                "Answer the learner's question about this exercise or its language. Examples may be short pieces of code that show the idea with other names than the exercise. If they ask for the solution, offer the next step instead.",
            )
        },
    ]
}

/// The instructions a function came with; empty for one of the admins' own.
pub fn original(id: &str) -> String {
    let found = built_in().into_iter().find(|f| f.id == id);
    found.map(|f| f.instructions).unwrap_or_default()
}

/// A model together with its provider.
#[derive(Clone, Debug)]
pub(super) struct Choice {
    pub model: Model,
    pub provider: Provider,
}

impl Set {
    /// Those that come with KataLab, as saved or else as they came, and then the admins'
    /// own.
    pub fn all_functions(&self) -> Vec<Function> {
        let mut saved = self.functions.clone();
        let mut list: Vec<Function> = built_in()
            .into_iter()
            .map(|f| match saved.iter().position(|g| g.id == f.id) {
                Some(i) => saved.remove(i),
                None => f,
            })
            .collect();
        list.append(&mut saved);
        list
    }

    /// Finds a model that can answer.
    pub(super) fn choice(&self, id: Uuid) -> Option<Choice> {
        self.models
            .iter()
            .filter(|m| m.id == id && m.enabled)
            .find_map(|m| {
                let mut all = self.providers.iter();
                let p = all.find(|p| p.id == m.provider_id && p.enabled)?;
                Some(Choice {
                    model: m.clone(),
                    provider: p.clone(),
                })
            })
    }

    /// Those of a function, the first one first.
    pub(super) fn choices(&self, f: &Function) -> Vec<Choice> {
        let ids = [f.model, f.second].into_iter().flatten();
        ids.filter_map(|id| self.choice(id)).collect()
    }

    /// The functions the actor can use now.
    pub fn offers(&self, actor: &Actor) -> Vec<Function> {
        if !self.settings.enabled {
            return Vec::new();
        }
        let mut list = self.all_functions();
        list.retain(|f| {
            f.enabled && (!f.admins_only || actor.admin) && !self.choices(f).is_empty()
        });
        list
    }

    /// The providers that questions to these functions may go to.
    pub(super) fn recipients(&self, list: &[Function]) -> Vec<Provider> {
        let mut all: Vec<Provider> = Vec::new();
        for c in list.iter().flat_map(|f| self.choices(f)) {
            if !all.iter().any(|p| p.id == c.provider.id) {
                all.push(c.provider);
            }
        }
        all
    }
}

pub(super) fn without(mut list: Vec<Provider>, agreed: &[Uuid]) -> Vec<Provider> {
    list.retain(|p| !agreed.contains(&p.id));
    list
}

fn invalid<T>(msg: impl Into<String>) -> Result<T> {
    Err(refusal(kernel::Kind::Invalid, msg))
}

impl Provider {
    /// Cleans it; `allowed` are the addresses of the operator.
    pub(super) fn check(&mut self, allowed: &[String]) -> Result<()> {
        self.name = text("the name", &self.name, 80)?;
        if self.kind == Kind::Unknown {
            return invalid("choose what kind of provider this is");
        }
        self.url = self.url.trim().trim_end_matches('/').to_owned();
        if !allowed.contains(&self.url) {
            return invalid(format!(
                "the address {} is not in KATALAB_TUTOR_URLS",
                quoted(&self.url)
            ));
        }
        Ok(())
    }
}

impl Model {
    /// Cleans it.
    pub(super) fn check(&mut self) -> Result<()> {
        self.name = text("the name of the model", &self.name, 120)?;
        let prices = [self.price.input, self.price.cached, self.price.output];
        if prices.iter().any(|p| !(0..=1000 * DOLLAR).contains(p)) {
            return invalid("a price is between 0 and 1,000 dollars for a million tokens");
        }
        if !["", "low", "medium", "high"].contains(&self.effort.as_str()) {
            return invalid(format!("there is no effort {}", quoted(&self.effort)));
        }
        Ok(())
    }
}

/// How many former instructions a function remembers.
const FORMER_KEPT: usize = 10;

impl Function {
    /// Cleans it, which replaces `before`, and keeps the former instructions.
    pub(super) fn change(&mut self, before: &Function, known: &Set) -> Result<()> {
        self.name = text("the name", &self.name, 40)?;
        self.instructions = text("the instruction", &self.instructions, MAX_INSTRUCTIONS)?;
        if self.place == Place::Unknown {
            return invalid("choose where the function shows up");
        }
        check_length(self.max_output)?;
        if self.model.is_none() && self.second.is_some() {
            return invalid("a second model needs a first one");
        }
        for id in [self.model, self.second].into_iter().flatten() {
            if !known.models.iter().any(|m| m.id == id) {
                return invalid("there is no such model");
            }
        }
        self.former.clone_from(&before.former);
        if !before.instructions.is_empty() && before.instructions != self.instructions {
            self.former
                .retain(|s| *s != before.instructions && *s != self.instructions);
            self.former.insert(0, before.instructions.clone());
            self.former.truncate(FORMER_KEPT);
        }
        Ok(())
    }
}

pub(super) fn check_length(max_output: i32) -> Result<()> {
    if !(100..=16000).contains(&max_output) {
        return invalid("the longest answer is between 100 and 16,000 tokens");
    }
    Ok(())
}
