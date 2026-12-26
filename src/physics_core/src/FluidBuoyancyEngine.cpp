#include "enjoyclass/FluidBuoyancyEngine.hpp"

#include <algorithm>
#include <cmath>

namespace enjoyclass {

namespace {

constexpr double kPi = 3.14159265358979323846;

double Clamp(double value, double lo, double hi) noexcept {
    return std::max(lo, std::min(hi, value));
}

} // namespace

FluidBuoyancyEngine::FluidBuoyancyEngine(FluidLabMode mode) : labMode_(mode) {
    Reset();
}

std::string_view FluidBuoyancyEngine::LabId() const noexcept {
    switch (labMode_) {
        case FluidLabMode::SolidPressure: return "ch09_solid_pressure";
        case FluidLabMode::LiquidVessels: return "ch09_liquid_vessels";
        case FluidLabMode::AtmosPressure: return "ch09_atmos_pressure";
        case FluidLabMode::BuoyancyDepth: return "ch09_buoyancy_depth";
        case FluidLabMode::FloatBoat: return "ch09_float_boat";
    }
    return "ch09_liquid_vessels";
}

void FluidBuoyancyEngine::SetLabMode(FluidLabMode mode) noexcept {
    labMode_ = mode;
    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildState();
}

void FluidBuoyancyEngine::Reset() {
    g_ = kDefaultG;
    placementMode_ = "horizontal";
    massKg_ = 2.0;
    slopeDeg_ = 0.0;
    handForceN_ = 0.0;
    contactAreaM2_ = 0.01;

    vesselShape_ = "cylinder";
    liquidDensityKgM3_ = kWaterDensityKgM3;
    depthCm_ = 20.0;

    pOutKpa_ = kStdAtmKpa;
    pInKpa_ = kStdAtmKpa;
    cupSealed_ = false;

    blockHeightCm_ = 10.0;
    blockAreaCm2_ = 100.0;
    blockMassKg_ = 2.0;
    winchDepthCm_ = 0.0;

    stoneDropped_ = false;
    stoneMassKg_ = 2.0;
    stoneDensityKgM3_ = 2500.0;
    poolAreaM2_ = 0.20;

    sawNonHorizontal_ = false;
    vesselShapesSeenMask_ = 0;
    sawPressureDiff_ = false;
    sawPartialDepth_ = false;
    sawSubmergedDeep_ = false;
    sawStoneDropped_ = false;

    sessionSnapshot_.ResetSession();
    sessionSnapshot_.chapterId = std::string(ChapterId());
    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildState();
}

void FluidBuoyancyEngine::SetGravityConstant(double g) noexcept {
    g_ = (std::fabs(g - 9.8) < 0.05) ? 9.8 : kDefaultG;
}

void FluidBuoyancyEngine::SetPlacementMode(std::string_view mode) noexcept {
    if (mode == "horizontal" || mode == "inclined" || mode == "pressed_down" || mode == "wall_press") {
        placementMode_ = std::string(mode);
        if (placementMode_ != "horizontal") {
            sawNonHorizontal_ = true;
        }
    }
}

void FluidBuoyancyEngine::SetSlopeDeg(double deg) noexcept {
    slopeDeg_ = Clamp(deg, 0.0, 45.0);
    if (slopeDeg_ >= 5.0) {
        sawNonHorizontal_ = true;
    }
}

void FluidBuoyancyEngine::SetHandForceN(double handN) noexcept {
    handForceN_ = Clamp(handN, 0.0, 50.0);
    if (handForceN_ > 0.1) {
        sawNonHorizontal_ = true;
    }
}

void FluidBuoyancyEngine::SetVesselShape(std::string_view shape) noexcept {
    if (shape == "wide_top") {
        vesselShape_ = "wide_top";
        vesselShapesSeenMask_ |= 1;
    } else if (shape == "cylinder") {
        vesselShape_ = "cylinder";
        vesselShapesSeenMask_ |= 2;
    } else if (shape == "narrow_tube") {
        vesselShape_ = "narrow_tube";
        vesselShapesSeenMask_ |= 4;
    }
}

void FluidBuoyancyEngine::SetLiquidDensityKgM3(double rho) noexcept {
    liquidDensityKgM3_ = Clamp(rho, 600.0, 1500.0);
}

void FluidBuoyancyEngine::SetDepthCm(double depthCm) noexcept {
    depthCm_ = Clamp(depthCm, 0.0, 50.0);
}

void FluidBuoyancyEngine::SetInnerPressureKpa(double pInKpa) noexcept {
    pInKpa_ = Clamp(pInKpa, 0.0, 120.0);
    if (std::fabs(pOutKpa_ - pInKpa_) >= 5.0) {
        sawPressureDiff_ = true;
    }
}

void FluidBuoyancyEngine::SetOuterPressureKpa(double pOutKpa) noexcept {
    pOutKpa_ = Clamp(pOutKpa, 0.0, 120.0);
    if (std::fabs(pOutKpa_ - pInKpa_) >= 5.0) {
        sawPressureDiff_ = true;
    }
}

void FluidBuoyancyEngine::SetCupSealed(bool sealed) noexcept {
    cupSealed_ = sealed;
    if (sealed) {
        sawPressureDiff_ = true;
    }
}

void FluidBuoyancyEngine::SetWinchDepthCm(double depthCm) noexcept {
    winchDepthCm_ = Clamp(depthCm, 0.0, 40.0);
    if (winchDepthCm_ > 0.5 && winchDepthCm_ < blockHeightCm_) {
        sawPartialDepth_ = true;
    } else if (winchDepthCm_ > blockHeightCm_ + 2.0) {
        sawSubmergedDeep_ = true;
    }
}

void FluidBuoyancyEngine::SetStoneDropped(bool dropped) noexcept {
    stoneDropped_ = dropped;
    if (dropped) {
        sawStoneDropped_ = true;
    }
}

void FluidBuoyancyEngine::CheckVisualGates(MisconceptionEngine* misconceptions) {
    if (sawNonHorizontal_) {
        sessionSnapshot_.SetVisualCheck("solid_pressure_normal_vs_weight", true, sessionSnapshot_.tickMs);
    }
    if (vesselShapesSeenMask_ == 7) {
        sessionSnapshot_.SetVisualCheck("liquid_vessels_equal_depth_checked", true, sessionSnapshot_.tickMs);
    }
    if (sawPressureDiff_) {
        sessionSnapshot_.SetVisualCheck("atmos_suction_pressure_diff", true, sessionSnapshot_.tickMs);
    }
    if (sawPartialDepth_ && sawSubmergedDeep_) {
        sessionSnapshot_.SetVisualCheck("buoyancy_submerged_plateau_checked", true, sessionSnapshot_.tickMs);
    }
    if (sawStoneDropped_) {
        sessionSnapshot_.SetVisualCheck("stone_boat_water_level_dropped", true, sessionSnapshot_.tickMs);
        sessionSnapshot_.SetVisualCheck("float_vs_sink_vdisp_compared", true, sessionSnapshot_.tickMs);
    }
    if (misconceptions != nullptr) {
        misconceptions->SyncVisualObservations(sessionSnapshot_.visualChecks);
        misconceptions->PopulateSnapshot(sessionSnapshot_);
    }
}

FluidBuoyancyState FluidBuoyancyEngine::BuildState() const {
    FluidBuoyancyState st;
    switch (labMode_) {
        case FluidLabMode::SolidPressure: st.subMode = "solid_pressure"; break;
        case FluidLabMode::LiquidVessels: st.subMode = "liquid_vessels"; break;
        case FluidLabMode::AtmosPressure: st.subMode = "atmos_pressure"; break;
        case FluidLabMode::BuoyancyDepth: st.subMode = "buoyancy_depth"; break;
        case FluidLabMode::FloatBoat: st.subMode = "float_boat"; break;
    }
    st.gravityNPerKg = g_;

    // 9.1 Solid pressure
    st.placementMode = placementMode_;
    st.massKg = massKg_;
    st.weightN = massKg_ * g_;
    st.slopeDeg = slopeDeg_;
    st.handForceN = handForceN_;
    if (placementMode_ == "inclined") {
        st.pressN = st.weightN * std::cos(slopeDeg_ * kPi / 180.0);
    } else if (placementMode_ == "pressed_down") {
        st.pressN = st.weightN + handForceN_;
    } else if (placementMode_ == "wall_press") {
        st.pressN = handForceN_;
    } else {
        st.pressN = st.weightN;
    }
    st.contactAreaM2 = contactAreaM2_;
    st.solidPressurePa = st.pressN / contactAreaM2_;
    st.spongeDepthMm = st.solidPressurePa * 0.001;

    // 9.2 Liquid pressure (strictly independent of vessel shape)
    st.vesselShape = vesselShape_;
    st.liquidDensityKgM3 = liquidDensityKgM3_;
    st.depthCm = depthCm_;
    const double hM = depthCm_ / 100.0;
    st.pressurePa = liquidDensityKgM3_ * g_ * hM;
    st.utubeDeltaHCm = (st.pressurePa / (kWaterDensityKgM3 * g_)) * 100.0;

    // 9.3 Atmospheric pressure & Torricelli column
    st.pOutKpa = pOutKpa_;
    st.pInKpa = pInKpa_;
    st.cupSealed = cupSealed_;
    st.deltaPKpa = cupSealed_ ? 0.0 : (pOutKpa_ - pInKpa_);
    const double pOutPa = pOutKpa_ * 1000.0;
    st.torricelliMmHg = (pOutPa / (kMercuryDensityKgM3 * g_)) * 1000.0;

    // 9.4 Buoyancy depth piecewise F_buoy(h)
    st.blockHeightCm = blockHeightCm_;
    st.blockAreaCm2 = blockAreaCm2_;
    const double blockVolM3 = (blockAreaCm2_ * 1e-4) * (blockHeightCm_ * 1e-2);
    st.blockVolumeL = blockVolM3 * 1000.0;
    st.winchDepthCm = winchDepthCm_;
    const double immersedH = Clamp(winchDepthCm_, 0.0, blockHeightCm_);
    const double vDispM3 = (blockAreaCm2_ * 1e-4) * (immersedH * 1e-2);
    st.vDispL = vDispM3 * 1000.0;
    st.fBuoyN = liquidDensityKgM3_ * g_ * vDispM3;
    st.gDispN = st.fBuoyN;
    st.springScaleN = std::max(0.0, (blockMassKg_ * g_) - st.fBuoyN);
    st.submerged = (winchDepthCm_ >= blockHeightCm_ - 1e-6);

    // 9.5 Float/sink & stone-in-boat
    st.stoneDropped = stoneDropped_;
    st.stoneMassKg = stoneMassKg_;
    st.stoneDensityKgM3 = stoneDensityKgM3_;
    const double boatVDispM3 = stoneMassKg_ / liquidDensityKgM3_;
    const double stoneVDispM3 = stoneMassKg_ / stoneDensityKgM3_;
    st.boatVDispL = boatVDispM3 * 1000.0;
    st.stoneVDispL = stoneVDispM3 * 1000.0;
    st.poolAreaM2 = poolAreaM2_;
    st.waterLevelDeltaMm = stoneDropped_
        ? ((stoneVDispM3 - boatVDispM3) / poolAreaM2_) * 1000.0
        : 0.0;
    st.ironVDispL = 1.2;
    st.corkVDispL = 0.01;
    return st;
}

LabDispatchResult FluidBuoyancyEngine::DispatchAction(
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
    } else if (action.controlId == "set_gravity") {
        SetGravityConstant(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_placement_mode") {
        SetPlacementMode(action.stringValue);
        res.accepted = true;
    } else if (action.controlId == "set_slope_deg") {
        SetSlopeDeg(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_hand_force_n") {
        SetHandForceN(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_vessel_shape") {
        SetVesselShape(action.stringValue);
        res.accepted = true;
    } else if (action.controlId == "set_liquid_density") {
        SetLiquidDensityKgM3(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_depth_cm") {
        SetDepthCm(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_p_in_kpa") {
        SetInnerPressureKpa(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_p_out_kpa") {
        SetOuterPressureKpa(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_cup_sealed") {
        SetCupSealed(action.numericValue >= 0.5 || action.stringValue == "true");
        res.accepted = true;
    } else if (action.controlId == "set_winch_depth_cm") {
        SetWinchDepthCm(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_stone_dropped") {
        SetStoneDropped(action.numericValue >= 0.5 || action.stringValue == "true");
        res.accepted = true;
    } else {
        res.errorMessage = "unknown FluidBuoyancyEngine control_id: " + action.controlId;
        return res;
    }

    sessionSnapshot_.PushAction(action);
    CheckVisualGates(misconceptions);
    sessionSnapshot_.domainState = BuildState();
    return res;
}

PhysicsSnapshot FluidBuoyancyEngine::Snapshot(const MisconceptionEngine* misconceptions) const {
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
