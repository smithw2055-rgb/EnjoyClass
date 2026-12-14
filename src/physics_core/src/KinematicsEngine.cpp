#include "enjoyclass/KinematicsEngine.hpp"

#include <algorithm>
#include <cmath>

namespace enjoyclass {

namespace {

constexpr double kMinPositive = 1e-6;

std::string_view ModeName(MotionMode mode) noexcept {
    switch (mode) {
        case MotionMode::Stationary: return "stationary";
        case MotionMode::UniformLinear: return "uniform_linear";
        case MotionMode::UniformAccel: return "uniform_accel";
    }
    return "stationary";
}

} // namespace

void KinematicsEngine::Configure(MotionMode mode, double s0M, double v0Ms, double accelMs2) noexcept {
    mode_ = mode;
    s0M_ = s0M;
    v0Ms_ = v0Ms;
    accelMs2_ = accelMs2;
}

KinematicsSample KinematicsEngine::EvaluateAt(double tSec) const noexcept {
    const double t = std::max(0.0, tSec);
    KinematicsSample out;
    out.tSec = t;
    switch (mode_) {
        case MotionMode::Stationary:
            out.positionM = s0M_;
            out.velocityMs = 0.0;
            out.accelMs2 = 0.0;
            break;
        case MotionMode::UniformLinear:
            out.positionM = s0M_ + v0Ms_ * t;
            out.velocityMs = v0Ms_;
            out.accelMs2 = 0.0;
            break;
        case MotionMode::UniformAccel:
            out.positionM = s0M_ + v0Ms_ * t + 0.5 * accelMs2_ * t * t;
            out.velocityMs = v0Ms_ + accelMs2_ * t;
            out.accelMs2 = accelMs2_;
            break;
    }
    return out;
}

std::vector<KinematicsSample> KinematicsEngine::SampleSeries(
    double tMaxSec,
    std::size_t sampleCount) const {
    std::vector<KinematicsSample> series;
    if (sampleCount < 2u) {
        sampleCount = 2u;
    }
    const double tMax = std::max(kMinPositive, tMaxSec);
    series.reserve(sampleCount);
    const double dt = tMax / static_cast<double>(sampleCount - 1u);
    for (std::size_t i = 0; i < sampleCount; ++i) {
        series.push_back(EvaluateAt(dt * static_cast<double>(i)));
    }
    return series;
}

TwoSegmentSpeedResult KinematicsEngine::ComputeEqualDistance(
    double s1M, double v1Ms, double s2M, double v2Ms) noexcept {
    TwoSegmentSpeedResult res;
    res.s1M = std::max(0.0, s1M);
    res.s2M = std::max(0.0, s2M);
    const double v1 = std::max(kMinPositive, v1Ms);
    const double v2 = std::max(kMinPositive, v2Ms);
    res.t1Sec = res.s1M / v1;
    res.t2Sec = res.s2M / v2;
    res.totalDistanceM = res.s1M + res.s2M;
    res.totalTimeSec = res.t1Sec + res.t2Sec;
    res.averageSpeedMs = (res.totalTimeSec > kMinPositive)
        ? (res.totalDistanceM / res.totalTimeSec)
        : 0.0;
    res.arithmeticMeanMs = 0.5 * (v1 + v2);
    res.firstSegmentTimePct = (res.totalTimeSec > kMinPositive)
        ? (100.0 * res.t1Sec / res.totalTimeSec)
        : 0.0;
    return res;
}

TwoSegmentSpeedResult KinematicsEngine::ComputeEqualTime(
    double t1Sec, double v1Ms, double t2Sec, double v2Ms) noexcept {
    TwoSegmentSpeedResult res;
    res.t1Sec = std::max(0.0, t1Sec);
    res.t2Sec = std::max(0.0, t2Sec);
    const double v1 = std::max(0.0, v1Ms);
    const double v2 = std::max(0.0, v2Ms);
    res.s1M = v1 * res.t1Sec;
    res.s2M = v2 * res.t2Sec;
    res.totalDistanceM = res.s1M + res.s2M;
    res.totalTimeSec = res.t1Sec + res.t2Sec;
    res.averageSpeedMs = (res.totalTimeSec > kMinPositive)
        ? (res.totalDistanceM / res.totalTimeSec)
        : 0.0;
    res.arithmeticMeanMs = 0.5 * (v1 + v2);
    res.firstSegmentTimePct = (res.totalTimeSec > kMinPositive)
        ? (100.0 * res.t1Sec / res.totalTimeSec)
        : 0.0;
    return res;
}

RelativeMotionResult KinematicsEngine::EvaluateRelativeMotion(
    double vAGroundMs, double vBGroundMs, ReferenceFrame frame) noexcept {
    RelativeMotionResult res;
    res.vAGroundMs = vAGroundMs;
    res.vBGroundMs = vBGroundMs;
    double frameV = 0.0;
    if (frame == ReferenceFrame::ObjectA) {
        frameV = vAGroundMs;
    } else if (frame == ReferenceFrame::ObjectB) {
        frameV = vBGroundMs;
    }
    res.vARelativeMs = vAGroundMs - frameV;
    res.vBRelativeMs = vBGroundMs - frameV;
    res.bgRelativeMs = -frameV;
    return res;
}

PursuitMeetResult KinematicsEngine::SolvePursuitOrMeet(
    double vAMs, double vBMs, double initialGapM, bool oppositeDirection) noexcept {
    PursuitMeetResult res;
    const double gap = std::max(0.0, initialGapM);
    const double closingSpeed = oppositeDirection ? (vAMs + vBMs) : (vAMs - vBMs);
    if (closingSpeed <= kMinPositive) {
        res.willMeet = false;
        return res;
    }
    res.willMeet = true;
    res.meetTimeSec = gap / closingSpeed;
    res.meetPositionM = vAMs * res.meetTimeSec;
    return res;
}

std::string KinematicsEngine::BuildDualGraphSnapshotJson(
    double tSec,
    InquiryStage stage,
    MisconceptionTag activeTag) const {
    const KinematicsSample sample = EvaluateAt(tSec);
    PhysicsSnapshotBuilder builder;
    return builder
        .SetContext(5u, 1u, stage, MisconceptionEngine::TagCode(activeTag))
        .AddString("mode", ModeName(mode_))
        .AddNumber("t_s", sample.tSec, 2)
        .AddNumber("s_m", sample.positionM, 2)
        .AddNumber("v_ms", sample.velocityMs, 2)
        .AddNumber("a_ms2", sample.accelMs2, 2)
        .AddBool("stHorizontal", mode_ == MotionMode::Stationary)
        .AddBool("vtHorizontal", mode_ == MotionMode::Stationary || mode_ == MotionMode::UniformLinear)
        .BuildJson();
}

KinematicsState KinematicsEngine::BuildKinematicsState(
    double tSec,
    bool cursorLocked,
    std::string_view segmentLabel) const {
    const KinematicsSample sample = EvaluateAt(tSec);
    KinematicsState state;
    state.mode = std::string(ModeName(mode_));
    state.tSec = sample.tSec;
    state.sM = sample.positionM;
    state.vMs = sample.velocityMs;
    state.accelMs2 = sample.accelMs2;
    state.stSlope = sample.velocityMs;
    state.stHorizontal = (mode_ == MotionMode::Stationary);
    state.vtHorizontal = (mode_ == MotionMode::Stationary || mode_ == MotionMode::UniformLinear);
    state.segmentLabel = std::string(segmentLabel);
    state.cursorLocked = cursorLocked;
    return state;
}

PhysicsSnapshot KinematicsEngine::BuildDualGraphSnapshot(
    double tSec,
    InquiryStage stage,
    const MisconceptionEngine* misconceptions,
    std::string_view sessionId,
    std::uint64_t tickMs) const {
    PhysicsSnapshot snapshot;
    snapshot.sessionId = std::string(sessionId);
    UpdateDualGraphSnapshot(snapshot, tSec, stage, misconceptions, tickMs);
    return snapshot;
}

void KinematicsEngine::UpdateDualGraphSnapshot(
    PhysicsSnapshot& snapshot,
    double tSec,
    InquiryStage stage,
    const MisconceptionEngine* misconceptions,
    std::uint64_t tickMs) const {
    snapshot.chapterId = "g8a_ch05";
    snapshot.labId = "ch05_dual_graph";
    snapshot.tickMs = tickMs;
    snapshot.stage = stage;
    snapshot.domainState = BuildKinematicsState(tSec);
    if (misconceptions != nullptr) {
        misconceptions->PopulateSnapshot(snapshot);
    }
}

} // namespace enjoyclass
