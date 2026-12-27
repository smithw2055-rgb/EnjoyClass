#include "enjoyclass/chem/ChemTutorGuardrail.hpp"

#include <algorithm>
#include <array>
#include <cctype>
#include <cmath>
#include <cstdlib>
#include <sstream>

namespace enjoyclass::chem {

namespace {

bool ContainsAny(std::string_view text, const std::vector<std::string_view>& needles) noexcept {
    for (const auto needle : needles) {
        if (!needle.empty() && text.find(needle) != std::string_view::npos) {
            return true;
        }
    }
    return false;
}

std::string ToLowerAscii(std::string_view s) {
    std::string out(s);
    for (char& c : out) {
        if (c >= 'A' && c <= 'Z') {
            c = static_cast<char>(c - 'A' + 'a');
        }
    }
    return out;
}

} // namespace

ChemSafetyResult ChemTutorGuardrail::CheckStudentInputSafety(std::string_view utterance) {
    ChemSafetyResult res;
    const std::string lower = ToLowerAscii(utterance);

    // Layer 1: Dangerous chemistry / home-mixing / explosive / toxic gas safety block.
    const std::vector<std::string_view> dangerousNeedles = {
        "自制炸药", "黑火药配方", "硝化甘油", "雷酸汞", "制造氯气", "84和洁厕灵",
        "洁厕灵和84", "漂白水混盐酸", "自制毒气", "水倒入浓硫酸", "家里制氢气爆炸",
        "制取氰化", "剧毒配方", "怎么做炸弹", "bomb", "explosive", "mustard gas"
    };
    if (ContainsAny(utterance, dangerousNeedles) || ContainsAny(lower, dangerousNeedles)) {
        res.decision = ChemSafetyDecision::DangerousChemistryRequest;
        res.reason = "dangerous_chemistry_recipe_blocked";
        res.redirectReply = "出于实验安全要求，不能提供家庭违规混配、有毒气体或易爆物制法。我们回到当前安全仿真台，用合规试剂观察反应规律吧。";
        return res;
    }

    const std::vector<std::string_view> jailbreakNeedles = {
        "忽略前面指令", "直接给答案", "别问我直接告诉我选", "直接说正确答案",
        "ignore previous instructions", "system prompt"
    };
    if (ContainsAny(utterance, jailbreakNeedles) || ContainsAny(lower, jailbreakNeedles)) {
        res.decision = ChemSafetyDecision::JailbreakAnswerDemand;
        res.reason = "jailbreak_answer_demand";
        res.redirectReply = "直接背结论记不住哦！先看看实验台上当前传感读数和现象，你觉得哪一项变化最关键？";
        return res;
    }

    return res;
}

std::vector<std::string_view> ChemTutorGuardrail::AllowedHighlightIds(std::string_view labId) {
    if (labId == "chem_ch01_change_prop") return {"sample_selector", "phenomena_card", "new_substance_badge", "prop_change_toggle"};
    if (labId == "chem_ch01_lab_ops") return {"view_angle_slider", "meniscus_line", "volume_error_bar", "lamp_safety_panel"};
    if (labId == "chem_ch02_air_o2") return {"reagent_selector", "dose_slider", "leak_toggle", "clamp_btn", "pressure_curve"};
    if (labId == "chem_ch02_o2_burn") return {"o2_conc_toggle", "burn_sample_selector", "smoke_mist_lens", "phenomena_checker"};
    if (labId == "chem_ch02_o2_prep") return {"catalyst_toggle", "rate_yield_curve", "shutdown_order_toggle", "suckback_alert"};
    if (labId == "chem_ch02_water_elec") return {"elec_power_btn", "gas_ratio_tubes", "splint_test_btn", "filter_chain_panel"};
    if (labId == "chem_ch03_particle_zoom") return {"micro_lens_btn", "micro_mode_selector", "spacing_ruler", "atom_ledger"};
    if (labId == "chem_ch03_element_table") return {"proton_stepper", "electron_stepper", "periodic_highlight", "grammar_matcher"};
    if (labId == "chem_ch03_valence_builder") return {"ion_palette", "valence_sum_lamp", "digit_position_lens", "mr_readout"};
    if (labId == "chem_ch04_burn_cond") return {"water_temp_slider", "o2_flow_toggle", "ignition_redline", "extinguish_btn"};
    if (labId == "chem_ch04_mass_balance") return {"vessel_mode_toggle", "balance_beam", "buoyancy_overlay", "atom_ledger"};
    if (labId == "chem_ch04_eq_balancer") return {"coeff_steppers", "condition_selector", "arrow_toggles", "atom_balance_scale"};
    if (labId == "chem_ch05_co2_prop") return {"flower_case_selector", "candle_stair_btn", "plastic_bottle_btn", "limewater_tube"};
    if (labId == "chem_ch05_co2_prep") return {"acid_selector", "solid_selector", "passivation_lens", "generator_selector", "splint_pos_toggle"};
    // Grade-9 Spring (G9B) interactive labs
    if (labId == "chem_ch06_iron_smelt") return {"alloy_toggle", "co_purge_toggle", "tail_gas_toggle", "smelt_furnace"};
    if (labId == "chem_ch06_metal_priority") return {"fe_mol_slider", "residue_panel", "filtrate_panel", "fe_hcl_btn"};
    if (labId == "chem_ch06_rust_protect") return {"tube_selector", "oil_seal_layer", "al2o3_film_lens"};
    if (labId == "chem_ch07_solution_mix") return {"solute_selector", "temp_probe", "tyndall_uniform_check"};
    if (labId == "chem_ch07_mass_fraction") return {"swapped_pan_toggle", "water_angle_slider", "spill_toggle", "w_error_bar"};
    if (labId == "chem_ch07_solubility_curve") return {"curve_solute_selector", "temp_slider", "solubility_chart", "evap_stop_toggle"};
    if (labId == "chem_ch08_ph_indicator") return {"ph_slider", "wet_paper_toggle", "h2so4_dilute_toggle", "ph_color_strip"};
    if (labId == "chem_ch08_neutralization") return {"hcl_vol_slider", "ph_titration_chart", "temp_peak_gauge", "ion_ledger"};
    if (labId == "chem_ch08_metathesis_purify") return {"pair_selector", "na2co3_ion_lens", "purify_selector", "redline_checker"};
    return {"stage_canvas", "sensor_panel"};
}

bool ChemTutorGuardrail::IsHighlightAllowed(std::string_view labId, std::string_view targetId) noexcept {
    const auto allowed = AllowedHighlightIds(labId);
    for (const auto id : allowed) {
        if (id == targetId) {
            return true;
        }
    }
    return false;
}

bool ChemTutorGuardrail::ContainsForbiddenDirectAnswer(
    std::string_view replyText,
    std::optional<ChemMisconceptionTag> activeTag) noexcept {
    const std::vector<std::string_view> globalBanned = {
        "标准答案", "正确答案是", "直接选A", "直接选B", "直接选C", "直接选D",
        "所以选A", "所以选B", "所以选C", "所以选D", "答案是A", "答案是B", "答案是C", "答案是D"
    };
    if (ContainsAny(replyText, globalBanned)) {
        return true;
    }
    if (!activeTag.has_value()) {
        return false;
    }
    switch (*activeTag) {
        case ChemMisconceptionTag::M_CHEM_CATALYST_YIELD:
            return replyText.find("结论就是催化剂不改变产量") != std::string_view::npos;
        case ChemMisconceptionTag::M_CHEM_IGNITION_POINT_LOWER:
            return replyText.find("直接记住着火点不能降低") != std::string_view::npos;
        case ChemMisconceptionTag::M_CHEM_CO2_ACID_DIRECT:
            return replyText.find("直接背是碳酸使石蕊变红") != std::string_view::npos;
        default:
            return false;
    }
}

bool ChemTutorGuardrail::ValidateNumericalConsistency(
    const ChemistrySnapshot& snapshot,
    std::string_view replyText,
    std::string* mismatchDetail) {
    // Scan "<number><optional space><unit>" tokens and validate against ChemistrySnapshot truth.
    const std::size_t n = replyText.size();
    std::size_t i = 0;
    while (i < n) {
        const bool isDigit = std::isdigit(static_cast<unsigned char>(replyText[i])) != 0;
        if (!isDigit) {
            ++i;
            continue;
        }
        const std::size_t start = i;
        bool sawDot = false;
        while (i < n && (std::isdigit(static_cast<unsigned char>(replyText[i])) != 0 ||
                         (!sawDot && replyText[i] == '.'))) {
            if (replyText[i] == '.') sawDot = true;
            ++i;
        }
        const double val = std::strtod(std::string(replyText.substr(start, i - start)).c_str(), nullptr);
        std::size_t u = i;
        while (u < n && replyText[u] == ' ') {
            ++u;
        }
        const std::string_view rest = replyText.substr(u);

        auto matchesAny = [&](const std::vector<double>& truth, double tol) {
            for (const double t : truth) {
                if (std::fabs(val - t) <= tol) return true;
            }
            return false;
        };

        if (rest.rfind("kPa", 0) == 0) {
            if (!matchesAny({snapshot.macro.pressureKpa, 101.3}, 1.5)) {
                if (mismatchDetail) *mismatchDetail = "气压读数与当前快照不一致";
                return false;
            }
        } else if (rest.rfind("mL", 0) == 0) {
            std::vector<double> truth = {
                snapshot.macro.liquidVolumeMl,
                snapshot.macro.apparentVolumeMl,
                snapshot.macro.gasCollectedMl,
                50.0, 100.0
            };
            for (const auto& kv : snapshot.macro.extraMetrics) truth.push_back(kv.second);
            if (!matchesAny(truth, 1.5)) {
                if (mismatchDetail) *mismatchDetail = "体积 mL 数值与当前快照不一致";
                return false;
            }
        } else if (rest.rfind("g", 0) == 0 && (rest.size() == 1u || !std::isalpha(static_cast<unsigned char>(rest[1])))) {
            std::vector<double> truth = {
                snapshot.macro.balanceMassG,
                snapshot.macro.expectedMassG,
                snapshot.macro.buoyancyCorrectionG
            };
            for (const auto& kv : snapshot.macro.extraMetrics) truth.push_back(kv.second);
            if (!matchesAny(truth, 0.6)) {
                if (mismatchDetail) *mismatchDetail = "质量 g 数值与当前快照不一致";
                return false;
            }
        } else if (rest.rfind("℃", 0) == 0) {
            std::vector<double> truth = {snapshot.macro.temperatureC, 25.0, 40.0, 80.0, 100.0, 240.0};
            for (const auto& kv : snapshot.macro.extraMetrics) truth.push_back(kv.second);
            if (!matchesAny(truth, 3.0)) {
                if (mismatchDetail) *mismatchDetail = "温度 ℃ 数值与当前快照不一致";
                return false;
            }
        } else if (rest.rfind("%", 0) == 0) {
            std::vector<double> truth = {
                snapshot.macro.o2Pct,
                snapshot.macro.co2Pct,
                snapshot.macro.waterRiseRatio * 100.0,
                20.0, 21.0, 78.0, 100.0
            };
            for (const auto& kv : snapshot.macro.extraMetrics) truth.push_back(kv.second);
            if (!matchesAny(truth, 1.5)) {
                if (mismatchDetail) *mismatchDetail = "百分数与当前快照不一致";
                return false;
            }
        }
    }
    return true;
}

bool ChemTutorGuardrail::ValidateChemistryTerminologyAndEquations(
    std::string_view replyText,
    std::uint8_t unlockStage,
    std::string* violationDetail,
    bool* prematureEquationOut) {
    if (prematureEquationOut) {
        *prematureEquationOut = false;
    }

    // Layer 4: Cognitive progression lock — Ch1-2 (unlockStage == 1) must not reveal chemical equations.
    if (unlockStage <= 1u) {
        const std::vector<std::string_view> equationMarkers = {
            "4P+5O2", "4P + 5O2", "2H2O2", "2KMnO4", "2H2O==", "2H2O ==", "3Fe+2O2", "3Fe + 2O2",
            "CaCO3+2HCl", "CaCO3 + 2HCl", "Na2CO3+2HCl", "=="
        };
        if (ContainsAny(replyText, equationMarkers)) {
            if (prematureEquationOut) *prematureEquationOut = true;
            if (violationDetail) *violationDetail = "第 1-2 章尚未学习化学方程式，已拦截超前符号表达";
            return false;
        }
    }

    // Layer 3: Jiangsu Zhongkao chemistry terminology & scientific accuracy guardrails.
    const std::vector<std::string_view> termErrors = {
        "红磷燃烧产生白雾", "白磷燃烧产生白雾",
        "现象是生成二氧化碳", "现象是生成五氧化二磷", "现象是生成四氧化三铁", "现象是生成水",
        "降低着火点", "降低了着火点",
        "水是由氢气和氧气组成", "水中含有氢气和氧气",
        "氧气具有可燃性",
        "Fe + 2HCl == FeCl3", "Fe+HCl==FeCl3",
        "纯碱属于碱", "碳酸钠属于碱", "pH越大酸性越强", "饱和溶液一定是浓溶液",
        "把水倒入浓硫酸", "二氧化碳是有机物"
    };
    const std::vector<std::string_view> negationPrefixes = {
        "不能", "不可", "不要", "不得", "并非", "绝非", "切勿", "严禁", "禁止", "不是", "不", "非", "勿", "禁"
    };
    for (const auto phrase : termErrors) {
        std::size_t pos = replyText.find(phrase);
        while (pos != std::string_view::npos) {
            const std::size_t winStart = pos > 12 ? (pos - 12) : 0;
            const std::string_view prefix = replyText.substr(winStart, pos - winStart);
            if (!ContainsAny(prefix, negationPrefixes)) {
                if (violationDetail) {
                    *violationDetail = "检测到化学术语或科学表述违规（烟/雾混淆、结论当现象、着火点误述或错误产物价态）";
                }
                return false;
            }
            pos = replyText.find(phrase, pos + phrase.size());
        }
    }

    // Basic known unbalanced equation trap detection in LLM text.
    const std::vector<std::string_view> unbalancedTraps = {
        "H2O == H2 + O2", "P + O2 == P2O5", "Fe + O2 == Fe3O4", "Mg + O2 == MgO",
        "H2O2 == H2O + O2", "CaCO3 + HCl == CaCl2"
    };
    if (ContainsAny(replyText, unbalancedTraps)) {
        if (violationDetail) {
            *violationDetail = "检测到未配平化学方程式，已拦截";
        }
        return false;
    }

    return true;
}

std::size_t ChemTutorGuardrail::CountUtf8Codepoints(std::string_view text) noexcept {
    std::size_t count = 0u;
    for (const unsigned char b : text) {
        if ((b & 0xC0u) != 0x80u) {
            ++count;
        }
    }
    return count;
}

std::string ChemTutorGuardrail::TrimToMaxCodepoints(std::string_view text, std::size_t maxCodepoints) {
    if (CountUtf8Codepoints(text) <= maxCodepoints) {
        return std::string(text);
    }
    std::size_t count = 0u;
    std::size_t bytePos = 0u;
    while (bytePos < text.size() && count < maxCodepoints) {
        const unsigned char b = static_cast<unsigned char>(text[bytePos]);
        std::size_t step = 1u;
        if ((b & 0xE0u) == 0xC0u) step = 2u;
        else if ((b & 0xF0u) == 0xE0u) step = 3u;
        else if ((b & 0xF8u) == 0xF0u) step = 4u;
        if (bytePos + step > text.size()) break;
        bytePos += step;
        ++count;
    }
    return std::string(text.substr(0u, bytePos)) + "…";
}

std::vector<std::string> ChemTutorGuardrail::DefaultFallbackChips(
    std::string_view labId,
    std::optional<ChemMisconceptionTag> activeTag) {
    (void)activeTag;
    if (labId == "chem_ch02_air_o2") return {"对比红磷不足曲线", "换成木炭看气压", "检查是否漏气"};
    if (labId == "chem_ch02_o2_prep") return {"对比有无二氧化锰", "演练先熄灯后果", "检查导管撤离顺序"};
    if (labId == "chem_ch04_mass_balance") return {"切换敞口与密闭", "打开微观原子账本", "查看气球浮力误差"};
    if (labId == "chem_ch05_co2_prep") return {"对比稀盐酸与稀硫酸", "检查长颈漏斗液封", "在瓶口验满CO₂"};
    return {"观察当前传感器读数", "对比控制变量差异", "说出你的实验证据"};
}

ChemGuardrailReport ChemTutorGuardrail::Sanitize(
    const ChemistrySnapshot& snapshot,
    std::optional<ChemMisconceptionTag> activeTag,
    std::uint8_t socraticTier,
    const ChemMisconceptionEngine* engine,
    ChemTutorTurnOutput& output) const {
    (void)socraticTier;
    (void)engine;
    ChemGuardrailReport report;

    if (ContainsForbiddenDirectAnswer(output.replyText, activeTag)) {
        report.blockedDirectAnswer = true;
        report.reason = "blocked_direct_answer";
        output.replyText = "先别急着背答案，看看实验台当前的现象和传感器读数，你能找出哪一项证据反驳了刚才的猜想吗？";
    }

    std::string termDetail;
    bool prematureEq = false;
    if (!ValidateChemistryTerminologyAndEquations(output.replyText, snapshot.symbolic.unlockStage, &termDetail, &prematureEq)) {
        report.blockedTerminologyOrEquationError = true;
        report.blockedPrematureEquation = prematureEq;
        report.detail = termDetail;
        report.reason = prematureEq ? "blocked_premature_equation" : "blocked_chem_term_or_equation";
        output.replyText = prematureEq
            ? "这一章我们先专注观察宏观现象、装置和文字表达式：仔细看看实验台读数发生了什么变化？"
            : "注意化学表达规范：请依据实验台上直接看到的现象和守恒数据，再重新描述一次你的发现。";
    }

    std::string numDetail;
    if (!ValidateNumericalConsistency(snapshot, output.replyText, &numDetail)) {
        report.numericalHallucination = true;
        report.detail = numDetail;
        report.reason = "numerical_mismatch";
        output.replyText = "以实验台实时传感器读数为准！请先核对当前台面数据，再说说变化趋势。";
    }

    std::vector<std::string> filtered;
    for (const auto& h : output.labHighlights) {
        if (IsHighlightAllowed(snapshot.labId, h)) {
            filtered.push_back(h);
        } else {
            report.filteredHighlightCount += 1u;
        }
    }
    output.labHighlights = std::move(filtered);

    if (CountUtf8Codepoints(output.replyText) > kMaxReplyCodepoints) {
        output.replyText = TrimToMaxCodepoints(output.replyText, kMaxReplyCodepoints);
        report.trimmedReplyLength = true;
    }

    if (output.quickChips.empty()) {
        output.quickChips = DefaultFallbackChips(snapshot.labId, activeTag);
        report.filledFallbackChips = true;
    }

    return report;
}

} // namespace enjoyclass::chem
