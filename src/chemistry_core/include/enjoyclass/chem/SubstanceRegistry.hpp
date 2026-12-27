#pragma once

#include <cstddef>
#include <cstdint>
#include <map>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

namespace enjoyclass::chem {

enum class SubstancePhase : std::uint8_t {
    Solid = 0,
    Liquid = 1,
    Gas = 2,
    Aqueous = 3,
};

enum class SolubilityClass : std::uint8_t {
    NotApplicable = 0,
    Soluble = 1,
    SlightlySoluble = 2,
    Insoluble = 3,
    Decomposes = 4,
};

enum class AcidBaseClass : std::uint8_t {
    Neutral = 0,
    Acid = 1,
    Base = 2,
    SaltNeutral = 3,
    SaltAlkaline = 4,
    OxideAcidic = 5,
    OxideBasic = 6,
    Element = 7,
    Organic = 8,
};

struct SubstanceInfo {
    std::string_view formula;
    std::string_view nameZh;
    SubstancePhase phase;
    std::string_view colorZh;
    double molarMass;          // g/mol using Jiangsu Zhongkao standard Ar
    double densityGCm3;        // g/cm3 for solids/liquids; g/L at 25C for gases
    SolubilityClass solubility;
    AcidBaseClass category;
    int metalReactivityRank;   // 1 (K) .. 15 (Au), 0 if not in activity series
};

struct ElementInfo {
    int atomicNumber;
    std::string_view symbol;
    std::string_view nameZh;
    double atomicMass;
    int defaultValence;
};

class SubstanceRegistry {
public:
    static const SubstanceRegistry& Instance() noexcept;

    [[nodiscard]] std::size_t SubstanceCount() const noexcept;
    [[nodiscard]] std::size_t ElementCount() const noexcept;

    [[nodiscard]] std::optional<ElementInfo> FindElementBySymbol(std::string_view symbol) const noexcept;
    [[nodiscard]] std::optional<ElementInfo> FindElementByNumber(int atomicNumber) const noexcept;
    [[nodiscard]] std::optional<SubstanceInfo> FindSubstance(std::string_view formula) const noexcept;

    // Parses formulas including nested/single parentheses like Ca(OH)2, Cu2(OH)2CO3, Fe2(SO4)3.
    [[nodiscard]] bool ParseFormulaComposition(
        std::string_view formula,
        std::map<std::string, int>& outCounts) const;

    // Computes molar mass (g/mol) from Jiangsu standard Ar table; returns <= 0 on invalid formula.
    [[nodiscard]] double ComputeMolarMass(std::string_view formula) const;

    // Metal reactivity check: returns true if metalA is strictly more active than metalB.
    [[nodiscard]] bool IsMoreActiveMetal(std::string_view metalA, std::string_view metalB) const noexcept;
    [[nodiscard]] bool DisplacesHydrogen(std::string_view metal) const noexcept;

    [[nodiscard]] const std::vector<SubstanceInfo>& AllSubstances() const noexcept { return substances_; }

private:
    SubstanceRegistry();
    std::vector<ElementInfo> elements_;
    std::vector<SubstanceInfo> substances_;
};

} // namespace enjoyclass::chem
