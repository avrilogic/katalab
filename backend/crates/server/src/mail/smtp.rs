//! Sends mails over SMTP with STARTTLS. The building block (blockify-mail) can do it too, but
//! with `plain` it never encrypts, also if the server could, and sends the password like that.

use std::error::Error as _;
use std::time::Duration;

use blockify_mail::Letter;
use katalab_core::kernel::{Error, Result, Uuid, async_trait, fault};
use lettre::Message;
use lettre::message::header::{
    ContentTransferEncoding, ContentType, Header, HeaderName, HeaderValue,
};
use lettre::message::{Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::{Credentials, Mechanism};
use lettre::transport::smtp::client::{AsyncSmtpConnection, TlsParameters};
use lettre::transport::smtp::extension::ClientId;
use tokio::time::{Instant, timeout_at};

use super::{Mail, Mailer};

/// The mail server.
#[derive(Clone, Default)]
pub struct Settings {
    /// Host with port, such as `mx.example.org:587`. Empty: no mails are sent.
    pub host: String,
    /// Empty: the server asks for no login.
    pub user: String,
    pub password: String,
    /// The sender, such as `KataLab <no-reply@example.org>`.
    pub from: String,
    /// Allows a server without encryption; only for tests.
    pub plain: bool,
}

/// So long all of sending may take.
const PATIENCE: Duration = Duration::from_secs(20);

/// Hands mails over to one server.
pub struct Sender {
    set: Settings,
    from: Mailbox,
    /// The host without its port.
    name: String,
    tls: TlsParameters,
}

impl Sender {
    /// Checks the settings, and asks the server nothing yet.
    pub fn new(set: Settings) -> Result<Sender> {
        let from = set.from.parse();
        let from = from.map_err(|e| fault(format!("sender of mails: {e}")))?;
        let name = name_of(&set.host)
            .map_err(|why| fault(format!("mail server: address {}: {why}", set.host)))?;
        let tls = TlsParameters::new(name.clone())?;
        Ok(Sender {
            set,
            from,
            name,
            tls,
        })
    }

    /// Says the same twice; a mail program shows the last part that it can.
    fn message(&self, to: Mailbox, id: Uuid, letter: &Letter) -> Result<Message> {
        let part = |kind, text: &str| {
            let part = SinglePart::builder().header(kind);
            let part = part.header(ContentTransferEncoding::QuotedPrintable);
            part.body(text.to_owned())
        };
        let parts = MultiPart::alternative()
            .singlepart(part(ContentType::TEXT_PLAIN, &letter.text))
            .singlepart(part(ContentType::TEXT_HTML, &letter.html));
        let message = Message::builder()
            .from(self.from.clone())
            .to(to)
            .subject(&letter.subject)
            // Sent once more after a crash, it is still the same mail.
            .message_id(Some(format!("<{id}@{}>", self.from.email.domain())))
            .header(Automatic)
            .multipart(parts)?;
        Ok(message)
    }

    /// Returns once the server has the message.
    async fn hand_over(&self, message: &Message) -> Result<AsyncSmtpConnection> {
        let us = ClientId::Domain("localhost".into());
        let host = self.set.host.as_str();
        let server = AsyncSmtpConnection::connect_tokio1(host, Some(PATIENCE), &us, None, None);
        let mut server = server.await.map_err(why)?;
        if server.can_starttls() {
            let tls = self.tls.clone();
            server.starttls(tls, &us).await.map_err(why)?;
        } else if !self.set.plain {
            return Err(fault("the mail server offers no encryption"));
        }
        if !self.set.user.is_empty() {
            // Nobody on the way may read the password.
            let here = ["localhost", "127.0.0.1", "::1"].contains(&&*self.name);
            if !server.is_encrypted() && !here {
                return Err(fault("unencrypted connection"));
            }
            let login = Credentials::new(self.set.user.clone(), self.set.password.clone());
            let signed_in = server.auth(&[Mechanism::Plain], &login).await;
            signed_in.map_err(why)?;
        }
        let text = message.formatted();
        let taken = server.send(message.envelope(), &text).await;
        taken.map_err(why)?;
        Ok(server)
    }
}

#[async_trait]
impl Mailer for Sender {
    async fn send(&self, id: Uuid, m: &Mail) -> Result<()> {
        let message = self.message(m.to.parse()?, id, &m.letter)?;
        let late = Instant::now() + PATIENCE;
        let handed = timeout_at(late, self.hand_over(&message)).await;
        let mut server = handed.map_err(|_| fault("the mail server took too long"))??;
        // It has the mail. Whatever goes wrong now is no reason to send it again.
        let _ = timeout_at(late, server.quit()).await;
        Ok(())
    }
}

/// The host of `mx.example.org:587` or `[::1]:25`.
fn name_of(address: &str) -> Result<String, &'static str> {
    let (name, _) = address.rsplit_once(':').ok_or("missing port in address")?;
    match name.strip_prefix('[').and_then(|n| n.strip_suffix(']')) {
        Some(ip) => Ok(ip.to_owned()),
        None if name.contains([':', '[', ']']) => Err("too many colons in address"),
        None => Ok(name.to_owned()),
    }
}

