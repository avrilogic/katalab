//! Tells people what happened, in the app and by mail, as they chose
//! (docu/notifications.md). The modules say what happened; here are the words, and here meet
//! those who know the list, the addresses and the mails.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};
use std::time::Duration as Wait;

use blockify_mail::{Block, House, Paper, Phrases, Thing};
use katalab_core::account::{self, Account, Happened, What};
use katalab_core::kernel::{
    Clock, Duration, Ids, Kind as Refusal, Result, Time, Uuid, async_trait, fault,
};
use sqlx::PgPool;
use time::format_description::well_known::Rfc3339;
use tokio::sync::{Notify, watch};
use tokio::time::{Instant, Interval, MissedTickBehavior, interval_at};

use crate::db::Step;
use crate::letters::{Letters, NOT_YOU};
use crate::mail::{self, Mail, smtp};
use crate::notification::{self, Kind, Label, Offer, Summary, both};
use crate::rpcx::whole;

/// How long a mail with news is tried.
const WORTH_SENDING: Duration = Duration::days(3);

#[derive(Clone)]
pub struct News(Arc<Desk>);

struct Desk {
    /// They tell news themselves, so they come last ([`News::meet`]).
    accounts: OnceLock<Arc<account::Service>>,
    notifications: Arc<notification::Service>,
    mails: Arc<mail::Service>,
    house: House,
    /// There is a mail to send.
    wake: Notify,
}

/// News for one person.
#[derive(Clone)]
struct Words {
    news: notification::News,
    /// Leads to the page that it is about.
    button: &'static str,
    /// What to do if it was somebody else, or empty.
    not_you: &'static str,
    /// What somebody wrote, or empty. In a mail it stands below `lead` then, instead of the
    /// text.
    quote: String,
    lead: &'static str,
    /// A mail said it already.
    told: bool,
}

impl Words {
    fn new(kind: Kind, title: impl Into<String>, text: impl Into<String>, target: &str) -> Words {
        Words {
            news: notification::News {
                kind,
                event: String::new(),
                title: title.into(),
                text: text.into(),
                target: target.into(),
            },
            button: "",
            not_you: "",
            quote: String::new(),
            lead: "",
            told: false,
        }
    }

    fn paper(&self) -> Paper {
        let n = &self.news;
        let mut blocks = match self.quote.as_str() {
            "" => vec![Block::Text(n.text.clone())],
            quote => vec![Block::Text(self.lead.into()), Block::Quote(quote.into())],
        };
        blocks.push(Block::Button(self.button.into(), n.target.clone()));
        if !self.not_you.is_empty() {
            blocks.push(Block::Warn(NOT_YOU.into(), self.not_you.into()));
        }
        let choose = n.kind.mails().len() > 1;
        let guards = "This mail always comes, because it guards your account.";
        Paper {
            subject: n.title.clone(),
            blocks,
            foot: if choose { "" } else { guards }.into(),
            choose,
            ..Paper::default()
        }
    }
}

impl News {
    /// Puts it all together: the list, and the mails if there is a server for them. `origin`
    /// is the public address of KataLab, or empty. The accounts come afterwards, with
    /// [`News::meet`].
    pub fn new(
        db: &PgPool,
        smtp: smtp::Settings,
        origin: &str,
        now: Clock,
        new_id: Ids,
    ) -> Result<News> {
        let house = mail::house(origin)?;
        let settings = mail::Settings {
            configured: !smtp.host.is_empty(),
            host: smtp.host.clone(),
            from: smtp.from.clone(),
        };
        let mailer: Option<Arc<dyn mail::Mailer>> = match settings.configured {
            true => Some(Arc::new(smtp::Sender::new(smtp)?)),
            false => None,
        };
        let mails = mail::Service {
            store: Arc::new(mail::pg::Store(db.clone())),
            mailer,
            settings,
            test: test_mail(&house).letter(&house, ""),
            now: now.clone(),
            new_id: new_id.clone(),
        };
        let notifications = notification::Service {
            store: Arc::new(notification::pg::Store(db.clone())),
            now,
            new_id,
        };
        Ok(News::over(Arc::new(notifications), Arc::new(mails), house))
    }

