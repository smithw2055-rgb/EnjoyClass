#pragma once

#include <cstddef>
#include <map>
#include <optional>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "enjoyclass/chem/SubstanceRegistry.hpp"

namespace enjoyclass::chem {

struct ReactionTerm {
    std::string formula;
    int coeff = 1;
    SubstancePhase phase = SubstancePhase::Solid;
    bool hasGasArrow = false;
    bool hasPrecipArrow = false;
};

struct ReactionDefinition {
    std::string id;
    std::string nameZh;
    std::string conditionZh; // "", "点燃", "加热", "高温", "通电", "MnO2"
    std::string wordExpression;
    std::string balancedEquation;
    std::vector<ReactionTerm> reactants;
    std::vector<ReactionTerm> products;
    bool exothermic = true;
    std::string phenomenaZh;
};

struct EquationCheckResult {
    bool validSyntax = false;
    bool atomsBalanced = false;
    bool arrowsValid = true;
    bool conditionValid = true;
    std::map<std::string, int> lhsAtoms;
    std::map<std::string, int> rhsAtoms;
    std::string diagnostic;
};

struct StoichSolveResult {
    bool solved = false;
    std::string reactionId;
    std::string limitingFormula;
    double reactionExtentMol = 0.0;
    double gasVolumeMlAt25C = 0.0; // Molar volume ~ 24.465 L/mol at 25 C, 101.3 kPa
    double totalReactantMassG = 0.0;
    double totalProductPlusRemainMassG = 0.0;
    std::map<std::string, double> remainingReactantMassG;
    std::map<std::string, double> producedMassG;
    std::string phenomenaZh;
    std::string errorMessage;
};

class ReactionMatcher {
public:
    static const ReactionMatcher& Instance() noexcept;

    [[nodiscard]] std::size_t ReactionCount() const noexcept { return reactions_.size(); }
    [[nodiscard]] const ReactionDefinition* FindById(std::string_view reactionId) const noexcept;
    [[nodiscard]] const ReactionDefinition* MatchReactants(
        const std::vector<std::string_view>& reactantFormulas,
        std::string_view conditionZh = {}) const noexcept;

    // Verifies atom conservation and gas/precipitate arrow rules for a reaction equation.
    [[nodiscard]] EquationCheckResult VerifyEquation(
        const std::vector<ReactionTerm>& lhs,
        const std::vector<ReactionTerm>& rhs,
        std::string_view providedCondition = {},
        std::string_view expectedCondition = {}) const;

    // Deterministic limiting-reactant stoichiometry calculation (mass conservation verified).
    [[nodiscard]] StoichSolveResult SolveLimitingReactant(
        std::string_view reactionId,
        const std::map<std::string, double>& inputMassG) const;

    [[nodiscard]] const std::vector<ReactionDefinition>& AllReactions() const noexcept { return reactions_; }

private:
    ReactionMatcher();
    std::vector<ReactionDefinition> reactions_;
};

} // namespace enjoyclass::chem
