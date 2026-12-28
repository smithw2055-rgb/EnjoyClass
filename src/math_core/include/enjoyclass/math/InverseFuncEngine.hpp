#pragma once

#include <string_view>

#include "enjoyclass/math/IMathCoachEngine.hpp"
#include "enjoyclass/math/ProblemStepStateMachine.hpp"

namespace enjoyclass::math {

// G8B Chapter 10: 反比例函数 (3 sync lessons, hard gate: 10.2 ★ math_ch10_inv_graph)
// Covers cross-quadrant monotonicity counter-example, |k| area rectangle vs half-triangle, and 4-interval inequality with x=0.
class InverseFuncEngine final : public IMathCoachEngine {
public:
    InverseFuncEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "math_ch10"; }
    [[nodiscard]] std::string_view CoachId() const noexcept override { return fsm_.Meta().coachId; }
    [[nodiscard]] std::string_view ConceptId() const noexcept override { return fsm_.Meta().conceptId; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return 10u; }
    [[nodiscard]] bool IsHardGate() const noexcept override { return fsm_.Meta().isHardGate; }

    bool SupportsCoach(std::string_view coachId) const noexcept override;
    bool SelectCoach(std::string_view coachId) override;
    void Reset() override;

    MathCoachDispatchResult DispatchAction(
        const MathActionEvent& action,
        MathMisconceptionEngine* misconceptions = nullptr) override;

    [[nodiscard]] MathSnapshot Snapshot(
        const MathMisconceptionEngine* misconceptions = nullptr) const override;

private:
    void ConfigureActiveTruth();
    ProblemStepStateMachine fsm_{};
    MathTruth truth_{};
};

} // namespace enjoyclass::math
