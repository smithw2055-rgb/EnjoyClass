#include <iostream>

#include "enjoyclass/math/MathMisconceptionEngine.hpp"
#include "enjoyclass/math/ParallelogramEngine.hpp"
#include "enjoyclass/math/StatsProbEngine.hpp"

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
    StatsProbEngine stats;
    ParallelogramEngine para;

    // Ch6-7 Stats & Prob
    CHECK(stats.SelectCoach("math_ch06_stat_survey"));
    CHECK(!stats.DispatchAction({100, "s", "select_strategy", 0.0, "sample_size_with_unit"}, &misc).accepted);
    CHECK(!stats.DispatchAction({110, "cap", "submit_slot", 0.0, "200名"}, &misc).accepted);
    CHECK(stats.DispatchAction({120, "cap", "submit_slot", 0.0, "200"}, &misc).accepted);

    CHECK(stats.SelectCoach("math_ch06_stat_hist"));
    CHECK(!stats.DispatchAction({130, "s", "select_strategy", 0.0, "include_upper_bound"}, &misc).accepted);
    CHECK(stats.DispatchAction({140, "s", "select_strategy", 0.0, "left_closed_right_open"}, &misc).accepted);

    CHECK(stats.SelectCoach("math_ch07_prob_freq"));
    CHECK(!stats.DispatchAction({150, "s", "select_strategy", 0.0, "gambler_fallacy"}, &misc).accepted);
    CHECK(stats.DispatchAction({160, "p", "pose_param", 0.9, ""}, &misc).accepted);
    CHECK(stats.DispatchAction({170, "ans", "submit_slot", 0.0, "0.5"}, &misc).accepted);

    // Ch8 Rotation, Parallelogram & 8.4 ★ Special Quad Hard Gate
    CHECK(para.SelectCoach("math_ch08_rotation"));
    CHECK(!para.DispatchAction({200, "s", "select_strategy", 0.0, "gap_angle"}, &misc).accepted);
    CHECK(para.DispatchAction({210, "ang", "submit_slot", 0.0, "60"}, &misc).accepted);

    CHECK(para.SelectCoach("math_ch08_parallelogram"));
    CHECK(!para.DispatchAction({220, "s", "select_strategy", 0.0, "one_parallel_other_equal"}, &misc).accepted);
    CHECK(misc.Record(MathMisconceptionTag::M_MATH_PARA_DIAG_CRIT).visualCheckAchieved);

    CHECK(para.SelectCoach("math_ch08_special_quad"));
    CHECK(para.IsHardGate());
    CHECK(para.DispatchAction({300, "pred", "lock_prediction", 0.0, "diag_perp_is_rhombus"}, &misc).accepted);
    CHECK(!para.DispatchAction({310, "s", "select_strategy", 0.0, "diag_perp_only"}, &misc).accepted);
    // Submitting rhombus before proving parallelogram must fail
    CHECK(!para.DispatchAction({320, "quad", "submit_slot", 0.0, "rhombus"}, &misc).accepted);
    CHECK(para.DispatchAction({330, "proved_parallelogram", "decode_clue", 0.0, "对角线互相平分"}, &misc).accepted);
    CHECK(para.DispatchAction({340, "quad", "submit_slot", 0.0, "rhombus"}, &misc).accepted);
    CHECK(para.DispatchAction({350, "rule", "consolidate_rule", 1.0, "rule_correct"}, &misc).accepted);
    CHECK(para.Snapshot(&misc).sessionMeta.hardGateCleared);

    CHECK(para.SelectCoach("math_ch08_midline"));
    CHECK(!para.DispatchAction({400, "s", "select_strategy", 0.0, "ignore_midpoints"}, &misc).accepted);
    CHECK(para.DispatchAction({410, "de", "submit_slot", 0.0, "5"}, &misc).accepted);

    // G8B Capstone models MODEL-M09 & MODEL-M10
    CHECK(stats.SelectCoach("MODEL-M09"));
    CHECK(stats.DispatchAction({420, "sample_total", "submit_slot", 0.0, "90"}, &misc).accepted);
    CHECK(stats.DispatchAction({430, "estimate_total", "submit_slot", 0.0, "1140"}, &misc).accepted);

    CHECK(para.SelectCoach("MODEL-M10"));
    CHECK(para.DispatchAction({440, "rhomb_min", "submit_slot", 0.0, "2√3"}, &misc).accepted);

    std::cout << "enjoyclass_math_g8b_geom_stats_tests PASSED\n";
    return 0;
}
