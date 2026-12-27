#include "enjoyclass/chem/AirWaterEngine.hpp"

#include <algorithm>
#include <cmath>

namespace enjoyclass::chem {

AirWaterEngine::AirWaterEngine() {
    Reset();
}

bool AirWaterEngine::SupportsLab(std::string_view labId) const noexcept {
    return labId == "chem_ch02_air_o2" || labId == "chem_ch02_o2_burn" || labId == "chem_ch02_water_elec";
}

bool AirWaterEngine::SelectLab(std::string_view labId) {
    if (!SupportsLab(labId)) {
        return false;
    }
    activeLabId_ = std::string(labId);
    Reset();
    return true;
}

void AirWaterEngine::Reset() {
    airReagent_ = "red_phosphorus";
    doseLevel_ = 1.0;
    leakRate_ = 0.0;
    coolPct_ = 100.0;
    ignited_ = false;
    clampOpened_ = false;
    airPredLocked_ = false;
    airCasesObservedMask_ = 0;

    burnSample_ = "red_phosphorus";
    pureO2_ = true;
    bottleWaterCushion_ = true;
    checkedSmokeMist_ = false;
    checkedO2Role_ = false;

    elecPowerOn_ = false;
    elecSec_ = 0.0;
    splintTested_ = false;
    elecPredLocked_ = false;
    filterViolation_ = false;

    if (activeLabId_ == "chem_ch02_air_o2") RecomputeAirO2();
    else if (activeLabId_ == "chem_ch02_o2_burn") RecomputeBurn();
    else RecomputeWaterElec();
}

ChemLabDispatchResult AirWaterEngine::DispatchAction(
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

    if (activeLabId_ == "chem_ch02_air_o2") {
        if (action.controlId == "lock_prediction") {
            airPredLocked_ = true;
            if (action.stringValue == "charcoal_works" || action.stringValue == "mass_pct_21") {
                if (action.stringValue == "mass_pct_21") {
                    triggerTag(ChemMisconceptionTag::M_CHEM_AIR_MASS_VOL, ChemTriggerSource::BlindPrediction);
                } else {
                    triggerTag(ChemMisconceptionTag::M_CHEM_AIR_O2_ERR, ChemTriggerSource::BlindPrediction);
                }
            }
            res.accepted = true;
        } else if (action.controlId == "reagent_type") {
            if (action.stringValue == "red_phosphorus" || action.stringValue == "charcoal") {
                airReagent_ = action.stringValue;
                if (airReagent_ == "charcoal") {
                    triggerTag(ChemMisconceptionTag::M_CHEM_AIR_O2_ERR, ChemTriggerSource::SimulationActionLog);
                }
                res.accepted = true;
            }
        } else if (action.controlId == "dose_level") {
            doseLevel_ = std::clamp(action.numericValue, 0.2, 2.0);
            res.accepted = true;
        } else if (action.controlId == "leak_rate") {
            leakRate_ = std::clamp(action.numericValue, 0.0, 0.8);
            res.accepted = true;
        } else if (action.controlId == "cool_pct") {
            coolPct_ = std::clamp(action.numericValue, 0.0, 100.0);
            res.accepted = true;
        } else if (action.controlId == "ignite") {
            ignited_ = true;
            res.accepted = true;
        } else if (action.controlId == "open_clamp") {
            clampOpened_ = (action.numericValue != 0.0 || action.stringValue == "true" || action.eventType == "click");
            if (ignited_ && clampOpened_) {
                const bool isStandard = (airReagent_ == "red_phosphorus" && doseLevel_ >= 1.0 &&
                                         leakRate_ <= 0.01 && coolPct_ >= 99.0);
                airCasesObservedMask_ |= (isStandard ? 1 : 2);
                if (misconceptions != nullptr) {
                    misconceptions->RecordVisualCheck("air_o2_pressure_curve", lastTs_);
                }
            }
            res.accepted = true;
        } else if (action.controlId == "compare_vol_mass") {
            if (misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("air_vol_vs_mass_bar", lastTs_);
            }
            res.accepted = true;
        }
        if (res.accepted) RecomputeAirO2();
    } else if (activeLabId_ == "chem_ch02_o2_burn") {
        if (action.controlId == "burn_sample") {
            if (action.stringValue == "red_phosphorus" || action.stringValue == "carbon" ||
                action.stringValue == "sulfur" || action.stringValue == "iron") {
                burnSample_ = action.stringValue;
                res.accepted = true;
            }
        } else if (action.controlId == "o2_conc") {
            pureO2_ = (action.numericValue >= 50.0 || action.stringValue == "pure");
            res.accepted = true;
        } else if (action.controlId == "water_cushion") {
            bottleWaterCushion_ = (action.numericValue != 0.0);
            res.accepted = true;
        } else if (action.controlId == "inspect_smoke_mist") {
            checkedSmokeMist_ = true;
            if (misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("burn_smoke_vs_mist_check", lastTs_);
            }
            res.accepted = true;
        } else if (action.controlId == "test_o2_flammability") {
            checkedO2Role_ = true;
            if (action.stringValue == "predict_o2_burns") {
                triggerTag(ChemMisconceptionTag::M_CHEM_O2_FUEL, ChemTriggerSource::BlindPrediction);
            }
            if (misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("o2_support_not_burn", lastTs_);
            }
            res.accepted = true;
        } else if (action.controlId == "submit_phenomenon") {
            const bool namesProduct =
                action.stringValue.find("四氧化三铁") != std::string::npos ||
                action.stringValue.find("五氧化二磷") != std::string::npos ||
                action.stringValue.find("二氧化硫") != std::string::npos ||
                action.stringValue.find("二氧化碳") != std::string::npos ||
                action.stringValue.find("氧化镁") != std::string::npos;
            if (namesProduct || action.stringValue.find("白雾") != std::string::npos) {
                triggerTag(ChemMisconceptionTag::M_CHEM_SMOKE_MIST_CONCL, ChemTriggerSource::DialogueClassifier);
            }
            res.accepted = true;
        }
        if (res.accepted) RecomputeBurn();
    } else if (activeLabId_ == "chem_ch02_water_elec") {
        if (action.controlId == "lock_prediction") {
            elecPredLocked_ = true;
            if (action.stringValue == "contains_h2_o2") {
                triggerTag(ChemMisconceptionTag::M_CHEM_WATER_CONTAINS_GAS, ChemTriggerSource::BlindPrediction);
            }
            res.accepted = true;
        } else if (action.controlId == "elec_power") {
            elecPowerOn_ = (action.numericValue != 0.0);
            if (elecPowerOn_ && elecSec_ < 10.0) {
                elecSec_ = 30.0;
            }
            res.accepted = true;
        } else if (action.controlId == "elec_sec") {
            elecSec_ = std::clamp(action.numericValue, 0.0, 60.0);
            elecPowerOn_ = elecSec_ > 0.0;
            res.accepted = true;
        } else if (action.controlId == "splint_test") {
            splintTested_ = true;
            if (elecSec_ > 0.0 && misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("water_elec_elem_vs_mix", lastTs_);
            }
            res.accepted = true;
        } else if (action.controlId == "filter_level_above_paper") {
            filterViolation_ = (action.numericValue != 0.0);
            res.accepted = true;
        }
        if (res.accepted) RecomputeWaterElec();
    }

    if (!res.accepted) {
        res.errorMessage = "Unsupported action controlId: " + action.controlId;
    }
    return res;
}

void AirWaterEngine::RecomputeAirO2() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch02";
    snap.labId = "chem_ch02_air_o2";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 1u;
    snap.micro.microLensUnlocked = false;
    snap.micro.microMode = "locked";