    /// The same of its parts, for tests.
    pub fn over(
        notifications: Arc<notification::Service>,
        mails: Arc<mail::Service>,
        house: House,
    ) -> News {
        News(Arc::new(Desk {
            accounts: OnceLock::new(),
            notifications,
            mails,
            house,
            wake: Notify::new(),
        }))
    }

    /// Says who the people are. Before that nobody can be told anything.
    pub fn meet(&self, accounts: Arc<account::Service>) {
        // Whoever came first stays.
        let _ = self.0.accounts.set(accounts);
    }

    /// Sends what somebody waits for; none without a mail server.
    pub fn letters(&self) -> Option<Letters> {
        self.0.mails.mailer.is_some().then(|| Letters {
            mails: self.0.mails.clone(),
            house: self.0.house.clone(),
        })
    }

    /// Those of MailService and NotificationService.
    pub fn handlers(&self) -> (mail::rpc::Handler, notification::rpc::Handler) {
        let mails = mail::rpc::Handler {
            service: self.0.mails.clone(),
        };
        let notifications = notification::rpc::Handler {
            service: self.0.notifications.clone(),
            offer: self.offer(),
        };
        (mails, notifications)
    }

    /// Answers what idp asks about the choices of somebody.
    pub fn at_idp(&self) -> notification::idp::Settings {
        let news = self.clone();
        notification::idp::Settings {
            service: self.0.notifications.clone(),
            offer: self.offer(),
            who: Arc::new(move |sub| {
                let news = news.clone();
                Box::pin(async move { news.accounts()?.asked_for(&sub).await })
            }),
            page: self.0.house.choose.clone(),
        }
    }

    /// For `report`: tells a member of an answer. The same one can come twice: `cursor` names
    /// it. An account that is gone is no error.
    pub async fn answered(
        &self,
        account: Uuid,
        cursor: i64,
        number: i64,
        text: &str,
    ) -> Result<()> {
        let w = Words {
            lead: "There is an answer to what you reported. If something is still wrong, report \
                   it again and name the number.",
            quote: text.to_owned(),
            button: "See it in KataLab",
            ..Words::new(
                Kind::Answers,
                format!("Your report #{number} was answered"),
                text,
                "/notifications",
            )
        };
        let news = self.clone();
        whole(async move {
            let Some(to) = news.reach(account).await? else {
                return Ok(());
            };
            let event = format!("answer {cursor}");
            news.tell_one(&to, &w.named(event)).await
        })
        .await
    }

    /// For `tutor`: 80 % of what this month has are used. It does not fail: an answer must not
    /// be spoiled by it.
    pub async fn budget_low(&self) {
        let w = Words {
            button: "Open usage and limits",
            ..Words::new(
                Kind::Budget,
                "The tutor has used 80 % of its budget",
                "When the budget of this month is used up, the tutor stops until the 1st. You can \
                 change the budget, or switch the tutor off.",
                "/admin/tutor",
            )
        };
        let news = self.clone();
        if let Err(e) = whole(async move { news.admins(&w).await }).await {
            tracing::error!(error = %e, "not every admin hears of the budget");
        }
    }

    /// What people see when they choose, here and at idp. What is not for admins is for the
    /// one whom it is about.
    pub fn offer(&self) -> Offer {
        let label = |name: &str, text: &str, admins| Label {
            name: name.into(),
            text: text.into(),
            admins,
        };
        Offer {
            kinds: BTreeMap::from([
                (
                    Kind::Answers,
                    label(
                        "Answers",
                        "To problems, ideas and questions that you reported",
                        false,
                    ),
                ),
                (
                    Kind::Budget,
                    label(
                        "Budget of the tutor",
                        "Of what a month has, 80 % are used",
                        true,
                    ),
                ),
                (
                    Kind::People,
                    label("New accounts", "Somebody made one here themselves", true),
                ),
                (
                    Kind::Leaving,
                    label(
                        "Accounts that wait to go",
                        "Many were deleted at the identity service, and the rest needs your yes",
                        true,
                    ),
                ),
            ]),
            always: vec![
                "Your password is changed, or your account gets one".into(),
                "Google or another service opens your account from now on, or does not any more"
                    .into(),
            ],
            without_mail: self.0.mails.mailer.is_none(),
        }
    }

