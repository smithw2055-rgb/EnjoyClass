#include <cmath>
#include <iostream>

#include "enjoyclass/chem/AcidBaseSaltEngine.hpp"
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
    AcidBaseSaltEngine eng;
    ChemMisconceptionEngine mis;

    // 8.1 Wet pH paper dilution error (acid increases, base decreases) & H2SO4 water-into-acid alert
    CHECK(eng.SelectLab("chem_ch08_ph_indicator"));
    CHECK(eng.DispatchAction({100, "base_ph", "set", 2.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({110, "wet_paper", "toggle", 1.0, ""}, &mis).accepted);
    CHECK(eng.Snapshot(&mis).macro.ph > 2.5);
    CHECK(eng.DispatchAction({120, "base_ph", "set", 12.0, ""}, &mis).accepted);
    CHECK(eng.Snapshot(&mis).macro.ph < 11.5);
    CHECK(eng.DispatchAction({130, "water_into_acid", "toggle", 1.0, ""}, &mis).accepted);
    CHECK(eng.Snapshot(&mis).macro.faultState == "overheated");

    // 8.2 Neutralization titration (Hard Gate, 1.0 mol/L): V=0 pH=14.0, V=20 pH=7.0 & T peak, V=30 pH<2
    CHECK(eng.SelectLab("chem_ch08_neutralization"));
    auto initSnap = eng.Snapshot(&mis);
    CHECK_NEAR(initSnap.macro.ph, 14.0, 0.05);
    CHECK(eng.DispatchAction({200, "lock_prediction", "lock_prediction", 0.0, "no_reaction"}, &mis).accepted);
    CHECK(eng.DispatchAction({210, "hcl_added_ml", "set", 20.0, ""}, &mis).accepted);
    auto atEq = eng.Snapshot(&mis);
    CHECK_NEAR(atEq.macro.ph, 7.0, 0.05);
    CHECK(atEq.macro.temperatureC > 29.0);
    CHECK(eng.DispatchAction({220, "hcl_added_ml", "set", 30.0, ""}, &mis).accepted);
    auto excess = eng.Snapshot(&mis);
    CHECK(excess.macro.ph < 2.0);
    CHECK(excess.macro.hardGateEvidenceMet);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_NEUTRAL_NO_SIGN).status == ChemMisconceptionStatus::Verifying);

    // 8.3 Metathesis & Purification 3 redlines (Hard Gate)
    CHECK(eng.SelectLab("chem_ch08_metathesis_purify"));
    CHECK(eng.DispatchAction({300, "pair_id", "set", 0.0, "naoh_cuso4"}, &mis).accepted);
    CHECK(eng.Snapshot(&mis).macro.isChemicalChange);
    CHECK(eng.DispatchAction({310, "pair_id", "set", 0.0, "nacl_kno3"}, &mis).accepted);
    CHECK(!eng.Snapshot(&mis).macro.isChemicalChange);
    CHECK(eng.DispatchAction({320, "purify_choice", "set", 0.0, "h2so4"}, &mis).accepted);
    CHECK(eng.Snapshot(&mis).macro.faultState == "unsafe_op");
    CHECK(eng.DispatchAction({330, "purify_choice", "set", 0.0, "hcl"}, &mis).accepted);
    CHECK(eng.Snapshot(&mis).macro.faultState == "none");
    CHECK(eng.Snapshot(&mis).macro.hardGateEvidenceMet);

    // 9.2 Organic vs inorganic carbon exceptions
    CHECK(eng.SelectLab("chem_bench_902"));
    CHECK(eng.DispatchAction({400, "carbon_sample", "set", 0.0, "CO2"}, &mis).accepted);
    CHECK(eng.DispatchAction({410, "classify_carbon", "click", 0.0, "organic"}, &mis).accepted);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_ORGANIC_CO2).status == ChemMisconceptionStatus::Active);
    CHECK(eng.DispatchAction({420, "classify_carbon", "click", 0.0, "inorganic"}, &mis).accepted);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_ORGANIC_CO2).status == ChemMisconceptionStatus::Verifying);

    std::cout << "enjoyclass_chem_acid_base_tests PASSED\n";
    return 0;
}
