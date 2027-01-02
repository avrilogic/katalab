use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use idp_kit::testing::{CODE, PASSWORD, Switches, TestProvider};
use katalab_core::account::{Account, Departures, Line as _, Link, Moving, Purpose, Session};
use katalab_core::account::{Store, Visit, Way};
use katalab_core::kernel::{Uuid, fault};
use serde_json::json;

use super::*;

const HERE: &str = "https://kata.test";
/// One text in memory.
#[derive(Clone, Default)]
struct Text(Arc<Mutex<Option<String>>>);

impl KeyStore for Text {
    async fn load(&self) -> Result<Option<String>, StoreError> {
        Ok(self.0.lock().unwrap().clone())
    }

    async fn swap(&self, before: Option<&str>, after: &str) -> Result<bool, StoreError> {
        let mut text = self.0.lock().unwrap();
        let same = text.as_deref() == before;
        if same {
            *text = Some(after.to_owned());
        }
        Ok(same)
    }
}

/// A store that knows who is connected, and nothing else.
struct Linked(Vec<Account>);

macro_rules! store {
    ($($name:ident($($arg:ident: $t:ty),*) -> $r:ty;)*) => {
        #[async_trait]
        impl Store for Linked {
            async fn linked_with(&self, issuer: &str) -> Result<Vec<Account>> {
                assert!(issuer.starts_with("http://127.0.0.1:"), "{issuer}");
                Ok(self.0.clone())
            }
            async fn count_kept_here(&self) -> Result<u64> {
                Ok(7)
            }
            $(async fn $name(&self, $($arg: $t),*) -> Result<$r> {
                Err(fault("nobody asks for this here"))
            })*
        }
    };
}

store! {
    insert(_a: &Account) -> ();
    by_email(_email: &str) -> Vec<Account>;
    by_session(_hash: &[u8], _now: Time) -> Visit;
    list() -> Vec<Account>;
    by_id(_id: Uuid) -> Account;
    start_session(_s: &Session) -> ();
    end_session(_hash: &[u8]) -> ();
    set_password(_id: Uuid, _hash: &str, _keep: Option<&[u8]>) -> Vec<String>;
    by_google(_sub: &str) -> Account;
    link_google(_id: Uuid, _sub: &str) -> ();
    unlink_google(_id: Uuid) -> Vec<String>;
    by_idp(_who: &Subject) -> Account;
    link_idp(_id: Uuid, _who: &Subject, _s: Option<&Session>) -> ();
    unlink_idp(_id: Uuid, _keep: &[u8]) -> Vec<String>;
    other_admins(_id: Uuid) -> u64;
    delete(_a: &Account, _gone: Option<Time>) -> Vec<String>;
    forget_ways_of(_who: &Subject) -> ();
    separate(_who: &Subject) -> ();
    hold(_id: Uuid, _now: Time) -> ();
    departures(_since: Time) -> Departures;
    join(_a: &Account, _s: &Session) -> ();
    call_as(_a: &Account) -> ();
    hand_over(_id: Uuid, _who: &Person, _keep: &[u8]) -> Vec<String>;
    take_back(_a: &Account, _hash: &str, _keep: Option<&[u8]>) -> Vec<String>;
    forget_idp() -> ();
    keep_way(_w: &Way, _now: Time) -> ();
    way_by_token(_hash: &[u8], _now: Time) -> Way;
    take_way(_hash: &[u8], _now: Time) -> Way;
    put_link(_l: &Link, _now: Time) -> ();
    take_link(_hash: &[u8], _p: Purpose, _now: Time) -> Link;
    put_guest(_id: Uuid, _hash: &[u8], _now: Time, _before: Time) -> ();
    guest(_hash: &[u8], _now: Time, _before: Time) -> Uuid;
}

