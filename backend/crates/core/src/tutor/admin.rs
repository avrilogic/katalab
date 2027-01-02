//! What only admins do.

use super::text::{label, quoted, text};
use super::*;
use crate::kernel::{self, Actor, Duration, Error, Result, Uuid, async_trait, refusal};

/// A question of an admin with instructions that are not saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trial {
    pub model: Uuid,
    pub instructions: String,
    /// May be empty: then this only tests whether the model answers.
    pub exercise: String,
    pub source: String,
    pub question: String,
    pub max_output: i32,
    pub may_change: bool,
    pub may_draw: bool,
}

impl Service {
    /// Refuses everybody else, and everybody if there is no secret key.
    fn admin(&self, actor: &Actor) -> Result<&dyn Sealer> {
        actor.manages()?;
        self.sealer.as_deref().ok_or_else(no_tutor)
    }

    /// What is set up and what it has cost in 30 days.
    pub async fn administration(&self, actor: &Actor) -> Result<(Set, Books, Vec<SavedPicture>)> {
        self.admin(actor)?;
        let set = self.store.set().await?;
        let pictures = self.store.pictures(false).await?;
        let now = (self.now)();
        let from = start_of_day(now) - Duration::days(29);
        let books = self.store.books(from, Since::before(now)).await?;
        Ok((set, books, pictures))
    }

    /// Replaces limits, budgets and the switch.
    pub async fn save_settings(&self, actor: &Actor, v: Settings) -> Result<()> {
        self.admin(actor)?;
        v.check()?;
        self.store.save_settings(&v).await
    }

    /// Adds a provider, or changes the one with the id. An empty key keeps the one there
    /// is.
    pub async fn save_provider(&self, actor: &Actor, mut p: Provider, key: &str) -> Result<Uuid> {
        self.admin(actor)?;
        p.check(&self.allowed)?;
        let mut moved = false;
        if p.id.is_nil() {
            p.id = (self.new_id)();
        } else {
            let set = self.store.set().await?;
            let before = set.providers.into_iter().find(|b| b.id == p.id);
            let before = before.ok_or_else(|| no_such("provider"))?;
            moved = before.url != p.url;
            p.sealed_key = before.sealed_key;
            // A key never goes to another address without being typed again.
            if moved && !p.sealed_key.is_empty() && key.is_empty() {
                return Err(refusal(
                    kernel::Kind::Invalid,
                    "enter the key again, because the address is another one",
                ));
            }
        }
        let key = key.trim();
        if !key.is_empty() {
            if key.len() > 1000 || key.contains(|c| c <= ' ' || c > '~') {
                return Err(refusal(
                    kernel::Kind::Invalid,
                    "this does not look like a key",
                ));
            }
            p.sealed_key = self.admin(actor)?.seal(&p.id.to_string(), key);
        }
        self.store.save_provider(&p, moved).await?;
        Ok(p.id)
    }

    /// Removes a provider without models.
    pub async fn delete_provider(&self, actor: &Actor, id: Uuid) -> Result<()> {
        self.admin(actor)?;
        self.store.delete_provider(id).await
    }

    /// Adds a model, or changes the one with the id.
    pub async fn save_model(&self, actor: &Actor, mut m: Model) -> Result<Uuid> {
        self.admin(actor)?;
        m.check()?;
        let set = self.store.set().await?;
        if !set.providers.iter().any(|p| p.id == m.provider_id) {
            return Err(no_such("provider"));
        }
        if m.id.is_nil() {
            m.id = (self.new_id)();
        } else if !set.models.iter().any(|b| b.id == m.id) {
            return Err(no_such("model"));
        }
        self.store.save_model(&m).await?;
        Ok(m.id)
    }

    /// Removes a model that no function uses.
    pub async fn delete_model(&self, actor: &Actor, id: Uuid) -> Result<()> {
        self.admin(actor)?;
        let set = self.store.set().await?;
        let mut all = set.functions.iter();
        if let Some(f) = all.find(|f| f.model == Some(id) || f.second == Some(id)) {
            let name = quoted(&f.name);
            return Err(refusal(
                kernel::Kind::Precondition,
                format!("the function {name} uses this model; choose another one there first"),
            ));
        }
        self.store.delete_model(id).await
    }

    /// Adds a function, or changes the one with the id.
    pub async fn save_function(&self, actor: &Actor, mut f: Function) -> Result<String> {
        self.admin(actor)?;
        let set = self.store.set().await?;
        let mut before = Function::default();
        if f.id.is_empty() {
            f.id = (self.new_id)().to_string();
            if set.functions.len() >= 50 {
                return Err(refusal(
                    kernel::Kind::Exhausted,
                    "there are 50 functions already; remove one first",
                ));
            }
        } else {
            let found = set.all_functions().into_iter().find(|b| b.id == f.id);
            before = found.ok_or_else(|| no_such("function"))?;
        }
        if !original(&f.id).is_empty() {
            f.place = before.place;
        }
        f.change(&before, &set)?;
        self.store.save_function(&f).await?;
        Ok(f.id)
    }

    /// Removes one of the admins' own.
    pub async fn delete_function(&self, actor: &Actor, id: &str) -> Result<()> {
        self.admin(actor)?;
        if !original(id).is_empty() {
            return Err(refusal(
                kernel::Kind::Precondition,
                "this function belongs to KataLab; switch it off instead",
            ));
        }
        self.store.delete_function(id).await
    }

    /// Keeps an account from asking, or lets it again.
    pub async fn block(&self, actor: &Actor, account: Uuid, blocked: bool) -> Result<()> {
        self.admin(actor)?;
        self.store.block(account, blocked).await
    }

