# Notifications

What people are told: in a list behind the bell, and by mail. Each of them chooses which
way something takes (Account → Notifications). Spec:
[specs/016-notifications](../specs/016-notifications/spec.md). How a mail is made and sent once:
[mail](mail.md).

## The kinds

| Kind | Here | By mail | Without a choice |
|---|---|---|---|
| `account`: the password was changed or set, Google or idp opens the account or does not any more | always | **always, at once** | |
| `answers`: the operator answered a [report](reports.md) of theirs | can be left out | at once, once a day, never | at once |
| `budget`, to admins: 80 % of the [tutor's](tutor.md) month are used | can be left out | at once, once a day | at once |
| `people`, to admins: somebody made an account | can be left out | at once, once a day, never | never |
| `leaving`, to admins: more accounts than usual were [deleted at idp](architecture.md#gone-at-idp), and the rest waits for a yes | can be left out | at once, once a day | at once |

**Nobody can switch off what guards the account**, neither on the page nor by a call:
whoever got into it would do that first. A test tries every way.

- *Only what is urgent* goes for whoever chose nothing: the last column. *Everything by
  mail* sends all at once. Changing one row leads to *My own choice*.
- **The mail of the day** goes out after 6:00 UTC with what waits for it, one for each
  person. What somebody has read meanwhile is left out; if nothing is left, none comes.
- **Thirty mails a day** tell one person something at once; the mail of the day tells the rest.
  What guards the account is counted by itself, so that other news cannot hold it up, and
  the mail of the day does not count.
- The list goes back 90 days. The number at the bell counts what is new.
- An account that idp keeps is told of its password by idp, not twice.
- **Google that was connected** has a mail of its own, with a link that undoes it. It goes
  out before anything is connected, so the news of it stands at the bell only.
- **Of a new account no name is told**: the list outlives an account that is deleted, and
  the privacy notice promises that nothing of it stays.
- Guests have no bell. The number is one of the calls for members.
- `offer` in `news` says which kinds only admins hear of; others do not see the choice.

## How it works

```mermaid
flowchart LR
    M[a module<br/>account, report, tutor] -- its own port:<br/>what happened --> W[news<br/>the words]
    W -- which way? --> N[notification<br/>kinds, choices, list]
    N -- at once,<br/>in the same step --> O[(mails)]
    N -- once a day --> W
    N --> B[bell and page]
```

| In `backend/crates/server/src/` | Does |
|---|---|
| `notification/ways.rs` | the kinds, how each may come, and what somebody chose |
| `notification/offer.rs`, `notification/idp.rs` | what the choice looks like, here and [at idp](#chosen-at-idp) |
| `notification/mod.rs` | the list, how many mails a day are enough, and what the mail of the day has to tell. It knows no address and no words of a mail |
| `news.rs` | takes what a module says, finds the words, asks for the way and does it; sends in the background |
| `mail/outbox.rs` | whose turn it is, tries, what is too old. How a mail looks is [a building block](mail.md#how-a-mail-looks) |

- **What happened stays so, told or not.** News never fail the call that they are about; a
  problem stands in the log. An answer to a report is different: if it cannot be written
  down, it comes again 20 seconds later, and its event keeps it from arriving twice.
- **An entry and its mail are one step**: a transaction writes both, and the mail has the id of
  its entry (`notification::Mailing`). If a process dies, both are there or none, and whoever
  tells it once more tells all of it. By these ids the mails of a day are counted.
- **What guards the account has two ways.** If this step fails, each of the two is tried
  by itself: without the list the mail goes out all the same, and the other way round.
- **An open page asks for the number once a minute**, and not while nobody looks at it. If
  the session has ended meanwhile, this question sends nobody to the login page: somebody
  may be filling in a form.

## Chosen at idp

Whoever has an account that is connected with idp can choose there as well, on one page for
all their programs. KataLab keeps a channel to idp open (idp-kit, `channel`), and idp asks over
it when somebody opens that page.

- **Nothing is kept at idp.** Both pages show and change the same choices, by the same rules:
  what guards the account cannot be switched off there either.
- They see the kinds that are for them, as on the page here.
- If idp keeps the account, the mails go to the address that idp names for KataLab. Which one
  that is, people choose at idp. Otherwise they go to the address of the account here.
- Without a connection by a line, or with an idp that has no channels yet, there is only the
  page here.

## A new kind

Say a module `backup` wants to tell the admins that one is late.

1. **The module says what happened**, through a port of its own, in its own words. It knows
   nothing of kinds, mails or addresses:
   ```rust
   // core/src/backup/ports.rs
   #[async_trait]
   pub trait News: Send + Sync {
       async fn late(&self, since: Time) -> Result<()>;
   }
   ```
2. **The kind** in `notification/ways.rs`: its name, when its mail may come, what goes without
   a choice. Leave out *never* if somebody has to hear of it, and allow only *at once* for
   what guards an account.
3. **The words** in `news.rs`: a title that says it all, one sentence, the page that it is
   about, and what the button to it says. If several processes notice it, give it an
   **event**, a name that is the same for all of them and new the next time (`backup late
   2026-12-28`).
4. **For the choice** a name and a sentence in `offer`, there as well, and whether it is for
   admins only. An icon in `webui/src/lib/notifications/kinds.ts`.

**Another way**, such as push to a phone, is a field of its own in `Way`, a column on the
page, and a sender beside the outbox. It is not built.

## Deleting it

To send no mails, leave out `KATALAB_SMTP_HOST`. To have none of it, delete this together
with the mail:

- In `backend/crates/server/src/`: `notification/`, `mail/`, `news.rs`, `letters.rs`, and
  their `mod` lines.
- In `lib.rs` there: the two services, the background work (`work`), the channel to idp and
  everything called `mails` or `news`; in `main.rs` the lines around `work`.
- In `backend/crates/core/src/`: `account/news.rs` and the calls of `tell` and `announce`,
  `News` in `report` and `tutor`. Without letters nobody can register by mail either.
- The fields for `KATALAB_SMTP_*` and `KATALAB_MAIL_FROM` in `server/src/config.rs`;
  `blockify-mail` and `lettre` in both `Cargo.toml`.
- `mail.proto` and `notification.proto`, the colours at the end of `scripts/gen.mjs` with
  `scripts/mail-colours.mjs`, then `npm run gen`.
- In `webui/`: `src/lib/notifications/`, `src/lib/mail/`, `src/routes/notifications/`,
  `src/routes/account/notifications/`, the two clients in `src/lib/api.ts`, `Bell` in the
  layout, the card on the account page, `MailTest` on `/admin`, the test of the mails'
  colours in `colours.test.ts`.
- A migration that drops the four tables, this file, `mail.md` and its rows in
  `configuration.md`.
