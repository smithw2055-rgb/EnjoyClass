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
constexpr double kRadToDeg = 57.2957795130823208768;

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

bool ParseNamedRgb(std::string_view colorName, std::uint8_t& r, std::uint8_t& g, std::uint8_t& b) noexcept {
    if (colorName == "white") {
        r = 255u; g = 255u; b = 255u;
        return true;
    }
    if (colorName == "red") {
        r = 255u; g = 0u; b = 0u;
        return true;
    }
    if (colorName == "green") {
        r = 0u; g = 255u; b = 0u;
        return true;
    }
    if (colorName == "blue") {
        r = 0u; g = 0u; b = 255u;
        return true;
    }
    if (colorName == "yellow") {
        r = 255u; g = 255u; b = 0u;
        return true;
    }
    if (colorName == "cyan") {
        r = 0u; g = 255u; b = 255u;
        return true;
    }
    if (colorName == "magenta") {
        r = 255u; g = 0u; b = 255u;
        return true;
    }
    if (colorName == "black") {
        r = 0u; g = 0u; b = 0u;
        return true;
    }
    return false;
}

std::string_view RgbBitsToColorName(bool r, bool g, bool b) noexcept {
    if (r && g && b) { return "white"; }
    if (r && g && !b) { return "yellow"; }
    if (r && !g && b) { return "magenta"; }
    if (!r && g && b) { return "cyan"; }
    if (r && !g && !b) { return "red"; }
    if (!r && g && !b) { return "green"; }
    if (!r && !g && b) { return "blue"; }
    return "black";
}

} // namespace

OpticsEngine::OpticsEngine(OpticsLabMode mode) : labMode_(mode) {
    Reset();
}

std::string_view OpticsEngine::ChapterId() const noexcept {
    return (labMode_ == OpticsLabMode::ConvexLens) ? "g8a_ch03" : "g8a_ch02";
}

std::string_view OpticsEngine::LabId() const noexcept {
    switch (labMode_) {
        case OpticsLabMode::ConvexLens: return "ch03_convex_lens";
        case OpticsLabMode::PlaneMirror: return "ch02_plane_mirror";
        case OpticsLabMode::ReflectionProtractor: return "ch02_reflection_protractor";
        case OpticsLabMode::PinholeShadow: return "ch02_pinhole_shadow";
        case OpticsLabMode::DispersionColor: return "ch02_dispersion_color";
    }
    return "ch03_convex_lens";
}

void OpticsEngine::SetLabMode(OpticsLabMode mode) noexcept {
    labMode_ = mode;
    sessionSnapshot_.chapterId = std::string(ChapterId());
    sessionSnapshot_.labId = std::string(LabId());
    if (labMode_ == OpticsLabMode::ConvexLens) {
        sessionSnapshot_.domainState = BuildOpticsState();
    } else {
        sessionSnapshot_.domainState = BuildOpticsPhenomenaState();
    }
}

