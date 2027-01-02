# Reporting problems

People report bugs, ideas and questions from any page. The backend passes
them on to postgate, the operator's inbox for all tools, and keeps nothing.
Spec: [specs/012-bug-reports](../specs/012-bug-reports/spec.md).

```mermaid
sequenceDiagram
    participant B as Browser
    participant K as katalab
    participant P as postgate
    participant M as Member
    B->>K: ReportService.SubmitReport
    Note over K: rules, limits
    K->>P: SubmitReport (key of the tool)
    P-->>K: number
    K-->>B: #12
    loop every 20 seconds
        K->>P: PullUpdates after the last one read
        P-->>K: answer, id of the account
        K->>M: bell, and mail
    end
```

## Switching it on

Both, or the entry does not appear and the call is refused:

| Variable | Value |
|---|---|
| `KATALAB_POSTGATE_URL` | where the backend reaches postgate, e.g. `http://postgate:8790` |
| `KATALAB_POSTGATE_KEY` | the key of the tool in postgate (`pgk_…`) |

On `public` both are in the configuration `katalab` of edgegate; the tool in
postgate is called KataLab, its key is `claude-secrets/katalab-postgate-key`.

## What postgate gets

| | Guest | Member |
|---|---|---|
| Kind, title, text | yes | yes |
| Screenshot | if added | if added |
| Page, exercise, last result, browser | if the box is ticked | if the box is ticked |
| Who | the contact, if given | the id of the account, no name, no address |
| Answer | by hand, over the contact | at the bell and by mail, by itself |

A screenshot is made a JPEG of at most 600 KiB in the browser
(`webui/src/lib/report/image.ts`). So a report fits into the limit of 1 MiB
that every call has, and data hidden in a photo, like its place, stays behind.

## Deleting

The privacy notice promises: at the latest one year after a report is settled,
or when the person asks. postgate deletes closed reports by itself after
`POSTGATE_RETENTION_DAYS` (180 on `public`); keep that below 365. A report that
nobody closes stays, and wishes are done by hand.
Deleting an account leaves its reports in postgate.

## Limits

Constants in `backend/crates/core/src/report`: 10 reports an hour for a member, 3 for
a guest by network address, 30 for all guests together. postgate has a limit
per day of its own.

## Answers

`report_feed` holds how far the feed of postgate has been read. An answer is a
[notification](notifications.md) of the kind `answers`: it stands at the bell and comes by
mail, as the member has chosen. One that cannot be written down comes again 20 seconds
later, and the answers after it wait. Changes of the state without a text tell nobody.
