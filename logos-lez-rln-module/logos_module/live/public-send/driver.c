/* lez_rln_module's public-send test: the test's own wallet, through LEZ's core_ffi (the same
 * build the module links; public-send.sh checks the store path). LEZ's code makes the key and
 * the account id, as logos-lez-rln's mint_payer does; nothing here derives either.
 *
 *   driver new <home> <sequencer_url>       a wallet with one public account: prints "<hex> <base58> <initial_key_hex66>"
 *   driver balance <home> <account hex>     the account's public balance, in decimal
 *   driver send <home> <from hex> <to hex> <amount>
 *                                           a public transfer, signed by <home>'s wallet
 *
 * <home> holds wallet_config.json and storage.json. `new` writes the config in the crate's own
 * shape (wallet.rs `wallet_config_json`), with the 10 M gas limit. The wallet's recovery phrase
 * is freed unprinted. Exit 0 on success; errors go to stderr. [IMPL] */
#include <errno.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>

#include "core_ffi.h"

typedef unsigned __int128 u128;

static char config_path[4096], storage_path[4096];

static void paths(const char *home) {
  snprintf(config_path, sizeof config_path, "%s/wallet_config.json", home);
  snprintf(storage_path, sizeof storage_path, "%s/storage.json", home);
}

static int fail(const char *what, int code) {
  fprintf(stderr, "driver: %s failed (%d)\n", what, code);
  return 1;
}

static bool parse_hex(const char *s, FfiBytes32 *out) {
  if (strlen(s) != 64) return false;
  for (int i = 0; i < 32; i++) {
    unsigned v;
    if (sscanf(s + 2 * i, "%2x", &v) != 1) return false;
    out->data[i] = (uint8_t)v;
  }
  return true;
}

static void print_hex(const FfiBytes32 *id) {
  for (int i = 0; i < 32; i++) printf("%02x", id->data[i]);
}

static bool parse_u128(const char *s, u128 *out) {
  u128 v = 0;
  if (!*s) return false;
  for (; *s; s++) {
    if (*s < '0' || *s > '9') return false;
    u128 next = v * 10 + (u128)(*s - '0');
    if (next / 10 != v) return false;
    v = next;
  }
  *out = v;
  return true;
}

static void print_u128(u128 v) {
  char buf[48];
  int n = 0;
  do {
    buf[n++] = (char)('0' + (int)(v % 10));
    v /= 10;
  } while (v);
  while (n) putchar(buf[--n]);
}

static void to_le(u128 v, uint8_t out[16]) {
  for (int i = 0; i < 16; i++) out[i] = (uint8_t)(v >> (8 * i));
}

static u128 from_le(const uint8_t in[16]) {
  u128 v = 0;
  for (int i = 15; i >= 0; i--) v = (v << 8) | in[i];
  return v;
}

static int cmd_new(const char *home, const char *url) {
  if (mkdir(home, 0700) != 0 && errno != EEXIST) return fail("mkdir", errno);
  FILE *f = fopen(config_path, "wx");
  if (!f) return fail("create wallet_config.json", errno);
  fprintf(f,
          "{\"gas_limit\":10000000,"
          "\"multi_sequencer_client_config\":{\"calibration_limit\":3,\"distribution_limit\":1},"
          "\"seq_block_poll_max_amount\":100,\"seq_poll_max_retries\":10,"
          "\"seq_poll_timeout\":\"30s\",\"seq_tx_poll_max_blocks\":15,"
          "\"sequencer\":{\"sequencer_addr\":\"%s\"},\"sequencer_addr\":\"%s\","
          "\"sequencers\":[{\"sequencer_addr\":\"%s\"}]}",
          url, url, url);
  fclose(f);
  FfiCreateWalletOutput w = wallet_ffi_create_new(config_path, storage_path, "", NULL);
  if (w.mnemonic) {
    memset(w.mnemonic, 0, strlen(w.mnemonic));
    primitives_ffi_free_cstring(w.mnemonic);
  }
  if (!w.wallet) return fail("wallet_ffi_create_new", -1);
  FfiBytes32 id;
  enum FfiOperationError rc = wallet_ffi_create_account_public(w.wallet, &id);
  if (rc != FfiOperationError_Success) return fail("wallet_ffi_create_account_public", (int)rc);
  rc = wallet_ffi_save(w.wallet);
  if (rc != FfiOperationError_Success) return fail("wallet_ffi_save", (int)rc);
  struct FfiSigningKeyState init_key;
  rc = wallet_ffi_get_public_account_initial_key(w.wallet, &id, &init_key);
  if (rc != FfiOperationError_Success) {
    return fail("wallet_ffi_get_public_account_initial_key", (int)rc);
  }
  char *b58 = wallet_ffi_account_id_to_base58(&id);
  if (!b58) return fail("wallet_ffi_account_id_to_base58", -1);
  print_hex(&id);
  printf(" %s %02x", b58, (unsigned)init_key.key_type & 0xffU);
  print_hex(&init_key.key_commitment);
  putchar('\n');
  primitives_ffi_free_cstring(b58);
  wallet_ffi_destroy(w.wallet);
  return 0;
}