    fn accounts(&self) -> Result<&account::Service> {
        let accounts = self.0.accounts.get().map(Arc::as_ref);
        accounts.ok_or_else(|| fault("the accounts are not there yet"))
    }

    /// None: they are gone.
    async fn reach(&self, id: Uuid) -> Result<Option<Account>> {
        match self.accounts()?.reach(id).await {
            Err(e) if e.is(Refusal::NotFound) => Ok(None),
            found => found.map(Some),
        }
    }

    async fn happened(&self, h: Happened) -> Result<()> {
        let (told, provider) = (h.told, &h.provider);
        let own = async |title: String, text: String, not_you| {
            let to = h.account.as_ref();
            let to = to.ok_or_else(|| fault("nobody is named whose account it is"))?;
            let w = Words {
                button: "Open your account",
                not_you,
                told,
                ..Words::new(Kind::Account, title, text, "/account")
            };
            self.tell_one(to, &w).await
        };
        // It ends every session, also that of who got in.
        let new_password = "Go to the sign-in page and choose \"Forgot password\": a new one \
                            signs out everybody else.";
        match h.what {
            What::PasswordChanged => {
                own(
                    "Your password was changed".into(),
                    "Your account has a new password, and all other browsers are signed out."
                        .into(),
                    new_password,
                )
                .await
            }
            What::PasswordSet => {
                own(
                    "Your account has a password now".into(),
                    "Your account can be opened with a password from now on.".into(),
                    new_password,
                )
                .await
            }
            What::Connected => {
                own(
                    format!("{provider} opens your account"),
                    format!(
                        "An account of {provider} was connected with yours and can sign in to it."
                    ),
                    "Disconnect it on the page of your account, and choose a new password there.",
                )
                .await
            }
            What::Disconnected => {
                own(
                    format!("{provider} was disconnected"),
                    format!("Your account of {provider} does not open this one any more."),
                    new_password,
                )
                .await
            }
            What::Held => {
                let text = format!(
                    "Within a day, more accounts than usual were deleted at {provider}. The \
                     further ones stay here until you have looked at the list and say that they \
                     go."
                );
                let title = "Accounts wait for your yes";
                self.admins(&Words {
                    button: "Look at the accounts",
                    ..Words::new(Kind::Leaving, title, text, "/admin/accounts")
                })
                .await
            }
            What::Opened => {
                // Without a name: this outlives an account that is deleted.
                let text = "They can practise with an account of their own now. The list of \
                            accounts says who.";
                let title = "Somebody made an account";
                self.admins(&Words {
                    button: "Look at the accounts",
                    ..Words::new(Kind::People, title, text, "/admin/accounts")
                })
                .await
            }
        }
    }

    async fn admins(&self, w: &Words) -> Result<()> {
        let mut done = Ok(());
        for to in self.accounts()?.administrators().await? {
            done = both(done, self.tell_one(&to, w).await);
        }
        done
    }

