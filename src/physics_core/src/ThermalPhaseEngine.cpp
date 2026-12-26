#include "enjoyclass/ThermalPhaseEngine.hpp"

#include <algorithm>
#include <cmath>

namespace enjoyclass {

namespace {

constexpr double kMinHeatPowerW = 0.0;
constexpr double kMaxHeatPowerW = 150.0;
constexpr double kSolidHeatCapacityJPerC = 200.0;
constexpr double kLiquidHeatCapacityJPerC = 400.0; // c_water ≈ 2 * c_ice (AB slope ~2x CD slope)
constexpr double kCrystalLatentHeatJ = 2000.0;
constexpr double kParaffinHeatCapacityJPerC = 140.0;
constexpr double kThermalConductanceWPerC = 4.5;
// Clausius-Clapeyron constant for water: R / dH_vap ≈ 8.314 / 40660 (1/K)
constexpr double kWaterClausiusKInv = 2.04476e-4;
constexpr double kBoilingStdK = 373.15;

double Clamp(double value, double lo, double hi) noexcept {
    return std::max(lo, std::min(hi, value));
}

std::string_view SubstanceName(ThermalSubstance s) noexcept {
    switch (s) {
        case ThermalSubstance::Ice: return "ice";
        case ThermalSubstance::Hypo: return "hypo";
        case ThermalSubstance::Paraffin: return "paraffin";
    }
    return "ice";
}

bool ParseSubstance(std::string_view name, ThermalSubstance& out) noexcept {
    if (name == "ice") {
        out = ThermalSubstance::Ice;
        return true;
    }
    if (name == "hypo") {
        out = ThermalSubstance::Hypo;
        return true;
    }
    if (name == "paraffin") {
        out = ThermalSubstance::Paraffin;
        return true;
    }
    return false;
}

std::string_view SubModeName(ThermalLabMode mode) noexcept {
    switch (mode) {
        case ThermalLabMode::CrystalMelt: return "crystal_melt";
        case ThermalLabMode::DoubleCup: return "double_cup";
        case ThermalLabMode::WhiteGas: return "white_gas";
    }
    return "crystal_melt";
}

std::string_view SceneName(WhiteGasScene scene) noexcept {
    return (scene == WhiteGasScene::Popsicle) ? "popsicle" : "kettle";
}

std::string_view ZoneName(MagnifierZone zone) noexcept {
    return (zone == MagnifierZone::ZoneBCloud) ? "zone_b_cloud" : "zone_a_gap";
}

} // namespace

ThermalPhaseEngine::ThermalPhaseEngine(ThermalLabMode mode) : labMode_(mode) {
    Reset();
}

std::string_view ThermalPhaseEngine::LabId() const noexcept {
    switch (labMode_) {
        case ThermalLabMode::CrystalMelt: return "ch04_crystal_melt";
        case ThermalLabMode::DoubleCup: return "ch04_double_cup";
        case ThermalLabMode::WhiteGas: return "ch04_white_gas";
    }
    return "ch04_crystal_melt";
}

void ThermalPhaseEngine::SetLabMode(ThermalLabMode mode) noexcept {
    labMode_ = mode;
    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildThermalState();
}

void ThermalPhaseEngine::ResetMeltingStateForSubstance() noexcept {
    elapsedSec_ = 0.0;
    latticePotentialRatio_ = 0.0;
    observedPlateau_ = false;
    switch (substance_) {
        case ThermalSubstance::Ice:
            tempC_ = -10.0;
            break;
        case ThermalSubstance::Hypo:
            tempC_ = 38.0;
            break;
        case ThermalSubstance::Paraffin:
            tempC_ = 35.0;
            break;
    }
}

void ThermalPhaseEngine::Reset() {
    substance_ = ThermalSubstance::Ice;
    heatInputW_ = kDefaultHeatPowerW;
    heaterOn_ = true;
    ResetMeltingStateForSubstance();

    outerTempC_ = 100.0;
    innerTempC_ = 100.0;
    pressureKpa_ = kStdAtmKpa;

    whiteGasScene_ = WhiteGasScene::Kettle;
    roomTempC_ = 22.0;
    magnifierZone_ = MagnifierZone::ZoneAGap;
    inspectedZoneA_ = true;
    inspectedZoneB_ = false;

    sessionSnapshot_.ResetSession();
    sessionSnapshot_.chapterId = std::string(ChapterId());
    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildThermalState();
}

bool ThermalPhaseEngine::IsCrystalline(ThermalSubstance substance) noexcept {
    return substance != ThermalSubstance::Paraffin;
}

double ThermalPhaseEngine::MeltingPointC(ThermalSubstance substance) noexcept {
    switch (substance) {
        case ThermalSubstance::Ice: return 0.0;
        case ThermalSubstance::Hypo: return 48.0;
        case ThermalSubstance::Paraffin: return 55.0; // Nominal softening midpoint (no fixed plateau)
    }
    return 0.0;
}

void ThermalPhaseEngine::SetSubstance(ThermalSubstance substance) noexcept {
    substance_ = substance;
    ResetMeltingStateForSubstance();
}

void ThermalPhaseEngine::SetHeatPower(double watts) noexcept {
    heatInputW_ = Clamp(watts, kMinHeatPowerW, kMaxHeatPowerW);
}

void ThermalPhaseEngine::AdvanceTime(double dtSec) noexcept {
    const double dt = std::max(0.0, dtSec);
    if (dt <= 0.0) {
        return;
    }
    elapsedSec_ += dt;
    if (!heaterOn_ || heatInputW_ <= 0.0) {
        return;
    }

    double energyJ = heatInputW_ * dt;
    const double bathBpC = ComputeBoilingPointC(pressureKpa_);
    if (!IsCrystalline(substance_)) {
        // Amorphous paraffin: continuous softening and monotonic temperature rise, no plateau.
        tempC_ = std::min(bathBpC, tempC_ + energyJ / kParaffinHeatCapacityJPerC);
        latticePotentialRatio_ = Clamp((tempC_ - 45.0) / 25.0, 0.0, 1.0);
        return;
    }

    const double mp = MeltingPointC(substance_);
    // Segment 1 (AB): Solid warming up to melting point.
    if (tempC_ < mp && latticePotentialRatio_ <= 0.0) {
        const double neededToMp = (mp - tempC_) * kSolidHeatCapacityJPerC;
        if (energyJ < neededToMp) {
            tempC_ += energyJ / kSolidHeatCapacityJPerC;
            return;
        }
        tempC_ = mp;
        energyJ -= neededToMp;
    }

    // Segment 2 (BC): Isothermal crystal melting plateau — temperature strictly locked!
    if (latticePotentialRatio_ < 1.0 && energyJ > 0.0) {
        const double neededToMelt = (1.0 - latticePotentialRatio_) * kCrystalLatentHeatJ;
        if (energyJ < neededToMelt) {
            latticePotentialRatio_ += energyJ / kCrystalLatentHeatJ;
            tempC_ = mp;
            observedPlateau_ = true;
            return;
        }
        latticePotentialRatio_ = 1.0;
        tempC_ = mp;
        observedPlateau_ = true;
        energyJ -= neededToMelt;
    }

    // Segment 3 (CD): Liquid warming capped at boiling point for current pressure.
    if (energyJ > 0.0) {
        tempC_ = std::min(bathBpC, tempC_ + energyJ / kLiquidHeatCapacityJPerC);
    }
}

std::vector<ThermalCurvePoint> ThermalPhaseEngine::SampleMeltingCurve(
    ThermalSubstance substance,
    double heatInputW,
    double durationSec,
    std::size_t sampleCount) {
    if (sampleCount < 2u) {
        sampleCount = 2u;
    }
    const double span = std::max(1.0, durationSec);
    const double dt = span / static_cast<double>(sampleCount - 1u);

    ThermalPhaseEngine sim(ThermalLabMode::CrystalMelt);
    sim.SetSubstance(substance);
    sim.SetHeatPower(heatInputW);
    sim.SetHeaterOn(true);

    std::vector<ThermalCurvePoint> pts;
    pts.reserve(sampleCount);
    for (std::size_t i = 0u; i < sampleCount; ++i) {
        if (i > 0u) {
            sim.AdvanceTime(dt);
        }
        const bool inPlateau = IsCrystalline(substance) &&
                               (sim.latticePotentialRatio_ > 0.0 && sim.latticePotentialRatio_ < 1.0);
        pts.push_back(ThermalCurvePoint{
            sim.elapsedSec_,
            sim.tempC_,
            sim.latticePotentialRatio_,
            inPlateau,
        });
    }
    return pts;
}

double ThermalPhaseEngine::ComputeBoilingPointC(double pressureKpa) noexcept {
    const double p = Clamp(pressureKpa, kMinPressureKpa, kMaxPressureKpa);
    const double invT = (1.0 / kBoilingStdK) - kWaterClausiusKInv * std::log(p / kStdAtmKpa);
    if (invT <= 1e-6) {
        return 120.0;
    }
    return (1.0 / invT) - 273.15;
}

DoubleCupResult ThermalPhaseEngine::EvaluateDoubleCup(
    double outerTempC,
    double innerTempC,
    double pressureKpa) noexcept {
    DoubleCupResult res;
    res.outerTempC = Clamp(outerTempC, 0.0, 130.0);
    res.pressureKpa = Clamp(pressureKpa, kMinPressureKpa, kMaxPressureKpa);
    res.innerBoilingPointC = ComputeBoilingPointC(res.pressureKpa);
    res.innerTempC = Clamp(innerTempC, 0.0, res.innerBoilingPointC);
    res.deltaTC = res.outerTempC - res.innerTempC;
    res.heatFluxW = (res.deltaTC > 0.0) ? (res.deltaTC * kThermalConductanceWPerC) : 0.0;
    // Boiling requires BOTH reaching boiling point AND continuous net heat absorption (deltaT > 0).
    res.innerBoiling = (res.innerTempC >= res.innerBoilingPointC - 0.02) && (res.heatFluxW > 0.1);
    return res;
}

void ThermalPhaseEngine::ConfigureDoubleCup(
    double outerTempC,
    double innerTempC,
    double pressureKpa) noexcept {
    outerTempC_ = Clamp(outerTempC, 0.0, 130.0);
    innerTempC_ = Clamp(innerTempC, 0.0, 130.0);
    pressureKpa_ = Clamp(pressureKpa, kMinPressureKpa, kMaxPressureKpa);
}

DoubleCupResult ThermalPhaseEngine::CurrentDoubleCup() const noexcept {
    return EvaluateDoubleCup(outerTempC_, innerTempC_, pressureKpa_);
}

WhiteGasResult ThermalPhaseEngine::EvaluateWhiteGas(
    WhiteGasScene scene,
    double roomTempC,
    MagnifierZone zone) noexcept {
    WhiteGasResult res;
    res.scene = scene;
    res.roomTempC = Clamp(roomTempC, 0.0, 40.0);
    res.magnifierZone = zone;

    if (scene == WhiteGasScene::Kettle) {
        res.flowDirectionCode = "upward";
        if (zone == MagnifierZone::ZoneAGap) {
            res.phaseCode = "vapor";
            res.particleStateCode = "invisible_vapor_molecules";
            res.isVisibleWhiteGas = false;
            res.dropletDensityNorm = 0.0;
        } else {
            res.phaseCode = "condensed_droplets";
            res.particleStateCode = "condensed_liquid_droplets";
            res.isVisibleWhiteGas = true;
            // Cooler room air causes stronger condensation visibility.
            res.dropletDensityNorm = Clamp((42.0 - res.roomTempC) / 42.0, 0.15, 1.0);
        }
    } else {
        // Popsicle scene: ambient warm vapor condenses near cold popsicle and sinks downward.
        res.flowDirectionCode = "downward";
        if (zone == MagnifierZone::ZoneAGap) {
            res.phaseCode = "vapor";
            res.particleStateCode = "ambient_warm_vapor_molecules";
            res.isVisibleWhiteGas = false;
            res.dropletDensityNorm = 0.0;
        } else {
            res.phaseCode = "condensed_droplets";
            res.particleStateCode = "condensed_liquid_droplets";
            res.isVisibleWhiteGas = true;
            // Warmer summer air holds more water vapor -> denser white gas around popsicle.
            res.dropletDensityNorm = Clamp((res.roomTempC + 5.0) / 45.0, 0.15, 1.0);
        }
    }
    return res;
}

void ThermalPhaseEngine::ConfigureWhiteGas(
    WhiteGasScene scene,
    double roomTempC,
    MagnifierZone zone) noexcept {
    whiteGasScene_ = scene;
    roomTempC_ = Clamp(roomTempC, 0.0, 40.0);
    magnifierZone_ = zone;
}

WhiteGasResult ThermalPhaseEngine::CurrentWhiteGas() const noexcept {
    return EvaluateWhiteGas(whiteGasScene_, roomTempC_, magnifierZone_);
}

ThermalState ThermalPhaseEngine::BuildThermalState() const {
    ThermalState s;
    s.subMode = std::string(SubModeName(labMode_));

    if (labMode_ == ThermalLabMode::CrystalMelt) {
        s.substance = std::string(SubstanceName(substance_));
        s.isCrystalline = IsCrystalline(substance_);
        s.tempC = tempC_;
        s.meltingPointC = MeltingPointC(substance_);
        s.boilingPointC = 100.0;
        s.heatInputW = heaterOn_ ? heatInputW_ : 0.0;
        s.heaterOn = heaterOn_;
        s.latticePotentialRatio = latticePotentialRatio_;
        s.elapsedSec = elapsedSec_;
        if (s.isCrystalline) {
            if (latticePotentialRatio_ <= 0.0 && tempC_ < s.meltingPointC) {
                s.phase = "solid";
                s.kineticBarLocked = false;
            } else if (latticePotentialRatio_ < 1.0) {
                s.phase = "solid_liquid";
                s.kineticBarLocked = true;
            } else {
                s.phase = "liquid";
                s.kineticBarLocked = false;
            }
        } else {
            s.phase = (tempC_ < 45.0) ? "solid" : ((tempC_ < 65.0) ? "softening" : "liquid");
            s.kineticBarLocked = false;
        }
    } else if (labMode_ == ThermalLabMode::DoubleCup) {
        const DoubleCupResult dc = CurrentDoubleCup();
        s.substance = "water";
        s.isCrystalline = false;
        s.tempC = dc.innerTempC;
        s.meltingPointC = 0.0;
        s.boilingPointC = dc.innerBoilingPointC;
        s.phase = dc.innerBoiling ? "boiling" : "liquid";
        s.heatInputW = dc.heatFluxW;
        s.heaterOn = true;
        s.outerTempC = dc.outerTempC;
        s.innerTempC = dc.innerTempC;
        s.deltaTC = dc.deltaTC;
        s.heatFluxW = dc.heatFluxW;
        s.pressureKpa = dc.pressureKpa;
        s.innerBoiling = dc.innerBoiling;
    } else {
        const WhiteGasResult wg = CurrentWhiteGas();
        s.substance = "water";
        s.isCrystalline = false;
        s.tempC = (whiteGasScene_ == WhiteGasScene::Kettle) ? 100.0 : -5.0;
        s.meltingPointC = 0.0;
        s.boilingPointC = 100.0;
        s.phase = std::string(wg.phaseCode);
        s.whiteGasScene = std::string(SceneName(whiteGasScene_));
        s.roomTempC = wg.roomTempC;
        s.magnifierZone = std::string(ZoneName(magnifierZone_));
        s.particleState = std::string(wg.particleStateCode);
        s.flowDirection = std::string(wg.flowDirectionCode);
    }

    return s;
}

LabDispatchResult ThermalPhaseEngine::DispatchAction(
    const ActionEvent& action,
    MisconceptionEngine* misconceptions) {
    LabDispatchResult res;
    sessionSnapshot_.tickMs = action.timestampMs;

    if (action.eventType == "lock_prediction" || action.controlId == "prediction") {
        if (!sessionSnapshot_.LockPrediction(action.stringValue)) {
            res.accepted = false;
            res.errorMessage = "prediction already locked or empty";
            return res;
        }
        sessionSnapshot_.PushAction(action);
        if (misconceptions != nullptr) {
            if (const auto tag = misconceptions->OnPredictionLocked(action.stringValue); tag.has_value()) {
                res.newlyTriggeredTags.push_back(*tag);
            }
        }
        sessionSnapshot_.stage = InquiryStage::HandsOnInquiry;
        res.accepted = true;
    } else if (labMode_ == ThermalLabMode::CrystalMelt) {
        if (action.controlId == "set_substance") {
            ThermalSubstance parsed = ThermalSubstance::Ice;
            if (!ParseSubstance(action.stringValue, parsed)) {
                res.accepted = false;
                res.errorMessage = "invalid thermal substance";
                return res;
            }
            SetSubstance(parsed);
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "set_heat_power_w") {
            SetHeatPower(action.numericValue);
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "toggle_heater") {
            heaterOn_ = (action.stringValue == "on") || (action.numericValue > 0.5);
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "advance_time_s") {
            AdvanceTime(action.numericValue);
            sessionSnapshot_.PushAction(action);
            if (observedPlateau_) {
                sessionSnapshot_.SetVisualCheck("bc_plateau_energy_inspected", true, action.timestampMs);
                sessionSnapshot_.stage = InquiryStage::MicroModelView;
            }
            res.accepted = true;
        } else if (action.controlId == "set_time_s") {
            const double targetSec = std::max(0.0, action.numericValue);
            ResetMeltingStateForSubstance();
            AdvanceTime(targetSec);
            sessionSnapshot_.PushAction(action);
            if (observedPlateau_) {
                sessionSnapshot_.SetVisualCheck("bc_plateau_energy_inspected", true, action.timestampMs);
                sessionSnapshot_.stage = InquiryStage::MicroModelView;
            }
            res.accepted = true;
        } else if (action.controlId == "inspect_energy_bars") {
            sessionSnapshot_.PushAction(action);
            if (observedPlateau_ || (IsCrystalline(substance_) && latticePotentialRatio_ > 0.0)) {
                sessionSnapshot_.SetVisualCheck("bc_plateau_energy_inspected", true, action.timestampMs);
            }
            sessionSnapshot_.stage = InquiryStage::MicroModelView;
            res.accepted = true;
        } else {
            res.accepted = false;
            res.errorMessage = "unhandled ch04_crystal_melt control_id";
            return res;
        }
    } else if (labMode_ == ThermalLabMode::DoubleCup) {
        if (action.controlId == "set_outer_temp_c") {
            outerTempC_ = Clamp(action.numericValue, 0.0, 130.0);
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "set_inner_temp_c") {
            innerTempC_ = Clamp(action.numericValue, 0.0, 130.0);
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "set_pressure_kpa") {
            pressureKpa_ = Clamp(action.numericValue, kMinPressureKpa, kMaxPressureKpa);
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "inspect_heat_flux") {
            sessionSnapshot_.PushAction(action);
            sessionSnapshot_.stage = InquiryStage::MicroModelView;
            res.accepted = true;
        } else {
            res.accepted = false;
            res.errorMessage = "unhandled ch04_double_cup control_id";
            return res;
        }

        const DoubleCupResult dc = CurrentDoubleCup();
        if (std::fabs(dc.deltaTC) <= 0.1 && !dc.innerBoiling) {
            sessionSnapshot_.SetVisualCheck("zero_delta_t_flux_observed", true, action.timestampMs);
        }
        if (dc.innerBoiling && pressureKpa_ < 95.0) {
            sessionSnapshot_.SetVisualCheck("depressurized_reboil_observed", true, action.timestampMs);
        }
    } else {
        // WhiteGas mode
        if (action.controlId == "set_white_gas_scene") {
            if (action.stringValue != "kettle" && action.stringValue != "popsicle") {
                res.accepted = false;
                res.errorMessage = "invalid white_gas_scene";
                return res;
            }
            whiteGasScene_ = (action.stringValue == "popsicle")
                ? WhiteGasScene::Popsicle
                : WhiteGasScene::Kettle;
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "set_room_temp_c") {
            roomTempC_ = Clamp(action.numericValue, 0.0, 40.0);
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "magnifier_zone") {
            if (action.stringValue == "zone_a_gap") {
                magnifierZone_ = MagnifierZone::ZoneAGap;
                inspectedZoneA_ = true;
            } else if (action.stringValue == "zone_b_cloud") {
                magnifierZone_ = MagnifierZone::ZoneBCloud;
                inspectedZoneB_ = true;
            } else {
                res.accepted = false;
                res.errorMessage = "invalid magnifier_zone";
                return res;
            }
            sessionSnapshot_.PushAction(action);
            if (inspectedZoneA_ && inspectedZoneB_) {
                sessionSnapshot_.SetVisualCheck("kettle_gap_magnified", true, action.timestampMs);
                sessionSnapshot_.stage = InquiryStage::MicroModelView;
            }
            res.accepted = true;
        } else {
            res.accepted = false;
            res.errorMessage = "unhandled ch04_white_gas control_id";
            return res;
        }
    }

    if (sessionSnapshot_.stage == InquiryStage::CognitiveConflict) {
        sessionSnapshot_.stage = InquiryStage::HandsOnInquiry;
    }
    if (misconceptions != nullptr) {
        misconceptions->SyncVisualObservations(sessionSnapshot_.visualChecks);
    }

    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildThermalState();
    if (misconceptions != nullptr) {
        misconceptions->PopulateSnapshot(sessionSnapshot_);
    }
    return res;
}

PhysicsSnapshot ThermalPhaseEngine::Snapshot(const MisconceptionEngine* misconceptions) const {
    PhysicsSnapshot out = sessionSnapshot_;
    out.chapterId = std::string(ChapterId());
    out.labId = std::string(LabId());
    out.domainState = BuildThermalState();
    if (misconceptions != nullptr) {
        misconceptions->PopulateSnapshot(out);
    }
    return out;
}

std::string ThermalPhaseEngine::BuildCompactSnapshotJson(
    InquiryStage stage,
    MisconceptionTag activeTag) const {
    PhysicsSnapshotBuilder builder;
    if (labMode_ == ThermalLabMode::CrystalMelt) {
        return builder
            .SetContext(4u, 1u, stage, MisconceptionEngine::TagCode(activeTag))
            .AddString("substance", SubstanceName(substance_))
            .AddBool("crystal", IsCrystalline(substance_))
            .AddNumber("temp_c", tempC_, 1)
            .AddNumber("lattice", latticePotentialRatio_, 2)
            .AddBool("heater", heaterOn_)
            .BuildJson();
    }
    if (labMode_ == ThermalLabMode::DoubleCup) {
        const DoubleCupResult dc = CurrentDoubleCup();
        return builder
            .SetContext(4u, 2u, stage, MisconceptionEngine::TagCode(activeTag))
            .AddNumber("outer_c", dc.outerTempC, 1)
            .AddNumber("inner_c", dc.innerTempC, 1)
            .AddNumber("delta_t", dc.deltaTC, 1)
            .AddNumber("p_kpa", dc.pressureKpa, 1)
            .AddBool("boil", dc.innerBoiling)
            .BuildJson();
    }
    const WhiteGasResult wg = CurrentWhiteGas();
    return builder
        .SetContext(4u, 3u, stage, MisconceptionEngine::TagCode(activeTag))
        .AddString("scene", SceneName(whiteGasScene_))
        .AddString("zone", ZoneName(magnifierZone_))
        .AddString("phase", wg.phaseCode)
        .AddString("flow", wg.flowDirectionCode)
        .BuildJson();
}

} // namespace enjoyclass
