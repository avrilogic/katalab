# Plan: Notifications

How it works: [docu/notifications.md](../../docu/notifications.md) and
[docu/mail.md](../../docu/mail.md).

## Design

**The modules of the template**, `mail`, `notification` and `platform/paper`, with the
wiring in `server/news.go`. What differs here:

- **Letters.** Links and codes are sent at once and stored nowhere. The account module says
  what a letter is about, the words are in `server/letters.go`.
- **For admins** instead of actions: KataLab has one right only.
- **An answer is taken once it is written down.** Before, a mail that failed held up the
  answers after it for up to a day; now the outbox tries again, and the feed goes on.

## Constitution Check

| Principle | How |
|---|---|
| I, simple | No dependency; one migration with four tables |
| II, core | The kinds and their rules are in `internal/notification`; account, report and tutor have a port of their own and know neither mails nor words |
| III, contract | `mail.proto`, `notification.proto` |
| IV, nothing trusted | The calls are for members; everybody sees their own only; what is filled into HTML is escaped |
| V, tests | Table test of the ways, store tests with two senders, `news_test.go`, every scenario in `tests/api/notifications.test.ts` and `report.test.ts` |
