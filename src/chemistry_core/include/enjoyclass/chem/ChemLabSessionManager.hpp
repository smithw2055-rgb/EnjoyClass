#pragma once

#include <cstdint>
#include <memory>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/chem/AcidBaseSaltEngine.hpp"
#include "enjoyclass/chem/AirWaterEngine.hpp"
#include "enjoyclass/chem/ChemMisconceptionEngine.hpp"
#include "enjoyclass/chem/ChemTutorGuardrail.hpp"
#include "enjoyclass/chem/GasPrepEngine.hpp"
#include "enjoyclass/chem/MetalReactivityEngine.hpp"
#include "enjoyclass/chem/ParticleFormulaEngine.hpp"
#include "enjoyclass/chem/ReactionStoichEngine.hpp"
#include "enjoyclass/chem/SolutionSolubilityEngine.hpp"

namespace enjoyclass::chem {

class ChemLabSessionManager {
public:
    explicit ChemLabSessionManager(std::string studentId = "student_default");

    [[nodiscard]] const std::string& StudentId() const noexcept { return studentId_; }
    [[nodiscard]] std::string_view ActiveLabId() const noexcept;

    bool SwitchLab(std::string_view labId);
    void ResetActiveLab();

    ChemLabDispatchResult DispatchAction(const ChemActionEvent& action);
    [[nodiscard]] ChemistrySnapshot CurrentSnapshot() const;

    [[nodiscard]] ChemMisconceptionEngine& Misconceptions() noexcept { return misconceptions_; }
    [[nodiscard]] const ChemMisconceptionEngine& Misconceptions() const noexcept { return misconceptions_; }

    bool TryResolveTag(std::string_view tagCode, bool rubricPassed, std::uint64_t timestampMs);

    [[nodiscard]] ChemSafetyResult CheckInputSafety(std::string_view utterance) const;
    ChemGuardrailReport SanitizeTutorOutput(
        std::string_view activeTagCode,
        std::uint8_t socraticTier,
        ChemTutorTurnOutput& output) const;

private:
    IChemLabEngine* FindEngineForLab(std::string_view labId) noexcept;

    std::string studentId_;
    ChemMisconceptionEngine misconceptions_;
    ChemTutorGuardrail guardrail_;

    AirWaterEngine airWater_;
    GasPrepEngine gasPrep_;
    ParticleFormulaEngine particle_;
    ReactionStoichEngine reactionStoich_;
    MetalReactivityEngine metal_;
    SolutionSolubilityEngine solution_;
    AcidBaseSaltEngine acidBase_;
    IChemLabEngine* activeEngine_ = nullptr;
};

} // namespace enjoyclass::chem
