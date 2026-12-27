#include "enjoyclass/chem/ReactionStoichEngine.hpp"

#include <algorithm>
#include <cmath>
#include <map>

#include "enjoyclass/chem/ReactionMatcher.hpp"

namespace enjoyclass::chem {

namespace {
constexpr double kPi = 3.14159265358979323846;
constexpr double kAirDensityGPerMl = 0.001184; // Air density at 25 C, 101.3 kPa
} // namespace

ReactionStoichEngine::ReactionStoichEngine() {
    Reset();
}

std::string_view ReactionStoichEngine::ChapterId() const noexcept {
    if (activeLabId_ == "chem_bench_101" || activeLabId_ == "chem_ch01_change_prop" ||
        activeLabId_ == "chem_ch01_lab_ops") {
        return "chem_ch01";
    }
    return "chem_ch04";
}

std::uint8_t ReactionStoichEngine::UnlockStage() const noexcept {
    return (ChapterId() == "chem_ch01") ? 1u : 3u;
}

bool ReactionStoichEngine::SupportsLab(std::string_view labId) const noexcept {
    return labId == "chem_bench_101" || labId == "chem_ch01_change_prop" || labId == "chem_ch01_lab_ops" ||
           labId == "chem_ch04_burn_cond" || labId == "chem_ch04_mass_balance" || labId == "chem_ch04_eq_balancer";
}

bool ReactionStoichEngine::SelectLab(std::string_view labId) {
    if (!SupportsLab(labId)) {
        return false;
    }
    activeLabId_ = std::string(labId);
    Reset();
    return true;
}

void ReactionStoichEngine::Reset() {
    sampleId_ = "water_boil";
    propChangePaired_ = false;
    changeObservedMask_ = 1;

    cylMode_ = "read";
    targetMl_ = 50.0;
    viewAngleDeg_ = 0.0;
    lampUnsafeTriggered_ = false;
    parallaxChecked_ = false;

    waterTempC_ = 80.0;
    o2FlowUnderwater_ = false;
    waterExtinguishApplied_ = false;
    woodTempC_ = 320.0;

    massScenario_ = "na2co3_hcl";
    vesselMode_ = "open";
    na2co3MassG_ = 10.6;
    hclSolutionMassG_ = 100.0;
    reacted_ = false;
    massPredLocked_ = false;
    massObservedMask_ = 0;
    microLensActive_ = true;

    eqId_ = "rxn_p_o2";
    userCoeffs_ = {1, 1, 1, 1};
    userCondition_ = "点燃";
    userGasArrow_ = false;
    subscriptMutationAttempted_ = false;
    stoichReactantMassG_ = 10.0;

    if (activeLabId_ == "chem_bench_101") RecomputeCh1Showcase();
    else if (activeLabId_ == "chem_ch01_change_prop") RecomputeChangeProp();
    else if (activeLabId_ == "chem_ch01_lab_ops") RecomputeLabOps();
    else if (activeLabId_ == "chem_ch04_burn_cond") RecomputeBurnCond();
    else if (activeLabId_ == "chem_ch04_mass_balance") RecomputeMassBalance();
    else RecomputeEqBalancer();
}

ChemLabDispatchResult ReactionStoichEngine::DispatchAction(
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

    if (activeLabId_ == "chem_bench_101") {
        if (action.controlId == "select_quadrant") {
            sampleId_ = action.stringValue;
            res.accepted = true;
            RecomputeCh1Showcase();
        }
    } else if (activeLabId_ == "chem_ch01_change_prop") {
        if (action.controlId == "sample_id") {
            sampleId_ = action.stringValue;
            const bool isChem = (sampleId_ == "candle_burn" || sampleId_ == "cu2oh2co3_heat" || sampleId_ == "mg_burn");
            changeObservedMask_ |= (isChem ? 2 : 1);
            if ((changeObservedMask_ & 3) == 3 && misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("change_new_substance_check", lastTs_);
            }
            res.accepted = true;
        } else if (action.controlId == "classify_change") {
            const bool isChem = (sampleId_ == "candle_burn" || sampleId_ == "cu2oh2co3_heat" || sampleId_ == "mg_burn");
            const bool userSaysChem = (action.stringValue == "chemical");
            if (isChem != userSaysChem) {
                triggerTag(ChemMisconceptionTag::M_CHEM_CHANGE_PHENOM, ChemTriggerSource::BlindPrediction);
            }
            res.accepted = true;
        } else if (action.controlId == "pair_prop_change") {
            if (action.stringValue == "correct") {
                propChangePaired_ = true;
                if (misconceptions != nullptr) {
                    misconceptions->RecordVisualCheck("prop_vs_change_pair", lastTs_);
                }
            } else {
                triggerTag(ChemMisconceptionTag::M_CHEM_PROP_VS_CHANGE, ChemTriggerSource::BlindPrediction);
            }
            res.accepted = true;
        }
        if (res.accepted) RecomputeChangeProp();
    } else if (activeLabId_ == "chem_ch01_lab_ops") {
        if (action.controlId == "cyl_mode") {
            if (action.stringValue == "read" || action.stringValue == "measure") {
                cylMode_ = action.stringValue;
                res.accepted = true;
            }
        } else if (action.controlId == "target_ml") {
            targetMl_ = std::clamp(action.numericValue, 10.0, 90.0);
            res.accepted = true;
        } else if (action.controlId == "view_angle_deg") {
            viewAngleDeg_ = std::clamp(action.numericValue, -30.0, 30.0);
            if (std::fabs(viewAngleDeg_) >= 10.0) {
                parallaxChecked_ = true;
                if (misconceptions != nullptr) {
                    misconceptions->RecordVisualCheck("cylinder_meniscus_parallax", lastTs_);
                }
            }
            res.accepted = true;
        } else if (action.controlId == "predict_look_down_smaller") {
            triggerTag(ChemMisconceptionTag::M_CHEM_CYLINDER_READ, ChemTriggerSource::BlindPrediction);
            res.accepted = true;
        } else if (action.controlId == "lamp_blow_out") {
            lampUnsafeTriggered_ = (action.numericValue != 0.0);
            res.accepted = true;
        }
        if (res.accepted) RecomputeLabOps();
    } else if (activeLabId_ == "chem_ch04_burn_cond") {
        if (action.controlId == "water_temp_c") {
            waterTempC_ = std::clamp(action.numericValue, 20.0, 100.0);
            res.accepted = true;
        } else if (action.controlId == "o2_flow") {
            o2FlowUnderwater_ = (action.numericValue != 0.0);
            res.accepted = true;
        } else if (action.controlId == "apply_water_extinguish") {
            waterExtinguishApplied_ = (action.numericValue != 0.0);
            woodTempC_ = waterExtinguishApplied_ ? 80.0 : 320.0;
            if (waterExtinguishApplied_ && misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("burn_ignition_point_fixed", lastTs_);
            }
            res.accepted = true;
        } else if (action.controlId == "predict_lower_ignition_point") {
            triggerTag(ChemMisconceptionTag::M_CHEM_IGNITION_POINT_LOWER, ChemTriggerSource::BlindPrediction);
            res.accepted = true;
        }
        if (res.accepted) RecomputeBurnCond();
    } else if (activeLabId_ == "chem_ch04_mass_balance") {
        if (action.controlId == "lock_prediction") {
            massPredLocked_ = true;
            if (action.stringValue == "mass_not_conserved") {
                triggerTag(ChemMisconceptionTag::M_CHEM_MASS_OPEN_LOST, ChemTriggerSource::BlindPrediction);
            } else if (action.stringValue == "ice_melt_uses_law") {
                triggerTag(ChemMisconceptionTag::M_CHEM_MASS_PHYS_APPLY, ChemTriggerSource::BlindPrediction);
            }
            res.accepted = true;
        } else if (action.controlId == "mass_scenario") {
            if (action.stringValue == "fe_cuso4" || action.stringValue == "na2co3_hcl" ||
                action.stringValue == "mg_burn") {
                massScenario_ = action.stringValue;
                reacted_ = false;
                res.accepted = true;
            }
        } else if (action.controlId == "vessel_mode") {
            if (action.stringValue == "open" || action.stringValue == "closed_rigid" ||
                action.stringValue == "closed_balloon") {
                vesselMode_ = action.stringValue;
                res.accepted = true;
            }
        } else if (action.controlId == "na2co3_mass_g") {
            na2co3MassG_ = std::clamp(action.numericValue, 2.12, 21.2);
            res.accepted = true;
        } else if (action.controlId == "trigger_reaction") {
            reacted_ = true;
            if (vesselMode_ == "open") massObservedMask_ |= 1;
            if (vesselMode_ == "closed_rigid") massObservedMask_ |= 2;
            if ((massObservedMask_ & 3) == 3 && misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("mass_open_vs_closed_check", lastTs_);
            }
            res.accepted = true;
        } else if (action.controlId == "sort_physical_boundary") {
            if (action.stringValue == "chem_only" && misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("mass_law_chem_only", lastTs_);
            } else if (action.stringValue == "includes_physical") {
                triggerTag(ChemMisconceptionTag::M_CHEM_MASS_PHYS_APPLY, ChemTriggerSource::SimulationActionLog);
            }
            res.accepted = true;
        } else if (action.controlId == "toggle_micro_lens") {
            microLensActive_ = (action.numericValue != 0.0);
            res.accepted = true;
        }
        if (res.accepted) RecomputeMassBalance();
    } else if (activeLabId_ == "chem_ch04_eq_balancer") {
        if (action.controlId == "select_eq") {
            if (ReactionMatcher::Instance().FindById(action.stringValue) != nullptr) {
                eqId_ = action.stringValue;
                userCoeffs_ = {1, 1, 1, 1};
                subscriptMutationAttempted_ = false;
                res.accepted = true;
            }
        } else if (action.controlId == "coeff_0" || action.controlId == "coeff_1" ||
                   action.controlId == "coeff_2" || action.controlId == "coeff_3") {
            const int idx = action.controlId.back() - '0';
            userCoeffs_[static_cast<std::size_t>(idx)] = std::clamp(static_cast<int>(action.numericValue), 1, 12);
            subscriptMutationAttempted_ = false;
            res.accepted = true;
        } else if (action.controlId == "set_condition") {
            userCondition_ = action.stringValue;
            res.accepted = true;
        } else if (action.controlId == "set_gas_arrow") {
            userGasArrow_ = (action.numericValue != 0.0);
            res.accepted = true;
        } else if (action.controlId == "edit_subscript") {
            subscriptMutationAttempted_ = true;
            triggerTag(ChemMisconceptionTag::M_CHEM_EQ_UNBALANCED_ARROWS, ChemTriggerSource::SimulationActionLog);
            res.accepted = true;
        } else if (action.controlId == "stoich_mass_g") {
            stoichReactantMassG_ = std::clamp(action.numericValue, 0.5, 200.0);
            res.accepted = true;
        }
        if (res.accepted) {
            RecomputeEqBalancer();
            if (cached_.symbolic.userEquationBalanced && cached_.symbolic.arrowsValid &&
                cached_.symbolic.conditionValid && misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("eq_balance_and_arrows", lastTs_);
            }
        }
    }

    if (!res.accepted) {
        res.errorMessage = "Unsupported action controlId: " + action.controlId;
    }
    return res;
}

void ReactionStoichEngine::RecomputeCh1Showcase() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch01";
    snap.labId = "chem_bench_101";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 1u;
    snap.macro.reagentDesc = sampleId_;
    snap.macro.phenomenaText = "化学在材料研制、新能源电池、医药合成与环境保护中发挥核心作用";
    cached_ = std::move(snap);
}

