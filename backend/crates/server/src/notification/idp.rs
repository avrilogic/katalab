//! Lets people choose at idp what they are told, on one page for all their programs. It
//! translates between idp-kit and the core and decides nothing.

use std::sync::Arc;

use idp_kit::channel::{self, No, Notifications, Person};
use katalab_core::kernel::{Actor, Doing, Error, Kind as Refusal, Result};

use super::{Kind, Mail, Offer, Preset, Service, Ways};

/// Answers what idp asks over the channel.
pub struct Settings {
    pub service: Arc<Service>,
    pub offer: Offer,
    /// Finds somebody by their id at idp; `NotFound`: they have no account here.
    pub who: Arc<dyn Fn(String) -> Doing<Result<Actor>> + Send + Sync>,
    /// Where they choose here, as a path.
    pub page: String,
}

/// The words of the kit are those of the core.
fn to_mail(m: Mail) -> channel::Mail {
    match m {
        Mail::AtOnce => channel::Mail::AtOnce,
        Mail::Daily => channel::Mail::Daily,
        Mail::Never => channel::Mail::Never,
    }
}

fn to_preset(p: Preset) -> channel::Preset {
    match p {
        Preset::Quiet => channel::Preset::Quiet,
        Preset::All => channel::Preset::All,
        Preset::Own => channel::Preset::Own,
    }
}

impl Settings {
    async fn who(&self, who: &Person) -> Result<Actor, No> {
        let found = (self.who)(who.account.clone()).await;
        found.map_err(|e| match e.kind() {
            Some(Refusal::NotFound) => No::Account,
            _ => No::Now(e.to_string()),
        })
    }

    fn answer(&self, ways: Result<Ways>, actor: &Actor) -> Result<channel::Ways, No> {
        let no = |e: Error| match e.kind() {
            Some(Refusal::Precondition | Refusal::Invalid) => No::Allowed(e.to_string()),
            _ => No::Now(e.to_string()),
        };
        let ways = ways.map_err(no)?;
        let way = |k: Kind| {
            let (way, label) = (ways.way(k), self.offer.kinds.get(&k).cloned());
            let label = label.unwrap_or_default();
            (actor.admin || !label.admins).then(|| channel::Way {
                kind: k.as_str().to_owned(),
                name: label.name,
                text: label.text,
                heading: String::new(),
                listed: way.listed,
                mail: to_mail(way.mail),
                mails: k.mails().iter().map(|m| to_mail(*m)).collect(),
            })
        };
        Ok(channel::Ways {
            preset: to_preset(ways.preset()),
            ways: Kind::free().filter_map(way).collect(),
            always: self.offer.always.clone(),
            without_mail: self.offer.without_mail,
            page: self.page.clone(),
        })
    }
}

impl Notifications for Settings {
    async fn ways(&self, who: &Person) -> Result<channel::Ways, No> {
        let actor = self.who(who).await?;
        self.answer(self.service.ways(&actor).await, &actor)
    }

    async fn choose_preset(
        &self,
        who: &Person,
        preset: channel::Preset,
    ) -> Result<channel::Ways, No> {
        let actor = self.who(who).await?;
        let preset = Preset::ALL.into_iter().find(|p| to_preset(*p) == preset);
        self.answer(self.service.choose_preset(&actor, preset).await, &actor)
    }

