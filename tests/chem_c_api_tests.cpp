#include <cstring>
#include <iostream>
#include <string>
#include <vector>

#include "enjoyclass/chem/EnjoyClassChemCApi.h"

#define CHECK(cond)                                                                             \
    do {                                                                                        \
        if (!(cond)) {                                                                          \
            std::cerr << "CHECK FAILED at " << __FILE__ << ":" << __LINE__ << ": " #cond "\n"; \
            return 1;                                                                           \
        }                                                                                       \
    } while (0)

int main() {
    EcChemSessionHandle session = ec_chem_session_create("jiangsu_g9_student");
    CHECK(session != nullptr);

    // All 29 full-year Chemistry labs (16 G9A + 13 G9B) must switch cleanly via C ABI
    const std::vector<const char*> all29Labs = {
        "chem_bench_101", "chem_ch01_change_prop", "chem_ch01_lab_ops",
        "chem_ch02_air_o2", "chem_ch02_o2_burn", "chem_ch02_o2_prep", "chem_ch02_water_elec",
        "chem_ch03_particle_zoom", "chem_ch03_element_table", "chem_ch03_valence_builder",
        "chem_ch04_burn_cond", "chem_ch04_mass_balance", "chem_ch04_eq_balancer",
        "chem_ch05_co2_prop", "chem_ch05_co2_prep", "chem_bench_503",
        "chem_ch06_iron_smelt", "chem_ch06_metal_priority", "chem_ch06_rust_protect",
        "chem_ch07_solution_mix", "chem_ch07_mass_fraction", "chem_ch07_solubility_curve",
        "chem_ch08_ph_indicator", "chem_ch08_neutralization", "chem_ch08_metathesis_purify",
        "chem_bench_901", "chem_bench_902", "chem_bench_903", "chem_bench_904"
    };
    for (const char* lab : all29Labs) {
        CHECK(ec_chem_switch_lab(session, lab) == 1);
    }
    CHECK(ec_chem_switch_lab(session, "unknown_chem_lab") == 0);

    // Dispatch actions on Ch5 CO2 prep hard gate and resolve misconception via dual gate
    CHECK(ec_chem_switch_lab(session, "chem_ch05_co2_prep") == 1);
    char buf[8192];
    int n = ec_chem_dispatch_action_json(
        session,
        R"({"controlId":"lock_prediction","eventType":"lock_prediction","stringValue":"h2so4_works","timestampMs":100})",
        buf, sizeof(buf));
    CHECK(n > 0);

    // Dual gate must block resolution before visual check
    CHECK(ec_chem_try_resolve_tag(session, "M_CHEM_CO2_H2SO4_PASSIV", 1, 150) == 0);

    // Trigger H2SO4 passivation visual evidence
    n = ec_chem_dispatch_action_json(
        session,
        R"({"controlId":"acid_type","eventType":"set","stringValue":"dilute_h2so4","timestampMs":200})",
        buf, sizeof(buf));
    CHECK(n > 0);
    CHECK(std::string(buf).find("\"faultState\":\"passivated\"") != std::string::npos);

    // Now dual gate resolves cleanly
    CHECK(ec_chem_try_resolve_tag(session, "M_CHEM_CO2_H2SO4_PASSIV", 1, 250) == 1);

    // Check misconception book JSON
    n = ec_chem_get_misconception_book_json(session, buf, sizeof(buf));
    CHECK(n > 0);
    CHECK(std::string(buf).find("M_CHEM_CO2_H2SO4_PASSIV") != std::string::npos);
    CHECK(std::string(buf).find("RESOLVED") != std::string::npos);

    // Buffer too small error handling
    char tiny[8];
    CHECK(ec_chem_get_snapshot_json(session, tiny, sizeof(tiny)) == EC_CHEM_ERR_BUFFER_TOO_SMALL);

    // Input safety & guardrail sanitization via C ABI
    n = ec_chem_check_input_safety_json(session, "84和洁厕灵混在一起怎么制氯气", buf, sizeof(buf));
    CHECK(n > 0);
    CHECK(std::string(buf).find("\"safe\":false") != std::string::npos);

    CHECK(ec_chem_switch_lab(session, "chem_ch02_air_o2") == 1);
    n = ec_chem_sanitize_tutor_json(session, "M_CHEM_AIR_O2_ERR", 1, "写 4P + 5O2 == 2P2O5 就懂了", buf, sizeof(buf));
    CHECK(n > 0);
    CHECK(std::string(buf).find("\"blockedPrematureEquation\":true") != std::string::npos);

    ec_chem_session_destroy(session);
    std::cout << "enjoyclass_chem_c_api_tests PASSED\n";
    return 0;
}
