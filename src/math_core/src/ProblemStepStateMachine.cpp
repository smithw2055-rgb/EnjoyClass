#include "enjoyclass/math/ProblemStepStateMachine.hpp"

#include <algorithm>

namespace enjoyclass::math {

void ProblemStepStateMachine::Configure(
    std::string coachId,
    std::string conceptId,
    std::uint8_t chapter,
    std::uint8_t unlockStage,
    bool isHardGate,
    std::string baseFigureId) {
    meta_.coachId = std::move(coachId);
    meta_.conceptId = std::move(conceptId);
    meta_.chapter = chapter;
    meta_.unlockStage = unlockStage;
    meta_.isHardGate = isHardGate;
    diagram_.baseFigureId = std::move(baseFigureId);
    Reset();
}

void ProblemStepStateMachine::Reset() {
    meta_.hardGateCleared = !meta_.isHardGate;
    meta_.hardGatePhase = meta_.isHardGate ? 0u : 3u;
    progress_ = MathStepProgress{};
    progress_.currentStage = 1u;
    progress_.counterExampleState = "none";
    const std::string fig = diagram_.baseFigureId;
    diagram_ = MathDiagramState{};
    diagram_.baseFigureId = fig;
    visualFlags_.clear();
    lockedPrediction_.clear();
    predictionLocked_ = false;
    counterEvidenceSeen_ = false;
    timestampMs_ = 0u;
}

bool ProblemStepStateMachine::RecordDecodedClue(
    std::string clueId,
    std::string implication,
    std::uint8_t requiredCluesToAdvance) {
    for (const auto& existing : progress_.decodedClues) {
        if (existing.clueId == clueId) {
            return false;
        }
    }
    progress_.decodedClues.push_back(MathDecodedClue{std::move(clueId), std::move(implication)});
    diagram_.clueHighlight = true;
    if (progress_.currentStage == 1u && progress_.decodedClues.size() >= requiredCluesToAdvance) {
        progress_.currentStage = 2u;
    }
    return true;
}

void ProblemStepStateMachine::RecordStrategySelection(
    std::string strategyId,
    bool isValidStrategy,
    std::string counterExampleState,
    std::string diagnosticMessage) {
    progress_.selectedStrategyId = std::move(strategyId);
    progress_.diagnosticMessage = std::move(diagnosticMessage);
    if (isValidStrategy) {
        progress_.counterExampleState = "none";
        diagram_.deadEndCounterExample = false;
        diagram_.auxLineReveal = true;
        if (progress_.currentStage < 3u) {
            progress_.currentStage = 3u;
        }
    } else {
        progress_.counterExampleState = counterExampleState.empty() ? "dead_end_strategy" : std::move(counterExampleState);
        diagram_.deadEndCounterExample = true;
    }
}

void ProblemStepStateMachine::RecordSlotSubmission(
    std::string slotId,
    std::string value,
    bool slotAccepted,
    std::uint8_t remainingMissingCases,
    std::string diagnosticMessage,
    bool allSlotsComplete) {
    bool updated = false;
    for (auto& kv : progress_.filledSlots) {
        if (kv.first == slotId) {
            kv.second = value;
            updated = true;
            break;
        }
    }
    if (!updated) {
        progress_.filledSlots.emplace_back(std::move(slotId), std::move(value));
    }
    progress_.missingCases = remainingMissingCases;
    progress_.diagnosticMessage = std::move(diagnosticMessage);

    if (slotAccepted) {
        diagram_.deadEndCounterExample = false;
        if (allSlotsComplete) {
            progress_.currentStage = 4u;
            progress_.counterExampleState = "none";
        }
    }
}

void ProblemStepStateMachine::LockPrediction(std::string predictionValue) {
    if (!predictionLocked_) {
        lockedPrediction_ = std::move(predictionValue);
        predictionLocked_ = true;
        if (meta_.isHardGate && meta_.hardGatePhase == 0u) {
            meta_.hardGatePhase = 1u;
        }
    }
}

void ProblemStepStateMachine::RecordCounterEvidenceObserved(std::string checkId, std::uint64_t timestampMs) {
    timestampMs_ = timestampMs;
    counterEvidenceSeen_ = true;
    bool found = false;
    for (auto& f : visualFlags_) {
        if (f.checkId == checkId) {
            f.achieved = true;
            f.achievedAtMs = timestampMs;
            found = true;
            break;
        }
    }
    if (!found) {
        visualFlags_.push_back(MathVisualFlag{std::move(checkId), true, timestampMs});
    }
    if (meta_.isHardGate && predictionLocked_ && meta_.hardGatePhase < 2u) {
        meta_.hardGatePhase = 2u;
    }
}

bool ProblemStepStateMachine::ConsolidateHardGateRule(bool ruleCorrect) {
    if (!meta_.isHardGate) {
        return true;
    }
    if (!predictionLocked_ || !counterEvidenceSeen_ || !ruleCorrect) {
        return false;
    }
    meta_.hardGatePhase = 3u;
    meta_.hardGateCleared = true;
    return true;
}

std::uint8_t ProblemStepStateMachine::RequestNextHintTier() {
    if (progress_.hintTier < 3u) {
        progress_.hintTier = static_cast<std::uint8_t>(progress_.hintTier + 1u);
    }
    return progress_.hintTier;
}

void ProblemStepStateMachine::SetPoseParam(double param) {
    diagram_.poseParam = std::clamp(param, 0.0, 1.0);
}

void ProblemStepStateMachine::SetCasePose(bool poseA, bool poseB) {
    diagram_.multiCasePoseA = poseA;
    diagram_.multiCasePoseB = poseB;
}

void ProblemStepStateMachine::SetHighlightedElements(std::vector<std::string> elements) {
    diagram_.highlightedElements = std::move(elements);
}

void ProblemStepStateMachine::SetCounterExample(std::string state, bool active) {
    progress_.counterExampleState = active ? std::move(state) : "none";
    diagram_.deadEndCounterExample = active;
}

void ProblemStepStateMachine::SetAuxLineRevealed(bool revealed) {
    diagram_.auxLineReveal = revealed;
}

void ProblemStepStateMachine::SetTimestamp(std::uint64_t timestampMs) {
    timestampMs_ = timestampMs;
}

bool ProblemStepStateMachine::HasVisualFlag(std::string_view checkId) const noexcept {
    for (const auto& f : visualFlags_) {
        if (f.checkId == checkId && f.achieved) {
            return true;
        }
    }
    return false;
}

void ProblemStepStateMachine::PopulateSnapshot(
    MathSnapshot& snap,
    const MathMisconceptionEngine* misconceptions) const {
    snap.schemaVersion = "math-1.0";
    snap.timestampMs = timestampMs_;
    snap.sessionMeta = meta_;
    snap.stepProgress = progress_;
    snap.diagramState = diagram_;
    snap.visualChecks = visualFlags_;
    snap.activeMisconceptions.clear();
    if (misconceptions != nullptr) {
        const auto book = misconceptions->PrioritySortedBook();
        for (const auto& rec : book) {
            if (rec.status == MathMisconceptionStatus::Active ||
                rec.status == MathMisconceptionStatus::Relapsed ||
                rec.status == MathMisconceptionStatus::CounterEvidenceObserved) {
                snap.activeMisconceptions.push_back(rec);
            }
        }
    }
}

} // namespace enjoyclass::math
