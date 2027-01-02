//! Who should hear of something, and where to reach them.

use super::rules::found;
use super::*;
use crate::kernel::{Result, Uuid};

impl Service {
    /// Tells it of an account. `provider` is what people call the one that is
    /// (dis)connected.
    pub(super) async fn tell(&self, what: What, a: &Account, provider: &str) {
        self.announce(Happened {
            what,
            account: Some(a.clone()),
            provider: provider.into(),
            told: false,
        })
        .await;
    }

    pub(super) async fn announce(&self, h: Happened) {
        if let Some(news) = &self.news {
            news.tell(h).await;
        }
    }

    /// Finds an account by its id, to send its owner something: one that idp keeps has the
    /// address from there.
    pub async fn reach(&self, id: Uuid) -> Result<Account> {
        Ok(self.as_there(self.store.by_id(id).await?))
    }

    /// Whether an account is open to its owner, and news about it are for them: it is there,
    /// has not ended and does not wait to be deleted, and idp has not closed it.
    pub async fn is_open(&self, id: Uuid) -> Result<bool> {
        let Some(a) = found(self.store.by_id(id).await)? else {
            return Ok(false);
        };
        if a.ended((self.now)()) || a.held_at.is_some() {
            return Ok(false);
        }
        Ok(self.stands("", &self.at_idp(&a)).await.is != Is::Closed)
    }

    /// All admins whose account goes on; one whose owner is gone at idp does not.
    pub async fn administrators(&self) -> Result<Vec<Account>> {
        let all = self.store.list().await?;
        let now = (self.now)();
        Ok(all
            .into_iter()
            .filter(|a| a.admin && !a.ended(now) && a.held_at.is_none())
            .map(|a| self.as_there(a))
            .collect())
    }
}
