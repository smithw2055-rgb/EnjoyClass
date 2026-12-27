#include "enjoyclass/chem/ChemLabSessionManager.hpp"

namespace enjoyclass::chem {

ChemLabSessionManager::ChemLabSessionManager(std::string studentId)
    : studentId_(std::move(studentId)) {
    activeEngine_ = &airWater_;
    activeEngine_->SelectLab("chem_ch02_air_o2");
}

std::string_view ChemLabSessionManager::ActiveLabId() const noexcept {
    return activeEngine_ != nullptr ? activeEngine_->LabId() : std::string_view{};
}

IChemLabEngine* ChemLabSessionManager::FindEngineForLab(std::string_view labId) noexcept {
    if (airWater_.SupportsLab(labId)) return &airWater_;
    if (gasPrep_.SupportsLab(labId)) return &gasPrep_;
    if (particle_.SupportsLab(labId)) return &particle_;
    if (reactionStoich_.SupportsLab(labId)) return &reactionStoich_;
    if (metal_.SupportsLab(labId)) return &metal_;
    if (solution_.SupportsLab(labId)) return &solution_;
    if (acidBase_.SupportsLab(labId)) return &acidBase_;
    return nullptr;
}

bool ChemLabSessionManager::SwitchLab(std::string_view labId) {
    IChemLabEngine* eng = FindEngineForLab(labId);
    if (eng == nullptr) {
        return false;
    }
    if (!eng->SelectLab(labId)) {
        return false;
    }
    activeEngine_ = eng;
    return true;
}

void ChemLabSessionManager::ResetActiveLab() {
    if (activeEngine_ != nullptr) {
        activeEngine_->Reset();
    }
}

ChemLabDispatchResult ChemLabSessionManager::DispatchAction(const ChemActionEvent& action) {
    if (activeEngine_ == nullptr) {
        ChemLabDispatchResult err;
        err.errorMessage = "No active chemistry engine";
        return err;
    }
    return activeEngine_->DispatchAction(action, &misconceptions_);
}

ChemistrySnapshot ChemLabSessionManager::CurrentSnapshot() const {
    if (activeEngine_ == nullptr) {
        return ChemistrySnapshot{};
    }
    return activeEngine_->Snapshot(&misconceptions_);
}

bool ChemLabSessionManager::TryResolveTag(std::string_view tagCode, bool rubricPassed, std::uint64_t timestampMs) {
    const auto parsed = ParseChemTagCode(tagCode);
    if (!parsed.has_value()) {
        return false;
    }
    return misconceptions_.TryResolve(*parsed, rubricPassed, timestampMs);
}

ChemSafetyResult ChemLabSessionManager::CheckInputSafety(std::string_view utterance) const {
    return ChemTutorGuardrail::CheckStudentInputSafety(utterance);
}

ChemGuardrailReport ChemLabSessionManager::SanitizeTutorOutput(
    std::string_view activeTagCode,
    std::uint8_t socraticTier,
    ChemTutorTurnOutput& output) const {
    const auto snap = CurrentSnapshot();
    const auto tag = ParseChemTagCode(activeTagCode);
    return guardrail_.Sanitize(snap, tag, socraticTier, &misconceptions_, output);
}

} // namespace enjoyclass::chem
