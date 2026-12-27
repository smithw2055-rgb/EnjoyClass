#include "enjoyclass/chem/GasPrepEngine.hpp"

#include <algorithm>
#include <cmath>

#include "enjoyclass/chem/ReactionMatcher.hpp"

namespace enjoyclass::chem {

GasPrepEngine::GasPrepEngine() {
    Reset();
}

std::string_view GasPrepEngine::ChapterId() const noexcept {
    return (activeLabId_ == "chem_ch02_o2_prep") ? "chem_ch02" : "chem_ch05";
}

std::uint8_t GasPrepEngine::UnlockStage() const noexcept {
    return (activeLabId_ == "chem_ch02_o2_prep") ? 1u : 3u;
}

bool GasPrepEngine::SupportsLab(std::string_view labId) const noexcept {
    return labId == "chem_ch02_o2_prep" || labId == "chem_ch05_co2_prop" ||
           labId == "chem_ch05_co2_prep" || labId == "chem_bench_503";
}

bool GasPrepEngine::SelectLab(std::string_view labId) {
    if (!SupportsLab(labId)) {
        return false;
    }
    activeLabId_ = std::string(labId);
    Reset();
    return true;
}

void GasPrepEngine::Reset() {
    o2SubMode_ = "h2o2_catalyst";
    hasMnO2_ = true;
    h2o2MassG_ = 6.8;
    hasCottonPlug_ = true;
    earlyCollect_ = false;
    shutdownOrder_ = "tube_first";
    o2PrepPredLocked_ = false;
    o2PrepObservedMask_ = 0;

    flowerCase_ = 4;
    bottleShaken_ = false;
    candlePoured_ = false;
    limewaterBubbled_ = false;
    flowerObservedMask_ = 0;

    acidType_ = "dilute_hcl";
    solidType_ = "marble_lumps";
    generatorType_ = "sealed_funnel";
    stopcockOpen_ = true;
    splintPos_ = "mouth";
    co2PrepPredLocked_ = false;
    co2PrepObservedMask_ = 0;

    fossilIndex_ = 70.0;
    forestIndex_ = 40.0;
    greenPowerIndex_ = 30.0;
    ccsIndex_ = 15.0;

    if (activeLabId_ == "chem_ch02_o2_prep") RecomputeO2Prep();
    else if (activeLabId_ == "chem_ch05_co2_prop") RecomputeCo2Prop();
    else if (activeLabId_ == "chem_ch05_co2_prep") RecomputeCo2Prep();
    else RecomputeCarbonCycle();
}

ChemLabDispatchResult GasPrepEngine::DispatchAction(
    const ChemActionEvent& action,
    ChemMisconceptionEngine* misconceptions) {
    ChemLabDispatchResult res;
    lastTs_ = action.timestampMs;

    auto triggerTag = [&](ChemMisconceptionTag tag, ChemTriggerSource src) {
        if (misconceptions != nullptr) {
            if (misconceptions->Trigger(tag, src, lastTs_)) {
                res.newlyTriggeredTags.push_back(tag);
            }
        }
    };

    if (activeLabId_ == "chem_ch02_o2_prep") {
        if (action.controlId == "lock_prediction") {
            o2PrepPredLocked_ = true;
            if (action.stringValue == "catalyst_more_o2") {
                triggerTag(ChemMisconceptionTag::M_CHEM_CATALYST_YIELD, ChemTriggerSource::BlindPrediction);
            } else if (action.stringValue == "extinguish_first") {
                triggerTag(ChemMisconceptionTag::M_CHEM_SUCKBACK_ORDER, ChemTriggerSource::BlindPrediction);
            }
            res.accepted = true;
        } else if (action.controlId == "sub_mode") {
            if (action.stringValue == "h2o2_catalyst" || action.stringValue == "kmno4_heat") {
                o2SubMode_ = action.stringValue;
                res.accepted = true;
            }
        } else if (action.controlId == "has_mno2") {
            hasMnO2_ = (action.numericValue != 0.0);
            o2PrepObservedMask_ |= (hasMnO2_ ? 1 : 2);
            if ((o2PrepObservedMask_ & 3) == 3 && misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("catalyst_rate_vs_yield", lastTs_);
            }
            res.accepted = true;
        } else if (action.controlId == "h2o2_mass_g") {
            h2o2MassG_ = std::clamp(action.numericValue, 1.7, 17.0);
            res.accepted = true;
        } else if (action.controlId == "cotton_plug") {
            hasCottonPlug_ = (action.numericValue != 0.0);
            res.accepted = true;
        } else if (action.controlId == "early_collect") {
            earlyCollect_ = (action.numericValue != 0.0);
            res.accepted = true;
        } else if (action.controlId == "shutdown_order") {
            if (action.stringValue == "tube_first" || action.stringValue == "extinguish_first") {
                shutdownOrder_ = action.stringValue;
                o2PrepObservedMask_ |= 4;
                if (shutdownOrder_ == "extinguish_first") {
                    triggerTag(ChemMisconceptionTag::M_CHEM_SUCKBACK_ORDER, ChemTriggerSource::SimulationActionLog);
                }
                if (misconceptions != nullptr) {
                    misconceptions->RecordVisualCheck("o2_suckback_pressure_alert", lastTs_);
                }
                res.accepted = true;
            }
        }
        if (res.accepted) RecomputeO2Prep();
    } else if (activeLabId_ == "chem_ch05_co2_prop") {
        if (action.controlId == "flower_case") {
            const int c = static_cast<int>(action.numericValue);
            if (c >= 1 && c <= 5) {
                flowerCase_ = c;
                flowerObservedMask_ |= (1 << (c - 1));
                if ((flowerObservedMask_ & 0b01100) == 0b01100 && misconceptions != nullptr) {
                    misconceptions->RecordVisualCheck("co2_litmus_four_flowers", lastTs_);
                }
                res.accepted = true;
            }
        } else if (action.controlId == "predict_dry_flower_red") {
            triggerTag(ChemMisconceptionTag::M_CHEM_CO2_ACID_DIRECT, ChemTriggerSource::BlindPrediction);
            res.accepted = true;
        } else if (action.controlId == "shake_bottle") {
            bottleShaken_ = (action.numericValue != 0.0);
            res.accepted = true;
        } else if (action.controlId == "pour_candle") {
            candlePoured_ = (action.numericValue != 0.0);
            res.accepted = true;
        } else if (action.controlId == "bubble_limewater") {
            limewaterBubbled_ = (action.numericValue != 0.0);
            res.accepted = true;
        }
        if (res.accepted) RecomputeCo2Prop();
    } else if (activeLabId_ == "chem_ch05_co2_prep") {
        if (action.controlId == "lock_prediction") {
            co2PrepPredLocked_ = true;
            if (action.stringValue == "h2so4_works") {
                triggerTag(ChemMisconceptionTag::M_CHEM_CO2_H2SO4_PASSIV, ChemTriggerSource::BlindPrediction);
            } else if (action.stringValue == "splint_inside") {
                triggerTag(ChemMisconceptionTag::M_CHEM_CO2_COLLECT_METHOD, ChemTriggerSource::BlindPrediction);
            }
            res.accepted = true;
        } else if (action.controlId == "acid_type") {
            if (action.stringValue == "dilute_hcl" || action.stringValue == "dilute_h2so4") {
                acidType_ = action.stringValue;
                if (acidType_ == "dilute_h2so4") {
                    co2PrepObservedMask_ |= 2;
                    triggerTag(ChemMisconceptionTag::M_CHEM_CO2_H2SO4_PASSIV, ChemTriggerSource::SimulationActionLog);
                    if (misconceptions != nullptr) {
                        misconceptions->RecordVisualCheck("co2_reagent_passivation", lastTs_);
                    }
                } else {
                    co2PrepObservedMask_ |= 1;
                }
                res.accepted = true;
            }
        } else if (action.controlId == "solid_type") {
            if (action.stringValue == "marble_lumps" || action.stringValue == "na2co3_powder") {
                solidType_ = action.stringValue;
                if (solidType_ == "na2co3_powder") {
                    triggerTag(ChemMisconceptionTag::M_CHEM_CO2_H2SO4_PASSIV, ChemTriggerSource::SimulationActionLog);
                }
                res.accepted = true;
            }
        } else if (action.controlId == "generator_type") {
            if (action.stringValue == "sealed_funnel" || action.stringValue == "unsealed_funnel" ||
                action.stringValue == "separating_funnel" || action.stringValue == "kipp_plate") {
                generatorType_ = action.stringValue;
                if (generatorType_ == "unsealed_funnel") {
                    triggerTag(ChemMisconceptionTag::M_CHEM_CO2_COLLECT_METHOD, ChemTriggerSource::SimulationActionLog);
                } else {
                    co2PrepObservedMask_ |= 4;
                }
                if (misconceptions != nullptr) {
                    misconceptions->RecordVisualCheck("co2_apparatus_diagnose", lastTs_);
                }
                res.accepted = true;
            }
        } else if (action.controlId == "stopcock_open") {
            stopcockOpen_ = (action.numericValue != 0.0);
            res.accepted = true;
        } else if (action.controlId == "splint_pos") {
            if (action.stringValue == "mouth" || action.stringValue == "inside") {
                splintPos_ = action.stringValue;
                if (splintPos_ == "inside") {
                    triggerTag(ChemMisconceptionTag::M_CHEM_CO2_COLLECT_METHOD, ChemTriggerSource::SimulationActionLog);
                }
                if (misconceptions != nullptr) {
                    misconceptions->RecordVisualCheck("co2_apparatus_diagnose", lastTs_);
                }
                res.accepted = true;
            }
        }
        if (res.accepted) RecomputeCo2Prep();
    } else if (activeLabId_ == "chem_bench_503") {
        if (action.controlId == "fossil_index") { fossilIndex_ = std::clamp(action.numericValue, 0.0, 100.0); res.accepted = true; }
        else if (action.controlId == "forest_index") { forestIndex_ = std::clamp(action.numericValue, 0.0, 100.0); res.accepted = true; }
        else if (action.controlId == "green_power_index") { greenPowerIndex_ = std::clamp(action.numericValue, 0.0, 100.0); res.accepted = true; }
        else if (action.controlId == "ccs_index") { ccsIndex_ = std::clamp(action.numericValue, 0.0, 100.0); res.accepted = true; }
        if (res.accepted) RecomputeCarbonCycle();
    }

    if (!res.accepted) {
        res.errorMessage = "Unsupported action controlId: " + action.controlId;
    }
    return res;
}

void GasPrepEngine::RecomputeO2Prep() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch02";
    snap.labId = "chem_ch02_o2_prep";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 1u; // Ch2 strictly hides chemical equations
    snap.macro.hardGatePredictionLocked = o2PrepPredLocked_;
    snap.macro.hardGateEvidenceMet = ((o2PrepObservedMask_ & 7) == 7);
    snap.macro.isChemicalChange = true;

