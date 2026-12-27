#include <cmath>
#include <iostream>

#include "enjoyclass/chem/AirWaterEngine.hpp"
#include "enjoyclass/chem/ChemMisconceptionEngine.hpp"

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
    AirWaterEngine eng;
    ChemMisconceptionEngine mis;

    // 2.1 Air O2 measurement: standard excess red phosphorus -> ~21% rise
    CHECK(eng.SelectLab("chem_ch02_air_o2"));
    CHECK(eng.UnlockStage() == 1u);
    CHECK(eng.DispatchAction({100, "lock_prediction", "lock_prediction", 0.0, "charcoal_works"}, &mis).accepted);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_AIR_O2_ERR).status == ChemMisconceptionStatus::Active);

    CHECK(eng.DispatchAction({200, "reagent_type", "set", 0.0, "red_phosphorus"}, &mis).accepted);
    CHECK(eng.DispatchAction({210, "dose_level", "set", 1.5, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({220, "ignite", "click", 1.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({230, "open_clamp", "click", 1.0, ""}, &mis).accepted);
    auto snap = eng.Snapshot(&mis);
    CHECK_NEAR(snap.macro.waterRiseRatio, 0.21, 0.01);
    CHECK(snap.macro.faultState == "none");
    CHECK(snap.symbolic.unlockStage == 1u);
    CHECK(!snap.micro.microLensUnlocked);

    // Charcoal substitution error -> CO2 replaces O2 -> negligible pressure drop (<2%)
    CHECK(eng.DispatchAction({300, "reagent_type", "set", 0.0, "charcoal"}, &mis).accepted);
    CHECK(eng.DispatchAction({310, "ignite", "click", 1.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({320, "open_clamp", "click", 1.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.faultState == "gas_product");
    CHECK(snap.macro.waterRiseRatio < 0.03);
    CHECK(snap.macro.hardGateEvidenceMet);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_AIR_O2_ERR).status == ChemMisconceptionStatus::Verifying);

    // 2.2 Iron wire without water cushion triggers reversible overheated alert
    CHECK(eng.SelectLab("chem_ch02_o2_burn"));
    CHECK(eng.DispatchAction({400, "burn_sample", "set", 0.0, "iron"}, &mis).accepted);
    CHECK(eng.DispatchAction({410, "o2_conc", "set", 100.0, "pure"}, &mis).accepted);
    CHECK(eng.DispatchAction({420, "water_cushion", "toggle", 0.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.faultState == "overheated");

    // 2.4 Hofmann water electrolysis -> exact 2:1 cathode:anode ratio
    CHECK(eng.SelectLab("chem_ch02_water_elec"));
    CHECK(eng.DispatchAction({500, "lock_prediction", "lock_prediction", 0.0, "contains_h2_o2"}, &mis).accepted);
    CHECK(eng.DispatchAction({510, "elec_sec", "set", 40.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({520, "splint_test", "click", 1.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.hardGateEvidenceMet);
    CHECK_NEAR(snap.macro.gasCollectedMl, 30.0, 0.01); // 20 mL H2 + 10 mL O2
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_WATER_CONTAINS_GAS).status == ChemMisconceptionStatus::Verifying);

    std::cout << "enjoyclass_chem_air_water_tests PASSED\n";
    return 0;
}
