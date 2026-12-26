#include "enjoyclass/PhysicsSnapshot.hpp"

#include <cmath>
#include <cstdio>
#include <utility>

namespace enjoyclass {

namespace {

void AppendEscapedString(std::string& out, std::string_view value) {
    out.push_back('"');
    for (char ch : value) {
        const auto uc = static_cast<unsigned char>(ch);
        switch (ch) {
            case '"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\b': out += "\\b"; break;
            case '\f': out += "\\f"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (uc < 0x20u) {
                    char buf[8];
                    std::snprintf(buf, sizeof(buf), "\\u%04x", static_cast<unsigned int>(uc));
                    out += buf;
                } else {
                    out.push_back(ch);
                }
                break;
        }
    }
    out.push_back('"');
}

void AppendDouble(std::string& out, double value, int precision = 3) {
    const double safe = std::isfinite(value) ? value : 0.0;
    char buf[64];
    std::snprintf(buf, sizeof(buf), "%.*f", precision, safe);
    out += buf;
}

void AppendBool(std::string& out, bool value) {
    out += value ? "true" : "false";
}

struct DomainStateJsonWriter {
    std::string& out;

    void operator()(std::monostate) const {
        out += "{}";
    }

    void operator()(const KinematicsState& s) const {
        out += "{\"kind\":\"kinematics\",\"mode\":";
        AppendEscapedString(out, s.mode);
        out += ",\"t_s\":";
        AppendDouble(out, s.tSec, 2);
        out += ",\"s_m\":";
        AppendDouble(out, s.sM, 2);
        out += ",\"v_ms\":";
        AppendDouble(out, s.vMs, 2);
        out += ",\"a_ms2\":";
        AppendDouble(out, s.accelMs2, 2);
        out += ",\"st_slope\":";
        AppendDouble(out, s.stSlope, 2);
        out += ",\"st_horizontal\":";
        AppendBool(out, s.stHorizontal);
        out += ",\"vt_horizontal\":";
        AppendBool(out, s.vtHorizontal);
        out += ",\"segment_label\":";
        AppendEscapedString(out, s.segmentLabel);
        out += ",\"cursor_locked\":";
        AppendBool(out, s.cursorLocked);
        out.push_back('}');
    }

    void operator()(const AcousticsState& s) const {
        out += "{\"kind\":\"acoustics\",\"channelA\":{\"freq_hz\":";
        AppendDouble(out, s.channelAFreqHz, 1);
        out += ",\"amp_norm\":";
        AppendDouble(out, s.channelAAmpNorm, 3);
        out += "},\"channelB\":{\"freq_hz\":";
        AppendDouble(out, s.channelBFreqHz, 1);
        out += ",\"amp_norm\":";
        AppendDouble(out, s.channelBAmpNorm, 3);
        out += "},\"waveform_type\":";
        AppendEscapedString(out, s.waveformType);
        out += ",\"timebase_frozen\":";
        AppendBool(out, s.timebaseFrozen);
        out += ",\"mic_live\":";
        AppendBool(out, s.micLive);
        out += ",\"medium\":";
        AppendEscapedString(out, s.medium);
        out += ",\"temperature_c\":";
        AppendDouble(out, s.temperatureC, 1);
        out += ",\"sound_speed_ms\":";
        AppendDouble(out, s.soundSpeedMs, 1);
        out += ",\"fork_stopped_ms\":";
        AppendDouble(out, s.forkStoppedMs, 1);
        out += ",\"wall_dist_m\":";
        AppendDouble(out, s.wallDistM, 1);
        out += ",\"echo_arrived_ms\":";
        AppendDouble(out, s.echoArrivedMs, 1);
        out += ",\"bell_jar_pressure_pa\":";
        AppendDouble(out, s.bellJarPressurePa, 1);
        out += ",\"audible_db\":";
        AppendDouble(out, s.audibleDb, 1);
        out.push_back('}');
    }

