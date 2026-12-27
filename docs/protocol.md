# Codux Remote Protocol v3.2

This document records the wire semantics implemented by the desktop host,
headless agent host, and mobile/desktop controllers. It is the compatibility
reference for protocol changes.

## Envelope

All business messages use the same JSON envelope:

```json
{
  "type": "terminal.output",
  "deviceId": "device-1",
  "sessionId": "terminal-1",
  "seq": 42,
  "payload": {}
}
```

- `type` is the message kind.
- `deviceId` identifies the controller device when the message is device-scoped.
- `sessionId` identifies a terminal session when applicable.
- `requestId` optionally correlates a request and its reply; hosts echo it.
- `seq` is a transport receive-order guard, not a terminal byte offset.
- `payload` carries the domain-specific fields.

Receivers use a `SequenceGuard` window of 128 sequence numbers to drop duplicate
or old inbound envelopes.

## Capability Discovery

Hosts advertise `host.info.capabilities`. Controllers must tolerate unknown
fields and missing fields. For terminal recovery, v3.2 hosts advertise:

- `terminalBuffer.chunking`, `maxChars`, `chunkChars`, `requestId`, `screenData`,
  `baselineFailed`.
- `terminalOutput.sequence` and `staleOutput`.
- `terminalViewport.ownership`, `state`, `scroll`, `keyframe`.
- `domains.hostMetrics` for pull-based remote host resource metrics.

## Paired machine workspaces

The optional desktop extension keeps the v3.2 envelope. See the
[workspace types](../crates/codux-protocol/src/workspace.rs) and
[desktop types](../crates/codux-protocol/src/desktop.rs). An authenticated
controller binds a workspace to its saved device and host IDs, the nonempty
`host.info.runtimeInstanceId` and the actual controller connection. It fetches
`project.list` before committing a switch. Opening a workspace does not send
`project.select` or start a PTY. A missing identity aborts the switch. An
unadvertised domain is unavailable on that computer. The controller must
never perform the request on its own machine as a fallback.

`capabilities.machineWorkspace` carries `version: 1` and a `domains` array.
Requests for these new domains put `hostId` and `runtimeInstanceId` in the
payload alongside the operation fields. The host verifies both and the
authenticated device. Each call uses a fresh envelope `requestId`, echoed in
the reply. A push cannot resolve a correlated call. Desktop hosts advertise
the UI-backed domains only while their workspace dispatcher is present.

| Domain | Request and reply | Contract |
| --- | --- | --- |
| `projects` | `workspace.project.apply` → `workspace.project.result` | The host applies `add`, `edit`, `remove`, `reorder`, `pushRemote`, `applications`, `open`, `reveal`, `fileOpen` and `fileReveal`. Omitted badges and the host environment survive edits. |
| `wslProjects` | `workspace.wsl.call` → `workspace.wsl.result` | The host resolves `projectId` to its own distribution and passes supported file, Git, worktree, AI and blackboard methods to its stdio agent. Nested paired computers are excluded. |
| `sessionSnapshots` | `ai.stats` → `ai.stats` | Supply `projectId`, `worktreeId` and `snapshotOnly: true` to leave another viewer's watcher intact. Refresh the active scope on `workspace.sessions.changed`. |
| `globalStats` | `workspace.stats.get` → `workspace.stats.snapshot` | The host computes `today`, `sevenDays`, `thirtyDays` or `all` using its date boundaries. An omitted `includeCached` uses the host preference. The reply carries the range, timezone offset, revision, settings and snapshot. |
| `triggers` | `trigger.list` → `trigger.snapshot`, `trigger.apply` → `trigger.result` | The host scheduler owns the definitions, records and terminals. Mutations include `triggerId`, `projectId`, `op`, `expectedRevision` and `operationId`. |
| `taskMemo` | `task.memo.get` → `task.memo.snapshot`, `task.memo.update` → `task.memo.result` | Address a task with `projectId` and `taskId`. Write text with the last observed revision. |
| `workspaceSettings` | `workspace.settings.get` → `workspace.settings.snapshot`, `workspace.settings.patch` → `workspace.settings.result` | Only `statisticsMode` is patchable. Values are `normalized` and `includingCache`. Pairing, update and desktop permissions stay local. |
| `workspaceProfiles` | `workspace.profiles.call` → `workspace.profiles.result` | List, test, save and remove host SSH and database profiles. Replies use public summaries. Stored credentials stay on the host. |
| `dbQuery`, `dbExecute` | `db.query` → `db.query.result`, `db.execute` → `db.execute.result` | A query contains `projectId`, `profileId`, `statement` and `params`. The separate execute operation wraps a query and an operation ID. Only SQLite is implemented here. The host opens queries read-only with query-only mode and a statement authorizer. Execution requires a writable profile and an explicit write request. |
| `operationStatus` | `operation.status` → `operation.state` | Resolve an intent by its original `kind`, `projectId`, `resourceId` and `operationId` on the same authenticated host. |
| `activity`, `favorites` | `workspace.activity.get` → `workspace.activity.snapshot`, `workspace.favorites.call` → `workspace.favorites.result` | The host supplies project activity, pet and level state, notification counts and commands. |
| `workspaceMemory` | `workspace.memory.call` → `workspace.memory.result` | Typed summary, manager, entry and extraction queue operations run with the host's project store and model configuration. |

