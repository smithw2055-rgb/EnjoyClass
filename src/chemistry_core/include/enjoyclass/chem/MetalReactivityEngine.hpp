#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/chem/IChemLabEngine.hpp"

namespace enjoyclass::chem {

// Covers Chapter 6 (金属资源综合利用, Stage 3):
// - chem_ch06_iron_smelt: Alloy hardness/melting point + CO reduction of Fe2O3 (purge before heat / cool in CO)
// - chem_ch06_metal_priority (Hard Gate): Fe+HCl Fe2+ green vs Fe3+ + stepwise displacement in Cu(NO3)2 + AgNO3
// - chem_ch06_rust_protect: Three-tube rusting control variables (water/dry O2/both) + Al2O3 dense film
class MetalReactivityEngine final : public IChemLabEngine {
public:
    MetalReactivityEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "chem_ch06"; }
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

private:
    void RecomputeIronSmelt();
    void RecomputeMetalPriority();
    void RecomputeRustProtect();

    std::string activeLabId_ = "chem_ch06_metal_priority";
    std::uint64_t lastTs_ = 0u;

    // 6.1 Alloy & CO smelting
    bool alloyMode_ = true;
    bool coPurgedFirst_ = true;
    bool tailGasBurned_ = true;

    // 6.2 Metal priority (Hard Gate): 0.2 mol AgNO3 + 0.2 mol Cu(NO3)2 mixed solution + variable Fe mol (0..0.4 mol)
    double feAddedMol_ = 0.05;
    bool testedFeHcl_ = false;
    bool priorityPredLocked_ = false;
    int priorityObservedMask_ = 0; // bit0=stage1(Ag only), bit1=stage2(Ag+Cu), bit2=stage3(Ag+Cu+Fe)

    // 6.3 Rust protection
    int rustTubeCase_ = 2; // 0=water only (boiled+oil), 1=dry air only (CaCl2), 2=water+air
    int rustObservedMask_ = 0;

    ChemistrySnapshot cached_;
};

} // namespace enjoyclass::chem
