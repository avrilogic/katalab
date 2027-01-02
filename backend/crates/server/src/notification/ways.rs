//! What there is to tell, and on which ways it reaches somebody.

use std::collections::BTreeMap;

use katalab_core::kernel::{self, Result, refusal};

/// What news is about. One more needs a line in each function here, its words and whom it is
/// for in `news`, and an icon in the page (webui/src/lib/notifications/kinds.ts).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// It opens in another way from now on, or not any more.
    Account,
    /// The operator wrote back to what somebody reported.
    Answers,
    /// That of the tutor goes to its end.
    Budget,
    /// Somebody made an account.
    People,
    /// Accounts wait to be deleted.
    Leaving,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::Account,
        Kind::Answers,
        Kind::Budget,
        Kind::People,
        Kind::Leaving,
    ];

    /// Its name in the database and in the contract.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Account => "account",
            Kind::Answers => "answers",
            Kind::Budget => "budget",
            Kind::People => "people",
            Kind::Leaving => "leaving",
        }
    }

    pub fn parse(name: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.as_str() == name)
    }

    /// When its mail may come. Whoever got into an account would first switch off what tells
    /// its owner, so what guards the account has no choice.
    pub fn mails(self) -> &'static [Mail] {
        match self {
            Kind::Account => &[Mail::AtOnce],
            Kind::Answers | Kind::People => &Mail::ALL,
            // Somebody has to look after it, or the tutor stops for everybody; and somebody
            // has to say yes, or the accounts stay for ever.
            Kind::Budget | Kind::Leaving => &[Mail::AtOnce, Mail::Daily],
        }
    }

    /// It guards the account: its mail comes at once, whatever somebody chose.
    pub fn guards(self) -> bool {
        self.mails() == [Mail::AtOnce]
    }

    /// When it comes for whoever chose nothing.
    fn quiet(self) -> Mail {
        match self {
            Kind::People => Mail::Never,
            _ => Mail::AtOnce,
        }
    }

    /// Those that leave a choice.
    pub fn free() -> impl Iterator<Item = Kind> {
        Kind::ALL.into_iter().filter(|k| k.mails().len() > 1)
    }

    fn allows(self, m: Mail) -> bool {
        self.mails().len() > 1 && self.mails().contains(&m)
    }
}

/// When a mail comes. Another way, such as to a phone, is a field of its own in [`Way`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mail {
    AtOnce,
    /// With everything else of the day.
    Daily,
    Never,
}

impl Mail {
    pub const ALL: [Mail; 3] = [Mail::AtOnce, Mail::Daily, Mail::Never];

    /// Its name in the database.
    pub fn as_str(self) -> &'static str {
        match self {
            Mail::AtOnce => "at_once",
            Mail::Daily => "daily",
            Mail::Never => "never",
        }
    }

    pub fn parse(name: &str) -> Option<Mail> {
        Mail::ALL.into_iter().find(|m| m.as_str() == name)
    }
}

/// How one kind reaches somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Way {
    /// It is in the list in the app.
    pub listed: bool,
    pub mail: Mail,
}

/// A choice for all kinds at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Preset {
    /// By mail at once only what cannot wait.
    #[default]
    Quiet,
    /// Everything by mail, at once.
    All,
    /// What was chosen for each kind.
    Own,
}

impl Preset {
    pub const ALL: [Preset; 3] = [Preset::Quiet, Preset::All, Preset::Own];

    /// Its name in the database.
    pub fn as_str(self) -> &'static str {
        match self {
            Preset::Quiet => "quiet",
            Preset::All => "all",
            Preset::Own => "own",
        }
    }

    pub fn parse(name: &str) -> Option<Preset> {
        Preset::ALL.into_iter().find(|p| p.as_str() == name)
    }
}

/// What one person chose; the default is for whoever chose nothing. A change makes new ones.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ways {
    preset: Preset,
    /// Counts with the preset `Own`.
    own: BTreeMap<Kind, Way>,
}

impl Ways {
    /// For stores. What a kind does not allow (any more) is left out.
    pub fn restore(preset: Preset, mut own: BTreeMap<Kind, Way>) -> Ways {
        own.retain(|k, w| k.allows(w.mail));
        Ways { preset, own }
    }

    /// What they chose for all.
    pub fn preset(&self) -> Preset {
        self.preset
    }

