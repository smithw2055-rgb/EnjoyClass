#include "enjoyclass/OpticsEngine.hpp"

#include <algorithm>
#include <cmath>

namespace enjoyclass {

namespace {

constexpr double kMinFocalCm = 4.0;
constexpr double kMaxFocalCm = 30.0;
constexpr double kMinObjectCm = 2.0;
constexpr double kMaxObjectCm = 60.0;
constexpr double kMinScreenCm = 2.0;
constexpr double kMaxScreenCm = 80.0;

double Clamp(double value, double lo, double hi) noexcept {
    return std::max(lo, std::min(hi, value));
}

std::string_view BlockMaskName(LensBlockMask mask) noexcept {
    switch (mask) {
        case LensBlockMask::None: return "none";
        case LensBlockMask::TopHalf: return "top_half";
        case LensBlockMask::BottomHalf: return "bottom_half";
        case LensBlockMask::Center: return "center";
    }
    return "none";
}

bool ParseBlockMask(std::string_view name, LensBlockMask& out) noexcept {
    if (name == "none") {
        out = LensBlockMask::None;
        return true;
    }
    if (name == "top_half") {
        out = LensBlockMask::TopHalf;
        return true;
    }
    if (name == "bottom_half") {
        out = LensBlockMask::BottomHalf;
        return true;
    }
    if (name == "center") {
        out = LensBlockMask::Center;
        return true;
    }
    return false;
}

} // namespace

OpticsEngine::OpticsEngine() {
    Reset();
}

void OpticsEngine::Reset() {
    fCm_ = 10.0;
    uCm_ = 25.0;
    blockMask_ = LensBlockMask::None;
    rayOverlayOn_ = false;
    eyeViewOn_ = false;
    raysTotal_ = 20u;
    AutoFocusScreen();

    sessionSnapshot_.ResetSession();
    sessionSnapshot_.chapterId = std::string(ChapterId());
    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildOpticsState();
}

void OpticsEngine::Configure(double fCm, double uCm, double screenXCm) noexcept {
    fCm_ = Clamp(fCm, kMinFocalCm, kMaxFocalCm);
    uCm_ = Clamp(uCm, kMinObjectCm, kMaxObjectCm);
    screenXCm_ = Clamp(screenXCm, kMinScreenCm, kMaxScreenCm);
}

void OpticsEngine::SetFocalLength(double fCm) noexcept {
    fCm_ = Clamp(fCm, kMinFocalCm, kMaxFocalCm);
}

void OpticsEngine::SetObjectDistance(double uCm) noexcept {
    uCm_ = Clamp(uCm, kMinObjectCm, kMaxObjectCm);
}

void OpticsEngine::SetScreenPosition(double screenXCm) noexcept {
    screenXCm_ = Clamp(screenXCm, kMinScreenCm, kMaxScreenCm);
}

void OpticsEngine::AutoFocusScreen() noexcept {
    const LensImagingResult r = Evaluate();
    if (r.isReal && !r.isAtFocus) {
        screenXCm_ = Clamp(r.vCm, kMinScreenCm, kMaxScreenCm);
    }
}

LensImagingResult OpticsEngine::EvaluateThinLens(
    double fCm,
    double uCm,
    double screenXCm,
    LensBlockMask mask,
    std::uint32_t raysTotal) noexcept {
    LensImagingResult res;
    res.fCm = Clamp(fCm, kMinFocalCm, kMaxFocalCm);
    res.uCm = Clamp(uCm, kMinObjectCm, kMaxObjectCm);
    res.screenXCm = Clamp(screenXCm, kMinScreenCm, kMaxScreenCm);
    res.raysTotal = (raysTotal >= 2u) ? raysTotal : 20u;

    // Aperture ray occlusion: partial blocking reduces luminous flux, NOT image completeness.
    switch (mask) {
        case LensBlockMask::None:
            res.raysReachingImage = res.raysTotal;
            break;
        case LensBlockMask::TopHalf:
        case LensBlockMask::BottomHalf:
            res.raysReachingImage = res.raysTotal / 2u;
            break;
        case LensBlockMask::Center:
            res.raysReachingImage = (res.raysTotal * 6u) / 10u;
            break;
    }
    res.imageBrightnessRatio =
        static_cast<double>(res.raysReachingImage) / static_cast<double>(res.raysTotal);

    const double denom = res.uCm - res.fCm;
    if (std::fabs(denom) <= kFocusEpsilonCm) {
        res.isAtFocus = true;
        res.isReal = false;
        res.screenHasRealImage = false;
        res.vCm = 0.0;
        res.magnification = 0.0;
        res.blurRadius = 1.0;
        res.imageCompleteness = 0.0;
        res.regime = LensRegime::AtFocus;
        res.imageTypeCode = "none_parallel_rays";
        return res;
    }

    // Thin lens equation: 1/u + 1/v = 1/f => v = (u * f) / (u - f)
    res.vCm = (res.uCm * res.fCm) / denom;
    res.magnification = -res.vCm / res.uCm;
    res.isAtFocus = false;
    res.imageCompleteness = 1.0;

    if (denom > kFocusEpsilonCm) {
        res.isReal = true;
        res.screenHasRealImage = true;
        res.blurRadius = std::fabs(res.screenXCm - res.vCm) * kDefocusBlurSlope;

        if (std::fabs(res.uCm - 2.0 * res.fCm) <= kTwoFEpsilonCm) {
            res.regime = LensRegime::At2F;
            res.imageTypeCode = "real_inverted_equal";
        } else if (res.uCm > 2.0 * res.fCm) {
            res.regime = LensRegime::Beyond2F;
            res.imageTypeCode = "real_inverted_diminished";
        } else {
            res.regime = LensRegime::BetweenFAnd2F;
            res.imageTypeCode = "real_inverted_magnified";
        }
    } else {
        // u < f: virtual, upright, magnified image on the same side as the object (v < 0).
        res.isReal = false;
        res.screenHasRealImage = false;
        res.blurRadius = 1.0;
        res.regime = LensRegime::WithinF;
        res.imageTypeCode = "virtual_upright_magnified";
    }
    return res;
}

LensImagingResult OpticsEngine::Evaluate() const noexcept {
    return EvaluateThinLens(fCm_, uCm_, screenXCm_, blockMask_, raysTotal_);
}

OpticsState OpticsEngine::BuildOpticsState() const {
    const LensImagingResult r = Evaluate();
    OpticsState state;
    state.fCm = r.fCm;
    state.uCm = r.uCm;
    state.vCm = r.vCm;
    state.screenXCm = r.screenXCm;
    state.blurRadius = r.blurRadius;
    state.magnification = r.magnification;
    state.isAtFocus = r.isAtFocus;
    state.isReal = r.isReal;
    state.imageType = std::string(r.imageTypeCode);
    state.imageBrightnessRatio = r.imageBrightnessRatio;
    state.imageCompleteness = r.imageCompleteness;
    state.blockMask = std::string(BlockMaskName(blockMask_));
    state.rayOverlayOn = rayOverlayOn_;
    state.eyeViewOn = eyeViewOn_;
    state.raysTotal = r.raysTotal;
    state.raysReachingImage = r.raysReachingImage;
    return state;
}

LabDispatchResult OpticsEngine::DispatchAction(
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
    } else if (action.controlId == "set_focal_cm") {
        SetFocalLength(action.numericValue);
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else if (action.controlId == "candle_u_cm") {
        SetObjectDistance(action.numericValue);
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else if (action.controlId == "screen_x_cm") {
        SetScreenPosition(action.numericValue);
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else if (action.controlId == "auto_focus") {
        AutoFocusScreen();
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else if (action.controlId == "black_paper_mask") {
        LensBlockMask parsed = LensBlockMask::None;
        if (!ParseBlockMask(action.stringValue, parsed)) {
            res.accepted = false;
            res.errorMessage = "invalid black_paper_mask";
            return res;
        }
        blockMask_ = parsed;
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else if (action.controlId == "ray_overlay") {
        rayOverlayOn_ = (action.stringValue == "on") || (action.numericValue > 0.5);
        sessionSnapshot_.PushAction(action);
        if (rayOverlayOn_) {
            sessionSnapshot_.stage = InquiryStage::MicroModelView;
        }
        res.accepted = true;
    } else if (action.controlId == "eye_view") {
        eyeViewOn_ = (action.stringValue == "on") || (action.numericValue > 0.5);
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else {
        res.accepted = false;
        res.errorMessage = "unhandled optics control_id";
        return res;
    }

    // Update required visual observation gates automatically from deterministic state.
    if (blockMask_ != LensBlockMask::None && rayOverlayOn_) {
        sessionSnapshot_.SetVisualCheck("half_block_with_ray_overlay", true, action.timestampMs);
    }
    if (uCm_ < fCm_ - kFocusEpsilonCm && eyeViewOn_) {
        sessionSnapshot_.SetVisualCheck("u_lt_f_eye_view_switched", true, action.timestampMs);
    }
    if (sessionSnapshot_.stage == InquiryStage::CognitiveConflict) {
        sessionSnapshot_.stage = InquiryStage::HandsOnInquiry;
    }

    if (misconceptions != nullptr) {
        misconceptions->SyncVisualObservations(sessionSnapshot_.visualChecks);

        ActionWindowContext ctx;
        ctx.opticsLensLabActive = true;
        ctx.lensFCm = fCm_;
        ctx.lensUCm = uCm_;
        ctx.lensEyeViewOn = eyeViewOn_;
        const auto windowTags = misconceptions->EvaluateActionWindow(sessionSnapshot_.recentActions, ctx);
        for (const auto tag : windowTags) {
            res.newlyTriggeredTags.push_back(tag);
        }
    }

    sessionSnapshot_.domainState = BuildOpticsState();
    if (misconceptions != nullptr) {
        misconceptions->PopulateSnapshot(sessionSnapshot_);
    }
    return res;
}

PhysicsSnapshot OpticsEngine::Snapshot(const MisconceptionEngine* misconceptions) const {
    PhysicsSnapshot out = sessionSnapshot_;
    out.chapterId = std::string(ChapterId());
    out.labId = std::string(LabId());
    out.domainState = BuildOpticsState();
    if (misconceptions != nullptr) {
        misconceptions->PopulateSnapshot(out);
    }
    return out;
}

std::string OpticsEngine::BuildCompactSnapshotJson(
    InquiryStage stage,
    MisconceptionTag activeTag) const {
    const LensImagingResult r = Evaluate();
    PhysicsSnapshotBuilder builder;
    return builder
        .SetContext(3u, 2u, stage, MisconceptionEngine::TagCode(activeTag))
        .AddNumber("f_cm", r.fCm, 1)
        .AddNumber("u_cm", r.uCm, 1)
        .AddNumber("v_cm", r.vCm, 2)
        .AddNumber("screen_x_cm", r.screenXCm, 1)
        .AddNumber("blur", r.blurRadius, 2)
        .AddBool("real", r.isReal)
        .AddString("mask", BlockMaskName(blockMask_))
        .AddNumber("bright", r.imageBrightnessRatio, 2)
        .BuildJson();
}

} // namespace enjoyclass
