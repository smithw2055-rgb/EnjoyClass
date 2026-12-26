#include "enjoyclass/MechanicsEngine.hpp"

#include <algorithm>
#include <cmath>

namespace enjoyclass {

namespace {

constexpr double kPi = 3.14159265358979323846;

double Clamp(double value, double lo, double hi) noexcept {
    return std::max(lo, std::min(hi, value));
}

} // namespace

MechanicsEngine::MechanicsEngine(MechanicsLabMode mode) : labMode_(mode) {
    Reset();
}

std::string_view MechanicsEngine::ChapterId() const noexcept {
    switch (labMode_) {
        case MechanicsLabMode::ElasticSpring:
        case MechanicsLabMode::GravitySlope:
        case MechanicsLabMode::FrictionBench:
        case MechanicsLabMode::InteractionPair:
            return "g8b_ch07";
        case MechanicsLabMode::BalancePair:
        case MechanicsLabMode::GalileoTrack:
        case MechanicsLabMode::InertiaBrake:
            return "g8b_ch08";
    }
    return "g8b_ch07";
}

std::string_view MechanicsEngine::LabId() const noexcept {
    switch (labMode_) {
        case MechanicsLabMode::ElasticSpring: return "bench_205";
        case MechanicsLabMode::GravitySlope: return "ch07_gravity_slope";
        case MechanicsLabMode::FrictionBench: return "ch07_friction_bench";
        case MechanicsLabMode::InteractionPair: return "bench_208";
        case MechanicsLabMode::BalancePair: return "ch08_balance_pair";
        case MechanicsLabMode::GalileoTrack: return "ch08_galileo_track";
        case MechanicsLabMode::InertiaBrake: return "ch08_inertia_brake";
    }
    return "ch07_gravity_slope";
}

void MechanicsEngine::SetLabMode(MechanicsLabMode mode) noexcept {
    labMode_ = mode;
    sessionSnapshot_.chapterId = std::string(ChapterId());
    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildState();
}

void MechanicsEngine::Reset() {
    g_ = kDefaultG;
    massKg_ = 2.0;
    springK_ = 100.0;
    springPullN_ = 0.0;
    bothEndsPullMode_ = false;
    slopeDeg_ = 30.0;
    mu_ = (labMode_ == MechanicsLabMode::GalileoTrack) ? 0.4 : 0.25;
    pullN_ = 0.0;
    walkPushMode_ = false;
    pullBoardMode_ = false;
    contactAreaSideways_ = false;
    tablePresent_ = true;
    sameBodyHighlight_ = true;
    cardboardTwistDeg_ = 0.0;
    cardboardCut_ = false;
    v0Ms_ = 4.0;
    brakeForceN_ = 10.0;
    refMassKg_ = 1.0;
    refV0Ms_ = 4.0;

    sawSlopeChange_ = false;
    sawZeroMu_ = false;
    sawSlidingAccel_ = false;
    sawWalkOrIce_ = false;
    sawTableRemoved_ = false;
    sawBrakeCompare_ = false;

    sessionSnapshot_.ResetSession();
    sessionSnapshot_.chapterId = std::string(ChapterId());
    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildState();
}

void MechanicsEngine::SetGravityConstant(double g) noexcept {
    g_ = (std::fabs(g - 9.8) < 0.05) ? 9.8 : kDefaultG;
}

void MechanicsEngine::SetMassKg(double massKg) noexcept {
    massKg_ = Clamp(massKg, 0.5, 10.0);
}

void MechanicsEngine::SetSlopeDeg(double deg) noexcept {
    slopeDeg_ = Clamp(deg, 0.0, 45.0);
    if (slopeDeg_ >= 10.0) {
        sawSlopeChange_ = true;
    }
}

void MechanicsEngine::SetMu(double mu) noexcept {
    mu_ = Clamp(mu, 0.0, 0.8);
    if (mu_ <= 0.001) {
        sawZeroMu_ = true;
        sawWalkOrIce_ = true;
    }
}

void MechanicsEngine::SetPullForceN(double pullN) noexcept {
    pullN_ = Clamp(pullN, 0.0, 30.0);
    const double fMax = mu_ * massKg_ * g_;
    if (pullN_ > fMax + 0.5) {
        sawSlidingAccel_ = true;
    }
}

void MechanicsEngine::SetWalkPushMode(bool enabled) noexcept {
    walkPushMode_ = enabled;
    if (enabled) {
        sawWalkOrIce_ = true;
    }
}

void MechanicsEngine::SetPullBoardMode(bool enabled) noexcept {
    pullBoardMode_ = enabled;
    if (enabled) {
        sawSlidingAccel_ = true;
    }
}

void MechanicsEngine::SetContactAreaSideways(bool sideways) noexcept {
    contactAreaSideways_ = sideways;
}

void MechanicsEngine::SetTablePresent(bool present) noexcept {
    tablePresent_ = present;
    if (!present) {
        sawTableRemoved_ = true;
    }
}

void MechanicsEngine::SetSameBodyHighlight(bool sameBody) noexcept {
    sameBodyHighlight_ = sameBody;
}

void MechanicsEngine::SetCardboardTwistDeg(double deg) noexcept {
    cardboardTwistDeg_ = Clamp(deg, -60.0, 60.0);
}

void MechanicsEngine::SetCardboardCut(bool cut) noexcept {
    cardboardCut_ = cut;
    if (cut) {
        sawTableRemoved_ = true;
    }
}

void MechanicsEngine::SetV0Ms(double v0Ms) noexcept {
    v0Ms_ = Clamp(v0Ms, 0.5, 20.0);
    sawBrakeCompare_ = true;
}

void MechanicsEngine::SetBrakeForceN(double brakeN) noexcept {
    brakeForceN_ = Clamp(brakeN, 1.0, 50.0);
    sawBrakeCompare_ = true;
}

void MechanicsEngine::SetSpringPullN(double pullN) noexcept {
    springPullN_ = Clamp(pullN, 0.0, 20.0);
}

void MechanicsEngine::SetBothEndsPullMode(bool enabled) noexcept {
    bothEndsPullMode_ = enabled;
}

void MechanicsEngine::SetRefCar(double refMassKg, double refV0Ms) noexcept {
    refMassKg_ = Clamp(refMassKg, 0.5, 10.0);
    refV0Ms_ = Clamp(refV0Ms, 0.5, 20.0);
    sawBrakeCompare_ = true;
}

bool MechanicsEngine::IsCardboardEquilibrium() const noexcept {
    // Two-force equilibrium requires same body (uncut) and collinearity (twist ~ 0 deg).
    return !cardboardCut_ && std::fabs(cardboardTwistDeg_) < 0.5;
}

double MechanicsEngine::SpringDynamometerReadingN() const noexcept {
    // Whether anchored to a wall or pulled equally on both ends, internal spring tension equals F.
    return std::min(springPullN_, 10.0);
}

void MechanicsEngine::CheckVisualGates(MisconceptionEngine* misconceptions) {
    if (sawSlopeChange_) {
        sessionSnapshot_.SetVisualCheck("slope_gravity_plumbline_check", true, sessionSnapshot_.tickMs);
    }
    if (sawWalkOrIce_) {
        sessionSnapshot_.SetVisualCheck("walk_push_static_friction_seen", true, sessionSnapshot_.tickMs);
    }
    if (sawSlidingAccel_) {
        sessionSnapshot_.SetVisualCheck("friction_accel_sensor_constant", true, sessionSnapshot_.tickMs);
    }
    if (sawZeroMu_) {
        sessionSnapshot_.SetVisualCheck("galileo_zero_mu_glide_observed", true, sessionSnapshot_.tickMs);
    }
    if (sawTableRemoved_) {
        sessionSnapshot_.SetVisualCheck("balance_vs_pair_table_removed", true, sessionSnapshot_.tickMs);
    }
    if (sawBrakeCompare_) {
        sessionSnapshot_.SetVisualCheck("inertia_same_brake_mass_compared", true, sessionSnapshot_.tickMs);
    }
    if (misconceptions != nullptr) {
        misconceptions->SyncVisualObservations(sessionSnapshot_.visualChecks);
        misconceptions->PopulateSnapshot(sessionSnapshot_);
    }
}

MechanicsState MechanicsEngine::BuildState() const {
    MechanicsState st;
    switch (labMode_) {
        case MechanicsLabMode::ElasticSpring: st.subMode = "elastic_spring"; break;
        case MechanicsLabMode::GravitySlope: st.subMode = "gravity_slope"; break;
        case MechanicsLabMode::FrictionBench: st.subMode = "friction_bench"; break;
        case MechanicsLabMode::InteractionPair: st.subMode = "interaction_pair"; break;
        case MechanicsLabMode::BalancePair: st.subMode = "balance_pair"; break;
        case MechanicsLabMode::GalileoTrack: st.subMode = "galileo_track"; break;
        case MechanicsLabMode::InertiaBrake: st.subMode = "inertia_brake"; break;
    }
    st.gravityNPerKg = g_;
    st.massKg = massKg_;
    st.weightN = massKg_ * g_;

    // 7.1 Hooke's law (elastic limit at 10 N; dual-end equal pull still reads F)
    st.springK = springK_;
    st.elasticLimitExceeded = (springPullN_ > 10.0);
    const double effPull = SpringDynamometerReadingN();
    st.springExtensionCm = (effPull / springK_) * 100.0;

    // 7.2 Gravity slope
    st.slopeDeg = slopeDeg_;
    st.plumbAngleDeg = 0.0; // Always strictly vertical downward!
    const double rad = slopeDeg_ * kPi / 180.0;
    st.normalN = (labMode_ == MechanicsLabMode::GravitySlope)
        ? st.weightN * std::cos(rad)
        : st.weightN;

    // 7.3 Piecewise friction model (contactAreaSideways_ intentionally does NOT alter mu * N)
    st.mu = mu_;
    st.pullN = (labMode_ == MechanicsLabMode::ElasticSpring) ? springPullN_ : pullN_;
    st.maxStaticFrictionN = mu_ * st.normalN;
    st.walkPushMode = walkPushMode_;
    if (walkPushMode_) {
        st.sliding = false;
        st.frictionN = (mu_ > 0.001) ? std::min(st.maxStaticFrictionN, 4.0) : 0.0;
        st.frictionDirection = (mu_ > 0.001) ? "forward" : "none";
        st.accelMs2 = st.frictionN / massKg_;
        st.pullSpeedMs = (mu_ > 0.001) ? 1.2 : 0.0;
    } else if (pullBoardMode_) {
        // Improved lab: stationary block held by fixed dynamometer while board slides underneath
        // regardless of board speed or pulling force.
        st.sliding = true;
        st.frictionN = st.maxStaticFrictionN;
        st.pullN = st.frictionN;
        st.frictionDirection = (mu_ > 0.001) ? "forward" : "none";
        st.accelMs2 = 0.0;
        st.pullSpeedMs = 0.0;
    } else if (pullN_ <= st.maxStaticFrictionN + 1e-6) {
        st.sliding = false;
        st.frictionN = pullN_;
        st.frictionDirection = (pullN_ > 1e-6) ? "backward" : "none";
        st.accelMs2 = 0.0;
        st.pullSpeedMs = 0.0;
    } else {
        st.sliding = true;
        st.frictionN = st.maxStaticFrictionN;
        st.frictionDirection = (mu_ > 1e-6) ? "backward" : "none";
        st.accelMs2 = (pullN_ - st.frictionN) / massKg_;
        st.pullSpeedMs = 0.5 + st.accelMs2 * 0.5;
    }

    // 7.4 / 8.1 Balance vs interaction
    st.tablePresent = tablePresent_;
    st.supportForceActive = tablePresent_;
    st.reactionForceActive = tablePresent_;
    st.sameBodyHighlight = sameBodyHighlight_;

    // 8.2 Galileo frictionless track
    st.v0Ms = v0Ms_;
    st.infiniteGlide = (labMode_ == MechanicsLabMode::GalileoTrack && mu_ <= 0.001);
    if (labMode_ == MechanicsLabMode::GalileoTrack) {
        st.accelMs2 = -mu_ * g_;
        st.vMs = v0Ms_;
        st.stopDistM = (mu_ > 0.001) ? (v0Ms_ * v0Ms_) / (2.0 * mu_ * g_) : -1.0;
    } else {
        st.vMs = (labMode_ == MechanicsLabMode::InertiaBrake) ? v0Ms_ : st.pullSpeedMs;
        st.stopDistM = (brakeForceN_ > 0.0) ? (massKg_ * v0Ms_ * v0Ms_) / (2.0 * brakeForceN_) : -1.0;
    }

    // 8.3 Equal-braking-force inertia comparison
    st.brakeForceN = brakeForceN_;
    st.accelMag = brakeForceN_ / massKg_;
    st.refMassKg = refMassKg_;
    st.refV0Ms = refV0Ms_;
    st.refAccelMag = brakeForceN_ / refMassKg_;
    return st;
}

LabDispatchResult MechanicsEngine::DispatchAction(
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
    } else if (action.controlId == "set_mass_kg") {
        SetMassKg(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_slope_deg") {
        SetSlopeDeg(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_mu") {
        SetMu(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_pull_n") {
        SetPullForceN(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_spring_pull_n") {
        SetSpringPullN(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_both_ends_pull") {
        SetBothEndsPullMode(action.numericValue >= 0.5 || action.stringValue == "true");
        res.accepted = true;
    } else if (action.controlId == "set_walk_push") {
        SetWalkPushMode(action.numericValue >= 0.5 || action.stringValue == "true");
        res.accepted = true;
    } else if (action.controlId == "set_pull_board_mode") {
        SetPullBoardMode(action.numericValue >= 0.5 || action.stringValue == "true");
        res.accepted = true;
    } else if (action.controlId == "set_contact_sideways") {
        SetContactAreaSideways(action.numericValue >= 0.5 || action.stringValue == "true");
        res.accepted = true;
    } else if (action.controlId == "set_table_present") {
        SetTablePresent(action.numericValue >= 0.5 && action.stringValue != "false");
        res.accepted = true;
    } else if (action.controlId == "set_same_body") {
        SetSameBodyHighlight(action.numericValue >= 0.5 && action.stringValue != "false");
        res.accepted = true;
    } else if (action.controlId == "set_cardboard_twist_deg") {
        SetCardboardTwistDeg(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_cardboard_cut") {
        SetCardboardCut(action.numericValue >= 0.5 || action.stringValue == "true");
        res.accepted = true;
    } else if (action.controlId == "set_v0_ms") {
        SetV0Ms(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_brake_n") {
        SetBrakeForceN(action.numericValue);
        res.accepted = true;
    } else if (action.controlId == "set_ref_mass_kg") {
        SetRefCar(action.numericValue, refV0Ms_);
        res.accepted = true;
    } else if (action.controlId == "set_ref_v0_ms") {
        SetRefCar(refMassKg_, action.numericValue);
        res.accepted = true;
    } else {
        res.errorMessage = "unknown MechanicsEngine control_id: " + action.controlId;
        return res;
    }

    sessionSnapshot_.PushAction(action);
    CheckVisualGates(misconceptions);
    sessionSnapshot_.domainState = BuildState();
    return res;
}

PhysicsSnapshot MechanicsEngine::Snapshot(const MisconceptionEngine* misconceptions) const {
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
