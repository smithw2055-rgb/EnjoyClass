#include <cmath>
#include <iostream>

#include "enjoyclass/chem/ChemMisconceptionEngine.hpp"
#include "enjoyclass/chem/GasPrepEngine.hpp"

#define CHECK(cond)                                                                             \
    do {                                                                                        \
        if (!(cond)) {                                                                          \
            std::cerr << "CHECK FAILED at " << __FILE__ << ":" << __LINE__ << ": " #cond "\n"; \
            return 1;                                                                           \
        }                                                                                       \
    } while (0)

#define CHECK_NEAR(a, b, tol) CHECK(std::fabs((a) - (b)) <= (tol))

int main() {
    using namespace enjoyclass::chem;
    GasPrepEngine eng;
    ChemMisconceptionEngine mis;

    // 2.3 O2 prep: H2O2 + MnO2 vs without MnO2 -> identical final O2 yield, Stage 1 lock
    CHECK(eng.SelectLab("chem_ch02_o2_prep"));
    CHECK(eng.UnlockStage() == 1u);
    CHECK(eng.DispatchAction({100, "lock_prediction", "lock_prediction", 0.0, "catalyst_more_o2"}, &mis).accepted);
    CHECK(eng.DispatchAction({110, "has_mno2", "toggle", 1.0, ""}, &mis).accepted);
    const auto withCat = eng.Snapshot(&mis);
    CHECK(eng.DispatchAction({120, "has_mno2", "toggle", 0.0, ""}, &mis).accepted);
    const auto withoutCat = eng.Snapshot(&mis);
    CHECK_NEAR(withCat.macro.gasCollectedMl, withoutCat.macro.gasCollectedMl, 1e-4);
    CHECK(withCat.sensorTrace[1].value > withoutCat.sensorTrace[1].value); // faster initial rate
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_CATALYST_YIELD).status == ChemMisconceptionStatus::Verifying);

    // KMnO4 shutdown order: extinguish_first triggers reversible suckback alert & pressure drop
    CHECK(eng.DispatchAction({200, "sub_mode", "set", 0.0, "kmno4_heat"}, &mis).accepted);
    CHECK(eng.DispatchAction({210, "shutdown_order", "set", 0.0, "extinguish_first"}, &mis).accepted);
    auto snap = eng.Snapshot(&mis);
    CHECK(snap.macro.faultState == "suckback");
    CHECK(snap.macro.pressureKpa < 90.0);
    CHECK(snap.macro.hardGateEvidenceMet);
    // Reversible recovery
    CHECK(eng.DispatchAction({220, "shutdown_order", "set", 0.0, "tube_first"}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.faultState == "none");

    // 5.1 CO2 properties: dry flower in dry CO2 stays purple (pH=7), wet flower turns red (pH<7)
    CHECK(eng.SelectLab("chem_ch05_co2_prop"));
    CHECK(eng.UnlockStage() == 3u);
    CHECK(eng.DispatchAction({300, "predict_dry_flower_red", "click", 1.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({310, "flower_case", "set", 3.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK_NEAR(snap.macro.ph, 7.0, 0.01);
    CHECK(eng.DispatchAction({320, "flower_case", "set", 4.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.ph < 6.0);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_CO2_ACID_DIRECT).status == ChemMisconceptionStatus::Verifying);

    // 5.2 CO2 prep: H2SO4 passivation, unsealed funnel, Kipp stopcock stop-on-demand, mouth splint
    CHECK(eng.SelectLab("chem_ch05_co2_prep"));
    CHECK(eng.DispatchAction({400, "lock_prediction", "lock_prediction", 0.0, "h2so4_works"}, &mis).accepted);
    CHECK(eng.DispatchAction({410, "acid_type", "set", 0.0, "dilute_h2so4"}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.faultState == "passivated");

    CHECK(eng.DispatchAction({420, "acid_type", "set", 0.0, "dilute_hcl"}, &mis).accepted);
    CHECK(eng.DispatchAction({430, "generator_type", "set", 0.0, "unsealed_funnel"}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.faultState == "unsealedFunnel");

    CHECK(eng.DispatchAction({440, "generator_type", "set", 0.0, "kipp_plate"}, &mis).accepted);
    CHECK(eng.DispatchAction({450, "stopcock_open", "toggle", 0.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.pressureKpa > 105.0);
    CHECK(snap.macro.hardGateEvidenceMet);

    // 5.3 Carbon cycle panel
    CHECK(eng.SelectLab("chem_bench_503"));
    CHECK(eng.DispatchAction({500, "fossil_index", "set", 20.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({510, "forest_index", "set", 80.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({520, "ccs_index", "set", 60.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.phenomenaText.find("碳中和") != std::string::npos);

    std::cout << "enjoyclass_chem_gas_prep_tests PASSED\n";
    return 0;
}
