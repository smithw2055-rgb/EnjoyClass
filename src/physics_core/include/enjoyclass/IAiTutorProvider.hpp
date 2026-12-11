#pragma once

#include <cstdint>
#include <functional>
#include <string>
#include <string_view>

#include "enjoyclass/MisconceptionEngine.hpp"

namespace enjoyclass {

enum class AiTutorState : std::uint8_t {
    Idle = 0,
    Streaming = 1,
    FallbackOffline = 2,
    Error = 3,
};

struct AiTutorRequest {
    std::uint64_t requestId = 0u;
    MisconceptionTag activeTag = MisconceptionTag::M_MOTION_GRAPH_CONFUSE;
    std::uint8_t socraticTier = 1u;
    std::string engineSnapshotJson; // Authoritative ground-truth JSON from SimDeterministic
    std::string studentUtterance;   // Optional student reply
    std::uint32_t timeoutMs = 2500u;
};

struct AiTutorCallbacks {
    // Invoked incrementally as SSE tokens arrive (must be marshaled onto UI thread via UiDataBus).
    std::function<void(std::uint64_t requestId, std::string_view tokenChunk)> onToken;
    // Invoked on completion or deterministic fallback.
    std::function<void(std::uint64_t requestId, AiTutorState finalState, std::string_view fullText)> onComplete;
};

// Platform-agnostic async AI tutor interface.
// Implementations MUST remain non-blocking so AeroGUI2 DesktopEventHost::CanSleepIdle()
// returns to 0% CPU/GPU usage when no stream is active.
class IAiTutorProvider {
public:
    virtual ~IAiTutorProvider() = default;

    virtual void RequestGuidance(const AiTutorRequest& request, AiTutorCallbacks callbacks) = 0;
    virtual void Cancel(std::uint64_t requestId) noexcept = 0;
    [[nodiscard]] virtual AiTutorState State() const noexcept = 0;
};

// Deterministic offline/mock provider for M0/M1 CI and weak-network classroom fallback.
class OfflineSocraticTutorProvider final : public IAiTutorProvider {
public:
    explicit OfflineSocraticTutorProvider(const MisconceptionEngine& engine) noexcept
        : engine_(engine) {}

    void RequestGuidance(const AiTutorRequest& request, AiTutorCallbacks callbacks) override {
        state_ = AiTutorState::FallbackOffline;
        const std::string_view prompt = engine_.GetDeterministicFallbackPrompt(request.activeTag);
        if (callbacks.onToken) {
            callbacks.onToken(request.requestId, prompt);
        }
        if (callbacks.onComplete) {
            callbacks.onComplete(request.requestId, AiTutorState::FallbackOffline, prompt);
        }
        state_ = AiTutorState::Idle;
    }

    void Cancel(std::uint64_t /*requestId*/) noexcept override {
        state_ = AiTutorState::Idle;
    }

    [[nodiscard]] AiTutorState State() const noexcept override {
        return state_;
    }

private:
    const MisconceptionEngine& engine_;
    AiTutorState state_ = AiTutorState::Idle;
};

} // namespace enjoyclass
