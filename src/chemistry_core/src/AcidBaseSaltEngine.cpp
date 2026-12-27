#include "enjoyclass/chem/AcidBaseSaltEngine.hpp"

#include <algorithm>
#include <cmath>

namespace enjoyclass::chem {

AcidBaseSaltEngine::AcidBaseSaltEngine() {
    Reset();
}

std::string_view AcidBaseSaltEngine::ChapterId() const noexcept {
    if (activeLabId_.rfind("chem_bench_9", 0) == 0) {
        return "chem_ch09";
    }
    return "chem_ch08";
}

bool AcidBaseSaltEngine::SupportsLab(std::string_view labId) const noexcept {
    return labId == "chem_ch08_ph_indicator" || labId == "chem_ch08_neutralization" ||
           labId == "chem_ch08_metathesis_purify" || labId == "chem_bench_901" ||
           labId == "chem_bench_902" || labId == "chem_bench_903" || labId == "chem_bench_904";
}

bool AcidBaseSaltEngine::SelectLab(std::string_view labId) {
    if (!SupportsLab(labId)) {
        return false;
    }
    activeLabId_ = std::string(labId);
    Reset();
    return true;
}

void AcidBaseSaltEngine::Reset() {
    basePh_ = 2.0;
    wetPaper_ = false;
    waterIntoAcid_ = false;
    phChecked_ = false;

    hclAddedMl_ = 0.0;
    neutPredLocked_ = false;
    neutObservedMask_ = 1;

    pairId_ = "naoh_cuso4";
    purifyChoice_ = "hcl";
    na2co3Checked_ = false;
    metaPredLocked_ = false;
    metaObservedMask_ = 0;

    carbonSample_ = "CH4";
    organicSorted_ = false;

    if (activeLabId_ == "chem_ch08_ph_indicator") RecomputePhIndicator();
    else if (activeLabId_ == "chem_ch08_neutralization") RecomputeNeutralization();
    else if (activeLabId_ == "chem_ch08_metathesis_purify") RecomputeMetathesisPurify();
    else RecomputeSocietyBench();
}

ChemLabDispatchResult AcidBaseSaltEngine::DispatchAction(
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

    if (activeLabId_ == "chem_ch08_ph_indicator") {
        if (action.controlId == "base_ph") {
            basePh_ = std::clamp(action.numericValue, 1.0, 13.0);
            res.accepted = true;
        } else if (action.controlId == "wet_paper") {
            wetPaper_ = (action.numericValue != 0.0);
            phChecked_ = true;
            if (misconceptions != nullptr) misconceptions->RecordVisualCheck("ph_wet_paper_dilution", lastTs_);
            res.accepted = true;
        } else if (action.controlId == "water_into_acid") {
            waterIntoAcid_ = (action.numericValue != 0.0);
            if (waterIntoAcid_) {
                triggerTag(ChemMisconceptionTag::M_CHEM_CONC_H2SO4_DILUTE, ChemTriggerSource::SimulationActionLog);
            }
            if (misconceptions != nullptr) misconceptions->RecordVisualCheck("conc_h2so4_acid_into_water", lastTs_);
            res.accepted = true;
        } else if (action.controlId == "predict_wet_no_effect") {
            triggerTag(ChemMisconceptionTag::M_CHEM_PH_ACID_STRENGTH, ChemTriggerSource::BlindPrediction);
            res.accepted = true;
        }
        if (res.accepted) RecomputePhIndicator();
    } else if (activeLabId_ == "chem_ch08_neutralization") {
        if (action.controlId == "lock_prediction") {
            neutPredLocked_ = true;
            if (action.stringValue == "no_reaction") {
                triggerTag(ChemMisconceptionTag::M_CHEM_NEUTRAL_NO_SIGN, ChemTriggerSource::BlindPrediction);
            }
            res.accepted = true;
        } else if (action.controlId == "hcl_added_ml") {
            hclAddedMl_ = std::clamp(action.numericValue, 0.0, 40.0);
            if (hclAddedMl_ < 15.0) neutObservedMask_ |= 1;
            else if (std::fabs(hclAddedMl_ - 20.0) <= 1.0) neutObservedMask_ |= 2;
            else if (hclAddedMl_ > 25.0) neutObservedMask_ |= 4;
            if ((neutObservedMask_ & 6) == 6 && misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("neutralization_ph_temp_ion", lastTs_);
            }
            res.accepted = true;
        }
        if (res.accepted) RecomputeNeutralization();
    } else if (activeLabId_ == "chem_ch08_metathesis_purify") {
        if (action.controlId == "lock_prediction") {
            metaPredLocked_ = true;
            if (action.stringValue == "na2co3_is_base") {
                triggerTag(ChemMisconceptionTag::M_CHEM_NA2CO3_ALKALI, ChemTriggerSource::BlindPrediction);
            } else if (action.stringValue == "nacl_kno3_reacts") {
                triggerTag(ChemMisconceptionTag::M_CHEM_METATHESIS_COND, ChemTriggerSource::BlindPrediction);
            }
            res.accepted = true;
        } else if (action.controlId == "inspect_na2co3_ions") {
            na2co3Checked_ = true;
            if (misconceptions != nullptr) misconceptions->RecordVisualCheck("na2co3_salt_not_base", lastTs_);
            res.accepted = true;
        } else if (action.controlId == "pair_id") {
            pairId_ = action.stringValue;
            if (pairId_ == "nacl_kno3") metaObservedMask_ |= 2;
            else metaObservedMask_ |= 1;
            if ((metaObservedMask_ & 3) == 3 && misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("metathesis_ion_matrix", lastTs_);
            }
            res.accepted = true;
        } else if (action.controlId == "purify_choice") {
            purifyChoice_ = action.stringValue;
            if (purifyChoice_ == "hcl") {
                metaObservedMask_ |= 4;
                if (misconceptions != nullptr) misconceptions->RecordVisualCheck("purify_three_redlines", lastTs_);
            } else {
                triggerTag(ChemMisconceptionTag::M_CHEM_PURIFY_NEW_IMPURITY, ChemTriggerSource::SimulationActionLog);
            }
            res.accepted = true;
        }
        if (res.accepted) RecomputeMetathesisPurify();
    } else {
        if (action.controlId == "carbon_sample") {
            carbonSample_ = action.stringValue;
            res.accepted = true;
        } else if (action.controlId == "classify_carbon") {
            const bool isOrganic = (carbonSample_ == "CH4" || carbonSample_ == "C2H5OH");
            const bool saysOrganic = (action.stringValue == "organic");
            if (isOrganic != saysOrganic) {
                triggerTag(ChemMisconceptionTag::M_CHEM_ORGANIC_CO2, ChemTriggerSource::BlindPrediction);
            } else {
                organicSorted_ = true;
                if (misconceptions != nullptr) misconceptions->RecordVisualCheck("organic_inorganic_carbon_sort", lastTs_);
            }
            res.accepted = true;
        }
        if (res.accepted) RecomputeSocietyBench();
    }

    if (!res.accepted) {
        res.errorMessage = "Unsupported action controlId: " + action.controlId;
    }
    return res;
}

void AcidBaseSaltEngine::RecomputePhIndicator() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch08";
    snap.labId = "chem_ch08_ph_indicator";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;