    void operator()(const OpticsState& s) const {
        out += "{\"kind\":\"optics\",\"f_cm\":";
        AppendDouble(out, s.fCm, 2);
        out += ",\"u_cm\":";
        AppendDouble(out, s.uCm, 2);
        out += ",\"v_cm\":";
        AppendDouble(out, s.vCm, 2);
        out += ",\"screen_x_cm\":";
        AppendDouble(out, s.screenXCm, 2);
        out += ",\"blur_radius\":";
        AppendDouble(out, s.blurRadius, 3);
        out += ",\"magnification\":";
        AppendDouble(out, s.magnification, 2);
        out += ",\"is_at_focus\":";
        AppendBool(out, s.isAtFocus);
        out += ",\"is_real\":";
        AppendBool(out, s.isReal);
        out += ",\"image_type\":";
        AppendEscapedString(out, s.imageType);
        out += ",\"image_brightness_ratio\":";
        AppendDouble(out, s.imageBrightnessRatio, 2);
        out += ",\"image_completeness\":";
        AppendDouble(out, s.imageCompleteness, 2);
        out += ",\"block_mask\":";
        AppendEscapedString(out, s.blockMask);
        out += ",\"ray_overlay_on\":";
        AppendBool(out, s.rayOverlayOn);
        out += ",\"eye_view_on\":";
        AppendBool(out, s.eyeViewOn);
        out += ",\"rays_total\":";
        out += std::to_string(s.raysTotal);
        out += ",\"rays_reaching_image\":";
        out += std::to_string(s.raysReachingImage);
        out.push_back('}');
    }

    void operator()(const OpticsPhenomenaState& s) const {
        out += "{\"kind\":\"optics_phenomena\",\"sub_mode\":";
        AppendEscapedString(out, s.subMode);
        if (s.subMode == "plane_mirror") {
            out += ",\"object_height_cm\":";
            AppendDouble(out, s.objectHeightCm, 1);
            out += ",\"image_height_cm\":";
            AppendDouble(out, s.imageHeightCm, 1);
            out += ",\"u_cm\":";
            AppendDouble(out, s.uCm, 1);
            out += ",\"v_cm\":";
            AppendDouble(out, s.vCm, 1);
            out += ",\"mirror_tilt_deg\":";
            AppendDouble(out, s.mirrorTiltDeg, 1);
            out += ",\"visual_angle_deg\":";
            AppendDouble(out, s.visualAngleDeg, 1);
            out += ",\"screen_has_image\":";
            AppendBool(out, s.screenHasImage);
        } else if (s.subMode == "reflection_protractor") {
            out += ",\"surface_angle_deg\":";
            AppendDouble(out, s.surfaceAngleDeg, 1);
            out += ",\"incident_angle_deg\":";
            AppendDouble(out, s.incidentAngleDeg, 1);
            out += ",\"reflected_angle_deg\":";
            AppendDouble(out, s.reflectedAngleDeg, 1);
            out += ",\"mirror_rotation_deg\":";
            AppendDouble(out, s.mirrorRotationDeg, 1);
            out += ",\"reflected_deflection_deg\":";
            AppendDouble(out, s.reflectedDeflectionDeg, 1);
            out += ",\"screen_folded\":";
            AppendBool(out, s.screenFolded);
            out += ",\"surface_type\":";
            AppendEscapedString(out, s.surfaceType);
        } else if (s.subMode == "pinhole_shadow") {
            out += ",\"aperture_mm\":";
            AppendDouble(out, s.apertureMm, 1);
            out += ",\"aperture_shape\":";
            AppendEscapedString(out, s.apertureShape);
            out += ",\"u_cm\":";
            AppendDouble(out, s.uCm, 1);
            out += ",\"v_cm\":";
            AppendDouble(out, s.vCm, 1);
            out += ",\"image_inverted\":";
            AppendBool(out, s.imageInverted);
            out += ",\"image_magnification\":";
            AppendDouble(out, s.imageMagnification, 2);
            out += ",\"regime\":";
            AppendEscapedString(out, s.pinholeRegime);
            out += ",\"shadow_compare_on\":";
            AppendBool(out, s.shadowCompareOn);
        } else {
            out += ",\"prism_active\":";
            AppendBool(out, s.prismActive);
            out += ",\"second_prism_recombine\":";
            AppendBool(out, s.secondPrismRecombine);
            out += ",\"red_deviation_deg\":";
            AppendDouble(out, s.redDeviationDeg, 1);
            out += ",\"violet_deviation_deg\":";
            AppendDouble(out, s.violetDeviationDeg, 1);
            out += ",\"illumination_rgb\":[";
            out += std::to_string(static_cast<unsigned int>(s.illuminationR));
            out.push_back(',');
            out += std::to_string(static_cast<unsigned int>(s.illuminationG));
            out.push_back(',');
            out += std::to_string(static_cast<unsigned int>(s.illuminationB));
            out += "],\"object_base_color\":";
            AppendEscapedString(out, s.objectBaseColor);
            out += ",\"perceived_color\":";
            AppendEscapedString(out, s.perceivedColor);
        }
        out.push_back('}');
    }

