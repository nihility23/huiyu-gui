# Background Task (moving long callbacks off the UI thread)

## Overview

`background_task::Task` is a **two-stage (optionally three-stage) execution framework** that peels time-consuming computation out of callback bodies, away from the UI thread: the UI stage only takes a snapshot + kicks off the work + **returns immediately** (µs scale); the background stage computes on a blocking thread pool; when done, the result is **posted back to the UI pump** and written into the view model by the done stage (one ordinary callback).

| Use case | Typical examples |
|----------|----------|
| Synchronous heavy computation | File export (xlsx/PDF), image batch processing, crypto hashes, large-table sorting |
| Blocking IO | Database queries, file reads/writes, synchronous network requests |
| Continuous input debouncing | Search box per-character filtering, real-time preview rendering |
| Background frame-tick posting | Streaming data yielding one computed result per frame (flood scenarios) |

::: warning Never do long work synchronously inside a callback body
Under the D6 pump-thread contract, a synchronous callback with `yields==0` (spinning / blocking IO / heavy compute) **cannot be governed by `try_lock` yielding** — it never returns to the executor, so yield points never get polled. The only way out is to **not let it own the UI thread**. This module is that way out at the framework level.
:::

## Core concept: the two-stage boundary

```text
┌─── UI stage (callback body, holds the view_ref lock)────┐
│  let rows = self.rows.clone();         │  ← snapshot: non-Send data cloned out here
│  Task::of(event)                       │
│      .done("handler_done")             │  ← which handler runs when the result returns
│      .policy(TaskPolicy::Latest)       │  ← rapid clicks honor only the last
│      .start(move || heavy(rows));      │  ← kick off, return immediately
└────────────────────────────────────────┘
          │ token (u64)
          ▼
┌─── Background stage (blocking pool, holds no view locks)──┐
│  FnOnce() -> T                         │  ← T: Send + 'static
│  never touches self / views / Rc / non-Send data │
└─────────────────────────────────────────┘
          │ UiMessage::TaskDone → UI pump
          ▼
┌─── done stage (ordinary callback, holds the view_ref lock)─────┐
│  match Task::take::<T>(event) {            │  ← fetch the result by token
│      TaskOutcome::Done(data) => ...,       │
│      TaskOutcome::Failed(e) => ...,        │
│      TaskOutcome::Stale => ...,            │
│      TaskOutcome::TypeMismatch => ...,     │
│  }                                         │
└────────────────────────────────────────────┘
```

**Boundary iron rules (non-negotiable)**:
1. The background closure must never touch `self` / views / any `Rc` or non-`Send` data — the type system is the hard boundary.
2. Write-backs happen only in the done handler, which is an ordinary callback where `&mut self` is legal.
3. Results don't travel in `Event` fields, only a `token`: results land in a process-side table, fetched by `Task::take` via token.

## API shape

### Launching (UI stage)

```rust
use huiyu_gui::core::app::background_task::{Task, TaskPolicy, SyncMode};

#[callback]
async fn on_export(&mut self, event: &Event) {
    let rows = self.rows.clone();           // snapshot
    self.status = "Exporting…".to_string();
    Task::of(event)
        .done(Self::HANDLER_ON_EXPORT_DONE) // G8-C compile-time constant
        .policy(TaskPolicy::Latest)
        .in_flight(2)                       // default 2: at most 2 in flight per (view, handler)
        .sync(SyncMode::Auto)
        .start(move || build_xlsx(rows));   // background stage: no self
}
```

### Finalizing (done stage)

```rust
#[callback]
async fn on_export_done(&mut self, event: &Event) {
    match Task::take::<Vec<u8>>(event) {
        TaskOutcome::Done(bytes) => { self.file = bytes; self.status = "Done".into(); }
        TaskOutcome::Failed(e) => self.status = format!("Failed: {}", e.message),
        TaskOutcome::Stale => self.status = "Superseded by a newer export".into(),
        TaskOutcome::TypeMismatch => self.status = "Internal type error".into(),
        TaskOutcome::Cancelled => self.status = "Cancelled".into(),
    }
}
```

### Cancelling (UI stage)

```rust
let token = Task::of(event).done(Self::HANDLER_ON_EXPORT_DONE).start(move || build(rows));
// …any time (same view or elsewhere)
Task::cancel(token);        // equivalent entry: global_api::cancel_task(token)
```

