#include "enjoyclass/chem/ChemMisconceptionEngine.hpp"

#include <algorithm>
#include <array>
#include <sstream>

namespace enjoyclass::chem {

namespace {

constexpr std::array<ChemTagMetadata, ChemMisconceptionEngine::kTagCount> kTagMeta = {{
    // Chapter 1
    {ChemMisconceptionTag::M_CHEM_CHANGE_PHENOM, 1, "M_CHEM_CHANGE_PHENOM",
     "change_new_substance_check", "误把发光/放热/冒泡当化学变化充分条件", "", "phy_phase_melting"},
    {ChemMisconceptionTag::M_CHEM_PROP_VS_CHANGE, 1, "M_CHEM_PROP_VS_CHANGE",
     "prop_vs_change_pair", "混淆物质性质与变化过程", "", ""},
    {ChemMisconceptionTag::M_CHEM_CYLINDER_READ, 1, "M_CHEM_CYLINDER_READ",
     "cylinder_meniscus_parallax", "量筒俯仰视读数与实际量取偏差颠倒", "math_fraction_error_dir", ""},
    // Chapter 2
    {ChemMisconceptionTag::M_CHEM_AIR_MASS_VOL, 2, "M_CHEM_AIR_MASS_VOL",
     "air_vol_vs_mass_bar", "混淆空气中氧气 21% 为体积分数而非质量分数", "math_volume_ratio_pct", ""},
    {ChemMisconceptionTag::M_CHEM_AIR_O2_ERR, 2, "M_CHEM_AIR_O2_ERR",
     "air_o2_pressure_curve", "测空气氧气含量偏小归因或木炭替代误区", "math_volume_ratio_pct", "phy_pres_gas"},
    {ChemMisconceptionTag::M_CHEM_SMOKE_MIST_CONCL, 2, "M_CHEM_SMOKE_MIST_CONCL",
     "burn_smoke_vs_mist_check", "混淆白烟与白雾或把结论写进实验现象", "", "phy_phase_vapor_condense"},
    {ChemMisconceptionTag::M_CHEM_O2_FUEL, 2, "M_CHEM_O2_FUEL",
     "o2_support_not_burn", "误认为氧气具有可燃性可作燃料", "", ""},
    {ChemMisconceptionTag::M_CHEM_CATALYST_YIELD, 2, "M_CHEM_CATALYST_YIELD",
     "catalyst_rate_vs_yield", "误认为催化剂能增加生成物总产量", "math_curve_slope_plateau", ""},
    {ChemMisconceptionTag::M_CHEM_SUCKBACK_ORDER, 2, "M_CHEM_SUCKBACK_ORDER",
     "o2_suckback_pressure_alert", "制氧结束先熄灯后撤导管引发倒吸", "", "phy_pres_gas"},
    {ChemMisconceptionTag::M_CHEM_WATER_CONTAINS_GAS, 2, "M_CHEM_WATER_CONTAINS_GAS",
     "water_elec_elem_vs_mix", "误认为水中含有氢气和氧气", "math_volume_ratio_pct", ""},
    // Chapter 3
    {ChemMisconceptionTag::M_CHEM_ATOM_DIVIDE_STATE, 3, "M_CHEM_ATOM_DIVIDE_STATE",
     "evap_vs_elec_particle", "混淆物理变化分子间距改变与化学变化分子裂解", "", "phy_atom_molecule"},
    {ChemMisconceptionTag::M_CHEM_MACRO_MICRO_MIX, 3, "M_CHEM_MACRO_MICRO_MIX",
     "macro_micro_grammar_match", "宏观元素与微观分子原子表达混用", "", "phy_atom_molecule"},
    {ChemMisconceptionTag::M_CHEM_ELEM_COUNT_ATOM, 3, "M_CHEM_ELEM_COUNT_ATOM",
     "proton_element_identity", "忽略质子数决定元素种类或误判离子元素归属", "", "phy_atom_structure"},
    {ChemMisconceptionTag::M_CHEM_VALENCE_SUBSCRIPT, 3, "M_CHEM_VALENCE_SUBSCRIPT",
     "formula_digit_positions", "混淆化学式系数、下标、离子电荷与化合价位置含义", "math_stoich_proportion", ""},
    // Chapter 4
    {ChemMisconceptionTag::M_CHEM_IGNITION_POINT_LOWER, 4, "M_CHEM_IGNITION_POINT_LOWER",
     "burn_ignition_point_fixed", "误认为用水灭火是降低了可燃物的着火点", "", "phy_phase_boiling"},
    {ChemMisconceptionTag::M_CHEM_MASS_OPEN_LOST, 4, "M_CHEM_MASS_OPEN_LOST",
     "mass_open_vs_closed_check", "敞口逸气或浮力偏差导致误判质量不守恒", "", "phy_buoy_archimedes"},
    {ChemMisconceptionTag::M_CHEM_MASS_PHYS_APPLY, 4, "M_CHEM_MASS_PHYS_APPLY",
     "mass_law_chem_only", "用质量守恒定律解释物理变化", "", "phy_prop_mass"},
    {ChemMisconceptionTag::M_CHEM_EQ_UNBALANCED_ARROWS, 4, "M_CHEM_EQ_UNBALANCED_ARROWS",
     "eq_balance_and_arrows", "改下标配平或漏条件、误标气体沉淀箭头", "math_lcm_balancing", ""},
    // Chapter 5
    {ChemMisconceptionTag::M_CHEM_CO2_ACID_DIRECT, 5, "M_CHEM_CO2_ACID_DIRECT",
     "co2_litmus_four_flowers", "误认为 CO2 气体直接使干燥石蕊变红", "", ""},
    {ChemMisconceptionTag::M_CHEM_CO2_H2SO4_PASSIV, 5, "M_CHEM_CO2_H2SO4_PASSIV",
     "co2_reagent_passivation", "误用稀硫酸或碳酸钠粉末实验室制取 CO2", "math_curve_slope_plateau", ""},
    {ChemMisconceptionTag::M_CHEM_CO2_COLLECT_METHOD, 5, "M_CHEM_CO2_COLLECT_METHOD",
     "co2_apparatus_diagnose", "长颈漏斗未液封或验满将木条伸入瓶内", "", "phy_pres_gas"},
    // Chapter 6 (4)
    {ChemMisconceptionTag::M_CHEM_ALLOY_PURE_HARD, 6, "M_CHEM_ALLOY_PURE_HARD",
     "alloy_lattice_compare", "误认为纯金属比合金硬度更大、熔点更低", "", "phy_prop_attributes"},
    {ChemMisconceptionTag::M_CHEM_FE_HCL_FECL3, 6, "M_CHEM_FE_HCL_FECL3",
     "fe_displacement_fe2_green", "误认为铁与稀盐酸/硫酸铜置换生成 +3 价铁盐", "", ""},
    {ChemMisconceptionTag::M_CHEM_METAL_PRIORITY, 6, "M_CHEM_METAL_PRIORITY",
     "metal_priority_filter_sim", "混合盐溶液加铁/锌粉时判错优先置换滤渣滤液", "math_stoich_proportion", ""},
    {ChemMisconceptionTag::M_CHEM_RUST_WATER_ONLY, 6, "M_CHEM_RUST_WATER_ONLY",
     "iron_rust_three_tubes", "误认为铁生锈只需水或只需氧气、或铁锈致密防锈", "", ""},
    // Chapter 7 (5)
    {ChemMisconceptionTag::M_CHEM_SOLUTION_COLORLESS, 7, "M_CHEM_SOLUTION_COLORLESS",
     "solution_colored_uniform", "误认为溶液一定无色透明", "", ""},
    {ChemMisconceptionTag::M_CHEM_SATURATED_CONC, 7, "M_CHEM_SATURATED_CONC",
     "saturated_vs_concentrated", "误认为饱和溶液一定是浓溶液", "math_fraction_error_dir", ""},
    {ChemMisconceptionTag::M_CHEM_SOLUBILITY_UNITS, 7, "M_CHEM_SOLUBILITY_UNITS",
     "solubility_curve_crystallize", "溶解度计算混淆 100g 溶剂与 100g 溶液或误判 Ca(OH)2 降温析晶", "math_solubility_fraction", ""},
    {ChemMisconceptionTag::M_CHEM_PREP_SOL_ERR, 7, "M_CHEM_PREP_SOL_ERR",
     "nacl_prep_error_chain", "配制溶液左码右物、仰俯视量水及装瓶洒出判错质量分数偏差", "math_fraction_error_dir", "phy_prop_mass"},
    {ChemMisconceptionTag::M_CHEM_EVAP_DRY_STOP, 7, "M_CHEM_EVAP_DRY_STOP",
     "evap_residual_heat_stop", "粗盐提纯蒸发结晶加热到完全蒸干才熄灯", "", "phy_phase_boiling"},
    // Chapter 8 (6)
    {ChemMisconceptionTag::M_CHEM_PH_ACID_STRENGTH, 8, "M_CHEM_PH_ACID_STRENGTH",
     "ph_wet_paper_dilution", "误认为 pH 越大酸性越强或湿润试纸不影响酸碱测量", "math_log_ph_scale", ""},
    {ChemMisconceptionTag::M_CHEM_CONC_H2SO4_DILUTE, 8, "M_CHEM_CONC_H2SO4_DILUTE",
     "conc_h2so4_acid_into_water", "稀释浓硫酸误将水倒入浓硫酸引发沸腾飞溅", "", "phy_prop_density"},
    {ChemMisconceptionTag::M_CHEM_NEUTRAL_NO_SIGN, 8, "M_CHEM_NEUTRAL_NO_SIGN",
     "neutralization_ph_temp_ion", "误认为无明显现象的 NaOH+HCl 未发生反应", "math_curve_slope_plateau", ""},
    {ChemMisconceptionTag::M_CHEM_NA2CO3_ALKALI, 8, "M_CHEM_NA2CO3_ALKALI",
     "na2co3_salt_not_base", "误认为纯碱 Na2CO3 显碱性即属于碱", "", ""},
    {ChemMisconceptionTag::M_CHEM_METATHESIS_COND, 8, "M_CHEM_METATHESIS_COND",
     "metathesis_ion_matrix", "忽略沉淀/气体/水条件随意拼凑复分解反应", "", ""},
    {ChemMisconceptionTag::M_CHEM_PURIFY_NEW_IMPURITY, 8, "M_CHEM_PURIFY_NEW_IMPURITY",
     "purify_three_redlines", "除杂忽略“不增新杂、不减主料、易分离”三红线", "", ""},
    // Chapter 9 (1)
    {ChemMisconceptionTag::M_CHEM_ORGANIC_CO2, 9, "M_CHEM_ORGANIC_CO2",
     "organic_inorganic_carbon_sort", "误认为所有含碳化合物（CO/CO2/CaCO3）都是有机物", "", ""},
}};

int StatusPriority(ChemMisconceptionStatus s) noexcept {
    switch (s) {
        case ChemMisconceptionStatus::Relapsed: return 4;
        case ChemMisconceptionStatus::Active: return 3;
        case ChemMisconceptionStatus::Verifying: return 2;
        case ChemMisconceptionStatus::Resolved: return 1;
        case ChemMisconceptionStatus::Unseen: return 0;
    }
    return 0;
}

} // namespace

const ChemTagMetadata& GetChemTagMetadata(ChemMisconceptionTag tag) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx < kTagMeta.size()) {
        return kTagMeta[idx];
    }
    return kTagMeta[0];
}

