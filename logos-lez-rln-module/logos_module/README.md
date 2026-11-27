# lez_rln_module

logos-lez-rln-module's crate (`liblogos_lez_rln_module` 5.1.0, unchanged) as a Logos Core module:
the RLN registry's chain access on LEZ v0.3.1. It reads the registry (roots, Merkle proofs,
memberships, bounds), submits the Register transaction, and holds the wallet that pays for it,
against one LEZ sequencer.

- **Contract:** [`lez_rln_module.cddl`](lez_rln_module.cddl): ten methods, the crate's own, with the
  same names and arguments. Each answers `{ value: <the crate's JSON text> }` or
  `{ failure: { code, ? detail } }`. A value is never past its method's size bound (else
  `too-large`), always one JSON document (else `failed`), and `register_member`'s refusals are
  typed codes. The text's dialect is the one the crate's `.lidl` documents at logos-rln-modules
  `d9f8b3d5`.
- **Configuration:** [`lez_rln_module_configuration.cddl`](lez_rln_module_configuration.cddl):
  `sequencer_url`, `network`, `log`.
- **Placement:** `hosted_dynamic`, in a process of its own. One instance per process lifetime:
  the crate's state is process-wide and its wallet comes up once.

## How it is built

The module is a confined kit module (`lcn-gen kit --confined --async-api`) built against
logos-core-nim's SDK. The crate is linked in as a static library with two additions that are not
upstream's:

- **lcn-rust-shim** (`../../lcn-rust-shim`), standing in for logos-rust-sdk 0.3.0 at the path the
  crate's Cargo.toml names, so neither Cargo.toml nor Cargo.lock changes;
- **the scaffold** (`rust/provider_gen.rs`), placed where the module builder's generator writes
  its own: the generator's dispatch over the shim, and the C entry points the Nim module calls.

A call runs as follows. The kit calls the handler on the module thread. The handler queues the
call on one of the scaffold's lanes and returns a future. A lane is a set of Rust threads: two
workers for `wallet_status` and `use_network`, four for the rest. The crate's handler blocks
there. Its reply is posted back to the module thread through the kit's `lcn_kit_post`, which
completes the future. No Nim code runs on a Rust thread.

```bash
nix build 'git+file:///path/to/logos-rln-modules?ref=logos-core-module&dir=logos-lez-rln-module/logos_module#lez-rln-module' --override-input logos-core-nim 'git+file:///path/to/logos-core-nim?rev=f01756e9f5ed3d06d72095f1f86ef5713e7263dd'
```

| Output | What |
|---|---|
| `lez-rln-module` (default) | `lib/liblogos_lez_rln_module.{dylib,so}`, the contract, the configuration schema and its declaration (`configuration-declaration.cbor`) |
| `lez-rln-module-stub-wallet` | the same library linked with the stub `wallet_ffi`, for the contract suites |
| `lez-rln-crate` | the crate's static library; its 64 tests run in the build |
| `wallet-ffi`, `lez-sequencer` | LEZ v0.3.1's `wallet_ffi` and its standalone sequencer, from our copy of LEZ's recipe (`nix/lez.nix`) |
| `dev-paths` | a `nimble.paths` for a checkout: copy it here, next to `config.nims` |

The library links LEZ's `wallet_ffi` dynamically, loaded through an rpath to the store path it
was linked with.

## macOS: Apple's Metal Toolchain

A macOS build compiles risc0's Metal kernels into `wallet_ffi` and the sequencer, and needs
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
- **The checks** `lez-rln-module-metal-pin-hashed`, `lez-rln-module-wallet-ffi-ours` and
  `lez-rln-module-no-usr-bin` hold the pin to every derivation, check that the library links our
  `wallet_ffi` and not LEZ's own, and check that no build sees `/usr/bin` beyond `/usr/bin/xcrun`.
- **The canonical output.** On macOS the same derivation built twice is not the same bytes:
  `libwallet_ffi.dylib` differs in its `LC_UUID` and the ad-hoc signature over it, and
  `libwallet_ffi.a` differs in its first member header, which records the build user's group.
  The module's own library differs as well, even against one `wallet_ffi`. Nim's C names for the
  module's own types hash the absolute directory the sources were built in, and an unsandboxed
  macOS build runs in a new directory each time (upstream draft 235). A source build is that
  builder's own canonical copy. If it is collected and built again, its hashes change, and a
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

The first start has one manual step:

1. Start lez_rln_module with its state directory.
2. Read the payer: `wallet_status`'s `payer`, or `<state_dir>/wallet-home/payer.json`. The account
   does not exist before that first bring-up, so it cannot be funded in advance.
3. Fund it with a public transfer on the module's chain.
4. Then provision: rln_module's registration calls `register_member`.

Two things to know about the state directory:

- **The payer's key is only there, in plaintext** (`storage.json`), and the file modes are the
  whole protection. The module makes the home 0700, sets its process's file mask to 077 before the
  wallet opens, and tightens any of the home's files with group or other bits to 0600 at every
  start (`payer.json` included).
