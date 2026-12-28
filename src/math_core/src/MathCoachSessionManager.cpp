#include "enjoyclass/math/MathCoachSessionManager.hpp"

namespace enjoyclass::math {

MathCoachSessionManager::MathCoachSessionManager(std::string studentId)
    : studentId_(std::move(studentId)) {
    activeEngine_ = &triangle_;
}

std::string_view MathCoachSessionManager::ActiveCoachId() const noexcept {
    return activeEngine_ ? activeEngine_->CoachId() : std::string_view{};
}

IMathCoachEngine* MathCoachSessionManager::FindEngineForCoach(std::string_view coachId) noexcept {
    if (triangle_.SupportsCoach(coachId)) return &triangle_;
    if (realNumber_.SupportsCoach(coachId)) return &realNumber_;
    if (pythagoras_.SupportsCoach(coachId)) return &pythagoras_;
    if (coord_.SupportsCoach(coachId)) return &coord_;
    if (linearFunc_.SupportsCoach(coachId)) return &linearFunc_;
    if (statsProb_.SupportsCoach(coachId)) return &statsProb_;
    if (parallelogram_.SupportsCoach(coachId)) return &parallelogram_;
    if (fractionEq_.SupportsCoach(coachId)) return &fractionEq_;
    if (inverseFunc_.SupportsCoach(coachId)) return &inverseFunc_;
    if (radical_.SupportsCoach(coachId)) return &radical_;
    if (grade9_.SupportsCoach(coachId)) return &grade9_;
    return nullptr;
}

bool MathCoachSessionManager::SwitchCoach(std::string_view coachId) {
    IMathCoachEngine* target = FindEngineForCoach(coachId);
    if (!target) {
        return false;
    }
    if (!target->SelectCoach(coachId)) {
        return false;
    }
    activeEngine_ = target;
    return true;
}

void MathCoachSessionManager::ResetActiveCoach() {
    if (activeEngine_) {
        activeEngine_->Reset();
    }
}

MathCoachDispatchResult MathCoachSessionManager::DispatchAction(const MathActionEvent& action) {
    if (!activeEngine_) {
        return MathCoachDispatchResult{false, "No active math coach engine", {}};
    }
    return activeEngine_->DispatchAction(action, &misconceptions_);
}

MathSnapshot MathCoachSessionManager::CurrentSnapshot() const {
    if (!activeEngine_) {
        return MathSnapshot{};
    }
    return activeEngine_->Snapshot(&misconceptions_);
}

bool MathCoachSessionManager::TryResolveTag(
    std::string_view tagCode,
    bool transferPassed,
    std::uint64_t timestampMs,
    std::uint8_t passIncrement) {
    const auto tag = ParseMathTagCode(tagCode);
    if (!tag) {
        return false;
    }
    return misconceptions_.TryResolve(*tag, transferPassed, timestampMs, passIncrement);
}

MathInputCheckResult MathCoachSessionManager::CheckStudentInput(std::string_view utterance) const {
    return guardrail_.CheckStudentInput(utterance);
}

MathGuardrailReport MathCoachSessionManager::SanitizeTutorOutput(
    std::string_view activeTagCode,
    std::uint8_t socraticTier,
    MathTutorTurnOutput& output) const {
    const auto snap = CurrentSnapshot();
    const auto tag = ParseMathTagCode(activeTagCode);
    return guardrail_.Sanitize(snap, tag, socraticTier, &misconceptions_, output);
}

} // namespace enjoyclass::math