std::optional<ChemMisconceptionTag> ParseChemTagCode(std::string_view code) noexcept {
    for (const auto& meta : kTagMeta) {
        if (meta.code == code) {
            return meta.tag;
        }
    }
    return std::nullopt;
}

std::string_view ChemTagCode(ChemMisconceptionTag tag) noexcept {
    return GetChemTagMetadata(tag).code;
}

ChemMisconceptionEngine::ChemMisconceptionEngine() noexcept {
    Reset();
}

void ChemMisconceptionEngine::Reset() noexcept {
    for (std::size_t i = 0; i < kTagCount; ++i) {
        records_[i] = ChemMisconceptionRecord{};
        records_[i].tag = static_cast<ChemMisconceptionTag>(i);
    }
}

bool ChemMisconceptionEngine::Trigger(
    ChemMisconceptionTag tag,
    ChemTriggerSource source,
    std::uint64_t timestampMs) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return false;
    }
    auto& rec = records_[idx];
    const bool wasResolved = (rec.status == ChemMisconceptionStatus::Resolved);
    const bool wasUnseen = (rec.status == ChemMisconceptionStatus::Unseen);

    rec.lastTriggerSource = source;
    rec.triggerCount += 1u;
    rec.lastUpdatedMs = timestampMs;

    if (wasResolved) {
        rec.status = ChemMisconceptionStatus::Relapsed;
        rec.relapseCount += 1u;
        rec.visualCheckAchieved = false;
        rec.rubricPassed = false;
        rec.socraticTier = 1u;
        rec.stuckTurns = 0u;
        return true;
    }
    if (wasUnseen) {
        rec.status = ChemMisconceptionStatus::Active;
        rec.socraticTier = 1u;
        rec.stuckTurns = 0u;
        return true;
    }
    return false;
}

