#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/chem/IChemLabEngine.hpp"

namespace enjoyclass::chem {

// Covers Chapter 2.3 (O2 prep) & Chapter 5 (CO2 properties, prep, carbon cycle):
// - chem_ch02_o2_prep (Hard Gate, Stage 1): H2O2/MnO2 rate vs yield + KMnO4 suckback order
// - chem_ch05_co2_prop (Stage 3): Four litmus flowers, staircase candle, plastic bottle Δp, limewater
// - chem_ch05_co2_prep (Hard Gate, Stage 3): Marble + HCl/H2SO4 passivation, generator seal/Kipp, mouth splint
// - chem_bench_503 (Stage 3): Carbon cycle flux & carbon neutrality simulator
class GasPrepEngine final : public IChemLabEngine {
public:
    GasPrepEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override;
    [[nodiscard]] std::string_view LabId() const noexcept override { return activeLabId_; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override;

    bool SupportsLab(std::string_view labId) const noexcept override;
    bool SelectLab(std::string_view labId) override;
    void Reset() override;

    ChemLabDispatchResult DispatchAction(
        const ChemActionEvent& action,
        ChemMisconceptionEngine* misconceptions = nullptr) override;

    [[nodiscard]] ChemistrySnapshot Snapshot(
        const ChemMisconceptionEngine* misconceptions = nullptr) const override;

private:
    void RecomputeO2Prep();
    void RecomputeCo2Prop();
    void RecomputeCo2Prep();
    void RecomputeCarbonCycle();

    std::string activeLabId_ = "chem_ch02_o2_prep";
    std::uint64_t lastTs_ = 0u;

    // 2.3 O2 prep
    std::string o2SubMode_ = "h2o2_catalyst"; // "h2o2_catalyst" | "kmno4_heat"
    bool hasMnO2_ = true;
    double h2o2MassG_ = 6.8;                  // 0.2 mol H2O2 -> 0.1 mol O2 = 3.2 g (~2446.5 mL)
    bool hasCottonPlug_ = true;
    bool earlyCollect_ = false;
    std::string shutdownOrder_ = "tube_first"; // "tube_first" | "extinguish_first"
    bool o2PrepPredLocked_ = false;
    int o2PrepObservedMask_ = 0; // bit0=withMnO2, bit1=withoutMnO2, bit2=kmno4Checked

    // 5.1 CO2 properties
    int flowerCase_ = 4; // 1=dry+acid, 2=dry+water, 3=dry+CO2, 4=wet+CO2, 5=wet+CO2+heated
    bool bottleShaken_ = false;
    bool candlePoured_ = false;
    bool limewaterBubbled_ = false;
    int flowerObservedMask_ = 0;

    // 5.2 CO2 prep
    std::string acidType_ = "dilute_hcl";      // "dilute_hcl" | "dilute_h2so4"
    std::string solidType_ = "marble_lumps";   // "marble_lumps" | "na2co3_powder"
    std::string generatorType_ = "sealed_funnel"; // "sealed_funnel"|"unsealed_funnel"|"separating_funnel"|"kipp_plate"
    bool stopcockOpen_ = true;
    std::string splintPos_ = "mouth";          // "mouth" | "inside"
    bool co2PrepPredLocked_ = false;
    int co2PrepObservedMask_ = 0; // bit0=hcl_marble, bit1=h2so4_passiv, bit2=apparatus_ok

    // 5.3 Carbon cycle
    double fossilIndex_ = 70.0;
    double forestIndex_ = 40.0;
    double greenPowerIndex_ = 30.0;
    double ccsIndex_ = 15.0;

    ChemistrySnapshot cached_;
};

} // namespace enjoyclass::chem