    double measuredPh = basePh_;
    if (wetPaper_) {
        if (basePh_ < 7.0) measuredPh = std::min(7.0, basePh_ + 0.8);      // acid diluted -> pH increases!
        else if (basePh_ > 7.0) measuredPh = std::max(7.0, basePh_ - 0.8); // base diluted -> pH decreases!
    }
    snap.macro.ph = measuredPh;
    snap.macro.faultState = waterIntoAcid_ ? "overheated" : "none";
    snap.macro.temperatureC = waterIntoAcid_ ? 128.0 : 38.0;
    snap.macro.phenomenaText = waterIntoAcid_
        ? "危险警报！把水倒入浓硫酸中，水浮在密度大的浓硫酸表面瞬间沸腾飞溅！必须“酸入水、沿器壁、慢慢倒、不断搅”"
        : (wetPaper_
            ? "润湿 pH 试纸相当于稀释溶液：测酸 pH 偏大、测碱 pH 偏小、测中性不变"
            : "pH < 7 显酸性（越小越强），pH = 7 中性，pH > 7 显碱性（越大越强）");
    snap.macro.extraMetrics = {
        {"true_ph", basePh_},
        {"measured_ph", measuredPh}
    };
    snap.visualChecks = {
        {"ph_wet_paper_dilution", phChecked_, lastTs_},
        {"conc_h2so4_acid_into_water", !waterIntoAcid_, lastTs_}
    };
    cached_ = std::move(snap);
}

