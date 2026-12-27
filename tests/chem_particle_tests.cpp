#include <cmath>
#include <iostream>

#include "enjoyclass/chem/ChemMisconceptionEngine.hpp"
#include "enjoyclass/chem/ParticleFormulaEngine.hpp"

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
    ParticleFormulaEngine eng;
    ChemMisconceptionEngine mis;

    // 3.1 Particle zoom: Stage 2 unlocks micro lens; evaporation doesn't split molecules, electrolysis does
    CHECK(eng.SelectLab("chem_ch03_particle_zoom"));
    CHECK(eng.UnlockStage() == 2u);
    auto snap = eng.Snapshot(&mis);
    CHECK(snap.micro.microLensUnlocked);
    CHECK(!snap.micro.moleculesSplit);

    CHECK(eng.DispatchAction({100, "predict_molecule_grows", "click", 1.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({110, "micro_mode", "set", 0.0, "electrolysis"}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.micro.moleculesSplit);
    CHECK(snap.micro.atomsConserved);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_ATOM_DIVIDE_STATE).status == ChemMisconceptionStatus::Verifying);

    // Alcohol + water mixing < 100 mL
    CHECK(eng.DispatchAction({120, "micro_mode", "set", 0.0, "mixing"}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.macro.liquidVolumeMl < 100.0 && snap.macro.liquidVolumeMl > 90.0);

    // 3.2 Element builder: Na (11p, 11e) -> Na+ (11p, 10e) keeps element identity
    CHECK(eng.SelectLab("chem_ch03_element_table"));
    CHECK(eng.DispatchAction({200, "predict_ion_changes_element", "click", 1.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({210, "protons", "set", 11.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({220, "electrons", "set", 10.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.symbolic.chemicalFormula == "Na+");
    CHECK(snap.micro.protons == 11 && snap.micro.electrons == 10);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_ELEM_COUNT_ATOM).status == ChemMisconceptionStatus::Verifying);

    // 3.3 Valence builder: Al2O3 valid (sum=0, Mr=102), AlO invalid (sum=+1)
    CHECK(eng.SelectLab("chem_ch03_valence_builder"));
    CHECK(eng.DispatchAction({300, "set_pair", "set", 0.0, "Al_O"}, &mis).accepted);
    CHECK(eng.DispatchAction({310, "cation_sub", "set", 1.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({320, "anion_sub", "set", 1.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({330, "check_valence", "click", 1.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(!snap.symbolic.userEquationBalanced);
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_VALENCE_SUBSCRIPT).status == ChemMisconceptionStatus::Active);

    CHECK(eng.DispatchAction({340, "cation_sub", "set", 2.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({350, "anion_sub", "set", 3.0, ""}, &mis).accepted);
    CHECK(eng.DispatchAction({360, "check_valence", "click", 1.0, ""}, &mis).accepted);
    snap = eng.Snapshot(&mis);
    CHECK(snap.symbolic.userEquationBalanced);
    CHECK(snap.symbolic.chemicalFormula == "2Al2O3");
    CHECK(mis.Record(ChemMisconceptionTag::M_CHEM_VALENCE_SUBSCRIPT).status == ChemMisconceptionStatus::Verifying);

    std::cout << "enjoyclass_chem_particle_tests PASSED\n";
    return 0;
}
