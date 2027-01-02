//! What answers cost, and how much there may be of them.

use time::UtcOffset;

use crate::kernel::{Duration, Kind, Result, Time, Uuid, refusal};

/// A dollar in the unit of every amount here: millionths of a US dollar.
pub const DOLLAR: i64 = 1_000_000;

/// Price for a million tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Price {
    pub input: i64,
    pub cached: i64,
    pub output: i64,
}

/// Tokens of one answer. `input` are those that were neither read from a cache nor
/// written into one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tokens {
    pub input: i64,
    pub cache_write: i64,
    pub cached: i64,
    pub output: i64,
}

impl Price {
    /// What an answer costs, rounded up. Writing into the cache costs a quarter more than
    /// fresh input, at the one provider that charges for it.
    pub fn cost(&self, t: Tokens) -> i64 {
        // Wide, for a provider may say any number.
        let n = i128::from;
        let quarters = (n(t.input) * 4 + n(t.cache_write) * 5) * n(self.input)
            + 4 * n(t.cached) * n(self.cached)
            + 4 * n(t.output) * n(self.output);
        let unit = 4 * n(DOLLAR);
        let cost = (quarters + unit - 1) / unit;
        cost.clamp(i64::MIN.into(), i64::MAX.into()) as i64
    }

    /// The highest possible cost of an answer: no token is shorter than a byte, and
    /// providers add a little of their own.
    pub fn most(&self, prompt_bytes: usize, max_output: i32) -> i64 {
        self.cost(Tokens {
            cache_write: prompt_bytes as i64 + 1000,
            output: max_output.into(),
            ..Tokens::default()
        })
    }
}

/// Settings of everything.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub enabled: bool,
    pub per_minute: i32,
    pub per_day: i32,
    pub per_address_day: i32,
    pub day_budget: i64,
    pub month_budget: i64,
    /// How many questions a review of a design counts as (FR-009 of spec 010).
    pub review_weight: i32,
    /// The month in which the admins were told.
    pub warned: String,
}

/// One answer in the books.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Usage {
    pub id: Uuid,
    pub function: String,
    pub model: String,
    pub cost: i64,
    /// The second model of the same question.
    pub again: bool,
    /// A question of an admin, which no limit but the budget stops.
    pub trial: bool,
    /// How many questions it counts as; 0 is 1.
    pub weight: i32,
    pub at: Time,
}

impl Usage {
    /// One question, still without a name and a cost.
    pub fn at(at: Time) -> Usage {
        Usage {
            id: Uuid::nil(),
            function: String::new(),
            model: String::new(),
            cost: 0,
            again: false,
            trial: false,
            weight: 1,
            at,
        }
    }

    /// How many questions it counts as; this is what the store keeps.
    pub fn weight(&self) -> i32 {
        self.weight.max(1)
    }

    /// Says in a refusal that this answer counts as more than one.
    fn counts(&self) -> String {
        match self.weight() {
            1 => String::new(),
            n => format!(", and a review counts as {n}"),
        }
    }
}

/// What the books say before an answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Spent {
    /// This and `day` count the questions of the person.
    pub minute: i64,
    pub day: i64,
    /// This and `month` are the cost of everybody.
    pub today: i64,
    pub month: i64,
    pub blocked: bool,
}

/// Tells a store from when on to count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Since {
    pub minute: Time,
    pub day: Time,
    pub month: Time,
}

impl Since {
    pub(super) fn before(now: Time) -> Since {
        Since {
            minute: now - Duration::minutes(1),
            day: start_of_day(now),
            month: start_of_month(now),
        }
    }
}

// Days and months are those of UTC, the same for everybody.

pub(super) fn start_of_day(t: Time) -> Time {
    t.to_offset(UtcOffset::UTC)
        .replace_time(time::Time::MIDNIGHT)
}

pub(super) fn start_of_month(t: Time) -> Time {
    let day = start_of_day(t);
    day - Duration::days(i64::from(day.day()) - 1)
}

pub(super) fn month_name(t: Time) -> String {
    let t = t.to_offset(UtcOffset::UTC);
    format!("{:04}-{:02}", t.year(), u8::from(t.month()))
}

pub(super) fn until_tomorrow(now: Time) -> String {
    let left = start_of_day(now) + Duration::days(1) - now;
    match (left + Duration::minutes(30)).whole_hours() {
        0 => "less than an hour".into(),
        1 => "about an hour".into(),
        h => format!("about {h} hours"),
    }
}

impl Settings {
    /// Refuses settings that cannot be meant.
    pub fn check(&self) -> Result<()> {
        let invalid = |msg: &str| Err(refusal(Kind::Invalid, msg));
        let limits = [self.per_minute, self.per_day, self.per_address_day];
        if limits.iter().any(|n| !(1..=100_000).contains(n)) {
            return invalid(
                "a limit is between 1 and 100,000; to let nobody ask, switch the tutor off",
            );
        }
        if !(1..=10).contains(&self.review_weight) {
            return invalid("a review counts as 1 to 10 questions");
        }
        let budgets = [self.day_budget, self.month_budget];
        if budgets.iter().any(|b| !(0..=100_000 * DOLLAR).contains(b)) {
            return invalid("a budget is between 0 and 100,000 dollars");
        }
        Ok(())
    }

    /// Decides whether an answer may start.
    pub fn allow(&self, u: &Usage, b: &Spent) -> Result<()> {
        let exhausted = |msg: String| Err(refusal(Kind::Exhausted, msg));
        let weight = i64::from(u.weight());
        if !self.enabled && !u.trial {
            return Err(refusal(Kind::Precondition, "the tutor is switched off"));
        }
        if b.blocked && !u.trial {
            return Err(refusal(
                Kind::Forbidden,
                "this account cannot ask the tutor any more; write to the operator if you think that is wrong",
            ));
        }
        if !u.again && b.minute + weight > self.per_minute.into() {
            return exhausted(format!(
                "the limit is {} questions a minute{}; please wait a moment",
                self.per_minute,
                u.counts()
            ));
        }
        if !u.again && b.day + weight > self.per_day.into() {
            return exhausted(format!(
                "the limit is {} questions a day{}; it goes on in {}",
                self.per_day,
                u.counts(),
                until_tomorrow(u.at)
            ));
        }
        if b.month + u.cost > self.month_budget {
            return exhausted(
                "the tutor has used up its budget for this month; it is back on the 1st".into(),
            );
        }
        if b.today + u.cost > self.day_budget {
            return exhausted(format!(
                "the tutor has used up its budget for today; it goes on in {}",
                until_tomorrow(u.at)
            ));
        }
        Ok(())
    }

    /// Whether the admins have to be told now that 80 % of the month's budget is gone.
    pub(super) fn warn(&self, month: i64, now: Time) -> bool {
        self.month_budget > 0
            && month * 5 >= self.month_budget * 4
            && self.warned != month_name(now)
    }
}
