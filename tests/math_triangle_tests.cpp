#include <iostream>

#include "enjoyclass/math/MathMisconceptionEngine.hpp"
#include "enjoyclass/math/TriangleProofEngine.hpp"

#define CHECK(cond)                                                                             \
    do {                                                                                        \
        if (!(cond)) {                                                                          \
            std::cerr << "CHECK FAILED at " << __FILE__ << ":" << __LINE__ << ": " #cond "\n"; \
            return 1;                                                                           \
        }                                                                                       \
    } while (0)

int main() {
    using namespace enjoyclass::math;

    MathMisconceptionEngine misc;
    TriangleProofEngine engine;

    // 1.1 Triangle sides & obtuse external altitude
    CHECK(engine.SelectCoach("math_ch01_tri_seg_angle"));
    auto r = engine.DispatchAction({100, "strat", "select_strategy", 0.0, "altitude_inside_only"}, &misc);
    CHECK(!r.accepted);
    CHECK(misc.Record(MathMisconceptionTag::M_MATH_TRI_ALTITUDE_OUT).status == MathMisconceptionStatus::CounterEvidenceObserved);

    r = engine.DispatchAction({200, "odd_third_sides", "submit_slot", 0.0, "5, 7, 9"}, &misc);
    CHECK(r.accepted);
    r = engine.DispatchAction({250, "altitude_angle", "submit_slot", 0.0, "60 或 20"}, &misc);
    CHECK(r.accepted);

    // 1.2 Congruence vertex order
    CHECK(engine.SelectCoach("math_ch01_cong_corresp"));
    r = engine.DispatchAction({300, "right_tri", "submit_slot", 0.0, "AED"}, &misc);
    CHECK(!r.accepted);
    CHECK(misc.Record(MathMisconceptionTag::M_MATH_CONG_VERTEX_ORDER).triggerCount >= 1u);
    r = engine.DispatchAction({350, "right_tri", "submit_slot", 0.0, "ADE"}, &misc);
    CHECK(r.accepted);

    // 1.3 ★ Hard gate: SSA counter-example + HL right-angle precondition
    CHECK(engine.SelectCoach("math_ch01_cong_criteria"));
    CHECK(engine.IsHardGate());
    CHECK(!engine.Snapshot(&misc).sessionMeta.hardGateCleared);
    // Cannot consolidate before prediction & counter-evidence
    CHECK(!engine.DispatchAction({400, "rule", "consolidate_rule", 1.0, "rule_correct"}, &misc).accepted);
    CHECK(engine.DispatchAction({410, "pred", "lock_prediction", 0.0, "ssa_always_congruent"}, &misc).accepted);
    CHECK(engine.DispatchAction({420, "compass", "pose_param", 0.8, ""}, &misc).accepted);
    // HL without right angle proof must fail
    r = engine.DispatchAction({430, "crit", "submit_slot", 0.0, "HL"}, &misc);
    CHECK(!r.accepted);
    CHECK(misc.Record(MathMisconceptionTag::M_MATH_CONG_HL_NON_RIGHT).triggerCount >= 1u);
    // Decode right angle -> HL succeeds
    CHECK(engine.DispatchAction({440, "right_angle_proven", "decode_clue", 0.0, "∠ADB=∠ADC=90°"}, &misc).accepted);
    CHECK(engine.DispatchAction({450, "crit", "submit_slot", 0.0, "HL"}, &misc).accepted);
    // Consolidate rule -> clears 1.3 hard gate
    CHECK(engine.DispatchAction({460, "rule", "consolidate_rule", 1.0, "rule_correct"}, &misc).accepted);
    CHECK(engine.Snapshot(&misc).sessionMeta.hardGateCleared);

    // 1.4 Bisectors & shortest path
    CHECK(engine.SelectCoach("math_ch01_bisectors"));
    CHECK(!engine.DispatchAction({500, "s", "select_strategy", 0.0, "oblique_equal"}, &misc).accepted);
    CHECK(!engine.DispatchAction({510, "s", "select_strategy", 0.0, "connect_same_side"}, &misc).accepted);
    CHECK(engine.DispatchAction({520, "s", "select_strategy", 0.0, "aux_perp_to_side"}, &misc).accepted);

    // 1.5 ★ Hard gate: Isosceles 3,7 filter & 3-lines on leg rejection
    CHECK(engine.SelectCoach("math_ch01_isosceles"));
    CHECK(engine.IsHardGate());
    CHECK(engine.DispatchAction({600, "pred", "lock_prediction", 0.0, "two_perimeters_13_17"}, &misc).accepted);
    CHECK(!engine.DispatchAction({610, "perim", "submit_slot", 0.0, "13, 17"}, &misc).accepted);
    CHECK(engine.DispatchAction({620, "caseA", "pose_param", 0.2, ""}, &misc).accepted);
    CHECK(engine.DispatchAction({630, "caseB", "pose_param", 0.8, ""}, &misc).accepted);
    CHECK(engine.DispatchAction({640, "perim", "submit_slot", 0.0, "17"}, &misc).accepted);
    CHECK(engine.DispatchAction({650, "rule", "consolidate_rule", 1.0, "rule_correct"}, &misc).accepted);
    CHECK(engine.Snapshot(&misc).sessionMeta.hardGateCleared);

    // Capstone models M01..M03
    CHECK(engine.SelectCoach("MODEL-M01"));
    CHECK(engine.DispatchAction({700, "ad_range", "submit_slot", 0.0, "2 < AD < 7"}, &misc).accepted);
    CHECK(engine.SelectCoach("MODEL-M02"));
    CHECK(engine.DispatchAction({710, "rot", "pose_param", 0.8, ""}, &misc).accepted);
    CHECK(engine.SelectCoach("MODEL-M03"));
    CHECK(engine.DispatchAction({720, "min_perim", "submit_slot", 0.0, "6"}, &misc).accepted);

    std::cout << "enjoyclass_math_triangle_tests PASSED\n";
    return 0;
}
