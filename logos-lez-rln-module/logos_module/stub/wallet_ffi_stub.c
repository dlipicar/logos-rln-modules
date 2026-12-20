/* A "no wallet" core_ffi for lez_rln_module's contract suites (plan §8: "lez with the
 * library built against a stub core_ffi (the crate's own stub)") [IMPL].
 *
 * The crate's own test transport (rust-lib/src/wallet.rs, `wallet_ffi_test_transport`, at
 * upstream v6.3.2 / 6690cc60) in C: the fourteen names the crate imports (13 `wallet_ffi_*` +
 * `primitives_ffi_free_cstring`), each answering WALLET_NOT_INITIALIZED (5), `create_new` handing
 * back null and the frees doing nothing. Built as its own `libcore_ffi` with the real one's
 * install name/soname, so the module library under test is linked exactly as the real build links
 * it and only the library it finds at load time differs. `stub-names` checks that these names are
 * the crate's `extern "C"` block.
 *
 * The struct layouts are the crate's `#[repr(C)]` ones (wallet.rs `mod ffi`); only their pointers
 * cross here, except `CreateWalletOutput` which is returned by value. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#define NO_WALLET 5

typedef void WalletHandle;
typedef struct { uint8_t data[32]; } Bytes32;
typedef struct { uint8_t data[16]; } U128;
typedef struct {
  Bytes32 program;
  const uint8_t *data;
  size_t data_len;
} ActorState;
typedef struct {
  const ActorState *actor_states;
  size_t actor_states_len;
  U128 nonce;
} Account;
typedef struct {
  int32_t key_type;
  Bytes32 key_commitment;
} SigningKeyState;
typedef struct AccountMention AccountMention;
typedef struct TransactionResult TransactionResult;
typedef struct { WalletHandle *wallet; char *mnemonic; } CreateWalletOutput;

int32_t wallet_ffi_open(const char *config_path, const char *storage_path,
                        const void *sequencer, const char *password,
                        WalletHandle **out_handle) {
  (void)config_path; (void)storage_path; (void)sequencer; (void)password;
  if (out_handle) *out_handle = NULL;
  return NO_WALLET;
}

CreateWalletOutput wallet_ffi_create_new(const char *config_path, const char *storage_path,
                                         const char *password, const void *sequencer) {
  (void)config_path; (void)storage_path; (void)password; (void)sequencer;
  CreateWalletOutput out = {NULL, NULL};
  return out;
}

int32_t wallet_ffi_save(WalletHandle *h) { (void)h; return NO_WALLET; }

int32_t wallet_ffi_import_public_account(WalletHandle *h, const char *secret_hex) {
  (void)h; (void)secret_hex;
  return NO_WALLET;
}

int32_t wallet_ffi_create_account_public(WalletHandle *h, Bytes32 *out_account_id) {
  (void)h; (void)out_account_id;
  return NO_WALLET;
}

int32_t wallet_ffi_get_account_public(WalletHandle *h, const Bytes32 *account_id,
                                      Account *out_account) {
  (void)h; (void)account_id; (void)out_account;
  return NO_WALLET;
}

void wallet_ffi_free_account_data(Account *account) { (void)account; }

int32_t wallet_ffi_get_balance(WalletHandle *h, const Bytes32 *account_id, bool is_public,
                               uint8_t (*out_balance)[16]) {
  (void)h; (void)account_id; (void)is_public; (void)out_balance;
  return NO_WALLET;
}

int32_t wallet_ffi_get_public_account_initial_key(WalletHandle *h, const Bytes32 *account_id,
                                                  SigningKeyState *out_initial_key) {
  (void)h; (void)account_id; (void)out_initial_key;
  return NO_WALLET;
}

int32_t wallet_ffi_send_generic_public_transaction(
    WalletHandle *h, const AccountMention *account_mentions, size_t account_mentions_size,
    size_t root_mention, const uint8_t *message, size_t message_size,
    const Bytes32 *payer, TransactionResult *out_result) {
  (void)h; (void)account_mentions; (void)account_mentions_size; (void)root_mention;
  (void)message; (void)message_size; (void)payer; (void)out_result;
  return NO_WALLET;
}

void wallet_ffi_free_transaction_result(TransactionResult *result) { (void)result; }

int32_t wallet_ffi_sync_to_block(WalletHandle *h, uint64_t block_id) {
  (void)h; (void)block_id;
  return NO_WALLET;
}

int32_t wallet_ffi_get_current_block_height(WalletHandle *h, uint64_t *out_block_height) {
  (void)h; (void)out_block_height;
  return NO_WALLET;
}

void primitives_ffi_free_cstring(char *block) { (void)block; }