    /// What they chose for each kind, for stores.
    pub fn own(&self) -> &BTreeMap<Kind, Way> {
        &self.own
    }

    /// How a kind goes now.
    pub fn way(&self, k: Kind) -> Way {
        let listed = |mail| Way { listed: true, mail };
        match self.preset {
            Preset::Quiet => listed(k.quiet()),
            Preset::All => listed(Mail::AtOnce),
            Preset::Own => {
                let own = self.own.get(&k).copied();
                own.unwrap_or_else(|| listed(k.quiet()))
            }
        }
    }

    /// The ways with another preset. `Own` goes on from what is shown. None: one that this
    /// version does not know.
    pub fn with_preset(&self, p: Option<Preset>) -> Result<Ways> {
        match p {
            Some(Preset::Own) => Ok(self.written()),
            Some(preset) => Ok(Ways {
                preset,
                own: self.own.clone(),
            }),
            None => Err(refusal(kernel::Kind::Invalid, "there is no such preset")),
        }
    }

    /// The ways with another one for the kind of this name. No mail: one that this version
    /// does not know.
    pub fn with(&self, kind: &str, listed: bool, mail: Option<Mail>) -> Result<Ways> {
        let found = Kind::parse(kind).zip(mail);
        let Some((k, mail)) = found.filter(|(k, m)| k.allows(*m)) else {
            return Err(refusal(
                kernel::Kind::Precondition,
                "this mail cannot be switched off: it guards the account",
            ));
        };
        let mut next = self.written();
        next.own.insert(k, Way { listed, mail });
        Ok(next)
    }

    /// The same ways, with each kind written down.
    fn written(&self) -> Ways {
        Ways {
            preset: Preset::Own,
            own: Kind::free().map(|k| (k, self.way(k))).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_guards_the_account_has_no_choice() {
        for k in Kind::ALL {
            assert!(k.mails().contains(&k.quiet()), "{k:?}");
            assert_eq!(Kind::parse(k.as_str()), Some(k));
            for p in Preset::ALL {
                for mail in Mail::ALL {
                    let before = Ways::default().with_preset(Some(p)).unwrap();
                    let after = before.with(k.as_str(), false, Some(mail));
                    match k.allows(mail) {
                        true => {
                            let want = Way {
                                listed: false,
                                mail,
                            };
                            assert_eq!(after.unwrap().way(k), want, "{p:?} {k:?}");
                        }
                        false => {
                            let no = after.unwrap_err();
                            assert!(no.is(kernel::Kind::Precondition), "{k:?} {mail:?}: {no}");
                        }
                    }
                }
            }
        }
        assert!(!Kind::Account.allows(Mail::AtOnce));
        for (kind, mail) in [("gone", Some(Mail::Never)), ("answers", None), ("", None)] {
            let no = Ways::default().with(kind, true, mail).unwrap_err();
            assert!(no.is(kernel::Kind::Precondition), "{kind}: {no}");
        }
        // Not even in the database.
        let never = Way {
            listed: false,
            mail: Mail::Never,
        };
        let off = Ways::restore(Preset::Own, BTreeMap::from([(Kind::Account, never)]));
        let always = Way {
            listed: true,
            mail: Mail::AtOnce,
        };
        assert_eq!(off.way(Kind::Account), always);
        assert!(off.own().is_empty());
    }

    #[test]
    fn one_change_goes_on_from_the_preset() {
        let w = Ways::default();
        let at_once = Way {
            listed: true,
            mail: Mail::AtOnce,
        };
        assert_eq!(
            (w.preset(), w.way(Kind::Answers), w.way(Kind::People).mail),
            (Preset::Quiet, at_once, Mail::Never)
        );
        let all = w.with_preset(Some(Preset::All)).unwrap();
        let one = all.with("answers", true, Some(Mail::Never)).unwrap();
        assert_eq!(one.preset(), Preset::Own);
        assert_eq!(one.way(Kind::Answers).mail, Mail::Never);
        assert_eq!(one.way(Kind::People).mail, Mail::AtOnce, "as it was");
        assert_eq!(all.way(Kind::Answers).mail, Mail::AtOnce);
        let no = w.with_preset(None).unwrap_err();
        assert!(no.is(kernel::Kind::Invalid), "{no}");
    }
}
