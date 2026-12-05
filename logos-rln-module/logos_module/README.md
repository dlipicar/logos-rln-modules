# rln_module

logos-rln-module's crate (`liblogos_rln_module` 0.12.0) as a Logos Core module: RLN
membership management. It keeps the sealed keystore and its identities, registers and tracks
memberships, generates and validates RLN proofs, and counts each epoch's quota. It reaches the
chain only through lez_rln_module ([`../../logos-lez-rln-module/logos_module`](../../logos-lez-rln-module/logos_module)),
over a route.

- **Contract:** [`rln_module.cddl`](rln_module.cddl): fourteen methods, the crate's seventeen
  without `start`, `stop` and `provision_wallet_home`, with the same names and arguments, and one
  event, `membership_state_changed`. Each method answers `{ value: <text> }` or
  `{ failure: { class, kind, ? message } }`:
  - a keystore or membership method's `value` is the crate's JSON text, unchanged; the crate's
    in-band `{"error":…}` is the failure instead;
  - a rate-limiting method's `value` (`generate_proof`, `validate_proof`, `get_epoch_quota`,
    `get_registry_parameters`) is the crate's whole success envelope,
    `{"error":null,"success":true,"value":…}`, as delivery's RLN bridge takes it; `success:false`
    is the failure.

  A value is never past its method's size bound (else `too_large`) and always one JSON object of
  its method's dialect (else `malformed_reply`). The dialect is the one the crate's `.lidl`
  documents at logos-rln-modules `d9f8b3d5`.
- **Configuration:** [`rln_module_configuration.cddl`](rln_module_configuration.cddl):
  `epoch_size_sec`, `max_epoch_gap`, `registries`, `rate_limit`, `provision` (required) and
  `log`. `_init` gives them to the crate's `start` and fails, rather than starting without it,
  when the crate cannot read a configured registry id.
- **Placement:** `hosted_dynamic`, in a process of its own. One instance per process lifetime: the
  crate's state is process-wide, and its `stop()` detaches workers. On a phone the process is the
  app's ([On phones](#on-phones)).

## How it is built

The crate (`../rust-lib`) is the module: a `cdylib` that exports the module's symbols through
logos-sdk-rust, with the bindings lcn-gen's Rust backend rendered from the contract
(`src/generated/`). The module's side is `src/logos_module.rs`. It links nothing but the system: no
`wallet_ffi`, and no Metal Toolchain on macOS.

A call runs as follows. The SDK calls the handler on the module thread. The handler queues the call
on one of two lanes, sets of Rust threads where the crate's handlers block: two workers for
`validate_proof` and `get_epoch_quota`, which delivery waits on and which never queue behind a
registry read, and four for the rest. The reply goes back to the module thread.

**The route to lez_rln_module.** When the crate calls lez, on its own threads, the call is posted
to the module thread and sent over the instance's route with the generated typed client. The
payloads go between the two module processes; the Runtime only sets up the route. The route opens
at the first call (`establish_route`, then `materialize`), and again after it ends.

```bash
nix build 'git+file:///path/to/logos-rln-modules?ref=logos-core-module&dir=logos-rln-module/logos_module#rln-module'
```

| Output | What |
|---|---|
| `rln-module` (default) | `lib/liblogos_rln_module.{dylib,so}`, the contract, the configuration schema and its declaration (`configuration-declaration.cbor`) |
| `rln-crate` | the crate's library; its tests run in the build |
| `rln-module-android-{x86_64,arm64}` (x86_64 Linux) | a phone's library, `lib/liblogos_rln_module.so` with `build.log`, `panic.txt` and `audit.txt` ([On phones](#on-phones)) |
| `rln-module-android-{x86_64,arm64}-tests` (x86_64 Linux) | the crate's tests built for that phone target |
| `apps.test-android` (x86_64 Linux) | runs the crate's x86_64 tests on an API 35 Android emulator |
| `apps.build-ios-rln-module` (aarch64 Darwin) | builds and audits `liblogos_rln_module.dylib` for iOS arm64 device and simulator with Xcode |
| `apps.test-ios` (aarch64 Darwin) | runs the crate's simulator tests on an iOS simulator |

## Configuration and the state directory

The crate's keystore, its auto-unlock secret, the nullifier log and its caches are in the state
directory, which must be 0700.