    /// Takes an answer off the list of reports.
    pub async fn dismiss(&self, actor: &Actor, message: Uuid) -> Result<()> {
        self.admin(actor)?;
        self.store.dismiss(message).await
    }

    /// Changes a picture of the catalogue, or adds one without an id. `data` is in the
    /// form the model writes ([`Picture::data`]).
    pub async fn save_picture(
        &self,
        actor: &Actor,
        id: Option<Uuid>,
        about: &str,
        language: &str,
        data: &str,
        published: bool,
    ) -> Result<Uuid> {
        self.admin(actor)?;
        let about = text("the line that says when it fits", about, 160)?;
        let invalid = |msg: String| Err(refusal(kernel::Kind::Invalid, msg));
        if !["", "rust", "c"].contains(&language) {
            return invalid(format!("there is no language {}", quoted(language)));
        }
        let Some(p) = read_data(data).filter(|p| p.page.is_none()) else {
            return invalid(
                "this is not the data of a picture; docu/tutor.md shows its form".into(),
            );
        };
        let v = SavedPicture {
            id: id.unwrap_or_else(|| (self.new_id)()),
            exercise_id: String::new(),
            language: language.to_owned(),
            about: label(&about, 160),
            picture: p.alone(),
            published,
            shown: 0,
            created_at: (self.now)(),
        };
        match id {
            None => self.store.add_picture(&v, v.id, 0).await?,
            Some(_) => self.store.save_picture(&v).await?,
        }
        Ok(v.id)
    }

    /// Takes a picture out of the catalogue. Answers that hold it keep it.
    pub async fn delete_picture(&self, actor: &Actor, id: Uuid) -> Result<()> {
        self.admin(actor)?;
        self.store.delete_picture(id).await
    }

    /// Answers a trial and returns what it has cost. The limits of persons do not count
    /// for it, the budget does. It works while the tutor is off. Dropping it ends the
    /// request; the highest cost stays in the books then.
    pub async fn try_out(&self, actor: &Actor, mut t: Trial) -> Result<(Message, i64)> {
        self.admin(actor)?;
        let set = self.store.set().await?;
        let Some(c) = set.choice(t.model) else {
            return Err(refusal(
                kernel::Kind::Invalid,
                "this model or its provider is switched off",
            ));
        };
        // Thinking counts as well, so a short answer still needs some room.
        let mut call = Call {
            max_output: 1000,
            system: "You are tested. Answer with one short sentence.".into(),
            turns: vec![Turn {
                answer: false,
                text: "Do you hear me?".into(),
            }],
            ..Call::default()
        };
        let mut f = Function::default();
        let mut saved = Vec::new();
        let mut design = None;
        if !t.exercise.is_empty() {
            let Some(e) = self.catalogue.exercise(&t.exercise) else {
                return Err(no_exercise(&t.exercise));
            };
            f = Function {
                place: Place::Question,
                instructions: text("the instruction", &t.instructions, MAX_INSTRUCTIONS)?,
                may_change: t.may_change,
                may_draw: t.may_draw,
                ..f
            };
            check_length(t.max_output)?;
            if t.source.is_empty() {
                t.source.clone_from(&e.source);
            }
            // On a design task without a question it is tried as a review.
            if e.design.is_some() {
                (f.may_change, f.may_draw) = (false, false);
                if t.question.trim().is_empty() {
                    f.place = Place::Review;
                }
            }
            let mut q = Question {
                text: t.question,
                source: t.source.clone(),
                ..Question::default()
            };
            q.check(&f)?;
            if f.may_draw {
                saved = offered(&self.store.pictures(true).await?, &e);
            }
            call = Call {
                max_output: t.max_output,
                system: match &e.design {
                    Some(d) => design_system(&f, &e, d),
                    None => system(&f, &e, &saved),
                },
                turns: turns(&[], &f, &q, e.design.as_ref()),
                ..Call::default()
            };
            design = e.design;
        }
        let mut ear = Ear {
            ev: &Nobody,
            said: String::new(),
            question: None,
        };
        let order = Order {
            function: "Trial",
            again: true,
            trial: true,
            weight: 1,
        };
        let (cost, end) = self.pay(actor, order, &c, &call, &mut ear).await;
        end.map_err(|e| {
            if refused(&e) {
                return e;
            }
            // An admin may read why it does not work.
            let why = format!("the model does not answer: {}", short(&e));
            refusal(kernel::Kind::Unavailable, why)
        })?;
        let (text, parts, _) = parse(&clean(&ear.said), &t.source, &f, &saved, design.as_ref());
        let m = Message {
            id: Uuid::nil(),
            exercise_id: String::new(),
            text,
            answer: true,
            incomplete: false,
            reported: false,
            created_at: (self.now)(),
            parts,
        };
        Ok((m, cost))
    }
}

fn no_such(what: &str) -> Error {
    refusal(kernel::Kind::NotFound, format!("there is no such {what}"))
}

fn short(e: &Error) -> String {
    clean(&e.to_string()).chars().take(400).collect()
}

/// For a trial, which shows its answer as a whole.
struct Nobody;

#[async_trait]
impl Events for Nobody {
    async fn asked(&self, _: &Message) -> Result<()> {
        Ok(())
    }

    async fn words(&self, _: &str) -> Result<()> {
        Ok(())
    }

    async fn checking(&self) -> Result<()> {
        Ok(())
    }

    async fn gone(&self) {
        std::future::pending().await
    }
}