    void operator()(const ThermalState& s) const {
        out += "{\"kind\":\"thermal\",\"sub_mode\":";
        AppendEscapedString(out, s.subMode);
        out += ",\"substance\":";
        AppendEscapedString(out, s.substance);
        out += ",\"is_crystalline\":";
        AppendBool(out, s.isCrystalline);
        out += ",\"temp_c\":";
        AppendDouble(out, s.tempC, 2);
        out += ",\"melting_point_c\":";
        AppendDouble(out, s.meltingPointC, 1);
        out += ",\"boiling_point_c\":";
        AppendDouble(out, s.boilingPointC, 1);
        out += ",\"phase\":";
        AppendEscapedString(out, s.phase);
        out += ",\"heat_input_w\":";
        AppendDouble(out, s.heatInputW, 1);
        out += ",\"heater_on\":";
        AppendBool(out, s.heaterOn);
        out += ",\"kinetic_bar_locked\":";
        AppendBool(out, s.kineticBarLocked);
        out += ",\"lattice_potential_ratio\":";
        AppendDouble(out, s.latticePotentialRatio, 2);
        out += ",\"elapsed_s\":";
        AppendDouble(out, s.elapsedSec, 1);
        out += ",\"outer_temp_c\":";
        AppendDouble(out, s.outerTempC, 1);
        out += ",\"inner_temp_c\":";
        AppendDouble(out, s.innerTempC, 1);
        out += ",\"delta_t_c\":";
        AppendDouble(out, s.deltaTC, 2);
        out += ",\"heat_flux_w\":";
        AppendDouble(out, s.heatFluxW, 2);
        out += ",\"pressure_kpa\":";
        AppendDouble(out, s.pressureKpa, 1);
        out += ",\"inner_boiling\":";
        AppendBool(out, s.innerBoiling);
        out += ",\"white_gas_scene\":";
        AppendEscapedString(out, s.whiteGasScene);
        out += ",\"room_temp_c\":";
        AppendDouble(out, s.roomTempC, 1);
        out += ",\"magnifier_zone\":";
        AppendEscapedString(out, s.magnifierZone);
        out += ",\"particle_state\":";
        AppendEscapedString(out, s.particleState);
        out += ",\"flow_direction\":";
        AppendEscapedString(out, s.flowDirection);
        out.push_back('}');
    }