    constexpr double kP0 = 101.3;
    snap.macro.hardGatePredictionLocked = airPredLocked_;
    snap.macro.hardGateEvidenceMet = (airCasesObservedMask_ == 3);
    snap.macro.reagentDesc = (airReagent_ == "red_phosphorus") ? "红磷" : "木炭";
    snap.symbolic.wordExpression = (airReagent_ == "red_phosphorus")
        ? "红磷 + 氧气 —点燃→ 五氧化二磷"
        : "木炭 + 氧气 —点燃→ 二氧化碳";

    double consumedO2Frac = 0.0;
    double finalPressure = kP0;
    double riseRatio = 0.0;
    std::string fault = "none";

    if (!ignited_) {
        snap.macro.pressureKpa = kP0;
        snap.macro.temperatureC = 25.0;
        snap.macro.o2Pct = 21.0;
        snap.macro.phenomenaText = "装置已装配，等待点燃试剂进行密闭测氧";
        snap.sensorTrace = {{0.0, kP0, "init"}};
    } else {
        const double o2ConsumedPct = 21.0 * std::min(1.0, doseLevel_);
        consumedO2Frac = o2ConsumedPct / 100.0;
        const double peakP = kP0 * 1.24;
        const double tempFinal = 25.0 + (100.0 - coolPct_) * 0.65;
        snap.macro.temperatureC = tempFinal;

        if (airReagent_ == "charcoal") {
            // C + O2 -> CO2 (1:1 gas volume replacement, negligible pressure drop at 25C)
            fault = "gas_product";
            finalPressure = kP0 * (1.0 - 0.012) * ((273.15 + tempFinal) / 298.15);
            riseRatio = std::max(0.0, (kP0 - finalPressure) / kP0);
            snap.macro.o2Pct = std::max(0.0, 21.0 - o2ConsumedPct);
            snap.macro.co2Pct = o2ConsumedPct;
            snap.macro.phenomenaText = "木炭燃烧消耗氧气但生成等体积二氧化碳气体，密闭压强几乎未降";
        } else {
            double pressureAfterCool = kP0 * (1.0 - consumedO2Frac);
            if (coolPct_ < 95.0) {
                pressureAfterCool *= (273.15 + tempFinal) / 298.15;
            }
            if (leakRate_ > 0.01) {
                fault = "leak";
                pressureAfterCool += (kP0 - pressureAfterCool) * leakRate_;
            } else if (coolPct_ < 95.0) {
                fault = "uncooled";
            } else if (doseLevel_ < 0.99) {
                fault = "insufficient_dose";
            }
            finalPressure = std::min(kP0, pressureAfterCool);
            riseRatio = clampOpened_ ? std::max(0.0, (kP0 - finalPressure) / kP0) : 0.0;
            snap.macro.o2Pct = std::max(0.0, 21.0 - o2ConsumedPct);
            snap.macro.phenomenaText = clampOpened_
                ? "产生大量白烟，冷却打开止水夹后大气压将水压入集气瓶"
                : "红磷燃烧产生大量白烟，压强先升后降，等待打开止水夹";
        }

        snap.macro.pressureKpa = clampOpened_ ? kP0 : finalPressure;
        snap.macro.waterRiseRatio = riseRatio;
        snap.macro.faultState = fault;
        snap.macro.isChemicalChange = true;
        snap.sensorTrace = {
            {0.0, kP0, "init"},
            {5.0, peakP, "ignite_peak"},
            {20.0, finalPressure, "cool_done"},
            {25.0, clampOpened_ ? kP0 : finalPressure, clampOpened_ ? "open_clamp" : "clamp_closed"}
        };
    }

