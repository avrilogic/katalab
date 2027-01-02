//! What somebody waits for, or what opens something: it goes out at once, and nothing of it is
//! written down. Here are the words. Everything else is news.

use std::sync::Arc;

use blockify_mail::{Block, House, Paper};
use katalab_core::account::{self, Says};
use katalab_core::kernel::{Result, async_trait};

use crate::mail::{self, Mail};

pub struct Letters {
    pub mails: Arc<mail::Service>,
    pub house: House,
}

#[async_trait]
impl account::Mailer for Letters {
    async fn send(&self, l: &account::Letter) -> Result<()> {
        let m = Mail {
            to: l.to.clone(),
            account: None,
            letter: paper(l).letter(&self.house, ""),
        };
        self.mails.send_now(&m).await
    }
}

pub(crate) const NOT_YOU: &str = "Was it not you?";
const NOTHING: &str = "Then ignore this mail; nothing happens.";

fn text(words: impl Into<String>) -> Block {
    Block::Text(words.into())
}

fn quiet(words: &str) -> Block {
    Block::Quiet(words.into())
}

fn warn(words: &str) -> Block {
    Block::Warn(NOT_YOU.into(), words.into())
}

pub(crate) fn paper(l: &account::Letter) -> Paper {
    let link = |label: &str| Block::Link(label.into(), l.link.clone());
    let paper = |subject: &str, title: &str, foot: &str, blocks| Paper {
        subject: subject.into(),
        title: title.into(),
        foot: foot.into(),
        blocks,
        ..Paper::default()
    };
    match l.says {
        Says::ConfirmAddress => paper(
            "Your KataLab account",
            "Welcome to KataLab",
            "Somebody registered with this address.",
            vec![
                text("Confirm your address, and your account is ready."),
                link("Confirm my address"),
                quiet("The link works once and for 24 hours."),
                warn(NOTHING),
            ],
        ),
        Says::AccountExists => {
            let password = match l.idp.as_str() {
                "" => "If you have forgotten your password, get a new one there.".to_owned(),
                idp => format!("Its password is that of {idp}."),
            };
            paper(
                "Your KataLab account",
                "You have an account already",
                "Somebody wanted to register with this address.",
                vec![
                    text(format!(
                        "There is already an account with this address. {password}"
                    )),
                    link("Sign in"),
                    warn(NOTHING),
                ],
            )
        }
        Says::ChoosePassword => paper(
            "Your KataLab password",
            "Choose a new password",
            "Somebody asked for a new password.",
            vec![
                text("With this link you choose a new password for KataLab."),
                link("Choose a password"),
                quiet("It works once and for one hour."),
                warn("Then ignore this mail; your password stays as it is."),
            ],
        ),
        Says::PasswordElsewhere => paper(
            "Your KataLab password",
            "Your password is elsewhere",
            "Somebody asked for a new password.",
            vec![
                text(format!(
                    "Your account and its password are kept by {}. Get a new one there.",
                    l.idp
                )),
                link(&format!("Go to {}", l.idp)),
                warn(NOTHING),
            ],
        ),
        Says::NoAccount => paper(
            "Your KataLab password",
            "There is no account",
            "Somebody asked for a new password.",
            vec![
                text("There is no account with this address. Perhaps you used another one?"),
                link("Open KataLab"),
                warn(NOTHING),
            ],
        ),
        Says::CodeForGoogle => code(
            l,
            "Somebody is signing in to KataLab with a Google account that has this address. Type \
             the code on the page where that began."
                .into(),
            "Then ignore this mail and give the code to nobody; nothing happens.",
        ),
        Says::CodeForIdp => code(
            l,
            format!(
                "Somebody wants to sign in to your KataLab account with {} from now on. Type the \
                 code on the page where that began.",
                l.idp
            ),
            "Then give the code to nobody and choose a new password: somebody is signed in to \
             your account.",
        ),
        Says::GoogleConnected => paper(
            "Google is connected with your KataLab account",
            "Google opens your account",
            "This mail always comes, because it guards your account.",
            vec![
                text(
                    "Somebody signed in with the Google account that has this address. It is \
                     connected with your account now: you can sign in with Google or with your \
                     password.",
                ),
                warn(
                    "Undo it: that disconnects Google and signs out every browser. Your password \
                     and your work stay as they are.",
                ),
                link("Disconnect Google"),
                quiet("The link works once and for 30 days."),
            ],
        ),
    }
}

fn code(l: &account::Letter, words: String, warning: &str) -> Paper {
    Paper {
        subject: "Your code for KataLab".into(),
        code: l.code.clone(),
        foot: "Somebody needs a code to go on.".into(),
        blocks: vec![
            text(words),
            quiet("It works once and for one hour."),
            warn(warning),
        ],
        ..Paper::default()
    }
}