    void operator()(const DensityState& s) const {
        out += "{\"kind\":\"density\",\"sub_mode\":";
        AppendEscapedString(out, s.subMode);
        out += ",\"material\":";
        AppendEscapedString(out, s.material);
        out += ",\"state_form\":";
        AppendEscapedString(out, s.stateForm);
        out += ",\"planet\":";
        AppendEscapedString(out, s.planet);
        out += ",\"gravity_n_kg\":";
        AppendDouble(out, s.gravityNPerKg, 2);
        out += ",\"mass_g\":";
        AppendDouble(out, s.massG, 2);
        out += ",\"vol_cm3\":";
        AppendDouble(out, s.volCm3, 2);
        out += ",\"density_gcm3\":";
        AppendDouble(out, s.densityGCm3, 3);
        out += ",\"weight_n\":";
        AppendDouble(out, s.weightN, 2);
        out += ",\"beam_angle_deg\":";
        AppendDouble(out, s.beamAngleDeg, 2);
        out += ",\"rider_g\":";
        AppendDouble(out, s.riderG, 1);
        out += ",\"cut_denominator\":";
        out += std::to_string(s.cutDenominator);
        out += ",\"measure_order\":";
        AppendEscapedString(out, s.measureOrder);
        out += ",\"water_film_g\":";
        AppendDouble(out, s.waterFilmG, 2);
        out += ",\"bubble_vol_cm3\":";
        AppendDouble(out, s.bubbleVolCm3, 2);
        out += ",\"measured_mass_g\":";
        AppendDouble(out, s.measuredMassG, 2);
        out += ",\"measured_vol_cm3\":";
        AppendDouble(out, s.measuredVolCm3, 2);
        out += ",\"measured_density_gcm3\":";
        AppendDouble(out, s.measuredDensityGCm3, 3);
        out += ",\"error_percent\":";
        AppendDouble(out, s.errorPercent, 2);
        out += ",\"attribute_key\":";
        AppendEscapedString(out, s.attributeKey);
        out += ",\"attribute_summary\":";
        AppendEscapedString(out, s.attributeSummary);
        out.push_back('}');
    }

    void operator()(const MechanicsState& s) const {
        out += "{\"kind\":\"mechanics\",\"sub_mode\":";
        AppendEscapedString(out, s.subMode);
        out += ",\"gravity_n_kg\":";
        AppendDouble(out, s.gravityNPerKg, 2);
        out += ",\"mass_kg\":";
        AppendDouble(out, s.massKg, 2);
        out += ",\"weight_n\":";
        AppendDouble(out, s.weightN, 2);
        out += ",\"spring_k\":";
        AppendDouble(out, s.springK, 1);
        out += ",\"spring_extension_cm\":";
        AppendDouble(out, s.springExtensionCm, 2);
        out += ",\"elastic_limit_exceeded\":";
        AppendBool(out, s.elasticLimitExceeded);
        out += ",\"slope_deg\":";
        AppendDouble(out, s.slopeDeg, 1);
        out += ",\"plumb_angle_deg\":";
        AppendDouble(out, s.plumbAngleDeg, 1);
        out += ",\"normal_n\":";
        AppendDouble(out, s.normalN, 2);
        out += ",\"mu\":";
        AppendDouble(out, s.mu, 2);
        out += ",\"pull_n\":";
        AppendDouble(out, s.pullN, 2);
        out += ",\"max_static_friction_n\":";
        AppendDouble(out, s.maxStaticFrictionN, 2);
        out += ",\"friction_n\":";
        AppendDouble(out, s.frictionN, 2);
        out += ",\"pull_speed_ms\":";
        AppendDouble(out, s.pullSpeedMs, 2);
        out += ",\"sliding\":";
        AppendBool(out, s.sliding);
        out += ",\"walk_push_mode\":";
        AppendBool(out, s.walkPushMode);
        out += ",\"friction_direction\":";
        AppendEscapedString(out, s.frictionDirection);
        out += ",\"table_present\":";
        AppendBool(out, s.tablePresent);
        out += ",\"support_force_active\":";
        AppendBool(out, s.supportForceActive);
        out += ",\"reaction_force_active\":";
        AppendBool(out, s.reactionForceActive);
        out += ",\"same_body_highlight\":";
        AppendBool(out, s.sameBodyHighlight);
        out += ",\"v0_ms\":";
        AppendDouble(out, s.v0Ms, 2);
        out += ",\"v_ms\":";
        AppendDouble(out, s.vMs, 2);
        out += ",\"accel_ms2\":";
        AppendDouble(out, s.accelMs2, 2);
        out += ",\"brake_force_n\":";
        AppendDouble(out, s.brakeForceN, 2);
        out += ",\"accel_mag\":";
        AppendDouble(out, s.accelMag, 2);
        out += ",\"stop_dist_m\":";
        AppendDouble(out, s.stopDistM, 2);
        out += ",\"infinite_glide\":";
        AppendBool(out, s.infiniteGlide);
        out += ",\"ref_mass_kg\":";
        AppendDouble(out, s.refMassKg, 2);
        out += ",\"ref_v0_ms\":";
        AppendDouble(out, s.refV0Ms, 2);
        out += ",\"ref_accel_mag\":";
        AppendDouble(out, s.refAccelMag, 2);
        out.push_back('}');
    }