void ReactionStoichEngine::RecomputeChangeProp() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch01";
    snap.labId = "chem_ch01_change_prop";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 1u;
    snap.macro.reagentDesc = sampleId_;

    if (sampleId_ == "bulb_glow") {
        snap.macro.isChemicalChange = false;
        snap.macro.phenomenaText = "电灯通电发出强光并放热，但灯丝未生成新物质——物理变化";
    } else if (sampleId_ == "water_boil") {
        snap.macro.isChemicalChange = false;
        snap.macro.temperatureC = 100.0;
        snap.macro.phenomenaText = "水沸腾冒出大量气泡并产生水蒸气，无新物质生成——物理变化";
    } else if (sampleId_ == "iodine_subl") {
        snap.macro.isChemicalChange = false;
        snap.macro.phenomenaText = "紫黑色碘受热升华产生紫色蒸气，遇冷凝华回碘晶体——物理变化";
    } else if (sampleId_ == "cu2oh2co3_heat") {
        snap.macro.isChemicalChange = true;
        snap.symbolic.wordExpression = "碱式碳酸铜 —加热→ 氧化铜 + 水 + 二氧化碳";
        snap.macro.phenomenaText = "绿色粉末逐渐变黑，试管口出现水珠，放出使澄清石灰水变浑浊的气体——化学变化";
    } else if (sampleId_ == "mg_burn") {
        snap.macro.isChemicalChange = true;
        snap.symbolic.wordExpression = "镁 + 氧气 —点燃→ 氧化镁";
        snap.macro.phenomenaText = "发出耀眼白光，放出热量，生成白色固体——化学变化";
    } else {
        snap.macro.isChemicalChange = true;
        snap.symbolic.wordExpression = "石蜡 + 氧气 —点燃→ 二氧化碳 + 水";
        snap.macro.phenomenaText = "蜡烛燃烧放热发光，同时既有蜡熔化（物理变化）又有生成水和二氧化碳（化学变化）";
    }

    snap.visualChecks = {
        {"change_new_substance_check", (changeObservedMask_ & 3) == 3, lastTs_},
        {"prop_vs_change_pair", propChangePaired_, lastTs_}
    };
    cached_ = std::move(snap);
}

