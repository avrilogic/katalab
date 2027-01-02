//! The connection with idp that an admin makes with one line (docu/architecture.md,
//! "Connected by one line").

use super::*;
use crate::kernel::{Actor, Kind, Result, refusal};

impl Service {
    /// Says how KataLab is connected with idp.
    pub fn connection(&self, actor: &Actor) -> Result<(LineFrom, Connection)> {
        // Also while idp is silent: that is when somebody looks.
        let heard = Actor {
            silent: String::new(),
            ..actor.clone()
        };
        heard.manages()?;
        let state = self.line.as_ref().map(|line| line.state());
        Ok((self.line_from, state.unwrap_or_default()))
    }

    /// Connects by a line that somebody pasted, also anew. It asks for the password again:
    /// whoever names idp decides who people are here. It returns how the first try ended.
    pub async fn connect(
        &self,
        c: &Caller,
        password: &str,
        line: &str,
        client: &str,
    ) -> Result<Connection> {
        c.actor().manages()?;
        let there = match (self.line_from, &self.line) {
            (LineFrom::Environment | LineFrom::Settings, _) => {
                return Err(refusal(
                    Kind::Precondition,
                    "the configuration says which idp it is; change it there",
                ));
            }
            (LineFrom::Page, Some(there)) => there,
            _ => {
                return Err(refusal(
                    Kind::Precondition,
                    "KataLab needs an https address and a secret key of its own first",
                ));
            }
        };
        self.ask_again(c, password, client).await?;
        there.connect(line).await
    }

    /// Tries the line of the configuration once more. After a no KataLab does not ask by
    /// itself, and nobody can paste a line here. It needs no password: which idp it is stays
    /// as it was.
    pub async fn try_line_again(&self, actor: &Actor) -> Result<Connection> {
        actor.manages()?;
        match &self.line {
            Some(line) if self.line_from == LineFrom::Environment => line.try_again().await,
            _ => Err(refusal(Kind::Precondition, "the configuration has no line")),
        }
    }
}
