#pragma once

#include <string_view>

#include "enjoyclass/math/IMathCoachEngine.hpp"
#include "enjoyclass/math/ProblemStepStateMachine.hpp"

namespace enjoyclass::math {

// G8B Chapters 6-7: 统计与概率 (4 stats + 3 prob = 7 sync lessons)
class StatsProbEngine final : public IMathCoachEngine {
public:
    StatsProbEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return fsm_.Meta().chapter == 7u ? "math_ch07" : "math_ch06"; }
    [[nodiscard]] std::string_view CoachId() const noexcept override { return fsm_.Meta().coachId; }
    [[nodiscard]] std::string_view ConceptId() const noexcept override { return fsm_.Meta().conceptId; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return fsm_.Meta().unlockStage; }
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
