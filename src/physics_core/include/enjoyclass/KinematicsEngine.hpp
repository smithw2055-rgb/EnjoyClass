#pragma once

#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/ILabEngine.hpp"
#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/PhysicsSnapshot.hpp"

namespace enjoyclass {

enum class MotionMode : std::uint8_t {
    Stationary = 0,     // s(t) = s0, v(t) = 0
    UniformLinear = 1,  // s(t) = s0 + v0 * t, v(t) = v0
    UniformAccel = 2,   // s(t) = s0 + v0 * t + 0.5 * a * t^2, v(t) = v0 + a * t
};

struct KinematicsSample {
    double tSec = 0.0;
    double positionM = 0.0;
    double velocityMs = 0.0;
    double accelMs2 = 0.0;
};

struct TwoSegmentSpeedResult {
    double s1M = 0.0;
    double s2M = 0.0;
    double t1Sec = 0.0;
    double t2Sec = 0.0;
    double totalDistanceM = 0.0;
    double totalTimeSec = 0.0;
    double averageSpeedMs = 0.0;
    double arithmeticMeanMs = 0.0;
    double firstSegmentTimePct = 0.0;
};

enum class ReferenceFrame : std::uint8_t {
    Ground = 0,
    ObjectA = 1,
    ObjectB = 2,
};

struct RelativeMotionResult {
    double vAGroundMs = 0.0;
    double vBGroundMs = 0.0;
    double vARelativeMs = 0.0;
    double vBRelativeMs = 0.0;
    double bgRelativeMs = 0.0;
};

struct PursuitMeetResult {
    bool willMeet = false;
    double meetTimeSec = 0.0;
    double meetPositionM = 0.0;
};

class KinematicsEngine final : public ILabEngine {
public:
    KinematicsEngine();

    // ILabEngine unified contract
    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "g8a_ch05"; }
    [[nodiscard]] std::string_view LabId() const noexcept override { return "ch05_dual_graph"; }
    void Reset() override;
    LabDispatchResult DispatchAction(
        const ActionEvent& action,
        MisconceptionEngine* misconceptions = nullptr) override;
    [[nodiscard]] PhysicsSnapshot Snapshot(
        const MisconceptionEngine* misconceptions = nullptr) const override;

    void Configure(MotionMode mode, double s0M, double v0Ms, double accelMs2) noexcept;
    [[nodiscard]] MotionMode Mode() const noexcept { return mode_; }

    [[nodiscard]] KinematicsSample EvaluateAt(double tSec) const noexcept;
    [[nodiscard]] std::vector<KinematicsSample> SampleSeries(double tMaxSec, std::size_t sampleCount) const;

    // Exp 2: 100 m extreme contrast track (equal distance vs equal time).
    [[nodiscard]] static TwoSegmentSpeedResult ComputeEqualDistance(
        double s1M, double v1Ms, double s2M, double v2Ms) noexcept;
    [[nodiscard]] static TwoSegmentSpeedResult ComputeEqualTime(
        double t1Sec, double v1Ms, double t2Sec, double v2Ms) noexcept;

    // Exp 3: Reference frame switching & pursuit/meet solver.
    [[nodiscard]] static RelativeMotionResult EvaluateRelativeMotion(
        double vAGroundMs, double vBGroundMs, ReferenceFrame frame) noexcept;
    [[nodiscard]] static PursuitMeetResult SolvePursuitOrMeet(
        double vAMs, double vBMs, double initialGapM, bool oppositeDirection) noexcept;

    // Compact <= 512B JSON snapshot for AeroGUI2 UiDataBus slots.
    [[nodiscard]] std::string BuildDualGraphSnapshotJson(
        double tSec,
        InquiryStage stage,
        MisconceptionTag activeTag) const;

    // PhysicsSnapshot v2.0 domain payload & envelope builders.
    [[nodiscard]] KinematicsState BuildKinematicsState(
        double tSec,
        bool cursorLocked = false,
        std::string_view segmentLabel = {}) const;

    [[nodiscard]] PhysicsSnapshot BuildDualGraphSnapshot(
        double tSec,
        InquiryStage stage,
        const MisconceptionEngine* misconceptions = nullptr,
        std::string_view sessionId = {},
        std::uint64_t tickMs = 0u) const;

    void UpdateDualGraphSnapshot(
        PhysicsSnapshot& snapshot,
        double tSec,
        InquiryStage stage,
        const MisconceptionEngine* misconceptions = nullptr,
        std::uint64_t tickMs = 0u) const;

private:
    MotionMode mode_ = MotionMode::Stationary;
    double s0M_ = 5.0;
    double v0Ms_ = 0.0;
    double accelMs2_ = 0.0;
    double currentTSec_ = 0.0;
    bool observedStationary_ = false;
    bool observedUniform_ = false;
    PhysicsSnapshot sessionSnapshot_{};
};

} // namespace enjoyclass