    async fn tell_one(&self, to: &Account, w: &Words) -> Result<()> {
        let (notifications, mails) = (&self.0.notifications, &self.0.mails);
        if w.told || mails.mailer.is_none() {
            return notifications.tell(to.id, &w.news, None).await.map(drop);
        }
        let letter = Posting {
            mails,
            mail: self.mail(to, &w.paper()),
            event: match w.news.event.as_str() {
                "" => String::new(),
                event => format!("{event} {}", to.id),
            },
        };
        let told = notifications.tell(to.id, &w.news, Some(&letter)).await;
        let e = match told {
            Ok(waits) => {
                if waits {
                    self.0.wake.notify_one();
                }
                return Ok(());
            }
            Err(e) => e,
        };
        if !w.news.kind.guards() {
            return Err(e);
        }
        // What guards the account has two ways, so that one of them is left.
        let listed = notifications.tell(to.id, &w.news, None).await.map(drop);
        let sent = self.post(letter.mail, &letter.event).await;
        both(Err(e), both(listed, sent))
    }

    fn mail(&self, to: &Account, p: &Paper) -> Mail {
        Mail {
            to: to.email.clone(),
            account: Some(to.id),
            letter: p.letter(&self.0.house, ""),
        }
    }

    async fn post(&self, m: Mail, event: &str) -> Result<()> {
        let done = self.0.mails.post(m, WORTH_SENDING, event).await;
        self.0.wake.notify_one();
        done
    }

    /// Sends what waits, and in the morning the mails of the day, until it shall `stop`; then
    /// it ends after what is under way, 20 seconds later at most. Each process of the service
    /// does it; which one sends, the database says. Nobody may drop it on the way, or a mail
    /// goes out twice.
    pub async fn work(&self, stop: watch::Receiver<bool>) {
        // Also if nobody is there any more who could say so.
        let stopped = || {
            let mut stop = stop.clone();
            async move { drop(stop.wait_for(|stop| *stop).await) }
        };
        let (mut minute, mut hour) = (every(60), every(3600));
        let mut tidy = true;
        loop {
            let writing = async {
                if tidy {
                    self.tidy().await;
                }
                self.day().await;
            };
            tokio::select! {
                biased;
                () = stopped() => return,
                () = writing => {}
            }
            let (failed, done) = self.0.mails.deliver(self, &|| !*stop.borrow()).await;
            for why in failed {
                tracing::warn!(why, "a mail did not go out");
            }
            trouble("sending mails", done);
            tidy = tokio::select! {
                biased;
                () = stopped() => return,
                () = self.0.wake.notified() => false,
                _ = hour.tick() => true,
                _ = minute.tick() => false,
            };
        }
    }

    async fn tidy(&self) {
        let notifications = self.0.notifications.tidy().await;
        trouble("tidying up", both(notifications, self.0.mails.tidy().await));
    }

    /// Writes the mails of the day that are due.
    async fn day(&self) {
        let due = self.0.notifications.due().await;
        let due = due.unwrap_or_else(|e| {
            trouble("the mails of the day", Err(e));
            Vec::new()
        });
        for m in &due {
            trouble("a mail of the day", self.sum(m).await);
        }
    }

    pub(crate) async fn sum(&self, m: &Summary) -> Result<()> {
        if let Some(paper) = of_the_day(m) {
            let Some(to) = self.reach(m.account).await? else {
                return Ok(()); // and what there was to tell is gone with them
            };
            // Every process writes it, and one of them counts.
            let event = day_event(m.account, m.until)?;
            self.post(self.mail(&to, &paper), &event).await?;
        }
        self.0.notifications.told(m).await
    }
}

impl Words {
    fn named(mut self, event: String) -> Words {
        self.news.event = event;
        self
    }
}

/// The mail that tells somebody something at once.
struct Posting<'a> {
    mails: &'a mail::Service,
    mail: Mail,
    event: String,
}

#[async_trait]
impl notification::Mailing for Posting<'_> {
    async fn post(&self, step: &mut Step, entry: Uuid) -> Result<()> {
        let (mail, event) = (self.mail.clone(), &self.event);
        let posted = self.mails.post_in(step, entry, mail, WORTH_SENDING, event);
        posted.await
    }
}

#[async_trait]
impl mail::People for News {
    async fn is_open(&self, account: Uuid) -> Result<bool> {
        self.accounts()?.is_open(account).await
    }
}

