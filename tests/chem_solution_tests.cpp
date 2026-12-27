#include <cmath>
#include <iostream>

#include "enjoyclass/chem/ChemMisconceptionEngine.hpp"
#include "enjoyclass/chem/SolutionSolubilityEngine.hpp"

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
    SolutionSolubilityEngine eng;
    ChemMisconceptionEngine mis;

    // 7.1 Colored uniform CuSO4 + endothermic NH4NO3 / exothermic NaOH
    CHECK(eng.SelectLab("chem_ch07_solution_mix"));
    CHECK(eng.DispatchAction({100, "mix_solute", "set", 0.0, "NH4NO3"}, &mis).accepted);
    CHECK(eng.Snapshot(&mis).macro.temperatureC < 20.0);
    CHECK(eng.DispatchAction({110, "mix_solute", "set", 0.0, "NaOH"}, &mis).accepted);
    CHECK(eng.Snapshot(&mis).macro.temperatureC > 35.0);

    // 7.2 NaCl 6% prep error chain: swapped pan lowers solute, look-down water lowers solvent -> higher w
    CHECK(eng.SelectLab("chem_ch07_mass_fraction"));
    CHECK(eng.DispatchAction({200, "swapped_pan", "toggle", 1.0, ""}, &mis).accepted);
    auto snap = eng.Snapshot(&mis);
    CHECK_NEAR(snap.macro.balanceMassG, 1.0, 0.01); // 2g - 1g rider = 1g
    CHECK(eng.DispatchAction({210, "swapped_pan", "toggle", 0.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({220, "water_view_angle_deg", "set", 20.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.liquidVolumeMl < 47.0); // less water -> higher mass fraction

    // 7.3 Solubility curve (Hard Gate): KNO3 cooling crystallization & Ca(OH)2 retrograde solubility
    CHECK(eng.SelectLab("chem_ch07_solubility_curve"));
    CHECK_NEAR(SolutionSolubilityEngine::SolubilityGPer100gWater("NaCl", 20.0), 36.0, 0.1);
    CHECK(SolutionSolubilityEngine::SolubilityGPer100gWater("Ca(OH)2", 60.0) <
          SolutionSolubilityEngine::SolubilityGPer100gWater("Ca(OH)2", 20.0));

    CHECK(eng.DispatchAction({300, "lock_prediction", "lock_prediction", 0.0, "caoh2_cool_crystals"}, &mis).accepted);
    CHECK(eng.DispatchAction({310, "curve_solute", "set", 0.0, "KNO3"}, &mis).accepted);
    CHECK(eng.DispatchAction({320, "added_solute_g", "set", 60.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({330, "temp_c", "set", 60.0, ""}, &mis).accepted); // S=110 -> unsaturated
    CHECK(eng.DispatchAction({340, "temp_c", "set", 20.0, ""}, &mis).accepted); // S=31.6 -> crystals = 28.4 g
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.hardGateEvidenceMet);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_SOLUBILITY_UNITS).status == ChemMisconceptionStatus::Verifying);

    // Evaporation dry-stop reversible alert
    CHECK(eng.DispatchAction({350, "evap_dry_stop", "toggle", 1.0, ""}, &mis).accepted);
    CHECK(eng.Snapshot(&mis).macro.faultState == "overheated");

    std::cout << "enjoyclass_chem_solution_tests PASSED\n";
    return 0;
}