void AcidBaseSaltEngine::RecomputeNeutralization() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch08";
    snap.labId = "chem_ch08_neutralization";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    snap.micro.microLensUnlocked = true;
    snap.micro.microLensActive = true;
    snap.micro.microMode = "reaction_rearrange";
    snap.macro.hardGatePredictionLocked = neutPredLocked_;
    snap.macro.hardGateEvidenceMet = ((neutObservedMask_ & 6) == 6);
    snap.macro.isChemicalChange = hclAddedMl_ > 0.0;
    snap.symbolic.wordExpression = "氢氧化钠 + 盐酸 → 氯化钠 + 水（微观实质：H+ + OH- == H2O）";
    snap.symbolic.balancedEquation = "NaOH + HCl == NaCl + H2O";

    // 20 mL 1.0 mol/L (~4%) NaOH + V mL 1.0 mol/L (~3.65%) HCl
    // Enthalpy of neutralization -57.3 kJ/mol -> 0.02 mol releases 1.146 kJ;
    // with student beaker calorimeter retention (~70%), peak deltaT = +4.8 C (25.0 -> 29.8 C).
    const double totalV = 20.0 + hclAddedMl_;
    double ph = 7.0;
    if (hclAddedMl_ < 19.99) {
        const double ohConc = (20.0 - hclAddedMl_) * 1.0 / totalV;
        ph = 14.0 + std::log10(std::max(1e-7, ohConc));
    } else if (hclAddedMl_ > 20.01) {
        const double hConc = (hclAddedMl_ - 20.0) * 1.0 / totalV;
        ph = -std::log10(std::max(1e-7, hConc));
    }
    // Exothermic peak right at equivalence V = 20 mL (40 mL total solution)
    const double reactedMol = std::min(hclAddedMl_, 20.0) * 0.001;
    const double heatRetainedJ = reactedMol * 57300.0 * 0.70;
    const double tempC = 25.0 + heatRetainedJ / (totalV * 4.184);

    snap.macro.ph = ph;
    snap.macro.temperatureC = tempC;
    snap.macro.liquidVolumeMl = hclAddedMl_;
    snap.macro.phenomenaText = (hclAddedMl_ < 20.0)
        ? "酚酞溶液呈红色，OH- 逐渐被 H+ 消耗结合为 H2O，温度持续微升"
        : (std::fabs(hclAddedMl_ - 20.0) <= 0.5
            ? "恰好完全中和（V=20 mL, pH=7.0）：酚酞刚好褪为无色，温度达最高峰！"
            : "盐酸过量（pH < 7）：溶液中存在过量 H+，溶质为 NaCl 和 HCl");

    const int addedParticles = static_cast<int>(std::round(hclAddedMl_ * 0.5));
    const int waterFormed = std::min(10, std::max(0, addedParticles));
    const int ohRemain = 10 - waterFormed;
    const int hExcess = std::max(0, addedParticles - waterFormed);
    snap.micro.atomLedger = {
        {"Na+", 10, 10},
        {"Cl-", addedParticles, addedParticles},
        {"OH-", 10, ohRemain},
        {"H+", addedParticles, hExcess},
        {"H2O", 0, waterFormed}
    };
    snap.sensorTrace = {
        {0.0, 14.0, "start"}, {10.0, 13.5, ""}, {19.0, 12.4, ""},
        {20.0, 7.0, "equivalence"}, {21.0, 1.6, ""}, {30.0, 0.7, ""}, {40.0, 0.5, "excess_hcl"}
    };
    snap.visualChecks = {{"neutralization_ph_temp_ion", snap.macro.hardGateEvidenceMet, lastTs_}};
    cached_ = std::move(snap);
}

