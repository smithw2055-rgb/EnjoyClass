#include <cstring>
#include <iostream>
#include <string>
#include <vector>

#include "enjoyclass/math/EnjoyClassMathCApi.h"

#define CHECK(cond)                                                                             \
    do {                                                                                        \
        if (!(cond)) {                                                                          \
            std::cerr << "CHECK FAILED at " << __FILE__ << ":" << __LINE__ << ": " #cond "\n"; \
            return 1;                                                                           \
        }                                                                                       \
    } while (0)

int main() {
    EcMathSessionHandle session = ec_math_session_create("jiangsu_g8_student");
    CHECK(session != nullptr);

    // All 65 full junior-high Math coach routes (28 G8A + 29 G8B + 8 G9 Zhongkao) must switch cleanly via C ABI
    const std::vector<const char*> all65Coaches = {
        "math_ch01_tri_seg_angle", "math_ch01_cong_corresp", "math_ch01_cong_criteria",
        "math_ch01_bisectors", "math_ch01_isosceles",
        "math_ch02_sqrt", "math_ch02_cbrt", "math_ch02_real_number_line", "math_ch02_approx_precision",
        "math_ch03_pyth_explore", "math_ch03_pyth_converse", "math_ch03_pyth_fold_app",
        "math_ch04_coord_quadrant", "math_ch04_coord_transform",
        "math_ch05_func_domain", "math_ch05_linear_param", "math_ch05_linear_kb_graph",
        "math_ch05_linear_piecewise", "math_ch05_linear_eq_ineq",
        "MODEL-M01", "MODEL-M02", "MODEL-M03", "MODEL-M04", "MODEL-M05",
        "MODEL-M06", "MODEL-M07", "MODEL-M08", "PRJ-M01",
        "math_ch06_stat_survey", "math_ch06_stat_charts", "math_ch06_stat_freq", "math_ch06_stat_hist",
        "math_ch07_prob_events", "math_ch07_prob_chance", "math_ch07_prob_freq",
        "math_ch08_rotation", "math_ch08_central_sym", "math_ch08_parallelogram",
        "math_ch08_special_quad", "math_ch08_midline",
        "math_ch09_frac_zero", "math_ch09_frac_prop", "math_ch09_frac_add_sub",
        "math_ch09_frac_mul_div", "math_ch09_frac_eq",
        "math_ch10_inv_def", "math_ch10_inv_graph", "math_ch10_inv_model",
        "math_ch11_rad_def", "math_ch11_rad_mul_div", "math_ch11_rad_add_sub",
        "MODEL-M09", "MODEL-M10", "MODEL-M11", "MODEL-M12", "MODEL-M13", "MODEL-M14",
        "ZK-M01", "ZK-M02", "ZK-M03", "ZK-M04", "ZK-M05", "ZK-M06", "ZK-M07", "ZK-M08"
    };
    for (const char* cid : all65Coaches) {
        CHECK(ec_math_switch_coach(session, cid) == 1);
    }
    CHECK(ec_math_switch_coach(session, "unknown_math_coach") == 0);

    // Exercise 1.3 hard gate & dual-gate misconception resolution (visual check + 2 consecutive transfer passes)
    CHECK(ec_math_switch_coach(session, "math_ch01_cong_criteria") == 1);
    char buf[16384];
    int n = ec_math_dispatch_action_json(
        session,
        R"({"controlId":"pred","eventType":"lock_prediction","stringValue":"ssa_always_congruent","timestampMs":100})",
        buf, sizeof(buf));
    CHECK(n > 0);
    CHECK(std::string(buf).find("\"isHardGate\":true") != std::string::npos);

    // Cannot clear before observing counter-example visual check
    CHECK(ec_math_try_resolve_tag(session, "M_MATH_CONG_SSA_AAA", 1, 1, 150) == 0);

    // Trigger compass SSA counter-example visual check
    n = ec_math_dispatch_action_json(
        session,
        R"({"controlId":"compass","eventType":"pose_param","numericValue":0.8,"timestampMs":200})",
        buf, sizeof(buf));
    CHECK(n > 0);
    CHECK(std::string(buf).find("\"counterExampleState\":\"ssa_ambiguous_swing\"") != std::string::npos);

    // First transfer pass keeps it in COUNTER_EVIDENCE_OBSERVED (needs 2 consecutive passes)
    CHECK(ec_math_try_resolve_tag(session, "M_MATH_CONG_SSA_AAA", 1, 1, 250) == 0);
    // Second consecutive transfer pass clears the tag
    CHECK(ec_math_try_resolve_tag(session, "M_MATH_CONG_SSA_AAA", 1, 1, 300) == 1);

    // Misconception book JSON should report CLEARED
    n = ec_math_get_misconception_book_json(session, buf, sizeof(buf));
    CHECK(n > 0);
    CHECK(std::string(buf).find("M_MATH_CONG_SSA_AAA") != std::string::npos);
    CHECK(std::string(buf).find("CLEARED") != std::string::npos);

    // Buffer too small error handling
    char tiny[8];
    CHECK(ec_math_get_snapshot_json(session, tiny, sizeof(tiny)) == EC_MATH_ERR_BUFFER_TOO_SMALL);

    // Input check & guardrail sanitization via C ABI
    n = ec_math_check_input_json(session, "直接给我答案", buf, sizeof(buf));
    CHECK(n > 0);
    CHECK(std::string(buf).find("\"safe\":false") != std::string::npos);

    n = ec_math_sanitize_tutor_json(session, "M_MATH_CONG_SSA_AAA", 1, "用勾股定理和相似三角形算就行", buf, sizeof(buf));
    CHECK(n > 0);
    CHECK(std::string(buf).find("\"blockedOutOfScopeSyllabus\":true") != std::string::npos);

    // Verify Grade 9 Zhongkao mode (unlockStage=12) allows Grade-9 similarity but still blocks High-School calculus/k1k2=-1
    CHECK(ec_math_switch_coach(session, "ZK-M04") == 1);
    n = ec_math_dispatch_action_json(session, R"({"controlId":"cd","eventType":"submit_slot","stringValue":"6","timestampMs":400})", buf, sizeof(buf));
    CHECK(n > 0);
    CHECK(std::string(buf).find("\"unlockStage\":12") != std::string::npos);
    CHECK(std::string(buf).find("\"currentStage\":4") != std::string::npos);
    n = ec_math_sanitize_tutor_json(session, "", 1, "构造一线三等角相似三角形即可推导", buf, sizeof(buf));
    CHECK(n > 0);
    CHECK(std::string(buf).find("\"blockedOutOfScopeSyllabus\":false") != std::string::npos);
    n = ec_math_sanitize_tutor_json(session, "", 1, "直接用导数和余弦定理秒杀", buf, sizeof(buf));
    CHECK(n > 0);
    CHECK(std::string(buf).find("\"blockedOutOfScopeSyllabus\":true") != std::string::npos);

    ec_math_session_destroy(session);
    std::cout << "enjoyclass_math_c_api_tests PASSED\n";
    return 0;
}
