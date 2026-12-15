// SPDX-License-Identifier: GPL-3.0-only
// The C functions that the Rust side calls: they load Google's Widevine module and pass calls
// on to it, one at a time. There is one module per process.
#include <dlfcn.h>

#include <algorithm>
#include <cstring>
#include <mutex>

#include "host.h"

namespace {

using Module = cdm::ContentDecryptionModule_11;

std::mutex lock;
egsob::Host host;
Module* module = nullptr;

void* GetHost(int version, void*) {
  return version == cdm::Host_11::kVersion ? static_cast<cdm::Host_11*>(&host) : nullptr;
}

// What must happen after every call: this box does not know whether the TV link is
// protected, and says so.
void AfterCall() {
  if (!host.asks_output_protection) return;
  host.asks_output_protection = false;
  module->OnQueryOutputProtectionStatus(cdm::kQueryFailed, 0, 0);
}

// Copies `from` to the `size` bytes at `to`, where `size` then becomes the full length.
template <typename Byte>
void CopyOut(const std::string& from, Byte* to, uint32_t* size) {
  std::memcpy(to, from.data(), std::min<size_t>(from.size(), *size));
  *size = static_cast<uint32_t>(from.size());
}

}  // namespace

extern "C" {

// Loads the module at `path`: 0 when it worked, else the step that failed.
int32_t egsob_wv_open(const char* path) {
  const std::lock_guard<std::mutex> guard(lock);
  if (module != nullptr) return 1;
  void* library = dlopen(path, RTLD_NOW | RTLD_LOCAL);
  if (library == nullptr) return 2;
  const auto initialize = reinterpret_cast<void (*)()>(dlsym(library, "InitializeCdmModule_4"));
  const auto create = reinterpret_cast<void* (*)(int, const char*, uint32_t, GetCdmHostFunc, void*)>(
      dlsym(library, "CreateCdmInstance"));
  if (initialize == nullptr || create == nullptr) return 3;
  initialize();
  const std::string system = "com.widevine.alpha";
  module = static_cast<Module*>(
      create(Module::kVersion, system.data(), static_cast<uint32_t>(system.size()), GetHost, nullptr));
  if (module == nullptr) return 4;
  module->Initialize(false, false, false);
  AfterCall();
  return 0;
}

void egsob_wv_create_session(uint32_t promise, const uint8_t* pssh, uint32_t size) {
  const std::lock_guard<std::mutex> guard(lock);
  module->CreateSessionAndGenerateRequest(promise, cdm::kTemporary, cdm::kCenc, pssh, size);
  AfterCall();
}

void egsob_wv_update_session(uint32_t promise, const char* session, uint32_t session_size,
                             const uint8_t* answer, uint32_t size) {
  const std::lock_guard<std::mutex> guard(lock);
  module->UpdateSession(promise, session, session_size, answer, size);
  AfterCall();
}

void egsob_wv_close_session(uint32_t promise, const char* session, uint32_t size) {
  const std::lock_guard<std::mutex> guard(lock);
  module->CloseSession(promise, session, size);
  AfterCall();
}

void egsob_wv_run_timers() {
  const std::lock_guard<std::mutex> guard(lock);
  for (void* context : host.DueTimers()) module->TimerExpired(context);
  AfterCall();
}

// The kind of the next event, or 0 when there is none.
int32_t egsob_wv_next_event(uint32_t* number, char* session, uint32_t* session_size,
                            uint8_t* data, uint32_t* size) {
  const std::lock_guard<std::mutex> guard(lock);
  if (host.events.empty()) return 0;
  const egsob::Event event = std::move(host.events.front());
  host.events.pop_front();
  *number = event.number;
  CopyOut(event.session, session, session_size);
  CopyOut(event.data, data, size);
  return static_cast<int32_t>(event.kind);
}

// Decrypts `data` in place. `parts` holds `part_count` pairs of clear and encrypted lengths.
// Returns the module's status (0: done), or -1 when it gave back another size.
int32_t egsob_wv_decrypt(uint8_t* data, uint32_t size, const uint8_t* key_id, const uint8_t* iv,
                         const uint32_t* parts, uint32_t part_count, bool cbcs, uint32_t crypt,
                         uint32_t skip) {
  std::vector<cdm::SubsampleEntry> subsamples(part_count);
  for (uint32_t part = 0; part < part_count; ++part) {
    subsamples[part] = {parts[2 * part], parts[2 * part + 1]};
  }
  cdm::InputBuffer_2 input = {};
  input.data = data;
  input.data_size = size;
  input.encryption_scheme = cbcs ? cdm::EncryptionScheme::kCbcs : cdm::EncryptionScheme::kCenc;
  input.key_id = key_id;
  input.key_id_size = 16;
  input.iv = iv;
  input.iv_size = 16;
  input.subsamples = subsamples.data();
  input.num_subsamples = part_count;
  input.pattern = {crypt, skip};
  egsob::Decrypted output;
  const std::lock_guard<std::mutex> guard(lock);
  const cdm::Status status = module->Decrypt(input, &output);
  if (status != cdm::kSuccess) return static_cast<int32_t>(status);
  cdm::Buffer* clear = output.DecryptedBuffer();
  if (clear == nullptr || clear->Size() != size) return -1;
  std::memcpy(data, clear->Data(), size);
  return 0;
}

}  // extern "C"