void ReactionStoichEngine::RecomputeLabOps() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch01";
    snap.labId = "chem_ch01_lab_ops";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 1u;
    snap.macro.vesselMode = cylMode_;

    // Geometric parallax delta: k_g * tan(alpha). Looking down (>0) shifts reading upward (+delta).
    const double rad = viewAngleDeg_ * kPi / 180.0;
    const double deltaMl = 6.5 * std::tan(rad);

    if (cylMode_ == "read") {
        snap.macro.liquidVolumeMl = targetMl_;
        snap.macro.apparentVolumeMl = std::clamp(targetMl_ + deltaMl, 0.0, 100.0);
    } else {
        // Measure mode: user stops pouring when apparent reading hits targetMl_
        snap.macro.apparentVolumeMl = targetMl_;
        snap.macro.liquidVolumeMl = std::clamp(targetMl_ - deltaMl, 0.0, 100.0);
    }

    snap.macro.faultState = lampUnsafeTriggered_ ? "unsafe_op" : "none";
    snap.macro.phenomenaText = lampUnsafeTriggered_
        ? "危险操作！禁止用嘴吹灭酒精灯或向燃着的酒精灯添酒精，必须用灯帽盖灭"
        : (std::fabs(viewAngleDeg_) < 1.0
            ? "视线与量筒内凹液面最低处保持水平，读数与真实体积完全一致"
            : (viewAngleDeg_ > 0.0
                ? "俯视凹液面：读数偏大；若按此读数定体积量取，实际量得的液体体积偏小！"
                : "仰视凹液面：读数偏小；若按此读数定体积量取，实际量得的液体体积偏大！"));
    snap.macro.extraMetrics = {
        {"view_angle_deg", viewAngleDeg_},
        {"volume_error_ml", snap.macro.apparentVolumeMl - snap.macro.liquidVolumeMl}
    };
    snap.visualChecks = {
        {"cylinder_meniscus_parallax", parallaxChecked_, lastTs_}
    };
    cached_ = std::move(snap);
}

