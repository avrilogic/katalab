use std::collections::BTreeMap;

use super::Kind;

/// What somebody sees who chooses, on the page of KataLab and at idp. `news` has the words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offer {
    /// All that leave a choice ([`Kind::free`]).
    pub kinds: BTreeMap<Kind, Label>,
    /// What comes in any case.
    pub always: Vec<String>,
    /// No mail server is set, and people see it.
    pub without_mail: bool,
}

/// What a kind is called, and whom it is for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Label {
    pub name: String,
    pub text: String,
    /// Only they hear of it.
    pub admins: bool,
}
