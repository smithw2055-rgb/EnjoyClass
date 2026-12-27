#include <cmath>
#include <iostream>

#include "enjoyclass/chem/ChemMisconceptionEngine.hpp"
#include "enjoyclass/chem/MetalReactivityEngine.hpp"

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
    MetalReactivityEngine eng;
    ChemMisconceptionEngine mis;

    // 6.1 CO smelting safety faults & alloy hardness/melting point
    CHECK(eng.SelectLab("chem_ch06_iron_smelt"));
    CHECK(eng.DispatchAction({100, "co_purged_first", "toggle", 0.0, ""}, &mis).accepted);
    CHECK(eng.Snapshot(&mis).macro.faultState == "unsafe_op");
    CHECK(eng.DispatchAction({110, "co_purged_first", "toggle", 1.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({120, "alloy_mode", "toggle", 1.0, ""}, &mis).accepted);
    CHECK(eng.Snapshot(&mis).macro.faultState == "none");

    // 6.2 Metal priority displacement (Hard Gate): 0.2 mol AgNO3 + 0.2 mol Cu(NO3)2
    CHECK(eng.SelectLab("chem_ch06_metal_priority"));
    CHECK(eng.DispatchAction({200, "lock_prediction", "lock_prediction", 0.0, "cu_first"}, &mis).accepted);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_METAL_PRIORITY).status == ChemMisconceptionStatus::Active);

    // Stage 1: 0.05 mol Fe -> only Ag precipitates (0.10 mol Ag), 0 Cu!
    CHECK(eng.DispatchAction({210, "fe_added_mol", "set", 0.05, ""}, &mis).accepted);
    auto snap = eng.Snapshot(&mis);
    CHECK(snap.macro.reagentDesc.find("滤渣: Ag |") != std::string::npos);

    // Stage 2: 0.20 mol Fe -> all 0.20 mol Ag + 0.10 mol Cu precipitate
    CHECK(eng.DispatchAction({220, "fe_added_mol", "set", 0.20, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.reagentDesc.find("Ag + Cu") != std::string::npos);
    CHECK(snap.macro.hardGateEvidenceMet);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_METAL_PRIORITY).status == ChemMisconceptionStatus::Verifying);

    // Stage 3: 0.35 mol Fe -> Ag + Cu + excess Fe, filtrate only Fe(NO3)2
    CHECK(eng.DispatchAction({230, "fe_added_mol", "set", 0.35, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.reagentDesc.find("Ag + Cu + Fe") != std::string::npos);

    // 6.3 Rust control variables
    CHECK(eng.SelectLab("chem_ch06_rust_protect"));
    CHECK(eng.DispatchAction({300, "rust_tube_case", "set", 0.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({310, "rust_tube_case", "set", 1.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({320, "rust_tube_case", "set", 2.0, ""}, &mis).accepted);
    CHECK(eng.Snapshot(&mis).macro.isChemicalChange);

    std::cout << "enjoyclass_chem_metal_tests PASSED\n";
    return 0;
}
