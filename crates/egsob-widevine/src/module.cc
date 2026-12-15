// SPDX-License-Identifier: GPL-3.0-only
// The C functions that the Rust side calls: they load Google's Widevine module and pass calls
// on to it, one at a time. There is one module per process.
#include <dlfcn.h>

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

}  // extern "C"
