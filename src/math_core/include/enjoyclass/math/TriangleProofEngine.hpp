#pragma once

#include <string_view>

#include "enjoyclass/math/IMathCoachEngine.hpp"
#include "enjoyclass/math/ProblemStepStateMachine.hpp"

namespace enjoyclass::math {

// Chapter 1: 三角形 (5 sync lessons + MODEL-M01..M03)
// Hard gates: math_ch01_cong_criteria (1.3), math_ch01_isosceles (1.5)
class TriangleProofEngine final : public IMathCoachEngine {
public:
    TriangleProofEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "math_ch01"; }
    [[nodiscard]] std::string_view CoachId() const noexcept override { return fsm_.Meta().coachId; }
    [[nodiscard]] std::string_view ConceptId() const noexcept override { return fsm_.Meta().conceptId; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return 1u; }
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
    bool hasRightAngleProven_ = false;
    bool observedCaseA_ = false;
    bool observedCaseB_ = false;
};

} // namespace enjoyclass::math
