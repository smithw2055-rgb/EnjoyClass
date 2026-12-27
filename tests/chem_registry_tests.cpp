#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <iostream>
#include <map>
#include <string>

#include "enjoyclass/chem/ReactionMatcher.hpp"
#include "enjoyclass/chem/SubstanceRegistry.hpp"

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
    const auto& reg = SubstanceRegistry::Instance();
    CHECK(reg.ElementCount() >= 25u);
    CHECK(reg.SubstanceCount() >= 60u);

    // Formula parsing with nested/parenthesized groups and molar mass accuracy
    std::map<std::string, int> counts;
    CHECK(reg.ParseFormulaComposition("Cu2(OH)2CO3", counts));
    CHECK(counts["Cu"] == 2 && counts["O"] == 5 && counts["H"] == 2 && counts["C"] == 1);
    CHECK_NEAR(reg.ComputeMolarMass("Cu2(OH)2CO3"), 222.0, 0.01);
    CHECK_NEAR(reg.ComputeMolarMass("Ca(OH)2"), 74.0, 0.01);
    CHECK_NEAR(reg.ComputeMolarMass("KMnO4"), 158.0, 0.01);
    CHECK_NEAR(reg.ComputeMolarMass("Al2O3"), 102.0, 0.01);
    CHECK(!reg.ParseFormulaComposition("Ca(OH2", counts));
    CHECK(!reg.ParseFormulaComposition("Xx2O3", counts));

    // Metal reactivity ordering & solubility
    CHECK(reg.IsMoreActiveMetal("Fe", "Cu"));
    CHECK(reg.IsMoreActiveMetal("Zn", "Fe"));
    CHECK(!reg.IsMoreActiveMetal("Cu", "Fe"));
    CHECK(reg.DisplacesHydrogen("Fe"));
    CHECK(!reg.DisplacesHydrogen("Cu"));
    const auto caso4 = reg.FindSubstance("CaSO4");
    CHECK(caso4.has_value() && caso4->solubility == SolubilityClass::SlightlySoluble);

    // ReactionMatcher verification & atom conservation across all built-in reactions
    const auto& matcher = ReactionMatcher::Instance();
    CHECK(matcher.ReactionCount() >= 30u);
    for (const auto& rxn : matcher.AllReactions()) {
        const auto chk = matcher.VerifyEquation(rxn.reactants, rxn.products, rxn.conditionZh, rxn.conditionZh);
        if (!chk.atomsBalanced || !chk.arrowsValid || !chk.conditionValid) {
            std::cerr << "Built-in reaction failed self-check: " << rxn.id << " -> " << chk.diagnostic << "\n";
            return 1;
        }
    }

    // Reject gas arrow when reactant already has a gas (C + O2 == CO2↑ invalid)
    const auto badArrow = matcher.VerifyEquation(
        {{"C", 1, SubstancePhase::Solid}, {"O2", 1, SubstancePhase::Gas}},
        {{"CO2", 1, SubstancePhase::Gas, true, false}},
        "点燃", "点燃");
    CHECK(badArrow.atomsBalanced);
    CHECK(!badArrow.arrowsValid);

    // Deterministic limiting-reactant stoichiometry & mass conservation (10.6 g Na2CO3 + excess HCl -> 4.4 g CO2)
    const auto stoich = matcher.SolveLimitingReactant("rxn_na2co3_hcl", {{"Na2CO3", 10.6}, {"HCl", 14.6}});
    CHECK(stoich.solved);
    CHECK(stoich.limitingFormula == "Na2CO3");
    CHECK_NEAR(stoich.producedMassG.at("CO2"), 4.4, 0.01);
    CHECK_NEAR(stoich.producedMassG.at("NaCl"), 11.7, 0.01);
    CHECK_NEAR(stoich.producedMassG.at("H2O"), 1.8, 0.01);
    CHECK_NEAR(stoich.totalReactantMassG, stoich.totalProductPlusRemainMassG, 1e-6);

    // Electrolysis mass ratio: 36 g H2O -> 4 g H2 + 32 g O2
    const auto elec = matcher.SolveLimitingReactant("rxn_h2o_elec", {{"H2O", 36.0}});
    CHECK(elec.solved);
    CHECK_NEAR(elec.producedMassG.at("H2"), 4.0, 0.01);
    CHECK_NEAR(elec.producedMassG.at("O2"), 32.0, 0.01);

    std::cout << "enjoyclass_chem_registry_tests PASSED\n";
    return 0;
}
