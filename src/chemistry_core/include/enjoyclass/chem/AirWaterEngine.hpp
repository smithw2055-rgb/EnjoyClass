#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/chem/IChemLabEngine.hpp"

namespace enjoyclass::chem {

// Covers Chapter 2 (Air & Water Resources):
// - chem_ch02_air_o2 (Hard Gate): Red phosphorus O2 volume ratio, pressure trace & errors
// - chem_ch02_o2_burn: Air vs pure O2 combustion, smoke/mist & phenomenon vs conclusion
// - chem_ch02_water_elec (Hard Gate): Hofmann water electrolysis (2:1) & purification chain
class AirWaterEngine final : public IChemLabEngine {
public:
    AirWaterEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "chem_ch02"; }
    [[nodiscard]] std::string_view LabId() const noexcept override { return activeLabId_; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return 1u; }

    bool SupportsLab(std::string_view labId) const noexcept override;
    bool SelectLab(std::string_view labId) override;
    void Reset() override;

    ChemLabDispatchResult DispatchAction(
        const ChemActionEvent& action,
        ChemMisconceptionEngine* misconceptions = nullptr) override;

    [[nodiscard]] ChemistrySnapshot Snapshot(
        const ChemMisconceptionEngine* misconceptions = nullptr) const override;

private:
    void RecomputeAirO2();
    void RecomputeBurn();
    void RecomputeWaterElec();

    std::string activeLabId_ = "chem_ch02_air_o2";
    std::uint64_t lastTs_ = 0u;

    // 2.1 Air O2 measurement state
    std::string airReagent_ = "red_phosphorus"; // "red_phosphorus" | "charcoal"
    double doseLevel_ = 1.0;                    // 0.3 (insufficient), 1.0 (sufficient), 1.5 (excess)
    double leakRate_ = 0.0;                     // 0.0 .. 0.8
    double coolPct_ = 100.0;                    // 0 .. 100
    bool ignited_ = false;
    bool clampOpened_ = false;
    bool airPredLocked_ = false;
    int airCasesObservedMask_ = 0; // bit0=std, bit1=err_case

    // 2.2 O2 combustion state
    std::string burnSample_ = "red_phosphorus"; // "red_phosphorus"|"carbon"|"sulfur"|"iron"
    bool pureO2_ = true;
    bool bottleWaterCushion_ = true;
    bool checkedSmokeMist_ = false;
    bool checkedO2Role_ = false;

    // 2.4 Water electrolysis & purification state
    bool elecPowerOn_ = false;
    double elecSec_ = 0.0;
    bool splintTested_ = false;
    bool elecPredLocked_ = false;
    bool filterViolation_ = false;

    // Computed snapshot cache
    ChemistrySnapshot cached_;
};

} // namespace enjoyclass::chem
