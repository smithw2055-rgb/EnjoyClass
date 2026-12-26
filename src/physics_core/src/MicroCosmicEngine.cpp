#include "enjoyclass/MicroCosmicEngine.hpp"

#include <algorithm>
#include <cmath>

namespace enjoyclass {

namespace {

double Clamp(double value, double lo, double hi) noexcept {
    return std::max(lo, std::min(hi, value));
}

std::string_view LabelForLogScale(double logScale) noexcept {
    if (logScale <= -14.0) return "atomic_nucleus_quark";
    if (logScale <= -9.0) return "water_molecule";
    if (logScale <= -7.0) return "virus_particle";
    if (logScale <= -5.5) return "red_blood_cell";
    if (logScale <= -4.0) return "dust_particle";
    if (logScale <= 6.0) return "macroscopic_world";
    if (logScale <= 12.0) return "solar_system";
    if (logScale <= 21.0) return "milky_way_galaxy";
    return "observable_universe";
}

} // namespace

MicroCosmicEngine::MicroCosmicEngine(MicroCosmicLabMode mode) : labMode_(mode) {
    Reset();
}

std::string_view MicroCosmicEngine::LabId() const noexcept {
    switch (labMode_) {
        case MicroCosmicLabMode::MoleculeZoom: return "ch10_molecule_zoom";
        case MicroCosmicLabMode::Electrostatic: return "ch10_electrostatic";
        case MicroCosmicLabMode::AtomStructure: return "bench_219";
        case MicroCosmicLabMode::SolarSystem: return "bench_220";
        case MicroCosmicLabMode::UniverseScale: return "bench_221";
    }
    return "ch10_molecule_zoom";
}

void MicroCosmicEngine::SetLabMode(MicroCosmicLabMode mode) noexcept {
    labMode_ = mode;
    sessionSnapshot_.labId = std::string(LabId());
    if (mode == MicroCosmicLabMode::AtomStructure) {
        logScale_ = -15.0;
    } else if (mode == MicroCosmicLabMode::SolarSystem) {
        logScale_ = 11.0;
    } else if (mode == MicroCosmicLabMode::UniverseScale) {
        logScale_ = 22.0;
    }
    sessionSnapshot_.domainState = BuildState();
}

void MicroCosmicEngine::Reset() {
    logScale_ = -5.0;
    airflowOn_ = true;
    waterTempC_ = 20.0;
    rubPair_ = "glass_silk";
    rubCount_ = 0;
    rodDistCm_ = 10.0;
    electroscopeInitCharge_ = 0;
    sawMolecularScale_ = false;
    sawAirflowOff_ = false;
    sawRubLedger_ = false;
    sawNearInduction_ = false;

    sessionSnapshot_.ResetSession();
    sessionSnapshot_.chapterId = std::string(ChapterId());
    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildState();
}

void MicroCosmicEngine::SetLogScale(double logScale) noexcept {
    logScale_ = Clamp(logScale, -15.0, 26.0);
    if (logScale_ <= -9.0) {
        sawMolecularScale_ = true;
    }
}

void MicroCosmicEngine::SetAirflowOn(bool on) noexcept {
    airflowOn_ = on;
    if (!on) {
        sawAirflowOff_ = true;
    }
}

void MicroCosmicEngine::SetWaterTempC(double tempC) noexcept {
    waterTempC_ = Clamp(tempC, 0.0, 100.0);
}

void MicroCosmicEngine::SetRubPair(std::string_view pair) noexcept {
    if (pair == "glass_silk" || pair == "rubber_fur") {
        rubPair_ = std::string(pair);
    }
}

void MicroCosmicEngine::SetRubCount(int count) noexcept {
    rubCount_ = std::max(0, std::min(20, count));
    if (rubCount_ >= 1) {
        sawRubLedger_ = true;
    }
}

void MicroCosmicEngine::SetRodDistCm(double distCm) noexcept {
    rodDistCm_ = Clamp(distCm, 1.0, 20.0);
    if (rodDistCm_ <= 4.0 && rubCount_ >= 1) {
        sawNearInduction_ = true;
    }
}

void MicroCosmicEngine::SetElectroscopeInitCharge(int chargeUnits) noexcept {
    electroscopeInitCharge_ = std::max(-1000, std::min(1000, chargeUnits));
}

double MicroCosmicEngine::EvalDiffusionRateFactor() const noexcept {
    // Monotonic thermal diffusion speed scaling relative to 20 C baseline.
    return 0.4 + (waterTempC_ / 20.0) * 0.6;
}

void MicroCosmicEngine::EvalMolecularForcePair(double rOverR0, double& outAttraction, double& outRepulsion) noexcept {
    const double r = Clamp(rOverR0, 0.5, 4.0);
    // Lennard-Jones-inspired dimensionless attraction (1/r^7) and repulsion (1/r^13):
    // Both strictly coexist (> 0), balance at r = 1.0, repulsion dominates for r < 1, attraction for r > 1.
    outAttraction = 1.0 / std::pow(r, 7.0);
    outRepulsion = 1.0 / std::pow(r, 13.0);
}

double MicroCosmicEngine::EvalElectroscopeLeafDeg(bool rodContacted) const noexcept {
    const int xfer = rubCount_ * kElectronsPerRub;
    const int rodCharge = (rubPair_ == "glass_silk") ? +xfer : -xfer;
    const int netScopeCharge = rodContacted ? (electroscopeInitCharge_ + rodCharge) : electroscopeInitCharge_;
    return Clamp(std::fabs(static_cast<double>(netScopeCharge)) * 0.06, 0.0, 65.0);
}

void MicroCosmicEngine::CheckVisualGates(MisconceptionEngine* misconceptions) {
    if (sawMolecularScale_ && sawAirflowOff_) {
        sessionSnapshot_.SetVisualCheck("dust_molecule_scale_and_still_air", true, sessionSnapshot_.tickMs);
    }
    if (sawRubLedger_) {
        sessionSnapshot_.SetVisualCheck("electron_transfer_ledger_checked", true, sessionSnapshot_.tickMs);
    }
    if (sawNearInduction_) {
        sessionSnapshot_.SetVisualCheck("induction_paper_polarization_seen", true, sessionSnapshot_.tickMs);
    }
    if (misconceptions != nullptr) {
        misconceptions->SyncVisualObservations(sessionSnapshot_.visualChecks);
        misconceptions->PopulateSnapshot(sessionSnapshot_);
    }
}

MicroCosmicState MicroCosmicEngine::BuildState() const {
    MicroCosmicState st;
    switch (labMode_) {
        case MicroCosmicLabMode::MoleculeZoom: st.subMode = "molecule_zoom"; break;
        case MicroCosmicLabMode::Electrostatic: st.subMode = "electrostatic"; break;
        case MicroCosmicLabMode::AtomStructure: st.subMode = "atom_structure"; break;
        case MicroCosmicLabMode::SolarSystem: st.subMode = "solar_system"; break;
        case MicroCosmicLabMode::UniverseScale: st.subMode = "universe_scale"; break;
    }
    st.logScale = logScale_;
    st.scaleLabel = std::string(LabelForLogScale(logScale_));
    st.airflowOn = airflowOn_;
    st.dustSettling = (logScale_ >= -6.0 && !airflowOn_);
    st.brownianVisible = (logScale_ <= -8.5);

    st.rubPair = rubPair_;
    st.rubCount = rubCount_;
    st.totalProtons = kInitialTotalProtons;
    st.totalElectrons = kInitialTotalElectrons; // Strictly conserved!
    st.transferredElectrons = rubCount_ * kElectronsPerRub;
    if (rubPair_ == "glass_silk") {
        st.rodNetCharge = +st.transferredElectrons;   // Glass rod loses electrons -> positive
        st.clothNetCharge = -st.transferredElectrons; // Silk gains electrons -> negative
    } else {
        st.rodNetCharge = -st.transferredElectrons;   // Rubber rod gains electrons -> negative
        st.clothNetCharge = +st.transferredElectrons; // Fur loses electrons -> positive
    }
    st.rodDistCm = rodDistCm_;
    const bool polarized = (rubCount_ > 0 && rodDistCm_ <= 5.0);
    st.paperAttracted = polarized;
    if (!polarized) {
        st.paperNearCharge = "neutral";
    } else {
        st.paperNearCharge = (st.rodNetCharge > 0) ? "negative" : "positive";
    }
    return st;
}

LabDispatchResult MicroCosmicEngine::DispatchAction(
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
    } else if (action.controlId == "set_log_scale") {
        SetLogScale(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_airflow") {
        SetAirflowOn(action.numericValue >= 0.5 && action.stringValue != "false");
        res.accepted = true;
    } else if (action.controlId == "set_water_temp_c") {
        SetWaterTempC(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_rub_pair") {
        SetRubPair(action.stringValue);
        res.accepted = true;
    } else if (action.controlId == "set_rub_count") {
        SetRubCount(static_cast<int>(std::lround(action.numericValue)));
        res.accepted = true;
    } else if (action.controlId == "set_rod_dist_cm") {
        SetRodDistCm(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_electroscope_charge") {
        SetElectroscopeInitCharge(static_cast<int>(std::lround(action.numericValue)));
        res.accepted = true;
    } else {
        res.errorMessage = "unknown MicroCosmicEngine control_id: " + action.controlId;
        return res;
    }

    sessionSnapshot_.PushAction(action);
    CheckVisualGates(misconceptions);
    sessionSnapshot_.domainState = BuildState();
    return res;
}

PhysicsSnapshot MicroCosmicEngine::Snapshot(const MisconceptionEngine* misconceptions) const {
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