### Launching without event context (timer ticks etc.)

```rust
Task::current(widget_id)
    .done("handler_name")
    .start(move || compute());
```

## Configuration

### TaskPolicy — what happens when in-flight slots are full

| Tier | Behaviour | Use case |
|------|------|----------|
| `Latest` (default) | Evicts the oldest in-flight task, honoring only the last; superseded tasks' results are discarded once computed, with a trace | Search boxes, filter conditions, repeated exports |
| `All` | Evicts nothing; at the cap, launching is refused (`start` returns `0` + an `error!` log) | Batch export, per-image compression (every one must deliver) |

### SyncMode — whether the done stage does a full row-data restore

| Tier | Behaviour | Use |
|------|------|------|
| `Auto` (default) | If the originating event is high-frequency tier (scroll/pointer/input) ⇒ no restore; low-frequency ⇒ restore | General |
| `Always` | Force restore | The result was written into a `data:`-bound row model and the screen must follow immediately |
| `Never` | Force no restore | The result only writes status fields, presented via `{{}}` attribute bindings |

### Key constants

| Name | Value | Description |
|------|---|------|
| `DEFAULT_IN_FLIGHT` | 2 | Default in-flight cap per `(view, handler)` |
| `MAX_TOTAL_IN_FLIGHT` | 16 | Global in-flight hard cap (guardrail, not a performance parameter) |
| `RESULT_TTL` | 60s | Longest residence of a result in the side table |
| `RESULT_MAX` | 64 | Result table entry cap |
| `CANCEL_TTL` | 600s | Longest residence of a "cancelled" marker (must outlive the background stage actually finishing) |
| `CANCEL_MAX` | 64 | "Cancelled" marker cap (prevents pile-up of "cancelled but the thread never returns") |

## Handler-name compile-time constants (G8-C)

The `#[view_impl]` macro auto-generates one compile-time constant per `#[callback]` method:

```rust
impl MyView {
    pub const HANDLER_ON_EXPORT: &'static str = "on_export";
    pub const HANDLER_ON_EXPORT_DONE: &'static str = "on_export_done";
    // ... one per #[callback] method
}
```

Naming rule: `HANDLER_` + method name uppercased (snake_case → SCREAMING_SNAKE_CASE).

Purpose: reference the constant wherever a handler-name string is needed (`Task::done()` etc.), **eliminating typos and making renames follow automatically**. Before G8-C, `done("wrong_name")` only surfaced at runtime as `callback.unhandled`; with `done(Self::HANDLER_WRONG_NAME)`, if that method doesn't exist the compiler immediately reports `no associated constant`.

::: tip The deliberate literal exception
One acceptance-fixture site keeps a literal: `Task::done("cb_task_stale_done")` — the corresponding `#[callback]` method is **deliberately not implemented**, to verify that after view unregistration with a dangling ownership, `handle_callback` prints `callback.unhandled`, exposing the defect. Normal business code always uses constants.
:::

## Performance measurement nodes

With `HYGUI_PERF=1`, this module produces three independent timing nodes:

| Node | Measured span | Reading |
|------|---------|------|
| `task.result_ready` | `start` → result enters the side table | includes background workload; not the post-back delay |
| `task.done_latency` | result enters side table → pump dequeues and dispatches | post-back wake latency; criterion ≤1 frame |
| `task.take_wait` | result enters side table → done actually `take`s it | includes same-view FIFO queuing |

Auxiliary nodes:

| Node | Trigger |
|------|---------|
| `task.inflight` | one entry per `start` (peak and total statistics) |
| `task.stale` | one entry when `TaskPolicy::Latest` evicts (warn level, ungated) |
| `task.cancel` | one entry when `Task::cancel` truly cancels an in-flight task (warn level, ungated; carries `handler=,view=,token=`) |
| `task.chunk.slow` | one `chunked` / `chunked_adaptive` slice exceeding a frame (warn level). `chunked_adaptive` adds `single_item=1` when "a single item itself exceeds the budget": the problem is then not granularity — switch to `run_blocking` or split the algorithm |
| `callback.stall_scale` | a callback's wall clock ≥ the stall threshold (`HYGUI_PERF_STALL_CB`, default 3000ms) with `yielded==0`: **error level, fixed prefix, reports on the first occurrence**, without waiting for cumulative counts or the watchdog switch |

## Four-platform facts on callback blocking and the prohibition list (measured 2026-11-18)

