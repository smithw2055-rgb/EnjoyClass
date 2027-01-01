#include <iostream>

#include "enjoyclass/math/MathMisconceptionEngine.hpp"
#include "enjoyclass/math/RealNumberEngine.hpp"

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
    RealNumberEngine engine;

    // 2.1 ★ Hard gate: sqrt(16) nested wording, abs gate, square restore
    CHECK(engine.SelectCoach("math_ch02_sqrt"));
    CHECK(engine.IsHardGate());
    CHECK(engine.DispatchAction({100, "pred", "lock_prediction", 0.0, "pm4"}, &misc).accepted);
    CHECK(!engine.DispatchAction({110, "nested", "submit_slot", 0.0, "±4"}, &misc).accepted);
    CHECK(misc.Record(MathMisconceptionTag::M_MATH_SQRT_ARITH_CONFUSE).triggerCount >= 1u);
    CHECK(engine.DispatchAction({120, "unbox", "pose_param", 0.8, ""}, &misc).accepted);
    CHECK(engine.DispatchAction({130, "nested", "submit_slot", 0.0, "±2"}, &misc).accepted);
    CHECK(!engine.DispatchAction({140, "sqrt_neg5_sq", "submit_slot", 0.0, "-5"}, &misc).accepted);
    CHECK(engine.DispatchAction({150, "sqrt_neg5_sq", "submit_slot", 0.0, "5"}, &misc).accepted);
    CHECK(engine.DispatchAction({160, "restore_original_num", "submit_slot", 0.0, "9"}, &misc).accepted);
    CHECK(engine.DispatchAction({170, "rule", "consolidate_rule", 1.0, "rule_correct"}, &misc).accepted);
    CHECK(engine.Snapshot(&misc).sessionMeta.hardGateCleared);

    // 2.2 Cube root unique sign
    CHECK(engine.SelectCoach("math_ch02_cbrt"));
    CHECK(!engine.DispatchAction({200, "ans", "submit_slot", 0.0, "±2"}, &misc).accepted);
    CHECK(misc.Record(MathMisconceptionTag::M_MATH_CBRT_SIGN_CONFUSE).triggerCount >= 1u);
    CHECK(engine.DispatchAction({210, "ans", "submit_slot", 0.0, "2"}, &misc).accepted);

    // 2.3 Irrational sieve & number line compass
    CHECK(engine.SelectCoach("math_ch02_real_number_line"));
    CHECK(!engine.DispatchAction({300, "s", "select_strategy", 0.0, "pi_over_3_rational"}, &misc).accepted);
    CHECK(engine.DispatchAction({310, "axis_pts", "submit_slot", 0.0, "1+√5, 1-√5"}, &misc).accepted);
    CHECK(engine.DispatchAction({320, "frac_part_sqrt13", "submit_slot", 0.0, "√13-3"}, &misc).accepted);

    // 2.4 Approximation place value & half-open interval
    CHECK(engine.SelectCoach("math_ch02_approx_precision"));
    CHECK(!engine.DispatchAction({400, "place_value", "submit_slot", 0.0, "百分位"}, &misc).accepted);
    CHECK(engine.DispatchAction({410, "place_value", "submit_slot", 0.0, "百位"}, &misc).accepted);
    CHECK(!engine.DispatchAction({420, "range", "submit_slot", 0.0, "52.35 < m <= 52.45"}, &misc).accepted);
    CHECK(engine.DispatchAction({430, "range", "submit_slot", 0.0, "52.35 <= m < 52.45"}, &misc).accepted);

    // MODEL-M04 non-negativity + G8A accepts both unsimplified ±√8 and simplified ±2√2
    CHECK(engine.SelectCoach("MODEL-M04"));
    CHECK(engine.DispatchAction({500, "ans", "submit_slot", 0.0, "±√8"}, &misc).accepted);
    CHECK(engine.DispatchAction({510, "ans", "submit_slot", 0.0, "±2√2"}, &misc).accepted);

    std::cout << "enjoyclass_math_real_tests PASSED\n";
    return 0;
}