fn account(sub: &str, admin: bool) -> Account {
    Account {
        id: Uuid::nil(),
        email: format!("{sub}@example.org"),
        name: sub.into(),
        password_hash: String::new(),
        google_sub: String::new(),
        idp: Subject {
            issuer: String::new(), // another one in each test
            sub: sub.into(),
        },
        kept_by: String::new(),
        admin,
        created_at: Time::UNIX_EPOCH,
        ends_at: None,
        held_at: None,
    }
}

/// Whoever KataLab has heard of that they are gone.
type Left = Arc<Mutex<Vec<Subject>>>;

/// KataLab with `text` as its line; `kept` is what it keeps of the connection.
async fn katalab(text: &str, label: &str, kept: &Text) -> (Arc<Line>, Left) {
    let (left, tries) = (Left::default(), Arc::new(OnceLock::new()));
    let gone: Gone = Arc::new({
        let left = left.clone();
        move |who| {
            let (left, first) = (left.clone(), tries.set(()).is_ok());
            Box::pin(async move {
                if first {
                    return Err(fault("the database is away"));
                }
                left.lock().unwrap().push(who);
                Ok(())
            })
        }
    });
    let settings = Settings {
        text: text.into(),
        public_url: HERE.into(),
        version: "v1.2.3".into(),
        label: label.into(),
    };
    let stores = Stores {
        connection: kept.clone(),
        watch: Text::default(),
    };
    let store = Linked(vec![account("sub-1", true), account("sub-2", false)]);
    let roster = Roster {
        store: Arc::new(store),
    };
    (open(settings, stores, roster, gone).await.unwrap(), left)
}