    snap.macro.extraMetrics = {
        {"water_rise_pct", riseRatio * 100.0},
        {"air_o2_vol_pct", 21.0},
        {"air_o2_mass_pct", 23.2},
        {"pre_clamp_kpa", finalPressure}
    };
    snap.visualChecks = {
        {"air_o2_pressure_curve", airCasesObservedMask_ != 0, lastTs_}
    };
    cached_ = std::move(snap);
}

void AirWaterEngine::RecomputeBurn() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch02";
    snap.labId = "chem_ch02_o2_burn";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 1u;
    snap.macro.o2Pct = pureO2_ ? 100.0 : 21.0;
    snap.macro.isChemicalChange = true;
    snap.macro.reagentDesc = burnSample_;

    if (burnSample_ == "red_phosphorus") {
        snap.symbolic.wordExpression = "红磷 + 氧气 —点燃→ 五氧化二磷";
        snap.macro.phenomenaText = pureO2_
            ? "剧烈燃烧，发出白光，放出热量，产生大量白烟（固体小颗粒）"
            : "发黄光，放出热量，产生大量白烟（注意不是白雾）";
    } else if (burnSample_ == "carbon") {
        snap.symbolic.wordExpression = "碳 + 氧气 —点燃→ 二氧化碳";
        snap.macro.phenomenaText = pureO2_
            ? "剧烈燃烧，发出白光，放出热量，生成能使澄清石灰水变浑浊的气体"
            : "持续红热，放出热量";
    } else if (burnSample_ == "sulfur") {
        snap.symbolic.wordExpression = "硫 + 氧气 —点燃→ 二氧化硫";
        snap.macro.phenomenaText = pureO2_
            ? "发出明亮的蓝紫色火焰，放出热量，产生有刺激性气味的气体"
            : "发出微弱的淡蓝色火焰，放出热量，产生有刺激性气味的气体";
    } else {
        snap.symbolic.wordExpression = "铁 + 氧气 —点燃→ 四氧化三铁";
        if (!pureO2_) {
            snap.macro.phenomenaText = "铁丝在空气中只能红热，不能燃烧";
        } else {
            snap.macro.phenomenaText = "剧烈燃烧，火星四射，放出热量，生成黑色固体";
            if (!bottleWaterCushion_) {
                snap.macro.faultState = "overheated";
                snap.macro.phenomenaText += "（警告：瓶底未留水或细沙，高温熔融物溅落易炸裂集气瓶）";
            }
        }
    }

    snap.visualChecks = {
        {"burn_smoke_vs_mist_check", checkedSmokeMist_, lastTs_},
        {"o2_support_not_burn", checkedO2Role_, lastTs_}
    };
    cached_ = std::move(snap);
}