void ReactionStoichEngine::RecomputeBurnCond() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch04";
    snap.labId = "chem_ch04_burn_cond";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    snap.micro.microLensUnlocked = true;
    snap.symbolic.wordExpression = "白磷 + 氧气 —点燃→ 五氧化二磷";
    snap.symbolic.balancedEquation = "4P + 5O2 ==(点燃)== 2P2O5";

    const bool whitePTopBurns = (waterTempC_ >= 40.0);
    const bool redPTopBurns = (waterTempC_ >= 240.0);
    const bool whitePSubBurns = (waterTempC_ >= 40.0 && o2FlowUnderwater_);
    const bool woodBurns = (woodTempC_ >= 250.0);

    snap.macro.temperatureC = waterExtinguishApplied_ ? woodTempC_ : waterTempC_;
    snap.macro.isChemicalChange = whitePTopBurns || whitePSubBurns;
    snap.macro.phenomenaText = waterExtinguishApplied_
        ? "浇水使木材温度由 320 ℃ 降至 80 ℃（低于固有着火点 250 ℃）而熄灭，着火点红线本身未降低"
        : (whitePSubBurns
            ? "通入氧气后热水下白磷立刻剧烈燃烧，同时验证可燃物、氧气、达到着火点缺一不可"
            : "80 ℃ 热水铜片上白磷燃烧产生白烟，红磷因未达着火点 240 ℃ 不燃，水下白磷因缺氧不燃");
    snap.macro.extraMetrics = {
        {"white_p_ignition_c", 40.0},
        {"red_p_ignition_c", 240.0},
        {"wood_ignition_c", 250.0},
        {"wood_temp_c", woodTempC_},
        {"white_p_top_burns", whitePTopBurns ? 1.0 : 0.0},
        {"red_p_top_burns", redPTopBurns ? 1.0 : 0.0},
        {"white_p_sub_burns", whitePSubBurns ? 1.0 : 0.0},
        {"wood_burns", woodBurns ? 1.0 : 0.0}
    };
    snap.visualChecks = {
        {"burn_ignition_point_fixed", waterExtinguishApplied_, lastTs_}
    };
    cached_ = std::move(snap);
}