bool ChemMisconceptionEngine::RecordVisualCheck(
    std::string_view checkId,
    std::uint64_t timestampMs) noexcept {
    bool matchedAny = false;
    for (std::size_t i = 0; i < kTagCount; ++i) {
        if (kTagMeta[i].requiredVisualCheckId == checkId) {
            matchedAny = true;
            auto& rec = records_[i];
            rec.visualCheckAchieved = true;
            rec.lastUpdatedMs = timestampMs;
            if (rec.status == ChemMisconceptionStatus::Active ||
                rec.status == ChemMisconceptionStatus::Relapsed) {
                rec.status = ChemMisconceptionStatus::Verifying;
            }
        }
    }
    return matchedAny;
}

void ChemMisconceptionEngine::AdvanceSocraticStuckTurn(
    ChemMisconceptionTag tag,
    std::uint64_t timestampMs) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return;
    }
    auto& rec = records_[idx];
    rec.stuckTurns += 1u;
    if (rec.socraticTier < 3u) {
        rec.socraticTier += 1u;
    }
    rec.lastUpdatedMs = timestampMs;
}

bool ChemMisconceptionEngine::TryResolve(
    ChemMisconceptionTag tag,
    bool rubricPassed,
    std::uint64_t timestampMs) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return false;
    }
    auto& rec = records_[idx];
    rec.lastUpdatedMs = timestampMs;
    if (rubricPassed) {
        rec.rubricPassed = true;
    }
    if (!rec.visualCheckAchieved || !rec.rubricPassed) {
        return false;
    }
    rec.status = ChemMisconceptionStatus::Resolved;
    rec.stuckTurns = 0u;
    return true;
}