#[async_trait]
impl account::News for News {
    async fn tell(&self, h: Happened) {
        // It happened, whether somebody waits for the answer or not.
        let news = self.clone();
        if let Err(e) = whole(async move { news.happened(h).await }).await {
            tracing::error!(error = %e, "news did not get everywhere");
        }
    }
}

/// Strikes for the first time after so many seconds.
fn every(seconds: u64) -> Interval {
    let pause = Wait::from_secs(seconds);
    let mut every = interval_at(Instant::now() + pause, pause);
    every.set_missed_tick_behavior(MissedTickBehavior::Delay);
    every
}

/// Another version of the service, which runs beside this one for a while, names it the same.
fn day_event(account: Uuid, until: Time) -> Result<String> {
    Ok(format!("day {account} {}", until.format(&Rfc3339)?))
}

/// None: there is nothing to say.
fn of_the_day(m: &Summary) -> Option<Paper> {
    let first = &m.entries.first()?.title;
    let subject = match m.entries.len() - 1 {
        0 => first.clone(),
        more => format!("{first}, and {more} more"),
    };
    let thing = |e: &notification::Entry| Thing {
        title: e.title.clone(),
        text: e.text.clone(),
        at: (Phrases::ENGLISH.at)(e.at),
        to: e.target.clone(),
    };
    Some(Paper {
        subject,
        title: "What happened since yesterday".into(),
        choose: true,
        blocks: vec![
            Block::Things(m.entries.iter().map(thing).collect()),
            Block::Button("Open the list".into(), "/notifications".into()),
        ],
        foot: "You get one mail a day with what can wait.".into(),
        ..Paper::default()
    })
}

fn trouble(what: &str, done: Result<()>) {
    if let Err(e) = done {
        tracing::error!(error = %e, "in the background: {what}");
    }
}

