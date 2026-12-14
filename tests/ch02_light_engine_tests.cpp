#include <cmath>
#include <cstdlib>
#include <iostream>
#include <string>

#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/OpticsEngine.hpp"

namespace {

bool NearlyEqual(double a, double b, double eps = 1e-2) {
    return std::fabs(a - b) <= eps;
}

void Require(bool condition, const char* message) {
    if (!condition) {
        std::cerr << "[FAIL] " << message << "\n";
        std::exit(1);
    }
}

} // namespace

int main() {
    using namespace enjoyclass;

    // 1. Exp 1 (ch02_plane_mirror): Equal height & symmetric distance, visual angle shrinks with distance
    {
        const auto nearMirror = OpticsEngine::EvaluatePlaneMirror(160.0, 80.0, 90.0);
        const auto farMirror = OpticsEngine::EvaluatePlaneMirror(160.0, 240.0, 90.0);
        Require(NearlyEqual(nearMirror.imageHeightCm, 160.0), "near image height == 160cm");
        Require(NearlyEqual(farMirror.imageHeightCm, 160.0), "far image height still == 160cm");
        Require(NearlyEqual(farMirror.vCm, 240.0), "symmetric image distance v == u == 240cm");
        Require(!farMirror.screenHasImage, "plane mirror virtual image does not form on screen");
        Require(nearMirror.visualAngleDeg > farMirror.visualAngleDeg, "visual angle shrinks when stepping back");
        Require(NearlyEqual(farMirror.visualAngleDeg, 18.92, 0.2), "visual angle matches 2*atan(160/960)");

        const auto tilted = OpticsEngine::EvaluatePlaneMirror(160.0, 80.0, 75.0);
        Require(!tilted.coincidesOnTable, "tilted glass plate prevents tabletop candle coincidence");

        OpticsEngine eng(OpticsLabMode::PlaneMirror);
        MisconceptionEngine misc;
        Require(eng.ChapterId() == "g8a_ch02" && eng.LabId() == "ch02_plane_mirror", "Ch2 Exp 1 IDs");

        const auto pred = eng.DispatchAction(
            ActionEvent{1000u, "prediction", "lock_prediction", 0.0, "pred_mirror_far_smaller"}, &misc);
        Require(pred.accepted && pred.newlyTriggeredTags.size() == 1u &&
                pred.newlyTriggeredTags[0] == MisconceptionTag::M_OPT_MIRROR_SIZE,
                "pred_mirror_far_smaller triggers M_OPT_MIRROR_SIZE");

        Require(eng.DispatchAction(ActionEvent{1500u, "mirror_u_cm", "drag_end", 240.0, ""}, &misc).accepted,
                "drag u to 240cm");
        Require(eng.DispatchAction(ActionEvent{2000u, "virtual_screen_card", "toggle", 1.0, "on"}, &misc).accepted,
                "check virtual screen card");

        const PhysicsSnapshot snap = eng.Snapshot(&misc);
        Require(snap.IsVisualCheckAchieved("mirror_ruler_height_measured"), "ruler height check achieved");
        Require(snap.IsVisualCheckAchieved("mirror_symmetry_verified"), "symmetry check achieved");
        Require(misc.GetRecord(MisconceptionTag::M_OPT_MIRROR_SIZE).status == MisconceptionStatus::Verifying,
                "M_OPT_MIRROR_SIZE promoted to Verifying");
        const std::string json = snap.ToJson();
        Require(json.find("\"kind\":\"optics_phenomena\"") != std::string::npos, "kind is optics_phenomena");
        Require(json.find("\"sub_mode\":\"plane_mirror\"") != std::string::npos, "sub_mode is plane_mirror");
        Require(json.find("\"image_height_cm\":160.0") != std::string::npos, "image_height_cm serialized");
        Require(eng.BuildCompactSnapshotJson(InquiryStage::MicroModelView, MisconceptionTag::M_OPT_MIRROR_SIZE).size() <= 512u,
                "compact plane mirror snapshot <= 512B");
    }

    // 2. Exp 2 (ch02_reflection_protractor): Normal 0-deg reference & 2*deltaTheta mirror rotation theorem
    {
        const auto base = OpticsEngine::EvaluateReflection(30.0, 0.0, false, false);
        Require(NearlyEqual(base.incidentAngleDeg, 60.0), "30deg surface angle => 60deg incident angle");
        Require(NearlyEqual(base.reflectedAngleDeg, 60.0), "reflected angle == incident angle == 60deg");

        const auto rotated = OpticsEngine::EvaluateReflection(30.0, 10.0, false, false);
        Require(NearlyEqual(rotated.normalRotationDeg, 10.0), "normal rotates by +10deg");
        Require(NearlyEqual(rotated.incidentAngleDeg, 70.0), "incident angle shifts to 70deg");
        Require(NearlyEqual(rotated.reflectedAngleDeg, 70.0), "reflected angle matches 70deg");
        Require(NearlyEqual(rotated.reflectedDeflectionDeg, 20.0), "reflected ray deflects by 2*deltaTheta = 20deg");

        OpticsEngine eng(OpticsLabMode::ReflectionProtractor);
        MisconceptionEngine misc;
        Require(eng.DispatchAction(
            ActionEvent{1000u, "prediction", "lock_prediction", 0.0, "pred_reflect_surface_angle"}, &misc).accepted,
            "lock reflection prediction");
        Require(eng.DispatchAction(
            ActionEvent{1500u, "mirror_rotate_knob", "drag_end", 10.0, ""}, &misc).accepted,
            "rotate mirror by 10 deg");
        const PhysicsSnapshot snap = eng.Snapshot(&misc);
        Require(snap.IsVisualCheckAchieved("normal_reference_protractor_checked"), "normal check achieved");
        Require(snap.IsVisualCheckAchieved("mirror_rotation_angle_verified"), "rotation check achieved");
        Require(misc.TryResolve(MisconceptionTag::M_OPT_REFLECT_ANGLE, true, snap.visualChecks),
                "M_OPT_REFLECT_ANGLE resolves via dual gate");
        Require(snap.ToJson().find("\"reflected_deflection_deg\":20.0") != std::string::npos,
                "JSON emits reflected_deflection_deg");
    }

    // 3. Exp 3 (ch02_pinhole_shadow): Similar-triangle magnification & aperture sweep regime transition
    {
        const auto sharp = OpticsEngine::EvaluatePinhole(2.0, 20.0, 30.0);
        Require(sharp.imageInverted && sharp.shapeIndependentOfAperture, "2mm pinhole forms sharp inverted image");
        Require(NearlyEqual(sharp.imageMagnification, 1.5), "v/u = 30/20 = 1.5");
        Require(sharp.regimeCode == "sharp_pinhole_image", "2mm regime code");

        const auto wide = OpticsEngine::EvaluatePinhole(40.0, 20.0, 30.0);
        Require(!wide.shapeIndependentOfAperture && wide.regimeCode == "aperture_shaped_spot",
                "40mm hole degrades into aperture-shaped light spot");
        Require(wide.blurFactor > sharp.blurFactor, "blur increases with aperture diameter");

        OpticsEngine eng(OpticsLabMode::PinholeShadow);
        MisconceptionEngine misc;
        Require(eng.DispatchAction(
            ActionEvent{1000u, "prediction", "lock_prediction", 0.0, "pred_shadow_is_image"}, &misc).accepted,
            "lock pinhole prediction");
        Require(eng.DispatchAction(ActionEvent{1500u, "aperture_shape_selector", "toggle", 0.0, "square"}, &misc).accepted,
                "switch aperture shape");
        Require(eng.DispatchAction(ActionEvent{2000u, "pinhole_aperture_slider", "drag_end", 40.0, ""}, &misc).accepted,
                "sweep aperture to 40mm");
        Require(eng.DispatchAction(ActionEvent{2500u, "shadow_compare_toggle", "toggle", 1.0, "on"}, &misc).accepted,
                "toggle shadow compare");

        const PhysicsSnapshot snap = eng.Snapshot(&misc);
        Require(snap.IsVisualCheckAchieved("pinhole_aperture_sweep_observed"), "aperture sweep check achieved");
        Require(snap.IsVisualCheckAchieved("shadow_vs_pinhole_compared"), "shadow compare check achieved");
        Require(misc.GetRecord(MisconceptionTag::M_OPT_SHADOW_IMAGE).status == MisconceptionStatus::Verifying,
                "M_OPT_SHADOW_IMAGE promoted to Verifying");
    }

    // 4. Exp 4 (ch02_dispersion_color): Prism red < violet deviation & RGB reflectance intersection
    {
        const auto blueOnRed = OpticsEngine::EvaluateDispersionColor(0u, 0u, 255u, "red", true, false);
        Require(blueOnRed.redDeviationDeg < blueOnRed.violetDeviationDeg, "violet bends more than red in prism");
        Require(blueOnRed.perceivedColor == "black", "pure blue light on red object appears black");

        const auto greenOnWhite = OpticsEngine::EvaluateDispersionColor(0u, 255u, 0u, "white", true, false);
        Require(greenOnWhite.perceivedColor == "green", "pure green light on white shirt appears green");

        const auto redOnYellow = OpticsEngine::EvaluateDispersionColor(255u, 0u, 0u, "yellow", true, false);
        Require(redOnYellow.perceivedColor == "red", "red light on yellow surface reflects red");

        OpticsEngine eng(OpticsLabMode::DispersionColor);
        Require(eng.DispatchAction(ActionEvent{1000u, "second_prism_recombine", "toggle", 1.0, "on"}).accepted,
                "enable second prism recombine");
        Require(eng.DispatchAction(ActionEvent{1200u, "illumination_color", "toggle", 0.0, "blue"}).accepted,
                "set blue spotlight");
        Require(eng.DispatchAction(ActionEvent{1400u, "object_base_color", "toggle", 0.0, "red"}).accepted,
                "set red skirt");
        const PhysicsSnapshot snap = eng.Snapshot();
        Require(snap.IsVisualCheckAchieved("prism_dispersion_order_checked"), "prism check achieved");
        Require(snap.IsVisualCheckAchieved("color_reflection_transmission_tested"), "color filter check achieved");
        Require(snap.ToJson().find("\"perceived_color\":\"black\"") != std::string::npos,
                "JSON emits perceived_color black");
    }

    std::cout << "enjoyclass_ch02_light_tests passed (Ch2 4 Light Phenomena labs verified).\n";
    return 0;
}
