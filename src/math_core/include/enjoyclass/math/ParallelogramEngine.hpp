#pragma once

#include <string_view>

#include "enjoyclass/math/IMathCoachEngine.hpp"
#include "enjoyclass/math/ProblemStepStateMachine.hpp"

namespace enjoyclass::math {

// G8B Chapter 8: 中心对称图形——平行四边形 (5 sync lessons, hard gate: 8.4 ★ math_ch08_special_quad)
class ParallelogramEngine final : public IMathCoachEngine {
public:
    ParallelogramEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "math_ch08"; }
    [[nodiscard]] std::string_view CoachId() const noexcept override { return fsm_.Meta().coachId; }
    [[nodiscard]] std::string_view ConceptId() const noexcept override { return fsm_.Meta().conceptId; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return 8u; }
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
    bool provedParallelogram_ = false;
};

} // namespace enjoyclass::math
