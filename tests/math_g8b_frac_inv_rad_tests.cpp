#include <iostream>

#include "enjoyclass/math/FractionEqEngine.hpp"
#include "enjoyclass/math/InverseFuncEngine.hpp"
#include "enjoyclass/math/MathMisconceptionEngine.hpp"
#include "enjoyclass/math/RadicalEngine.hpp"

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
    FractionEqEngine frac;
    InverseFuncEngine inv;
    RadicalEngine rad;

    // Ch9 Fraction & 9.5 ★ Fraction Equation Hard Gate (extraneous + 2-branch parametric no-solution)
    CHECK(frac.SelectCoach("math_ch09_frac_zero"));
    CHECK(!frac.DispatchAction({100, "z", "submit_slot", 0.0, "±2"}, &misc).accepted);
    CHECK(frac.DispatchAction({110, "z", "submit_slot", 0.0, "-2"}, &misc).accepted);

    CHECK(frac.SelectCoach("math_ch09_frac_add_sub"));
    CHECK(!frac.DispatchAction({120, "s", "select_strategy", 0.0, "drop_denominator"}, &misc).accepted);

    CHECK(frac.SelectCoach("math_ch09_frac_eq"));
    CHECK(frac.IsHardGate());
    CHECK(frac.DispatchAction({200, "pred", "lock_prediction", 0.0, "only_extraneous_branch"}, &misc).accepted);
    CHECK(!frac.DispatchAction({210, "s", "select_strategy", 0.0, "miss_const_term_mul"}, &misc).accepted);
    CHECK(!frac.DispatchAction({220, "m", "submit_slot", 0.0, "3"}, &misc).accepted);
    CHECK(frac.DispatchAction({230, "p", "pose_param", 0.8, ""}, &misc).accepted);
    CHECK(frac.DispatchAction({240, "m", "submit_slot", 0.0, "1, 3"}, &misc).accepted);
    CHECK(frac.DispatchAction({250, "rule", "consolidate_rule", 1.0, "rule_correct"}, &misc).accepted);
    CHECK(frac.Snapshot(&misc).sessionMeta.hardGateCleared);

    // Ch10 Inverse Function 10.2 ★ Hard Gate (cross-quadrant, |k|/2 area, 4-interval x=0 split)
    CHECK(inv.SelectCoach("math_ch10_inv_graph"));
    CHECK(inv.IsHardGate());
    CHECK(inv.DispatchAction({300, "pred", "lock_prediction", 0.0, "y1_lt_y2_always"}, &misc).accepted);
    CHECK(!inv.DispatchAction({310, "s", "select_strategy", 0.0, "ignore_quadrant_split"}, &misc).accepted);
    CHECK(!inv.DispatchAction({320, "k_from_tri_area3_quad2", "submit_slot", 0.0, "6"}, &misc).accepted);
    CHECK(inv.DispatchAction({330, "k_from_tri_area3_quad2", "submit_slot", 0.0, "-6"}, &misc).accepted);
    CHECK(!inv.DispatchAction({340, "four_interval_ineq", "submit_slot", 0.0, "x > -2"}, &misc).accepted);
    CHECK(!inv.DispatchAction({345, "four_interval_ineq", "submit_slot", 0.0, "-2 < x < 0 或 x > 3"}, &misc).accepted);
    CHECK(inv.DispatchAction({350, "four_interval_ineq", "submit_slot", 0.0, "x < -2 或 0 < x < 3"}, &misc).accepted);
    CHECK(inv.DispatchAction({360, "rule", "consolidate_rule", 1.0, "rule_correct"}, &misc).accepted);
    CHECK(inv.Snapshot(&misc).sessionMeta.hardGateCleared);

    // Ch11 Radical 11.1 ★ Hard Gate (hidden sign a*sqrt(-1/a) = -sqrt(-a)) & 11.3 like radicals
    CHECK(rad.SelectCoach("math_ch11_rad_def"));
    CHECK(rad.IsHardGate());
    CHECK(rad.DispatchAction({400, "pred", "lock_prediction", 0.0, "pos_sqrt_neg_a"}, &misc).accepted);
    CHECK(!rad.DispatchAction({410, "s", "select_strategy", 0.0, "move_a_without_neg"}, &misc).accepted);
    CHECK(!rad.DispatchAction({420, "ans", "submit_slot", 0.0, "√(-a)"}, &misc).accepted);
    CHECK(rad.DispatchAction({430, "ans", "submit_slot", 0.0, "-√(-a)"}, &misc).accepted);
    CHECK(rad.DispatchAction({440, "rule", "consolidate_rule", 1.0, "rule_correct"}, &misc).accepted);
    CHECK(rad.Snapshot(&misc).sessionMeta.hardGateCleared);

    CHECK(rad.SelectCoach("math_ch11_rad_add_sub"));
    CHECK(!rad.DispatchAction({500, "s", "select_strategy", 0.0, "add_radicands_direct"}, &misc).accepted);
    CHECK(rad.DispatchAction({510, "ans", "submit_slot", 0.0, "5√2"}, &misc).accepted);

    // G8B Capstone models MODEL-M11..M14
    CHECK(frac.SelectCoach("MODEL-M11"));
    CHECK(!frac.DispatchAction({520, "m", "submit_slot", 0.0, "3"}, &misc).accepted);
    CHECK(frac.DispatchAction({530, "m", "submit_slot", 0.0, "1, 3"}, &misc).accepted);

    CHECK(inv.SelectCoach("MODEL-M12"));
    CHECK(inv.DispatchAction({540, "k_from_tri_area3_quad2", "submit_slot", 0.0, "-6"}, &misc).accepted);
    CHECK(inv.SelectCoach("MODEL-M13"));
    CHECK(inv.DispatchAction({550, "four_interval_ineq", "submit_slot", 0.0, "x < -2 或 0 < x < 3"}, &misc).accepted);
    CHECK(inv.DispatchAction({560, "triangle_aob_area", "submit_slot", 0.0, "5/2"}, &misc).accepted);

    CHECK(rad.SelectCoach("MODEL-M14"));
    CHECK(rad.DispatchAction({570, "eval", "submit_slot", 0.0, "4"}, &misc).accepted);

    std::cout << "enjoyclass_math_g8b_frac_inv_rad_tests PASSED\n";
    return 0;
}