    const auto stoich = ReactionMatcher::Instance().SolveLimitingReactant("rxn_h2o2_decomp", {{"H2O2", h2o2MassG_}});
    const double totalO2Ml = stoich.gasVolumeMlAt25C; // Strictly identical with or without MnO2!
    const double totalO2G = stoich.producedMassG.count("O2") ? stoich.producedMassG.at("O2") : 0.0;

    if (o2SubMode_ == "h2o2_catalyst") {
        snap.symbolic.wordExpression = "过氧化氢 —二氧化锰→ 水 + 氧气";
        snap.macro.reagentDesc = hasMnO2_ ? "过氧化氢 + 二氧化锰(催化剂)" : "过氧化氢(无催化剂)";
        snap.macro.gasCollectedMl = totalO2Ml;
        snap.macro.balanceMassG = totalO2G;
        snap.macro.expectedMassG = totalO2G;
        const double kRate = hasMnO2_ ? 0.25 : 0.04;
        snap.sensorTrace.clear();
        for (int t = 0; t <= 60; t += 10) {
            const double v = totalO2Ml * (1.0 - std::exp(-kRate * static_cast<double>(t)));
            snap.sensorTrace.push_back({static_cast<double>(t), v, (t == 60 ? "plateau" : "")});
        }
        snap.macro.phenomenaText = hasMnO2_
            ? "加入二氧化锰后反应速率大幅加快，但最终收集到的氧气总体积与不加催化剂完全相等"
            : "不加二氧化锰常温分解很慢，但延长反应时间后最终氧气总体积相同";
        snap.macro.extraMetrics = {
            {"o2_final_ml", totalO2Ml},
            {"o2_final_g", totalO2G},
            {"mno2_mass_before_g", hasMnO2_ ? 0.5 : 0.0},
            {"mno2_mass_after_g", hasMnO2_ ? 0.5 : 0.0}
        };
    } else {
        snap.symbolic.wordExpression = "高锰酸钾 —加热→ 锰酸钾 + 二氧化锰 + 氧气";
        snap.macro.reagentDesc = "高锰酸钾(固固加热排水法)";
        snap.macro.temperatureC = (shutdownOrder_ == "extinguish_first") ? 95.0 : 280.0;
        if (shutdownOrder_ == "extinguish_first") {
            snap.macro.pressureKpa = 84.5;
            snap.macro.faultState = "suckback";
            snap.macro.phenomenaText = "警报！先熄灭酒精灯后试管冷却、管内气压骤降至 84.5 kPa（小于外界大气压），水槽冷水倒吸进滚烫试管！";
        } else if (!hasCottonPlug_) {
            snap.macro.pressureKpa = 103.0;
            snap.macro.faultState = "no_cotton";
            snap.macro.phenomenaText = "警报！试管口未塞棉花，加热时高锰酸钾粉末随气流进入导管并将水槽水染成紫红色";
        } else if (earlyCollect_) {
            snap.macro.pressureKpa = 103.0;
            snap.macro.o2Pct = 62.0;
            snap.macro.faultState = "unsafe_op";
            snap.macro.phenomenaText = "过早收集首批气泡（混有试管内原有空气），导致集气瓶内氧气纯度偏低";
        } else {
            snap.macro.pressureKpa = 103.0;
            snap.macro.o2Pct = 98.5;
            snap.macro.faultState = "none";
            snap.macro.phenomenaText = "试管口略向下倾斜并塞棉花，待气泡连续均匀冒出再收集，结束先撤导管后熄灯，安全无倒吸";
        }
        snap.sensorTrace = {
            {0.0, 101.3, "start"},
            {15.0, 104.2, "heating"},
            {30.0, snap.macro.pressureKpa, shutdownOrder_ == "extinguish_first" ? "suckback_drop" : "safe_shutdown"}
        };
    }

