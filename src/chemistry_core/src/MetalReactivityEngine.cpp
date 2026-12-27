#include "enjoyclass/chem/MetalReactivityEngine.hpp"

#include <algorithm>
#include <cmath>

namespace enjoyclass::chem {

MetalReactivityEngine::MetalReactivityEngine() {
    Reset();
}

bool MetalReactivityEngine::SupportsLab(std::string_view labId) const noexcept {
    return labId == "chem_ch06_iron_smelt" || labId == "chem_ch06_metal_priority" ||
           labId == "chem_ch06_rust_protect";
}

bool MetalReactivityEngine::SelectLab(std::string_view labId) {
    if (!SupportsLab(labId)) {
        return false;
    }
    activeLabId_ = std::string(labId);
    Reset();
    return true;
}

void MetalReactivityEngine::Reset() {
    alloyMode_ = true;
    coPurgedFirst_ = true;
    tailGasBurned_ = true;

    feAddedMol_ = 0.05;
    testedFeHcl_ = false;
    priorityPredLocked_ = false;
    priorityObservedMask_ = 0;

    rustTubeCase_ = 2;
    rustObservedMask_ = 0;

    if (activeLabId_ == "chem_ch06_iron_smelt") RecomputeIronSmelt();
    else if (activeLabId_ == "chem_ch06_metal_priority") RecomputeMetalPriority();
    else RecomputeRustProtect();
}

ChemLabDispatchResult MetalReactivityEngine::DispatchAction(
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

    if (activeLabId_ == "chem_ch06_iron_smelt") {
        if (action.controlId == "alloy_mode") {
            alloyMode_ = (action.numericValue != 0.0);
            if (misconceptions != nullptr) misconceptions->RecordVisualCheck("alloy_lattice_compare", lastTs_);
            res.accepted = true;
        } else if (action.controlId == "predict_pure_harder") {
            triggerTag(ChemMisconceptionTag::M_CHEM_ALLOY_PURE_HARD, ChemTriggerSource::BlindPrediction);
            res.accepted = true;
        } else if (action.controlId == "co_purged_first") {
            coPurgedFirst_ = (action.numericValue != 0.0);
            res.accepted = true;
        } else if (action.controlId == "tail_gas_burned") {
            tailGasBurned_ = (action.numericValue != 0.0);
            res.accepted = true;
        }
        if (res.accepted) RecomputeIronSmelt();
    } else if (activeLabId_ == "chem_ch06_metal_priority") {
        if (action.controlId == "lock_prediction") {
            priorityPredLocked_ = true;
            if (action.stringValue == "cu_first") {
                triggerTag(ChemMisconceptionTag::M_CHEM_METAL_PRIORITY, ChemTriggerSource::BlindPrediction);
            } else if (action.stringValue == "fe_hcl_fecl3") {
                triggerTag(ChemMisconceptionTag::M_CHEM_FE_HCL_FECL3, ChemTriggerSource::BlindPrediction);
            }
            res.accepted = true;
        } else if (action.controlId == "fe_added_mol") {
            feAddedMol_ = std::clamp(action.numericValue, 0.0, 0.40);
            if (feAddedMol_ > 0.0 && feAddedMol_ <= 0.10) priorityObservedMask_ |= 1;
            else if (feAddedMol_ > 0.10 && feAddedMol_ <= 0.30) priorityObservedMask_ |= 2;
            else if (feAddedMol_ > 0.30) priorityObservedMask_ |= 4;
            if ((priorityObservedMask_ & 3) == 3 && misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("metal_priority_filter_sim", lastTs_);
            }
            res.accepted = true;
        } else if (action.controlId == "test_fe_hcl") {
            testedFeHcl_ = true;
            if (misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("fe_displacement_fe2_green", lastTs_);
            }
            res.accepted = true;
        }
        if (res.accepted) RecomputeMetalPriority();
    } else if (activeLabId_ == "chem_ch06_rust_protect") {
        if (action.controlId == "rust_tube_case") {
            const int c = static_cast<int>(action.numericValue);
            if (c >= 0 && c <= 2) {
                rustTubeCase_ = c;
                rustObservedMask_ |= (1 << c);
                if (rustObservedMask_ == 7 && misconceptions != nullptr) {
                    misconceptions->RecordVisualCheck("iron_rust_three_tubes", lastTs_);
                }
                res.accepted = true;
            }
        } else if (action.controlId == "predict_water_only") {
            triggerTag(ChemMisconceptionTag::M_CHEM_RUST_WATER_ONLY, ChemTriggerSource::BlindPrediction);
            res.accepted = true;
        }
        if (res.accepted) RecomputeRustProtect();
    }

    if (!res.accepted) {
        res.errorMessage = "Unsupported action controlId: " + action.controlId;
    }
    return res;
}

void MetalReactivityEngine::RecomputeIronSmelt() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch06";
    snap.labId = "chem_ch06_iron_smelt";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    snap.micro.microLensUnlocked = true;
    snap.symbolic.wordExpression = "氧化铁 + 一氧化碳 —高温→ 铁 + 二氧化碳";
    snap.symbolic.balancedEquation = "Fe2O3 + 3CO ==(高温)== 2Fe + 3CO2";
    snap.macro.isChemicalChange = true;
    snap.macro.temperatureC = 900.0;

