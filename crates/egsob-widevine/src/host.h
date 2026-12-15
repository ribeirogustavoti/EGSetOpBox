// SPDX-License-Identifier: GPL-3.0-only
// What Google's Widevine module asks of the program that hosts it (Chat Master D-350): memory,
// timers and the time. What it tells is queued as events. The module calls these only while
// it is being called, so the lock around those calls (module.cc) covers everything here.
#pragma once

#include <chrono>
#include <cstdint>
#include <deque>
#include <string>
#include <vector>

#include "content_decryption_module.h"

namespace egsob {

using Clock = std::chrono::steady_clock;

// The Rust side reads these numbers (`event` in module.rs).
enum class Kind : int32_t {
  kInitialized = 1,  // number: 1 when it worked
  kSession = 2,      // number: the promise; session: its id
  kRejected = 3,     // number: the promise; data: the reason
  kMessage = 4,      // session; data: what the licence server must get
  kKeys = 5,         // session; number: how many keys are usable
  kNote = 6,         // data: something the module asked for that is not given
};

struct Event {
  Kind kind;
  uint32_t number = 0;
  std::string session = {};
  std::string data = {};
};

class HostBuffer final : public cdm::Buffer {
 public:
  explicit HostBuffer(uint32_t capacity) : data_(capacity) {}
  void Destroy() override { delete this; }
  uint32_t Capacity() const override { return static_cast<uint32_t>(data_.size()); }
  uint8_t* Data() override { return data_.data(); }
  void SetSize(uint32_t size) override { size_ = size; }
  uint32_t Size() const override { return size_; }

 private:
  ~HostBuffer() override = default;
  std::vector<uint8_t> data_;
  uint32_t size_ = 0;
};

class Decrypted final : public cdm::DecryptedBlock {
 public:
  ~Decrypted() override { SetDecryptedBuffer(nullptr); }
  void SetDecryptedBuffer(cdm::Buffer* buffer) override {
    if (buffer_ != nullptr && buffer_ != buffer) buffer_->Destroy();
    buffer_ = buffer;
  }
  cdm::Buffer* DecryptedBuffer() override { return buffer_; }
  void SetTimestamp(int64_t timestamp) override { timestamp_ = timestamp; }
  int64_t Timestamp() const override { return timestamp_; }

 private:
  cdm::Buffer* buffer_ = nullptr;
  int64_t timestamp_ = 0;
};

class Host final : public cdm::Host_11 {
 public:
  std::deque<Event> events;
  // The module wants to know whether the TV link is protected.
  bool asks_output_protection = false;

  // Takes the timers that are due.
  std::vector<void*> DueTimers() {
    std::vector<void*> due;
    const auto now = Clock::now();
    for (auto timer = timers_.begin(); timer != timers_.end();) {
      if (timer->at > now) {
        ++timer;
        continue;
      }
      due.push_back(timer->context);
      timer = timers_.erase(timer);
    }
    return due;
  }

  cdm::Buffer* Allocate(uint32_t capacity) override { return new HostBuffer(capacity); }
  void SetTimer(int64_t delay_ms, void* context) override {
    timers_.push_back({Clock::now() + std::chrono::milliseconds(delay_ms), context});
  }
  cdm::Time GetCurrentWallTime() override {
    const auto now = std::chrono::system_clock::now().time_since_epoch();
    return std::chrono::duration<double>(now).count();
  }
  void OnInitialized(bool success) override { events.push_back({Kind::kInitialized, success}); }
  void OnResolveKeyStatusPromise(uint32_t, cdm::KeyStatus) override {}
  void OnResolveNewSessionPromise(uint32_t promise, const char* session,
                                  uint32_t size) override {
    events.push_back({Kind::kSession, promise, {session, size}});
  }
  void OnResolvePromise(uint32_t) override {}
  void OnRejectPromise(uint32_t promise, cdm::Exception, uint32_t code, const char* message,
                       uint32_t size) override {
    std::string reason(message, size);
    events.push_back({Kind::kRejected, promise, {}, reason + " (" + std::to_string(code) + ")"});
  }
  void OnSessionMessage(const char* session, uint32_t session_size, cdm::MessageType,
                        const char* message, uint32_t size) override {
    events.push_back({Kind::kMessage, 0, {session, session_size}, {message, size}});
  }
  void OnSessionKeysChange(const char* session, uint32_t session_size, bool,
                           const cdm::KeyInformation* keys, uint32_t count) override {
    uint32_t usable = 0;
    for (uint32_t key = 0; key < count; ++key) usable += keys[key].status == cdm::kUsable;
    events.push_back({Kind::kKeys, usable, {session, session_size}});
  }
  void OnExpirationChange(const char*, uint32_t, cdm::Time) override {}
  void OnSessionClosed(const char*, uint32_t) override {}
  void SendPlatformChallenge(const char*, uint32_t, const char*, uint32_t) override {
    Note("a platform check");
  }
  void EnableOutputProtection(uint32_t) override { Note("a protected TV link"); }
  void QueryOutputProtectionStatus() override { asks_output_protection = true; }
  void OnDeferredInitializationDone(cdm::StreamType, cdm::Status) override {}
  cdm::FileIO* CreateFileIO(cdm::FileIOClient*) override {
    Note("a file to keep");
    return nullptr;
  }
  void RequestStorageId(uint32_t) override { Note("a storage id"); }
  void ReportMetrics(cdm::MetricName, uint64_t) override {}

 private:
  struct Timer {
    Clock::time_point at;
    void* context;
  };
  void Note(const char* what) { events.push_back({Kind::kNote, 0, {}, what}); }
  std::vector<Timer> timers_;
};

}  // namespace egsob