`project.list` retains the legacy project collection. Additional desktop
fields include per-project `selectedWorktreeId`, `wslProjects`,
`wslWorktrees`, `workspaceOrder` and `workspaceSelectedProjectId`.
`terminal.list` can also include `wslTerminals`. The host and its distribution
agent negotiate `pairedTerminalV1` on the local stdio link. A WSL pane
uses the same controller output protocol as a host PTY. Its observer can
detach without replacing the host window's output receiver.

Controllers track list versions per resource and scope. `trigger.changed`,
`workspace.stats.changed`, `workspace.activity.changed`,
`workspace.profiles.changed` and `workspace.favorites.changed` invalidate
only the originating workspace. Disconnecting retires its subscriptions.
A reconnect obtains a fresh host identity and new baselines.

### Write intents

Trigger, memo, workspace preference and database execution requests use
`operationId` independently of `requestId`. The host journals the operation
identity, a digest of the intent, instance and result in
`machine-workspace.sqlite3`. A matching retry returns the recorded state.
Reusing the identity with changed input produces `conflict`. A stale
`expectedRevision` keeps the host value intact. An interrupted external
commit can remain `pending` and becomes `unknown` across host restarts.
When a reply is lost the controller asks for status and never retries the
mutation automatically. Other result states are `applied`, `forbidden`,
`unsupported` and `failed`. The reply echoes the operation ID and may
include a revision or affected row count.

### Desktop control

`capabilities.desktopControl` declares `version: 1`, a `provider` and a `mode`.
Mac hosts advertise `codux-mac` and Windows hosts advertise `tailremote`.
Both use `managed` mode. A Mac with the embedded runtime adds
`capabilities.desktopControl.tailRemote: 1`. Earlier clients can ignore it.
An old external origin in local settings is discarded on load.

`desktop.status` → `desktop.state` checks current access. The host switch
and per-device grants default to off. The host rechecks pairing, the
transport route, both grants and any desktop password on `desktop.open`.
The request binds a fresh `launchId` and the confirmed mode to the target.
The viewer validates the target, mode and provider-specific address in
`desktop.opened`. Each `desktop.close` → `desktop.closed` affects only that
launch. `desktop.revoked` identifies the retired launch or changed permission.

The transport supplies a process-local peer route for each authenticated
connection. That route is skipped by serialization. It scopes receive
ordering, targeted replies and retirement. A host retires its desktop
grants on connection loss, permission changes, password rotation and shutdown.

A client opting into the bundled macOS provider sends `tailRemote: 1` in
`desktop.open` and omits `viewerKey`. The host verifies its own bundle and
the nested helper, then starts one instance for this launch. A private
inherited pipe passes the launch ID, one private or link-local IPv4 address
and a one-time ticket. The helper requires the enclosing executable as
parent, checks screen access, binds that address on an ephemeral TCP port
and reports the port. It stops when the pipe closes. The upstream WebRTC
viewer handles its own controls without a Codux IPC bridge. It runs in a
nonpersistent WebView pinned to this launch. Codux never starts, discovers
or stops a separate TailRemote installation.

When the Mac extension is absent, compatible peers exchange ephemeral
public keys in `viewerKey` and `ticket` for native LAN QUIC at the advertised
`quic://` address. That viewer loads local code only.

