# lez_rln_module

logos-lez-rln-module's crate (`liblogos_lez_rln_module` 6.3.2, upstream `logos-co/logos-rln-lez-module@6690cc60`) as a Logos Core module:
the RLN registry's chain access on LEZ v0.4.1 (`logos-blockchain/logos-execution-zone@34782113`). It reads the registry (roots, Merkle proofs,
memberships, bounds), submits the Register transaction, and holds the wallet that pays for it,
against one LEZ sequencer.

- **Contract:** [`lez_rln_module.cddl`](lez_rln_module.cddl): ten methods, the crate's own, with the
  same names and arguments (frozen contract root `06b28059383fcdde7c2984b945eb73f7639e7e2efe6f7f7055f6ce0fe973b86c`). Each answers `{ value: <the crate's JSON text> }` or
  `{ failure: { code, ? detail } }`. A value is never past its method's size bound (else
  `too-large`), always one JSON document (else `failed`), and `register_member`'s refusals are
  typed codes (`unauthorized_payer`, `send_failed`, `treasury_missing`, and session cap refusals
  map to `failed` with their full error text in `detail`). Under `logos-core-nim`, method-level
  caller authorization is enforced by `logosd`'s Capability Authority (`[SPEC AUTHORITY]`), while
  v6.3.2's config PDA, listed registry program/merkle/tree ID, `LEZ_RLN_ALLOWED_PROGRAMS`, and
  `unauthorized_payer` checks run inside the crate. The text's dialect is the one the crate's
  `.lidl` documents at upstream `6690cc60`.
- **Configuration:** [`lez_rln_module_configuration.cddl`](lez_rln_module_configuration.cddl):
  `sequencer_url`, `network`, `log`.
- **Placement:** `hosted_dynamic`, in a process of its own. One instance per process lifetime:
  the crate's state is process-wide and its wallet comes up once.

## How it is built

The crate (`../rust-lib`) is the module: a `cdylib` that exports the module's symbols through
logos-sdk-rust, with the bindings lcn-gen's Rust backend rendered from the contract
(`src/generated/`). The module's side is `src/logos_module.rs`.

A call runs as follows. The SDK calls the handler on the module thread. The handler queues the call
on one of two lanes, sets of Rust threads where the crate's handlers block: two workers for
`wallet_status` and `use_network`, four for the rest. The reply goes back to the module thread.

```bash
nix build 'git+file:///path/to/logos-rln-modules?ref=logos-core-module&dir=logos-lez-rln-module/logos_module#lez-rln-module'
```

| Output | What |
|---|---|
| `lez-rln-module` (default) | `lib/liblogos_lez_rln_module.{dylib,so}`, the contract, the configuration schema and its declaration (`configuration-declaration.cbor`) |
| `lez-rln-module-stub-wallet` | the same library linked with the stub `core_ffi`, for the contract suites |
| `lez-rln-crate` | the crate's library with the stub `core_ffi`; its tests run in the build |
| `core-ffi`, `lez-sequencer` | LEZ v0.4.1's `core_ffi` and its standalone sequencer, from our copy of LEZ's recipe (`nix/lez.nix`) |

The library links LEZ's `core_ffi` dynamically, loaded through an rpath to the store path it
was linked with.

## macOS: Apple's Metal Toolchain

A macOS build compiles risc0's Metal kernels into `core_ffi` and the sequencer, and needs
Apple's Metal Toolchain, a per-machine Xcode component. It is the one thing the Nix build takes
from the system (DECISIONS G549). Install it with:

```bash
xcodebuild -downloadComponent MetalToolchain
```

