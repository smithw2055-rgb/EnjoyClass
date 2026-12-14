#pragma once

#include <cstdint>
#include <functional>
#include <optional>
#include <string_view>

#include "enjoyclass/IAiTutorProvider.hpp"
#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/TutorOutputGuardrail.hpp"

namespace enjoyclass {

// L1 deterministic local rule fast-track tutor provider (<20ms, zero API cost, offline-ready).
// Grounded strictly in PhysicsSnapshot v2.0 numerical fields, supports 3-tier Socratic guidance,
// stuck_turns >= 2 binary observation convergence, reverse-error rebuttal mode, and guardrail enforcement.
class LocalRuleTutorProvider final : public IAiTutorProvider {
public:
    explicit LocalRuleTutorProvider(const MisconceptionEngine& engine) noexcept;

    TutorTurnOutput RespondSync(const TutorTurnInput& input) override;

    void RespondStream(
        const TutorTurnInput& input,
        std::function<void(std::string_view tokenChunk)> onToken,
        std::function<void(const TutorTurnOutput& finalOutput)> onComplete) override;

    void RequestGuidance(const AiTutorRequest& request, AiTutorCallbacks callbacks) override;
    void Cancel(std::uint64_t requestId) noexcept override;
    [[nodiscard]] AiTutorState State() const noexcept override { return state_; }

private:
    struct ActiveTarget {
        std::optional<MisconceptionTag> tag;
        MisconceptionStatus status = MisconceptionStatus::Unseen;
        std::uint8_t tier = 1u;
        std::uint8_t stuckTurns = 0u;
    };

    [[nodiscard]] ActiveTarget ResolveActiveTarget(const PhysicsSnapshot& snapshot) const noexcept;
    [[nodiscard]] static bool EvaluateOralRubric(
        MisconceptionTag tag,
        std::string_view utterance) noexcept;

    const MisconceptionEngine& engine_;
    TutorOutputGuardrail guardrail_{};
    AiTutorState state_ = AiTutorState::Idle;
};

} // namespace enjoyclass
