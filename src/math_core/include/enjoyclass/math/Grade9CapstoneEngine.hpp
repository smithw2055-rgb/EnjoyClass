#pragma once

#include <string_view>

#include "enjoyclass/math/IMathCoachEngine.hpp"
#include "enjoyclass/math/ProblemStepStateMachine.hpp"

namespace enjoyclass::math {

// Grade 9 Zhongkao Capstone Solver (ZK-M01..ZK-M08, unlockStage = 12):
// Quadratic equations, Circle & Tangent, Hidden Circle, Similarity K-Model,
// Acute Trig Dual-Rt Modeling, Quadratic Plumb-Height Area Max, Existence, GuaDou/HuBuGui/Apollonius.
class Grade9CapstoneEngine final : public IMathCoachEngine {
public:
    Grade9CapstoneEngine();

    [[nodiscard]] bool SupportsCoach(std::string_view coachId) const noexcept override;
    bool SelectCoach(std::string_view coachId) override;
    void Reset() override;

    MathCoachDispatchResult DispatchAction(
        const MathActionEvent& action,
        MathMisconceptionEngine* misconceptions) override;

    [[nodiscard]] MathSnapshot Snapshot(
        const MathMisconceptionEngine* misconceptions) const override;

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "math_g9_zhongkao"; }
    [[nodiscard]] std::string_view CoachId() const noexcept override { return fsm_.Meta().coachId; }
    [[nodiscard]] std::string_view ConceptId() const noexcept override { return fsm_.Meta().conceptId; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return fsm_.Meta().unlockStage; }
    [[nodiscard]] bool IsHardGate() const noexcept override { return fsm_.Meta().isHardGate; }

private:
    void ConfigureActiveTruth();

    ProblemStepStateMachine fsm_;
    MathTruth truth_;
};

} // namespace enjoyclass::math