- **The toolchain is pinned.** `nix/lez.nix` sets `metalToolchain`, today
  `com.apple.dt.toolchain.Metal.32023.922.4` (the component's build 27B47, `metalfe-32023.922.4`),
  in every derivation of LEZ's recipe. Its `xcrun` wrapper runs `metal` and `metallib` only from
  the mount whose `ToolchainInfo.plist` names the pin. When no mount does, it fails, naming the
  pin. `tools/metal-toolchain-record.sh <pin>` checks a machine and prints the component's build
  for the record.
- **Moving the pin** is a planned change: the module's owner moves it, planning clears it, and it
  rebuilds everything above. A red macOS build after an Xcode update is that first.
- **The builder runs unsandboxed** (`sandbox = false`, the macOS default). No `nix.conf` change is
  needed.
- **The checks** `lez-rln-module-metal-pin-hashed`, `lez-rln-module-core-ffi-ours` and
  `lez-rln-module-no-usr-bin` hold the pin to every derivation, check that the library links our
  `core_ffi` and not LEZ's own, and check that no build sees `/usr/bin` beyond `/usr/bin/xcrun`.
- **The canonical output.** On macOS the same derivation built twice is not the same bytes:
  `libcore_ffi.dylib` differs in its `LC_UUID` and the ad-hoc signature over it, and
  `libcore_ffi.a` differs in its first member header, which records the build user's group.
  A source build is that builder's own canonical copy. If it is collected and built again, its hashes change, and a
  stored instance that recorded the old hash is refused.

## Configuration and the state directory

The module needs a state directory, and its wallet lives in `<state_dir>/wallet-home`.

- **`sequencer_url`** (http or https) becomes the home's `wallet_config.json`, in the crate's own
  shape, with the 10 M gas limit a registration needs. **`network`** labels that sequencer
  (`network.json`) and requires `sequencer_url`.
- **A home is never re-pointed.** A start whose configuration names another sequencer or network
  than the home's fails with `MODULE_ERROR` ("a home is never re-pointed"), and the home is left
  as it was. Start with a new state directory to move chains.
- **With neither set**, the home has no configuration. The wallet stays `pending` until
  `use_network` binds the home to a network of the crate's table.

### The payer

Registrations are paid from one account: the crate's own, derived from the wallet the first time
it comes up and kept in the home's `payer.json`. `wallet_status` shows it as `payer`. In v1 there is
no other payer. There is no key input, so the operator can neither choose the payer nor move it to
another node.

**One payer, one instance.** The module sends one registration at a time (see Limits), but it
sees only its own sends. Never let another wallet, or another lez_rln_module instance, spend from
this payer.

The first start has one manual step:

1. Start lez_rln_module with its state directory.
2. Read the payer: `wallet_status`'s `payer`, or `<state_dir>/wallet-home/payer.json`. The account
   does not exist before that first bring-up, so it cannot be funded in advance.
3. Fund it with a public transfer on the module's chain.
4. Then provision: rln_module's registration calls `register_member`.

**How much a registration needs.** At submission the crate checks that the payer holds the
registry's price plus a fee reserve, and refuses with `insufficient-balance`, naming the amount,
when it does not (`lib.rs`, `preflight_register`):

- the price: `price_per_unit × rate_limit` (`get_registry_bounds`);
- the reserve: `10,000,000 × next_base_fee_exec_ceiling + 100,000 × next_base_fee_stor_ceiling`.
  That is the wallet's gas limit (`wallet.rs:103`) and a storage allowance, at the next block's
  base-fee ceilings (`get_fee_state`).

What is charged is the price, plus the gas the registration uses times the base fees of the block
it lands in, plus any tip. N-5d.7a's local runs were charged 74.3–74.4 million per registration in
fees, at base fees of 8. The base fee rises under load, so fund with headroom over the formula at
the time. logos-lez-rln's `rate_limit × price_per_unit + 6.5e8` (`tools/deployments/README.md:55`)
is one observation of it, not a rule.

Two things to know about the state directory:

- **The payer's key is only there, in plaintext** (`storage.json`), and the file modes are the
  whole protection. The module makes the home 0700, sets its process's file mask to 077 before the
  wallet opens, and tightens any of the home's files with group or other bits to 0600 at every
  start (`payer.json` included).
- **The wallet's recovery phrase is dropped.** The crate creates the wallet without keeping the
  phrase `core_ffi` returns (`wallet.rs`), so a lost state directory loses the payer's funds.
  Fund the payer with only what its registrations need. A backup of the state directory is a
  secret that can spend: keep it as one.

**The crate's environment is refused.** The crate also reads `LEE_WALLET_HOME_DIR`,
`LEZ_RLN_SEQUENCER`, `LEZ_RLN_NETWORK`, `LEZ_RLN_PAYER` and `LEZ_RLN_PAYER_KEY`, each of which would
override the configured home, chain or payer. A start with any of them set fails. The Module
Host's allow-list keeps them out.

## Readiness

`wallet_status` never touches the chain, and its `state` is `pending`, `ready` or `failed`. The
wallet comes up on its own thread at the first start. An unreachable sequencer keeps it `pending`
and retried without end. Every chain-facing method answers `failed` until it is `ready`, after
waiting up to 30 s for it. `get_fee_state` needs only the sequencer, not the wallet.

## The fourteen `core_ffi` functions

The crate calls fourteen `core_ffi` exports (`wallet.rs`, `mod ffi`), all for public
accounts, none of them a prover:

`wallet_ffi_open`, `wallet_ffi_create_new`, `wallet_ffi_save`, `wallet_ffi_import_public_account`,
`wallet_ffi_create_account_public`, `wallet_ffi_get_account_public`, `wallet_ffi_free_account_data`,
`wallet_ffi_get_balance`, `wallet_ffi_get_public_account_initial_key`,
`wallet_ffi_send_generic_public_transaction`, `wallet_ffi_free_transaction_result`,
`wallet_ffi_sync_to_block`, `wallet_ffi_get_current_block_height`, `primitives_ffi_free_cstring`.

A LEZ bump is reviewed against them. The list is a note, not a check. The stub `core_ffi`
(`stub/wallet_ffi_stub.c`, the crate's own test transport in C) defines the same fourteen, and
`lez-rln-module-stub-names` checks that.

## Limits

- **A panic ends the host process.** The crate keeps `[profile.release] panic = "abort"`, as
  upstream ships it, so the process ends with SIGABRT.
  - No `MODULE_ERROR` answer, no `report_failure`, no `_destroy` and no SDK teardown follow. A
    caller gets what the Runtime gives for a lost host process, the instance turns `error`, its
    routes fail, and it is restarted only as the configured policy says
    (`lez-rln-module-host-lost` checks the state and the routes).
  - The wipes owed on a failure path do not run. A core image, where enabled, holds what was in
    memory, the open wallet included.
  - No panic of this library prints its message. `init` gives the SDK's panic hook the whole
    library (`HookScope::WholeLibrary`): a panic on any of its threads writes its location and a
    fixed text. LEZ's `core_ffi` is a library of its own, with its own standard library and
    hook, and a panic inside it prints its message as LEZ ships it.
  - Never `direct_dynamic`: there the process is the Runtime's.
  - Why it stays: the crate has threads outside the SDK's guard, and they were shipped fail-stop.
    Without `abort`, a panic on the registration watcher (`lib.rs:631`) or the wallet's bring-up
    (`wallet.rs:850`) would end that thread only, and the instance would keep serving.
- **The wallet's bring-up has no stop flag** (L8). `_destroy` closes the lanes and waits 200 ms.
  A worker still inside a handler, and the bring-up thread, are left to the process's end. Their
  replies are dropped.
- **A cancelled call leaves the crate's handler running.** Its reply is dropped when it comes.
- **Each chain-facing call can take the crate's own time:** up to 30 s waiting for the wallet,
  then the sequencer's read bounds. `register_member` submits and does not wait for inclusion.
- **Registrations go one at a time** (DECISIONS G652-G655). The crate reads the payer's nonce
  from confirmed state, and its send lock covers the submission only (`wallet.rs:335-347`). Two
  registrations of different identities inside one settlement window would carry one nonce. Both
  would answer `pending`, and the sequencer would drop one with nothing said (upstream draft 242).
  Every registration's fee is paid by the module's own payer, whatever `payer_account_id` names
  (`lib.rs`, `fee_payer_hex`), so they all share that nonce. So `register_member` waits, holding no
  thread, until the earlier registration is on the chain, or a reply has shown nothing was sent, or
  300 s have passed since the last send. While it waits, every other method is served.
  - A call still waiting for its turn after 150 s is answered `failed`, its detail saying that an
    earlier registration is not confirmed and that nothing was sent. It can be retried. 150 s is
    inside rln_module's 190 s deadline. The bound is on the wait for the turn only: once a call is
    sent, the module does not bound its wait for the send's answer.
  - At most four registrations wait. The next one is answered `failed`, nothing sent.
  - A `core_ffi` error at the submission is answered `failed`, the wallet's error in its
    detail (G653). Since v6.1.0, a send that `core_ffi` refused before submission returns
    `{"error":"send_failed: <why>"}` (mapped to `failed`, `Sent::Nothing`); a `pending` reply
    wrapping `"success":false` in `tx_result` still holds the payer like a send, and the
    registration may still land: confirm it with `get_membership`. A repeat for that identity
    within the crate's 300 s gets the same `failed`, and sends nothing.
  - A call for an identity already in flight or waiting shares that call's turn and its answer.
    It is not queued twice.
  - Confirm a registration with `get_membership`, never with the `pending` reply.
  - After CANCELLED, NOT_READY, TIMEOUT, TRANSPORT_ERROR or MODULE_ERROR the registration may have
    been sent: read `get_membership` before sending it again (G655).
- **What the queue cannot cover:**
  - **A registration not settled 300 s after the module's last send, a re-send by the crate's
    watcher included.** The payer is then freed, and the next registration can carry the same
    nonce (draft 242). Until its own 300 s are up, the crate's watcher sends a registration again
    when its transaction was included but registered nothing (`lib.rs`, `register_watch`). The module
    does not see that send, so its hold can end while the re-sent transaction is still unsettled.
  - **The queue is in memory.** A restart forgets a registration still unconfirmed. rln_module's
    pass after a restart sends its first registry first, so it re-tracks that registration. Only
    another identity sent first can race.
  - **One payer, one instance.** A payer that another wallet or instance also spends from is not
    covered.
- **The queue doubles the chain reads for a registration in flight.** It reads the membership
  every 2 s on a lane worker, to free the payer once it lands. The crate's own watcher reads the
  same account meanwhile.
- **A `pending` reply is not an outcome.** Its `leaf_index` is the leaf the crate planned, not one
  the chain assigned. A transaction the sequencer accepted and then lost (the mempool is in memory,
  so a sequencer restart loses it) answers the same `pending` as a live one. The same process gets
  that reply back for 300 s (`REG_IN_FLIGHT` in `lib.rs`). After that, or from a new process, a
  call reads the membership first. If the earlier registration has landed, the call answers
  `already_registered` and spends nothing. If it is still unsettled, the call sends again, and one
  of the two registers. The other is dropped when it carries the same nonce (draft 242), or, by the
  crate's own account, pays a registration's gas for nothing (the comment on `RegisterWatch` in
  `lib.rs`). No test covers that case, so read `get_membership` before a retry.

## The registry

The module neither builds, ships nor checks the registry's programs. A registry is named by the
ids of its deployment: `check_registry`, `get_registry_bounds` and `register_member` take its
config account. Whether a deployed program is the published source is for that registry's
operator to establish, with upstream's reproducible build.

Our tests ran against a registry we deployed locally from logos-lez-rln `b51af739`, built without
Docker, on a loopback chain (N-5d.7a, 2026-11-27, Linux and macOS). They ran against no production
deployment. On that registry:

- a registration landed and was charged once (the price plus the fee);
- a repeat answered `already_registered`, and nothing was spent;
- the same identity sent twice at once made one transaction and one charge;
- a wrong registry id answered a typed `failed`, and an unfunded payer a typed
  `insufficient-balance`, with nothing spent;
- after a restart, the payer and the membership read back unchanged.

## The call census

The module counts each call at every point it passes, by method (DECISIONS G656):

| Point | Where |
|---|---|
| `arrived` | a method's handler |
| `dispatched`, `refused` (by reason) | the dispatch onto a lane, by origin: `handler`, the queue's `queue_send` and its `queue_read` |
| `queue` | each `register_member` the queue takes: `new`, `joined_sending`, `joined_waiting`, `full`, `stopping` |
| `caller`, `waiter` | each caller's end (`answered`, `bounded`, `cancelled_waiting`, `cancelled_sending`), and each waiter's (`send`, `gone`, `stopped`) |
| `entered`, `dropped` | the crate's one entry, and a lane job dropped at the close |

A waiter is shared by the calls that join it, so its ends are counted apart from its callers'.
The counts are written once, in the destroy line on standard error, after the lanes close:
`lez_rln_module info: destroyed; lane workers still in a handler: N; census {json}`. The line is
written at `log.level` info. It holds names and counts only. The contract suites check it per
case, and the end-to-end run checks it across both modules.

## Tests

- **Contract suite** (`tests/test_contract_lez_rln`, `checks.<system>.lez-rln-module-test_contract_lez_rln`)
  drives the library at `LEZ_RLN_LIBRARY` by path, as a Module Host drives it. Every case runs in
  a child process, and each response is checked against the contract with the SDK's own checker.
  It uses the stub-wallet library, and a fake sequencer on loopback for `get_fee_state`.
- **Conformance** (`lez-rln-module-conform`), the **binary check** (`lez-rln-module-binary-check`),
  and the stub's names (`lez-rln-module-stub-names`).
- **Lost host** (`lez-rln-module-host-lost`, Linux): rln_module's `tests/test_host_lost.py` runs
  the stub-wallet library under a real logosd in a Module Host, ends that process with SIGABRT,
  and checks the instance and its route.
- **The crate's tests** (`lez-rln-crate`), with the module side's own in `src/logos_module/`:
  `reply_tests.rs` (the replies as the contract's responses), `home_tests.rs` (the wallet home,
  and that it is what the crate provisions itself) and `payer_tests.rs` (the payer queue). That
  each call is dispatched once is the contract suite's census check.
- On macOS, the Metal Toolchain checks above.

The suites `tests/test_impl_*` tested the Nim module's procedures and do not run any more.

```bash
nix flake check 'git+file:///path/to/logos-rln-modules?ref=logos-core-module&dir=logos-lez-rln-module/logos_module'
```

### The public-send test

[`live/public-send/`](live/public-send/) runs the real library (the `lez-rln-module` package)
against LEZ's stock sequencer on loopback (`lez-sequencer`). It is not a Nix check: it starts
processes and listens on a port. The test:

1. checks that the module and the test's driver (`driver.c`, LEZ's `core_ffi`) load one
   `core_ffi`, by store path;
2. makes a test account with LEZ's own code;
3. funds it at genesis in a scratch copy of the sequencer's debug config, with a 1 s block
   (logos-lez-rln `dev.sh`'s two edits; the pinned derivations are not touched), and turns the
   metrics exporter off (`"metrics_address": null`): unset, LEZ binds it on 0.0.0.0:9000
   whatever `--listen-address` says (upstream draft 241). Before the first send it checks that
   every socket the sequencer holds is on loopback;
4. starts the module, funds its payer by a public transfer, and checks `check_registry`
   (`not_deployed`), `register_member` (`failed`), the unchanged balance and the home's modes;
5. with the module stopped, sends from the module's own wallet home back to the test account.

Build `driver.c` against the `core-ffi` package (`-I$C/include -L$C/lib -lcore_ffi
-Wl,-rpath,$C/lib`) and `public_send.nim` with the module's `nimble.paths`. Then run:

```bash
LEZ_RLN_MODULE=<lez-rln-module> LEZ_SEQUENCER=<lez-sequencer> LEZ_CORE_FFI=<core-ffi> PUBLIC_SEND_DRIVER=<driver> PUBLIC_SEND_TEST=<public_send> live/public-send/public-send.sh <a new work directory>
```