    if (!coPurgedFirst_) {
        snap.macro.faultState = "unsafe_op";
        snap.macro.phenomenaText = "警报！未先通 CO 排尽玻璃管内空气就直接加热，CO 与空气混合受热极易发生爆炸！";
    } else if (!tailGasBurned_) {
        snap.macro.faultState = "leak";
        snap.macro.phenomenaText = "警报！CO 有毒，实验尾气必须点燃处理或气球收集，严禁直接排入空气！";
    } else {
        snap.macro.faultState = "none";
        snap.macro.phenomenaText = alloyMode_
            ? "合金（生铁/钢/黄铜）因异径原子阻滞滑移，通常硬度大于组分纯金属、熔点低于组分纯金属；CO 先通后停安全还原出黑色铁粉"
            : "纯金属晶格整齐较易滑移，硬度通常小于合金、熔点高于合金";
    }
    snap.macro.extraMetrics = {
        {"hardness_index", alloyMode_ ? 82.0 : 45.0},
        {"melting_point_c", alloyMode_ ? 1200.0 : 1538.0}
    };
    cached_ = std::move(snap);
}

void MetalReactivityEngine::RecomputeMetalPriority() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch06";
    snap.labId = "chem_ch06_metal_priority";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    snap.micro.microLensUnlocked = true;
    snap.micro.microLensActive = true;
    snap.micro.microMode = "reaction_rearrange";
    snap.macro.hardGatePredictionLocked = priorityPredLocked_;
    snap.macro.hardGateEvidenceMet = ((priorityObservedMask_ & 3) == 3);
    snap.macro.isChemicalChange = feAddedMol_ > 0.0 || testedFeHcl_;

    // Exact stepwise displacement:
    // Initial solution: 0.20 mol AgNO3 + 0.20 mol Cu(NO3)2
    // Step 1 (priority, farthest on activity series): Fe + 2AgNO3 == Fe(NO3)2 + 2Ag  (needs 0.10 mol Fe)
    // Step 2: Fe + Cu(NO3)2 == Fe(NO3)2 + Cu                                         (needs 0.20 mol Fe)
    const double feForAg = std::min(feAddedMol_, 0.10);
    const double agSolidMol = feForAg * 2.0;
    const double agIonLeftMol = std::max(0.0, 0.20 - agSolidMol);

    const double feLeftAfterAg = std::max(0.0, feAddedMol_ - 0.10);
    const double feForCu = std::min(feLeftAfterAg, 0.20);
    const double cuSolidMol = feForCu;
    const double cuIonLeftMol = std::max(0.0, 0.20 - cuSolidMol);

    const double feSolidExcessMol = std::max(0.0, feLeftAfterAg - 0.20);
    const double fe2IonMol = feForAg + feForCu;

    std::string residue = "Ag";
    if (cuSolidMol > 1e-6) residue += " + Cu";
    if (feSolidExcessMol > 1e-6) residue += " + Fe";
    if (feAddedMol_ <= 1e-6) residue = "无滤渣";

    std::string filtrate;
    if (fe2IonMol > 1e-6) filtrate += "Fe(NO3)2(浅绿)";
    if (cuIonLeftMol > 1e-6) {
        if (!filtrate.empty()) filtrate += " + ";
        filtrate += "Cu(NO3)2(蓝)";
    }
    if (agIonLeftMol > 1e-6) {
        if (!filtrate.empty()) filtrate += " + ";
        filtrate += "AgNO3";
    }
    if (filtrate.empty()) filtrate = "无溶质";

    snap.symbolic.wordExpression = "铁优先置换银，再置换铜（均生成 +2 价亚铁盐）";
    snap.symbolic.balancedEquation = (feAddedMol_ <= 0.10)
        ? "Fe + 2AgNO3 == Fe(NO3)2 + 2Ag"
        : "Fe + Cu(NO3)2 == Fe(NO3)2 + Cu";
    if (testedFeHcl_) {
        snap.symbolic.balancedEquation = "Fe + 2HCl == FeCl2 + H2↑";
    }
    snap.macro.reagentDesc = "滤渣: " + residue + " | 滤液: " + filtrate;
    snap.macro.phenomenaText = "金属活动性距越远越先置换：先析出 Ag，Ag+ 耗尽后才析出 Cu；铁置换始终生成浅绿色 Fe²⁺（绝非黄色 Fe³⁺）";
    snap.macro.extraMetrics = {
        {"fe_added_mol", feAddedMol_},
        {"ag_solid_mol", agSolidMol},
        {"cu_solid_mol", cuSolidMol},
        {"fe_excess_mol", feSolidExcessMol},
        {"fe2_ion_mol", fe2IonMol},
        {"ag_ion_left_mol", agIonLeftMol},
        {"cu_ion_left_mol", cuIonLeftMol}
    };
    snap.visualChecks = {
        {"metal_priority_filter_sim", (priorityObservedMask_ & 3) == 3, lastTs_},
        {"fe_displacement_fe2_green", testedFeHcl_, lastTs_}
    };
    cached_ = std::move(snap);
}