/// In the words of the server, if it has any: an admin needs them, and so does the log.
fn why(e: lettre::transport::smtp::Error) -> Error {
    match (e.status(), e.source()) {
        (Some(code), Some(words)) => fault(format!("{code} {words}")),
        _ => e.into(),
    }
}

/// Tells mail programs that no person wrote it, so nobody's holiday answers it.
#[derive(Clone)]
struct Automatic;

impl Header for Automatic {
    fn name() -> HeaderName {
        HeaderName::new_from_ascii_str("Auto-Submitted")
    }
    fn parse(_: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(Automatic)
    }
    fn display(&self) -> HeaderValue {
        HeaderValue::new(Self::name(), "auto-generated".into())
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;

    use super::*;

    /// A mail server without encryption, for one mail. It answers so when it hears whom that
    /// is for, and returns what it got.
    async fn server(l: TcpListener, answer: &str) -> String {
        let (mut socket, _) = l.accept().await.unwrap();
        let (read, mut write) = socket.split();
        let mut lines = BufReader::new(read).lines();
        let (mut got, mut in_data) = (String::new(), false);
        write.write_all(b"220 mx.example.org\r\n").await.unwrap();
        while let Ok(Some(line)) = lines.next_line().await {
            got += &format!("{line}\n");
            let say = match line.get(..4) {
                _ if in_data && line != "." => continue,
                Some("EHLO") => "250-mx.example.org\r\n250 AUTH PLAIN",
                Some("AUTH") => "235 welcome",
                Some("RCPT") => answer,
                Some("DATA") => "354 go on",
                _ => "250 fine",
            };
            in_data = say.starts_with("354");
            let say = format!("{say}\r\n");
            write.write_all(say.as_bytes()).await.unwrap();
        }
        got
    }

    async fn send(s: Settings, answer: &str) -> (Result<()>, String) {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let s = Sender::new(Settings {
            host: format!("{}:{}", s.host, l.local_addr().unwrap().port()),
            from: "KataLab <no-reply@example.org>".into(),
            ..s
        });
        let (s, server) = (
            s.unwrap(),
            tokio::spawn({
                let answer = answer.to_owned();
                async move { server(l, &answer).await }
            }),
        );
        let m = Mail {
            to: "ada@example.org".into(),
            account: None,
            letter: Letter {
                subject: "Hello".into(),
                text: "Words – and more\n".into(),
                html: "<p class=\"x\">Words</p>\n".into(),
            },
        };
        let sent = s.send(Uuid::nil(), &m).await;
        (sent, server.await.unwrap())
    }

    fn plain(host: &str, user: &str) -> Settings {
        Settings {
            host: host.into(),
            user: user.into(),
            password: "secret".into(),
            plain: true,
            ..Settings::default()
        }
    }

    #[tokio::test]
    async fn a_mail_has_both_and_says_that_nobody_wrote_it() {
        let (sent, got) = send(plain("127.0.0.1", "katalab"), "250 fine").await;
        sent.unwrap();
        for line in [
            "EHLO localhost",
            "MAIL FROM:<no-reply@example.org>",
            "RCPT TO:<ada@example.org>",
            "From: KataLab <no-reply@example.org>",
            "To: ada@example.org",
            "Subject: Hello",
            "Message-ID: <00000000-0000-0000-0000-000000000000@example.org>",
            "Auto-Submitted: auto-generated",
            "MIME-Version: 1.0",
            "Content-Type: text/plain; charset=utf-8",
            "Words =E2=80=93 and more",
            "Content-Type: text/html; charset=utf-8",
            "<p class=3D\"x\">Words</p>",
            "QUIT",
        ] {
            assert!(got.lines().any(|l| l == line), "no {line:?} in\n{got}");
        }
        assert!(got.contains("\nAUTH PLAIN ") && got.contains("\nDate: "));
    }

    #[tokio::test]
    async fn a_no_is_in_the_words_of_the_server() {
        let no = send(plain("127.0.0.1", ""), "554 5.7.1 Relay access denied").await;
        let no = no.0.unwrap_err();
        assert_eq!(no.to_string(), "554 5.7.1 Relay access denied");
        assert!(no.kind().is_none());
    }

    #[tokio::test]
    async fn nothing_goes_out_in_the_clear() {
        let not_plain = Settings {
            plain: false,
            ..plain("127.0.0.1", "katalab")
        };
        let (no, got) = send(not_plain, "250 fine").await;
        let no = no.unwrap_err().to_string();
        assert_eq!(no, "the mail server offers no encryption");
        assert_eq!(got, "EHLO localhost\n");
    }

    #[test]
    fn settings() {
        let set = |host: &str, from: &str| Settings {
            host: host.into(),
            from: from.into(),
            ..Settings::default()
        };
        let from = "KataLab <no-reply@example.org>";
        let wrong = |s| Sender::new(s).err().unwrap().to_string();
        let no = wrong(set("mx.example.org", from));
        let missing = "mail server: address mx.example.org: missing port in address";
        assert_eq!(no, missing);
        assert!(wrong(set("::1:25", from)).ends_with("too many colons in address"));
        let no = wrong(set("mx.example.org:587", "nobody"));
        assert!(no.starts_with("sender of mails: "), "{no}");
        assert_eq!(Sender::new(set("[::1]:25", from)).unwrap().name, "::1");
    }
}