void ReactionStoichEngine::RecomputeMassBalance() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch04";
    snap.labId = "chem_ch04_mass_balance";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    snap.micro.microLensUnlocked = true;
    snap.micro.microLensActive = microLensActive_;
    snap.micro.microMode = "reaction_rearrange";
    snap.macro.vesselMode = vesselMode_;
    snap.macro.hardGatePredictionLocked = massPredLocked_;
    snap.macro.hardGateEvidenceMet = ((massObservedMask_ & 3) == 3);
    snap.macro.isChemicalChange = reacted_;

    constexpr double kVesselTareG = 120.0;
    if (massScenario_ == "na2co3_hcl") {
        snap.symbolic.wordExpression = "碳酸钠 + 盐酸 → 氯化钠 + 水 + 二氧化碳";
        snap.symbolic.balancedEquation = "Na2CO3 + 2HCl == 2NaCl + H2O + CO2↑";
        const auto stoich = ReactionMatcher::Instance().SolveLimitingReactant(
            "rxn_na2co3_hcl", {{"Na2CO3", na2co3MassG_}, {"HCl", 14.6}}); // Excess HCl in 100g 14.6% solution
        const double co2MassG = stoich.producedMassG.count("CO2") ? stoich.producedMassG.at("CO2") : 0.0;
        const double co2VolMl = stoich.gasVolumeMlAt25C;
        const double initialTotalG = kVesselTareG + na2co3MassG_ + hclSolutionMassG_;
        snap.macro.expectedMassG = initialTotalG;
        snap.micro.atomLedger = {
            {"Na", 2, 2}, {"C", 1, 1}, {"O", 3, 3}, {"H", 2, 2}, {"Cl", 2, 2}
        };

        if (!reacted_) {
            snap.macro.balanceMassG = initialTotalG;
            snap.macro.phenomenaText = "反应前天平平衡，点击混合碳酸钠与稀盐酸观察示数变化";
        } else if (vesselMode_ == "open") {
            snap.macro.balanceMassG = initialTotalG - co2MassG;
            snap.macro.faultState = "open_gas_escape";
            snap.macro.phenomenaText = "敞口烧杯中生成的二氧化碳气体逸入空气未被称量，天平示数减少；体系总质量实际严格守恒";
        } else if (vesselMode_ == "closed_balloon") {
            const double buoyG = co2VolMl * kAirDensityGPerMl;
            snap.macro.buoyancyCorrectionG = buoyG;
            snap.macro.balanceMassG = initialTotalG - buoyG;
            snap.macro.faultState = "balloon_buoyancy";
            snap.macro.phenomenaText = "密闭气球膨胀排开更多空气，额外向上的空气浮力使天平示数略微偏小（联动物理浮力）";
        } else {
            snap.macro.balanceMassG = initialTotalG;
            snap.macro.faultState = "none";
            snap.macro.phenomenaText = "密闭刚性容器中气体未逸出且体积不变，反应前后天平严格平衡，验证质量守恒定律";
        }
        snap.macro.extraMetrics = {
            {"co2_mass_g", co2MassG},
            {"co2_vol_ml", co2VolMl}
        };
    } else if (massScenario_ == "fe_cuso4") {
        snap.symbolic.wordExpression = "铁 + 硫酸铜 → 硫酸亚铁 + 铜";
        snap.symbolic.balancedEquation = "Fe + CuSO4 == FeSO4 + Cu";
        snap.macro.expectedMassG = 185.0;
        snap.macro.balanceMassG = 185.0;
        snap.micro.atomLedger = {{"Fe", 1, 1}, {"Cu", 1, 1}, {"S", 1, 1}, {"O", 4, 4}};
        snap.macro.phenomenaText = "无气体参与或生成，铁钉表面变紫红、溶液变浅绿，反应前后天平严格平衡";
    } else {
        snap.symbolic.wordExpression = "镁 + 氧气 —点燃→ 氧化镁";
        snap.symbolic.balancedEquation = "2Mg + O2 ==(点燃)== 2MgO";
        const double mgG = 2.4;
        const auto stoich = ReactionMatcher::Instance().SolveLimitingReactant("rxn_mg_o2", {{"Mg", mgG}, {"O2", 10.0}});
        const double mgoG = stoich.producedMassG.count("MgO") ? stoich.producedMassG.at("MgO") : 4.0;
        snap.macro.expectedMassG = (vesselMode_ == "open") ? mgG : (mgG + 10.0);
        snap.macro.balanceMassG = reacted_ ? (vesselMode_ == "open" ? mgoG : (mgG + 10.0)) : (vesselMode_ == "open" ? mgG : (mgG + 10.0));
        snap.micro.atomLedger = {{"Mg", 2, 2}, {"O", 2, 2}};
        snap.macro.phenomenaText = "敞口镁条燃烧结合空气中氧气生成氧化镁（质量增大），若计入参加反应的氧气则严格守恒";
    }

    snap.visualChecks = {
        {"mass_open_vs_closed_check", snap.macro.hardGateEvidenceMet, lastTs_}
    };
    cached_ = std::move(snap);
}

