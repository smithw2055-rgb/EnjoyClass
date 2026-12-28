#include <iostream>

#include "enjoyclass/math/CoordTransformEngine.hpp"
#include "enjoyclass/math/LinearFunctionEngine.hpp"
#include "enjoyclass/math/MathMisconceptionEngine.hpp"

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
    CoordTransformEngine coord;
    LinearFunctionEngine linear;

    // 4.1 Quadrant & axis distance swap
    CHECK(coord.SelectCoach("math_ch04_coord_quadrant"));
    CHECK(!coord.DispatchAction({100, "s", "select_strategy", 0.0, "dist_x_is_abs_x"}, &misc).accepted);
    CHECK(!coord.DispatchAction({110, "dist_to_x_axis", "submit_slot", 0.0, "3"}, &misc).accepted);
    CHECK(coord.DispatchAction({120, "dist_to_x_axis", "submit_slot", 0.0, "4"}, &misc).accepted);

    // 4.2 Mirror & shift
    CHECK(coord.SelectCoach("math_ch04_coord_transform"));
    CHECK(!coord.DispatchAction({200, "mirror_y_point", "submit_slot", 0.0, "(3,-4)"}, &misc).accepted);
    CHECK(coord.DispatchAction({210, "mirror_y_point", "submit_slot", 0.0, "(-3,4)"}, &misc).accepted);

    // MODEL-M06 bounding box area = 12 & K-model 90 deg rotation = (6,3)
    CHECK(coord.SelectCoach("MODEL-M06"));
    CHECK(coord.DispatchAction({250, "area", "submit_slot", 0.0, "12"}, &misc).accepted);
    CHECK(coord.DispatchAction({260, "rot90_cw_point", "submit_slot", 0.0, "(6, 3)"}, &misc).accepted);

    // 5.1 Function single-value & domain with hole
    CHECK(linear.SelectCoach("math_ch05_func_domain"));
    CHECK(!linear.DispatchAction({300, "s", "select_strategy", 0.0, "y2_eq_x_is_func"}, &misc).accepted);
    CHECK(!linear.DispatchAction({310, "dom", "submit_slot", 0.0, "x >= -2"}, &misc).accepted);
    CHECK(linear.DispatchAction({320, "dom", "submit_slot", 0.0, "x >= -2 且 x != 1"}, &misc).accepted);

    // 5.2 Linear parameter k != 0
    CHECK(linear.SelectCoach("math_ch05_linear_param"));
    CHECK(!linear.DispatchAction({400, "m", "submit_slot", 0.0, "±3"}, &misc).accepted);
    CHECK(misc.Record(MathMisconceptionTag::M_MATH_LINEAR_K_ZERO_MISS).triggerCount >= 1u);
    CHECK(linear.DispatchAction({410, "m", "submit_slot", 0.0, "-3"}, &misc).accepted);

    // 5.3 Linear graph shift y=-2(x-2)+3-1 -> y=-2x+6
    CHECK(linear.SelectCoach("math_ch05_linear_kb_graph"));
    CHECK(!linear.DispatchAction({500, "formula", "submit_slot", 0.0, "y=-2x"}, &misc).accepted);
    CHECK(linear.DispatchAction({510, "formula", "submit_slot", 0.0, "y = -2x + 6"}, &misc).accepted);

    // 5.4 Piecewise segment 2 not through origin -> y=4x-15
    CHECK(linear.SelectCoach("math_ch05_linear_piecewise"));
    CHECK(!linear.DispatchAction({600, "s", "select_strategy", 0.0, "seg2_proportional"}, &misc).accepted);
    CHECK(linear.DispatchAction({610, "seg2", "submit_slot", 0.0, "y=4x-15"}, &misc).accepted);

    // 5.5 ★ Hard gate: intersection inequality x < -1
    CHECK(linear.SelectCoach("math_ch05_linear_eq_ineq"));
    CHECK(linear.IsHardGate());
    CHECK(linear.DispatchAction({700, "pred", "lock_prediction", 0.0, "y_gt_2"}, &misc).accepted);
    CHECK(!linear.DispatchAction({710, "ineq", "submit_slot", 0.0, "y > 2"}, &misc).accepted);
    CHECK(linear.DispatchAction({720, "scanL", "pose_param", 0.2, ""}, &misc).accepted);
    CHECK(linear.DispatchAction({730, "scanR", "pose_param", 0.8, ""}, &misc).accepted);
    CHECK(linear.DispatchAction({740, "ineq", "submit_slot", 0.0, "x < -1"}, &misc).accepted);
    CHECK(linear.DispatchAction({750, "rule", "consolidate_rule", 1.0, "rule_correct"}, &misc).accepted);
    CHECK(linear.Snapshot(&misc).sessionMeta.hardGateCleared);

    // MODEL-M07 dual-car piecewise meeting time (1.6 h = 8/5 h) & 20 km spacing {1.4, 1.8, 4.75}
    CHECK(linear.SelectCoach("MODEL-M07"));
    CHECK(!linear.DispatchAction({760, "meet_t", "submit_slot", 0.0, "2, 5"}, &misc).accepted);
    CHECK(linear.DispatchAction({765, "meet_t", "submit_slot", 0.0, "1.6"}, &misc).accepted);
    CHECK(linear.DispatchAction({768, "meet_t", "submit_slot", 0.0, "8/5"}, &misc).accepted);
    CHECK(!linear.DispatchAction({770, "dist_20km", "submit_slot", 0.0, "1.4, 1.8"}, &misc).accepted);
    CHECK(linear.DispatchAction({775, "dist_20km", "submit_slot", 0.0, "1.4, 1.8, 4.75"}, &misc).accepted);

    // MODEL-M08 two circles & one line -> 4 exact x values {-1, 9, -4, 7/8}
    CHECK(linear.SelectCoach("MODEL-M08"));
    CHECK(!linear.DispatchAction({800, "pts", "submit_slot", 0.0, "-1, 9"}, &misc).accepted);
    CHECK(linear.DispatchAction({810, "pts", "submit_slot", 0.0, "-1, 9, -4, 7/8"}, &misc).accepted);

    // PRJ-M01 thermometer calibration & fixed point 40
    CHECK(linear.SelectCoach("PRJ-M01"));
    CHECK(linear.DispatchAction({900, "read_31_true", "submit_slot", 0.0, "30"}, &misc).accepted);
    CHECK(linear.DispatchAction({910, "fixed_pt", "submit_slot", 0.0, "40"}, &misc).accepted);

    std::cout << "enjoyclass_math_coord_linear_tests PASSED\n";
    return 0;
}
