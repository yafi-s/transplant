// Hashes, authenticated ciphers and RSA signatures with OpenSSL's assembly. Prints a chained hash.
#include <openssl/evp.h>
#include <openssl/pem.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static unsigned char buf[65536], out[65536 + 64], h[64]; static EVP_PKEY *key;
static void aead(const EVP_CIPHER *c, int n) { EVP_CIPHER_CTX *x = EVP_CIPHER_CTX_new(); int l, f; if (EVP_EncryptInit_ex(x, c, 0, h, h + 32) != 1 || EVP_EncryptUpdate(x, out, &l, buf, n) != 1 || EVP_EncryptFinal_ex(x, out + l, &f) != 1) exit(3); EVP_CIPHER_CTX_ctrl(x, EVP_CTRL_AEAD_GET_TAG, 16, out + l + f); EVP_CIPHER_CTX_free(x); memcpy(buf, out, n); for (int i = 0; i < 16; i++) h[i] ^= out[l + f + i]; }
static void dig(const EVP_MD *m) { unsigned n; unsigned char d[64]; EVP_MD_CTX *x = EVP_MD_CTX_new(); EVP_DigestInit_ex(x, m, 0); EVP_DigestUpdate(x, h, 64); EVP_DigestUpdate(x, buf, sizeof buf); EVP_DigestFinal_ex(x, d, &n); EVP_MD_CTX_free(x); for (unsigned i = 0; i < 64; i++) h[i] = h[i] * 3 ^ d[i % n]; }
int main(int c, char **v) {
  FILE *f = fopen(v[1], "r"); if (!f || !(key = PEM_read_PrivateKey(f, 0, 0, 0))) return 2; fclose(f); setvbuf(stdout, 0, _IOLBF, 0);
  for (long i = 0;; i++) {
    aead(EVP_aes_256_gcm(), 65536 - i % 100); aead(EVP_chacha20_poly1305(), 65536 - i % 333); dig(EVP_sha256()); dig(EVP_sha512()); dig(EVP_sha3_256());
    EVP_MD_CTX *x = EVP_MD_CTX_new(); size_t n = 512; unsigned char s[512]; if (EVP_DigestSignInit(x, 0, EVP_sha256(), 0, key) != 1 || EVP_DigestSign(x, s, &n, h, 64) != 1) return 4; EVP_MD_CTX_free(x); for (size_t j = 0; j < n; j++) h[j % 64] ^= s[j] + (h[(j + 1) % 64] >> 1);
    printf("%ld ", i); for (int j = 0; j < 8; j++) printf("%02x", h[j]); printf("\n");
  }
}
