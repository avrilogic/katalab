//! Asking.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration as Wait;

use super::text::quoted;
use super::*;
use crate::kernel::{
    self, Actor, Clock, Doing, Duration, Error, Ids, Result, Time, Uuid, async_trait, fault,
    refusal,
};

/// The exercise id of questions on the For You page.
pub const FOR_YOU: &str = "for-you";

/// Is told of a question or a review: the actor and the exercise.
pub type Told<T> = Arc<dyn Fn(Actor, String) -> Doing<T> + Send + Sync>;
/// Returns something about the actor.
pub type About<T> = Arc<dyn Fn(Actor) -> Doing<T> + Send + Sync>;

/// Holds the use cases.
pub struct Service {
    pub store: Arc<dyn Store>,
    pub catalogue: Arc<dyn Catalogue>,
    pub models: Arc<dyn Answerer>,
    /// None: changes are shown without a run.
    pub checker: Option<Arc<dyn Checker>>,
    /// None without `KATALAB_SECRET_KEY`; then there is no tutor.
    pub sealer: Option<Arc<dyn Sealer>>,
    /// The addresses providers may have.
    pub allowed: Vec<String>,
    /// None: nobody is told.
    pub news: Option<Arc<dyn News>>,
    /// Is told of every question that was paid for, for the concept map; never of its
    /// text.
    pub counted: Option<Told<()>>,
    /// Is told of a review of a design task that found every must-have covered.
    pub reviewed: Option<Told<Result<()>>>,
    /// Returns the learner's progress as text: concept map, what matters, today's list.
    /// None: nothing is offered on For You.
    pub coach: Option<About<Result<String>>>,
    pub now: Clock,
    pub new_id: Ids,
    desk: Mutex<Doorkeeper>,
}

/// Counts who comes in.
#[derive(Default)]
struct Doorkeeper {
    /// The accounts that are being answered.
    asking: HashSet<Uuid>,
    /// Counts the questions of each network address on `day`.
    day: Option<Time>,
    addresses: HashMap<String, i32>,
    cleaned: Option<Time>,
}

/// What the page of an exercise needs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Desk {
    pub offers: Vec<Function>,
    /// The recipients the actor has not agreed to yet.
    pub ask_for: Vec<Provider>,
    pub messages: Vec<Message>,
}

impl Service {
    /// A service without the optional parts. Without a `sealer` it offers nothing.
    pub fn new(
        store: Arc<dyn Store>,
        catalogue: Arc<dyn Catalogue>,
        models: Arc<dyn Answerer>,
        now: Clock,
        new_id: Ids,
    ) -> Service {
        Service {
            store,
            catalogue,
            models,
            checker: None,
            sealer: None,
            allowed: Vec::new(),
            news: None,
            counted: None,
            reviewed: None,
            coach: None,
            now,
            new_id,
            desk: Mutex::default(),
        }
    }

    /// Whether members can ask anything.
    pub async fn available(&self) -> Result<bool> {
        if self.sealer.is_none() {
            return Ok(false);
        }
        let set = self.store.set().await?;
        Ok(!set.offers(&Actor::default()).is_empty())
    }

    /// What the actor can ask, and the conversation.
    pub async fn open(&self, actor: &Actor, exercise: &str) -> Result<Desk> {
        if self.sealer.is_none() {
            return Ok(Desk::default());
        }
        let set = self.store.set().await?;
        let offers = set.offers(actor);
        if offers.is_empty() {
            return Ok(Desk::default());
        }
        let agreed = self.store.agreed(actor).await?;
        Ok(Desk {
            ask_for: without(set.recipients(&offers), &agreed),
            messages: self.store.messages(actor, exercise).await?,
            offers,
        })
    }

    /// Notes that the actor's questions may go to these providers.
    pub async fn agree(&self, actor: &Actor, providers: &[Uuid]) -> Result<()> {
        self.store.agree(actor, providers, (self.now)()).await
    }

    /// Deletes the actor's conversation about an exercise, or all.
    pub async fn clear(&self, actor: &Actor, exercise: &str) -> Result<()> {
        self.store.clear(actor, exercise).await
    }