/// Waits until it is so, a few seconds at most.
async fn until(what: &str, mut so: impl FnMut() -> bool) {
    for _ in 0..500 {
        if so() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("never: {what}");
}

/// idp, which knows whoever is connected here.
async fn provider() -> TestProvider {
    let idp = TestProvider::start().await;
    for sub in ["sub-1", "sub-2"] {
        idp.open_account(sub);
    }
    idp
}

async fn connected(idp: &TestProvider) -> (Arc<Line>, Left) {
    let (line, left) = katalab(&idp.line(), "", &Text::default()).await;
    until("connected", || line.state().state == ConnectionState::Made).await;
    // Before, this idp has nobody to tell of a sign-in.
    until("heard", || line.heard()).await;
    (line, left)
}

fn errand(wish: Wish) -> Errand {
    Errand {
        wish,
        sub: String::new(),
        moving: None,
    }
}

/// Somebody goes there and comes back.
async fn travel(line: &Line, idp: &TestProvider, e: &Errand) -> Result<Person> {
    let (address, trip) = line.begin(e).await?;
    line.finish(&trip, &idp.visit(&address).await).await
}

fn typing(password: &str) -> Typing {
    Typing {
        email: "ada@example.org".into(),
        password: password.into(),
        client: "192.0.2.7".into(),
        address: "192.0.2.7".into(),
        agent: "a browser".into(),
    }
}

fn problem_of<T>(done: Result<T>) -> Option<Problem> {
    done.err().and_then(|e| e.cause::<Problem>().copied())
}

#[test]
fn where_idp_can_send_people_back_to() {
    for (url, good) in [
        ("https://kata.test", true),
        ("http://localhost:8820", true),
        ("http://kata.test", false),
        ("", false),
    ] {
        assert_eq!(usable(url).is_ok(), good, "{url}");
    }
}

#[tokio::test]
async fn signed_in_over_the_line() {
    let idp = provider().await;
    let (line, _) = connected(&idp).await;
    let said = idp.registration().unwrap();
    assert_eq!(said["software_id"], "katalab", "{said}");
    assert_eq!(said["software_version"], "v1.2.3", "{said}");
    assert_eq!(said["redirect_uris"], json!([callback(HERE)]), "{said}");
    let can = json!(["link", "keep", "change_here"]);
    assert!(said.to_string().contains(&can.to_string()), "{said}");

    let issuer = idp.address().to_owned();
    let label = issuer.trim_start_matches("http://").to_owned();
    let there = There {
        issuer: issuer.clone(),
        label,
    };
    assert_eq!(line.there(), Some(there));
    assert_eq!(line.state().name, idp_kit::testing::CLIENT_ID);

    let who = travel(&line, &idp, &errand(Wish::SignIn)).await.unwrap();
    let sid = who.sid.clone();
    assert!(!sid.is_empty());
    let want = Person {
        subject: Subject {
            issuer,
            sub: "sub-1".into(),
        },
        email: "ada@example.org".into(),
        name: "Ada".into(),
        sid: sid.clone(),
        agreed: None,
    };
    assert_eq!(who, want);
    assert!(line.heard());
    assert_eq!(line.session(&sid).await, GOES);
    assert_eq!(line.account("sub-1").await, GOES);
    let shown = ("ada@example.org".to_owned(), "Ada".to_owned());
    assert_eq!(line.shown("sub-1"), Some(shown));
    assert_eq!(line.shown("sub-9"), None);

    idp.end_session(&sid);
    let ended = line.session_ends(&sid).await;
    assert_eq!((ended.is, ended.sensitive), (Is::Over, false));
    idp.close_account("sub-1");
    assert_eq!(line.account_ends("sub-1").await.is, Is::Closed);
}

#[tokio::test]
async fn errands() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter("debug,hyper=off,reqwest=off")
        .with_test_writer()
        .try_init();
    let idp = provider().await;
    let (line, _) = connected(&idp).await;
    let moves = Errand {
        moving: Some(Moving {
            email: "ada@example.org".into(),
            name: "Ada".into(),
            password_hash: "$argon2id$x".into(),
            administrative: true,
        }),
        ..errand(Wish::Move)
    };
    let back = |sub: &str| Errand {
        sub: sub.into(),
        ..errand(Wish::TakeBack)
    };
    for (e, agreed) in [
        (errand(Wish::SignUp), None),
        (errand(Wish::Link), None),
        (moves, Some(Wish::Move)),
        (back("sub-1"), Some(Wish::TakeBack)),
    ] {
        let who = travel(&line, &idp, &e).await.unwrap();
        assert_eq!(who.agreed, agreed, "{:?}", e.wish);
    }
    let other = travel(&line, &idp, &back("sub-2")).await;
    assert_eq!(problem_of(other), Some(Problem::SomebodyElse));

    let (address, trip) = line.begin(&errand(Wish::SignIn)).await.unwrap();
    let broken = format!("{}&error=access_denied", idp.visit(&address).await);
    let broken = broken.replace("code=", "other=");
    let broken = line.finish(&trip, &broken).await;
    assert_eq!(problem_of(broken), Some(Problem::Cancelled));
}

#[tokio::test]
async fn a_password_typed_here() {
    let idp = provider().await;
    let (line, _) = connected(&idp).await;
    let Typed::Who(who) = line.sign_in(&typing(PASSWORD)).await.unwrap() else {
        panic!("they had to go to idp");
    };
    assert_eq!(who.subject.sub, "sub-1");
    assert_eq!(line.session(&who.sid).await, GOES);
    let wrong = line.sign_in(&typing("wrong")).await;
    assert_eq!(problem_of(wrong), Some(Problem::Wrong));
    let nowhere = Typing {
        address: String::new(),
        ..typing(PASSWORD)
    };
    let nowhere = line.sign_in(&nowhere).await;
    assert_eq!(problem_of(nowhere), Some(Problem::Refused));

    let change = |current: &str, next: &str| Change {
        sid: who.sid.clone(),
        current: current.into(),
        next: next.into(),
        address: "192.0.2.7".into(),
    };
    let weak = line.change_password(&change(PASSWORD, "short")).await;
    let weak = weak.unwrap_err();
    assert!(weak.is(Kind::Invalid));
    assert_eq!(weak.to_string(), "please take at least 8 characters");
    let wrong = line.change_password(&change("wrong", "long enough")).await;
    assert_eq!(problem_of(wrong), Some(Problem::Wrong));
    let done = line.change_password(&change(PASSWORD, "long enough")).await;
    assert_eq!(done.unwrap(), None);

    idp.set(Switches {
        redirect_to_web: true,
        ..Switches::default()
    });
    let there = line.change_password(&change("long enough", PASSWORD)).await;
    let want = format!("{}/account", idp.address());
    assert_eq!(there.unwrap(), Some(want));
    let typed = line.sign_in(&typing("long enough")).await.unwrap();
    let Typed::Elsewhere { address, trip } = typed else {
        panic!("they did not have to go to idp");
    };
    let who = line.finish(&trip, &idp.visit(&address).await).await;
    assert_eq!(who.unwrap().subject.sub, "sub-1");
}