    void operator()(const FluidBuoyancyState& s) const {
        out += "{\"kind\":\"fluid_buoyancy\",\"sub_mode\":";
        AppendEscapedString(out, s.subMode);
        out += ",\"gravity_n_kg\":";
        AppendDouble(out, s.gravityNPerKg, 2);
        out += ",\"placement_mode\":";
        AppendEscapedString(out, s.placementMode);
        out += ",\"mass_kg\":";
        AppendDouble(out, s.massKg, 2);
        out += ",\"weight_n\":";
        AppendDouble(out, s.weightN, 2);
        out += ",\"slope_deg\":";
        AppendDouble(out, s.slopeDeg, 1);
        out += ",\"hand_force_n\":";
        AppendDouble(out, s.handForceN, 2);
        out += ",\"press_n\":";
        AppendDouble(out, s.pressN, 2);
        out += ",\"contact_area_m2\":";
        AppendDouble(out, s.contactAreaM2, 4);
        out += ",\"solid_pressure_pa\":";
        AppendDouble(out, s.solidPressurePa, 1);
        out += ",\"sponge_depth_mm\":";
        AppendDouble(out, s.spongeDepthMm, 2);
        out += ",\"vessel_shape\":";
        AppendEscapedString(out, s.vesselShape);
        out += ",\"liquid_density_kg_m3\":";
        AppendDouble(out, s.liquidDensityKgM3, 1);
        out += ",\"depth_cm\":";
        AppendDouble(out, s.depthCm, 1);
        out += ",\"pressure_pa\":";
        AppendDouble(out, s.pressurePa, 1);
        out += ",\"utube_delta_h_cm\":";
        AppendDouble(out, s.utubeDeltaHCm, 2);
        out += ",\"p_out_kpa\":";
        AppendDouble(out, s.pOutKpa, 2);
        out += ",\"p_in_kpa\":";
        AppendDouble(out, s.pInKpa, 2);
        out += ",\"delta_p_kpa\":";
        AppendDouble(out, s.deltaPKpa, 2);
        out += ",\"torricelli_mmhg\":";
        AppendDouble(out, s.torricelliMmHg, 1);
        out += ",\"cup_sealed\":";
        AppendBool(out, s.cupSealed);
        out += ",\"block_height_cm\":";
        AppendDouble(out, s.blockHeightCm, 1);
        out += ",\"block_area_cm2\":";
        AppendDouble(out, s.blockAreaCm2, 1);
        out += ",\"block_volume_l\":";
        AppendDouble(out, s.blockVolumeL, 3);
        out += ",\"winch_depth_cm\":";
        AppendDouble(out, s.winchDepthCm, 1);
        out += ",\"v_disp_l\":";
        AppendDouble(out, s.vDispL, 3);
        out += ",\"f_buoy_n\":";
        AppendDouble(out, s.fBuoyN, 2);
        out += ",\"g_disp_n\":";
        AppendDouble(out, s.gDispN, 2);
        out += ",\"spring_scale_n\":";
        AppendDouble(out, s.springScaleN, 2);
        out += ",\"submerged\":";
        AppendBool(out, s.submerged);
        out += ",\"stone_dropped\":";
        AppendBool(out, s.stoneDropped);
        out += ",\"stone_mass_kg\":";
        AppendDouble(out, s.stoneMassKg, 2);
        out += ",\"stone_density_kg_m3\":";
        AppendDouble(out, s.stoneDensityKgM3, 1);
        out += ",\"boat_vdisp_l\":";
        AppendDouble(out, s.boatVDispL, 3);
        out += ",\"stone_vdisp_l\":";
        AppendDouble(out, s.stoneVDispL, 3);
        out += ",\"pool_area_m2\":";
        AppendDouble(out, s.poolAreaM2, 3);
        out += ",\"water_level_delta_mm\":";
        AppendDouble(out, s.waterLevelDeltaMm, 2);
        out += ",\"iron_vdisp_l\":";
        AppendDouble(out, s.ironVDispL, 3);
        out += ",\"cork_vdisp_l\":";
        AppendDouble(out, s.corkVDispL, 3);
        out.push_back('}');
    }

