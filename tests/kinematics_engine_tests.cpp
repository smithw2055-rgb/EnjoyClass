#include <cmath>
#include <cstdlib>
#include <iostream>
#include <string>

#include "enjoyclass/KinematicsEngine.hpp"

namespace {

bool NearlyEqual(double a, double b, double eps = 1e-2) {
    return std::fabs(a - b) <= eps;
}

void Require(bool condition, const char* message) {
    if (!condition) {
        std::cerr << "[FAIL] " << message << "\n";
        std::exit(1);
    }
}

} // namespace

int main() {
    using namespace enjoyclass;

    // 1. Exp 1: Dual-graph modes (Stationary / UniformLinear / UniformAccel)
    KinematicsEngine kin;
    kin.Configure(MotionMode::Stationary, 5.0, 0.0, 0.0);
    auto s0 = kin.EvaluateAt(6.0);
    Require(NearlyEqual(s0.positionM, 5.0), "stationary position should remain 5.0");
    Require(NearlyEqual(s0.velocityMs, 0.0), "stationary velocity should be 0.0");

    kin.Configure(MotionMode::UniformLinear, 0.0, 2.0, 0.0);
    auto series = kin.SampleSeries(10.0, 11u);
    Require(series.size() == 11u, "sample series count should be 11");
    Require(NearlyEqual(series.back().positionM, 20.0), "uniform linear final position should be 20.0");
    Require(NearlyEqual(series.back().velocityMs, 2.0), "uniform linear velocity should be 2.0");

    kin.Configure(MotionMode::UniformAccel, 0.0, 0.0, 0.5);
    auto acc = kin.EvaluateAt(4.0);
    Require(NearlyEqual(acc.positionM, 4.0), "uniform accel position at 4s should be 4.0");
    Require(NearlyEqual(acc.velocityMs, 2.0), "uniform accel velocity at 4s should be 2.0");

    const std::string snap = kin.BuildDualGraphSnapshotJson(
        4.0, InquiryStage::MicroModelView, MisconceptionTag::M_MOTION_GRAPH_CONFUSE);
    Require(snap.size() <= 512u, "compact snapshot must fit UiDataBus <= 512B");
    Require(snap.find("\"mode\":\"uniform_accel\"") != std::string::npos, "compact snapshot mode");

    // 2. Exp 2: 100m extreme contrast track (M_MOTION_AVG_SPEED counterexample)
    auto eqDist = KinematicsEngine::ComputeEqualDistance(50.0, 1.0, 50.0, 100.0);
    Require(NearlyEqual(eqDist.totalTimeSec, 50.5), "equal distance total time");
    Require(NearlyEqual(eqDist.averageSpeedMs, 1.98, 0.01), "equal distance avg speed");
    Require(NearlyEqual(eqDist.arithmeticMeanMs, 50.5), "equal distance arithmetic mean");
    Require(eqDist.firstSegmentTimePct > 99.0, "first segment should dominate time share");

    auto eqTime = KinematicsEngine::ComputeEqualTime(25.0, 1.0, 25.0, 100.0);
    Require(NearlyEqual(eqTime.averageSpeedMs, 50.5), "equal time avg speed equals arithmetic mean");
    Require(NearlyEqual(eqTime.firstSegmentTimePct, 50.0), "equal time share is 50%");

    // 3. Exp 3: Reference frame & pursuit/meet
    auto rel = KinematicsEngine::EvaluateRelativeMotion(80.0, 50.0, ReferenceFrame::ObjectA);
    Require(NearlyEqual(rel.vARelativeMs, 0.0), "reference frame object A relative speed is 0");
    Require(NearlyEqual(rel.vBRelativeMs, -30.0), "object B relative to A is -30");
    Require(NearlyEqual(rel.bgRelativeMs, -80.0), "background relative to A is -80");

    auto pursuit = KinematicsEngine::SolvePursuitOrMeet(20.0, 12.0, 40.0, false);
    Require(pursuit.willMeet, "faster pursuer should meet");
    Require(NearlyEqual(pursuit.meetTimeSec, 5.0), "pursuit meet time is 5s");
    Require(NearlyEqual(pursuit.meetPositionM, 100.0), "pursuit meet position is 100m");

    // 4. Issue #2: PhysicsSnapshot v2.0 envelope integration with KinematicsEngine + MisconceptionEngine
    MisconceptionEngine misconceptions;
    PhysicsSnapshot v2 = kin.BuildDualGraphSnapshot(
        4.0, InquiryStage::CognitiveConflict, &misconceptions, "sess_ch5_01", 4000u);
    const auto tag = misconceptions.OnPredictionLocked(v2, "pred_motion_st_horizontal_uniform");
    Require(tag.has_value() && *tag == MisconceptionTag::M_MOTION_GRAPH_CONFUSE, "Ch5 prediction trigger");

    v2.PushAction(ActionEvent{4200u, "mode_switch", "toggle", 0.0, "stationary"});
    v2.SetVisualCheck("stop_segment_st_vt_aligned", true, 4500u);
    misconceptions.SyncVisualObservations(v2.visualChecks);

    kin.Configure(MotionMode::Stationary, 5.0, 0.0, 0.0);
    kin.UpdateDualGraphSnapshot(v2, 4.5, InquiryStage::MicroModelView, &misconceptions, 4500u);

    const std::string v2Json = v2.ToJson();
    Require(v2Json.find("\"schema_version\":\"2.0.0\"") != std::string::npos, "v2 schema version");
    Require(v2Json.find("\"chapter_id\":\"g8a_ch05\"") != std::string::npos, "v2 chapter id");
    Require(v2Json.find("\"lab_id\":\"ch05_dual_graph\"") != std::string::npos, "v2 lab id");
    Require(
        v2Json.find("\"locked_prediction_id\":\"pred_motion_st_horizontal_uniform\"") != std::string::npos,
        "locked prediction must survive UpdateDualGraphSnapshot");
    Require(v2Json.find("\"state\":\"VERIFYING\"") != std::string::npos, "misconception state synced to VERIFYING");
    Require(v2Json.find("\"st_horizontal\":true") != std::string::npos, "kinematics domain_state st_horizontal");

    std::cout << "enjoyclass_kinematics_tests passed (Ch5 Exp 1-3 math & Snapshot v2.0 verified).\n";
    return 0;
}
