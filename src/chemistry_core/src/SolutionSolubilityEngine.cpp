#include "enjoyclass/chem/SolutionSolubilityEngine.hpp"

#include <algorithm>
#include <cmath>

namespace enjoyclass::chem {

namespace {
constexpr double kPi = 3.14159265358979323846;

double LerpTable(double tempC, const double* temps, const double* vals, int n) noexcept {
    if (tempC <= temps[0]) return vals[0];
    if (tempC >= temps[n - 1]) return vals[n - 1];
    for (int i = 0; i < n - 1; ++i) {
        if (tempC >= temps[i] && tempC <= temps[i + 1]) {
            const double t = (tempC - temps[i]) / (temps[i + 1] - temps[i]);
            return vals[i] + t * (vals[i + 1] - vals[i]);
        }
    }
    return vals[n - 1];
}
} // namespace

double SolutionSolubilityEngine::SolubilityGPer100gWater(std::string_view solute, double tempC) noexcept {
    static constexpr double kT[6] = {0.0, 20.0, 40.0, 60.0, 80.0, 100.0};
    if (solute == "KNO3") {
        static constexpr double kS[6] = {13.3, 31.6, 63.9, 110.0, 169.0, 246.0};
        return LerpTable(tempC, kT, kS, 6);
    }
    if (solute == "NaCl") {
        static constexpr double kS[6] = {35.7, 36.0, 36.6, 37.3, 38.4, 39.8};
        return LerpTable(tempC, kT, kS, 6);
    }
    // Ca(OH)2: retrograde solubility (decreases as temperature rises!)
    static constexpr double kSCa[6] = {0.185, 0.165, 0.141, 0.116, 0.094, 0.077};
    return LerpTable(tempC, kT, kSCa, 6);
}

SolutionSolubilityEngine::SolutionSolubilityEngine() {
    Reset();
}

bool SolutionSolubilityEngine::SupportsLab(std::string_view labId) const noexcept {
    return labId == "chem_ch07_solution_mix" || labId == "chem_ch07_mass_fraction" ||
           labId == "chem_ch07_solubility_curve";
}

bool SolutionSolubilityEngine::SelectLab(std::string_view labId) {
    if (!SupportsLab(labId)) {
        return false;
    }
    activeLabId_ = std::string(labId);
    Reset();
    return true;
}

void SolutionSolubilityEngine::Reset() {
    mixSolute_ = "CuSO4";
    swappedPan_ = false;
    waterViewAngleDeg_ = 0.0;
    spilledAfterMix_ = false;
    prepChecked_ = false;

    curveSolute_ = "KNO3";
    tempC_ = 60.0;
    addedSoluteG_ = 60.0;
    evapOverheatedDry_ = false;
    solPredLocked_ = false;
    solObservedMask_ = 0;

    if (activeLabId_ == "chem_ch07_solution_mix") RecomputeSolutionMix();
    else if (activeLabId_ == "chem_ch07_mass_fraction") RecomputeMassFraction();
    else RecomputeSolubilityCurve();
}

ChemLabDispatchResult SolutionSolubilityEngine::DispatchAction(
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

    if (activeLabId_ == "chem_ch07_solution_mix") {
        if (action.controlId == "mix_solute") {
            mixSolute_ = action.stringValue;
            if (mixSolute_ == "CuSO4" && misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("solution_colored_uniform", lastTs_);
            }
            res.accepted = true;
        } else if (action.controlId == "predict_colorless_only") {
            triggerTag(ChemMisconceptionTag::M_CHEM_SOLUTION_COLORLESS, ChemTriggerSource::BlindPrediction);
            res.accepted = true;
        }
        if (res.accepted) RecomputeSolutionMix();
    } else if (activeLabId_ == "chem_ch07_mass_fraction") {
        if (action.controlId == "swapped_pan") {
            swappedPan_ = (action.numericValue != 0.0);
            prepChecked_ = true;
            res.accepted = true;
        } else if (action.controlId == "water_view_angle_deg") {
            waterViewAngleDeg_ = std::clamp(action.numericValue, -30.0, 30.0);
            prepChecked_ = true;
            res.accepted = true;
        } else if (action.controlId == "spilled_after_mix") {
            spilledAfterMix_ = (action.numericValue != 0.0);
            prepChecked_ = true;
            res.accepted = true;
        } else if (action.controlId == "predict_spill_lowers_w") {
            triggerTag(ChemMisconceptionTag::M_CHEM_PREP_SOL_ERR, ChemTriggerSource::BlindPrediction);
            res.accepted = true;
        }
        if (res.accepted) {
            if (prepChecked_ && misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("nacl_prep_error_chain", lastTs_);
            }
            RecomputeMassFraction();
        }
    } else if (activeLabId_ == "chem_ch07_solubility_curve") {
        if (action.controlId == "lock_prediction") {
            solPredLocked_ = true;
            if (action.stringValue == "caoh2_cool_crystals") {
                triggerTag(ChemMisconceptionTag::M_CHEM_SOLUBILITY_UNITS, ChemTriggerSource::BlindPrediction);
            } else if (action.stringValue == "sat_always_conc") {
                triggerTag(ChemMisconceptionTag::M_CHEM_SATURATED_CONC, ChemTriggerSource::BlindPrediction);
            }
            res.accepted = true;
        } else if (action.controlId == "curve_solute") {
            if (action.stringValue == "KNO3" || action.stringValue == "NaCl" || action.stringValue == "Ca(OH)2") {
                curveSolute_ = action.stringValue;
                if (curveSolute_ == "Ca(OH)2") {
                    solObservedMask_ |= 4;
                    if (misconceptions != nullptr) {
                        misconceptions->RecordVisualCheck("saturated_vs_concentrated", lastTs_);
                    }
                }
                res.accepted = true;
            }
        } else if (action.controlId == "temp_c") {
            tempC_ = std::clamp(action.numericValue, 0.0, 100.0);
            if (tempC_ >= 50.0) solObservedMask_ |= 1;
            if (tempC_ <= 25.0) solObservedMask_ |= 2;
            if ((solObservedMask_ & 3) == 3 && misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("solubility_curve_crystallize", lastTs_);
            }
            res.accepted = true;
        } else if (action.controlId == "added_solute_g") {
            addedSoluteG_ = std::clamp(action.numericValue, 0.1, 200.0);
            res.accepted = true;
        } else if (action.controlId == "evap_dry_stop") {
            evapOverheatedDry_ = (action.numericValue != 0.0);
            if (evapOverheatedDry_) {
                triggerTag(ChemMisconceptionTag::M_CHEM_EVAP_DRY_STOP, ChemTriggerSource::SimulationActionLog);
            }
            if (misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("evap_residual_heat_stop", lastTs_);
            }
            res.accepted = true;
        }
        if (res.accepted) RecomputeSolubilityCurve();
    }

    if (!res.accepted) {
        res.errorMessage = "Unsupported action controlId: " + action.controlId;
    }
    return res;
}

void SolutionSolubilityEngine::RecomputeSolutionMix() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch07";
    snap.labId = "chem_ch07_solution_mix";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    snap.micro.microLensUnlocked = true;

