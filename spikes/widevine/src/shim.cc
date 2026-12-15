// SPDX-License-Identifier: GPL-3.0-only
// Test only: hosts Google's unmodified Widevine CDM through its public interface.
// One lock guards every call into the CDM; host callbacks run inside those calls.
#include "content_decryption_module.h"
#include <dlfcn.h>
#include <chrono>
#include <cstdlib>
#include <cstring>
#include <deque>
#include <mutex>
#include <string>
#include <vector>
using namespace cdm;
namespace {
using Clock = std::chrono::steady_clock;
struct Buf : Buffer {
  std::vector<uint8_t> d; uint32_t n = 0;
  explicit Buf(uint32_t c) : d(c) {}
  void Destroy() override { delete this; }
  uint32_t Capacity() const override { return d.size(); }
  uint8_t* Data() override { return d.data(); }
  void SetSize(uint32_t s) override { n = s; }
  uint32_t Size() const override { return n; }
};
struct Block : DecryptedBlock {
  Buffer* b = nullptr; int64_t t = 0;
  ~Block() { if (b) b->Destroy(); }
  void SetDecryptedBuffer(Buffer* x) override { if (b && b != x) b->Destroy(); b = x; }
  Buffer* DecryptedBuffer() override { return b; }
  void SetTimestamp(int64_t x) override { t = x; }
  int64_t Timestamp() const override { return t; }
};
struct Event { int kind; int a; std::string session, data; };
struct Timer { Clock::time_point at; void* ctx; };
std::recursive_mutex mu; std::deque<Event> events; std::vector<Timer> timers;
ContentDecryptionModule_11* cdm_ = nullptr; void* lib = nullptr; bool want_output_query = false;
void push(int k, int a, std::string s = {}, std::string d = {}) { events.push_back({k, a, std::move(s), std::move(d)}); }
// kinds: 1 init, 2 session, 3 resolved, 4 rejected, 5 message, 6 keys, 7 expiry, 8 closed, 9 note
struct H : Host_11 {
  Buffer* Allocate(uint32_t c) override { return new Buf(c); }
  void SetTimer(int64_t ms, void* c) override { timers.push_back({Clock::now() + std::chrono::milliseconds(ms), c}); }
  Time GetCurrentWallTime() override { return std::chrono::duration<double>(std::chrono::system_clock::now().time_since_epoch()).count(); }
  void OnInitialized(bool ok) override { push(1, ok); }
  void OnResolveKeyStatusPromise(uint32_t, KeyStatus s) override { push(3, s); }
  void OnResolveNewSessionPromise(uint32_t p, const char* s, uint32_t n) override { push(2, p, std::string(s, n)); }
  void OnResolvePromise(uint32_t p) override { push(3, p); }
  void OnRejectPromise(uint32_t p, Exception, uint32_t code, const char* m, uint32_t n) override { push(4, p, std::to_string(code), std::string(m ? m : "", m ? n : 0)); }
  void OnSessionMessage(const char* s, uint32_t n, MessageType t, const char* m, uint32_t k) override { push(5, t, std::string(s, n), std::string(m, k)); }
  void OnSessionKeysChange(const char* s, uint32_t n, bool, const KeyInformation* k, uint32_t c) override {
    std::string d; for (uint32_t i = 0; i < c; i++) d += char('0' + k[i].status);
    push(6, c, std::string(s, n), d); }
  void OnExpirationChange(const char* s, uint32_t n, Time t) override { push(7, 0, std::string(s, n), std::to_string(t)); }
  void OnSessionClosed(const char* s, uint32_t n) override { push(8, 0, std::string(s, n)); }
  void SendPlatformChallenge(const char*, uint32_t, const char*, uint32_t) override { push(9, 1, {}, "platform challenge asked (not answered)"); }
  void EnableOutputProtection(uint32_t m) override { push(9, m, {}, "output protection asked"); }
  void QueryOutputProtectionStatus() override { push(9, 2, {}, "output protection status asked"); want_output_query = true; }
  void OnDeferredInitializationDone(StreamType, Status) override {}
  FileIO* CreateFileIO(FileIOClient*) override { push(9, 3, {}, "file storage asked (refused)"); return nullptr; }
  void RequestStorageId(uint32_t) override { push(9, 4, {}, "storage id asked (not answered)"); }
  void ReportMetrics(MetricName, uint64_t) override {}
} host;
void* get_host(int v, void*) { return v == 11 ? static_cast<Host_11*>(&host) : nullptr; }
void answer_output_query() {
  // Honest answer: this program does not know the state of the link, so the query fails.
  if (want_output_query) { want_output_query = false; cdm_->OnQueryOutputProtectionStatus(kQueryFailed, 0, 0); }
}
}  // namespace
extern "C" {
int wv_open(const char* path, char* ver, uint32_t cap) {
  std::lock_guard<std::recursive_mutex> l(mu);
  lib = dlopen(path, RTLD_NOW | RTLD_LOCAL);
  if (!lib) { snprintf(ver, cap, "%s", dlerror()); return 1; }
  auto init = (void (*)())dlsym(lib, "InitializeCdmModule_4");
  auto create = (void* (*)(int, const char*, uint32_t, GetCdmHostFunc, void*))dlsym(lib, "CreateCdmInstance");
  auto version = (const char* (*)())dlsym(lib, "GetCdmVersion");
  if (!init || !create || !version) return 2;
  init(); snprintf(ver, cap, "%s", version());
  const char ks[] = "com.widevine.alpha";
  cdm_ = (ContentDecryptionModule_11*)create(11, ks, sizeof ks - 1, get_host, nullptr);
  if (!cdm_) return 3;
  cdm_->Initialize(false, false, false);
  return 0;
}
void wv_session(uint32_t promise, const uint8_t* pssh, uint32_t n) {
  std::lock_guard<std::recursive_mutex> l(mu);
  cdm_->CreateSessionAndGenerateRequest(promise, kTemporary, kCenc, pssh, n); answer_output_query(); }
void wv_update(uint32_t promise, const char* s, uint32_t sn, const uint8_t* r, uint32_t rn) {
  std::lock_guard<std::recursive_mutex> l(mu);
  cdm_->UpdateSession(promise, s, sn, r, rn); answer_output_query(); }
void wv_tick() {
  std::lock_guard<std::recursive_mutex> l(mu);
  if (!cdm_) return;
  auto now = Clock::now(); std::vector<void*> due;
  for (size_t i = 0; i < timers.size();) { if (timers[i].at <= now) { due.push_back(timers[i].ctx); timers.erase(timers.begin() + i); } else i++; }
  for (void* c : due) cdm_->TimerExpired(c);
  answer_output_query(); }
// Returns the kind of the next event, or 0. The strings are copied into the caller's buffers.
int wv_event(int* a, char* s, uint32_t* sn, uint8_t* d, uint32_t* dn) {
  std::lock_guard<std::recursive_mutex> l(mu);
  if (events.empty()) return 0;
  Event e = std::move(events.front()); events.pop_front();
  *a = e.a; *sn = std::min<size_t>(*sn, e.session.size()); memcpy(s, e.session.data(), *sn);
  *dn = std::min<size_t>(*dn, e.data.size()); memcpy(d, e.data.data(), *dn); return e.kind; }
// Decrypts in place. Returns the CDM's Status, or 100 when the size differs.
int wv_decrypt(uint8_t* data, uint32_t n, const uint8_t* kid, const uint8_t* iv16, const uint32_t* sub, uint32_t subs, int cbcs, uint32_t crypt, uint32_t skip, int64_t ts) {
  std::lock_guard<std::recursive_mutex> l(mu);
  std::vector<SubsampleEntry> e(subs);
  for (uint32_t i = 0; i < subs; i++) { e[i].clear_bytes = sub[2 * i]; e[i].cipher_bytes = sub[2 * i + 1]; }
  InputBuffer_2 in; memset((void*)&in, 0, sizeof in);
  in.data = data; in.data_size = n; in.encryption_scheme = cbcs ? EncryptionScheme::kCbcs : EncryptionScheme::kCenc;
  in.key_id = kid; in.key_id_size = 16; in.iv = iv16; in.iv_size = 16;
  in.subsamples = subs ? e.data() : nullptr; in.num_subsamples = subs;
  in.pattern.crypt_byte_block = crypt; in.pattern.skip_byte_block = skip; in.timestamp = ts;
  Block out; Status st = cdm_->Decrypt(in, &out);
  if (st != kSuccess) return st;
  if (!out.b || out.b->Size() != n) return 100;
  memcpy(data, out.b->Data(), n); return 0; }
void wv_close() {
  std::lock_guard<std::recursive_mutex> l(mu);
  if (cdm_) { cdm_->Destroy(); cdm_ = nullptr; }
  if (lib) { auto f = (void (*)())dlsym(lib, "DeinitializeCdmModule"); if (f) f(); } }
}
