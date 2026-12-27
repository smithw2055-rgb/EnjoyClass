#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/chem/IChemLabEngine.hpp"

namespace enjoyclass::chem {

// Covers Chapter 7 (溶液, Stage 3):
// - chem_ch07_solution_mix: Colored uniform solution vs suspension/emulsion + dissolution heat (NH4NO3/NaOH/NaCl)
// - chem_ch07_mass_fraction: NaCl solution prep error chain (swapped pan / cylinder parallax / spill)
// - chem_ch07_solubility_curve (Hard Gate): KNO3/NaCl/Ca(OH)2 curves, cooling crystallization, w=S/(100+S), evap stop
class SolutionSolubilityEngine final : public IChemLabEngine {
public:
    SolutionSolubilityEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "chem_ch07"; }
    [[nodiscard]] std::string_view LabId() const noexcept override { return activeLabId_; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return 3u; }

    bool SupportsLab(std::string_view labId) const noexcept override;
    bool SelectLab(std::string_view labId) override;
    void Reset() override;

    ChemLabDispatchResult DispatchAction(
        const ChemActionEvent& action,
        ChemMisconceptionEngine* misconceptions = nullptr) override;

    [[nodiscard]] ChemistrySnapshot Snapshot(
        const ChemMisconceptionEngine* misconceptions = nullptr) const override;

    [[nodiscard]] static double SolubilityGPer100gWater(std::string_view solute, double tempC) noexcept;

private:
    void RecomputeSolutionMix();
    void RecomputeMassFraction();
    void RecomputeSolubilityCurve();

    std::string activeLabId_ = "chem_ch07_solubility_curve";
    std::uint64_t lastTs_ = 0u;

    // 7.1
    std::string mixSolute_ = "CuSO4"; // "CuSO4"|"NH4NO3"|"NaOH"|"mud"|"oil_soap"

    // 7.2 Target: 50 g of 6% NaCl -> 3.0 g NaCl + 47.0 mL H2O
    bool swappedPan_ = false;
    double waterViewAngleDeg_ = 0.0; // >0 look down (less water -> w bigger), <0 look up (more water -> w smaller)
    bool spilledAfterMix_ = false;
    bool prepChecked_ = false;

    // 7.3 Solubility curve (Hard Gate)
    std::string curveSolute_ = "KNO3"; // "KNO3"|"NaCl"|"Ca(OH)2"
    double tempC_ = 60.0;
    double addedSoluteG_ = 60.0; // per 100 g water
    bool evapOverheatedDry_ = false;
    bool solPredLocked_ = false;
    int solObservedMask_ = 0; // bit0=highT, bit1=lowT_crystal, bit2=caoh2_or_evap

    ChemistrySnapshot cached_;
};

} // namespace enjoyclass::chem