static WalletHandle *open_home(void) {
  WalletHandle *h = NULL;
  enum FfiOperationError rc = wallet_ffi_open(config_path, storage_path, NULL, "", &h);
  if (rc != FfiOperationError_Success || !h) {
    fprintf(stderr, "driver: wallet_ffi_open %s failed (%d)\n", storage_path, (int)rc);
    return NULL;
  }
  return h;
}

static int cmd_balance(const char *hex) {
  FfiBytes32 id;
  if (!parse_hex(hex, &id)) return fail("account hex", -1);
  WalletHandle *h = open_home();
  if (!h) return 1;
  uint8_t le[16];
  enum FfiOperationError rc = wallet_ffi_get_balance(h, &id, true, &le);
  if (rc != FfiOperationError_Success) return fail("wallet_ffi_get_balance", (int)rc);
  print_u128(from_le(le));
  putchar('\n');
  wallet_ffi_destroy(h);
  return 0;
}

static int cmd_send(const char *from_hex, const char *to_hex, const char *amount_s) {
  FfiBytes32 from, to;
  u128 amount;
  if (!parse_hex(from_hex, &from) || !parse_hex(to_hex, &to)) return fail("account hex", -1);
  if (!parse_u128(amount_s, &amount)) return fail("amount", -1);
  WalletHandle *h = open_home();
  if (!h) return 1;
  uint8_t le[16];
  to_le(amount, le);
  FfiTransferResult r = {0};
  enum FfiOperationError rc =
      wallet_ffi_transfer_public(h, &from, &to, (const uint8_t (*)[16])&le, &r);
  if (rc != FfiOperationError_Success) return fail("wallet_ffi_transfer_public", (int)rc);
  printf("%s %s\n", r.success ? "sent" : "refused", r.tx_hash ? r.tx_hash : "-");
  bool ok = r.success;
  wallet_ffi_free_transfer_result(&r);
  rc = wallet_ffi_save(h);
  wallet_ffi_destroy(h);
  if (rc != FfiOperationError_Success) return fail("wallet_ffi_save", (int)rc);
  return ok ? 0 : 1;
}

int main(int argc, char **argv) {
  umask(077);
  if (argc >= 4 && strcmp(argv[1], "new") == 0) {
    paths(argv[2]);
    return cmd_new(argv[2], argv[3]);
  }
  if (argc >= 4 && strcmp(argv[1], "balance") == 0) {
    paths(argv[2]);
    return cmd_balance(argv[3]);
  }
  if (argc >= 6 && strcmp(argv[1], "send") == 0) {
    paths(argv[2]);
    return cmd_send(argv[3], argv[4], argv[5]);
  }
  fprintf(stderr,
          "usage: driver new <home> <url> | balance <home> <hex> | send <home> <from> <to> <amount>\n");
  return 2;
}
