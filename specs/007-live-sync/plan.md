# Plan: Devices in step

## Streaming or polling

A Connect server stream, the same kind as `RunService.CheckSolution`: one long
HTTP response, as with SSE, but with the protobuf types, the session cookie
and the interceptor that all other calls use. Polling would ask every few
seconds for nothing most of the time and still lag behind.

```mermaid
sequenceDiagram
    participant A as Laptop
    participant S as katalab
    participant H as live.Hub
    participant B as Desktop
    B->>S: Watch
    S->>H: watcher of the account
    S-->>B: ready
    Note over B: reads again what it shows
    A->>S: SaveWork(source, 3)
    S->>H: Publish(account, work 4)
    S-->>A: version 4
    H-->>S: work 4
    S-->>B: work 4
    Note over B: nothing typed here: takes it over<br/>typed here: asks which one
    loop every 25 s
        S-->>B: heartbeat
    end
```

## Where things are

| Part | Does |
|---|---|
| `proto/katalab/v1/live.proto` | the contract; `oneof event`, so that more kinds can come |
| `backend/internal/live` | core: the hub, watchers per account, limits. Keeps nothing |
| `backend/internal/live/rpc` | the stream: `ready`, events, heartbeat, lifetime |
| `backend/internal/course` | port `Announcer`, called after a save of a member |
| `backend/internal/server` | `announcer` turns a course work into a live event; the hub closes when the service stops |
| `webui/src/lib/live.svelte.ts` | the stream of the page: reconnect, watchdog, hidden tabs |
| `webui/src/lib/learn` | `Learn.changed`, `Learn.resync`, `Draft.receive` |

## One process

The hub lives in memory, as there is one katalab process. With several,
`Publish` would go through PostgreSQL `LISTEN/NOTIFY`, behind the same port.

## Own saves

The page hears of its own save too. While a save is on its way, news is kept
and looked at after its answer: a version that is not newer than the own one
is nothing new. No device id is needed.