    snap.visualChecks = {
        {"catalyst_rate_vs_yield", (o2PrepObservedMask_ & 3) == 3, lastTs_},
        {"o2_suckback_pressure_alert", (o2PrepObservedMask_ & 4) != 0, lastTs_}
    };
    cached_ = std::move(snap);
}

void GasPrepEngine::RecomputeCo2Prop() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch05";
    snap.labId = "chem_ch05_co2_prop";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    snap.micro.microLensUnlocked = true;
    snap.micro.microMode = "reaction_rearrange";
    snap.symbolic.wordExpression = "二氧化碳 + 水 → 碳酸；二氧化碳 + 氢氧化钙 → 碳酸钙 + 水";
    snap.symbolic.balancedEquation = "CO2 + H2O == H2CO3";

    std::string flowerResult;
    if (flowerCase_ == 1) { flowerResult = "第1朵(干石蕊+稀醋酸)：变红（酸能使石蕊变红）"; snap.macro.ph = 3.5; }
    else if (flowerCase_ == 2) { flowerResult = "第2朵(干石蕊+纯水)：保持紫色（水不能使石蕊变红）"; snap.macro.ph = 7.0; }
    else if (flowerCase_ == 3) { flowerResult = "第3朵(干石蕊+干燥CO2)：保持紫色（CO2本身不能使石蕊变红！）"; snap.macro.ph = 7.0; }
    else if (flowerCase_ == 4) { flowerResult = "第4朵(湿石蕊+CO2)：变为红色（CO2与水生成碳酸使石蕊变红）"; snap.macro.ph = 5.6; snap.macro.isChemicalChange = true; }
    else { flowerResult = "第4朵吹风加热后：碳酸分解，纸花恢复紫色"; snap.macro.ph = 7.0; snap.symbolic.balancedEquation = "H2CO3 ==(加热)== H2O + CO2↑"; }

    if (bottleShaken_) {
        snap.macro.pressureKpa = 88.0;
        flowerResult += "；软塑料瓶因 CO2 溶于水且气压降至 88 kPa 被大气压压瘪";
    }
    if (candlePoured_) {
        flowerResult += "；阶梯蜡烛自下而上依次熄灭（CO2密度大于空气且不燃烧不支持燃烧）";
    }
    if (limewaterBubbled_) {
        snap.symbolic.balancedEquation = "CO2 + Ca(OH)2 == CaCO3↓ + H2O";
        flowerResult += "；澄清石灰水变浑浊";
    }
    snap.macro.phenomenaText = flowerResult;
    snap.visualChecks = {
        {"co2_litmus_four_flowers", (flowerObservedMask_ & 0b01100) == 0b01100, lastTs_}
    };
    cached_ = std::move(snap);
}