- **The wallet's recovery phrase is dropped.** The crate creates the wallet without keeping the
  phrase `wallet_ffi` returns (`wallet.rs:1040`), so a lost state directory loses the payer's funds.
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

## The twelve `wallet_ffi` functions

The crate calls twelve of `wallet_ffi`'s 55 exports (`wallet.rs:229-282`), all for public
accounts, none of them a prover:

`wallet_ffi_open`, `wallet_ffi_create_new`, `wallet_ffi_save`, `wallet_ffi_import_public_account`,
`wallet_ffi_create_account_public`, `wallet_ffi_get_account_public`, `wallet_ffi_free_account_data`,
`wallet_ffi_get_balance`, `wallet_ffi_send_generic_public_transaction`,
`wallet_ffi_free_transaction_result`, `wallet_ffi_sync_to_block`,
`wallet_ffi_get_current_block_height`.

A LEZ bump is reviewed against them. The list is a note, not a check. The stub `wallet_ffi`
(`stub/wallet_ffi_stub.c`, the crate's own test transport in C) defines the same twelve, and
`lez-rln-module-stub-names` checks that.

## Limits

- **The wallet's bring-up has no stop flag** (L8). `_destroy` closes the lanes and waits 200 ms.
  A worker still inside a handler, and the bring-up thread, are left to the process's end. Their
  replies are dropped.
- **A cancelled call leaves the crate's handler running.** Its reply is dropped when it comes.
- **Each chain-facing call can take the crate's own time:** up to 30 s waiting for the wallet,
  then the sequencer's read bounds. `register_member` submits and does not wait for inclusion.
- **`register_member` needs a registry deployed on the module's chain, and against one it is not
  yet verified.** The public-send test (below) runs on a chain with no registry: there
  `check_registry` answers `not_deployed`, `register_member` answers `failed`, and nothing is
  spent. The registry call itself, its nonce and the rules for a registration in flight are
  tested only once the plan's N-5d.7 deploys the RLN programs on a local chain.

## Tests

- **Contract suites** (`tests/test_contract_*`) drive the library at `LEZ_RLN_LIBRARY` by path, as
  a Module Host drives it, with logos-core-nim's `logos_sdk/testing/bypath`. Every case runs in a
  child process. Each response is checked against the contract with the SDK's own checker. They
  use the stub-wallet library, and a fake sequencer on loopback for `get_fee_state`.
- **Implementation suites** (`tests/test_impl_*`) link the module's procedures, and the crate
  with the stub wallet: the reply mapping, the wallet home, and the scaffold's entry points.
  `test_impl_crate_home` has the crate provision a home itself, and checks that our
  `wallet_config.json` and `network.json` are the crate's, as JSON.
- Each suite runs under orc, refc and orc with `-d:release`, as `checks.<system>.lez-rln-module-<suite>-<mode>`.

```bash
nix flake check 'git+file:///path/to/logos-rln-modules?ref=logos-core-module&dir=logos-lez-rln-module/logos_module' --override-input logos-core-nim 'git+file:///path/to/logos-core-nim?rev=f01756e9f5ed3d06d72095f1f86ef5713e7263dd'
```

### The public-send test

[`live/public-send/`](live/public-send/) runs the real library (the `lez-rln-module` package)
against LEZ's stock sequencer on loopback (`lez-sequencer`). It is not a Nix check: it starts
processes and listens on a port. The test:

1. checks that the module and the test's driver (`driver.c`, LEZ's `wallet_ffi`) load one
   `wallet_ffi`, by store path;
2. makes a test account with LEZ's own code;
3. funds it at genesis in a scratch copy of the sequencer's debug config, with a 1 s block
   (logos-lez-rln `dev.sh`'s two edits; the pinned derivations are not touched), and turns the
   metrics exporter off (`"metrics_address": null`): unset, LEZ binds it on 0.0.0.0:9000
   whatever `--listen-address` says (upstream draft 241). Before the first send it checks that
   every socket the sequencer holds is on loopback;
4. starts the module, funds its payer by a public transfer, and checks `check_registry`
   (`not_deployed`), `register_member` (`failed`), the unchanged balance and the home's modes;
5. with the module stopped, sends from the module's own wallet home back to the test account.

Build `driver.c` against the `wallet-ffi` package (`-I$W/include -L$W/lib -lwallet_ffi
-Wl,-rpath,$W/lib`) and `public_send.nim` with the module's `nimble.paths`. Then run:

```bash
LEZ_RLN_MODULE=<lez-rln-module> LEZ_SEQUENCER=<lez-sequencer> LEZ_WALLET_FFI=<wallet-ffi> PUBLIC_SEND_DRIVER=<driver> PUBLIC_SEND_TEST=<public_send> live/public-send/public-send.sh <a new work directory>
```
