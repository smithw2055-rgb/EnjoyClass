#pragma once

#include <string_view>

#include "enjoyclass/math/IMathCoachEngine.hpp"
#include "enjoyclass/math/ProblemStepStateMachine.hpp"

namespace enjoyclass::math {

// G8B Chapter 11: 二次根式 (3 sync lessons, hard gate: 11.1 ★ math_ch11_rad_def)
// Covers hidden domain sign a*sqrt(-1/a) = -sqrt(-a), rationalization, and sqrt(2)+sqrt(3)!=sqrt(5) counter-example.
class RadicalEngine final : public IMathCoachEngine {
public:
    RadicalEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "math_ch11"; }
    [[nodiscard]] std::string_view CoachId() const noexcept override { return fsm_.Meta().coachId; }
    [[nodiscard]] std::string_view ConceptId() const noexcept override { return fsm_.Meta().conceptId; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return 11u; }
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