void GasPrepEngine::RecomputeCo2Prep() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch05";
    snap.labId = "chem_ch05_co2_prep";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    snap.micro.microLensUnlocked = true;
    snap.macro.hardGatePredictionLocked = co2PrepPredLocked_;
    snap.macro.hardGateEvidenceMet = ((co2PrepObservedMask_ & 7) == 7);
    snap.macro.isChemicalChange = true;
    snap.symbolic.wordExpression = "碳酸钙 + 盐酸 → 氯化钙 + 水 + 二氧化碳";
    snap.symbolic.balancedEquation = "CaCO3 + 2HCl == CaCl2 + H2O + CO2↑";

    double rateScore = 1.0;
    std::string fault = "none";
    std::string desc;

    if (acidType_ == "dilute_h2so4") {
        fault = "passivated";
        rateScore = 0.08;
        snap.symbolic.balancedEquation = "CaCO3 + H2SO4 == CaSO4 + H2O + CO2↑";
        desc = "警报！大理石与稀硫酸生成的硫酸钙微溶于水，迅速包裹固体表面导致反应钝化停止";
        snap.sensorTrace = {{0.0, 0.0, "start"}, {5.0, 35.0, "initial_bubbles"}, {15.0, 42.0, "passivated_stop"}, {30.0, 42.0, "flat"}};
    } else if (solidType_ == "na2co3_powder") {
        fault = "overheated";
        rateScore = 3.5;
        snap.symbolic.balancedEquation = "Na2CO3 + 2HCl == 2NaCl + H2O + CO2↑";
        desc = "碳酸钠粉末与稀盐酸接触面积过大，反应过于剧烈难以平稳收集";
        snap.sensorTrace = {{0.0, 0.0, "start"}, {5.0, 380.0, "runaway_spike"}, {15.0, 410.0, "exhausted"}};
    } else if (generatorType_ == "unsealed_funnel") {
        fault = "unsealedFunnel";
        rateScore = 0.0;
        desc = "警报！长颈漏斗下端未伸入液面以下形成液封，生成的 CO2 直接从漏斗口逸散无法收集";
        snap.sensorTrace = {{0.0, 0.0, "start"}, {15.0, 5.0, "funnel_leak"}};
    } else if (generatorType_ == "kipp_plate" && !stopcockOpen_) {
        snap.macro.pressureKpa = 112.5;
        rateScore = 0.0;
        desc = "关闭止水夹后管内气压升至 112.5 kPa，稀盐酸被压回长颈漏斗与多孔隔板上的大理石分离，反应自动停止（随开随停）";
        snap.sensorTrace = {{0.0, 0.0, "start"}, {10.0, 120.0, "collecting"}, {20.0, 120.0, "solid_liquid_separated"}};
    } else if (splintPos_ == "inside") {
        fault = "splint_inside";
        desc = "验满操作错误！将燃着木条伸入集气瓶内部熄灭只能说明瓶内有 CO2，不能证明瓶口已收集满，应置于瓶口处";
        snap.sensorTrace = {{0.0, 0.0, "start"}, {15.0, 180.0, "steady"}, {30.0, 360.0, "steady"}};
    } else {
        desc = "大理石与稀盐酸持续平稳产气，向上排空气法收集，燃着木条放于集气瓶口熄灭即验满";
        snap.sensorTrace = {{0.0, 0.0, "start"}, {10.0, 120.0, "steady"}, {20.0, 240.0, "steady"}, {30.0, 360.0, "full"}};
    }

    snap.macro.faultState = fault;
    snap.macro.phenomenaText = desc;
    snap.macro.gasCollectedMl = snap.sensorTrace.empty() ? 0.0 : snap.sensorTrace.back().value;
    snap.macro.extraMetrics = {{"bubble_rate_factor", rateScore}};
    snap.visualChecks = {
        {"co2_reagent_passivation", (co2PrepObservedMask_ & 2) != 0, lastTs_},
        {"co2_apparatus_diagnose", (co2PrepObservedMask_ & 4) != 0, lastTs_}
    };
    cached_ = std::move(snap);
}

void GasPrepEngine::RecomputeCarbonCycle() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch05";
    snap.labId = "chem_bench_503";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    const double emission = fossilIndex_ * (1.0 - 0.55 * (greenPowerIndex_ / 100.0));
    const double sink = forestIndex_ * 0.55 + ccsIndex_ * 0.65;
    const double netFlux = emission - sink;
    snap.macro.co2Pct = std::clamp(0.04 + netFlux * 0.0005, 0.028, 0.12);
    snap.macro.phenomenaText = (netFlux <= 0.0)
        ? "已达成碳中和：碳吸收与碳捕集通量覆盖人为碳排放"
        : "当前净碳排放仍为正值，需进一步提高绿电替代、植树增汇与碳捕集比例";
    snap.macro.extraMetrics = {
        {"emission_index", emission},
        {"sink_index", sink},
        {"net_flux", netFlux}
    };
    cached_ = std::move(snap);
}

ChemistrySnapshot GasPrepEngine::Snapshot(const ChemMisconceptionEngine* misconceptions) const {
    ChemistrySnapshot out = cached_;
    if (misconceptions != nullptr) {
        out.activeMisconceptions = misconceptions->PrioritySortedBook();
    }
    return out;
}

} // namespace enjoyclass::chem
