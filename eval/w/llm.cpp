// Greedy text generation with llama.cpp. Each line: prompt number, 24 token ids, hash of every logit seen (bit patterns).
#include "ggml-backend.h"
#include "llama.h"
#include <cstdio>
#include <cstdint>
#include <string>
#include <vector>
int main(int argc, char **argv) {
  llama_log_set([](ggml_log_level l, const char *t, void *) { if (l >= GGML_LOG_LEVEL_WARN) fputs(t, stderr); }, nullptr); ggml_backend_load_all_from_path(argv[2]);
  llama_model *m = llama_model_load_from_file(argv[1], llama_model_default_params()); if (!m) return 2; const llama_vocab *v = llama_model_get_vocab(m); int nv = llama_vocab_n_tokens(v);
  auto cp = llama_context_default_params(); cp.n_ctx = 256; cp.n_batch = 256; cp.n_threads = cp.n_threads_batch = 2; llama_context *c = llama_init_from_model(m, cp); if (!c) return 3; uint64_t h = 0xcbf29ce484222325u;
  const char *topic[] = {"rivers", "a small robot", "the moon", "old maps", "bread", "winter", "a lighthouse", "numbers"};
  for (long i = 0;; i++) {
    std::string p = "Story number " + std::to_string(i) + " is about " + topic[i % 8] + ". Once upon a time"; std::vector<llama_token> t(64); int n = llama_tokenize(v, p.c_str(), p.size(), t.data(), t.size(), true, true); if (n < 0) return 4; t.resize(n);
    llama_memory_clear(llama_get_memory(c), true); printf("%ld", i); llama_token next;
    for (int k = 0; k < 24; k++) {
      if (llama_decode(c, llama_batch_get_one(k ? &next : t.data(), k ? 1 : n))) return 5; const float *g = llama_get_logits_ith(c, -1); int b = 0; for (int j = 0; j < nv; j++) { if (g[j] > g[b]) b = j; uint32_t u; __builtin_memcpy(&u, g + j, 4); h = (h ^ u) * 0x100000001b3u; }
      next = b; printf(" %d", b);
    }
    printf(" %016lx\n", h); fflush(stdout);
  }
}
