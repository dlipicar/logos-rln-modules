# rln_module

logos-rln-module's crate (`liblogos_rln_module` 0.12.0, unchanged) as a Logos Core module: RLN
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
  crate's state is process-wide, and its `stop()` detaches workers.

## How it is built

As lez_rln_module: a confined kit module (`lcn-gen kit --confined --async-api`) built against
logos-core-nim's SDK, with the crate linked in as a static library over **lcn-rust-shim**
(`../../lcn-rust-shim`, at the path the crate's Cargo.toml names) and **the scaffold**
(`rust/provider_gen.rs`, where the module builder's generator writes its own). It links nothing
but the system: no `wallet_ffi`, and no Metal Toolchain on macOS.

A call runs as follows. The kit calls the handler on the module thread. The handler queues the
call on one of the scaffold's lanes, sets of Rust threads where the crate's handlers block: two
workers for `validate_proof` and `get_epoch_quota`, which delivery waits on and which never queue
behind a registry read, and four for the rest. The reply is posted back to the module thread
through the kit's `lcn_kit_post`. No Nim code runs on a Rust thread.

**The route to lez_rln_module.** The scaffold is the shim's transport. When the crate calls lez
(its typed client, on its own threads), the call is posted to the module thread. There it is
decoded into lez_rln_module's typed request and sent over the instance's route with the kit's
`invokeAsync`. The reply goes back through `lcn_shim_reply`, which runs the crate's callback on
the shim's one callback thread. The payloads go between the two module processes; the Runtime
only sets up the route. The route opens at the first call (`establish_route`, then
`materialize`), and again after it ends. A call with no route gets the SDK's no-client text, so
the crate drops its client and builds it again.

```bash
nix build 'git+file:///path/to/logos-rln-modules?ref=logos-core-module&dir=logos-rln-module/logos_module#rln-module' --override-input logos-core-nim 'git+file:///path/to/logos-core-nim?rev=f01756e9f5ed3d06d72095f1f86ef5713e7263dd'
```

| Output | What |
|---|---|
| `rln-module` (default) | `lib/liblogos_rln_module.{dylib,so}`, the contract, the configuration schema and its declaration (`configuration-declaration.cbor`) |
| `rln-crate` | the crate's static library; its 190 tests run in the build |
| `dev-paths` | a `nimble.paths` for a checkout: copy it here, next to `config.nims` |

The crate builds with lez_rln_module's Rust (LEZ v0.3.1's nixpkgs, rust-overlay `3100cf6f`,
1.99.0), so both crates share one toolchain.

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
| `posted_out`, `refused_out` (by reason) | the crate's outbound calls, at the scaffold |
| `sent`, `not_sent` (by reason), `send_failed` | the same calls on the module thread: sent to lez or not, and the sends whose invocation failed, which may or may not have reached lez |
| `event_posted`, `event_dropped`, `event_published`, `event_unpublished` | `membership_state_changed`, from the crate to the Runtime |

The counts are written once, in the destroy line on standard error, after the crate's `stop`:
`rln_module info: destroyed; lane workers still in a handler: N; census {json}`. The line is
written at `log.level` info. It holds names and counts only. The contract suites check it per
case, and the end-to-end run checks it across both modules.

## Limits

- **The crate's `stop()` detaches workers** still in a registry read. `_destroy` fails every
  outbound call still waiting, runs `stop()`, closes the lanes and waits 200 ms. A worker still
  inside a handler is left to the process's end; its reply is dropped.
- **`_destroy` leaves a waiting provisioning pass to end by itself** (wrap-as-is; upstream draft
  236). The funding wait and the wallet wait sleep in 5 s steps that the crate's `stop()` cannot
  wake, so `stop()` detaches the pass after its 200 ms, and `_destroy` returns without it
  (`test_impl_destroy_waiting`):
  - **worst case:** one 5 s step after the stop. The thread then ends on its own; a lez read in
    flight is failed at once by the closed shim;
  - **nothing follows the stop:** no lez call and no post. The shim is closed, and the pass checks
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
- **The password is not wiped on its way through.** The module's copies of `unlock_keystore`'s
  password (the decoded request field and the JSON argument text it hands the scaffold) and the
  scaffold's parsed argument are freed, not zeroed. The crate wipes its own.
- **The gifter is not ported.** Delegated registration (`"delegated":"true"` options) calls
  `rln_gifter_module`, to which rln_module has no route: such a call gets the SDK's no-client
  answer, as with no gifter deployed.

## Tests

On macOS the suites run only inside a Nix build, as a Nix build user (`_nixbld<N>`): the crate's
keychain backend runs the real `/usr/bin/security`, and `remember_keystore_password` writes
through it. Each suite checks its effective user first and refuses otherwise. So:

- the guard refuses on a single-user Nix install, where builds run as the invoking user, and on
  an install with build ids but no named build users. These suites need named build users on
  macOS;
- the guard covers the module's suites, not the crate's own run by hand. That suite only reads the
  keychain, for an item that is not there, and writes nothing through the real backend; the one
  test that writes is the module's, behind the guard.

The suites:

- **Contract suite** (`tests/test_contract_rln`) drives the library at `RLN_LIBRARY` by path, as a
  Module Host drives it, with logos-core-nim's `logos_sdk/testing/bypath`. Every case runs in a
  child process, and each response is checked against the contract with the SDK's own checker.
  rln_module is a consumer whose route opens at its first call to lez, and the by-path stand-in
  serves no Runtime Control, so these cases are the ones that never reach lez: no registry
  tracked, `provision: false`. The cases that reach lez, and the event, run under the Runtime
  (N-5d.7).
- **Implementation suites** (`tests/test_impl_*`) link the module's procedures and the crate:
  - `test_impl_replies`: the reply mapping, the lez wire, and the start configuration;
  - `test_impl_calls`: a method call dispatches once, whatever it answers and however it ends
    (I191), with a fake in place of the lanes;
  - `test_impl_scaffold`: the scaffold's entry points, with a script standing in for
    lez_rln_module (`tests/support/scaffolddriver.nim`). It runs the provisioning pass on an
    unfunded payer through to `done`, and shows `membership_state_changed` from the read-back.
    The script is a stub of the chain: no registry and no transaction. The chain path is
    N-5d.7's;
  - `test_impl_destroy_waiting`: `_destroy` while the pass waits for funding, in a process of
    its own, since a process starts the crate once. `_destroy` returns within 1 s, the pass's
    thread ends within one 5 s step, no thread of the crate's, the scaffold's or the shim's is
    left, and nothing reaches lez after it.
- Each suite runs under orc, refc and orc with `-d:release`, as
  `checks.<system>.rln-module-<suite>-<mode>`; `checks.<system>.rln-crate` runs the crate's own.

```bash
nix flake check 'git+file:///path/to/logos-rln-modules?ref=logos-core-module&dir=logos-rln-module/logos_module' --override-input logos-core-nim 'git+file:///path/to/logos-core-nim?rev=f01756e9f5ed3d06d72095f1f86ef5713e7263dd'
```