On Windows x64 the installed user-session helper shares one private pipe
for multiple launches. Its grants bind the host, runtime, transport generation,
peer, device, grant revision and launch. Closing the last grant closes the
pipe and ends the helper. The Windows and native QUIC viewers use a session
and epoch for input. Release and acquisition carry the previous epoch and
a request ID. An ambiguous acknowledgement closes that viewer.

Both managed TailRemote viewers exchange the ticket in the initial
Authorization header at `/codux/<launchId>/` for an HttpOnly, SameSite
Strict cookie scoped to that path. Bootstrap and signaling use plain HTTP.
Only use these viewers on a trusted LAN. Never record tickets, passwords,
cookies, input, media or SDP in diagnostics.

## Terminal history recovery proof (V1)

The narrow history recovery contract is additive to v3.2, not a change to
transport sequence or normal terminal input/resize/live-only subscription.
A proof-capable host advertises `terminalBuffer.historyProofVersion: 1`. A
controller requests V1 with `historyProofVersion: 1` and a nonempty payload
`requestId` on its baseline request (including session resource subscription).
A successful V1 response echoes that request and includes `historyProof` on
every chunk. The request and proof version together constitute per-request
negotiation; host.info is discovery, not permission to accept an unproved reply.

```json
{
  "version": 1,
  "sessionId": "terminal-1",
  "sessionInstanceId": "in-memory-pty-lifetime-uuid",
  "requestId": "request-1",
  "baselineId": "unique-baseline-uuid",
  "cols": 80,
  "rows": 24,
  "marginRows": 0,
  "marginRowsBelow": 0,
  "bufferEnd": 1234,
  "bufferLength": 456,
  "outputSeq": 7,
  "primaryOriginComplete": true,
  "lineLimitTruncated": false,
  "charLimitTruncated": false,
  "historyScope": "full"
}
```

The host derives the proof from the same queued screen/export reply and raw
watermark as the existing baseline. The PTY-lifetime UUID is ephemeral and
independent of the logical terminal/AI identity; it never persists. A request
UUID is the recovery generation; an old generation or mixed snapshot must not
install history. V1 uses an unstacked physical keyframe (zero margins); the
screen dimensions and wrapped rows must match the consumer grid. A viewport
request may still resize/claim according to existing ownership rules.
Duplicates must be identical; all chunk metadata, proof, request and snapshot
identity must agree, offsets must be contiguous and assembled character
length must equal the bound compact length. `bufferEnd` is the existing raw
lifetime character watermark, not the compact transfer length. `outputSeq`
is the existing flush sequence, not an absolute row identity.

Only `primaryOriginComplete: true` and both independent truncation flags
explicitly `false` permit a compact primary candidate. Missing/null export
flags mean unknown (e.g. alt/raw), and false origin means unproved, not
necessarily observed eviction. These are necessary, not sufficient: prefix,
capacity, local geometry/instance, request generation and live/acceptance
checks still apply. Raw/alternate history is not attested by V1. No old
`hasPrevious`, `truncated`, watermark or sequence field is repurposed as proof.

On an unnegotiated or unproved historical transfer the new host sends a
non-renderable correlated `terminal.output` buffer failure
(`baselineFailed: true`, `baselineError`, empty `data`, no `screenData`).
If negotiated, available failed-proof metadata is retained for diagnosis; it
is not a successful snapshot and cannot be assembled or installed. Old offset
history transfers cannot be safely distinguished from legacy recovery and
are also refused, rather than exposing an unprotected recovery path.
Live-only subscriptions and normal input, resize, listing and creation
are not gated. A new controller refuses a response lacking its negotiated
proof, preserves existing history/scroll/selection and displays a recovery
failure; a new pane never installs that history. Retry is bounded and there
is no fallback to the old history path. The new/new combination permits
bounded, complete compact recovery when all checks pass. New/old and old/new
refuse unknown history. Old/old remains unchanged, with its residual
ambiguity; this protocol does not protect already deployed old/old peers.

### Screen-scoped baselines