void MetalReactivityEngine::RecomputeRustProtect() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch06";
    snap.labId = "chem_ch06_rust_protect";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    snap.macro.isChemicalChange = (rustTubeCase_ == 2);
    if (rustTubeCase_ == 0) {
        snap.macro.phenomenaText = "1号管（煮沸蒸馏水 + 植物油封隔氧）：铁钉光亮未生锈";
    } else if (rustTubeCase_ == 1) {
        snap.macro.phenomenaText = "2号管（干燥空气 + CaCl2 干燥剂）：铁钉光亮未生锈";
    } else {
        snap.macro.phenomenaText = "3号管（水 + 氧气同时接触）：水面交界处出现红棕色疏松铁锈（Fe2O3·xH2O），疏松多孔加速锈蚀";
    }
    snap.macro.extraMetrics = {
        {"rusted", rustTubeCase_ == 2 ? 1.0 : 0.0}
    };
    snap.visualChecks = {{"iron_rust_three_tubes", rustObservedMask_ == 7, lastTs_}};
    cached_ = std::move(snap);
}

ChemistrySnapshot MetalReactivityEngine::Snapshot(const ChemMisconceptionEngine* misconceptions) const {
    ChemistrySnapshot out = cached_;
    if (misconceptions != nullptr) {
        out.activeMisconceptions = misconceptions->PrioritySortedBook();
    }
    return out;
}

} // namespace enjoyclass::chem
