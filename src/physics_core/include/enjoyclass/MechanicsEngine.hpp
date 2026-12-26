#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/ILabEngine.hpp"

namespace enjoyclass {

enum class MechanicsLabMode : std::uint8_t {
    ElasticSpring = 0,   // bench_205          (7.1)
    GravitySlope = 1,    // ch07_gravity_slope (7.2)
    FrictionBench = 2,   // ch07_friction_bench(7.3)
    InteractionPair = 3, // bench_208          (7.4)
    BalancePair = 4,     // ch08_balance_pair  (8.1)
    GalileoTrack = 5,    // ch08_galileo_track (8.2)
    InertiaBrake = 6,    // ch08_inertia_brake (8.3)
};

// Deterministic Chapters 7-8 Force & Dynamics Engine (C++17, zero-dependency, /GR- safe).
// Supports g = 10.0 N/kg default with 9.8 / 10 toggle, exact static/kinetic friction switch,
// inclined-plane normal force G cos(theta), balance vs interaction body isolation,
// Galileo zero-mu extrapolation, and equal-braking-force inertia comparison.
class MechanicsEngine final : public ILabEngine {
public:
    static constexpr double kDefaultG = 10.0;

    explicit MechanicsEngine(MechanicsLabMode mode = MechanicsLabMode::GravitySlope);

    [[nodiscard]] std::string_view ChapterId() const noexcept override;
    [[nodiscard]] std::string_view LabId() const noexcept override;
    void Reset() override;
    LabDispatchResult DispatchAction(
        const ActionEvent& action,
        MisconceptionEngine* misconceptions = nullptr) override;
    [[nodiscard]] PhysicsSnapshot Snapshot(
        const MisconceptionEngine* misconceptions = nullptr) const override;

    void SetLabMode(MechanicsLabMode mode) noexcept;
    [[nodiscard]] MechanicsLabMode LabMode() const noexcept { return labMode_; }

    void SetGravityConstant(double g) noexcept;
    void SetMassKg(double massKg) noexcept;
    void SetSlopeDeg(double deg) noexcept;
    void SetMu(double mu) noexcept;
    void SetPullForceN(double pullN) noexcept;
    void SetWalkPushMode(bool enabled) noexcept;
    void SetTablePresent(bool present) noexcept;
    void SetSameBodyHighlight(bool sameBody) noexcept;
    void SetV0Ms(double v0Ms) noexcept;
    void SetBrakeForceN(double brakeN) noexcept;
    void SetSpringPullN(double pullN) noexcept;
    void SetRefCar(double refMassKg, double refV0Ms) noexcept;

    [[nodiscard]] MechanicsState BuildState() const;

private:
    void CheckVisualGates(MisconceptionEngine* misconceptions);

    MechanicsLabMode labMode_ = MechanicsLabMode::GravitySlope;
    double g_ = kDefaultG;
    double massKg_ = 2.0;
    double springK_ = 100.0;
    double springPullN_ = 0.0;
    double slopeDeg_ = 30.0;
    double mu_ = 0.25;
    double pullN_ = 0.0;
    bool walkPushMode_ = false;
    bool tablePresent_ = true;
    bool sameBodyHighlight_ = true;
    double v0Ms_ = 4.0;
    double brakeForceN_ = 10.0;
    double refMassKg_ = 1.0;
    double refV0Ms_ = 4.0;

    bool sawSlopeChange_ = false;
    bool sawZeroMu_ = false;
    bool sawSlidingAccel_ = false;
    bool sawWalkOrIce_ = false;
    bool sawTableRemoved_ = false;
    bool sawBrakeCompare_ = false;

    PhysicsSnapshot sessionSnapshot_{};
};

} // namespace enjoyclass