    async fn choose(
        &self,
        who: &Person,
        kind: &str,
        listed: bool,
        mail: channel::Mail,
    ) -> Result<channel::Ways, No> {
        let actor = self.who(who).await?;
        let mail = Mail::ALL.into_iter().find(|m| to_mail(*m) == mail);
        let ways = self.service.choose(&actor, kind, listed, mail).await;
        self.answer(ways, &actor)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use katalab_core::kernel::{Time, Uuid, async_trait, fault, refusal};

    use super::super::{AtOnce, Entry, Filter, Label, Store};
    use super::*;

    /// Keeps what one person chose; none: the database is broken.
    struct One(Mutex<Option<Ways>>);

    #[async_trait]
    impl Store for One {
        async fn ways(&self, _: Uuid) -> Result<Ways> {
            let ways = self.0.lock().unwrap().clone();
            ways.ok_or_else(|| fault("no database"))
        }
        async fn save_ways(&self, _: &Actor, w: &Ways) -> Result<()> {
            *self.0.lock().unwrap() = Some(w.clone());
            Ok(())
        }

        async fn entries(&self, _: &Actor, _: &Filter, _: usize) -> Result<Vec<Entry>> {
            unreachable!()
        }
        async fn count_new(&self, _: &Actor) -> Result<i64> {
            unreachable!()
        }
        async fn mark_read(&self, _: &Actor, _: &[Uuid], _: Time) -> Result<()> {
            unreachable!()
        }
        async fn mark_read_until(&self, _: &Actor, _: Uuid, _: Time) -> Result<()> {
            unreachable!()
        }
        async fn tell(&self, _: &Entry, _: Option<AtOnce<'_>>) -> Result<bool> {
            unreachable!()
        }
        async fn for_the_day(&self, _: Time) -> Result<Vec<Entry>> {
            unreachable!()
        }
        async fn told_the_day(&self, _: Uuid, _: Time) -> Result<()> {
            unreachable!()
        }
        async fn forget(&self, _: Time) -> Result<()> {
            unreachable!()
        }
    }

    fn person(account: &str) -> Person {
        Person {
            account: account.into(),
            language: None,
        }
    }

    #[tokio::test]
    async fn settings() {
        let store = Arc::new(One(Mutex::new(Some(Ways::default()))));
        let label = |name: &str, admins| Label {
            name: name.into(),
            admins,
            ..Label::default()
        };
        let s = Settings {
            service: Arc::new(Service {
                store: store.clone(),
                now: Arc::new(|| Time::UNIX_EPOCH),
                new_id: Arc::new(Uuid::now_v7),
            }),
            offer: Offer {
                kinds: BTreeMap::from([
                    (Kind::Answers, label("Answers", false)),
                    (Kind::Budget, label("Budget", true)),
                    (Kind::People, label("People", true)),
                    (Kind::Leaving, label("Leaving", true)),
                ]),
                always: vec!["Your password is changed".into()],
                without_mail: false,
            },
            who: Arc::new(|subject| {
                Box::pin(async move {
                    let admin = subject == "admin";
                    if !admin && subject != "ada" {
                        return Err(refusal(Refusal::NotFound, "there is no such account"));
                    }
                    Ok(Actor {
                        admin,
                        ..Actor::default()
                    })
                })
            }),
            page: "/account/notifications".into(),
        };
        let ada = person("ada");

        // Only what she can hear of, and only what leaves a choice.
        let ways = s.ways(&ada).await.unwrap();
        assert_eq!(ways.preset, channel::Preset::Quiet);
        let names: Vec<&str> = ways.ways.iter().map(|w| &*w.name).collect();
        assert_eq!(names, ["Answers"]);
        assert_eq!((ways.always.len(), &ways.page), (1, &s.page));
        let all = s.ways(&person("admin")).await.unwrap().ways;
        assert_eq!(all.len(), 4, "{all:?}");
        assert_eq!((&*all[1].kind, all[1].mails.len()), ("budget", 2));

        let daily = s.choose(&ada, "answers", false, channel::Mail::Daily);
        let daily = daily.await.unwrap();
        assert_eq!(daily.preset, channel::Preset::Own);
        let way = &daily.ways[0];
        assert_eq!((way.listed, way.mail), (false, channel::Mail::Daily));
        let kept = || store.0.lock().unwrap().clone().map(|w| w.preset());
        assert_eq!(kept(), Some(Preset::Own));
        let all = s.choose_preset(&ada, channel::Preset::All).await.unwrap();
        assert_eq!(all.preset, channel::Preset::All);
        assert_eq!(all.ways[0].mail, channel::Mail::AtOnce);

        // The rules are the same as here.
        let no = s.choose(&ada, "account", false, channel::Mail::Never).await;
        assert!(matches!(no, Err(No::Allowed(_))), "{no:?}");
        assert_eq!(kept(), Some(Preset::All));
        assert_eq!(s.ways(&person("eve")).await, Err(No::Account));
        *store.0.lock().unwrap() = None;
        let broken = s.ways(&ada).await;
        assert_eq!(broken, Err(No::Now("no database".into())));
    }
}