    if (mixSolute_ == "CuSO4") {
        snap.macro.temperatureC = 25.0;
        snap.macro.phenomenaText = "硫酸铜溶液呈蓝色、均一、稳定、透明——溶液不一定无色！";
    } else if (mixSolute_ == "NH4NO3") {
        snap.macro.temperatureC = 14.5;
        snap.macro.phenomenaText = "硝酸铵溶于水强烈吸热，水温由 25 ℃ 降至 14.5 ℃";
    } else if (mixSolute_ == "NaOH") {
        snap.macro.temperatureC = 43.0;
        snap.macro.phenomenaText = "氢氧化钠固体溶于水强烈放热，水温由 25 ℃ 升至 43.0 ℃";
    } else if (mixSolute_ == "mud") {
        snap.macro.temperatureC = 25.0;
        snap.macro.phenomenaText = "泥水静置分层沉淀，属于悬浊液（不均一、不稳定，不是溶液）";
    } else {
        snap.macro.temperatureC = 25.0;
        snap.macro.phenomenaText = "油加水为乳浊液，加入洗涤剂乳化后油滴分散成细小液滴更易冲洗";
    }
    cached_ = std::move(snap);
}

void SolutionSolubilityEngine::RecomputeMassFraction() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch07";
    snap.labId = "chem_ch07_mass_fraction";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;

    // Target: 50 g of 6.0% NaCl -> 3.0 g NaCl + 47.0 mL H2O (using 2 g weight + 1 g rider)
    // Swapped pan -> m_real = 2.0 - 1.0 = 1.0 g (smaller!)
    const double realNaclG = swappedPan_ ? 1.0 : 3.0;
    // Cylinder parallax in measure mode: look down (>0) -> less water -> higher w!
    const double deltaMl = 6.5 * std::tan(waterViewAngleDeg_ * kPi / 180.0);
    const double realWaterG = std::clamp(47.0 - deltaMl, 35.0, 60.0);
    const double massFracPct = (realNaclG / (realNaclG + realWaterG)) * 100.0;

    snap.macro.balanceMassG = realNaclG;
    snap.macro.liquidVolumeMl = realWaterG;
    snap.macro.expectedMassG = 6.0; // target 6.0%
    snap.macro.faultState = (swappedPan_ || std::fabs(waterViewAngleDeg_) >= 5.0) ? "unsafe_op" : "none";
    snap.macro.phenomenaText = spilledAfterMix_
        ? "配好后装瓶洒出少量溶液：溶液具有均一性，剩余溶液的溶质质量分数严格不变（仍为 " + std::to_string(massFracPct).substr(0, 4) + "%）"
        : "实际溶质=" + std::to_string(realNaclG).substr(0, 3) + " g，实际水=" + std::to_string(realWaterG).substr(0, 4) + " g";
    snap.macro.extraMetrics = {
        {"real_nacl_g", realNaclG},
        {"real_water_g", realWaterG},
        {"mass_fraction_pct", massFracPct},
        {"target_pct", 6.0}
    };
    snap.visualChecks = {{"nacl_prep_error_chain", prepChecked_, lastTs_}};
    cached_ = std::move(snap);
}