#[tokio::test]
async fn without_a_line_and_by_one_that_is_pasted() {
    let idp = provider().await;
    let kept = Text::default();
    let (line, _) = katalab("", "My ID", &kept).await;
    assert_eq!(line.state(), Connection::default());
    assert_eq!((line.there(), line.heard()), (None, false));
    // A connection from the time of a client that was configured by hand.
    assert_eq!(line.account("sub-1").await, GOES);
    let waits = tokio::time::timeout(Duration::from_millis(50), line.account_ends("sub-1"));
    assert!(waits.await.is_err());
    let away = line.begin(&errand(Wish::SignIn)).await;
    assert_eq!(problem_of(away), Some(Problem::Offline));

    for text in ["nonsense", ""] {
        let e = line.connect(text).await.unwrap_err();
        assert!(
            e.is(Kind::Invalid) && e.to_string().starts_with("the line: "),
            "{e}"
        );
    }
    assert!(line.try_again().await.unwrap_err().is(Kind::Invalid));

    // Without a pairing key it asks, and somebody there says no, and then yes.
    idp.set(Switches {
        may_ask: true,
        ..Switches::default()
    });
    let asks = line.connect(idp.address()).await.unwrap();
    assert_eq!(asks.state, ConnectionState::Asking);
    assert_eq!(asks.code, CODE);
    assert!(asks.link.starts_with(idp.address()), "{}", asks.link);
    idp.decline();
    until("declined", || {
        line.state().trouble == Some(Trouble::Declined)
    })
    .await;
    assert_eq!(line.state().state, ConnectionState::Broken);

    let made = line.connect(&idp.line()).await.unwrap();
    assert_eq!(made.state, ConnectionState::Made);
    assert_eq!(line.there().unwrap().label, "My ID");
    drop(line);

    // What is kept is enough after a restart.
    let (line, _) = katalab("", "", &kept).await;
    assert_eq!(line.state().state, ConnectionState::Made);
    until("heard", || line.heard()).await;
    travel(&line, &idp, &errand(Wish::SignIn)).await.unwrap();
}

/// What idp asks for when the two compare, and whoever it has deleted for good.
#[tokio::test]
async fn what_idp_hears_and_says() {
    let idp = provider().await;
    let (line, left) = connected(&idp).await;
    let who = travel(&line, &idp, &errand(Wish::SignIn)).await.unwrap();
    line.changed();
    until("compared", || idp.compared().kept_here == Some(7)).await;
    let compared = idp.compared();
    assert!(compared.accounts.contains(&"sub-2".to_owned()));
    let admins = compared.administrators.unwrap();
    assert_eq!(admins, ["sub-1"]);

    line.forget(&who.sid).await;
    assert_eq!(line.session(&who.sid).await.is, Is::Over);

    // The first time it fails, so KataLab is told once more.
    idp.remove_account("sub-1");
    until("gone", || !left.lock().unwrap().is_empty()).await;
    assert_eq!(*left.lock().unwrap(), [who.subject]);
}
