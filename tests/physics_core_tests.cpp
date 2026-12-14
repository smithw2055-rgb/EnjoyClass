#include <cstdlib>
#include <iostream>
#include <string>
#include <vector>

#include "enjoyclass/CurriculumGraph.hpp"
#include "enjoyclass/IAiTutorProvider.hpp"
#include "enjoyclass/LocalRuleTutorProvider.hpp"
#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/PhysicsSnapshot.hpp"
#include "enjoyclass/TutorOutputGuardrail.hpp"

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

    // 1. Legacy MisconceptionEngine lifecycle compatibility: Unseen -> Active -> Verifying -> Resolved
    {
        MisconceptionEngine engine;
        Require(engine.ActiveCount() == 0u, "initial active count should be 0");
        Require(engine.ResolvedCount() == 0u, "initial resolved count should be 0");

        engine.Trigger(MisconceptionTag::M_MOTION_AVG_SPEED, TriggerSource::BlindPrediction);
        Require(engine.ActiveCount() == 1u, "active count after trigger should be 1");
        Require(
            engine.GetRecord(MisconceptionTag::M_MOTION_AVG_SPEED).status == MisconceptionStatus::Active,
            "status after trigger should be Active");
        Require(
            engine.GetRecord(MisconceptionTag::M_MOTION_AVG_SPEED).socraticTier == 1u,
            "initial socratic tier should be 1");

        // Cannot resolve before both observation and transfer are verified.
        Require(!engine.TryResolve(MisconceptionTag::M_MOTION_AVG_SPEED), "cannot resolve without observation");
        engine.MarkObservationVerified(MisconceptionTag::M_MOTION_AVG_SPEED);
        Require(
            engine.GetRecord(MisconceptionTag::M_MOTION_AVG_SPEED).status == MisconceptionStatus::Verifying,
            "status after visual observation should be Verifying");
        Require(engine.VerifyingCount() == 1u, "verifying count should be 1");
        Require(!engine.TryResolve(MisconceptionTag::M_MOTION_AVG_SPEED), "cannot resolve without transfer/rubric");

        engine.AdvanceSocraticTier(MisconceptionTag::M_MOTION_AVG_SPEED);
        Require(
            engine.GetRecord(MisconceptionTag::M_MOTION_AVG_SPEED).socraticTier == 2u,
            "socratic tier should advance to 2");

        engine.MarkTransferPassed(MisconceptionTag::M_MOTION_AVG_SPEED);
        Require(engine.TryResolve(MisconceptionTag::M_MOTION_AVG_SPEED), "resolve should succeed when both gates pass");
        Require(engine.ActiveCount() == 0u, "active count after resolve should be 0");
        Require(engine.ResolvedCount() == 1u, "resolved count after resolve should be 1");

        // Verify OfflineSocraticTutorProvider fallback still works seamlessly.
        OfflineSocraticTutorProvider tutor(engine);
        bool completed = false;
        std::string receivedPrompt;

        PhysicsSnapshotBuilder builder;
        const std::string compactJson = builder
            .SetContext(
                5u,
                2u,
                InquiryStage::MicroModelView,
                MisconceptionEngine::TagCode(MisconceptionTag::M_MOTION_AVG_SPEED))
            .AddNumber("v1_ms", 1.0, 1)
            .AddNumber("v2_ms", 100.0, 1)
            .AddNumber("vAvg_ms", 1.98, 2)
            .AddBool("equalDistance", true)
            .BuildJson();

        Require(compactJson.find("\"chapter\":5") != std::string::npos, "compact snapshot chapter field");
        Require(compactJson.find("\"tag\":\"M_MOTION_AVG_SPEED\"") != std::string::npos, "compact snapshot tag field");
        Require(compactJson.find("\"vAvg_ms\":1.98") != std::string::npos, "compact snapshot vAvg_ms field");
        Require(compactJson.size() <= 512u, "compact snapshot must fit in UiDataBus::kMaxSlotBytes");

        AiTutorRequest req;
        req.requestId = 42u;
        req.activeTag = MisconceptionTag::M_MOTION_AVG_SPEED;
        req.socraticTier = 2u;
        req.engineSnapshotJson = compactJson;

        tutor.RequestGuidance(req, AiTutorCallbacks{
            nullptr,
            [&](std::uint64_t id, AiTutorState state, std::string_view text) {
                Require(id == 42u, "callback requestId mismatch");
                Require(state == AiTutorState::FallbackOffline, "expected FallbackOffline state");
                receivedPrompt = std::string(text);
                completed = true;
            },
        });
        Require(completed, "tutor callback should fire");
        Require(!receivedPrompt.empty(), "fallback prompt should be non-empty");
        Require(tutor.State() == AiTutorState::Idle, "tutor should return to Idle");
    }

    // 2. Issue #2: PhysicsSnapshot v2.0 envelope, immutable prediction lock, and 10-action sliding window
    {
        PhysicsSnapshot snap;
        snap.sessionId = "sess_g8a_001";
        snap.chapterId = "g8a_ch03";
        snap.labId = "ch03_convex_lens";
        snap.tickMs = 12500u;
        snap.stage = InquiryStage::HandsOnInquiry;

        // Blind prediction lock-in must be immutable once locked.
        Require(!snap.LockPrediction(""), "empty prediction cannot lock");
        Require(snap.LockPrediction("pred_image_missing_top_half"), "first prediction lock should succeed");
        Require(snap.IsPredictionLocked(), "prediction should report locked");
        Require(!snap.LockPrediction("pred_other_guess"), "second prediction lock must be rejected");
        Require(snap.lockedPredictionId == "pred_image_missing_top_half", "locked prediction must stay immutable");

        // Sliding window must keep only the most recent 10 actions (FIFO eviction).
        for (std::uint64_t i = 1u; i <= 13u; ++i) {
            snap.PushAction(ActionEvent{
                i * 1000u,
                "screen_x_cm",
                "drag_end",
                static_cast<double>(i),
                "pos_" + std::to_string(i),
            });
        }
        Require(snap.recentActions.size() == PhysicsSnapshot::kMaxRecentActions, "recentActions capped at 10");
        Require(snap.recentActions.front().timestampMs == 4000u, "oldest retained action should be #4");
        Require(snap.recentActions.back().timestampMs == 13000u, "newest retained action should be #13");

        snap.SetVisualCheck("half_block_with_ray_overlay", true, 12400u);
        Require(snap.IsVisualCheckAchieved("half_block_with_ray_overlay"), "visual check should be achieved");

        OpticsState optics;
        optics.fCm = 10.0;
        optics.uCm = 25.0;
        optics.vCm = 16.67;
        optics.screenXCm = 16.7;
        optics.imageBrightnessRatio = 0.5;
        optics.imageCompleteness = 1.0;
        optics.blockMask = "top_half";
        optics.rayOverlayOn = true;
        snap.domainState = optics;

        const std::string v2Json = snap.ToJson();
        Require(v2Json.find("\"schema_version\":\"2.0.0\"") != std::string::npos, "v2 schema_version");
        Require(v2Json.find("\"locked_prediction_id\":\"pred_image_missing_top_half\"") != std::string::npos, "v2 locked_prediction_id");
        Require(v2Json.find("\"half_block_with_ray_overlay\"") != std::string::npos, "v2 visual_checks");
        Require(v2Json.find("\"kind\":\"optics\"") != std::string::npos, "v2 optics domain_state");
        Require(v2Json.find("\"block_mask\":\"top_half\"") != std::string::npos, "v2 block_mask field");
    }

    // 3. Issue #3: Blind prediction trigger, rubric failure revert, and dual-gate blocking
    {
        MisconceptionEngine engine;
        PhysicsSnapshot snap;
        snap.chapterId = "g8a_ch05";
        snap.labId = "ch05_dual_graph";

        const auto triggered = engine.OnPredictionLocked(snap, "pred_motion_st_horizontal_uniform");
        Require(triggered.has_value(), "blind prediction should trigger tag");
        Require(*triggered == MisconceptionTag::M_MOTION_GRAPH_CONFUSE, "expected M_MOTION_GRAPH_CONFUSE");
        Require(
            engine.GetRecord(MisconceptionTag::M_MOTION_GRAPH_CONFUSE).status == MisconceptionStatus::Active,
            "triggered tag should be Active");

        // Premature resolution MUST fail when visual observation is missing, even if rubricPassed == true.
        Require(
            !engine.TryResolve(MisconceptionTag::M_MOTION_GRAPH_CONFUSE, true, snap.visualChecks),
            "must block resolution when required visual check is missing");
        Require(
            engine.GetRecord(MisconceptionTag::M_MOTION_GRAPH_CONFUSE).status == MisconceptionStatus::Active,
            "status must remain Active when visual check is missing");

        // Achieve required visual check -> promotes to Verifying; failed rubric reverts to Active + increments stuckTurns.
        snap.SetVisualCheck("stop_segment_st_vt_aligned", true, 5000u);
        engine.SyncVisualObservations(snap.visualChecks);
        Require(
            engine.GetRecord(MisconceptionTag::M_MOTION_GRAPH_CONFUSE).status == MisconceptionStatus::Verifying,
            "visual check sync should promote Active -> Verifying");
        Require(
            !engine.TryResolve(MisconceptionTag::M_MOTION_GRAPH_CONFUSE, false, snap.visualChecks),
            "failed rubric should not resolve");
        Require(
            engine.GetRecord(MisconceptionTag::M_MOTION_GRAPH_CONFUSE).status == MisconceptionStatus::Active,
            "failed rubric should revert Verifying -> Active");
        Require(
            engine.GetRecord(MisconceptionTag::M_MOTION_GRAPH_CONFUSE).stuckTurns == 1u,
            "failed rubric should increment stuckTurns");

        // Passing rubric with visual check achieved resolves the tag.
        Require(
            engine.TryResolve(MisconceptionTag::M_MOTION_GRAPH_CONFUSE, true, snap.visualChecks),
            "passing rubric with visual check should resolve");
        Require(
            engine.GetRecord(MisconceptionTag::M_MOTION_GRAPH_CONFUSE).status == MisconceptionStatus::Resolved,
            "status should be Resolved");
    }

    // 4. Issue #3: Action-window trigger (M_LENS_VIRTUAL_UNSEEN within 8s) & negative control (>8s)
    {
        MisconceptionEngine engine;
        ActionWindowContext ctx;
        ctx.opticsLensLabActive = true;
        ctx.lensFCm = 10.0;
        ctx.lensUCm = 6.5; // u < f (virtual image regime)
        ctx.lensEyeViewOn = false;

        // Negative control: 3 drags spread over > 8 seconds should NOT trigger.
        std::vector<ActionEvent> slowDrags = {
            {1000u, "screen_x_cm", "drag_end", 12.0, ""},
            {6000u, "screen_x_cm", "drag_end", 20.0, ""},
            {12000u, "screen_x_cm", "drag_end", 28.0, ""},
        };
        const auto none = engine.EvaluateActionWindow(slowDrags, ctx);
        Require(none.empty(), "drags > 8s apart should not trigger M_LENS_VIRTUAL_UNSEEN");

        // Positive case: 3 drags within 8 seconds while u < f and eye_view_on == false.
        std::vector<ActionEvent> franticDrags = {
            {10000u, "screen_x_cm", "drag_end", 12.0, ""},
            {13000u, "screen_x_cm", "drag_end", 24.0, ""},
            {17500u, "screen_x_cm", "drag_end", 35.0, ""},
        };
        const auto fired = engine.EvaluateActionWindow(franticDrags, ctx);
        Require(fired.size() == 1u, "frantic screen drags should trigger one tag");
        Require(fired[0] == MisconceptionTag::M_LENS_VIRTUAL_UNSEEN, "expected M_LENS_VIRTUAL_UNSEEN");
        Require(
            engine.GetRecord(MisconceptionTag::M_LENS_VIRTUAL_UNSEEN).lastTrigger == TriggerSource::SimulationActionLog,
            "trigger source should be SimulationActionLog");
    }

    // 5. Issue #3: Dialogue classifier & Relapsed priority upgrade
    {
        MisconceptionEngine engine;
        const auto hits = engine.OnDialogueClassified("我觉得壶口冒出的白气是水蒸气");
        Require(hits.size() == 1u && hits[0] == MisconceptionTag::M_PHASE_WHITE_GAS, "lexicon should match M_PHASE_WHITE_GAS");

        std::vector<VisualObservationFlag> checks = {
            {"kettle_gap_magnified", true, 3000u},
        };
        Require(engine.TryResolve(MisconceptionTag::M_PHASE_WHITE_GAS, true, checks), "initial resolve should succeed");
        Require(engine.ResolvedCount() == 1u, "resolved count should be 1");

        // Trigger a second tag as Active, then re-trigger the previously Resolved tag -> Relapsed!
        engine.Trigger(MisconceptionTag::M_SOUND_PITCH_LOUDNESS, TriggerSource::BlindPrediction);
        const auto relapseHits = engine.OnDialogueClassified("", {MisconceptionTag::M_PHASE_WHITE_GAS});
        Require(relapseHits.size() == 1u, "LLM detected tag should trigger relapse");

        const auto& rec = engine.GetRecord(MisconceptionTag::M_PHASE_WHITE_GAS);
        Require(rec.status == MisconceptionStatus::Relapsed, "re-triggered resolved tag must enter Relapsed");
        Require(rec.relapseCount == 1u, "relapseCount should increment to 1");
        Require(!rec.observationVerified && !rec.rubricPassed, "relapse must clear prior verification flags");
        Require(engine.RelapsedCount() == 1u, "RelapsedCount should be 1");

        // Exported snapshot entries must rank Relapsed ahead of Active.
        const auto exported = engine.ExportSnapshotEntries();
        Require(exported.size() == 2u, "expected 2 non-unseen exported entries");
        Require(exported[0].tagId == "M_PHASE_WHITE_GAS", "Relapsed tag must sort first");
        Require(exported[0].status == MisconceptionStatus::Relapsed, "first entry status must be Relapsed");

        // Verify CurriculumGraph compile-time bridge remains intact.
        Require(CurriculumGraph::HasMathLink(MisconceptionTag::M_MOTION_AVG_SPEED), "CurriculumGraph link intact");
    }

    // 6. Issue #4: LocalRuleTutorProvider end-to-end across Ch1, Ch3, Ch5 + stuck_turns >= 2 binary convergence
    {
        MisconceptionEngine engine;
        LocalRuleTutorProvider tutor(engine);

        // (a) Ch1 M_SOUND_PITCH_LOUDNESS grounded in AcousticsState
        {
            engine.Reset();
            PhysicsSnapshot snap;
            snap.chapterId = "g8a_ch01";
            snap.labId = "ch01_oscilloscope";
            snap.stage = InquiryStage::HandsOnInquiry;
            AcousticsState ac;
            ac.channelAFreqHz = 220.0;
            ac.channelAAmpNorm = 0.88;
            ac.channelBFreqHz = 660.0;
            ac.channelBAmpNorm = 0.25;
            snap.domainState = ac;
            engine.OnPredictionLocked(snap, "pred_sound_a_higher_pitch");

            const TutorTurnOutput out = tutor.RespondSync(TutorTurnInput{snap, "", "system_event", false});
            Require(out.routeUsed == TutorRoute::LocalRuleFastTrack, "Ch1 uses L1 fast track");
            Require(out.replyText.find("660") != std::string::npos, "Ch1 reply grounded in channel B 660 Hz");
            Require(!out.highlights.empty() && out.highlights[0].targetElementId == "channelB_blue_peaks", "Ch1 highlights blue peaks");
            Require(out.quickChips.size() == 3u, "Ch1 provides 3 quick chips");
            Require(!out.guardrailTriggered, "valid L1 Ch1 prompt must not trip guardrail");
        }

        // (b) Ch3 M_LENS_HALF_BLOCK + reverse_error_mode + oral rubric pass
        {
            engine.Reset();
            PhysicsSnapshot snap;
            snap.chapterId = "g8a_ch03";
            snap.labId = "ch03_convex_lens";
            snap.stage = InquiryStage::MicroModelView;
            OpticsState op;
            op.fCm = 10.0;
            op.uCm = 25.0;
            op.vCm = 16.67;
            op.imageBrightnessRatio = 0.50;
            op.imageCompleteness = 1.0;
            op.raysTotal = 20u;
            op.raysReachingImage = 10u;
            op.blockMask = "top_half";
            op.rayOverlayOn = true;
            snap.domainState = op;
            engine.OnPredictionLocked(snap, "pred_image_missing_top_half");

            const TutorTurnOutput revOut = tutor.RespondSync(TutorTurnInput{snap, "", "system_event", true});
            Require(revOut.replyText.find("反驳") != std::string::npos, "reverse_error_mode asks student to rebut");
            Require(revOut.nextSocraticTier == 3u, "reverse_error_mode uses tier 3");

            const TutorTurnOutput passOut = tutor.RespondSync(
                TutorTurnInput{snap, "下半镜片还能汇聚光线，所以像依然完整只是亮度变暗了", "voice", false});
            Require(passOut.rubricPassed, "correct student explanation passes oral rubric");
        }

        // (c) Ch5 M_MOTION_GRAPH_CONFUSE + stuck_turns >= 2 binary observation convergence + RespondStream
        {
            engine.Reset();
            PhysicsSnapshot snap;
            snap.chapterId = "g8a_ch05";
            snap.labId = "ch05_dual_graph";
            snap.stage = InquiryStage::HandsOnInquiry;
            KinematicsState kin;
            kin.mode = "stationary";
            kin.sM = 5.0;
            kin.vMs = 0.0;
            snap.domainState = kin;
            engine.OnPredictionLocked(snap, "pred_motion_st_horizontal_uniform");
            engine.RecordStuckTurn(MisconceptionTag::M_MOTION_GRAPH_CONFUSE);
            engine.RecordStuckTurn(MisconceptionTag::M_MOTION_GRAPH_CONFUSE);
            engine.PopulateSnapshot(snap);

            std::string streamed;
            TutorTurnOutput finalOut;
            tutor.RespondStream(
                TutorTurnInput{snap, "", "system_event", false},
                [&](std::string_view chunk) { streamed.append(chunk.data(), chunk.size()); },
                [&](const TutorTurnOutput& out) { finalOut = out; });

            Require(tutor.State() == AiTutorState::Idle, "RespondStream returns state to Idle");
            Require(streamed == finalOut.replyText && !streamed.empty(), "streamed chunks assemble exact replyText");
            Require(finalOut.quickChips.size() == 2u, "stuck_turns >= 2 converges chips to binary observation choice");
            Require(!finalOut.highlights.empty() && finalOut.highlights[0].durationMs >= 4000u,
                    "stuck_turns >= 2 emits extended highlight pulse");
        }

        // (d) Ch5 M_MOTION_AVG_SPEED tier 3 preset action
        {
            engine.Reset();
            PhysicsSnapshot snap;
            snap.chapterId = "g8a_ch05";
            snap.labId = "ch05_avg_speed_race";
            snap.stage = InquiryStage::MicroModelView;
            engine.OnPredictionLocked(snap, "pred_motion_avg_arithmetic");
            engine.AdvanceSocraticTier(MisconceptionTag::M_MOTION_AVG_SPEED);
            engine.AdvanceSocraticTier(MisconceptionTag::M_MOTION_AVG_SPEED);
            engine.PopulateSnapshot(snap);

            const TutorTurnOutput out = tutor.RespondSync(TutorTurnInput{snap, "", "system_event", false});
            Require(out.presetAction.enabled, "Ch5 avg speed tier 3 provides equal-time preset action");
            Require(!out.highlights.empty() && out.highlights[0].targetElementId == "mode_equal_time_btn",
                    "Ch5 avg speed tier 3 highlights equal-time button");
        }
    }

    // 7. Issue #4: TutorOutputGuardrail blocks direct conclusion leaks, filters fake highlights & fills fallback chips
    {
        MisconceptionEngine engine;
        TutorOutputGuardrail guardrail;

        PhysicsSnapshot snap;
        snap.chapterId = "g8a_ch03";
        snap.labId = "ch03_convex_lens";
        snap.stage = InquiryStage::HandsOnInquiry;

        TutorTurnOutput unsafeOut;
        unsafeOut.routeUsed = TutorRoute::CloudLlmStream;
        unsafeOut.replyText = "直接告诉你结论：像仍然完整，只是变暗，所以选B。";
        unsafeOut.highlights.push_back(UiHighlightDirective{"lens_lower_rays", "pulse_orange", 2500u});
        unsafeOut.highlights.push_back(UiHighlightDirective{"hallucinated_widget_999", "pulse_blue", 2500u});
        unsafeOut.quickChips.clear();

        const GuardrailReport report = guardrail.Sanitize(
            snap, MisconceptionTag::M_LENS_HALF_BLOCK, 1u, &engine, unsafeOut);

        Require(report.blockedDirectAnswer, "guardrail must block direct conclusion leak");
        Require(report.filteredHighlightCount == 1u, "guardrail must filter 1 hallucinated highlight ID");
        Require(report.filledFallbackChips, "guardrail must fill empty quickChips");
        Require(unsafeOut.guardrailTriggered, "guardrailTriggered flag set");
        Require(unsafeOut.replyText.find("像仍然完整，只是变暗") == std::string::npos, "leaked conclusion stripped");
        Require(unsafeOut.highlights.size() == 1u && unsafeOut.highlights[0].targetElementId == "lens_lower_rays",
                "only whitelisted highlight survives");
        Require(!unsafeOut.quickChips.empty(), "fallback chips populated");
    }

    std::cout << "enjoyclass_physics_core_tests passed (" << MisconceptionEngine::kTagCount
              << " Grade-8 Fall tags, Snapshot v2.0, 5-state FSM, L1 Tutor & Guardrail verified).\n";
    return 0;
}