A negotiated V1 baseline whose retained history cannot be proven — an
unprovable origin after a resize, clear or scrollback shrink, a truncated
compact export, an alternate-screen session, or a structural mismatch — is
downgraded instead of refused whenever the current grid itself is still
exact. The host sends the same correlated `terminal.output` buffer with
`historyProof.historyScope: "screen"`, `bufferLength: 0`, empty `data`, no
chunking, the unstacked physical `screenData` with its `screenWrappedRows`,
the unchanged `bufferEnd`/`outputSeq` watermark, and a `historyNotice`
carrying the refusal reason. The keyframe, wrapped rows and proof still come
from one atomic baseline of the same PTY instance and request generation. A
missing keyframe, a wrapped-row count that disagrees with `rows`, a stacked
viewport keyframe or an unnegotiated peer keeps the full refusal.

A controller installs a screen-scoped baseline as a fresh screen at the
host's geometry and drops every row it retained: no history travelled, so
none may be merged. Live output continues on top of it through the normal
watermark checks, and the viewer reports the missing history without failing
the session. A hosted pane with existing history or a restored bootstrap
refuses a screen-only replacement. Before receiving output or committing a
watermark, an empty desktop pane may adopt the host geometry after validating
the candidate. A screen-scoped alternate keyframe restores the active grid
with an empty primary buffer. Exiting the alternate screen shows subsequent
primary output only. Restoring earlier primary content requires a paired grid.
Older controllers retain their previous refusal behavior.

### Paired retained grid

Desktop hosts may advertise `terminalBuffer.retainedGridVersion: 1`.
The desktop requests this extension with a correlated tail baseline and
`historyProofVersion: 1`. A capable host can send the following additional
scope when it has a complete export of the currently retained primary grid.

```json
{"historyScope":{"retained":{"generation":2,"alternate":true}}}
```

A nonzero generation describes the retained rows in the current geometry.
The proof makes no claim about previously evicted rows. It covers the
compact primary export and active physical screen from the same atomic
snapshot, including the alternate screen flag. Reflow or eviction can
change the generation. Truncated exports, a changed generation for an
existing model, inconsistent geometry, mismatched PTY identity or stale
watermarks cannot replace the existing model. The base V1 validator
rejects this extra scope. Only the paired recovery path accepts it.

Single-project and whole-machine views share one model per controller
connection and terminal. The model applies and acknowledges the baseline
once and then consumes ordered live output. Each view retains independent
selection, scroll and viewport ownership. A stale detach cannot release a
replacement registration. Removing the last view leaves the PTY alive.

## Terminal Input Delivery

The desktop host advertises `terminalInput: {"idempotent": true, "ordered": true,
"ackAfterWrite": true}` in `host.info.capabilities`. These flags are opt-in:
headless or older hosts that omit them must receive send-once input without
controller retries.

`terminal.input.payload` contains `data` and an optional unique `inputId` (1-256
UTF-8 bytes). For capable hosts, retry the same device/session/inputId with the
same data; retry only within 60 seconds. The desktop serializes terminal operations
per authenticated device; unrelated control requests and ping remain concurrent.
It retains input results for at least 60 seconds,
including rejected and failed writes. Duplicate inputs replay the cached ACK,
including after terminal ownership changes. Runtime restart ends this guarantee;
controllers must discard outstanding input when reconnecting or observing a new
`runtimeInstanceId`. Inputs without an id remain compatible and execute once per
received envelope.

`terminal.input.ack` echoes `inputId`, `ok`, `accepted`, and `status`:

- `written`: `ok` and `accepted` are true, after the full PTY write and flush.
- `rejected`: both are false; validation, ownership, startup, or cache capacity
  prevented writing.
- `uncertain`: both are false; writing failed after delivery may have begun.
  Never replay the input with a new id because a prefix may have reached the PTY.

Failure ACKs include `error`. All ACK outcomes are final for that input id. A
full result cache rejects new inputs instead of evicting unexpired results.
After capacity rejection, admission of unknown ids resumes only after 60 seconds
without another such rejection, so delayed retries cannot reverse a rejection.
Sequence numbers are checked at ingress before work is scheduled. Queued messages
from obsolete host transport generations or disconnected device epochs are
discarded before processing. Fresh device connections use a new terminal queue;
already executing operations cannot be canceled.

