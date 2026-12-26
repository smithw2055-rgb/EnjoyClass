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

KinematicsEngine::KinematicsEngine() {
    Reset();
}

void KinematicsEngine::Reset() {
    mode_ = MotionMode::Stationary;
    s0M_ = 5.0;
    v0Ms_ = 0.0;
    accelMs2_ = 0.0;
    currentTSec_ = 0.0;
    observedStationary_ = false;
    observedUniform_ = false;
    sessionSnapshot_.ResetSession();
    sessionSnapshot_.chapterId = std::string(ChapterId());
    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildKinematicsState(currentTSec_);
}

LabDispatchResult KinematicsEngine::DispatchAction(
    const ActionEvent& action,
    MisconceptionEngine* misconceptions) {
    LabDispatchResult res;
    sessionSnapshot_.tickMs = action.timestampMs;

    if (action.eventType == "lock_prediction" || action.controlId == "prediction") {
        const bool locked = sessionSnapshot_.LockPrediction(action.stringValue);
        if (!locked) {
            res.accepted = false;
            res.errorMessage = "prediction already locked or empty";
            return res;
        }
        sessionSnapshot_.PushAction(action);
        if (misconceptions != nullptr) {
            if (const auto tag = misconceptions->OnPredictionLocked(action.stringValue); tag.has_value()) {
                res.newlyTriggeredTags.push_back(*tag);
            }
        }
        sessionSnapshot_.stage = InquiryStage::HandsOnInquiry;
        res.accepted = true;
    } else if (action.controlId == "mode_switch") {
        if (action.stringValue == "stationary") {
            Configure(MotionMode::Stationary, 5.0, 0.0, 0.0);
            observedStationary_ = true;
        } else if (action.stringValue == "uniform_linear") {
            Configure(MotionMode::UniformLinear, 0.0, 2.0, 0.0);
            observedUniform_ = true;
        } else if (action.stringValue == "uniform_accel") {
            Configure(MotionMode::UniformAccel, 0.0, 0.0, 0.5);
        } else if (action.stringValue == "stop_segment") {
            Configure(MotionMode::Stationary, 5.0, 0.0, 0.0);
            observedStationary_ = true;
        } else if (action.stringValue == "free_drag") {
            Configure(MotionMode::UniformLinear, 0.0, 0.0, 0.0);
        } else {
            res.accepted = false;
            res.errorMessage = "unknown motion mode";
            return res;
        }
        sessionSnapshot_.PushAction(action);
        if (observedStationary_ && observedUniform_) {
            sessionSnapshot_.SetVisualCheck("stop_segment_st_vt_aligned", true, action.timestampMs);
            if (misconceptions != nullptr) {
                misconceptions->SyncVisualObservations(sessionSnapshot_.visualChecks);
            }
        }
        if (sessionSnapshot_.stage == InquiryStage::CognitiveConflict) {
            sessionSnapshot_.stage = InquiryStage::HandsOnInquiry;
        }
        res.accepted = true;
    } else if (action.controlId == "scrub_time_s") {
        currentTSec_ = std::max(0.0, action.numericValue);
        sessionSnapshot_.PushAction(action);
        sessionSnapshot_.stage = InquiryStage::MicroModelView;
        res.accepted = true;
    } else if (action.controlId == "cart_free_drag_m") {
        Configure(MotionMode::Stationary, std::max(0.0, action.numericValue), 0.0, 0.0);
        sessionSnapshot_.PushAction(action);
        sessionSnapshot_.stage = InquiryStage::HandsOnInquiry;
        res.accepted = true;
    } else if (action.controlId == "graph_match_st_horizontal" ||
               action.controlId == "graph_match_vt_horizontal") {
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else {
        res.accepted = false;
        res.errorMessage = "unhandled kinematics control_id";
        return res;
    }

    if (misconceptions != nullptr) {
        ActionWindowContext ctx;
        ctx.motionDualGraphActive = true;
        const auto windowTags = misconceptions->EvaluateActionWindow(sessionSnapshot_.recentActions, ctx);
        for (const auto tag : windowTags) {
            res.newlyTriggeredTags.push_back(tag);
        }
    }

    sessionSnapshot_.domainState = BuildKinematicsState(currentTSec_);
    if (misconceptions != nullptr) {
        misconceptions->PopulateSnapshot(sessionSnapshot_);
    }
    return res;
}

PhysicsSnapshot KinematicsEngine::Snapshot(const MisconceptionEngine* misconceptions) const {
    PhysicsSnapshot out = sessionSnapshot_;
    out.chapterId = std::string(ChapterId());
    out.labId = std::string(LabId());
    out.domainState = BuildKinematicsState(currentTSec_);
    if (misconceptions != nullptr) {
        misconceptions->PopulateSnapshot(out);
    }
    return out;
}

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
    if (gap <= kMinPositive && !oppositeDirection && std::fabs(closingSpeed) <= kMinPositive) {
        res.willMeet = true;
        res.meetTimeSec = 0.0;
        res.meetPositionM = 0.0;
        return res;
    }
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
    state.stHorizontal = (std::fabs(sample.velocityMs) < 1e-6 && std::fabs(sample.accelMs2) < 1e-6);
    state.vtHorizontal = (std::fabs(sample.accelMs2) < 1e-6);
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
