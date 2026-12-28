#pragma once

#include <cstdint>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "enjoyclass/math/MathMisconceptionEngine.hpp"

namespace enjoyclass::math {

struct MathActionEvent {
    std::uint64_t timestampMs = 0u;
    std::string controlId;
    std::string eventType; // "decode_clue" | "select_strategy" | "submit_slot" | "lock_prediction" | "observe_counter" | "consolidate_rule" | "pose_param" | "request_hint" | "reset"
    double numericValue = 0.0;
    std::string stringValue;
};

struct MathVisualFlag {
    std::string checkId;
    bool achieved = false;
    std::uint64_t achievedAtMs = 0u;
};

struct MathSessionMeta {
    std::string coachId;
    std::string conceptId;
    std::uint8_t chapter = 1u;      // 1..5
    std::uint8_t unlockStage = 1u;  // 1..5
    bool isHardGate = false;
    bool hardGateCleared = false;
    // 0=PredictionLock, 1=CounterExampleOrBranchProof, 2=RuleConsolidation, 3=TransferUnlock
    std::uint8_t hardGatePhase = 0u;
};

struct MathDecodedClue {
    std::string clueId;
    std::string implication;
};

struct MathStepProgress {
    // 1=ConditionDecode, 2=StrategySelect, 3=StepReasoning, 4=CompletedReview
    std::uint8_t currentStage = 1u;
    std::vector<MathDecodedClue> decodedClues;
    std::string selectedStrategyId;
    // "none" | "ssa_ambiguous_swing" | "triangle_ineq_fail" | "obtuse_altitude_outside" |
    // "oblique_not_perp" | "missing_case_branch" | "k_zero_degenerate" | "wrong_ineq_side" | ...
    std::string counterExampleState = "none";
    std::vector<std::pair<std::string, std::string>> filledSlots;
    std::uint8_t missingCases = 0u;
    std::uint8_t hintTier = 0u; // 0..3
    std::string diagnosticMessage;
};

struct MathGeometryTruth {
    std::string congruenceMap; // e.g. "ABC->DEF"
    std::string validAuxLineId;
    std::vector<std::string> exactValues;
    std::vector<std::pair<std::string, std::string>> rejectedValues; // (value, reason)
};

struct MathAlgebraTruth {
    bool hasLinearFormula = false;
    double linearK = 0.0;
    double linearB = 0.0;
    std::string linearFormulaText;
    std::string domainSpec;
    std::vector<std::string> expectedSolutions;
    std::vector<std::pair<std::string, std::string>> rejectedSolutions;
};

struct MathTruth {
    MathGeometryTruth geometry{};
    MathAlgebraTruth algebra{};
};

struct MathDiagramState {
    std::string baseFigureId;
    bool clueHighlight = false;
    bool auxLineReveal = false;
    bool deadEndCounterExample = false;
    bool multiCasePoseA = true;
    bool multiCasePoseB = false;
    double poseParam = 0.0; // 0.0..1.0
    std::vector<std::string> highlightedElements;
};

struct MathSnapshot {
    std::string schemaVersion = "math-1.0";
    std::uint64_t timestampMs = 0u;
    MathSessionMeta sessionMeta{};
    MathStepProgress stepProgress{};
    MathTruth mathTruth{};
    MathDiagramState diagramState{};
    std::vector<MathVisualFlag> visualChecks;
    std::vector<MathMisconceptionRecord> activeMisconceptions;

    [[nodiscard]] std::string ToJson() const;
    [[nodiscard]] std::string ToCompactJson() const;
};

[[nodiscard]] std::string JsonEscape(std::string_view text);

} // namespace enjoyclass::math
