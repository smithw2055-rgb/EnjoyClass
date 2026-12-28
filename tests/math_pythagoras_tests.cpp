#include <iostream>

#include "enjoyclass/math/MathMisconceptionEngine.hpp"
#include "enjoyclass/math/PythagorasFoldEngine.hpp"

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
    PythagorasFoldEngine engine;

    // 3.1 ★ Hard gate: Zhao Shuang square & ambiguous hypotenuse {5, sqrt(7)}
    CHECK(engine.SelectCoach("math_ch03_pyth_explore"));
    CHECK(engine.IsHardGate());
    CHECK(engine.DispatchAction({100, "pred", "lock_prediction", 0.0, "only_5"}, &misc).accepted);
    CHECK(!engine.DispatchAction({110, "third", "submit_slot", 0.0, "5"}, &misc).accepted);
    CHECK(engine.Snapshot(&misc).stepProgress.missingCases == 1u);
    CHECK(engine.DispatchAction({120, "pose", "pose_param", 0.8, ""}, &misc).accepted);
    CHECK(engine.DispatchAction({130, "zhaoshuang_inner_area", "submit_slot", 0.0, "1"}, &misc).accepted);
    CHECK(engine.DispatchAction({140, "third", "submit_slot", 0.0, "5, √7"}, &misc).accepted);
    CHECK(engine.DispatchAction({150, "rule", "consolidate_rule", 1.0, "rule_correct"}, &misc).accepted);
    CHECK(engine.Snapshot(&misc).sessionMeta.hardGateCleared);

    // 3.2 Converse: max side check & quadrilateral area 36
    CHECK(engine.SelectCoach("math_ch03_pyth_converse"));
    CHECK(!engine.DispatchAction({200, "s", "select_strategy", 0.0, "direct_area_no_right_proof"}, &misc).accepted);
    CHECK(engine.DispatchAction({210, "s", "select_strategy", 0.0, "aux_connect_ac"}, &misc).accepted);
    CHECK(!engine.DispatchAction({220, "right_vertex", "submit_slot", 0.0, "A"}, &misc).accepted);
    CHECK(engine.DispatchAction({230, "right_vertex", "submit_slot", 0.0, "C"}, &misc).accepted);
    CHECK(engine.DispatchAction({240, "area", "submit_slot", 0.0, "36"}, &misc).accepted);

    // 3.3 Fold equation x^2 + 4^2 = (8-x)^2 -> x = 3
    CHECK(engine.SelectCoach("math_ch03_pyth_fold_app"));
    CHECK(!engine.DispatchAction({300, "s", "select_strategy", 0.0, "guess_without_eq"}, &misc).accepted);
    CHECK(engine.DispatchAction({310, "pose", "pose_param", 0.8, ""}, &misc).accepted);
    CHECK(engine.DispatchAction({320, "be_len", "submit_slot", 0.0, "3"}, &misc).accepted);

    // MODEL-M05 cylinder unfold shortest path = 10
    CHECK(engine.SelectCoach("MODEL-M05"));
    CHECK(engine.DispatchAction({400, "ant", "submit_slot", 0.0, "10"}, &misc).accepted);

    std::cout << "enjoyclass_math_pythagoras_tests PASSED\n";
    return 0;
}
