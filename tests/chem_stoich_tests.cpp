#include <cmath>
#include <iostream>

#include "enjoyclass/chem/ChemMisconceptionEngine.hpp"
#include "enjoyclass/chem/ReactionStoichEngine.hpp"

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
    ReactionStoichEngine eng;
    ChemMisconceptionEngine mis;

    // 1.3 Graduated cylinder parallax: look down (+20 deg) -> read larger, measure smaller!
    CHECK(eng.SelectLab("chem_ch01_lab_ops"));
    CHECK(eng.UnlockStage() == 1u);
    CHECK(eng.DispatchAction({100, "cyl_mode", "set", 0.0, "read"}, &mis).accepted);
    CHECK(eng.DispatchAction({110, "target_ml", "set", 50.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({120, "view_angle_deg", "set", 20.0, ""}, &mis).accepted);
    auto snap = eng.Snapshot(&mis);
    CHECK_NEAR(snap.macro.liquidVolumeMl, 50.0, 0.01);
    CHECK(snap.macro.apparentVolumeMl > 51.5);

    CHECK(eng.DispatchAction({130, "cyl_mode", "set", 0.0, "measure"}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK_NEAR(snap.macro.apparentVolumeMl, 50.0, 0.01);
    CHECK(snap.macro.liquidVolumeMl < 48.5); // Looking down while measuring yields LESS real liquid

    // 4.1 Combustion: water lowers wood temp below 250 C, ignition point stays fixed at 250 C
    CHECK(eng.SelectLab("chem_ch04_burn_cond"));
    CHECK(eng.UnlockStage() == 3u);
    CHECK(eng.DispatchAction({200, "predict_lower_ignition_point", "click", 1.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({210, "apply_water_extinguish", "toggle", 1.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK_NEAR(snap.macro.temperatureC, 80.0, 0.1);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_IGNITION_POINT_LOWER).status == ChemMisconceptionStatus::Verifying);

    // 4.2 Mass conservation: open loses 4.4 g CO2, closed rigid conserved, balloon has small buoyancy dip
    CHECK(eng.SelectLab("chem_ch04_mass_balance"));
    CHECK(eng.DispatchAction({300, "lock_prediction", "lock_prediction", 0.0, "mass_not_conserved"}, &mis).accepted);
    CHECK(eng.DispatchAction({310, "vessel_mode", "set", 0.0, "open"}, &mis).accepted);
    CHECK(eng.DispatchAction({320, "trigger_reaction", "click", 1.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.faultState == "open_gas_escape");
    CHECK_NEAR(snap.macro.expectedMassG - snap.macro.balanceMassG, 4.4, 0.05);

    CHECK(eng.DispatchAction({330, "vessel_mode", "set", 0.0, "closed_rigid"}, &mis).accepted);
    CHECK(eng.DispatchAction({340, "trigger_reaction", "click", 1.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.faultState == "none");
    CHECK_NEAR(snap.macro.expectedMassG, snap.macro.balanceMassG, 1e-6);
    CHECK(snap.macro.hardGateEvidenceMet);

    CHECK(eng.DispatchAction({350, "vessel_mode", "set", 0.0, "closed_balloon"}, &mis).accepted);
    CHECK(eng.DispatchAction({360, "trigger_reaction", "click", 1.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.faultState == "balloon_buoyancy");
    CHECK(snap.macro.buoyancyCorrectionG > 1.0 && snap.macro.buoyancyCorrectionG < 5.0);

    // 4.3 Equation balancer: 4P + 5O2 ==(点燃)== 2P2O5, subscript mutation trap
    CHECK(eng.SelectLab("chem_ch04_eq_balancer"));
    CHECK(eng.DispatchAction({400, "edit_subscript", "click", 1.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.faultState == "unsafe_op");
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_EQ_UNBALANCED_ARROWS).status == ChemMisconceptionStatus::Active);

    CHECK(eng.DispatchAction({410, "coeff_0", "set", 4.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({420, "coeff_1", "set", 5.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({430, "coeff_2", "set", 2.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({440, "set_condition", "set", 0.0, "点燃"}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.symbolic.userEquationBalanced);
    CHECK(snap.symbolic.arrowsValid && snap.symbolic.conditionValid);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_EQ_UNBALANCED_ARROWS).status == ChemMisconceptionStatus::Verifying);

    std::cout << "enjoyclass_chem_stoich_tests PASSED\n";
    return 0;
}