void SolutionSolubilityEngine::RecomputeSolubilityCurve() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch07";
    snap.labId = "chem_ch07_solubility_curve";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    snap.micro.microLensUnlocked = true;
    snap.macro.hardGatePredictionLocked = solPredLocked_;
    snap.macro.hardGateEvidenceMet = ((solObservedMask_ & 3) == 3);
    snap.macro.temperatureC = tempC_;
    snap.macro.reagentDesc = curveSolute_;

    const double S = SolubilityGPer100gWater(curveSolute_, tempC_);
    const double dissolvedG = std::min(addedSoluteG_, S);
    const double crystalG = std::max(0.0, addedSoluteG_ - S);
    const bool saturated = (addedSoluteG_ >= S - 1e-6);
    const double satW = (S / (100.0 + S)) * 100.0;
    const double curW = (dissolvedG / (100.0 + dissolvedG)) * 100.0;

    snap.macro.faultState = evapOverheatedDry_ ? "overheated" : "none";
    snap.macro.phenomenaText = evapOverheatedDry_
        ? "警报！粗盐蒸发结晶加热至完全蒸干导致食盐爆溅！应在蒸发皿中出现较多固体时停止加热，利用余热蒸干"
        : (curveSolute_ == "Ca(OH)2"
            ? "Ca(OH)2 溶解度随温度升高反而减小，且 20 ℃ 饱和时仅 0.165 g/100g水（饱和稀溶液反证！）"
            : (saturated
                ? "当前为饱和溶液，析出晶体 " + std::to_string(crystalG).substr(0, 4) + " g，质量分数 w = S/(100+S)"
                : "当前为不饱和溶液，尚可继续溶解 " + std::to_string(S - addedSoluteG_).substr(0, 4) + " g"));

    snap.sensorTrace.clear();
    for (int t = 0; t <= 100; t += 20) {
        snap.sensorTrace.push_back({static_cast<double>(t), SolubilityGPer100gWater(curveSolute_, static_cast<double>(t)), ""});
    }
    snap.macro.extraMetrics = {
        {"solubility_s", S},
        {"dissolved_g", dissolvedG},
        {"crystal_g", crystalG},
        {"saturated_w_pct", satW},
        {"current_w_pct", curW},
        {"is_saturated", saturated ? 1.0 : 0.0}
    };
    snap.visualChecks = {
        {"solubility_curve_crystallize", snap.macro.hardGateEvidenceMet, lastTs_},
        {"saturated_vs_concentrated", curveSolute_ == "Ca(OH)2", lastTs_}
    };
    cached_ = std::move(snap);
}

ChemistrySnapshot SolutionSolubilityEngine::Snapshot(const ChemMisconceptionEngine* misconceptions) const {
    ChemistrySnapshot out = cached_;
    if (misconceptions != nullptr) {
        out.activeMisconceptions = misconceptions->PrioritySortedBook();
    }
    return out;
}

} // namespace enjoyclass::chem