void OpticsEngine::Reset() {
    fCm_ = 10.0;
    uCm_ = 25.0;
    blockMask_ = LensBlockMask::None;
    rayOverlayOn_ = false;
    eyeViewOn_ = false;
    raysTotal_ = 20u;
    AutoFocusScreen();

    mirrorObjectHeightCm_ = 160.0;
    mirrorUCm_ = 80.0;
    mirrorMinObservedUCm_ = 80.0;
    mirrorMaxObservedUCm_ = 80.0;
    mirrorTiltDeg_ = 90.0;

    reflectSurfaceAngleDeg_ = 30.0;
    reflectMirrorRotDeg_ = 0.0;
    reflectScreenFolded_ = false;
    reflectDiffuseSurface_ = false;

    pinholeApertureMm_ = 2.0;
    pinholeMinApertureMm_ = 2.0;
    pinholeMaxApertureMm_ = 2.0;
    pinholeUCm_ = 20.0;
    pinholeVCm_ = 30.0;
    pinholeShape_ = "triangle";
    pinholeShadowCompare_ = false;

    prismActive_ = true;
    secondPrismRecombine_ = false;
    illumR_ = 255u;
    illumG_ = 255u;
    illumB_ = 255u;
    objectBaseColor_ = "red";

    sessionSnapshot_.ResetSession();
    sessionSnapshot_.chapterId = std::string(ChapterId());
    sessionSnapshot_.labId = std::string(LabId());
    if (labMode_ == OpticsLabMode::ConvexLens) {
        sessionSnapshot_.domainState = BuildOpticsState();
    } else {
        sessionSnapshot_.domainState = BuildOpticsPhenomenaState();
    }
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

PlaneMirrorResult OpticsEngine::EvaluatePlaneMirror(
    double objectHeightCm,
    double uCm,
    double mirrorTiltDeg) noexcept {
    PlaneMirrorResult res;
    res.objectHeightCm = Clamp(objectHeightCm, 10.0, 250.0);
    res.imageHeightCm = res.objectHeightCm; // Plane mirror invariant: image height == object height
    res.uCm = Clamp(uCm, 20.0, 400.0);
    res.vCm = res.uCm; // Symmetric image distance: v == u
    res.mirrorTiltDeg = Clamp(mirrorTiltDeg, 60.0, 120.0);
    const double totalDist = res.uCm + res.vCm;
    res.visualAngleDeg = 2.0 * std::atan(res.objectHeightCm / (2.0 * totalDist)) * kRadToDeg;
    res.screenHasImage = false;
    res.coincidesOnTable = (std::fabs(res.mirrorTiltDeg - 90.0) <= 1.0);
    return res;
}

ReflectionResult OpticsEngine::EvaluateReflection(
    double surfaceAngleDeg,
    double mirrorRotationDeg,
    bool screenFolded,
    bool diffuseSurface) noexcept {
    ReflectionResult res;
    res.mirrorRotationDeg = Clamp(mirrorRotationDeg, -25.0, 25.0);
    res.normalRotationDeg = res.mirrorRotationDeg;
    const double baseSurfaceDeg = Clamp(surfaceAngleDeg, 1.0, 89.0);
    const double baseIncident = 90.0 - baseSurfaceDeg;
    const double rawIncident = baseIncident + res.mirrorRotationDeg;
    const double signedEffective = (rawIncident >= 0.0)
        ? std::min(rawIncident, 89.0)
        : std::max(rawIncident, -89.0);
    res.incidentAngleDeg = std::fabs(signedEffective);
    res.reflectedAngleDeg = res.incidentAngleDeg; // Law of reflection: r == i
    res.reflectedDeflectionDeg = 2.0 * (signedEffective - baseIncident);
    res.surfaceAngleDeg = 90.0 - res.incidentAngleDeg;
    res.screenFolded = screenFolded;
    res.coplanarVisible = !screenFolded;
    res.diffuseSurface = diffuseSurface;
    return res;
}

PinholeResult OpticsEngine::EvaluatePinhole(
    double apertureMm,
    double uCm,
    double vCm) noexcept {
    PinholeResult res;
    res.apertureMm = Clamp(apertureMm, 1.0, 50.0);
    res.uCm = Clamp(uCm, 5.0, 100.0);
    res.vCm = Clamp(vCm, 5.0, 100.0);
    res.imageMagnification = res.vCm / res.uCm; // Similar triangles: h_i / h_o = v / u
    res.blurFactor = Clamp((res.apertureMm - 1.0) / 49.0, 0.0, 1.0);
    res.imageInverted = true;
    if (res.apertureMm <= 8.0) {
        res.shapeIndependentOfAperture = true;
        res.regimeCode = "sharp_pinhole_image";
    } else if (res.apertureMm < 25.0) {
        res.shapeIndependentOfAperture = false;
        res.regimeCode = "blurred_transition";
    } else {
        res.shapeIndependentOfAperture = false;
        res.regimeCode = "aperture_shaped_spot";
    }
    return res;
}

DispersionColorResult OpticsEngine::EvaluateDispersionColor(
    std::uint8_t illuminationR,
    std::uint8_t illuminationG,
    std::uint8_t illuminationB,
    std::string_view objectBaseColor,
    bool prismActive,
    bool secondPrismRecombine) noexcept {
    DispersionColorResult res;
    res.prismActive = prismActive;
    res.secondPrismRecombine = secondPrismRecombine;
    if (!prismActive || secondPrismRecombine) {
        res.redDeviationDeg = 0.0;
        res.violetDeviationDeg = 0.0;
    } else {
        // Dense flint 60° prism nominal dispersion angles (red bends less than violet)
        res.redDeviationDeg = 37.2;
        res.violetDeviationDeg = 41.8;
    }
    res.illuminationR = illuminationR;
    res.illuminationG = illuminationG;
    res.illuminationB = illuminationB;

    std::uint8_t objR = 255u;
    std::uint8_t objG = 0u;
    std::uint8_t objB = 0u;
    if (!ParseNamedRgb(objectBaseColor, objR, objG, objB)) {
        objR = 255u; objG = 0u; objB = 0u;
    }

    const bool outR = (illuminationR >= 128u) && (objR >= 128u);
    const bool outG = (illuminationG >= 128u) && (objG >= 128u);
    const bool outB = (illuminationB >= 128u) && (objB >= 128u);
    res.perceivedColor = RgbBitsToColorName(outR, outG, outB);
    return res;
}

LensImagingResult OpticsEngine::Evaluate() const noexcept {
    return EvaluateThinLens(fCm_, uCm_, screenXCm_, blockMask_, raysTotal_);
}

PlaneMirrorResult OpticsEngine::CurrentPlaneMirror() const noexcept {
    return EvaluatePlaneMirror(mirrorObjectHeightCm_, mirrorUCm_, mirrorTiltDeg_);
}

ReflectionResult OpticsEngine::CurrentReflection() const noexcept {
    return EvaluateReflection(
        reflectSurfaceAngleDeg_,
        reflectMirrorRotDeg_,
        reflectScreenFolded_,
        reflectDiffuseSurface_);
}

PinholeResult OpticsEngine::CurrentPinhole() const noexcept {
    return EvaluatePinhole(pinholeApertureMm_, pinholeUCm_, pinholeVCm_);
}

DispersionColorResult OpticsEngine::CurrentDispersionColor() const noexcept {
    return EvaluateDispersionColor(
        illumR_,
        illumG_,
        illumB_,
        objectBaseColor_,
        prismActive_,
        secondPrismRecombine_);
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

OpticsPhenomenaState OpticsEngine::BuildOpticsPhenomenaState() const {
    OpticsPhenomenaState state;
    if (labMode_ == OpticsLabMode::PlaneMirror) {
        const PlaneMirrorResult pm = CurrentPlaneMirror();
        state.subMode = "plane_mirror";
        state.objectHeightCm = pm.objectHeightCm;
        state.imageHeightCm = pm.imageHeightCm;
        state.uCm = pm.uCm;
        state.vCm = pm.vCm;
        state.mirrorTiltDeg = pm.mirrorTiltDeg;
        state.visualAngleDeg = pm.visualAngleDeg;
        state.screenHasImage = pm.screenHasImage;
    } else if (labMode_ == OpticsLabMode::ReflectionProtractor) {
        const ReflectionResult rf = CurrentReflection();
        state.subMode = "reflection_protractor";
        state.surfaceAngleDeg = rf.surfaceAngleDeg;
        state.incidentAngleDeg = rf.incidentAngleDeg;
        state.reflectedAngleDeg = rf.reflectedAngleDeg;
        state.mirrorRotationDeg = rf.mirrorRotationDeg;
        state.reflectedDeflectionDeg = rf.reflectedDeflectionDeg;
        state.screenFolded = rf.screenFolded;
        state.surfaceType = rf.diffuseSurface ? "diffuse_paper" : "mirror";
    } else if (labMode_ == OpticsLabMode::PinholeShadow) {
        const PinholeResult ph = CurrentPinhole();
        state.subMode = "pinhole_shadow";
        state.apertureMm = ph.apertureMm;
        state.apertureShape = pinholeShape_;
        state.uCm = ph.uCm;
        state.vCm = ph.vCm;
        state.imageInverted = ph.imageInverted;
        state.imageMagnification = ph.imageMagnification;
        state.pinholeRegime = std::string(ph.regimeCode);
        state.shadowCompareOn = pinholeShadowCompare_;
    } else {
        const DispersionColorResult dc = CurrentDispersionColor();
        state.subMode = "dispersion_color";
        state.prismActive = dc.prismActive;
        state.secondPrismRecombine = dc.secondPrismRecombine;
        state.redDeviationDeg = dc.redDeviationDeg;
        state.violetDeviationDeg = dc.violetDeviationDeg;
        state.illuminationR = dc.illuminationR;
        state.illuminationG = dc.illuminationG;
        state.illuminationB = dc.illuminationB;
        state.objectBaseColor = objectBaseColor_;
        state.perceivedColor = std::string(dc.perceivedColor);
    }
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
    } else if (labMode_ == OpticsLabMode::ConvexLens) {
        if (action.controlId == "set_focal_cm") {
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

        if (blockMask_ != LensBlockMask::None && rayOverlayOn_) {
            sessionSnapshot_.SetVisualCheck("half_block_with_ray_overlay", true, action.timestampMs);
        }
        if (uCm_ < fCm_ - kFocusEpsilonCm && eyeViewOn_) {
            sessionSnapshot_.SetVisualCheck("u_lt_f_eye_view_switched", true, action.timestampMs);
        }
    } else if (labMode_ == OpticsLabMode::PlaneMirror) {
        if (action.controlId == "mirror_u_cm") {
            mirrorUCm_ = Clamp(action.numericValue, 20.0, 400.0);
            mirrorMinObservedUCm_ = std::min(mirrorMinObservedUCm_, mirrorUCm_);
            mirrorMaxObservedUCm_ = std::max(mirrorMaxObservedUCm_, mirrorUCm_);
            sessionSnapshot_.PushAction(action);
            if ((mirrorMaxObservedUCm_ - mirrorMinObservedUCm_) >= 30.0) {
                sessionSnapshot_.SetVisualCheck("mirror_ruler_height_measured", true, action.timestampMs);
            }
            res.accepted = true;
        } else if (action.controlId == "mirror_object_height_cm") {
            mirrorObjectHeightCm_ = Clamp(action.numericValue, 10.0, 250.0);
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "mirror_tilt_deg") {
            mirrorTiltDeg_ = Clamp(action.numericValue, 60.0, 120.0);
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "mirror_ruler_check") {
            sessionSnapshot_.PushAction(action);
            sessionSnapshot_.SetVisualCheck("mirror_ruler_height_measured", true, action.timestampMs);
            sessionSnapshot_.stage = InquiryStage::MicroModelView;
            res.accepted = true;
        } else if (action.controlId == "virtual_screen_card") {
            sessionSnapshot_.PushAction(action);
            sessionSnapshot_.SetVisualCheck("mirror_symmetry_verified", true, action.timestampMs);
            res.accepted = true;
        } else {
            res.accepted = false;
            res.errorMessage = "unhandled ch02_plane_mirror control_id";
            return res;
        }
    } else if (labMode_ == OpticsLabMode::ReflectionProtractor) {
        if (action.controlId == "surface_angle_deg") {
            reflectSurfaceAngleDeg_ = Clamp(action.numericValue, 1.0, 89.0);
            sessionSnapshot_.PushAction(action);
            sessionSnapshot_.SetVisualCheck("normal_reference_protractor_checked", true, action.timestampMs);
            res.accepted = true;
        } else if (action.controlId == "incident_angle_deg") {
            const double inc = Clamp(action.numericValue, 0.0, 89.0);
            const double baseInc = inc - reflectMirrorRotDeg_;
            reflectSurfaceAngleDeg_ = Clamp(90.0 - baseInc, 1.0, 89.0);
            sessionSnapshot_.PushAction(action);
            sessionSnapshot_.SetVisualCheck("normal_reference_protractor_checked", true, action.timestampMs);
            res.accepted = true;
        } else if (action.controlId == "mirror_rotate_knob") {
            reflectMirrorRotDeg_ = Clamp(action.numericValue, -25.0, 25.0);
            sessionSnapshot_.PushAction(action);
            if (std::fabs(reflectMirrorRotDeg_) >= 5.0) {
                sessionSnapshot_.SetVisualCheck("mirror_rotation_angle_verified", true, action.timestampMs);
                sessionSnapshot_.SetVisualCheck("normal_reference_protractor_checked", true, action.timestampMs);
            }
            res.accepted = true;
        } else if (action.controlId == "paper_fold_btn") {
            reflectScreenFolded_ = (action.stringValue == "on") || (action.numericValue > 0.5);
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "surface_type") {
            if (action.stringValue != "mirror" && action.stringValue != "diffuse_paper") {
                res.accepted = false;
                res.errorMessage = "invalid reflection surface_type";
                return res;
            }
            reflectDiffuseSurface_ = (action.stringValue == "diffuse_paper");
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else {
            res.accepted = false;
            res.errorMessage = "unhandled ch02_reflection_protractor control_id";
            return res;
        }
    } else if (labMode_ == OpticsLabMode::PinholeShadow) {
        if (action.controlId == "pinhole_aperture_slider") {
            pinholeApertureMm_ = Clamp(action.numericValue, 1.0, 50.0);
            pinholeMinApertureMm_ = std::min(pinholeMinApertureMm_, pinholeApertureMm_);
            pinholeMaxApertureMm_ = std::max(pinholeMaxApertureMm_, pinholeApertureMm_);
            sessionSnapshot_.PushAction(action);
            if (pinholeMinApertureMm_ <= 5.0 && pinholeMaxApertureMm_ >= 25.0) {
                sessionSnapshot_.SetVisualCheck("pinhole_aperture_sweep_observed", true, action.timestampMs);
            }
            res.accepted = true;
        } else if (action.controlId == "aperture_shape_selector") {
            if (action.stringValue != "circle" &&
                action.stringValue != "triangle" &&
                action.stringValue != "square") {
                res.accepted = false;
                res.errorMessage = "invalid pinhole aperture_shape";
                return res;
            }
            pinholeShape_ = action.stringValue;
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "pinhole_u_cm") {
            pinholeUCm_ = Clamp(action.numericValue, 5.0, 100.0);
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "pinhole_v_cm") {
            pinholeVCm_ = Clamp(action.numericValue, 5.0, 100.0);
            sessionSnapshot_.PushAction(action);
            res.accepted = true;
        } else if (action.controlId == "shadow_compare_toggle") {
            pinholeShadowCompare_ = (action.stringValue == "on") || (action.numericValue > 0.5);
            sessionSnapshot_.PushAction(action);
            if (pinholeShadowCompare_) {
                sessionSnapshot_.SetVisualCheck("shadow_vs_pinhole_compared", true, action.timestampMs);
            }
            res.accepted = true;
        } else {
            res.accepted = false;
            res.errorMessage = "unhandled ch02_pinhole_shadow control_id";
            return res;
        }
    } else {
        // OpticsLabMode::DispersionColor
        if (action.controlId == "prism_toggle") {
            prismActive_ = (action.stringValue == "on") || (action.numericValue > 0.5);
            sessionSnapshot_.PushAction(action);
            sessionSnapshot_.SetVisualCheck("prism_dispersion_order_checked", true, action.timestampMs);
            res.accepted = true;
        } else if (action.controlId == "second_prism_recombine") {
            secondPrismRecombine_ = (action.stringValue == "on") || (action.numericValue > 0.5);
            sessionSnapshot_.PushAction(action);
            sessionSnapshot_.SetVisualCheck("prism_dispersion_order_checked", true, action.timestampMs);
            res.accepted = true;
        } else if (action.controlId == "illumination_color") {
            std::uint8_t r = 255u;
            std::uint8_t g = 255u;
            std::uint8_t b = 255u;
            if (!ParseNamedRgb(action.stringValue, r, g, b)) {
                res.accepted = false;
                res.errorMessage = "invalid illumination_color";
                return res;
            }
            illumR_ = r;
            illumG_ = g;
            illumB_ = b;
            sessionSnapshot_.PushAction(action);
            sessionSnapshot_.SetVisualCheck("color_reflection_transmission_tested", true, action.timestampMs);
            res.accepted = true;
        } else if (action.controlId == "object_base_color") {
            std::uint8_t r = 0u;
            std::uint8_t g = 0u;
            std::uint8_t b = 0u;
            if (!ParseNamedRgb(action.stringValue, r, g, b)) {
                res.accepted = false;
                res.errorMessage = "invalid object_base_color";
                return res;
            }
            objectBaseColor_ = action.stringValue;
            sessionSnapshot_.PushAction(action);
            sessionSnapshot_.SetVisualCheck("color_reflection_transmission_tested", true, action.timestampMs);
            res.accepted = true;
        } else {
            res.accepted = false;
            res.errorMessage = "unhandled ch02_dispersion_color control_id";
            return res;
        }
    }

    if (sessionSnapshot_.stage == InquiryStage::CognitiveConflict) {
        sessionSnapshot_.stage = InquiryStage::HandsOnInquiry;
    }

    if (misconceptions != nullptr) {
        misconceptions->SyncVisualObservations(sessionSnapshot_.visualChecks);

        if (labMode_ == OpticsLabMode::ConvexLens) {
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
    }

    sessionSnapshot_.chapterId = std::string(ChapterId());
    sessionSnapshot_.labId = std::string(LabId());
    if (labMode_ == OpticsLabMode::ConvexLens) {
        sessionSnapshot_.domainState = BuildOpticsState();
    } else {
        sessionSnapshot_.domainState = BuildOpticsPhenomenaState();
    }
    if (misconceptions != nullptr) {
        misconceptions->PopulateSnapshot(sessionSnapshot_);
    }
    return res;
}

PhysicsSnapshot OpticsEngine::Snapshot(const MisconceptionEngine* misconceptions) const {
    PhysicsSnapshot out = sessionSnapshot_;
    out.chapterId = std::string(ChapterId());
    out.labId = std::string(LabId());
    if (labMode_ == OpticsLabMode::ConvexLens) {
        out.domainState = BuildOpticsState();
    } else {
        out.domainState = BuildOpticsPhenomenaState();
    }
    if (misconceptions != nullptr) {
        misconceptions->PopulateSnapshot(out);
    }
    return out;
}

std::string OpticsEngine::BuildCompactSnapshotJson(
    InquiryStage stage,
    MisconceptionTag activeTag) const {
    PhysicsSnapshotBuilder builder;
    if (labMode_ == OpticsLabMode::ConvexLens) {
        const LensImagingResult r = Evaluate();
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
    if (labMode_ == OpticsLabMode::PlaneMirror) {
        const PlaneMirrorResult pm = CurrentPlaneMirror();
        return builder
            .SetContext(2u, 1u, stage, MisconceptionEngine::TagCode(activeTag))
            .AddNumber("h_obj_cm", pm.objectHeightCm, 1)
            .AddNumber("h_img_cm", pm.imageHeightCm, 1)
            .AddNumber("u_cm", pm.uCm, 1)
            .AddNumber("v_cm", pm.vCm, 1)
            .AddNumber("alpha_deg", pm.visualAngleDeg, 1)
            .BuildJson();
    }
    if (labMode_ == OpticsLabMode::ReflectionProtractor) {
        const ReflectionResult rf = CurrentReflection();
        return builder
            .SetContext(2u, 2u, stage, MisconceptionEngine::TagCode(activeTag))
            .AddNumber("i_deg", rf.incidentAngleDeg, 1)
            .AddNumber("r_deg", rf.reflectedAngleDeg, 1)
            .AddNumber("rot_deg", rf.mirrorRotationDeg, 1)
            .AddNumber("defl_deg", rf.reflectedDeflectionDeg, 1)
            .BuildJson();
    }
    if (labMode_ == OpticsLabMode::PinholeShadow) {
        const PinholeResult ph = CurrentPinhole();
        return builder
            .SetContext(2u, 3u, stage, MisconceptionEngine::TagCode(activeTag))
            .AddNumber("ap_mm", ph.apertureMm, 1)
            .AddNumber("mag", ph.imageMagnification, 2)
            .AddString("shape", pinholeShape_)
            .AddString("regime", ph.regimeCode)
            .BuildJson();
    }
    const DispersionColorResult dc = CurrentDispersionColor();
    return builder
        .SetContext(2u, 4u, stage, MisconceptionEngine::TagCode(activeTag))
        .AddString("obj", objectBaseColor_)
        .AddString("perceived", dc.perceivedColor)
        .AddNumber("red_deg", dc.redDeviationDeg, 1)
        .AddNumber("violet_deg", dc.violetDeviationDeg, 1)
        .BuildJson();
}

} // namespace enjoyclass
