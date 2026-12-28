#pragma once

#include <cstdint>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "enjoyclass/math/MathSnapshot.hpp"

namespace enjoyclass::math {

// Manages the 4-stage problem-coach progression:
// 1 = ConditionDecode -> 2 = StrategySelect -> 3 = StepReasoning -> 4 = CompletedReview
// Plus the 5-section hard-gate lock cycle:
// PredictionLock(0) -> CounterExampleOrBranchProof(1) -> RuleConsolidation(2) -> TransferUnlock(3)
class ProblemStepStateMachine {
public:
    void Configure(
        std::string coachId,
        std::string conceptId,
        std::uint8_t chapter,
        std::uint8_t unlockStage,
        bool isHardGate,
        std::string baseFigureId);

    void Reset();

    // Stage 1: Decode a clue from the problem stem.
    bool RecordDecodedClue(std::string clueId, std::string implication, std::uint8_t requiredCluesToAdvance = 1u);

    // Stage 2: Select a construction/classification strategy; dead-end switches counterExampleState.
    void RecordStrategySelection(
        std::string strategyId,
        bool isValidStrategy,
        std::string counterExampleState,
        std::string diagnosticMessage);

    // Stage 3: Record slot submission and optionally complete stage 3 -> stage 4.
    void RecordSlotSubmission(
        std::string slotId,
        std::string value,
        bool slotAccepted,
        std::uint8_t remainingMissingCases,
        std::string diagnosticMessage,
        bool allSlotsComplete = false);

    // Hard-gate lifecycle transitions
    void LockPrediction(std::string predictionValue);
    void RecordCounterEvidenceObserved(std::string checkId, std::uint64_t timestampMs);
    bool ConsolidateHardGateRule(bool ruleCorrect);

    // Hint & diagram controls
    std::uint8_t RequestNextHintTier();
    void SetPoseParam(double param);
    void SetCasePose(bool poseA, bool poseB);
    void SetHighlightedElements(std::vector<std::string> elements);
    void SetCounterExample(std::string state, bool active);
    void SetAuxLineRevealed(bool revealed);
    void SetTimestamp(std::uint64_t timestampMs);

    [[nodiscard]] const MathSessionMeta& Meta() const noexcept { return meta_; }
    [[nodiscard]] const MathStepProgress& Progress() const noexcept { return progress_; }
    [[nodiscard]] const MathDiagramState& Diagram() const noexcept { return diagram_; }
    [[nodiscard]] const std::vector<MathVisualFlag>& VisualFlags() const noexcept { return visualFlags_; }
    [[nodiscard]] std::uint64_t TimestampMs() const noexcept { return timestampMs_; }
    [[nodiscard]] const std::string& LockedPrediction() const noexcept { return lockedPrediction_; }
    [[nodiscard]] bool HasVisualFlag(std::string_view checkId) const noexcept;

    void PopulateSnapshot(MathSnapshot& snap, const MathMisconceptionEngine* misconceptions) const;

private:
    MathSessionMeta meta_{};
    MathStepProgress progress_{};
    MathDiagramState diagram_{};
    std::vector<MathVisualFlag> visualFlags_;
    std::string lockedPrediction_;
    bool predictionLocked_ = false;
    bool counterEvidenceSeen_ = false;
    std::uint64_t timestampMs_ = 0u;
};

} // namespace enjoyclass::math