void AcidBaseSaltEngine::RecomputeMetathesisPurify() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch08";
    snap.labId = "chem_ch08_metathesis_purify";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    snap.micro.microLensUnlocked = true;
    snap.macro.hardGatePredictionLocked = metaPredLocked_;
    snap.macro.hardGateEvidenceMet = ((metaObservedMask_ & 7) == 7);

    bool reacts = true;
    if (pairId_ == "naoh_cuso4") {
        snap.symbolic.balancedEquation = "2NaOH + CuSO4 == Cu(OH)2↓ + Na2SO4";
        snap.macro.phenomenaText = "复分解成立（生成蓝色 Cu(OH)2 沉淀 ↓），自由离子数减少";
    } else if (pairId_ == "na2co3_hcl") {
        snap.symbolic.balancedEquation = "Na2CO3 + 2HCl == 2NaCl + H2O + CO2↑";
        snap.macro.phenomenaText = "复分解成立（生成 CO2↑ 与 H2O）；且 Na2CO3 由 Na+ 与 CO3²- 构成，属盐非碱";
    } else if (pairId_ == "na2co3_caoh2") {
        snap.symbolic.balancedEquation = "Na2CO3 + Ca(OH)2 == CaCO3↓ + 2NaOH";
        snap.macro.phenomenaText = "复分解成立（生成白色 CaCO3 沉淀 ↓）";
    } else {
        reacts = false;
        snap.symbolic.balancedEquation = "NaCl + KNO3 —不反应→ (无沉淀/气体/水)";
        snap.macro.phenomenaText = "不发生复分解反应！四种离子仍全部自由移动，未生成沉淀、气体或水";
    }

    if (purifyChoice_ == "h2so4") {
        snap.macro.faultState = "unsafe_op";
        snap.macro.phenomenaText += " | 除杂失败：加稀硫酸虽除掉 Na2CO3，却引入新杂质 Na2SO4（违背“不增”红线）";
    } else if (purifyChoice_ == "agno3") {
        snap.macro.faultState = "unsafe_op";
        snap.macro.phenomenaText += " | 除杂失败：AgNO3 同时消耗主成分 NaCl 生成 AgCl↓（违背“不减”红线）";
    } else {
        snap.macro.faultState = "none";
        snap.macro.phenomenaText += " | 除杂通过：加适量稀盐酸将 Na2CO3 转为 NaCl + H2O + CO2↑，满足不增不减易分！";
    }

    snap.macro.isChemicalChange = reacts;
    snap.macro.extraMetrics = {
        {"metathesis_occurs", reacts ? 1.0 : 0.0},
        {"purify_valid", purifyChoice_ == "hcl" ? 1.0 : 0.0}
    };
    snap.visualChecks = {
        {"na2co3_salt_not_base", na2co3Checked_, lastTs_},
        {"metathesis_ion_matrix", (metaObservedMask_ & 3) == 3, lastTs_},
        {"purify_three_redlines", (metaObservedMask_ & 4) != 0, lastTs_}
    };
    cached_ = std::move(snap);
}

void AcidBaseSaltEngine::RecomputeSocietyBench() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch09";
    snap.labId = activeLabId_;
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 3u;
    const bool isOrganic = (carbonSample_ == "CH4" || carbonSample_ == "C2H5OH");
    snap.macro.reagentDesc = carbonSample_;
    snap.macro.phenomenaText = isOrganic
        ? (carbonSample_ + " 属于有机化合物（含碳且非 CO/CO2/碳酸盐例外）")
        : (carbonSample_ + " 虽含碳元素，但性质与无机物相似，属于无机化合物例外清单！");
    snap.macro.extraMetrics = {{"is_organic", isOrganic ? 1.0 : 0.0}};
    snap.visualChecks = {{"organic_inorganic_carbon_sort", organicSorted_, lastTs_}};
    cached_ = std::move(snap);
}

ChemistrySnapshot AcidBaseSaltEngine::Snapshot(const ChemMisconceptionEngine* misconceptions) const {
    ChemistrySnapshot out = cached_;
    if (misconceptions != nullptr) {
        out.activeMisconceptions = misconceptions->PrioritySortedBook();
    }
    return out;
}

} // namespace enjoyclass::chem