    /// Shows an answer of the actor to the admins.
    pub async fn report(&self, actor: &Actor, id: Uuid) -> Result<()> {
        self.store.report(actor, id).await
    }

    fn doorkeeper(&self) -> MutexGuard<'_, Doorkeeper> {
        // Nothing in there can be half done.
        self.desk.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Lets one question of each person through at a time, and as many of an address as a
    /// day allows.
    fn enter(&self, actor: &Actor, address: &str, most: i32) -> Result<Inside<'_>> {
        let exhausted = |msg| Err(refusal(kernel::Kind::Exhausted, msg));
        let mut desk = self.doorkeeper();
        if desk.asking.contains(&actor.id) {
            return exhausted("the tutor is still answering your last question".to_owned());
        }
        let now = (self.now)();
        let today = Some(start_of_day(now));
        if desk.day != today {
            desk.day = today;
            desk.addresses.clear();
        }
        let count = desk.addresses.entry(address.to_owned()).or_default();
        if *count >= most {
            return exhausted(format!(
                "the limit is {most} questions a day from one network; it goes on in {}",
                until_tomorrow(now)
            ));
        }
        *count += 1;
        desk.asking.insert(actor.id);
        Ok(Inside {
            service: self,
            id: actor.id,
        })
    }

    /// Answers a question. `address` is the caller's network address. If nobody waits any
    /// more on the way ([`Events::gone`]), the request to the model ends and what there is
    /// of the answer is kept.
    ///
    /// Run it in a task of its own and do not drop it: what was paid for would not be
    /// settled, and the words so far would be lost.
    pub async fn ask(
        &self,
        actor: &Actor,
        address: &str,
        exercise: &str,
        function: &str,
        q: Question,
        ev: &dyn Events,
    ) -> Result<Message> {
        let prepared = self.prepare(actor, address, exercise, function, q);
        let asked = while_waiting(ev, prepared).await?;
        let m = self.answer(actor, address, exercise, &asked, ev).await?;
        // A review that finds every must-have covered completes the task (story 4.2).
        if let (Some(reviewed), Some(Review { done: true, .. })) = (&self.reviewed, &m.parts.review)
        {
            reviewed(actor.clone(), exercise.to_owned()).await?;
        }
        Ok(m)
    }

    /// Everything before the first payment: may they ask this, and what is the model told?
    async fn prepare(
        &self,
        actor: &Actor,
        address: &str,
        exercise: &str,
        function: &str,
        mut q: Question,
    ) -> Result<Asked<'_>> {
        if self.sealer.is_none() {
            return Err(no_tutor());
        }
        let for_you = exercise == FOR_YOU;
        let found = if for_you {
            let here = self.coach.is_some() && !actor.guest;
            here.then(|| Exercise {
                id: FOR_YOU.into(),
                name: "For You".into(),
                ..Exercise::default()
            })
        } else {
            self.catalogue.exercise(exercise)
        };
        let Some(mut e) = found else {
            return Err(no_exercise(exercise));
        };
        let set = self.store.set().await?;
        let Some(f) = set.offers(actor).into_iter().find(|f| f.id == function) else {
            return Err(refusal(
                kernel::Kind::Precondition,
                "the tutor does not offer this at the moment; please reload the page",
            ));
        };
        let invalid = |msg| Err(refusal(kernel::Kind::Invalid, msg));
        if for_you != (f.place == Place::ForYou) {
            return invalid("this function belongs to another page");
        }
        if e.design.is_some() && !matches!(f.place, Place::Review | Place::Question) {
            return invalid("this function belongs to exercises with code");
        }
        if e.design.is_none() && f.place == Place::Review {
            return invalid("this function belongs to design tasks");
        }
        if let Some(coach) = self.coach.as_ref().filter(|_| for_you) {
            e.description = coach(actor.clone()).await?;
        }
        q.check(&f)?;
        let agreed = self.store.agreed(actor).await?;
        if !without(set.recipients(std::slice::from_ref(&f)), &agreed).is_empty() {
            return Err(refusal(
                kernel::Kind::Precondition,
                "please agree first to where your question goes",
            ));
        }
        let inside = self.enter(actor, address, set.settings.per_address_day)?;
        self.forget().await;

        let before = self.store.messages(actor, exercise).await?;
        let mut saved = Vec::new();
        if f.may_draw && e.design.is_none() {
            saved = offered(&self.store.pictures(true).await?, &e);
        }
        let mut weight = 1;
        let system = match &e.design {
            Some(d) => {
                if f.place == Place::Review {
                    weight = set.settings.review_weight;
                }
                design_system(&f, &e, d)
            }
            None => system(&f, &e, &saved),
        };
        Ok(Asked {
            call: Call {
                max_output: f.max_output,
                system,
                turns: turns(&before, &f, &q, e.design.as_ref()),
                ..Call::default()
            },
            models: set.choices(&f),
            design: e.design,
            f,
            q,
            saved,
            weight,
            _inside: inside,
        })
    }

    /// Whether the actor can have a design reviewed now: the tutor offers a review, and
    /// neither a limit nor a block stands in the way. Otherwise a learner's own tick
    /// completes a task (spec 010, story 4.5).
    pub async fn can_review(&self, actor: &Actor) -> Result<bool> {
        if self.sealer.is_none() || actor.guest {
            return Ok(false);
        }
        let set = self.store.set().await?;
        let offers = set.offers(actor);
        if !offers.iter().any(|f| f.place == Place::Review) {
            return Ok(false);
        }
        let now = (self.now)();
        let b = self.store.spent(actor, Since::before(now)).await?;
        let u = Usage {
            weight: set.settings.review_weight,
            ..Usage::at(now)
        };
        Ok(set.settings.allow(&u, &b).is_ok())
    }

    /// Asks one model after the other until one speaks.
    async fn answer(
        &self,
        actor: &Actor,
        address: &str,
        exercise: &str,
        a: &Asked<'_>,
        ev: &dyn Events,
    ) -> Result<Message> {
        let mut ear = Ear {
            ev,
            said: String::new(),
            question: Some(Kept {
                actor,
                exercise,
                shown: a.q.shown(&a.f),
            }),
        };
        let mut end = Ok(());
        for (n, c) in a.models.iter().enumerate() {
            let u = Order {
                function: &a.f.name,
                again: n > 0,
                trial: false,
                weight: a.weight,
            };
            (_, end) = self.pay(actor, u, c, &a.call, &mut ear).await;
            // Words that are out cannot be taken back, so nobody else goes on.
            let Err(e) = &end else { break };
            if is_gone(ev).await || !ear.said.is_empty() || refused(e) {
                break;
            }
        }
        if ear.said.trim().is_empty() {
            if is_gone(ev).await {
                return Err(Gone.into());
            }
            return Err(match end {
                Ok(()) => no_model(),
                Err(e) if refused(&e) => e,
                Err(e) => no_model().because(reason(e)),
            });
        }
        let (text, mut parts, used) = parse(
            &clean(&ear.said),
            &a.q.source,
            &a.f,
            &a.saved,
            a.design.as_ref(),
        );
        for id in used.iter().filter_map(|o| o.saved) {
            let _ = self.store.shown(id).await; // only a number for the admins
        }
        if let (Some(c), Some(checker)) = (&mut parts.change, &self.checker)
            && !is_gone(ev).await
            && ev.checking().await.is_ok()
        {
            let lines: Vec<&str> = a.q.source.split('\n').collect();
            let source = c.apply(&lines);
            // Without a result, for example because every place is taken, the page says
            // that it was not run.
            let run = checker.passes(actor, address, exercise, &source);
            let run = while_waiting(ev, async { tokio::time::timeout(CHECK_TIME, run).await? });
            c.check = run.await.ok().map(|ok| match ok {
                true => Check::Passed,
                false => Check::Failed,
            });
        }
        let m = Message {
            id: (self.new_id)(),
            exercise_id: exercise.to_owned(),
            text,
            answer: true,
            incomplete: end.is_err(),
            reported: false,
            created_at: (self.now)(),
            parts,
        };
        // Also if the page was closed in the meantime.
        self.store.add_message(actor, &m).await?;
        Ok(m)
    }

    /// Keeps a question and tells of it.
    async fn paid(&self, q: Kept<'_>, ev: &dyn Events) -> Result<()> {
        let m = Message {
            id: (self.new_id)(),
            exercise_id: q.exercise.to_owned(),
            text: q.shown,
            answer: false,
            incomplete: false,
            reported: false,
            created_at: (self.now)(),
            parts: Parts::default(),
        };
        while_waiting(ev, self.store.add_message(q.actor, &m)).await?;
        if let Some(counted) = &self.counted {
            counted(q.actor.clone(), q.exercise.to_owned()).await;
        }
        ev.asked(&m).await
    }

    /// Sets the highest cost aside, asks the model and books the real cost, which is the
    /// first result.
    pub(super) async fn pay(
        &self,
        actor: &Actor,
        order: Order<'_>,
        c: &Choice,
        call: &Call,
        ear: &mut Ear<'_>,
    ) -> (i64, Result<()>) {
        let (mut u, call, now) = match self.reserve(actor, order, c, call, ear.ev).await {
            Ok(ready) => ready,
            Err(e) => return (0, Err(e)),
        };
        let ev = ear.ev;
        let mut listener = Listener {
            ear,
            started: false,
            used: None,
        };
        let (mut used, mut end) = (None, Ok(()));
        if let Some(q) = listener.ear.question.take() {
            end = self.paid(q, ev).await;
        }
        if end.is_ok() {
            let answer = self.models.answer(&call, &mut listener);
            let done = tokio::select! {
                biased;
                done = answer => Some(done),
                () = ev.gone() => None,
            };
            (used, end) = done.unwrap_or_else(|| (listener.used, Err(Gone.into())));
        }
        // Without a word from the provider the highest cost stays booked, unless it has
        // refused the question; so the books never say too little.
        if let Some(used) = used {
            u.cost = c.model.price.cost(used).max(0);
        } else if end.is_err() && !listener.started && !is_gone(ev).await {
            u.cost = 0;
        }
        let booked = self.settle(&u, now).await;
        (u.cost, both(end, booked))
    }

    /// Enters the highest cost, and returns the entry with the call as it goes to this
    /// model.
    async fn reserve(
        &self,
        actor: &Actor,
        order: Order<'_>,
        c: &Choice,
        call: &Call,
        ev: &dyn Events,
    ) -> Result<(Usage, Call, Time)> {
        let (model, provider) = (&c.model, &c.provider);
        // The operator may have taken the address off the list since.
        if !self.allowed.contains(&provider.url) {
            let name = quoted(&provider.name);
            return Err(fault(format!(
                "the address of {name} is not allowed any more"
            )));
        }
        let mut key = String::new();
        if !provider.sealed_key.is_empty() {
            let sealer = self.sealer.as_ref().ok_or_else(no_tutor)?;
            key = sealer.open(&provider.id.to_string(), &provider.sealed_key)?;
        }
        let now = (self.now)();
        let u = Usage {
            id: (self.new_id)(),
            function: order.function.to_owned(),
            model: model.name.clone(),
            cost: model.price.most(call.size(), call.max_output),
            again: order.again,
            trial: order.trial,
            weight: order.weight,
            at: now,
        };
        let allow = |set: &Settings, b: &Spent| set.allow(&u, b);
        let entry = self.store.reserve(actor, &u, Since::before(now), &allow);
        while_waiting(ev, entry).await?;
        let call = Call {
            kind: provider.kind,
            url: provider.url.clone(),
            key,
            model: model.name.clone(),
            effort: model.effort.clone(),
            ..call.clone()
        };
        Ok((u, call, now))
    }

    async fn settle(&self, u: &Usage, now: Time) -> Result<()> {
        let month = self.store.settle(u.id, u.cost, start_of_month(now)).await?;
        self.warn(month, now).await
    }

    /// Tells the admins once a month that the budget goes to its end.
    async fn warn(&self, month: i64, now: Time) -> Result<()> {
        let Some(news) = &self.news else {
            return Ok(());
        };
        let set = self.store.set().await?;
        if set.settings.warn(month, now) && self.store.warned(&month_name(now)).await? {
            news.budget_low().await;
        }
        Ok(())
    }

    /// Cleans up, once an hour at most.
    async fn forget(&self) {
        let now = (self.now)();
        {
            let mut desk = self.doorkeeper();
            if desk.cleaned.is_some_and(|t| now - t < Duration::hours(1)) {
                return;
            }
            desk.cleaned = Some(now);
        }
        let _ = self.store.forget(now - KEEP).await; // the next hour tries again
    }
}

