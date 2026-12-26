#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/ILabEngine.hpp"

namespace enjoyclass {

enum class FluidLabMode : std::uint8_t {
    SolidPressure = 0,  // ch09_solid_pressure  (9.1)
    LiquidVessels = 1,  // ch09_liquid_vessels  (9.2)
    AtmosPressure = 2,  // ch09_atmos_pressure  (9.3)
    BuoyancyDepth = 3,  // ch09_buoyancy_depth  (9.4)
    FloatBoat = 4,      // ch09_float_boat      (9.5)
};

// Deterministic Chapter 9 Pressure & Buoyancy Engine (C++17, zero-dependency, /GR- safe).
// Delegates domain math to decoupled Ch9PressureSolver and Ch9BuoyancySolver.
class FluidBuoyancyEngine final : public ILabEngine {
public:
    static constexpr double kDefaultG = 10.0;
    static constexpr double kWaterDensityKgM3 = 1000.0;
    static constexpr double kMercuryDensityKgM3 = 13600.0;
    static constexpr double kStdAtmKpa = 101.325;

    explicit FluidBuoyancyEngine(FluidLabMode mode = FluidLabMode::LiquidVessels);

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "g8b_ch09"; }
    [[nodiscard]] std::string_view LabId() const noexcept override;
    void Reset() override;
    LabDispatchResult DispatchAction(
        const ActionEvent& action,
        MisconceptionEngine* misconceptions = nullptr) override;
    [[nodiscard]] PhysicsSnapshot Snapshot(
        const MisconceptionEngine* misconceptions = nullptr) const override;

    void SetLabMode(FluidLabMode mode) noexcept;
    [[nodiscard]] FluidLabMode LabMode() const noexcept { return labMode_; }

    void SetGravityConstant(double g) noexcept;
    void SetPlacementMode(std::string_view mode) noexcept;
    void SetSlopeDeg(double deg) noexcept;
    void SetHandForceN(double handN) noexcept;
    void SetVesselShape(std::string_view shape) noexcept;
    void SetLiquidDensityKgM3(double rho) noexcept;
    void SetDepthCm(double depthCm) noexcept;
    void SetUTubeAirLeak(bool leak) noexcept;
    void SetInnerPressureKpa(double pInKpa) noexcept;
    void SetOuterPressureKpa(double pOutKpa) noexcept;
    void SetTubeAirBubbleKpa(double airKpa) noexcept;
    void SetCupSealed(bool sealed) noexcept;
    void SetWinchDepthCm(double depthCm) noexcept;
    void SetOverflowCupFull(bool full) noexcept;
    void SetReverseBucketOrder(bool reversed) noexcept;
    void SetStoneDropped(bool dropped) noexcept;

    [[nodiscard]] double EvalIceMeltDeltaMm(double iceMassKg = 1.0) const noexcept;
    [[nodiscard]] double EvalHydrometerDepthCm(double massG = 20.0, double areaCm2 = 2.0) const noexcept;
    [[nodiscard]] double EvalBernoulliLiftPa(double vBottomMs, double vTopMs) const noexcept;

    [[nodiscard]] FluidBuoyancyState BuildState() const;

private:
    void CheckVisualGates(MisconceptionEngine* misconceptions);

    FluidLabMode labMode_ = FluidLabMode::LiquidVessels;
    double g_ = kDefaultG;

    // 9.1 Solid pressure
    std::string placementMode_ = "horizontal";
    double massKg_ = 2.0;
    double slopeDeg_ = 0.0;
    double handForceN_ = 0.0;
    double contactAreaM2_ = 0.01;

    // 9.2 Liquid pressure
    std::string vesselShape_ = "cylinder";
    double liquidDensityKgM3_ = kWaterDensityKgM3;
    double depthCm_ = 20.0;
    bool utubeAirLeak_ = false;

    // 9.3 Atmospheric pressure
    double pOutKpa_ = kStdAtmKpa;
    double pInKpa_ = kStdAtmKpa;
    double tubeAirBubbleKpa_ = 0.0;
    bool cupSealed_ = false;

    // 9.4 Buoyancy depth & Archimedes 4-step order
    double blockHeightCm_ = 10.0;
    double blockAreaCm2_ = 100.0;
    double blockMassKg_ = 2.0;
    double winchDepthCm_ = 0.0;
    bool overflowCupFull_ = true;
    bool reverseBucketOrder_ = false;

    // 9.5 Float/sink & stone-in-boat
    bool stoneDropped_ = false;
    double stoneMassKg_ = 2.0;
    double stoneDensityKgM3_ = 2500.0;
    double poolAreaM2_ = 0.20;

    bool sawNonHorizontal_ = false;
    int vesselShapesSeenMask_ = 0; // bit0=wide_top, bit1=cylinder, bit2=narrow_tube
    bool sawPressureDiff_ = false;
    bool sawPartialDepth_ = false;
    bool sawSubmergedDeep_ = false;
    bool sawStoneDropped_ = false;

    PhysicsSnapshot sessionSnapshot_{};
};

} // namespace enjoyclass
