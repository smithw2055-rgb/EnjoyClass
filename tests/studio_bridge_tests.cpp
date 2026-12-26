#include <cstdlib>
#include <iostream>
#include <string>
#include <vector>

#include "PhysicsCoreBridge.hpp"
#include "StudioAudioHost.hpp"
#include "enjoyclass/EnjoyClassCApi.h"

namespace {

void Require(bool condition, const char* message) {
    if (!condition) {
        std::cerr << "[FAIL] " << message << "\n";
        std::exit(1);
    }
}

} // namespace

int main() {
    using namespace enjoyclass;

    // 1. PhysicsCoreBridge single-source-of-truth end-to-end test
    {
        StudioBridgeConfig cfg;
        cfg.studentId = "bridge_stu_01";
        cfg.curriculumRootDir = std::string(ENJOYCLASS_CURRICULUM_ROOT);
        cfg.enableEnvCloudLlm = false; // Deterministic L1 test in CI

        PhysicsCoreBridge bridge(cfg);
        Require(bridge.LoadedTransferCount() == 86u, "bridge loaded all 86 curriculum transfer items (32 G8A + 54 G8B)");
        Require(!bridge.IsCloudLlmEnabled(), "env cloud LLM disabled cleanly");

        // Switch across Ch2 -> Ch4 -> Ch5 via single source of truth
        Require(bridge.SwitchLab("ch02_plane_mirror"), "switch to ch02_plane_mirror");
        const std::string ch2Snap = bridge.DispatchActionJson(
            "{\"timestamp_ms\":1000,\"control_id\":\"mirror_u_cm\",\"event_type\":\"drag_end\",\"numeric_value\":240.0}");
        Require(ch2Snap.find("\"visual_angle_deg\":18.9") != std::string::npos,
                "bridge computes exact 2*atan visual angle (18.9 deg) instead of UI linear approximation");

        // Ch4: Heater off stalls melting (unlike old MainWindow.rs time-only curve)
        Require(bridge.SwitchLab("ch04_crystal_melt"), "switch to ch04_crystal_melt");
        const std::string ch4Mid = bridge.DispatchActionJson(
            "{\"timestamp_ms\":2000,\"control_id\":\"advance_time_s\",\"event_type\":\"drag_end\",\"numeric_value\":60.0}");
        Require(ch4Mid.find("\"lattice_potential_ratio\":0.50") != std::string::npos, "ice melts to 50% at 60s");
        Require(!bridge.DispatchActionJson(
            "{\"timestamp_ms\":2100,\"control_id\":\"toggle_heater\",\"event_type\":\"toggle\",\"string_value\":\"off\"}").empty(),
            "turn heater off");
        const std::string ch4Stalled = bridge.DispatchActionJson(
            "{\"timestamp_ms\":2500,\"control_id\":\"advance_time_s\",\"event_type\":\"drag_end\",\"numeric_value\":30.0}");
        Require(ch4Stalled.find("\"lattice_potential_ratio\":0.50") != std::string::npos,
                "bridge stalls melting when heater is off");

        // Non-blocking async tutor streaming event queue
        Require(bridge.SwitchLab("ch05_dual_graph"), "switch to ch05_dual_graph");
        Require(!bridge.DispatchActionJson(
            "{\"timestamp_ms\":3000,\"control_id\":\"prediction\",\"event_type\":\"lock_prediction\",\"string_value\":\"pred_motion_st_horizontal_uniform\"}").empty(),
            "lock Ch5 prediction");
        bridge.BeginTutorRespondAsync("{\"student_utterance\":\"\",\"input_mode\":\"system_event\",\"reverse_error_mode\":false}");

        std::size_t tokenEvents = 0u;
        bool sawComplete = false;
        std::string ev;
        while (bridge.PollTutorEventJson(ev)) {
            if (ev.find("\"type\":\"token\"") != std::string::npos) {
                ++tokenEvents;
            } else if (ev.find("\"type\":\"complete\"") != std::string::npos) {
                sawComplete = true;
                Require(ev.find("\"stop_segment_highlight\"") != std::string::npos, "complete event carries highlight");
            }
        }
        Require(tokenEvents >= 1u && sawComplete, "async tutor poll delivered token deltas + complete event");

        // Dynamic transfer item rotation from 29-item bank
        const std::string q1 = bridge.GetNextTransferItemJson("M_MOTION_GRAPH_CONFUSE");
        Require(q1.find("\"tr_ch5_graph_01\"") != std::string::npos, "first Ch5 transfer item selected");
        const std::string q2 = bridge.GetNextTransferItemJson("M_MOTION_GRAPH_CONFUSE", "tr_ch5_graph_01");
        Require(q2.find("\"tr_ch5_graph_02\"") != std::string::npos, "retest rotates to second Ch5 transfer item");

        // Immediate sync-lesson & capstone persistence
        Require(bridge.SaveSyncLesson(SyncLessonRecord{
            "bridge_stu_01", 6, 3, 7, 0, 2, "替代物重合", "光屏无像", "虚像无法投屏", 4000u}),
            "SaveSyncLesson succeeds");
        Require(bridge.SaveCapstone(CapstoneRecord{"bridge_stu_01", 0, "坡高越高用时越短", 4100u}),
                "SaveCapstone succeeds");
        const std::string syncJson = bridge.GetSyncStateJson();
        Require(syncJson.find("\"section\":6") != std::string::npos, "sync state JSON includes section 6");
        Require(syncJson.find("坡高越高用时越短") != std::string::npos, "sync state JSON includes capstone 0");
    }

    // 2. Extended C ABI check (load_curriculum_dir + async poll + transfer item + sync state)
    {
        EcSessionHandle h = ec_session_create("c_api_bridge_01");
        Require(h != nullptr, "ec_session_create succeeds");
        Require(ec_session_load_curriculum_dir(h, ENJOYCLASS_CURRICULUM_ROOT) == 86,
                "C ABI loads 86 curriculum transfer items (32 G8A + 54 G8B)");
        Require(ec_session_switch_lab(h, "ch09_buoyancy_depth") == 1,
                "C ABI switches to G8B ch09_buoyancy_depth lab");
        char g8bBuf[4096];
        Require(ec_get_next_transfer_item_json(h, "M_BUOY_STONE_BOAT", "", g8bBuf, sizeof(g8bBuf)) > 0 &&
                std::string(g8bBuf).find("tr_ch9_buoy_boat_01") != std::string::npos,
                "C ABI fetches G8B M_BUOY_STONE_BOAT transfer item");

        char buf[4096];
        Require(ec_get_next_transfer_item_json(h, "M_LENS_HALF_BLOCK", "", buf, sizeof(buf)) > 0,
                "C ABI fetches M_LENS_HALF_BLOCK transfer item");
        Require(std::string(buf).find("tr_ch3_lens_half_block_01") != std::string::npos,
                "C ABI returned expected Ch3 transfer item");

        Require(ec_tutor_respond_async(h, "{\"student_utterance\":\"\",\"input_mode\":\"system_event\"}") == 1,
                "C ABI queues async tutor request");
        bool gotComplete = false;
        for (int i = 0; i < 64; ++i) {
            const int rc = ec_tutor_poll_event_json(h, buf, sizeof(buf));
            if (rc == 0) {
                break;
            }
            Require(rc > 0, "C ABI poll succeeds");
            if (std::string(buf).find("\"type\":\"complete\"") != std::string::npos) {
                gotComplete = true;
            }
        }
        Require(gotComplete, "C ABI async tutor poll reached complete event");

        Require(ec_save_sync_lesson(h, 14, 3, 7, 0, 1, "对照盘", "实验盘", "风速加快蒸发", 5000u) == 1,
                "C ABI saves sync lesson");
        Require(ec_save_capstone(h, 8, "冷杯外壁液化", 5100u) == 1, "C ABI saves capstone");
        Require(ec_get_sync_state_json(h, buf, sizeof(buf)) > 0, "C ABI reads sync state JSON");
        Require(std::string(buf).find("风速加快蒸发") != std::string::npos, "C ABI sync JSON contains lesson reason");

        ec_session_destroy(h);
    }

    // 3. StudioAudioHost headless deterministic audio/mic/voice-slot comparison verification
    {
        StudioAudioHost audio(true);
        audio.ProcessCommand("ec-audio:mic|action=start", 1.0f);
        Require(audio.IsMicLive() && !audio.IsRealMicHardwareOpen(), "headless mic enters deterministic demo mode");
        audio.ProcessCommand("ec-audio:demo_voice|slot=A|preset=soft_high", 1.0f);
        audio.ProcessCommand("ec-audio:demo_voice|slot=B|preset=loud_low", 1.0f);
        Require(audio.HasSlotA() && audio.HasSlotB(), "both voice comparison slots A and B populated");
        const std::string payload = audio.BuildTelemetryPayload();
        Require(payload.find("sim|1|1|1|") == 0u, "telemetry header reports sim mic + slots A/B");
        Require(payload.find("A音调更高") != std::string::npos, "A/B voice comparison identifies A higher pitch");
        Require(payload.find("B响度更大") != std::string::npos, "A/B voice comparison identifies B louder");
        audio.ProcessCommand("ec-audio:play|src=bell_vacuum|freq=440|amp=0.8|pressure=15.0", 0.6f);
        audio.ProcessCommand("ec-audio:pluck|src=ruler|freq=320|amp=0.85|pressure=101.3", 0.72f);
        audio.ProcessCommand("ec-audio:update|src=ruler|freq=480|amp=0.65|pressure=101.3", 0.72f);
        audio.ProcessCommand("ec-audio:stop", 0.0f);
        audio.Shutdown();
    }

    std::cout << "enjoyclass_studio_bridge_tests passed (PhysicsCoreBridge, StudioAudioHost, async polling, 86-item G8A+G8B transfer rotation & unified sync storage verified).\n";
    return 0;
}