Controllers also bind asynchronous input actions to the current terminal and
connection. AI session restore commands require a matching `requestId` and the
same project/session/input binding that initiated the request. Unsolicited,
duplicate, stale, or legacy restore replies without `requestId` must not insert
or submit a command into the currently active terminal.

## Host Metrics

`host.metrics` is a controller-initiated request/reply over the same transport
as `host.info`. It is deliberately pull-only: a desktop panel polls while it is
open and stops when hidden, so the host has no permanent watcher or broadcast
state.

Controllers correlate `host.metrics` replies by message kind, matching the
existing generic request path. Implementations may echo `requestId`, but it is
not required for this domain.

Controllers must first check `host.info.capabilities.domains.hostMetrics`.
Missing or false means the host is an older version; clients should show an
unsupported state and must not keep retrying `host.metrics`.

The reply payload is a `RemoteHostMetrics` snapshot:

- `sampledAtMillis`: host sample time in Unix milliseconds.
- `system`: `hostname`, `osName`, `osVersion`, `kernelVersion`, `arch`,
  `uptimeSeconds`, `utcOffsetSeconds`.
- `cpu`: `totalUsagePercent`, per-core `cores`, and optional `loadAvg`.
- `memory`: total/used/available/free RAM plus total/used swap bytes.
- `network`: aggregate receive/transmit totals and bytes-per-second rates.
- `disks`: mount/name/fs type, total/available bytes, read/write rates.
- `processes`: CPU-sorted process rows; hosts cap the list before sending.

Rates are host-side deltas between adjacent samples. The first sample reports
zero rates.

## Resource Subscription

Current controllers subscribe through the generic resource API:

- `resource.subscribe { resource, projectId?, sessionId?, baseline?, requestId?,
  maxChars?, chunkChars?, baselineSessionId?, viewportCols?, viewportRows? }`
- `resource.unsubscribe { resource, projectId?, sessionId? }`

For `resource: "terminals"`:

- A project subscription registers the device as a viewer for the project
  terminal set.
- A session subscription registers the device as a viewer for one session.
- `baseline: true` asks the host to send a catch-up baseline.
- `baselineSessionId` targets viewport metadata at the active split while still
  subscribing to the whole project.
- `viewportCols`/`viewportRows` are only applied when the requester already owns
  the viewport lease. They never implicitly steal ownership.

Legacy `terminal.subscribe` and `terminal.unsubscribe` are compatibility aliases
for session-scoped terminal subscriptions. New clients should use
`resource.subscribe`/`resource.unsubscribe`.

## Terminal Ownership

The terminal viewport has one owner at a time:

- `terminal.viewport.claim` claims ownership for `remote:<deviceId>`.
- `terminal.viewport.claim { renewOnly: true }` only renews the lease if the
  requester already owns it.
- `terminal.viewport.resize { cols, rows }` claims ownership and resizes the PTY
  to the requester grid.
- `terminal.viewport.release` releases the requester lease.
- `terminal.viewport.state` broadcasts `{ owner, cols, rows, generation,
  staleOutput, outputSeq }`.

The lease is 20 seconds. `generation` is monotonic per session and lets clients
ignore stale viewport-state messages.

Controllers must not mirror another owner grid into their renderer. If the owner
is the desktop or another remote device, the controller shows a handoff
placeholder until the user explicitly takes over.

## Terminal Output

`terminal.output` has two wire modes, distinguished by `payload.buffer`.

### Live Output

Live output has no `buffer: true`:

```json
{
  "type": "terminal.output",
  "sessionId": "terminal-1",
  "payload": {
    "data": "...",
    "outputSeq": 123,
    "bufferLength": 1000,
    "bufferEnd": 5000
  }
}
```

- `outputSeq` is a host flush counter. It is not a byte offset.
- `bufferLength` is the retained-history character count; `bufferEnd` is the
  monotonic character position for the terminal lifetime.
- The host emits live output in short batches.
- Clients ack received frames with `terminal.output.ack { outputSeq,
  bufferLength? }`. Controllers may throttle acks as long as they stay within
  the host stale-output tolerance.

### Baseline Output

Baseline output has `buffer: true`:

```json
{
  "type": "terminal.output",
  "sessionId": "terminal-1",
  "payload": {
    "buffer": true,
    "data": "...",
    "offset": 0,
    "startOffset": 0,
    "bufferLength": 1000,
    "bufferEnd": 5000,
    "truncated": false,
    "tail": true,
    "hasPrevious": false,
    "requestId": "req-1",
    "screenData": "\u001b[2J\u001b[H...",
    "outputSeq": 123
  }
}
```

