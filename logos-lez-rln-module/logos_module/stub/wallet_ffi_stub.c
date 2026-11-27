/* A "no wallet" wallet_ffi for lez_rln_module's contract suites (plan §8: "lez with the
 * library built against a stub wallet_ffi (the crate's own stub)") [IMPL].
 *
 * The crate's own test transport (rust-lib/src/wallet.rs, `wallet_ffi_test_transport`, at
 * logos-rln-modules d9f8b3d5) in C: the twelve names the crate imports, each answering
 * WALLET_NOT_INITIALIZED (3), the constructors handing back null and the frees doing nothing.
 * Built as its own `libwallet_ffi` with the real one's install name, so the module library
 * under test is linked exactly as the real build links it and only the library it finds at
 * load time differs. `stub-names` checks that these names are the crate's `extern "C"` block.
 *
 * The struct layouts are the crate's `#[repr(C)]` ones (wallet.rs:119-226); only their
 * pointers cross here, but `CreateWalletOutput` is returned by value. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#define NO_WALLET 3

typedef void WalletHandle;
typedef struct { uint8_t data[32]; } Bytes32;
typedef struct Account Account;
typedef struct AccountMention AccountMention;
typedef struct TransactionResult TransactionResult;
typedef struct { WalletHandle *wallet; char *mnemonic; } CreateWalletOutput;

WalletHandle *wallet_ffi_open(const char *config_path, const char *storage_path) {
  (void)config_path; (void)storage_path;
  return NULL;
}

CreateWalletOutput wallet_ffi_create_new(const char *config_path, const char *storage_path,
                                         const char *password) {
  (void)config_path; (void)storage_path; (void)password;
  CreateWalletOutput out = {NULL, NULL};
  return out;
}

int32_t wallet_ffi_save(WalletHandle *h) { (void)h; return NO_WALLET; }

int32_t wallet_ffi_import_public_account(WalletHandle *h, const char *private_key_hex) {
  (void)h; (void)private_key_hex;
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

int32_t wallet_ffi_send_generic_public_transaction(
    WalletHandle *h, const AccountMention *account_mentions, size_t account_mentions_size,
    const uint8_t *instruction_data, size_t instruction_data_size, Bytes32 program_account_id,
    const Bytes32 *payer, TransactionResult *out_result) {
  (void)h; (void)account_mentions; (void)account_mentions_size; (void)instruction_data;
  (void)instruction_data_size; (void)program_account_id; (void)payer; (void)out_result;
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