void ReactionStoichEngine::RecomputeEqBalancer() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch04";
    snap.labId = "chem_ch04_eq_balancer";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    snap.micro.microLensUnlocked = true;
    snap.micro.microLensActive = true;
    snap.micro.microMode = "reaction_rearrange";

    const auto* rxn = ReactionMatcher::Instance().FindById(eqId_);
    if (rxn == nullptr) {
        rxn = ReactionMatcher::Instance().FindById("rxn_p_o2");
    }

    std::vector<ReactionTerm> lhs = rxn->reactants;
    std::vector<ReactionTerm> rhs = rxn->products;
    std::size_t k = 0;
    for (auto& t : lhs) {
        if (k < userCoeffs_.size()) t.coeff = userCoeffs_[k++];
    }
    for (auto& t : rhs) {
        if (k < userCoeffs_.size()) t.coeff = userCoeffs_[k++];
        if (t.phase == SubstancePhase::Gas) {
            t.hasGasArrow = userGasArrow_;
        }
    }

    const auto chk = ReactionMatcher::Instance().VerifyEquation(lhs, rhs, userCondition_, rxn->conditionZh);
    snap.symbolic.wordExpression = rxn->wordExpression;
    snap.symbolic.balancedEquation = rxn->balancedEquation;
    snap.symbolic.userEquationBalanced = chk.atomsBalanced && !subscriptMutationAttempted_;
    snap.symbolic.arrowsValid = chk.arrowsValid;
    snap.symbolic.conditionValid = chk.conditionValid;
    snap.symbolic.symbolicDiagnostic = subscriptMutationAttempted_
        ? "禁止修改化学式右下角下标！改动下标会改变物质种类，只能调节化学式前的系数"
        : chk.diagnostic;
    snap.macro.faultState = subscriptMutationAttempted_ ? "unsafe_op" : "none";

    // Build live atom ledger from lhs/rhs counts
    for (const auto& kv : chk.lhsAtoms) {
        const int rhsVal = chk.rhsAtoms.count(kv.first) ? chk.rhsAtoms.at(kv.first) : 0;
        snap.micro.atomLedger.push_back({kv.first, kv.second, rhsVal});
    }
    snap.micro.atomsConserved = chk.atomsBalanced;

    // Quantitative stoichiometry preview for first reactant (assuming excess second reactant)
    std::map<std::string, double> inMass;
    inMass[rxn->reactants[0].formula] = stoichReactantMassG_;
    const double excessMass = std::max(1000.0, stoichReactantMassG_ * 20.0);
    for (std::size_t i = 1; i < rxn->reactants.size(); ++i) {
        inMass[rxn->reactants[i].formula] = excessMass;
    }
    const auto stoich = ReactionMatcher::Instance().SolveLimitingReactant(rxn->id, inMass);
    if (stoich.solved && !rxn->products.empty()) {
        const std::string& p0 = rxn->products[0].formula;
        snap.macro.balanceMassG = stoichReactantMassG_;
        snap.macro.expectedMassG = stoich.producedMassG.count(p0) ? stoich.producedMassG.at(p0) : 0.0;
        snap.macro.gasCollectedMl = stoich.gasVolumeMlAt25C;
        snap.macro.extraMetrics = {
            {"first_product_mass_g", snap.macro.expectedMassG},
            {"gas_volume_ml", stoich.gasVolumeMlAt25C}
        };
    }

    snap.macro.phenomenaText = snap.symbolic.symbolicDiagnostic;
    snap.visualChecks = {
        {"eq_balance_and_arrows", snap.symbolic.userEquationBalanced && chk.arrowsValid && chk.conditionValid, lastTs_}
    };
    cached_ = std::move(snap);
}

ChemistrySnapshot ReactionStoichEngine::Snapshot(const ChemMisconceptionEngine* misconceptions) const {
    ChemistrySnapshot out = cached_;
    if (misconceptions != nullptr) {
        out.activeMisconceptions = misconceptions->PrioritySortedBook();
    }
    return out;
}

} // namespace enjoyclass::chem