- `data` is ANSI terminal history for replay. Normal-screen tail snapshots
  serialize the host's parsed scrollback into a compact ANSI stream, so repeated
  in-place TUI repaints cannot crowd older output out of a raw-byte tail.
  Alternate-screen snapshots retain raw replay plus the active screen keyframe.
- `offset` and `bufferLength` are character positions within the transferred
  history representation. For compact tail snapshots this starts at zero and
  counts the serialized snapshot, independently of the raw PTY stream.
- Tail baselines include `bufferEnd`, captured atomically with the history and
  screen keyframe. It always counts the raw PTY stream, even when `data` is a
  compact representation. New clients use it to remove live output already
  covered by that baseline; historical offset pages omit it.
- `startOffset` is the beginning of the retained window. Chunk assembly rewrites
  the assembled `offset` back to this value.
- `truncated` means the requested offset page has more data after this window.
- `tail: true` means the payload is a latest-history tail snapshot, not an
  offset page. It is present on every chunk of a tail baseline.
- `hasPrevious` means retained history exists before `startOffset`.
- `requestId` binds chunks to one explicit baseline request.
- `screenData` is an owner-gated viewport keyframe for the current grid.
  A live keyframe refreshes only the visible grid; it must preserve already
  parsed scrollback and the reader's scroll position independently of the raw
  wire-cache budget.
- `baselineFailed: true` marks a failed baseline snapshot. The client closes the
  current wait and schedules a retry instead of spinning forever.

Large baselines are chunked with `chunked`, `snapshotId`, `chunkIndex`,
and `chunkCount`. Each chunk still carries its bytes in `data` and its character
position in `offset`; there is no separate `chunkData` or `chunkOffset` field.
`screenData` is sent only on the first chunk. A chunked transfer is complete when
`chunkIndex == chunkCount - 1`; an unchunked baseline is a single complete
payload.

## Recovery State Machine

The controller recovery loop has three repair signals:

1. Local output-sequence gap detection.
2. Host `terminal.viewport.state.staleOutput` with an 8-frame lag tolerance.
3. `baselineFailed: true`.

All three request a fresh baseline with a 2.5 second backoff. Live output that
arrives while a baseline is pending is held and replayed after the baseline so
old snapshots do not overwrite newer output.

Baseline `outputSeq` is sampled close to the snapshot but is not byte-atomic
with history. Clients intentionally tolerate this skew through sequence guards,
held-live replay, gap detection, and baseline retries.

## Keepalive Channels

There are three separate keepalive roles:

- `transport.ping`/`transport.pong` proves the link is responsive.
- `terminal.viewport.claim { renewOnly: true }` renews the viewport lease without
  stealing ownership.
- `terminal.output.ack` proves the viewer is receiving terminal output and also
  keeps the current viewport lease alive.

Do not add another keepalive path without updating this section.

## Git Trigger Fingerprints

Git-trigger content checks use an opt-in `git.status` request with
`includeFingerprint: true` and the rule's explicit `projectPath`. The owning
runtime replies with `fingerprint: null` for a clean repository, or
`fingerprint: {scope, fingerprint}` for uncommitted content. The scope identifies
the actual repository/worktree; the digest covers changed paths, their HEAD
baselines, staged versions and working-tree content, including untracked files.
Ordinary status requests do not compute this digest. An absent field means an
older runtime lacks this capability; errors must not be treated as a clean tree.

Automatic Git review compares against the last successfully delivered version
per rule, runtime and repository, persisted across restarts. Equal versions do
not queue another review. Changed versions replace an older waiting Git job;
the current repository is checked again before sending. Manual dispatch bypasses
this filter. A dispatch identity prevents canceled attempts from committing a
later attempt's delivery state.

## Deprecated Compatibility

- `terminal.subscribe` and `terminal.unsubscribe` are kept for older
  controllers. New clients must use `resource.subscribe` and
  `resource.unsubscribe`.
- `terminal.resize` is legacy. New clients must use
  `terminal.viewport.resize`. Legacy resize messages with missing or invalid
  dimensions are rejected.
