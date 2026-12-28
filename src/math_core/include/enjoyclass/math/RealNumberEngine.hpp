#pragma once

#include <string_view>

#include "enjoyclass/math/IMathCoachEngine.hpp"
#include "enjoyclass/math/ProblemStepStateMachine.hpp"

namespace enjoyclass::math {

// Chapter 2: 实数的初步认识 (4 sync lessons + MODEL-M04)
// Hard gate: math_ch02_sqrt (2.1)
class RealNumberEngine final : public IMathCoachEngine {
public:
    RealNumberEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "math_ch02"; }
    [[nodiscard]] std::string_view CoachId() const noexcept override { return fsm_.Meta().coachId; }
    [[nodiscard]] std::string_view ConceptId() const noexcept override { return fsm_.Meta().conceptId; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return 2u; }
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
    bool unboxedInnerSqrt_ = false;
};

} // namespace enjoyclass::math
