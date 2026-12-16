// SPDX-License-Identifier: GPL-3.0-only
// A stand-in for Google's Widevine module, written for the tests (Chat Master D-356); it has
// nothing of Google's. Its "encryption" flips the lowest bit of every encrypted byte. It has
// no key for a frame that ends in 0xee, and refuses a third open session.
#include <set>
#include <string>

#include "content_decryption_module.h"

namespace {

class StandIn final : public cdm::ContentDecryptionModule_11 {
 public:
  explicit StandIn(cdm::Host_11* host) : host_(host) {}

  void Initialize(bool, bool, bool) override { host_->OnInitialized(true); }
  void CreateSessionAndGenerateRequest(uint32_t promise, cdm::SessionType, cdm::InitDataType,
                                       const uint8_t*, uint32_t) override {
    if (sessions_.size() == 2) return Reject(promise, "too many sessions");
    const std::string id = "session " + std::to_string(++count_);
    sessions_.insert(id);
    const auto size = static_cast<uint32_t>(id.size());
    host_->OnResolveNewSessionPromise(promise, id.data(), size);
    host_->OnSessionMessage(id.data(), size, cdm::kLicenseRequest, id.data(), size);
  }
  void UpdateSession(uint32_t promise, const char* session, uint32_t session_size,
                     const uint8_t* answer, uint32_t size) override {
    if (std::string(answer, answer + size) != "yes") return Reject(promise, "bad licence");
    const uint8_t id[16] = {};
    const cdm::KeyInformation key = {id, 16, cdm::kUsable, 0};
    host_->OnSessionKeysChange(session, session_size, true, &key, 1);
    host_->OnResolvePromise(promise);
  }
  void CloseSession(uint32_t promise, const char* session, uint32_t size) override {
    sessions_.erase({session, size});
    host_->OnResolvePromise(promise);
  }
  cdm::Status Decrypt(const cdm::InputBuffer_2& input, cdm::DecryptedBlock* output) override {
    if (sessions_.empty() || input.data[input.data_size - 1] == 0xee) return cdm::kNoKey;
    cdm::Buffer* buffer = host_->Allocate(input.data_size);
    buffer->SetSize(input.data_size);
    uint32_t at = 0;
    for (uint32_t part = 0; part < input.num_subsamples; ++part) {
      const uint32_t clear_end = at + input.subsamples[part].clear_bytes;
      const uint32_t end = clear_end + input.subsamples[part].cipher_bytes;
      for (; at < end; ++at) buffer->Data()[at] = input.data[at] ^ (at >= clear_end ? 1 : 0);
    }
    output->SetDecryptedBuffer(buffer);
    return cdm::kSuccess;
  }

  // Not used by egsob.
  void GetStatusForPolicy(uint32_t, const cdm::Policy&) override {}
  void SetServerCertificate(uint32_t, const uint8_t*, uint32_t) override {}
  void LoadSession(uint32_t, cdm::SessionType, const char*, uint32_t) override {}
  void RemoveSession(uint32_t, const char*, uint32_t) override {}
  void TimerExpired(void*) override {}
  cdm::Status InitializeAudioDecoder(const cdm::AudioDecoderConfig_2&) override { return no; }
  cdm::Status InitializeVideoDecoder(const cdm::VideoDecoderConfig_2&) override { return no; }
  void DeinitializeDecoder(cdm::StreamType) override {}
  void ResetDecoder(cdm::StreamType) override {}
  cdm::Status DecryptAndDecodeFrame(const cdm::InputBuffer_2&, cdm::VideoFrame*) override {
    return no;
  }
  cdm::Status DecryptAndDecodeSamples(const cdm::InputBuffer_2&, cdm::AudioFrames*) override {
    return no;
  }
  void OnPlatformChallengeResponse(const cdm::PlatformChallengeResponse&) override {}
  void OnQueryOutputProtectionStatus(cdm::QueryResult, uint32_t, uint32_t) override {}
  void OnStorageId(uint32_t, const uint8_t*, uint32_t) override {}
  void Destroy() override { delete this; }

 private:
  static constexpr cdm::Status no = cdm::kDecodeError;
  void Reject(uint32_t promise, const std::string& reason) {
    host_->OnRejectPromise(promise, cdm::kExceptionInvalidStateError, 7, reason.data(),
                           static_cast<uint32_t>(reason.size()));
  }
  cdm::Host_11* host_;
  std::set<std::string> sessions_;
  int count_ = 0;
};

}  // namespace

extern "C" {
__attribute__((visibility("default"))) void InitializeCdmModule_4() {}
__attribute__((visibility("default"))) void* CreateCdmInstance(int, const char*, uint32_t,
                                                               GetCdmHostFunc get_host,
                                                               void* data) {
  return new StandIn(static_cast<cdm::Host_11*>(get_host(cdm::Host_11::kVersion, data)));
}
}
