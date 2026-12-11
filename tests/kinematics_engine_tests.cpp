#include <cassert>
#include <cmath>
#include <iostream>

#include "enjoyclass/KinematicsEngine.hpp"

namespace {
bool NearlyEqual(double a, double b, double eps = 1e-2) {
    return std::fabs(a - b) <= eps;
}
} // namespace

int main() {
    using namespace enjoyclass;

    // 1. Exp 1: Dual-graph modes (Stationary / UniformLinear / UniformAccel)
    KinematicsEngine kin;
    kin.Configure(MotionMode::Stationary, 5.0, 0.0, 0.0);
    auto s0 = kin.EvaluateAt(6.0);
    assert(NearlyEqual(s0.positionM, 5.0));
    assert(NearlyEqual(s0.velocityMs, 0.0));

    kin.Configure(MotionMode::UniformLinear, 0.0, 2.0, 0.0);
    auto series = kin.SampleSeries(10.0, 11u);
    assert(series.size() == 11u);
    assert(NearlyEqual(series.back().positionM, 20.0));
    assert(NearlyEqual(series.back().velocityMs, 2.0));

    kin.Configure(MotionMode::UniformAccel, 0.0, 0.0, 0.5);
    auto acc = kin.EvaluateAt(4.0);
    assert(NearlyEqual(acc.positionM, 4.0));
    assert(NearlyEqual(acc.velocityMs, 2.0));

    const std::string snap = kin.BuildDualGraphSnapshotJson(
        4.0, InquiryStage::MicroModelView, MisconceptionTag::M_MOTION_GRAPH_CONFUSE);
    assert(snap.size() <= 512u);
    assert(snap.find("\"mode\":\"uniform_accel\"") != std::string::npos);

    // 2. Exp 2: 100m extreme contrast track (M_MOTION_AVG_SPEED counterexample)
    auto eqDist = KinematicsEngine::ComputeEqualDistance(50.0, 1.0, 50.0, 100.0);
    assert(NearlyEqual(eqDist.totalTimeSec, 50.5));
    assert(NearlyEqual(eqDist.averageSpeedMs, 1.98, 0.01));
    assert(NearlyEqual(eqDist.arithmeticMeanMs, 50.5));
    assert(eqDist.firstSegmentTimePct > 99.0);

    auto eqTime = KinematicsEngine::ComputeEqualTime(25.0, 1.0, 25.0, 100.0);
    assert(NearlyEqual(eqTime.averageSpeedMs, 50.5));
    assert(NearlyEqual(eqTime.firstSegmentTimePct, 50.0));

    // 3. Exp 3: Reference frame & pursuit/meet
    auto rel = KinematicsEngine::EvaluateRelativeMotion(80.0, 50.0, ReferenceFrame::ObjectA);
    assert(NearlyEqual(rel.vARelativeMs, 0.0));
    assert(NearlyEqual(rel.vBRelativeMs, -30.0));
    assert(NearlyEqual(rel.bgRelativeMs, -80.0));

    auto pursuit = KinematicsEngine::SolvePursuitOrMeet(20.0, 12.0, 40.0, false);
    assert(pursuit.willMeet);
    assert(NearlyEqual(pursuit.meetTimeSec, 5.0));
    assert(NearlyEqual(pursuit.meetPositionM, 100.0));

    std::cout << "enjoyclass_kinematics_tests passed (Ch5 Exp 1-3 deterministic math verified).\n";
    return 0;
}
