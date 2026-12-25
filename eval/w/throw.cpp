// Constructed: C++ exceptions thrown through functions full of AVX-512 code, from callbacks, constructors and nested handlers, in two threads. The unwinder has
// to find its way through whatever replaces those functions. One chained hash per line.
#include <cstdint>
#include <cstdio>
#include <functional>
#include <stdexcept>
#include <string>
#include <thread>
#include <vector>
#define V __attribute__((noinline, target_clones("arch=x86-64-v4", "arch=x86-64-v3", "default")))
struct Bad : std::runtime_error { uint64_t v; Bad(uint64_t v) : std::runtime_error("bad " + std::to_string(v)), v(v) {} };
struct Guard { uint64_t &h; uint64_t k; Guard(uint64_t &h, uint64_t k) : h(h), k(k) {} ~Guard() { h = (h ^ k) * 0x100000001b3u; } };   // runs while the stack unwinds
typedef std::vector<uint32_t> Vec; typedef std::function<void(uint64_t)> Fn;
V uint64_t mix(Vec &a, const Vec &b, uint32_t k, const Fn &f) {   // live vector values across a call that may throw
  uint64_t s = 0; Guard g(s, k); for (size_t r = 0; r < 4; r++) { for (size_t i = 0; i < a.size(); i++) a[i] = (a[i] ^ b[i]) * 31 + (b[i] >> 3) + k; for (uint32_t x : a) s += x; f(s); for (size_t i = 0; i < a.size(); i++) a[i] += (uint32_t)s; }
  return s;
}
V double fl(std::vector<double> &x, uint32_t k, const Fn &f) { double s = 0; for (auto &v : x) v = v * 0.75 + k % 7; for (auto &v : x) s += v > 3 ? v : -v; f((uint64_t)(int64_t)(s * 16)); for (auto &v : x) v = v < 1 ? v + 2 : v - 0.5; return s; }
V uint64_t deep(int n, Vec &a, const Vec &b, uint64_t &h, const Fn &f) {
  Guard g(h, n + 1); uint32_t t[64]; for (int i = 0; i < 64; i++) t[i] = a[(i + n) % a.size()] * 3 + b[i]; uint64_t s = 0; for (uint32_t x : t) s ^= x;
  if (!n) { mix(a, b, (uint32_t)s, f); return s; }
  try { return s + deep(n - 1, a, b, h, f); } catch (Bad &e) { h ^= e.v + s; if (n % 3 == 0) throw Bad(e.v * 7 + n); if (n % 3 == 1) throw; return e.v ^ s; }
}
static uint64_t work(uint64_t i, int id, Vec &a, Vec &b, std::vector<double> &x) {
  uint64_t h = i * 0x9E3779B97F4A7C15u + id; int caught = 0;
  for (int j = 0; j < 40; j++) {
    Fn f = [&](uint64_t s) { if ((s + j) % 3 == 0) throw Bad(s); if ((s + j) % 11 == 5) { std::vector<int> v(3); v.at(s % 5 + 3); } h += s; };
    try { h ^= mix(a, b, (uint32_t)(i + j), f); h ^= (uint64_t)(int64_t)(fl(x, (uint32_t)(i + j), f) * 256); h ^= deep(j % 7, a, b, h, f); }
    catch (const Bad &e) { h = (h ^ e.v) * 31 + e.what()[4]; caught++; } catch (const std::out_of_range &) { h = h * 33 + 1; caught++; }
  }
  return h * 1000003 + caught;
}
int main() {
  Vec a[2], b[2]; std::vector<double> x[2]; for (int t = 0; t < 2; t++) for (uint32_t i = 0; i < 1000; i++) { a[t].push_back(i * 2654435761u + t); b[t].push_back(i * i + 7 * t); x[t].push_back(i * 0.01 + t); }
  uint64_t h = 1; for (uint64_t i = 0;; i++) { uint64_t r[2]; std::thread w([&] { r[1] = work(i, 1, a[1], b[1], x[1]); }); r[0] = work(i, 0, a[0], b[0], x[0]); w.join(); h = (h ^ r[0]) * 0x100000001b3u; h = (h ^ r[1]) * 0x100000001b3u; printf("%lu %016lx\n", i, h); fflush(stdout); }
}