void AirWaterEngine::RecomputeWaterElec() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch02";
    snap.labId = "chem_ch02_water_elec";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 1u;
    snap.symbolic.wordExpression = "水 —通电→ 氢气 + 氧气";
    snap.macro.hardGatePredictionLocked = elecPredLocked_;

    // Exact 2:1 cathode (H2) to anode (O2) volume ratio
    const double o2Ml = elecPowerOn_ ? (elecSec_ * 0.25) : 0.0;
    const double h2Ml = o2Ml * 2.0;
    snap.macro.gasCollectedMl = h2Ml + o2Ml;
    snap.macro.isChemicalChange = elecSec_ > 0.0;
    snap.macro.hardGateEvidenceMet = (elecSec_ >= 10.0 && splintTested_);
    snap.macro.faultState = filterViolation_ ? "unsafe_op" : "none";
    snap.macro.phenomenaText = filterViolation_
        ? "过滤液面高于滤纸边缘，部分浑浊液体未过滤直接流下，滤液仍浑浊"
        : (elecSec_ > 0.0
            ? "通电后两极冒出无色气泡，负极气体体积是正极的 2 倍（阴极燃着木条淡蓝焰，阳极带火星木条复燃）"
            : "接通直流电源并观察正负两极气体体积比");
    snap.macro.extraMetrics = {
        {"h2_cathode_ml", h2Ml},
        {"o2_anode_ml", o2Ml},
        {"volume_ratio_h2_o2", o2Ml > 0.0 ? (h2Ml / o2Ml) : 0.0}
    };
    snap.visualChecks = {
        {"water_elec_elem_vs_mix", snap.macro.hardGateEvidenceMet, lastTs_}
    };
    cached_ = std::move(snap);
}

ChemistrySnapshot AirWaterEngine::Snapshot(const ChemMisconceptionEngine* misconceptions) const {
    ChemistrySnapshot out = cached_;
    if (misconceptions != nullptr) {
        out.activeMisconceptions = misconceptions->PrioritySortedBook();
    }
    return out;
}

} // namespace enjoyclass::chem
