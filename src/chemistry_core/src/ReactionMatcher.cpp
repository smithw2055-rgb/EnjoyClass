#include "enjoyclass/chem/ReactionMatcher.hpp"

#include <algorithm>
#include <cmath>
#include <limits>
#include <numeric>
#include <set>
#include <sstream>

namespace enjoyclass::chem {

namespace {

constexpr double kMolarGasVolumeMlAt25C = 24465.0; // V_m at 25 C, 101.3 kPa

ReactionTerm T(std::string f, int c, SubstancePhase p, bool gas = false, bool precip = false) {
    ReactionTerm term;
    term.formula = std::move(f);
    term.coeff = c;
    term.phase = p;
    term.hasGasArrow = gas;
    term.hasPrecipArrow = precip;
    return term;
}

} // namespace

const ReactionMatcher& ReactionMatcher::Instance() noexcept {
    static const ReactionMatcher kInstance;
    return kInstance;
}

ReactionMatcher::ReactionMatcher() {
    using P = SubstancePhase;
    // Core junior-high chemistry reaction library (G9A + G9B core reactions, 32 key verified reactions).
    reactions_ = {
        {"rxn_p_o2", "红磷/白磷燃烧", "点燃", "红磷 + 氧气 —点燃→ 五氧化二磷", "4P + 5O2 ==(点燃)== 2P2O5",
         {T("P", 4, P::Solid), T("O2", 5, P::Gas)}, {T("P2O5", 2, P::Solid)}, true,
         "剧烈燃烧，放出热量，产生大量白烟"},
        {"rxn_c_o2_full", "木炭完全燃烧", "点燃", "碳 + 氧气 —点燃→ 二氧化碳", "C + O2 ==(点燃)== CO2",
         {T("C", 1, P::Solid), T("O2", 1, P::Gas)}, {T("CO2", 1, P::Gas)}, true,
         "发出白光，放出热量，生成能使澄清石灰水变浑浊的气体"},
        {"rxn_c_o2_incomp", "木炭不完全燃烧", "点燃", "碳 + 氧气(不足) —点燃→ 一氧化碳", "2C + O2 ==(点燃)== 2CO",
         {T("C", 2, P::Solid), T("O2", 1, P::Gas)}, {T("CO", 2, P::Gas)}, true,
         "放出热量，生成无色有毒气体"},
        {"rxn_s_o2", "硫在氧气中燃烧", "点燃", "硫 + 氧气 —点燃→ 二氧化硫", "S + O2 ==(点燃)== SO2",
         {T("S", 1, P::Solid), T("O2", 1, P::Gas)}, {T("SO2", 1, P::Gas)}, true,
         "在纯氧中发出明亮的蓝紫色火焰，放出热量，产生刺激性气味气体"},
        {"rxn_fe_o2", "铁丝在氧气中燃烧", "点燃", "铁 + 氧气 —点燃→ 四氧化三铁", "3Fe + 2O2 ==(点燃)== Fe3O4",
         {T("Fe", 3, P::Solid), T("O2", 2, P::Gas)}, {T("Fe3O4", 1, P::Solid)}, true,
         "剧烈燃烧，火星四射，放出热量，生成黑色固体"},
        {"rxn_mg_o2", "镁条燃烧", "点燃", "镁 + 氧气 —点燃→ 氧化镁", "2Mg + O2 ==(点燃)== 2MgO",
         {T("Mg", 2, P::Solid), T("O2", 1, P::Gas)}, {T("MgO", 2, P::Solid)}, true,
         "发出耀眼白光，放出热量，生成白色固体并有白烟"},
        {"rxn_al_o2", "铝氧化", "", "铝 + 氧气 → 氧化铝", "4Al + 3O2 == 2Al2O3",
         {T("Al", 4, P::Solid), T("O2", 3, P::Gas)}, {T("Al2O3", 2, P::Solid)}, true,
         "表面形成致密氧化铝保护膜"},
        {"rxn_cu_o2", "铜受热氧化", "加热", "铜 + 氧气 —加热→ 氧化铜", "2Cu + O2 ==(加热)== 2CuO",
         {T("Cu", 2, P::Solid), T("O2", 1, P::Gas)}, {T("CuO", 2, P::Solid)}, true,
         "紫红色固体表面逐渐变黑"},
        {"rxn_h2_o2", "氢气燃烧", "点燃", "氢气 + 氧气 —点燃→ 水", "2H2 + O2 ==(点燃)== 2H2O",
         {T("H2", 2, P::Gas), T("O2", 1, P::Gas)}, {T("H2O", 2, P::Liquid)}, true,
         "发出淡蓝色火焰，放出热量，干冷烧杯内壁出现水雾"},
        {"rxn_h2o2_decomp", "过氧化氢制氧气", "MnO2", "过氧化氢 —二氧化锰→ 水 + 氧气", "2H2O2 ==(MnO2)== 2H2O + O2↑",
         {T("H2O2", 2, P::Aqueous)}, {T("H2O", 2, P::Liquid), T("O2", 1, P::Gas, true, false)}, true,
         "常温下迅速产生大量无色气泡，带火星木条复燃"},
        {"rxn_kmno4_decomp", "高锰酸钾制氧气", "加热", "高锰酸钾 —加热→ 锰酸钾 + 二氧化锰 + 氧气",
         "2KMnO4 ==(加热)== K2MnO4 + MnO2 + O2↑",
         {T("KMnO4", 2, P::Solid)}, {T("K2MnO4", 1, P::Solid), T("MnO2", 1, P::Solid), T("O2", 1, P::Gas, true, false)}, false,
         "加热产生无色气体，排水法收集满后带火星木条复燃"},
        {"rxn_kclo3_decomp", "氯酸钾制氧气", "MnO2/加热", "氯酸钾 —二氧化锰/加热→ 氯化钾 + 氧气",
         "2KClO3 ==(MnO2/加热)== 2KCl + 3O2↑",
         {T("KClO3", 2, P::Solid)}, {T("KCl", 2, P::Solid), T("O2", 3, P::Gas, true, false)}, false,
         "加热迅速放出大量氧气"},
        {"rxn_h2o_elec", "水通电分解", "通电", "水 —通电→ 氢气 + 氧气", "2H2O ==(通电)== 2H2↑ + O2↑",
         {T("H2O", 2, P::Liquid)}, {T("H2", 2, P::Gas, true, false), T("O2", 1, P::Gas, true, false)}, false,
         "两极产生无色气泡，负极与正极气体体积比约为 2:1"},
        {"rxn_cu2oh2co3_decomp", "碱式碳酸铜受热分解", "加热", "碱式碳酸铜 —加热→ 氧化铜 + 水 + 二氧化碳",
         "Cu2(OH)2CO3 ==(加热)== 2CuO + H2O + CO2↑",
         {T("Cu2(OH)2CO3", 1, P::Solid)},
         {T("CuO", 2, P::Solid), T("H2O", 1, P::Liquid), T("CO2", 1, P::Gas, true, false)}, false,
         "绿色粉末变黑，试管口出现水珠，生成使澄清石灰水变浑浊的气体"},
        {"rxn_na2co3_hcl", "碳酸钠与稀盐酸反应", "", "碳酸钠 + 盐酸 → 氯化钠 + 水 + 二氧化碳",
         "Na2CO3 + 2HCl == 2NaCl + H2O + CO2↑",
         {T("Na2CO3", 1, P::Solid), T("HCl", 2, P::Aqueous)},
         {T("NaCl", 2, P::Aqueous), T("H2O", 1, P::Liquid), T("CO2", 1, P::Gas, true, false)}, true,
         "固体迅速溶解，剧烈产生大量无色气泡"},
        {"rxn_caco3_hcl", "大理石与稀盐酸制二氧化碳", "", "碳酸钙 + 盐酸 → 氯化钙 + 水 + 二氧化碳",
         "CaCO3 + 2HCl == CaCl2 + H2O + CO2↑",
         {T("CaCO3", 1, P::Solid), T("HCl", 2, P::Aqueous)},
         {T("CaCl2", 1, P::Aqueous), T("H2O", 1, P::Liquid), T("CO2", 1, P::Gas, true, false)}, true,
         "块状固体表面持续平稳产生大量无色气泡，固体逐渐减少"},
        {"rxn_caco3_h2so4", "大理石与稀硫酸（易钝化）", "", "碳酸钙 + 硫酸 → 硫酸钙 + 水 + 二氧化碳",
         "CaCO3 + H2SO4 == CaSO4 + H2O + CO2↑",
         {T("CaCO3", 1, P::Solid), T("H2SO4", 1, P::Aqueous)},
         {T("CaSO4", 1, P::Solid), T("H2O", 1, P::Liquid), T("CO2", 1, P::Gas, true, false)}, true,
         "起初产生少量气泡，随后微溶硫酸钙覆盖大理石表面致反应很快停止"},
        {"rxn_co2_h2o", "二氧化碳与水反应", "", "二氧化碳 + 水 → 碳酸", "CO2 + H2O == H2CO3",
         {T("CO2", 1, P::Gas), T("H2O", 1, P::Liquid)}, {T("H2CO3", 1, P::Aqueous)}, true,
         "湿润紫色石蕊纸花变为红色"},
        {"rxn_h2co3_decomp", "碳酸受热分解", "加热", "碳酸 —加热→ 水 + 二氧化碳", "H2CO3 ==(加热)== H2O + CO2↑",
         {T("H2CO3", 1, P::Aqueous)}, {T("H2O", 1, P::Liquid), T("CO2", 1, P::Gas, true, false)}, false,
         "变红的石蕊纸花受热后重新恢复紫色"},
        {"rxn_co2_caoh2", "二氧化碳使澄清石灰水变浑浊", "", "二氧化碳 + 氢氧化钙 → 碳酸钙 + 水",
         "CO2 + Ca(OH)2 == CaCO3↓ + H2O",
         {T("CO2", 1, P::Gas), T("Ca(OH)2", 1, P::Aqueous)},
         {T("CaCO3", 1, P::Solid, false, true), T("H2O", 1, P::Liquid)}, true,
         "澄清石灰水变浑浊，产生白色沉淀"},
        {"rxn_caco3_calcine", "高温煅烧石灰石", "高温", "碳酸钙 —高温→ 氧化钙 + 二氧化碳",
         "CaCO3 ==(高温)== CaO + CO2↑",
         {T("CaCO3", 1, P::Solid)}, {T("CaO", 1, P::Solid), T("CO2", 1, P::Gas, true, false)}, false,
         "高温分解放出二氧化碳气体"},
        {"rxn_ch4_o2", "甲烷燃烧", "点燃", "甲烷 + 氧气 —点燃→ 二氧化碳 + 水",
         "CH4 + 2O2 ==(点燃)== CO2 + 2H2O",
         {T("CH4", 1, P::Gas), T("O2", 2, P::Gas)}, {T("CO2", 1, P::Gas), T("H2O", 2, P::Liquid)}, true,
         "发出蓝色火焰，放出大量热，干冷烧杯出现水雾，澄清石灰水变浑浊"},
        {"rxn_fe_cuso4", "铁与硫酸铜置换", "", "铁 + 硫酸铜 → 硫酸亚铁 + 铜",
         "Fe + CuSO4 == FeSO4 + Cu",
         {T("Fe", 1, P::Solid), T("CuSO4", 1, P::Aqueous)},
         {T("FeSO4", 1, P::Aqueous), T("Cu", 1, P::Solid)}, true,
         "铁钉表面覆盖一层紫红色固体，溶液由蓝色逐渐变为浅绿色"},
        {"rxn_fe_hcl", "铁与稀盐酸反应", "", "铁 + 盐酸 → 氯化亚铁 + 氢气",
         "Fe + 2HCl == FeCl2 + H2↑",
         {T("Fe", 1, P::Solid), T("HCl", 2, P::Aqueous)},
         {T("FeCl2", 1, P::Aqueous), T("H2", 1, P::Gas, true, false)}, true,
         "产生无色气泡，溶液由无色逐渐变为浅绿色"},
        {"rxn_zn_h2so4", "锌与稀硫酸制氢气", "", "锌 + 硫酸 → 硫酸锌 + 氢气",
         "Zn + H2SO4 == ZnSO4 + H2↑",
         {T("Zn", 1, P::Solid), T("H2SO4", 1, P::Aqueous)},
         {T("ZnSO4", 1, P::Aqueous), T("H2", 1, P::Gas, true, false)}, true,
         "锌粒表面持续平稳产生无色气泡"},
        {"rxn_co_fe2o3", "一氧化碳还原氧化铁", "高温", "氧化铁 + 一氧化碳 —高温→ 铁 + 二氧化碳",
         "Fe2O3 + 3CO ==(高温)== 2Fe + 3CO2",
         {T("Fe2O3", 1, P::Solid), T("CO", 3, P::Gas)}, {T("Fe", 2, P::Solid), T("CO2", 3, P::Gas)}, true,
         "红棕色粉末逐渐变黑，澄清石灰水变浑浊"},
        {"rxn_naoh_hcl", "氢氧化钠与稀盐酸中和", "", "氢氧化钠 + 盐酸 → 氯化钠 + 水",
         "NaOH + HCl == NaCl + H2O",
         {T("NaOH", 1, P::Aqueous), T("HCl", 1, P::Aqueous)},
         {T("NaCl", 1, P::Aqueous), T("H2O", 1, P::Liquid)}, true,
         "放出热量，滴有酚酞的红色溶液逐渐褪为无色"},
        {"rxn_cao_h2o", "生石灰与水反应", "", "氧化钙 + 水 → 氢氧化钙", "CaO + H2O == Ca(OH)2",
         {T("CaO", 1, P::Solid), T("H2O", 1, P::Liquid)}, {T("Ca(OH)2", 1, P::Solid)}, true,
         "放出大量热，液面沸腾产生水雾"},
        {"rxn_naoh_cuso4", "氢氧化钠与硫酸铜复分解", "", "氢氧化钠 + 硫酸铜 → 氢氧化铜 + 硫酸钠",
         "2NaOH + CuSO4 == Cu(OH)2↓ + Na2SO4",
         {T("NaOH", 2, P::Aqueous), T("CuSO4", 1, P::Aqueous)},
         {T("Cu(OH)2", 1, P::Solid, false, true), T("Na2SO4", 1, P::Aqueous)}, true,
         "产生蓝色絮状沉淀"},
        {"rxn_na2co3_caoh2", "碳酸钠与氢氧化钙复分解", "", "碳酸钠 + 氢氧化钙 → 碳酸钙 + 氢氧化钠",
         "Na2CO3 + Ca(OH)2 == CaCO3↓ + 2NaOH",
         {T("Na2CO3", 1, P::Aqueous), T("Ca(OH)2", 1, P::Aqueous)},
         {T("CaCO3", 1, P::Solid, false, true), T("NaOH", 2, P::Aqueous)}, true,
         "产生白色沉淀"},
        {"rxn_hcl_agno3", "稀盐酸与硝酸银检验氯离子", "", "盐酸 + 硝酸银 → 氯化银 + 硝酸",
         "HCl + AgNO3 == AgCl↓ + HNO3",
         {T("HCl", 1, P::Aqueous), T("AgNO3", 1, P::Aqueous)},
         {T("AgCl", 1, P::Solid, false, true), T("HNO3", 1, P::Aqueous)}, true,
         "产生不溶于稀硝酸的白色沉淀"},
        {"rxn_h2so4_baoh2", "稀硫酸与氢氧化钡复分解", "", "硫酸 + 氢氧化钡 → 硫酸钡 + 水",
         "H2SO4 + Ba(OH)2 == BaSO4↓ + 2H2O",
         {T("H2SO4", 1, P::Aqueous), T("Ba(OH)2", 1, P::Aqueous)},
         {T("BaSO4", 1, P::Solid, false, true), T("H2O", 2, P::Liquid)}, true,
         "产生不溶于稀硝酸的白色沉淀并放热"},
    };
}

const ReactionDefinition* ReactionMatcher::FindById(std::string_view reactionId) const noexcept {
    for (const auto& rxn : reactions_) {
        if (rxn.id == reactionId) {
            return &rxn;
        }
    }
    return nullptr;
}

const ReactionDefinition* ReactionMatcher::MatchReactants(
    const std::vector<std::string_view>& reactantFormulas,
    std::string_view conditionZh) const noexcept {
    std::set<std::string_view> querySet(reactantFormulas.begin(), reactantFormulas.end());
    const ReactionDefinition* fallback = nullptr;
    for (const auto& rxn : reactions_) {
        std::set<std::string_view> rxnSet;
        for (const auto& term : rxn.reactants) {
            rxnSet.insert(term.formula);
        }
        if (rxnSet == querySet) {
            if (conditionZh.empty() || rxn.conditionZh == conditionZh) {
                return &rxn;
            }
            if (fallback == nullptr) {
                fallback = &rxn;
            }
        }
    }
    return fallback;
}

EquationCheckResult ReactionMatcher::VerifyEquation(
    const std::vector<ReactionTerm>& lhs,
    const std::vector<ReactionTerm>& rhs,
    std::string_view providedCondition,
    std::string_view expectedCondition) const {
    EquationCheckResult result;
    if (lhs.empty() || rhs.empty()) {
        result.diagnostic = "反应物或生成物为空";
        return result;
    }

    const auto& reg = SubstanceRegistry::Instance();
    bool lhsHasGas = false;
    bool lhsHasSolid = false;
    bool lhsHasAqueous = false;
    int coeffGcd = 0;
    for (const auto& term : lhs) {
        if (term.coeff <= 0) {
            result.diagnostic = "化学计量数必须为正整数";
            return result;
        }
        coeffGcd = (coeffGcd == 0) ? term.coeff : std::gcd(coeffGcd, term.coeff);
        std::map<std::string, int> counts;
        if (!reg.ParseFormulaComposition(term.formula, counts)) {
            result.diagnostic = "反应物化学式非法: " + term.formula;
            return result;
        }
        for (const auto& kv : counts) {
            result.lhsAtoms[kv.first] += kv.second * term.coeff;
        }
        if (term.phase == SubstancePhase::Gas) lhsHasGas = true;
        if (term.phase == SubstancePhase::Solid) lhsHasSolid = true;
        if (term.phase == SubstancePhase::Aqueous) lhsHasAqueous = true;
    }

    bool arrowsOk = true;
    std::string arrowReason;
    for (const auto& term : rhs) {
        if (term.coeff <= 0) {
            result.diagnostic = "生成物化学计量数必须为正整数";
            return result;
        }
        coeffGcd = (coeffGcd == 0) ? term.coeff : std::gcd(coeffGcd, term.coeff);
        std::map<std::string, int> counts;
        if (!reg.ParseFormulaComposition(term.formula, counts)) {
            result.diagnostic = "生成物化学式非法: " + term.formula;
            return result;
        }
        for (const auto& kv : counts) {
            result.rhsAtoms[kv.first] += kv.second * term.coeff;
        }
        if (term.hasGasArrow && (lhsHasGas || term.phase != SubstancePhase::Gas)) {
            arrowsOk = false;
            arrowReason = "反应物中已有气体或生成物非气体，不应标注 ↑";
        }
        if (!term.hasGasArrow && !lhsHasGas && term.phase == SubstancePhase::Gas) {
            arrowsOk = false;
            arrowReason = "反应物无气体而生成气体，需标注 ↑";
        }
        if (term.hasPrecipArrow && (lhsHasSolid || term.phase != SubstancePhase::Solid)) {
            arrowsOk = false;
            arrowReason = "反应物已有固体或生成物非溶液沉淀，不应标注 ↓";
        }
        if (!term.hasPrecipArrow && lhsHasAqueous && !lhsHasSolid && term.phase == SubstancePhase::Solid) {
            arrowsOk = false;
            arrowReason = "溶液中反应物无固体而生成难溶固体，需标注 ↓";
        }
    }

    result.validSyntax = true;
    result.atomsBalanced = (result.lhsAtoms == result.rhsAtoms) && (coeffGcd == 1);
    result.arrowsValid = arrowsOk;
    result.conditionValid = expectedCondition.empty() || (providedCondition == expectedCondition);

    if (!result.atomsBalanced) {
        result.diagnostic = "反应前后原子数目不守恒，请调整化学式前系数（不可更改右下角下标）";
    } else if (!result.conditionValid) {
        result.diagnostic = "缺少或写错反应条件（应为 " + std::string(expectedCondition) + "）";
    } else if (!result.arrowsValid) {
        result.diagnostic = arrowReason;
    } else {
        result.diagnostic = "化学方程式配平、条件与气体/沉淀符号完全规范";
    }
    return result;
}

StoichSolveResult ReactionMatcher::SolveLimitingReactant(
    std::string_view reactionId,
    const std::map<std::string, double>& inputMassG) const {
    StoichSolveResult out;
    out.reactionId = std::string(reactionId);
    const auto* rxn = FindById(reactionId);
    if (rxn == nullptr) {
        out.errorMessage = "未找到指定化学反应";
        return out;
    }

    const auto& reg = SubstanceRegistry::Instance();
    double minExtent = std::numeric_limits<double>::infinity();
    std::string limiting;
    double totalInMass = 0.0;

    for (const auto& kv : inputMassG) {
        if (kv.second < 0.0) {
            out.errorMessage = "反应物质量不能为负值";
            return out;
        }
        totalInMass += kv.second;
    }

    for (const auto& r : rxn->reactants) {
        const auto it = inputMassG.find(r.formula);
        const double mass = (it != inputMassG.end()) ? it->second : 0.0;
        const double molarMass = reg.ComputeMolarMass(r.formula);
        if (molarMass <= 0.0) {
            out.errorMessage = "无法计算反应物相对分子质量: " + r.formula;
            return out;
        }
        const double extent = (mass / molarMass) / static_cast<double>(r.coeff);
        if (extent < minExtent) {
            minExtent = extent;
            limiting = r.formula;
        }
    }

    if (!std::isfinite(minExtent)) {
        minExtent = 0.0;
    }

    out.solved = true;
    out.limitingFormula = limiting;
    out.reactionExtentMol = minExtent;
    out.totalReactantMassG = totalInMass;
    out.phenomenaZh = rxn->phenomenaZh;

    double totalOutMass = 0.0;
    for (const auto& r : rxn->reactants) {
        const auto it = inputMassG.find(r.formula);
        const double mass = (it != inputMassG.end()) ? it->second : 0.0;
        const double molarMass = reg.ComputeMolarMass(r.formula);
        const double consumed = minExtent * static_cast<double>(r.coeff) * molarMass;
        const double rem = std::max(0.0, mass - consumed);
        out.remainingReactantMassG[r.formula] = rem;
        totalOutMass += rem;
    }

    double gasMol = 0.0;
    for (const auto& p : rxn->products) {
        const double molarMass = reg.ComputeMolarMass(p.formula);
        const double mol = minExtent * static_cast<double>(p.coeff);
        const double mass = mol * molarMass;
        out.producedMassG[p.formula] = mass;
        totalOutMass += mass;
        if (p.phase == SubstancePhase::Gas) {
            gasMol += mol;
        }
    }

    out.gasVolumeMlAt25C = gasMol * kMolarGasVolumeMlAt25C;
    out.totalProductPlusRemainMassG = totalOutMass;
    return out;
}

} // namespace enjoyclass::chem
