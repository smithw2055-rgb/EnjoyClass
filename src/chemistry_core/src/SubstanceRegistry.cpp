#include "enjoyclass/chem/SubstanceRegistry.hpp"

#include <cctype>
#include <stack>

namespace enjoyclass::chem {

const SubstanceRegistry& SubstanceRegistry::Instance() noexcept {
    static const SubstanceRegistry kInstance;
    return kInstance;
}

SubstanceRegistry::SubstanceRegistry() {
    // Jiangsu Zhongkao standard relative atomic masses (first 20 + common metals/halogens).
    elements_ = {
        {1,  "H",  "氢",   1.0,   1},
        {2,  "He", "氦",   4.0,   0},
        {3,  "Li", "锂",   7.0,   1},
        {4,  "Be", "铍",   9.0,   2},
        {5,  "B",  "硼",   11.0,  3},
        {6,  "C",  "碳",   12.0,  4},
        {7,  "N",  "氮",   14.0, -3},
        {8,  "O",  "氧",   16.0, -2},
        {9,  "F",  "氟",   19.0, -1},
        {10, "Ne", "氖",   20.0,  0},
        {11, "Na", "钠",   23.0,  1},
        {12, "Mg", "镁",   24.0,  2},
        {13, "Al", "铝",   27.0,  3},
        {14, "Si", "硅",   28.0,  4},
        {15, "P",  "磷",   31.0,  5},
        {16, "S",  "硫",   32.0, -2},
        {17, "Cl", "氯",   35.5, -1},
        {18, "Ar", "氩",   40.0,  0},
        {19, "K",  "钾",   39.0,  1},
        {20, "Ca", "钙",   40.0,  2},
        {25, "Mn", "锰",   55.0,  4},
        {26, "Fe", "铁",   56.0,  2},
        {29, "Cu", "铜",   64.0,  2},
        {30, "Zn", "锌",   65.0,  2},
        {47, "Ag", "银",   108.0, 1},
        {50, "Sn", "锡",   119.0, 2},
        {53, "I",  "碘",   127.0,-1},
        {56, "Ba", "钡",   137.0, 2},
        {78, "Pt", "铂",   195.0, 2},
        {79, "Au", "金",   197.0, 3},
        {80, "Hg", "汞",   201.0, 2},
        {82, "Pb", "铅",   207.0, 2},
    };

    // ~60 core junior-high substances covering G9A + G9B.
    substances_ = {
        // Common gases & non-metal elements
        {"O2",          "氧气",       SubstancePhase::Gas,     "无色",   32.0,  1.309, SolubilityClass::SlightlySoluble, AcidBaseClass::Element, 0},
        {"N2",          "氮气",       SubstancePhase::Gas,     "无色",   28.0,  1.145, SolubilityClass::Insoluble,       AcidBaseClass::Element, 0},
        {"H2",          "氢气",       SubstancePhase::Gas,     "无色",   2.0,   0.082, SolubilityClass::Insoluble,       AcidBaseClass::Element, 0},
        {"CO2",         "二氧化碳",   SubstancePhase::Gas,     "无色",   44.0,  1.800, SolubilityClass::Soluble,         AcidBaseClass::OxideAcidic, 0},
        {"CO",          "一氧化碳",   SubstancePhase::Gas,     "无色",   28.0,  1.145, SolubilityClass::Insoluble,       AcidBaseClass::Neutral, 0},
        {"SO2",         "二氧化硫",   SubstancePhase::Gas,     "无色",   64.0,  2.618, SolubilityClass::Soluble,         AcidBaseClass::OxideAcidic, 0},
        {"NH3",         "氨气",       SubstancePhase::Gas,     "无色",   17.0,  0.695, SolubilityClass::Soluble,         AcidBaseClass::Base, 0},
        {"CH4",         "甲烷",       SubstancePhase::Gas,     "无色",   16.0,  0.654, SolubilityClass::Insoluble,       AcidBaseClass::Organic, 0},
        {"C",           "碳",         SubstancePhase::Solid,   "黑色",   12.0,  2.260, SolubilityClass::Insoluble,       AcidBaseClass::Element, 0},
        {"S",           "硫",         SubstancePhase::Solid,   "淡黄色", 32.0,  2.070, SolubilityClass::Insoluble,       AcidBaseClass::Element, 0},
        {"P",           "红磷/白磷",  SubstancePhase::Solid,   "暗红/白",31.0,  2.200, SolubilityClass::Insoluble,       AcidBaseClass::Element, 0},
        // Metal activity series (K Ca Na Mg Al Zn Fe Sn Pb (H) Cu Hg Ag Pt Au)
        {"K",           "钾",         SubstancePhase::Solid,   "银白色", 39.0,  0.86,  SolubilityClass::Decomposes,      AcidBaseClass::Element, 1},
        {"Ca",          "钙",         SubstancePhase::Solid,   "银白色", 40.0,  1.55,  SolubilityClass::Decomposes,      AcidBaseClass::Element, 2},
        {"Na",          "钠",         SubstancePhase::Solid,   "银白色", 23.0,  0.97,  SolubilityClass::Decomposes,      AcidBaseClass::Element, 3},
        {"Mg",          "镁",         SubstancePhase::Solid,   "银白色", 24.0,  1.74,  SolubilityClass::Insoluble,       AcidBaseClass::Element, 4},
        {"Al",          "铝",         SubstancePhase::Solid,   "银白色", 27.0,  2.70,  SolubilityClass::Insoluble,       AcidBaseClass::Element, 5},
        {"Zn",          "锌",         SubstancePhase::Solid,   "银白色", 65.0,  7.14,  SolubilityClass::Insoluble,       AcidBaseClass::Element, 6},
        {"Fe",          "铁",         SubstancePhase::Solid,   "银白/黑",56.0,  7.87,  SolubilityClass::Insoluble,       AcidBaseClass::Element, 7},
        {"Sn",          "锡",         SubstancePhase::Solid,   "银白色", 119.0, 7.31,  SolubilityClass::Insoluble,       AcidBaseClass::Element, 8},
        {"Pb",          "铅",         SubstancePhase::Solid,   "蓝灰色", 207.0, 11.34, SolubilityClass::Insoluble,       AcidBaseClass::Element, 9},
        {"Cu",          "铜",         SubstancePhase::Solid,   "紫红色", 64.0,  8.96,  SolubilityClass::Insoluble,       AcidBaseClass::Element, 11},
        {"Hg",          "汞",         SubstancePhase::Liquid,  "银白色", 201.0, 13.53, SolubilityClass::Insoluble,       AcidBaseClass::Element, 12},
        {"Ag",          "银",         SubstancePhase::Solid,   "银白色", 108.0, 10.49, SolubilityClass::Insoluble,       AcidBaseClass::Element, 13},
        {"Pt",          "铂",         SubstancePhase::Solid,   "银白色", 195.0, 21.45, SolubilityClass::Insoluble,       AcidBaseClass::Element, 14},
        {"Au",          "金",         SubstancePhase::Solid,   "金黄色", 197.0, 19.32, SolubilityClass::Insoluble,       AcidBaseClass::Element, 15},
        // Water & oxides
        {"H2O",         "水",         SubstancePhase::Liquid,  "无色",   18.0,  1.00,  SolubilityClass::NotApplicable,   AcidBaseClass::Neutral, 0},
        {"H2O2",        "过氧化氢",   SubstancePhase::Aqueous, "无色",   34.0,  1.11,  SolubilityClass::Soluble,         AcidBaseClass::Neutral, 0},
        {"P2O5",        "五氧化二磷", SubstancePhase::Solid,   "白色",   142.0, 2.39,  SolubilityClass::Decomposes,      AcidBaseClass::OxideAcidic, 0},
        {"MgO",         "氧化镁",     SubstancePhase::Solid,   "白色",   40.0,  3.58,  SolubilityClass::Insoluble,       AcidBaseClass::OxideBasic, 0},
        {"Al2O3",       "氧化铝",     SubstancePhase::Solid,   "白色",   102.0, 3.95,  SolubilityClass::Insoluble,       AcidBaseClass::OxideBasic, 0},
        {"Fe3O4",       "四氧化三铁", SubstancePhase::Solid,   "黑色",   232.0, 5.17,  SolubilityClass::Insoluble,       AcidBaseClass::OxideBasic, 0},
        {"Fe2O3",       "氧化铁",     SubstancePhase::Solid,   "红棕色", 160.0, 5.24,  SolubilityClass::Insoluble,       AcidBaseClass::OxideBasic, 0},
        {"CuO",         "氧化铜",     SubstancePhase::Solid,   "黑色",   80.0,  6.31,  SolubilityClass::Insoluble,       AcidBaseClass::OxideBasic, 0},
        {"CaO",         "氧化钙",     SubstancePhase::Solid,   "白色",   56.0,  3.34,  SolubilityClass::Decomposes,      AcidBaseClass::OxideBasic, 0},
        {"MnO2",        "二氧化锰",   SubstancePhase::Solid,   "黑色",   87.0,  5.03,  SolubilityClass::Insoluble,       AcidBaseClass::Neutral, 0},
        {"HgO",         "氧化汞",     SubstancePhase::Solid,   "红色",   217.0, 11.14, SolubilityClass::Insoluble,       AcidBaseClass::OxideBasic, 0},
        // Acids & Bases
        {"HCl",         "盐酸",       SubstancePhase::Aqueous, "无色",   36.5,  1.05,  SolubilityClass::Soluble,         AcidBaseClass::Acid, 0},
        {"H2SO4",       "硫酸",       SubstancePhase::Aqueous, "无色",   98.0,  1.14,  SolubilityClass::Soluble,         AcidBaseClass::Acid, 0},
        {"HNO3",        "硝酸",       SubstancePhase::Aqueous, "无色",   63.0,  1.10,  SolubilityClass::Soluble,         AcidBaseClass::Acid, 0},
        {"H2CO3",       "碳酸",       SubstancePhase::Aqueous, "无色",   62.0,  1.00,  SolubilityClass::Soluble,         AcidBaseClass::Acid, 0},
        {"NaOH",        "氢氧化钠",   SubstancePhase::Solid,   "白色",   40.0,  2.13,  SolubilityClass::Soluble,         AcidBaseClass::Base, 0},
        {"KOH",         "氢氧化钾",   SubstancePhase::Solid,   "白色",   56.0,  2.04,  SolubilityClass::Soluble,         AcidBaseClass::Base, 0},
        {"Ca(OH)2",     "氢氧化钙",   SubstancePhase::Solid,   "白色",   74.0,  2.21,  SolubilityClass::SlightlySoluble, AcidBaseClass::Base, 0},
        {"Ba(OH)2",     "氢氧化钡",   SubstancePhase::Solid,   "白色",   171.0, 4.50,  SolubilityClass::Soluble,         AcidBaseClass::Base, 0},
        {"Cu(OH)2",     "氢氧化铜",   SubstancePhase::Solid,   "蓝色",   98.0,  3.37,  SolubilityClass::Insoluble,       AcidBaseClass::Base, 0},
        {"Fe(OH)3",     "氢氧化铁",   SubstancePhase::Solid,   "红褐色", 107.0, 3.40,  SolubilityClass::Insoluble,       AcidBaseClass::Base, 0},
        {"Mg(OH)2",     "氢氧化镁",   SubstancePhase::Solid,   "白色",   58.0,  2.34,  SolubilityClass::Insoluble,       AcidBaseClass::Base, 0},
        // Salts & common G9A/G9B reagents
        {"KMnO4",       "高锰酸钾",   SubstancePhase::Solid,   "暗紫色", 158.0, 2.70,  SolubilityClass::Soluble,         AcidBaseClass::SaltNeutral, 0},
        {"K2MnO4",      "锰酸钾",     SubstancePhase::Solid,   "墨绿色", 197.0, 2.70,  SolubilityClass::Soluble,         AcidBaseClass::SaltNeutral, 0},
        {"KClO3",       "氯酸钾",     SubstancePhase::Solid,   "白色",   122.5, 2.32,  SolubilityClass::Soluble,         AcidBaseClass::SaltNeutral, 0},
        {"KCl",         "氯化钾",     SubstancePhase::Solid,   "白色",   74.5,  1.98,  SolubilityClass::Soluble,         AcidBaseClass::SaltNeutral, 0},
        {"NaCl",        "氯化钠",     SubstancePhase::Solid,   "白色",   58.5,  2.16,  SolubilityClass::Soluble,         AcidBaseClass::SaltNeutral, 0},
        {"Na2CO3",      "碳酸钠",     SubstancePhase::Solid,   "白色",   106.0, 2.54,  SolubilityClass::Soluble,         AcidBaseClass::SaltAlkaline, 0},
        {"NaHCO3",      "碳酸氢钠",   SubstancePhase::Solid,   "白色",   84.0,  2.20,  SolubilityClass::Soluble,         AcidBaseClass::SaltAlkaline, 0},
        {"CaCO3",       "碳酸钙",     SubstancePhase::Solid,   "白色",   100.0, 2.71,  SolubilityClass::Insoluble,       AcidBaseClass::SaltNeutral, 0},
        {"CaCl2",       "氯化钙",     SubstancePhase::Solid,   "白色",   111.0, 2.15,  SolubilityClass::Soluble,         AcidBaseClass::SaltNeutral, 0},
        {"CaSO4",       "硫酸钙",     SubstancePhase::Solid,   "白色",   136.0, 2.96,  SolubilityClass::SlightlySoluble, AcidBaseClass::SaltNeutral, 0},
        {"CuSO4",       "硫酸铜",     SubstancePhase::Aqueous, "蓝色",   160.0, 1.12,  SolubilityClass::Soluble,         AcidBaseClass::SaltNeutral, 0},
        {"FeSO4",       "硫酸亚铁",   SubstancePhase::Aqueous, "浅绿色", 152.0, 1.09,  SolubilityClass::Soluble,         AcidBaseClass::SaltNeutral, 0},
        {"FeCl2",       "氯化亚铁",   SubstancePhase::Aqueous, "浅绿色", 127.0, 1.08,  SolubilityClass::Soluble,         AcidBaseClass::SaltNeutral, 0},
        {"FeCl3",       "氯化铁",     SubstancePhase::Aqueous, "黄色",   162.5, 1.10,  SolubilityClass::Soluble,         AcidBaseClass::SaltNeutral, 0},
        {"AgNO3",       "硝酸银",     SubstancePhase::Aqueous, "无色",   170.0, 1.08,  SolubilityClass::Soluble,         AcidBaseClass::SaltNeutral, 0},
        {"AgCl",        "氯化银",     SubstancePhase::Solid,   "白色",   143.5, 5.56,  SolubilityClass::Insoluble,       AcidBaseClass::SaltNeutral, 0},
        {"BaSO4",       "硫酸钡",     SubstancePhase::Solid,   "白色",   233.0, 4.50,  SolubilityClass::Insoluble,       AcidBaseClass::SaltNeutral, 0},
        {"Na2SO4",      "硫酸钠",     SubstancePhase::Solid,   "白色",   142.0, 2.66,  SolubilityClass::Soluble,         AcidBaseClass::SaltNeutral, 0},
        {"Cu2(OH)2CO3", "碱式碳酸铜", SubstancePhase::Solid,   "绿色",   222.0, 4.00,  SolubilityClass::Insoluble,       AcidBaseClass::SaltNeutral, 0},
        {"C2H5OH",      "乙醇",       SubstancePhase::Liquid,  "无色",   46.0,  0.789, SolubilityClass::Soluble,         AcidBaseClass::Organic, 0},
    };
}

std::size_t SubstanceRegistry::SubstanceCount() const noexcept {
    return substances_.size();
}

std::size_t SubstanceRegistry::ElementCount() const noexcept {
    return elements_.size();
}

std::optional<ElementInfo> SubstanceRegistry::FindElementBySymbol(std::string_view symbol) const noexcept {
    for (const auto& e : elements_) {
        if (e.symbol == symbol) {
            return e;
        }
    }
    return std::nullopt;
}

std::optional<ElementInfo> SubstanceRegistry::FindElementByNumber(int atomicNumber) const noexcept {
    for (const auto& e : elements_) {
        if (e.atomicNumber == atomicNumber) {
            return e;
        }
    }
    return std::nullopt;
}

std::optional<SubstanceInfo> SubstanceRegistry::FindSubstance(std::string_view formula) const noexcept {
    for (const auto& s : substances_) {
        if (s.formula == formula) {
            return s;
        }
    }
    return std::nullopt;
}

bool SubstanceRegistry::ParseFormulaComposition(
    std::string_view formula,
    std::map<std::string, int>& outCounts) const {
    outCounts.clear();
    if (formula.empty()) {
        return false;
    }

    std::stack<std::map<std::string, int>> st;
    st.push({});
    std::size_t i = 0;
    const std::size_t n = formula.size();

    while (i < n) {
        const char ch = formula[i];
        if (ch == '(') {
            st.push({});
            ++i;
        } else if (ch == ')') {
            if (st.size() <= 1u) {
                return false;
            }
            auto group = std::move(st.top());
            st.pop();
            ++i;
            int mult = 0;
            while (i < n && std::isdigit(static_cast<unsigned char>(formula[i]))) {
                mult = mult * 10 + (formula[i] - '0');
                ++i;
            }
            if (mult == 0) {
                mult = 1;
            }
            for (const auto& kv : group) {
                st.top()[kv.first] += kv.second * mult;
            }
        } else if (std::isupper(static_cast<unsigned char>(ch))) {
            std::string sym(1u, ch);
            ++i;
            while (i < n && std::islower(static_cast<unsigned char>(formula[i]))) {
                sym.push_back(formula[i]);
                ++i;
            }
            if (!FindElementBySymbol(sym).has_value()) {
                return false;
            }
            int count = 0;
            while (i < n && std::isdigit(static_cast<unsigned char>(formula[i]))) {
                count = count * 10 + (formula[i] - '0');
                ++i;
            }
            if (count == 0) {
                count = 1;
            }
            st.top()[sym] += count;
        } else {
            return false;
        }
    }

    if (st.size() != 1u || st.top().empty()) {
        return false;
    }
    outCounts = std::move(st.top());
    return true;
}

double SubstanceRegistry::ComputeMolarMass(std::string_view formula) const {
    std::map<std::string, int> counts;
    if (!ParseFormulaComposition(formula, counts)) {
        return 0.0;
    }
    double total = 0.0;
    for (const auto& kv : counts) {
        const auto elem = FindElementBySymbol(kv.first);
        if (!elem.has_value()) {
            return 0.0;
        }
        total += elem->atomicMass * static_cast<double>(kv.second);
    }
    return total;
}

bool SubstanceRegistry::IsMoreActiveMetal(std::string_view metalA, std::string_view metalB) const noexcept {
    const auto a = FindSubstance(metalA);
    const auto b = FindSubstance(metalB);
    if (!a.has_value() || !b.has_value()) {
        return false;
    }
    if (a->metalReactivityRank <= 0 || b->metalReactivityRank <= 0) {
        return false;
    }
    return a->metalReactivityRank < b->metalReactivityRank;
}

bool SubstanceRegistry::DisplacesHydrogen(std::string_view metal) const noexcept {
    const auto m = FindSubstance(metal);
    return m.has_value() && m->metalReactivityRank > 0 && m->metalReactivityRank < 10;
}

} // namespace enjoyclass::chem