/// How long the learner waits for the run of a change.
const CHECK_TIME: Wait = Wait::from_secs(30);

/// Somebody who is being answered. Dropping it lets them ask again.
struct Inside<'a> {
    service: &'a Service,
    id: Uuid,
}

impl Drop for Inside<'_> {
    fn drop(&mut self) {
        self.service.doorkeeper().asking.remove(&self.id);
    }
}

/// A question that may be asked.
struct Asked<'a> {
    f: Function,
    models: Vec<Choice>,
    /// Still without a model.
    call: Call,
    q: Question,
    saved: Vec<Offered>,
    design: Option<Design>,
    weight: i32,
    _inside: Inside<'a>,
}

/// What an answer is entered as.
pub(super) struct Order<'a> {
    pub function: &'a str,
    pub again: bool,
    pub trial: bool,
    pub weight: i32,
}

/// A question that is kept only once it is paid for: a refused one leaves no trace.
pub(super) struct Kept<'a> {
    actor: &'a Actor,
    exercise: &'a str,
    shown: String,
}

/// Hears an answer.
pub(super) struct Ear<'a> {
    pub ev: &'a dyn Events,
    pub said: String,
    /// None once it is kept, and for a trial.
    pub question: Option<Kept<'a>>,
}

/// The same for one model.
struct Listener<'a, 'b> {
    ear: &'a mut Ear<'b>,
    started: bool,
    used: Option<Tokens>,
}

