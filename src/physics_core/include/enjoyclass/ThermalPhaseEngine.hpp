#pragma once

#include <cstddef>
#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/ILabEngine.hpp"

namespace enjoyclass {

enum class ThermalLabMode : std::uint8_t {
    CrystalMelt = 0, // ch04_crystal_melt
    DoubleCup = 1,   // ch04_double_cup
    WhiteGas = 2,    // ch04_white_gas
};

enum class ThermalSubstance : std::uint8_t {
    Ice = 0,      // Crystalline, melting point 0.0 C
    Hypo = 1,     // Crystalline (sodium thiosulfate / 海波), melting point 48.0 C
    Paraffin = 2, // Amorphous (石蜡), no fixed melting plateau
};

enum class WhiteGasScene : std::uint8_t {
    Kettle = 0,   // Hot kettle spout: vapor rises & condenses upward
    Popsicle = 1, // Cold popsicle: ambient warm vapor condenses & sinks downward
};

enum class MagnifierZone : std::uint8_t {
    ZoneAGap = 0,   // Immediate spout gap: invisible single-molecule water vapor
    ZoneBCloud = 1, // 3cm away / around popsicle: visible liquid micro-droplets ("white gas")
};

struct ThermalCurvePoint {
    double tSec = 0.0;
    double tempC = 0.0;
    double latticePotentialRatio = 0.0;
    bool inMeltingPlateau = false;
};

struct DoubleCupResult {
    double outerTempC = 100.0;
    double innerTempC = 100.0;
    double pressureKpa = 101.325;
    double innerBoilingPointC = 100.0;
    double deltaTC = 0.0;
    double heatFluxW = 0.0;
    bool innerBoiling = false;
};

struct WhiteGasResult {
    WhiteGasScene scene = WhiteGasScene::Kettle;
    double roomTempC = 22.0;
    MagnifierZone magnifierZone = MagnifierZone::ZoneAGap;
    std::string_view phaseCode = "vapor";
    std::string_view particleStateCode = "invisible_vapor_molecules";
    std::string_view flowDirectionCode = "upward";
    bool isVisibleWhiteGas = false;
    double dropletDensityNorm = 0.0;
};

// Deterministic Chapter 4 Thermal Phase Change Engine (C++17, zero-dependency, /GR- safe).
// Models: (1) Crystal/Amorphous T-t melting & lattice energy, (2) Double-cup zero-deltaT & pressure boiling,
// and (3) Kettle/Popsicle "white gas" microscopic condensation zones.
class ThermalPhaseEngine final : public ILabEngine {
public:
    static constexpr double kStdAtmKpa = 101.325;
    static constexpr double kMinPressureKpa = 50.0;
    static constexpr double kMaxPressureKpa = 150.0;
    static constexpr double kDefaultHeatPowerW = 50.0;

    explicit ThermalPhaseEngine(ThermalLabMode mode = ThermalLabMode::CrystalMelt);

    // ILabEngine unified contract
    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "g8a_ch04"; }
    [[nodiscard]] std::string_view LabId() const noexcept override;
    void Reset() override;
    LabDispatchResult DispatchAction(
        const ActionEvent& action,
        MisconceptionEngine* misconceptions = nullptr) override;
    [[nodiscard]] PhysicsSnapshot Snapshot(
        const MisconceptionEngine* misconceptions = nullptr) const override;

    void SetLabMode(ThermalLabMode mode) noexcept;
    [[nodiscard]] ThermalLabMode LabMode() const noexcept { return labMode_; }

    // Exp 1: Crystal vs amorphous melting & heating integration
    void SetSubstance(ThermalSubstance substance) noexcept;
    void SetHeatPower(double watts) noexcept;
    void SetHeaterOn(bool on) noexcept { heaterOn_ = on; }
    void AdvanceTime(double dtSec) noexcept;

    [[nodiscard]] static bool IsCrystalline(ThermalSubstance substance) noexcept;
    [[nodiscard]] static double MeltingPointC(ThermalSubstance substance) noexcept;
    [[nodiscard]] static std::vector<ThermalCurvePoint> SampleMeltingCurve(
        ThermalSubstance substance,
        double heatInputW,
        double durationSec,
        std::size_t sampleCount);

    // Exp 2: Double-cup heat transfer & Clausius-Clapeyron pressure-boiling curve
    void ConfigureDoubleCup(double outerTempC, double innerTempC, double pressureKpa) noexcept;
    [[nodiscard]] static double ComputeBoilingPointC(double pressureKpa) noexcept;
    [[nodiscard]] static DoubleCupResult EvaluateDoubleCup(
        double outerTempC,
        double innerTempC,
        double pressureKpa) noexcept;
    [[nodiscard]] DoubleCupResult CurrentDoubleCup() const noexcept;

    // Exp 3: White gas microscopic particle magnifier
    void ConfigureWhiteGas(WhiteGasScene scene, double roomTempC, MagnifierZone zone) noexcept;
    [[nodiscard]] static WhiteGasResult EvaluateWhiteGas(
        WhiteGasScene scene,
        double roomTempC,
        MagnifierZone zone) noexcept;
    [[nodiscard]] WhiteGasResult CurrentWhiteGas() const noexcept;

    [[nodiscard]] ThermalState BuildThermalState() const;

    // Compact <= 512B JSON snapshot for AeroGUI2 UiDataBus slots.
    [[nodiscard]] std::string BuildCompactSnapshotJson(
        InquiryStage stage,
        MisconceptionTag activeTag) const;

private:
    void ResetMeltingStateForSubstance() noexcept;

    ThermalLabMode labMode_ = ThermalLabMode::CrystalMelt;

    // Exp 1 state
    ThermalSubstance substance_ = ThermalSubstance::Ice;
    double tempC_ = -10.0;
    double heatInputW_ = kDefaultHeatPowerW;
    bool heaterOn_ = true;
    double latticePotentialRatio_ = 0.0;
    double elapsedSec_ = 0.0;
    bool observedPlateau_ = false;

    // Exp 2 state
    double outerTempC_ = 100.0;
    double innerTempC_ = 100.0;
    double pressureKpa_ = kStdAtmKpa;

    // Exp 3 state
    WhiteGasScene whiteGasScene_ = WhiteGasScene::Kettle;
    double roomTempC_ = 22.0;
    MagnifierZone magnifierZone_ = MagnifierZone::ZoneAGap;
    bool inspectedZoneA_ = true;
    bool inspectedZoneB_ = false;

    PhysicsSnapshot sessionSnapshot_{};
};

} // namespace enjoyclass