    void operator()(const MicroCosmicState& s) const {
        out += "{\"kind\":\"micro_cosmic\",\"sub_mode\":";
        AppendEscapedString(out, s.subMode);
        out += ",\"log_scale\":";
        AppendDouble(out, s.logScale, 2);
        out += ",\"scale_label\":";
        AppendEscapedString(out, s.scaleLabel);
        out += ",\"airflow_on\":";
        AppendBool(out, s.airflowOn);
        out += ",\"dust_settling\":";
        AppendBool(out, s.dustSettling);
        out += ",\"brownian_visible\":";
        AppendBool(out, s.brownianVisible);
        out += ",\"rub_pair\":";
        AppendEscapedString(out, s.rubPair);
        out += ",\"rub_count\":";
        out += std::to_string(s.rubCount);
        out += ",\"total_protons\":";
        out += std::to_string(s.totalProtons);
        out += ",\"total_electrons\":";
        out += std::to_string(s.totalElectrons);
        out += ",\"transferred_electrons\":";
        out += std::to_string(s.transferredElectrons);
        out += ",\"rod_net_charge\":";
        out += std::to_string(s.rodNetCharge);
        out += ",\"cloth_net_charge\":";
        out += std::to_string(s.clothNetCharge);
        out += ",\"rod_dist_cm\":";
        AppendDouble(out, s.rodDistCm, 1);
        out += ",\"paper_near_charge\":";
        AppendEscapedString(out, s.paperNearCharge);
        out += ",\"paper_attracted\":";
        AppendBool(out, s.paperAttracted);
        out.push_back('}');
    }
};

} // namespace

bool PhysicsSnapshot::LockPrediction(std::string_view predictionId) {
    if (predictionId.empty() || !lockedPredictionId.empty()) {
        return false;
    }
    lockedPredictionId.assign(predictionId.data(), predictionId.size());
    return true;
}

void PhysicsSnapshot::PushAction(ActionEvent event) {
    if (recentActions.size() >= kMaxRecentActions) {
        const std::size_t excess = recentActions.size() - kMaxRecentActions + 1u;
        recentActions.erase(
            recentActions.begin(),
            recentActions.begin() + static_cast<std::ptrdiff_t>(excess));
    }
    recentActions.push_back(std::move(event));
}

void PhysicsSnapshot::SetVisualCheck(
    std::string_view checkId,
    bool achieved,
    std::uint64_t achievedAtMs) {
    if (checkId.empty()) {
        return;
    }
    for (auto& flag : visualChecks) {
        if (flag.checkId == checkId) {
            flag.achieved = achieved;
            if (achieved) {
                flag.achievedAtMs = achievedAtMs;
            }
            return;
        }
    }
    visualChecks.push_back(VisualObservationFlag{
        std::string(checkId),
        achieved,
        achieved ? achievedAtMs : 0u,
    });
}

bool PhysicsSnapshot::IsVisualCheckAchieved(std::string_view checkId) const noexcept {
    for (const auto& flag : visualChecks) {
        if (flag.checkId == checkId && flag.achieved) {
            return true;
        }
    }
    return false;
}

void PhysicsSnapshot::ResetSession() {
    tickMs = 0u;
    stage = InquiryStage::CognitiveConflict;
    lockedPredictionId.clear();
    visualChecks.clear();
    recentActions.clear();
    misconceptions.clear();
    domainState = std::monostate{};
}

std::string PhysicsSnapshot::ToJson() const {
    std::string out;
    out.reserve(512u);

    out += "{\"schema_version\":";
    AppendEscapedString(out, schemaVersion.empty() ? kSchemaVersion : std::string_view(schemaVersion));
    out += ",\"session_id\":";
    AppendEscapedString(out, sessionId);
    out += ",\"chapter_id\":";
    AppendEscapedString(out, chapterId);
    out += ",\"lab_id\":";
    AppendEscapedString(out, labId);
    out += ",\"tick_ms\":";
    out += std::to_string(tickMs);
    out += ",\"stage\":";
    out += std::to_string(static_cast<int>(stage));
    out += ",\"locked_prediction_id\":";
    AppendEscapedString(out, lockedPredictionId);

    out += ",\"visual_checks\":[";
    for (std::size_t i = 0u; i < visualChecks.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        out += "{\"check_id\":";
        AppendEscapedString(out, visualChecks[i].checkId);
        out += ",\"achieved\":";
        AppendBool(out, visualChecks[i].achieved);
        out += ",\"achieved_at_ms\":";
        out += std::to_string(visualChecks[i].achievedAtMs);
        out.push_back('}');
    }
    out.push_back(']');

    out += ",\"recent_actions\":[";
    for (std::size_t i = 0u; i < recentActions.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        out += "{\"timestamp_ms\":";
        out += std::to_string(recentActions[i].timestampMs);
        out += ",\"control_id\":";
        AppendEscapedString(out, recentActions[i].controlId);
        out += ",\"event_type\":";
        AppendEscapedString(out, recentActions[i].eventType);
        out += ",\"numeric_value\":";
        AppendDouble(out, recentActions[i].numericValue, 3);
        out += ",\"string_value\":";
        AppendEscapedString(out, recentActions[i].stringValue);
        out.push_back('}');
    }
    out.push_back(']');

    out += ",\"misconceptions\":[";
    for (std::size_t i = 0u; i < misconceptions.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        out += "{\"tag_id\":";
        AppendEscapedString(out, misconceptions[i].tagId);
        out += ",\"state\":";
        AppendEscapedString(out, StatusCode(misconceptions[i].status));
        out += ",\"trigger_source\":";
        AppendEscapedString(out, TriggerSourceCode(misconceptions[i].triggerSource));
        out += ",\"socratic_tier\":";
        out += std::to_string(static_cast<unsigned int>(misconceptions[i].socraticTier));
        out += ",\"stuck_turns\":";
        out += std::to_string(static_cast<unsigned int>(misconceptions[i].stuckTurns));
        out += ",\"relapse_count\":";
        out += std::to_string(misconceptions[i].relapseCount);
        out.push_back('}');
    }
    out.push_back(']');

    out += ",\"domain_state\":";
    std::visit(DomainStateJsonWriter{out}, domainState);
    out.push_back('}');
    return out;
}

} // namespace enjoyclass
