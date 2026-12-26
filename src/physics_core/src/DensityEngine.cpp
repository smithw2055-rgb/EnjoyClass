#include "enjoyclass/DensityEngine.hpp"

#include <algorithm>
#include <cmath>

namespace enjoyclass {

namespace {

double Clamp(double value, double lo, double hi) noexcept {
    return std::max(lo, std::min(hi, value));
}

bool NormalizeCutDenom(int raw, int& out) noexcept {
    if (raw == 1 || raw == 2 || raw == 4 || raw == 8) {
        out = raw;
        return true;
    }
    return false;
}

std::string_view AttributeSummaryFor(std::string_view key) noexcept {
    if (key == "conductivity") return "金属（铜/铝）导电导热强，塑料/橡胶为绝缘体";
    if (key == "elasticity") return "弹簧钢/橡胶弹性好，适合缓冲与测力";
    if (key == "hardness") return "金刚石硬度极高，可划刻玻璃；铅硬度较低";
    if (key == "magnetism") return "铁、钴、镍等铁磁材料可被磁铁吸引";
    if (key == "transparency") return "玻璃/亚克力透光性好，金属不透光";
    return "通过多属性对照筛选适合工程场景的材料";
}

} // namespace

DensityEngine::DensityEngine(DensityLabMode mode) : labMode_(mode) {
    Reset();
}

std::string_view DensityEngine::LabId() const noexcept {
    switch (labMode_) {
        case DensityLabMode::BalanceMeasure: return "ch06_balance_measure";
        case DensityLabMode::DensityCut: return "ch06_density_cut";
        case DensityLabMode::DensityError: return "ch06_density_error";
        case DensityLabMode::Attributes: return "bench_204";
    }
    return "ch06_balance_measure";
}

void DensityEngine::SetLabMode(DensityLabMode mode) noexcept {
    labMode_ = mode;
    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildState();
}

void DensityEngine::RefreshMaterialDefaults() noexcept {
    if (material_ == "copper") {
        baseMassG_ = 178.0;
        baseDensityGCm3_ = 8.9;
    } else if (material_ == "iron") {
        baseMassG_ = 158.0;
        baseDensityGCm3_ = 7.9;
    } else if (material_ == "stone") {
        baseMassG_ = 54.0;
        baseDensityGCm3_ = 2.7;
    } else if (material_ == "wood") {
        baseMassG_ = 12.0;
        baseDensityGCm3_ = 0.6;
    } else if (material_ == "ice") {
        baseMassG_ = 180.0;
        baseDensityGCm3_ = (stateForm_ == "liquid") ? 1.0 : 0.9;
    }
}

void DensityEngine::Reset() {
    material_ = (labMode_ == DensityLabMode::DensityError) ? "stone" : "copper";
    stateForm_ = "solid";
    planet_ = "earth";
    earthG_ = kDefaultEarthG;
    riderG_ = 0.0;
    panSwapped_ = false;
    cutDenominator_ = 1;
    measureOrder_ = "standard";
    waterFilmG_ = 0.0;
    bubbleVolCm3_ = 0.0;
    liquidResidueMl_ = 0.0;
    attributeKey_ = "conductivity";
    visitedMoon_ = false;
    visitedStateOrShape_ = false;
    visitedCut_ = false;
    visitedDipFirst_ = false;
    visitedStandard_ = false;

    RefreshMaterialDefaults();

    sessionSnapshot_.ResetSession();
    sessionSnapshot_.chapterId = std::string(ChapterId());
    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildState();
}

void DensityEngine::SetMaterial(std::string_view material) noexcept {
    if (material == "copper" || material == "iron" || material == "stone" ||
        material == "wood" || material == "ice") {
        material_ = std::string(material);
        RefreshMaterialDefaults();
    }
}

void DensityEngine::SetPlanet(std::string_view planet) noexcept {
    if (planet == "earth" || planet == "moon") {
        planet_ = std::string(planet);
        if (planet_ == "moon") {
            visitedMoon_ = true;
        }
    }
}

void DensityEngine::SetStateForm(std::string_view stateForm) noexcept {
    if (stateForm == "solid" || stateForm == "liquid" ||
        stateForm == "clay_ball" || stateForm == "clay_boat") {
        stateForm_ = std::string(stateForm);
        if (stateForm_ == "liquid" || stateForm_ == "clay_boat") {
            visitedStateOrShape_ = true;
        }
        RefreshMaterialDefaults();
    }
}

void DensityEngine::SetGravityConstant(double g) noexcept {
    earthG_ = (std::fabs(g - 9.8) < 0.05) ? 9.8 : kDefaultEarthG;
}

void DensityEngine::SetCutDenominator(int denom) noexcept {
    int normalized = 1;
    if (NormalizeCutDenom(denom, normalized)) {
        cutDenominator_ = normalized;
        if (cutDenominator_ > 1) {
            visitedCut_ = true;
        }
    }
}

void DensityEngine::SetRiderG(double riderG) noexcept {
    riderG_ = Clamp(riderG, 0.0, 5.0);
}

void DensityEngine::SetPanSwapped(bool swapped) noexcept {
    panSwapped_ = swapped;
}

void DensityEngine::SetMeasureOrder(std::string_view order) noexcept {
    if (order == "standard") {
        measureOrder_ = "standard";
        waterFilmG_ = 0.0;
        visitedStandard_ = true;
    } else if (order == "dip_first") {
        measureOrder_ = "dip_first";
        if (waterFilmG_ < 0.05) {
            waterFilmG_ = 1.8;
        }
        visitedDipFirst_ = true;
    }
}

void DensityEngine::SetWaterFilmG(double filmG) noexcept {
    waterFilmG_ = Clamp(filmG, 0.0, 5.0);
}

void DensityEngine::SetBubbleVolCm3(double bubbleCm3) noexcept {
    bubbleVolCm3_ = Clamp(bubbleCm3, 0.0, 5.0);
}

void DensityEngine::SetLiquidResidueMl(double residueMl) noexcept {
    liquidResidueMl_ = Clamp(residueMl, 0.0, 10.0);
}

void DensityEngine::SetAttributeKey(std::string_view key) noexcept {
    attributeKey_ = std::string(key);
}

double DensityEngine::EvalSwappedPanTrueMassG(double weightsG, double riderG) noexcept {
    return std::max(0.0, weightsG - std::max(0.0, riderG));
}

double DensityEngine::EvalHollowVolumeCm3(double massG, double totalVolCm3, double materialRhoGCm3) noexcept {
    if (materialRhoGCm3 <= 1e-6) {
        return 0.0;
    }
    const double solidVol = massG / materialRhoGCm3;
    return std::max(0.0, totalVolCm3 - solidVol);
}

void DensityEngine::CheckVisualGates(std::string_view /*controlId*/, MisconceptionEngine* misconceptions) {
    if (visitedMoon_ && visitedStateOrShape_) {
        sessionSnapshot_.SetVisualCheck("mass_invariant_state_and_moon", true, sessionSnapshot_.tickMs);
    }
    if (visitedCut_) {
        sessionSnapshot_.SetVisualCheck("density_cut_slope_constant", true, sessionSnapshot_.tickMs);
    }
    if (visitedDipFirst_ && visitedStandard_) {
        sessionSnapshot_.SetVisualCheck("density_water_film_compared", true, sessionSnapshot_.tickMs);
    }
    if (misconceptions != nullptr) {
        misconceptions->SyncVisualObservations(sessionSnapshot_.visualChecks);
        misconceptions->PopulateSnapshot(sessionSnapshot_);
    }
}

DensityState DensityEngine::BuildState() const {
    DensityState st;
    switch (labMode_) {
        case DensityLabMode::BalanceMeasure: st.subMode = "balance_measure"; break;
        case DensityLabMode::DensityCut: st.subMode = "density_cut"; break;
        case DensityLabMode::DensityError: st.subMode = "density_error"; break;
        case DensityLabMode::Attributes: st.subMode = "attributes"; break;
    }
    st.material = material_;
    st.stateForm = stateForm_;
    st.planet = planet_;
    st.gravityNPerKg = (planet_ == "moon") ? kMoonG : earthG_;
    st.cutDenominator = cutDenominator_;
    st.massG = baseMassG_ / static_cast<double>(cutDenominator_);
    st.densityGCm3 = baseDensityGCm3_;
    st.volCm3 = st.massG / st.densityGCm3;
    st.weightN = (st.massG / 1000.0) * st.gravityNPerKg;
    st.riderG = riderG_;
    const double weightsG = std::floor(st.massG / 5.0) * 5.0;
    const double balanceDiff = panSwapped_
        ? (weightsG - (st.massG + riderG_))
        : (st.massG - (weightsG + riderG_));
    st.beamAngleDeg = Clamp(balanceDiff * 2.0, -10.0, 10.0);

    st.measureOrder = measureOrder_;
    st.waterFilmG = (measureOrder_ == "dip_first") ? waterFilmG_ : 0.0;
    st.bubbleVolCm3 = bubbleVolCm3_;
    // When pan is swapped, naively reading weights + rider inflates measured mass by +2 * riderG if balanced.
    st.measuredMassG = st.massG + st.waterFilmG + (panSwapped_ ? (2.0 * riderG_) : 0.0);
    // Beaker wall residue reduces measured poured volume V_meas, biasing measured density upward.
    st.measuredVolCm3 = std::max(1.0, st.volCm3 + st.bubbleVolCm3 - liquidResidueMl_);
    st.measuredDensityGCm3 = (st.measuredVolCm3 > 1e-6) ? (st.measuredMassG / st.measuredVolCm3) : st.densityGCm3;
    st.errorPercent = (st.densityGCm3 > 1e-6)
        ? ((st.measuredDensityGCm3 - st.densityGCm3) / st.densityGCm3 * 100.0)
        : 0.0;
    st.attributeKey = attributeKey_;
    st.attributeSummary = std::string(AttributeSummaryFor(attributeKey_));
    return st;
}

LabDispatchResult DensityEngine::DispatchAction(
    const ActionEvent& action,
    MisconceptionEngine* misconceptions) {
    LabDispatchResult res;
    if (action.timestampMs > 0u) {
        sessionSnapshot_.tickMs = action.timestampMs;
    }

    if (action.eventType == "lock_prediction") {
        if (!sessionSnapshot_.LockPrediction(action.stringValue)) {
            res.errorMessage = "prediction already locked or empty";
            return res;
        }
        sessionSnapshot_.stage = InquiryStage::HandsOnInquiry;
        if (misconceptions != nullptr) {
            if (const auto tag = misconceptions->OnPredictionLocked(action.stringValue); tag.has_value()) {
                res.newlyTriggeredTags.push_back(*tag);
            }
            misconceptions->PopulateSnapshot(sessionSnapshot_);
        }
        res.accepted = true;
        sessionSnapshot_.PushAction(action);
        sessionSnapshot_.domainState = BuildState();
        return res;
    }

    if (action.controlId == "reset") {
        Reset();
        res.accepted = true;
        return res;
    } else if (action.controlId == "set_material") {
        SetMaterial(action.stringValue);
        res.accepted = true;
    } else if (action.controlId == "set_planet") {
        SetPlanet(action.stringValue);
        res.accepted = true;
    } else if (action.controlId == "set_state_form") {
        SetStateForm(action.stringValue);
        res.accepted = true;
    } else if (action.controlId == "set_gravity") {
        SetGravityConstant(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_cut_denom") {
        SetCutDenominator(static_cast<int>(std::lround(action.numericValue)));
        res.accepted = true;
    } else if (action.controlId == "set_rider_g") {
        SetRiderG(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_pan_swapped") {
        SetPanSwapped(action.numericValue >= 0.5 || action.stringValue == "true");
        res.accepted = true;
    } else if (action.controlId == "set_measure_order") {
        SetMeasureOrder(action.stringValue);
        res.accepted = true;
    } else if (action.controlId == "set_water_film_g") {
        SetWaterFilmG(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_bubble_vol_cm3") {
        SetBubbleVolCm3(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_liquid_residue_ml") {
        SetLiquidResidueMl(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_attribute") {
        SetAttributeKey(action.stringValue);
        res.accepted = true;
    } else {
        res.errorMessage = "unknown DensityEngine control_id: " + action.controlId;
        return res;
    }

    sessionSnapshot_.PushAction(action);
    CheckVisualGates(action.controlId, misconceptions);
    sessionSnapshot_.domainState = BuildState();
    return res;
}

PhysicsSnapshot DensityEngine::Snapshot(const MisconceptionEngine* misconceptions) const {
    PhysicsSnapshot copy = sessionSnapshot_;
    copy.chapterId = std::string(ChapterId());
    copy.labId = std::string(LabId());
    copy.domainState = BuildState();
    if (misconceptions != nullptr) {
        misconceptions->PopulateSnapshot(copy);
    }
    return copy;
}

} // namespace enjoyclass
