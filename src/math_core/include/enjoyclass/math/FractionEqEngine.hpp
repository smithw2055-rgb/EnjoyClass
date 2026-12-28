#pragma once

#include <string_view>

#include "enjoyclass/math/IMathCoachEngine.hpp"
#include "enjoyclass/math/ProblemStepStateMachine.hpp"

namespace enjoyclass::math {

// G8B Chapter 9: 分式 (5 sync lessons, hard gate: 9.5 ★ math_ch09_frac_eq)
// Covers zero-value denom check, simplify-vs-equation wall, extraneous roots, and 2-branch parametric no-solution.
class FractionEqEngine final : public IMathCoachEngine {
public:
    FractionEqEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "math_ch09"; }
    [[nodiscard]] std::string_view CoachId() const noexcept override { return fsm_.Meta().coachId; }
    [[nodiscard]] std::string_view ConceptId() const noexcept override { return fsm_.Meta().conceptId; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return 9u; }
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
    bool checkedExtraneous_ = false;
};

} // namespace enjoyclass::math
