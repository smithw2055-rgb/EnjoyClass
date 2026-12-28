#pragma once

#include <string_view>

#include "enjoyclass/math/IMathCoachEngine.hpp"
#include "enjoyclass/math/ProblemStepStateMachine.hpp"

namespace enjoyclass::math {

// Chapter 5: 一次函数 (5 sync lessons + MODEL-M07..M08 + PRJ-M01)
// Hard gate: math_ch05_linear_eq_ineq (5.5)
class LinearFunctionEngine final : public IMathCoachEngine {
public:
    LinearFunctionEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "math_ch05"; }
    [[nodiscard]] std::string_view CoachId() const noexcept override { return fsm_.Meta().coachId; }
    [[nodiscard]] std::string_view ConceptId() const noexcept override { return fsm_.Meta().conceptId; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return 5u; }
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
    bool scannedLeftSide_ = false;
    bool scannedRightSide_ = false;
};

} // namespace enjoyclass::math