Running "synchronous busy-wait 3000ms" via the same fixture page (`ac/callback_stress`) on all four platforms:

| Platform | Async `await` 300ms | Synchronous busy-wait 3000ms | What the framework can do |
|------|------------------|----------------|--------------|
| Desktop Windows | Zero event-loop gaps, screen normal | Pump heartbeat stops 1500ms → watchdog names it; probe gives `view/handler/held`, artifact lands in `%TEMP%` | Probe + artifact + opt-in abort |
| Android | Same | Same (artifact under `internal_data_path()/tmp`), plus `perf\|callback.slow` | Same |
| Web (wasm) | Event-loop gaps measured empty (3005ms callback doesn't freeze the page) | **Main thread occupied 3031ms, whole page frozen**; no second thread ⇒ watchdog is a no-op | **Prevention only**: chunking or Worker; alerts visible via the console bridge |

The resulting prohibition list (never do in a callback body):

1. Synchronous busy-wait / `std::thread::sleep` / `while`-polling any "wait for someone else" condition (on Web this equals freezing the whole page; on native it equals frame drops until the watchdog alarms);
2. Whole-file parsing / full recomputation in one go (switch to `run_blocking` or `background_task::Task`; native truly moves threads, web executes in place and warns);
3. Per-widget loops exceeding one frame (switch to `chunked` or [`chunked_adaptive`](#relation-to-run_blocking--chunked));
4. In a web callback, expecting "another thread to interrupt me" — on a single thread an interrupter physically doesn't exist.

Rule of thumb: **move threads when you can (`run_blocking` / `Task`), chunk when you can't (`chunked_adaptive`), and if neither works the algorithm needs splitting**. The alert chain `callback.slow` (16ms tier) → `callback.stall_scale` (stall tier, error) → watchdog `callback.deadlock` (native total stall) escalates by granularity, so readings never come from a single lens.

### Judged-dead → interrupt the in-flight await (native only)

That chain originally only achieved "visibility"; a stuck callback still required a process restart. Native later added the second half-ring:

1. Each view gets a **wakeable** cancel token (`AtomicBool` + `tokio::sync::Notify`). `cancel()` sets the flag then `notify_one()`;
   since Notify carries a permit, a set occurring **before** task registration still doesn't lose the wake;
2. The pump's view queue each round `tokio::select!`s between "run this round" and "token cancelled" ⇒ cancellation winning **drops that round's future**,
   dropping the callback body at whatever await point it was parked on;
3. Then cancellation finalization runs: the same view's queue / in-flight markers / stage probes clear together (idempotent), plus a warn:
   `perf|callback.cancel|<held_us>|view=…;handler=…;phase=cancelled;was=…;rounds=…;queued=…;held=…ms`.
   Normally completed rounds report `phase=done`; dropped ones report `phase=cancelled`; `was=` says which stage it stalled in.

Switches and boundaries:

- The only trigger: the watchdog judges deadlock (pump heartbeat static ≥ `HYGUI_CB_DEADLOCK_MS`, default 1500ms).
  **Never cancels without a death verdict** ⇒ normally slow callbacks (like `cb_await` 300ms) are unaffected.
- Cancel-on-stall is permanently enabled (the old `HYGUI_CB_CANCEL_ON_STALL=0` environment variable has been removed; there is no longer a revert to "alert only").
- **Synchronous infinite loops still can't be cancelled**: cancellation only takes effect at await points; a callback that never awaits has no yield point at all.
  That remains prohibition-list item 1's territory, and the only form on Web. The **only way out** for such stalls is
  `HYGUI_CB_WATCHDOG_ABORT` (on death verdict, first emits `Stalled{kind=Aborted}` and runs the pre-abort hook, then `process::abort()`)
  or an external supervisor restarting the process; using `Task::cancel` / `cancel_view_callbacks` to "rescue a synchronous infinite loop" always fails.
  The three boundaries (cancellation only at yield points / the sole escape for sync loops / Web's structural undetectability) are three phrasings of one paragraph in
  [ReadMe §6.12.11](../../../ReadMe.md#61211-本批次的能力边界与主线程归因m83m86).
- Cancellation drops that round's half-finished writes ⇒ callback bodies should be idempotent (never assume they'll always run to completion); the framework does no retries and no cross-view cascades.
- Web has no OS-thread watchdog; this capability is **structurally unavailable** there (not a configuration issue).

The live evidence run used a temporary script `verify_cb_cancel.ps1` (click fixture button ⑭ `cb_never` → expect `callback.deadlock` →
`perf|callback.cancel` → click ① again and it still returns normally; `-Reverse` runs the reverse control). Such evidence scripts **never enter the repo and are deleted after verification**;
this doc keeps only the command shape and readings.

The chain's trigger is always the **watchdog**. For business-side proactive awareness and loss control (handle self-check / cleanup on cancel / your own timeout budget / last-round scene feed-back), see "Cooperative cancellation inside callbacks" below.

### Two ways to write the same 3s workload (real-device readings)

Desktop release, no `HYGUI_PERF`, `HYGUI_CB_DEADLOCK_MS=600000` (watchdog silent all round), same fixture workload of
3000 items × 1ms busy-wait with only the writing style changed (gate: `scripts/verify_cb_stall_scale.ps1`, historical script not present in the repo):

| Style | Reading |
|---|---|
| ② synchronous busy-wait | `callback.stall_scale: handler=cb_burn view=3 wall=3000ms … yielded==0` (error, reports once) |
| ⑬ `task::chunked_adaptive` (budget 8ms/slice) | wall 3826ms / 443 slices / 6.8ms avg; **no** `stall_scale`, **no** `callback.slow` |

The 826ms gap between the columns is the cost of 443 yields. So chunking buys **responsiveness**, not speed; nor is it "swap the API and nothing blocks" — it's "actively splitting one segment that owns the thread into dozens of interposable slices".

### Web alert visibility (2026-11-18)

`callback.slow` / `callback.stall_scale` go through `tracing`. The wasm entry originally had no subscriber (only
`console_error_panic_hook`), so the old note "tracing is a no-op on Web" was true: a 3s busy-wait produced **nothing** in the browser console. The platform layer now installs a tracing→console bridge on the first line of `start()`, defaulting to `WARN` and above;
use `?hygui-log=info` (or `debug` / `trace` / `off`) to change the level when debugging.

Measured (headless Edge + CDP, same 3000 × 1ms busy-wait fixture): before the bridge, leg D read `count=0`;
after, two consecutive runs both read `count=1` (`callback.stall_scale: handler=cb_burn view=3 wall=3000ms`),
while the await callback stayed at 0. Only "after-the-fact visibility" changed — Web still has no watchdog and still can't interrupt.

## Cooperative cancellation inside callbacks

The previous section covered the **framework-side** loss control: watchdog death verdict → set token → drop the round. This section covers the **business-side** half: let the callback body itself ask "should I keep running", clean up its scene when cancelled, and **not have to wait for that global threshold**.

There is one module: `huiyu_gui::core::app::cancellation` (`global_api` also forwards same-named entries). It is not a second cancellation mechanism — behind it is the same `Arc<CancelToken>`; however the watchdog sets it, business gets notified the same way; G4's deadline expiry merely sets the same token once, so `Drop`, `is_cancelled()` and the pump's `select!` all read the same fact.

### The four-piece set

| Capability | API | Semantics | Trigger |
|------|-----|------|--------|
| Self-check / wait | `current_cancel_handle()` → `CancelHandle` (read items below) | fetch a handle inside the callback body; `None` = nobody plans to interrupt | watchdog death verdict, `cancel_view_callbacks`, deadline expiry |
| Cleanup on cancel | `CancelScope::new(closure)` | the closure runs only if this round **is cancelled** (normal return doesn't run it); `disarm()` opts out explicitly | "cancel = drop this round's future" |
| Timeout budget (G4) | `CancelScope::deadline(ms)` / `scope.arm_deadline(ms)` | this round is voided after `ms` milliseconds; completing normally auto-withdraws the budget | business itself (no watchdog threshold dependency) |
| Scene feed-back (G5) | `handle.last_cancel()` / `last_phase()` / `rounds()` | at the **next round's** start, read "where the last round broke, how many queued items were lost, how many rounds ran" | read-only peek at the receipt queue, never taken |

### Typical usage

```rust
use huiyu_gui::core::app::cancellation::{current_cancel_handle, CancelScope};

#[callback]
async fn on_import(&mut self) {
    // ① at the next round's start, read back the last round's scene first, then decide how to compensate (G5)
    if let Some(handle) = current_cancel_handle() {
        match (handle.last_phase(), handle.rounds()) {
            (Some("in-callback"), Some(0)) => self.status = "Broke at the very first step last time; restarting".into(),
            (Some(_), Some(rounds)) => self.status = format!("Interrupted after {rounds} rounds last time"),
            _ => {}
        }
    }
    // ② register rollback + arm a budget: both stay silent on normal return (the result took effect; rolling back would be destructive)
    let audit = self.audit.clone();
    let mut scope = CancelScope::new(move || audit.lock().unwrap().push("Import rolled back".to_string()))
        .expect("always obtainable inside a callback body");
    scope.arm_deadline(2_000); // "this import is worth at most 2 seconds", no need to wait for the 18s global death threshold
    // ③ in the long work, self-check at every yield point, wrapping up early rather than being dropped after finishing
    for chunk in chunks {
        if current_cancel_handle().is_some_and(|h| h.is_cancelled()) { return; }
        process(chunk).await;
    }
}
```

`arm_deadline` is **replace** semantics: calling it repeatedly on the same scope extends it, and a budget armed on another scope (or the next round) is untouched. The budget withdraws with the `CancelScope` (Drop CASes it out **by value**) — tokens are **reused per view**, so failing to clean up would leak the budget into the same view's next round, exactly the "last round's timeout kills this round" accident shape.

### CancelHandle read items

| Item | Type | Description |
|--------|------|------|
| `view_id()` | `ViewId` | which view was interrupted |
| `is_cancelled()` | `bool` | synchronous flag read, no park (for yield-point self-checks) |
| `cancelled().await` | `()` | waits until cancellation; race it against business awaits in `tokio::select!`, wrapping up early at **yield points**. With a budget armed, expiry also takes this branch |
| `last_cancel()` | `Option<CancelReport>` | this view's most recent cancellation scene (`view_id/handler/phase/rounds/held_ms/queued`) |
| `last_phase()` / `rounds()` | `Option<&'static str>` / `Option<u64>` | two common dimensions of the above: which tier it broke in, and how many rounds had run |

::: warning Scene feed-back and `take_cancel_reports` share one queue
G5 follows the Roadmap's planned **merged implementation**: no separate per-view storage (that would need another cap and eviction policy); the handle directly peeks the process-level receipt queue (cap 32; overflow counts reported separately by `cancel_reports_dropped()`).
The cost is explicit: if business already drained compensation leads via `take_cancel_reports()`, `last_cancel()` can't read that scene anymore.
:::

### Boundaries (division of labour with the watchdog section, no overstatement)

- **A deadline still needs a yield point** to actually drop the round: a synchronous infinite loop that never awaits can't be preempted by anyone (that path only has
  `HYGUI_CB_WATCHDOG_ABORT`). So budgets govern "await chains too long / external IO not returning", not the busy-wait in ②.
- This round being dropped ⇒ writes **after** the park never happen (writes before the park into the view model already took effect). The framework doesn't roll back half-finished work — rollback is `CancelScope`'s job; the closure must therefore be **idempotent and fast** — it runs on the callback task's last poll; blocking it is another stall.
- `current_cancel_handle()` only covers the **callback body**. The framework's three finalization stages (attribute/layout replay, data restore, supplemental render) are outside the scope, where `None` is deliberate: they aren't business code and shouldn't read "cancelled".
- **Budgets and self-checks work on Web too** (the biggest difference from pre-emptive cancellation): the cancel chain's waiting side needs no second thread; wasm time sources go through `common::time_compat` + `task::sleep_ms`. Web lacks **detection** (watchdog no-op), not **interruption** — when business itself knows "this step is worth 2 seconds", it can still cut losses there.
- `ms = 0` means "void this round as soon as possible": internally raised to a minimum of 1ms (`0` encodes "no budget armed" and can't simultaneously mean "expires now").

### Persistent gates and live evidence

| Criterion | Gate |
|------|------|
| Deadline expiry drops the round at the **next yield point** (cleanup runs, flag and budget zeroed) | `cancel_scope_deadline_voids_the_round_at_the_next_yield_point` |
| Normal completion auto-withdraws the budget + **by-value** CAS doesn't evict others' + can't arm when already set | `cancel_scope_deadline_is_withdrawn_on_normal_completion_and_only_by_value` |
| Scene feed-back: filtered per view, same view takes the newest, no cross-talk | `latest_cancel_scene_is_per_view_and_newest_wins` |
| Handle peek and `take_cancel_reports` share one queue (unreadable after drain) | `cancel_handle_reads_the_scene_back_from_the_shared_report_queue` |
| Cleanup runs only on cancel; `disarm()` opts out (G3's original gate) | `cancel_scope_fires_cleanup_only_when_cancelled_and_disarm_opts_out` |

Live evidence is fixture page `ac/callback_stress` button ⑰ `cb_cancel_scope`: arm a 300ms budget to await 2s;
expect the round dropped at budget expiry with the audit row written by `CancelScope` (and the post-park status-bar write **not** appearing),
then clicking ⑰ again reads the previous scene from `last_phase()/rounds()`. The difference from ⑭ is deliberate: ⑭ takes the
**watchdog death-verdict** path (needing `cb-hang` to lower the threshold), ⑰ takes the **business budget** path (clickable at defaults).

## Platform differences

| Platform | Background-stage behaviour | Note |
|------|-----------|------|
| **Desktop / Android / iOS** | Real background thread (`spawn_blocking`); UI thread idle throughout | Standard form |
| **Web (wasm32)** | Nowhere to move: the background stage **executes in place** with a `warn` | Web's real way out is `task::chunked` slicing inside the closure: structure unchanged, the screen still breathes; also, since the work finished at launch, `Task::cancel` always returns `false` |
| **No TaskOps (core unit tests / headless)** | Same as web: in-place execution + `warn` | Never silently drops tasks; cancellation likewise always `false` |

## Cancellation

`Task::cancel(token) -> bool` is **cooperative cancellation**, not "kill the thread". It does three things:

1. **Removes ownership**: detaches from the in-flight table / `(view, handler)` queue / totals; afterwards neither `Latest` eviction nor
   `forget_view` touches it; results already computed but not yet `take`n are **voided along with it**;
2. **Records a marker**: leaves a "cancelled" trace (with TTL and entry cap) so the background stage, once finished, recognizes "this result should be dropped";
3. **Posts back immediately** `UiMessage::TaskCancelled`: the done handler **is still called once**, with `Task::take` returning
   `TaskOutcome::Cancelled` (no payload). `skip_data_sync` reuses the launch-time semantics, no second system.

Idempotency: an unlaunched / completed / superseded / already-cancelled token returns `false` with no side effects (no duplicate post-back).

### After cancellation: no retry, no cross-view cascade (C2)

Cancellation is an **endpoint**, not a **branch**: a cancelled task is never replayed or retried by the framework, nor does "view A's task cancelled" touch any of view B's tasks (views are independent, matching the callback-side ordering "cross-view concurrent, same-view serial").

The only compensation point is the done stage's `TaskOutcome::Cancelled` arm: clean up loading state there, or decide yourself whether to re-send per business need. The framework holds no model snapshot, so half-finished writes can't be rolled back (C1 boundary) — which is why using cancellation merely to save one write often pays less than letting the result finish. On Web / no-TaskOps degraded paths there are no in-flight tasks and cancellation is always `false`, so "should I retry after cancelling" doesn't even arise (running to completion in place is the terminal state).

### Physical boundary: blocking threads can't be killed (N2)

Native's background stage runs on `spawn_blocking` pool threads, **uninterruptible**. So:

- After cancellation, that work **still runs to completion and the CPU is still paid**; the result is discarded, logged with `thread_leaked=1`
  (one warn at cancellation time, another when the background stage finishes);
- To make work truly stop early, only the **closure itself can watch an external flag and `return` internally** (`Arc<AtomicBool>` etc., held by business) — the framework doesn't provide, and won't provide, panic-style interruption (N3: `abort`ing tasks breaks blocking-pool semantics);
- Web / no-TaskOps degraded paths **execute in place**: the work finished at launch, cancellation always returns `false`,
  and the done stage reads a normal `Done` — not a defect, just "a single thread has no cancellable in-flight tasks".

### Cancellation-related logs

| Log | Timing |
|---|---|
| `perf|task.cancel` + warn (with `thread_leaked=1`) | `Task::cancel` truly cancels an in-flight task |
| warn "cancelled; result dropped when the background thread finishes (thread_leaked=1)" | when a cancelled background stage finishes |
| warn "result unclaimed" | ownership vanished for **other** reasons (view unregistered / superseded by `Latest`), recorded separately from cancellation |

Fixture button ⑯ `cb_task_cancel` is this chain's live evidence: launch a 3s task, cancel after 300ms; expect the done stage called exactly once with `Cancelled`, and no further `TaskDone`.

**Real-device readings (2026-11-18 Windows desktop, debug + `cb-hang`)**: `Task::cancel(token=1) → true`; two warns
(at cancellation + background-stage completion, both with `thread_leaked=1`); `perf|task.cancel` marker + `pump.lag|msg=TaskCancelled` post-back;
the done stage at `cb=5us` got `Cancelled`, no `TaskDone`, and the view remained clickable thereafter — every link of the protocol verified on device.
Web / no-TaskOps degraded paths (`cancel → false`, done getting `Done`) still have only unit tests and same-source compilation (on Web, fixture buttons
⑭⑮⑯ measured as non-rendered with no clickable entry; see ReadMe §6.12.11⑥).

## View unregistration and cleanup

When a view is unregistered (`CallbackScheduler::forget`), the framework automatically calls `Task::forget_view(view_id)`:
- removes all in-flight ownership of that view (subsequent `deliver` takes the "result unclaimed" branch and discards)
- clears results already computed but not yet `take`n

Expected logs are exactly two warns: `view=… unregistered, cleaned N entries` and `token=…'s result unclaimed, discarded`.
Any `Unhandled callback` or dispatch to an unregistered view = a broken hook and must be investigated.

## Known semantic cost

The done stage returns via the message queue and is **not guaranteed** to order after "the next click callback within the same view" — the two chains have different origins (the former from a background thread's `send`, the latter from input dispatch). Same-view FIFO total order is broken once by "crossing off the UI thread".
The first version adds no generation comparison; the consequence is a small-probability "old result overwrites new interaction", mitigated by `TaskPolicy::Latest` (honor only the last), already listed as the recommended tier for continuous-input scenarios.

## Relation to run_blocking / chunked

| Form | This view's callback chain | Screen | Use |
|------|------------|------|------|
| `task::run_blocking` | callback body `await`s the whole segment (occupying same-view FIFO) | Loading doesn't stutter (UI thread idle) | one-shot; doesn't need to return the callback stack immediately |
| `task::chunked` | callback body yields in slices (same-view FIFO still occupied) | screen can interpose between slices | Web side, or loops with very fast per-item work |
| `task::chunked_adaptive` | same | same, and slice size auto-approaches the time budget | first choice when per-item cost is unknown (first parse / font shaping / decode); no need to guess `per_chunk` |
| `background_task::Task` | **UI stage returns immediately** (same-view FIFO released) | heartbeat / other clicks normal | when the callback stack must return immediately and results write back asynchronously |

The three can mix: e.g. `Task`'s background closure may use `chunked` slicing internally (effective on Web's degraded path).

## Notes

- The background closure's return `T` must be `Send + 'static` — no references or `Rc`.
- `Task::take::<T>()`'s generic `T` must match the closure's return type verbatim, else you get `TaskOutcome::TypeMismatch` (the result goes back into the table, no data lost).
- `start()` returning `0` means not launched (`All` policy refused at cap) — check and handle it.
- Don't launch a same-handler task again inside its done handler — infinite loop. Switch handlers or bound it with `in_flight`.
- `SyncMode::Auto`'s decision is based on the **originating event** (`event.event_type` in `Task::of(event)`),
  not the done event's own type (`TaskDone` is always low-frequency).
- Cancellation **doesn't guarantee** the background stage stops (see "Physical boundary"): `Task::cancel`'s return only means "this in-flight task was detached",
  not "the work stopped". Using cancellation as "CPU savings" fails.
- Cancellation **doesn't retry, doesn't cascade** (C2): re-sends are business's job in the `Cancelled` arm; the framework won't redo it for you.
- On Web, not only is `cancel` always `false` — the watchdog and main-thread stage attribution are **structurally empty** (single thread, no second thread to observe):
  there, only chunking and after-the-fact `callback.slow` / `callback.stall_scale` readings are possible (see ReadMe §6.12.11④).

## See also

- [Button](button.md) — the common launch entry
- [Loading](loading.md) — progress feedback during background execution
- [Progress Dialog](progress_dialog.md) — long cancellable operations with Task
- [Network](network.md) — example: background TCP ping / DNS resolution
- [Custom Component](custom_component.md) — the `#[callback]` annotation system