#[async_trait]
impl Words for Listener<'_, '_> {
    async fn say(&mut self, w: &str) -> Result<()> {
        self.started = true;
        self.ear.said.push_str(w);
        self.ear.ev.words(w).await
    }

    fn used(&mut self, t: Tokens) {
        self.used = Some(t);
    }
}

/// Does it as long as somebody waits for the answer.
async fn while_waiting<T>(ev: &dyn Events, work: impl Future<Output = Result<T>>) -> Result<T> {
    tokio::select! {
        biased;
        () = ev.gone() => Err(Gone.into()),
        done = work => done,
    }
}

/// Whether nobody waits any more.
async fn is_gone(ev: &dyn Events) -> bool {
    tokio::select! {
        biased;
        () = ev.gone() => true,
        () = std::future::ready(()) => false,
    }
}

/// Makes text of a model fit for the database.
pub(super) fn clean(s: &str) -> String {
    s.replace('\0', "")
}

/// Tells a refusal for the caller from a provider that does not work.
pub(super) fn refused(e: &Error) -> bool {
    e.kind().is_some_and(|k| k != kernel::Kind::Unavailable)
}

/// The first of two errors, which takes the other one along to the log.
fn both(a: Result<()>, b: Result<()>) -> Result<()> {
    match (a, b) {
        (Err(Error::Fault(a)), Err(b)) if !a.is::<Gone>() => Err(fault(format!("{a}\n{b}"))),
        (Ok(()), b) => b,
        (a, _) => a,
    }
}

fn reason(e: Error) -> Box<dyn std::error::Error + Send + Sync> {
    match e {
        Error::Fault(cause) => cause,
        refusal => refusal.to_string().into(),
    }
}

pub(super) fn no_tutor() -> Error {
    refusal(
        kernel::Kind::Precondition,
        "there is no tutor here; the operator has to set KATALAB_SECRET_KEY",
    )
}

pub(super) fn no_exercise(id: &str) -> Error {
    let msg = format!("there is no exercise {}", quoted(id));
    refusal(kernel::Kind::NotFound, msg)
}

fn no_model() -> Error {
    refusal(
        kernel::Kind::Unavailable,
        "the tutor does not answer at the moment; please try again later",
    )
}