const ChemMisconceptionRecord& ChemMisconceptionEngine::Record(ChemMisconceptionTag tag) const noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx < kTagCount) {
        return records_[idx];
    }
    return records_[0];
}

std::vector<ChemMisconceptionRecord> ChemMisconceptionEngine::PrioritySortedBook() const {
    std::vector<ChemMisconceptionRecord> out;
    out.reserve(kTagCount);
    for (const auto& rec : records_) {
        if (rec.status != ChemMisconceptionStatus::Unseen) {
            out.push_back(rec);
        }
    }
    std::sort(out.begin(), out.end(), [](const ChemMisconceptionRecord& a, const ChemMisconceptionRecord& b) {
        const int pa = StatusPriority(a.status);
        const int pb = StatusPriority(b.status);
        if (pa != pb) {
            return pa > pb;
        }
        if (a.relapseCount != b.relapseCount) {
            return a.relapseCount > b.relapseCount;
        }
        return a.lastUpdatedMs > b.lastUpdatedMs;
    });
    return out;
}

std::string ChemMisconceptionEngine::BookToJson() const {
    const auto list = PrioritySortedBook();
    std::ostringstream oss;
    oss << "{\"schemaVersion\":\"chem-book-1.0\",\"count\":" << list.size() << ",\"items\":[";
    for (std::size_t i = 0; i < list.size(); ++i) {
        const auto& rec = list[i];
        const auto& meta = GetChemTagMetadata(rec.tag);
        if (i > 0u) {
            oss << ',';
        }
        oss << "{\"tagId\":\"" << meta.code << "\""
            << ",\"chapter\":" << static_cast<int>(meta.chapter)
            << ",\"status\":\"" << StatusCode(rec.status) << "\""
            << ",\"triggerSource\":\"" << TriggerSourceCode(rec.lastTriggerSource) << "\""
            << ",\"socraticTier\":" << static_cast<int>(rec.socraticTier)
            << ",\"visualCheckAchieved\":" << (rec.visualCheckAchieved ? "true" : "false")
            << ",\"rubricPassed\":" << (rec.rubricPassed ? "true" : "false")
            << ",\"relapseCount\":" << rec.relapseCount
            << ",\"mathGapId\":\"" << meta.mathGapId << "\""
            << ",\"physicsLinkId\":\"" << meta.physicsLinkId << "\""
            << "}";
    }
    oss << "]}";
    return oss.str();
}

} // namespace enjoyclass::chem