fn test_mail(h: &House) -> Paper {
    Paper {
        subject: format!("Test mail from {}", h.name),
        title: "Mail works".into(),
        blocks: vec![
            Block::Text(
                "Somebody pressed \"Send a test mail\" in the administration. The mail server has \
                 taken this mail, so all others go out as well."
                    .into(),
            ),
            Block::Quiet("There is nothing to do.".into()),
        ],
        ..Paper::default()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use blockify_mail::Letter;

    use super::*;
    use crate::db::testdb;

    /// Takes every mail and notes to whom it went.
    #[derive(Default)]
    struct Server(Mutex<Vec<(String, String)>>);

    #[async_trait]
    impl mail::Mailer for Server {
        async fn send(&self, _: Uuid, m: &Mail) -> Result<()> {
            let (to, subject) = (m.to.clone(), m.letter.subject.clone());
            self.0.lock().unwrap().push((to, subject));
            Ok(())
        }
    }

    struct Running {
        news: News,
        server: Arc<Server>,
        db: PgPool,
    }

    async fn start(db: PgPool) -> Running {
        let server = Arc::new(Server::default());
        let mails = mail::Service {
            store: Arc::new(mail::pg::Store(db.clone())),
            mailer: Some(server.clone()),
            settings: mail::Settings::default(),
            test: Letter::default(),
            now: Arc::new(crate::now),
            new_id: Arc::new(Uuid::now_v7),
        };
        let notifications = notification::Service {
            store: Arc::new(notification::pg::Store(db.clone())),
            now: Arc::new(crate::now),
            new_id: Arc::new(Uuid::now_v7),
        };
        let house = mail::house("https://katalab.example.org").unwrap();
        let news = News::over(Arc::new(notifications), Arc::new(mails), house);
        news.meet(Arc::new(crate::accounts(&db).await.unwrap()));
        Running { news, server, db }
    }

    impl Running {
        async fn person(&self, name: &str) -> Account {
            let accounts = self.news.accounts().unwrap();
            let email = format!("{name}@example.test");
            accounts.create(&email, name, false, "").await.unwrap().0
        }

        async fn run(&self, sql: &'static str, account: Uuid) {
            let sql = sqlx::query(sql).bind(account);
            sql.execute(&self.db).await.unwrap();
        }

        async fn alter(&self, sql: &'static str) {
            sqlx::raw_sql(sql).execute(&self.db).await.unwrap();
        }

        async fn count(&self, sql: &'static str) -> i64 {
            sqlx::query_scalar(sql).fetch_one(&self.db).await.unwrap()
        }

        async fn deliver(&self) {
            let (failed, done) = self.news.0.mails.deliver(&self.news, &|| true).await;
            done.unwrap();
            assert!(failed.is_empty(), "{failed:?}");
        }
    }

    fn words(title: &str) -> Words {
        Words::new(Kind::Answers, title, "Words", "/notifications")
    }

    const ENTRIES: &str = "SELECT count(*) FROM notifications";
    const WAITING: &str = "SELECT count(*) FROM mails WHERE done_at IS NULL";

    /// A process that ends between the two leaves none of them, so that whoever tells it once
    /// more tells all of it.
    #[tokio::test]
    async fn the_entry_and_its_mail_are_one_step() {
        testdb::with(async |db| {
            let r = start(db).await;
            let ada = r.person("ada").await;
            let mut busy = r.db.begin().await.unwrap();
            let lock = sqlx::query("LOCK TABLE mails IN ACCESS EXCLUSIVE MODE");
            lock.execute(&mut *busy).await.unwrap();
            let w = words("an answer").named("answer 1".into());
            let waits = tokio::time::timeout(Wait::from_millis(500), r.news.tell_one(&ada, &w));
            assert!(waits.await.is_err(), "it does not wait for the mails");
            busy.rollback().await.unwrap();
            assert_eq!((r.count(ENTRIES).await, r.count(WAITING).await), (0, 0));
            for _ in 0..2 {
                r.news.tell_one(&ada, &w).await.unwrap();
                assert_eq!((r.count(ENTRIES).await, r.count(WAITING).await), (1, 1));
            }
        })
        .await;
    }

    /// If one of the two ways is closed, what guards the account takes the other one.
    #[tokio::test]
    async fn what_guards_the_account_has_two_ways() {
        testdb::with(async |db| {
            let r = start(db).await;
            let ada = r.person("ada").await;
            let w = Words::new(Kind::Account, "a new password", "Words", "/account");
            r.alter("ALTER TABLE mails RENAME TO away").await;
            assert!(r.news.tell_one(&ada, &w).await.is_err());
            r.alter("ALTER TABLE away RENAME TO mails").await;
            assert_eq!((r.count(ENTRIES).await, r.count(WAITING).await), (1, 0));
            r.alter("ALTER TABLE notifications RENAME TO away").await;
            assert!(r.news.tell_one(&ada, &w).await.is_err());
            assert_eq!(r.count(WAITING).await, 1);
        })
        .await;
    }

    /// Whoever is shut out before the mail goes does not get it, also not later.
    #[tokio::test]
    async fn no_mail_for_who_is_shut_out() {
        testdb::with(async |db| {
            let r = start(db).await;
            let (ada, bob, eve) = (
                r.person("ada").await,
                r.person("bob").await,
                r.person("eve").await,
            );
            for to in [&ada, &bob, &eve] {
                r.news.tell_one(to, &words("news")).await.unwrap();
            }
            r.run("UPDATE accounts SET held_at = now() WHERE id = $1", ada.id)
                .await;
            r.run("UPDATE accounts SET ends_at = now() WHERE id = $1", bob.id)
                .await;
            r.deliver().await;
            r.run("UPDATE accounts SET held_at = NULL WHERE id = $1", ada.id)
                .await;
            r.deliver().await;
            let sent = r.server.0.lock().unwrap().clone();
            assert_eq!(sent, [("eve@example.test".into(), "news".into())]);
            assert_eq!(r.count(WAITING).await, 0);
        })
        .await;
    }
}
