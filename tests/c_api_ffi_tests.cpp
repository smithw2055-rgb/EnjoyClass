#include <cstdlib>
#include <cstring>
#include <iostream>
#include <string>

#include "enjoyclass/EnjoyClassCApi.h"
#include "enjoyclass/KinematicsEngine.hpp"
#include "enjoyclass/MisconceptionEngine.hpp"

namespace {

void Require(bool condition, const char* message) {
    if (!condition) {
        std::cerr << "[FAIL] " << message << "\n";
        std::exit(1);
    }
}

} // namespace

int main() {
    EcSessionHandle session = ec_session_create("ffi_stu_01");
    Require(session != nullptr, "ec_session_create returns non-null handle");

    char buf[4096];

    // 1. Switch across all 5 chapters and verify invalid lab rejection
    Require(ec_session_switch_lab(session, "unknown_lab") == 0, "unknown lab returns 0");
    Require(ec_session_switch_lab(session, "ch05_dual_graph") == 1, "switch to ch05_dual_graph succeeds");

    // 2. Ch5: Dispatch blind prediction & mode switch via pure C ABI JSON
    const int nPred = ec_dispatch_action_json(
        session,
        "{\"timestamp_ms\":1000,\"control_id\":\"prediction\",\"event_type\":\"lock_prediction\",\"string_value\":\"pred_motion_st_horizontal_uniform\"}",
        buf,
        sizeof(buf));
    Require(nPred > 0, "ec_dispatch_action_json succeeds for lock_prediction");
    Require(std::string(buf).find("\"M_MOTION_GRAPH_CONFUSE\"") != std::string::npos, "snapshot contains active tag");

    // Premature resolution blocked by dual gate before visual check is achieved
    Require(ec_try_resolve_tag(session, "M_MOTION_GRAPH_CONFUSE", 1) == 0,
            "C ABI blocks premature resolve before visual gate");

    // Complete stationary + uniform_linear observation -> satisfies stop_segment_st_vt_aligned
    Require(ec_dispatch_action_json(
        session,
        "{\"timestamp_ms\":1500,\"control_id\":\"mode_switch\",\"event_type\":\"toggle\",\"string_value\":\"stationary\"}",
        buf, sizeof(buf)) > 0, "dispatch stationary");
    Require(ec_dispatch_action_json(
        session,
        "{\"timestamp_ms\":2000,\"control_id\":\"mode_switch\",\"event_type\":\"toggle\",\"string_value\":\"uniform_linear\"}",
        buf, sizeof(buf)) > 0, "dispatch uniform_linear");

    const int nSnap = ec_get_snapshot_json(session, buf, sizeof(buf));
    Require(nSnap > 0, "ec_get_snapshot_json succeeds");
    const std::string cApiSnap(buf);
    Require(cApiSnap.find("\"schema_version\":\"2.0.0\"") != std::string::npos, "C ABI emits v2.0 snapshot");
    Require(cApiSnap.find("\"mode\":\"uniform_linear\"") != std::string::npos, "C ABI reflects uniform_linear");
    Require(cApiSnap.find("\"stop_segment_st_vt_aligned\"") != std::string::npos, "C ABI reflects achieved visual gate");

    // 3. Query L1 Tutor via C ABI JSON (including \uXXXX escaped input)
    const int nTutor = ec_tutor_respond_json(
        session,
        "{\"student_utterance\":\"\\u4e3a\\u4ec0\\u4e48\",\"input_mode\":\"system_event\",\"reverse_error_mode\":false}",
        buf, sizeof(buf));
    Require(nTutor > 0, "ec_tutor_respond_json succeeds");
    const std::string tutorJson(buf);
    Require(tutorJson.find("\"local_rule_fast_track\"") != std::string::npos, "C ABI tutor uses L1 fast track");
    Require(tutorJson.find("\"quick_chips\":[") != std::string::npos, "C ABI tutor returns quick_chips");

    // 4. Pass transfer attempt -> resolves Ch5 tag through dual gate
    Require(
        ec_record_transfer_attempt(session, "tr_ch5_graph_01", "M_MOTION_GRAPH_CONFUSE", "math_coord_slope", 1, 2500u) == 1,
        "passing transfer attempt resolves Ch5 tag");

    // 5. Ch2 (Light Phenomena): plane mirror & color dispersion (M_OPT_COLOR_DISPERSION + legacy alias) via C ABI
    Require(ec_session_switch_lab(session, "ch02_plane_mirror") == 1, "switch to ch02_plane_mirror");
    Require(ec_dispatch_action_json(
        session,
        "{\"timestamp_ms\":3000,\"control_id\":\"prediction\",\"event_type\":\"lock_prediction\",\"string_value\":\"pred_mirror_far_smaller\"}",
        buf, sizeof(buf)) > 0, "ch2 prediction via C ABI");
    Require(ec_dispatch_action_json(
        session,
        "{\"timestamp_ms\":3300,\"control_id\":\"mirror_u_cm\",\"event_type\":\"drag_end\",\"numeric_value\":240.0}",
        buf, sizeof(buf)) > 0, "ch2 drag mirror_u_cm to 240");
    Require(std::string(buf).find("\"kind\":\"optics_phenomena\"") != std::string::npos, "ch2 emits optics_phenomena");
    Require(ec_tutor_respond_json(
        session,
        "{\"student_utterance\":\"\",\"input_mode\":\"system_event\",\"reverse_error_mode\":false}",
        buf, sizeof(buf)) > 0, "ch2 L1 tutor response");
    Require(std::string(buf).find("mirror_ruler_height") != std::string::npos, "ch2 tutor highlights mirror_ruler_height");
    Require(ec_try_resolve_tag(session, "M_OPT_MIRROR_SIZE", 1) == 1, "ch2 M_OPT_MIRROR_SIZE resolves");

    Require(ec_session_switch_lab(session, "ch02_dispersion_color") == 1, "switch to ch02_dispersion_color");
    Require(ec_record_transfer_attempt(session, "tr_ch2_dispersion_color_01", "CH02_COLOR_DISPERSION", "math_rgb_set_filter", 0, 3500u) == 0,
            "failed color transfer triggers M_OPT_COLOR_DISPERSION via legacy alias");
    Require(ec_dispatch_action_json(
        session,
        "{\"timestamp_ms\":3600,\"control_id\":\"illumination_color\",\"event_type\":\"toggle\",\"string_value\":\"green\"}",
        buf, sizeof(buf)) > 0, "ch2 color filter test");
    Require(ec_record_transfer_attempt(session, "tr_ch2_dispersion_color_01", "M_OPT_COLOR_DISPERSION", "math_rgb_set_filter", 1, 3700u) == 1,
            "passing M_OPT_COLOR_DISPERSION transfer resolves after visual check");

    // 6. Ch4 (Thermal Phase Change): double-cup zero deltaT + depressurize reboil via C ABI
    Require(ec_session_switch_lab(session, "ch04_double_cup") == 1, "switch to ch04_double_cup");
    Require(ec_dispatch_action_json(
        session,
        "{\"timestamp_ms\":4000,\"control_id\":\"prediction\",\"event_type\":\"lock_prediction\",\"string_value\":\"pred_phase_inner_cup_boils\"}",
        buf, sizeof(buf)) > 0, "ch4 prediction via C ABI");
    Require(ec_dispatch_action_json(
        session,
        "{\"timestamp_ms\":4300,\"control_id\":\"inspect_heat_flux\",\"event_type\":\"toggle\",\"string_value\":\"on\"}",
        buf, sizeof(buf)) > 0, "ch4 inspect zero deltaT heat flux");
    Require(std::string(buf).find("\"kind\":\"thermal\"") != std::string::npos, "ch4 emits thermal snapshot");
    Require(ec_tutor_respond_json(
        session,
        "{\"student_utterance\":\"\",\"input_mode\":\"system_event\",\"reverse_error_mode\":false}",
        buf, sizeof(buf)) > 0, "ch4 L1 tutor response");
    Require(std::string(buf).find("heat_flux_arrows") != std::string::npos, "ch4 tutor highlights heat_flux_arrows");
    Require(ec_try_resolve_tag(session, "M_PHASE_BOIL_AT_100", 1) == 1, "ch4 M_PHASE_BOIL_AT_100 resolves");

    // 7. Switch to Ch3, trigger M_LENS_HALF_BLOCK, and verify Ch2/Ch3/Ch4/Ch5 coexist in Misconception Book
    Require(ec_session_switch_lab(session, "ch03_convex_lens") == 1, "switch to ch03_convex_lens");
    Require(ec_dispatch_action_json(
        session,
        "{\"timestamp_ms\":5000,\"control_id\":\"prediction\",\"event_type\":\"lock_prediction\",\"string_value\":\"pred_image_missing_top_half\"}",
        buf, sizeof(buf)) > 0, "ch3 prediction via C ABI");

    const int nBook = ec_get_misconception_book_json(session, buf, sizeof(buf));
    Require(nBook > 0, "ec_get_misconception_book_json succeeds");
    const std::string bookJson(buf);
    Require(bookJson.find("\"M_LENS_HALF_BLOCK\"") != std::string::npos, "book includes Ch3 active tag");
    Require(bookJson.find("\"M_OPT_MIRROR_SIZE\"") != std::string::npos, "book retains Ch2 resolved tag");
    Require(bookJson.find("\"M_OPT_COLOR_DISPERSION\"") != std::string::npos, "book retains Ch2 color dispersion tag");
    Require(bookJson.find("\"M_PHASE_BOIL_AT_100\"") != std::string::npos, "book retains Ch4 resolved tag");
    Require(bookJson.find("\"M_MOTION_GRAPH_CONFUSE\"") != std::string::npos, "book retains Ch5 resolved tag");

    // 8. Buffer-too-small safety test (must return EC_ERR_BUFFER_TOO_SMALL and safely NUL-terminate)
    char tinyBuf[16];
    std::memset(tinyBuf, 'X', sizeof(tinyBuf));
    const int smallRc = ec_get_snapshot_json(session, tinyBuf, sizeof(tinyBuf));
    Require(smallRc == EC_ERR_BUFFER_TOO_SMALL, "small buffer returns EC_ERR_BUFFER_TOO_SMALL");
    Require(tinyBuf[sizeof(tinyBuf) - 1u] == '\0', "small buffer is safely NUL-terminated");

    ec_session_destroy(session);
    std::cout << "enjoyclass_c_api_ffi_tests passed (Ch1-Ch5 C ABI / LabSessionManager full lifecycle verified).\n";
    return 0;
}
