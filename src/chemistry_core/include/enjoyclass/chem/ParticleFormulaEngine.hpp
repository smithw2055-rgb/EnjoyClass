#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/chem/IChemLabEngine.hpp"

namespace enjoyclass::chem {

// Covers Chapter 3 (Microscopic Structure of Matter, Stage 2 - Micro Lens Unlocked):
// - chem_ch03_particle_zoom: Evaporation vs electrolysis, diffusion, alcohol+water mixing, macro/micro grammar
// - chem_ch03_element_table: Z=1..18 proton/neutron/electron builder, shell 2-8-8, element identity
// - chem_ch03_valence_builder: Valence block pairing (sum=0), digit position lens, Mr & mass fraction
class ParticleFormulaEngine final : public IChemLabEngine {
public:
    ParticleFormulaEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "chem_ch03"; }
    [[nodiscard]] std::string_view LabId() const noexcept override { return activeLabId_; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return 2u; }

    bool SupportsLab(std::string_view labId) const noexcept override;
    bool SelectLab(std::string_view labId) override;
    void Reset() override;

    ChemLabDispatchResult DispatchAction(
        const ChemActionEvent& action,
        ChemMisconceptionEngine* misconceptions = nullptr) override;

    [[nodiscard]] ChemistrySnapshot Snapshot(
        const ChemMisconceptionEngine* misconceptions = nullptr) const override;

private:
    void RecomputeParticleZoom();
    void RecomputeElementTable();
    void RecomputeValenceBuilder();

    std::string activeLabId_ = "chem_ch03_particle_zoom";
    std::uint64_t lastTs_ = 0u;

    // 3.1 Particle zoom
    std::string microMode_ = "evaporation"; // "evaporation"|"electrolysis"|"diffusion"|"mixing"
    bool microLensActive_ = true;
    int zoomObservedMask_ = 0; // bit0=evap, bit1=elec
    bool grammarMatched_ = false;

    // 3.2 Element builder
    int protons_ = 11;
    int neutrons_ = 12;
    int electrons_ = 11;
    bool ionIdentityChecked_ = false;

    // 3.3 Valence builder
    std::string cationSym_ = "Al";
    int cationValence_ = 3;
    int cationSub_ = 2;
    std::string anionSym_ = "O";
    int anionValence_ = -2;
    int anionSub_ = 3;
    int formulaCoeff_ = 2;
    std::string inspectedDigitRole_ = "coeff"; // "coeff"|"subscript"|"charge"|"valence"

    ChemistrySnapshot cached_;
};

} // namespace enjoyclass::chem
