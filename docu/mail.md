# Mail

Mails go out over SMTP with STARTTLS, each as text and as HTML. News wait in the
database until the mail server has taken them; [letters](#letters) go out at once. What is told to whom, and what people can
choose: [notifications](notifications.md).

## Turning it on

| Variable | |
|---|---|
| `KATALAB_SMTP_HOST` | server with port, e.g. `mx.example.org:587`; empty: nothing is sent, and nothing waits |
| `KATALAB_SMTP_USER`, `KATALAB_SMTP_PASSWORD` | the mailbox's login |
| `KATALAB_MAIL_FROM` | the sender, e.g. `KataLab <no-reply@example.org>`; required with a server |
| `KATALAB_SMTP_PLAIN` | `true` allows a server without encryption; development only |
| `KATALAB_PUBLIC_URL` | where the links in mails lead; without it a mail has none |

Without `KATALAB_SMTP_PLAIN` the server must offer STARTTLS. The page
*Admin* shows the settings and sends a test mail, which also shows how a mail looks.

In development `docker compose up -d mail` starts Mailpit: point the service
at `localhost:1025` with `KATALAB_SMTP_PLAIN=true` and read the mails on
http://localhost:8025. The API tests do the same (`webui/tests/api/mail.test.ts`).

## How a mail looks

A mail is described once, as a `Paper`, and written twice: as text and as HTML. So both
say the same, and a mail program shows the one it can.

| Part of a `Paper` | For |
|---|---|
| title and the line below, or a code | what stands on the coloured band; a code is as large as it gets |
| `Text`, `Quiet` | a paragraph, and one in a softer colour |
| `Facts` | names with their values |
| `Quote` | what somebody wrote, with its lines |
| `Things` | several things in one mail, each with a link to its page if it has one |
| `Button`, `Link` | leads to a page (`/account`); with `Link` the address can be read and copied as well |
| `Warn` | what to do if something is wrong |

What stands where, and how it looks, is a building block of ours, the crate `blockify-mail`
([versions](versions.md#looks-odd)). Of this project are the colours
(`backend/crates/server/src/mail/colours.json`) and the name.

- **The colours are those of the web app**, light and dark. Mail programs know
  neither variables nor `oklch()`, so `npm run gen` works out plain ones
  (`scripts/mail-colours.mjs`) and writes them to `colours.json`. After a change of
  `colours.css` run it once; a test looks at the contrast.
- **Nothing is loaded:** no picture, no font, no style sheet. A mail does not tell who
  opened it either.
- **Whatever is filled in is escaped**, and there is no part that takes HTML.
- **For mail programs, not for browsers:** tables, every colour at its element, a width of
  560 pixels that shrinks. Outlook shows square corners, and a program that throws
  `<style>` away shows the light colours; nothing else is missing then.
- **The name in the mails** is the one of the `House` in `backend/crates/server/src/mail/mod.rs`.

## One event, one mail

Several processes can stand at one database: while a new version takes over, or because
one is not enough. Nothing has to be set for that.

```mermaid
flowchart LR
    A[process A] & B[process B] -- write down --> O[(mails)]
    O -- one at a time --> T{whose turn?}
    T -- A --> M[mail server]
    T -. B looks again<br/>in a minute .-> O
```

- **One sends.** Whoever has something to send takes the turn in the table `mail_turn`:
  its name and a minute, by the clock of the database, since the clocks of two machines
  differ. Each mail begins the minute anew. The others leave it alone, and the one whose
  turn it is looks once more after each mail, so it sends theirs as well. If it dies, the
  turn runs out, and another one goes on.
- **An event has a name**, if several processes can notice it: `certificate
  shop.example.org 2026-12-28`. A name can be there only once. After sending, the letter
  is deleted. That there was one, and the name, stays for 30 days.
- **It goes with the account.** A mail knows whose it is (`Mail::account`): if the
  account is deleted, however that happens, it is not sent any more, and the name of its
  event goes, too.
- **Only to open accounts.** Hours can go by between writing a mail and sending it. So the
  outbox asks once more right before (`mail::People`): an account that has ended, waits to
  be deleted or is closed at idp gets none, also not later.
- **If the mail server is away**, the same mail is tried again after 1, 2, 4 … 60 minutes
  until it is worth nothing any more: news after three days. What runs out first is sent
  first. The log names the subject of a mail that failed, never the address.

**What SMTP cannot promise.** It has no "take this once". If a process dies, or the line
is cut, after the mail server took a mail and before that is written down, nobody knows
that it arrived. It is then sent again: twice is better than not at all. Both have the
same `Message-ID`, and some mailboxes show only one of them.

The tests of `backend/crates/server/src/mail/pg.rs` hold this with two senders at one
database.

**News wait as they are**, so whoever reads the database or a backup reads them, until
they are sent. Nothing with a code or a link that opens something may go there.

## Letters

A letter is a mail that somebody waits for, or that opens something: the link of a
registration or a new password, a code, and that Google was connected, with the link that
undoes it. It is no notification: nobody can switch it off, and it stands in no list.

- It goes out **at once and is written down nowhere**, so no code is in the database or a
  backup. The database knows the hash only.
- If the mail server does not take it, the person hears so on the page and tries again.
- The account module says what it is about (`account::Letter`), the words are in
  `backend/crates/server/src/letters.rs`, and `mail::Service::send_now` sends it.

## Sending from a module

A module that has something to tell does not import `mail`. It declares a small port in its
own words, says there what happened, and the wiring finds the words and the way. That is
described in [notifications](notifications.md#a-new-kind).

## Deleting it

Without `KATALAB_SMTP_HOST` nothing is sent: people are told at the bell only, and nobody
can register by mail or get a new password. To delete the code as well, delete it together
with the [notifications](notifications.md#deleting-it).
