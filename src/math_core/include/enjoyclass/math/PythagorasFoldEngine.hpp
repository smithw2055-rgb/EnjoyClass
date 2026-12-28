#pragma once

#include <string_view>

#include "enjoyclass/math/IMathCoachEngine.hpp"
#include "enjoyclass/math/ProblemStepStateMachine.hpp"

namespace enjoyclass::math {

// Chapter 3: 勾股定理 (3 sync lessons + MODEL-M05)
// Hard gate: math_ch03_pyth_explore (3.1)
class PythagorasFoldEngine final : public IMathCoachEngine {
public:
    PythagorasFoldEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "math_ch03"; }
    [[nodiscard]] std::string_view CoachId() const noexcept override { return fsm_.Meta().coachId; }
    [[nodiscard]] std::string_view ConceptId() const noexcept override { return fsm_.Meta().conceptId; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return 3u; }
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
    bool zhaoShuangVerified_ = false;
    bool diagAcAdded_ = false;
};

} // namespace enjoyclass::math
