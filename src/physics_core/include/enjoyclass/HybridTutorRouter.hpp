#pragma once

#include <cstdint>
#include <functional>
#include <string_view>

#include "enjoyclass/CloudLlmTutorProvider.hpp"
#include "enjoyclass/IAiTutorProvider.hpp"
#include "enjoyclass/IHttpStreamClient.hpp"
#include "enjoyclass/LocalRuleTutorProvider.hpp"
#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/TutorOutputGuardrail.hpp"

namespace enjoyclass {

struct HybridRouterMetrics {
    std::uint64_t l1DirectCount = 0u;
    std::uint64_t l2SuccessCount = 0u;
    std::uint64_t l2FallbackToL1Count = 0u;
    std::uint64_t safetyRedirectCount = 0u;
};

// Dual-track L1/L2 hybrid AI tutor router:
// - Routes system events & standard quick-chip turns to L1 LocalRuleTutorProvider (<20ms, zero cost).
// - Routes free-text, voice, reverse-error rebuttal, and VERIFYING oral checks to L2 CloudLlmTutorProvider.
// - Automatically falls back to L1 on offline state, >3.5s timeout, HTTP error, or malformed JSON.
class HybridTutorRouter final : public IAiTutorProvider {
public:
    HybridTutorRouter(
        const MisconceptionEngine& engine,
        CloudLlmTutorProvider* cloudProvider = nullptr,
        const IHttpStreamClient* transportStatus = nullptr) noexcept;

    void SetCloudProvider(
        CloudLlmTutorProvider* cloudProvider,
        const IHttpStreamClient* transportStatus = nullptr) noexcept {
        cloudProvider_ = cloudProvider;
        transportStatus_ = transportStatus;
    }

    [[nodiscard]] TutorRoute ChooseRoute(const TutorTurnInput& input) const noexcept;
    [[nodiscard]] const HybridRouterMetrics& Metrics() const noexcept { return metrics_; }

    // IAiTutorProvider contract
    TutorTurnOutput RespondSync(const TutorTurnInput& input) override;

    void RespondStream(
        const TutorTurnInput& input,
        std::function<void(std::string_view tokenChunk)> onToken,
        std::function<void(const TutorTurnOutput& finalOutput)> onComplete) override;

    void Cancel(std::uint64_t requestId) noexcept override;
    [[nodiscard]] AiTutorState State() const noexcept override { return state_; }

private:
    const MisconceptionEngine& engine_;
    LocalRuleTutorProvider localProvider_;
    CloudLlmTutorProvider* cloudProvider_ = nullptr;
    const IHttpStreamClient* transportStatus_ = nullptr;
    HybridRouterMetrics metrics_{};
    AiTutorState state_ = AiTutorState::Idle;
};

} // namespace enjoyclass