**`provision`** is required: the crate's own default is `true`, and a node that names registries
then registers a membership on each, spending the lez payer's native balance. With `provision:
true` each configured registry goes through the crate's one pass:

1. `waiting_for_wallet`: until lez_rln_module's wallet is `ready`, with no deadline;
2. the registry is checked (`check_registry`) and its price and the fee reserve read;
3. `awaiting_funding`: until the payer holds the price and the reserve, with no deadline. The
   balance is read every 5 s at first, backing off to 5 min;
4. `registering`, then `done`.

`get_membership_state` shows the step and its detail (`provisioning: {step, detail}`). An unfunded
payer is not an `_init` failure: the pass waits, and funding the payer clears it without a
restart. The pass's limits, the crate's as it is [IMPL]:

- **No event on a step change.** `membership_state_changed` fires only when a membership record
  changes, so a consumer that follows the pass polls `get_membership_state`.
- **No deadline** on the funding wait, nor on the wallet wait.
- **`refused` ends the pass.** That happens when the wallet is `failed`, the registry is unknown or
  not deployed, its price cannot be read, a local membership is quarantined, or the registration
  fails.
- **A locked keystore at the registration ends the pass too.** The step stays `awaiting_funding`,
  with the detail `keystore locked`.

After either end, only a new pass registers, and only a start runs one: for this module, a
restart of the instance. `register_membership` still registers by hand.

**The crate's environment.** The crate reads one variable, `LOGOS_RLN_DISABLE_AUTO_UNLOCK`, as
present or not. Its auto-unlock is kept on (the owner's Q7 (a)), so `_init` refuses to start when
the variable is set, even empty, and names it.

### The keystore's auto-unlock (Q7 (a))

The crate seals the keystore with a generated password and keeps that password in
`rln_autounlock.secret`, mode 0600, beside the keystore in the state directory.

1. The sealed keystore's password sits beside it, so the seal protects nothing from anyone who can
   read the state directory. The directory's mode is the protection.
2. An operator who wants a real password provisions the store with one. The store then stays
   locked after each restart until someone calls `unlock_keystore`.
3. `unlock_keystore_auto` returns the generated password in its reply when it creates it. The
   contract marks its response and `unlock_keystore`'s request `_sensitive`.
4. At each `_init` that finds no secret file, the crate reads the macOS keychain through
   `/usr/bin/security`, a child process with no timeout. In a desktop session with a locked
   keychain it may wait for the user. `_init` waits 10 s for the crate's `on_context_ready` and
   `start` together, then fails.

`remember_keystore_password` writes the password into the macOS keychain. On Linux the crate has
no keychain backend, and it answers `keychain_unavailable`.

## Readiness

`_init` returns once the crate's `start` has. Its warm-up runs after: it selects lez's network
for the configured registries, reads each one's valid roots, and refreshes them every 10 s.

**Validation works once a registry's root window is warm**, which no method reports directly.
`validate_proof` answers `not_ready` while the window is cold (never filled, or not refreshed for
60 s), and a verdict once it is warm. A membership is not enough: a proof made before the window
is warm cannot be checked. A consumer that must know waits for one of:

- a proof of its own, from `generate_proof`, answering `valid` from `validate_proof`;
- or, with no membership, `validate_proof` on a well-formed proof for the current epoch answering
  `invalid` rather than `not_ready`.

## The call census

The module counts each call at every point it passes, by method (DECISIONS G656):

| Point | Where |
|---|---|
| `arrived` | a method's handler |
| `dispatched`, `refused` (by reason) | the dispatch onto a lane |
| `entered`, `dropped` | the crate's one entry (`start` and `stop` too), and a lane job dropped at the close |
| `posted_out`, `refused_out` (by reason) | the crate's outbound calls, as the crate makes them |
| `sent`, `not_sent` (by reason), `send_failed` | the same calls on the module thread: sent to lez or not, and the sends whose invocation failed, which may or may not have reached lez |
| `event_posted`, `event_dropped`, `event_published`, `event_unpublished` | `membership_state_changed`, from the crate to the Runtime |

The counts are written once, in the destroy line on standard error, after the crate's `stop`:
`rln_module info: destroyed; lane workers still in a handler: N; census {json}`. The line is
written at `log.level` info. It holds names and counts only. The contract suites check it per
case, and the end-to-end run checks it across both modules.

## Limits

- **On the desktop, a panic ends the host process.** The crate keeps `[profile.release] panic =
  "abort"`, as upstream ships it, so the process ends with SIGABRT. A phone's build unwinds
  instead ([On phones](#on-phones)).
  - No `MODULE_ERROR` answer, no `report_failure`, no `_destroy` and no SDK teardown follow. A
    caller gets what the Runtime gives for a lost host process, the instance turns `error`, its
    routes fail, and it is restarted only as the configured policy says
    (`rln-module-host-lost` checks the state and the routes).
  - The wipes owed on a failure path do not run. A core image, where enabled, holds what was in
    memory: the keystore password during the unlock, and the identity secret.
  - No panic prints its message. `init` gives the SDK's panic hook the whole library
    (`HookScope::WholeLibrary`): a panic on any of the crate's threads writes its location and a
    fixed text. The crate's own hook, which printed the payload, is gone.
  - Never `direct_dynamic`: there the process is the Runtime's.
  - Why it stays: the crate has threads outside the SDK's guard, and they were shipped fail-stop.
    Their own `catch_unwind` (`poller.rs:62`, `roots.rs:118`, `lib.rs:1204-1220`) never catches
    under the release profile. Without `abort` it would, a path upstream runs only in debug
    builds.
- **The crate's `stop()` detaches workers** still in a registry read. `_destroy` fails every
  outbound call still waiting, runs `stop()`, closes the lanes and waits 200 ms. A worker still
  inside a handler is left to the process's end; its reply is dropped.
- **`_destroy` leaves a waiting provisioning pass to end by itself** (wrap-as-is; upstream draft
  236). The funding wait and the wallet wait sleep in 5 s steps that the crate's `stop()` cannot
  wake, so `stop()` detaches the pass after its 200 ms, and `_destroy` returns without it
  (`rust-lib/tests/destroy_while_waiting_for_funds.rs`):
  - **worst case:** one 5 s step after the stop. The thread then ends on its own; a lez read in
    flight is failed at once, since the route is closed;
  - **nothing follows the stop:** no lez call and no post. The outbound side is closed, and the pass checks
    for the stop before each read;
  - **its safety rests on two rules:** the Runtime never unloads a library (RUNTIME §3.6, TF-03),
    and the Module Host ends the process right after `_destroy`. So the thread never runs under
    an unloaded library. If either rule changes, this limit needs revisiting.
- **A cancelled call leaves the crate's handler running.** Its reply is dropped when it comes.
  That includes the calls to lez the handler makes: a cancelled `get_merkle_proof`, or a cancelled
  `register_membership` that registers, still runs its lez call to the end, and a registration's
  `membership_state_changed` still comes. The call to lez is already sent on the route, and what
  waits for its turn is the dispatch into lez's crate. The crate's own thread owns that call, and
  the module cannot tell which inbound call it belongs to, so it cannot cancel it. Cancellation
  promises no rollback, but a provider SHOULD cancel backend work that supports it
  (INTERFACE l.2112): for this call that SHOULD is not met.
- **`register_membership` registers nothing while a registry-wide membership is live**
  (DECISIONS I192). A membership with an empty `rln_identifier`, like the provisioning pass's,
  backs every scope on its registry (the crate's `scope_matches`). A caller cannot make one:
  `register_membership` refuses an empty identifier. While such a membership is live (pending,
  active or in its grace period) and not quarantined, the call answers it for any scope on that
  registry: its `membership_hash`, with `rate_limit_mismatch: true` if the rate limit asked for
  differs. It calls nothing on lez, no new membership turns active and no event comes. Once that
  membership ends (failed, expired or erased), the next call registers. It is the crate's design
  (`ensure.rs`, `REGISTRY_WIDE`), wrapped as it is.
- **A failed lez call is "failed (empty reply)" in the crate's answer.** The crate writes the cause
  (the SDK's text, or the route's refusal) to standard error only, which the Module Host keeps in
  the module's log.
- **What the module zeroes.** Every copy it makes of `unlock_keystore`'s password and of
  `unlock_keystore_auto`'s reply is zeroed once it is used or dropped, also when the call is
  cancelled, refused or stopped. The response handed to the SDK is the SDK's to erase.
- **The gifter is not ported.** Delegated registration (`"delegated":"true"` options) needs
  `rln_gifter_module`, to which rln_module has no route. `register_membership` then answers
  `provider_failure`, "rln_gifter_module is not available on logos-sdk-rust", and calls nothing. The
  credential was minted before that, and its record stays as failed.

## Tests

On macOS the contract suite runs only inside a Nix build, as a Nix build user (`_nixbld<N>`): the
crate's keychain backend runs the real `/usr/bin/security`, and `remember_keystore_password` writes
through it. The suite checks its effective user first and refuses otherwise, so it needs named
build users. The crate's own tests only read the keychain, for an item that is not there.

- **Contract suite** (`tests/test_contract_rln`, `checks.<system>.rln-module-test_contract_rln`)
  drives the library at `RLN_LIBRARY` by path, as a Module Host drives it. Every case runs in a
  child process, and each response is checked against the contract with the SDK's own checker.
  The by-path stand-in serves no Runtime Control, so these cases never reach lez: no registry
  tracked, `provision: false`.
- **Conformance** (`rln-module-conform`): `lcn-conform` against the library.
- **Binary check** (`rln-module-binary-check`): the exports and what the library links.
- **Lost host** (`rln-module-host-lost`, Linux): `tests/test_host_lost.py` runs the module under
  a real logosd in a Module Host, ends that process with SIGABRT, and checks the instance and its
  route. It uses logos-sdk-rust's hosted harness and the logosd of its lock.
- **The crate's tests** (`rln-crate`), with the module side's own:
  - `src/logos_module.rs`: no block the module frees still holds a marked payload;
  - `src/logos_module/reply_tests.rs`: the replies and errors as the contract's responses, the
    calls to lez and its answers, and the configuration;
  - `src/ensure/scripted_tests.rs`: the provisioning pass against a scripted lez_rln_module, one
    test for each way it ends or waits;
  - `tests/*.rs`: the whole module, one instance per test process, between a Runtime and a
    lez_rln_module that are the test. `one_dispatch_per_call` provisions, makes every call and
    checks the census; `destroy_while_waiting_for_funds` and `destroy_with_a_read_out` check
    `_destroy`. On macOS they too run only as a Nix build user.

The suites `tests/test_impl_*` tested the Nim module's procedures and do not run any more.

## On phones

`rln_module` is built for mobile targets (Android `x86_64` and `arm64`, API 33 floor; iOS `arm64`
device and simulator, iOS 15.0 floor) for the M2 demo app only. Mobile is not a supported platform
for `rln_module` (DECISIONS D5, G103), and delivery on mobile runs without RLN.

- **No registry on mobile.** `rln_module` reaches its chain only through `lez_rln_module`, which is
  not available on phones. Without configured registries the keystore works and `validate_proof`
  answers `not_ready`.
- **No keychain backend.** The macOS keychain path is compiled only under `cfg(target_os = "macos")`,
  so on Android and iOS `remember_keystore_password` answers `keychain_unavailable` and no
  `/usr/bin/security` subprocess exists.
- **Direct placement in the app's process (`mobile` profile).** On a phone there is no Module Host
  process, so the library is linked into the app and registered `direct_static`. Because the process
  is the app's, phone builds use the `mobile` Cargo profile (inherits `release`, `panic = "unwind"`,
  verified from `rustc --print=cfg`), while desktop builds keep `release` (`panic = "abort"`,
  DECISIONS G784, G786).
  - **One instance per process lifetime, and no restart policy.** `RlnAdapter::init`
    (`rust-lib/src/logos_module.rs`) refuses a second instance in the same process. Once this
    instance fails, it stays failed until the app process restarts.
  - **Contained panics fail this instance.** Under `panic = "unwind"`, panics inside calls and at
    the crate's own background catch sites (`poller.rs`, `roots.rs`, `lib.rs` warm-up, and worker
    bodies in `worker.rs::spawn_into`) fail this instance via `FailState::fail` and do not print
    their message (`HookScope::WholeLibrary`).
  - **Panics that still abort the app process.** Unwinding cannot contain a panic while already
    unwinding (e.g. inside a `Drop`), a panic that crosses an `extern "C"` boundary outside the
    SDK's guard, or a failed memory allocation (OOM abort).

```bash
nix flake check 'git+file:///path/to/logos-rln-modules?ref=logos-core-module&dir=logos-rln-module/logos_module'
```
