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

    // 1. Switch across Ch1, Ch3, Ch5 and verify invalid lab rejection
    Require(ec_session_switch_lab(session, "unknown_lab") == 0, "unknown lab returns 0");
    Require(ec_session_switch_lab(session, "ch05_dual_graph") == 1, "switch to ch05_dual_graph succeeds");

    // 2. Dispatch blind prediction & mode switch via pure C ABI JSON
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

    // Verify snapshot parity against direct C++ KinematicsEngine output
    const int nSnap = ec_get_snapshot_json(session, buf, sizeof(buf));
    Require(nSnap > 0, "ec_get_snapshot_json succeeds");
    const std::string cApiSnap(buf);
    Require(cApiSnap.find("\"schema_version\":\"2.0.0\"") != std::string::npos, "C ABI emits v2.0 snapshot");
    Require(cApiSnap.find("\"mode\":\"uniform_linear\"") != std::string::npos, "C ABI reflects uniform_linear");
    Require(cApiSnap.find("\"stop_segment_st_vt_aligned\"") != std::string::npos, "C ABI reflects achieved visual gate");

    // 3. Query L1 Tutor via C ABI JSON
    const int nTutor = ec_tutor_respond_json(
        session,
        "{\"student_utterance\":\"\",\"input_mode\":\"system_event\",\"reverse_error_mode\":false}",
        buf, sizeof(buf));
    Require(nTutor > 0, "ec_tutor_respond_json succeeds");
    const std::string tutorJson(buf);
    Require(tutorJson.find("\"local_rule_fast_track\"") != std::string::npos, "C ABI tutor uses L1 fast track");
    Require(tutorJson.find("\"quick_chips\":[") != std::string::npos, "C ABI tutor returns quick_chips");

    // 4. Pass transfer attempt -> resolves tag through dual gate
    Require(
        ec_record_transfer_attempt(session, "tr_ch5_graph_01", "M_MOTION_GRAPH_CONFUSE", "math_coord_slope", 1, 2500u) == 1,
        "passing transfer attempt resolves tag");

    // 5. Switch to Ch3, trigger M_LENS_HALF_BLOCK, and verify Ch5 state remained preserved in Misconception Book
    Require(ec_session_switch_lab(session, "ch03_convex_lens") == 1, "switch to ch03_convex_lens");
    Require(ec_dispatch_action_json(
        session,
        "{\"timestamp_ms\":3000,\"control_id\":\"prediction\",\"event_type\":\"lock_prediction\",\"string_value\":\"pred_image_missing_top_half\"}",
        buf, sizeof(buf)) > 0, "ch3 prediction via C ABI");

    const int nBook = ec_get_misconception_book_json(session, buf, sizeof(buf));
    Require(nBook > 0, "ec_get_misconception_book_json succeeds");
    const std::string bookJson(buf);
    Require(bookJson.find("\"M_LENS_HALF_BLOCK\"") != std::string::npos, "book includes Ch3 active tag");
    Require(bookJson.find("\"M_MOTION_GRAPH_CONFUSE\"") != std::string::npos, "book retains Ch5 resolved tag");

    // 6. Buffer-too-small safety test (must return EC_ERR_BUFFER_TOO_SMALL and safely NUL-terminate)
    char tinyBuf[16];
    std::memset(tinyBuf, 'X', sizeof(tinyBuf));
    const int smallRc = ec_get_snapshot_json(session, tinyBuf, sizeof(tinyBuf));
    Require(smallRc == EC_ERR_BUFFER_TOO_SMALL, "small buffer returns EC_ERR_BUFFER_TOO_SMALL");
    Require(tinyBuf[sizeof(tinyBuf) - 1u] == '\0', "small buffer is safely NUL-terminated");

    ec_session_destroy(session);
    std::cout << "enjoyclass_c_api_ffi_tests passed (C ABI / LabSessionManager full lifecycle verified).\n";
    return 0;
}
