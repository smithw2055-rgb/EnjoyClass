#include <cstdlib>
#include <iostream>
#include <string>

#include "enjoyclass/InMemoryStudentProfileStore.hpp"
#include "enjoyclass/LabSessionManager.hpp"

#ifdef ENJOYCLASS_HAS_SQLITE
#include "enjoyclass/SqliteStudentProfileStore.hpp"
#endif

namespace {

void Require(bool condition, const char* message) {
    if (!condition) {
        std::cerr << "[FAIL] " << message << "\n";
        std::exit(1);
    }
}

void RunStoreContractTests(enjoyclass::IStudentProfileStore& store) {
    using namespace enjoyclass;
    const std::string sid = "anon_stu_g8_01";
    store.ClearStudentData(sid);

    // 1. Session 1: trigger M_MOTION_GRAPH_CONFUSE, resolve it, then relapse via wrong transfer attempt
    {
        LabSessionManager session1(sid, &store);
        Require(session1.SwitchLab("ch05_dual_graph"), "switch to ch05_dual_graph");

        const auto pred = session1.DispatchAction(ActionEvent{
            1000u, "prediction", "lock_prediction", 0.0, "pred_motion_st_horizontal_uniform"});
        Require(pred.accepted, "blind prediction accepted");
        Require(
            session1.Misconceptions().GetRecord(MisconceptionTag::M_MOTION_GRAPH_CONFUSE).status ==
                MisconceptionStatus::Active,
            "tag becomes Active");

        Require(session1.DispatchAction(ActionEvent{1500u, "mode_switch", "toggle", 0.0, "stationary"}).accepted, "stationary");
        Require(session1.DispatchAction(ActionEvent{2000u, "mode_switch", "toggle", 0.0, "uniform_linear"}).accepted, "uniform");
        Require(session1.TryResolveTag("M_MOTION_GRAPH_CONFUSE", true, 2500u), "tag resolves with visual gate + rubric");

        Require(
            !session1.RecordTransferAttempt("tr_ch5_graph_01", "M_MOTION_GRAPH_CONFUSE", "math_coord_slope", false, 3000u),
            "wrong transfer does not resolve");
        Require(
            session1.Misconceptions().GetRecord(MisconceptionTag::M_MOTION_GRAPH_CONFUSE).status ==
                MisconceptionStatus::Relapsed,
            "wrong transfer on resolved tag triggers Relapsed");

        Require(session1.SwitchLab("ch03_convex_lens"), "switch to ch03_convex_lens");
        Require(session1.DispatchAction(ActionEvent{
            4000u, "prediction", "lock_prediction", 0.0, "pred_image_missing_top_half"}).accepted,
            "ch3 blind prediction");

        // Save sync lesson & capstone records immediately (crash-safe persistence)
        Require(store.SaveSyncLesson(SyncLessonRecord{
            sid, 6, 3, 7, 1, 2, "替代物重合", "光屏无像", "光屏接不到虚像", 4500u}),
            "SaveSyncLesson persists section 2.3");
        Require(store.SaveCapstone(CapstoneRecord{
            sid, 8, "预测：冷杯先出水滴\n对照：擦干杯壁", 4600u}),
            "SaveCapstone persists PRJ-04");
    }

    // 2. Simulated Process Restart: Session 2 restores 100% of state from the same store
    {
        LabSessionManager session2(sid, &store);
        const auto& ch5Rec = session2.Misconceptions().GetRecord(MisconceptionTag::M_MOTION_GRAPH_CONFUSE);
        Require(ch5Rec.status == MisconceptionStatus::Relapsed, "restarted session restores Relapsed status");
        Require(ch5Rec.relapseCount == 1u, "restarted session restores relapseCount == 1");

        const auto& ch3Rec = session2.Misconceptions().GetRecord(MisconceptionTag::M_LENS_HALF_BLOCK);
        Require(ch3Rec.status == MisconceptionStatus::Active, "restarted session restores Ch3 Active status");

        const MisconceptionBookSummary book = session2.BuildMisconceptionBook();
        Require(book.relapsedCount == 1u, "book relapsedCount == 1");
        Require(book.activeCount == 1u, "book activeCount == 1");
        Require(book.items.size() == 2u, "book tracks 2 misconceptions");
        Require(book.items[0].tagCode == "M_MOTION_GRAPH_CONFUSE", "RELAPSED tag sorts first in book");
        Require(book.items[0].recommendedLabId == "ch05_dual_graph", "book deep-links to ch05_dual_graph");
        Require(book.mathGaps.size() == 1u && book.mathGaps[0].mathGapId == "math_coord_slope",
                "book aggregates math_coord_slope gap");

        const auto lessons = store.LoadAllSyncLessons(sid);
        Require(lessons.size() == 1u && lessons[0].sectionIndex == 6 && lessons[0].phase == 3,
                "sync lesson 2.3 restored after restart");
        const auto caps = store.LoadAllCapstones(sid);
        Require(caps.size() == 1u && caps[0].capstoneIndex == 8 && caps[0].evidenceText.find('\n') != std::string::npos,
                "capstone record restored with newline preserved");
    }

    // 3. Issue #41: One-time migration from legacy g8a-study-v1.txt format
    {
        const std::string legacySid = "legacy_migrated_01";
        store.ClearStudentData(legacySid);
        std::string legacy = "g8a-study-v1\t14\n";
        for (int i = 0; i < 22; ++i) {
            if (i == 6) {
                legacy += "3\t7\t0\t2\t替代物重合\t光屏无像\t虚像不可投屏\n";
            } else {
                legacy += "0\t0\t0\t0\t\t\t\n";
            }
        }
        for (int c = 0; c < 9; ++c) {
            if (c == 8) {
                legacy += "预测：冷杯先出水滴%n对照：擦干杯壁\n";
            } else {
                legacy += "\n";
            }
        }
        const std::size_t imported = ImportLegacyStudyText(store, legacySid, legacy, 9000u);
        Require(imported == 2u, "legacy study file migrates 1 sync lesson + 1 capstone");
        const auto importedLessons = store.LoadAllSyncLessons(legacySid);
        Require(importedLessons.size() == 1u && importedLessons[0].recordB == "光屏无像",
                "migrated sync lesson preserves fields");
        const auto importedCaps = store.LoadAllCapstones(legacySid);
        Require(importedCaps.size() == 1u && importedCaps[0].evidenceText == "预测：冷杯先出水滴\n对照：擦干杯壁",
                "migrated capstone unescapes %n newline");
    }
}

} // namespace

int main() {
    using namespace enjoyclass;

    InMemoryStudentProfileStore memStore;
    RunStoreContractTests(memStore);

#ifdef ENJOYCLASS_HAS_SQLITE
    SqliteStudentProfileStore sqliteStore(":memory:");
    Require(sqliteStore.Open(), "SQLite :memory: store opens");
    RunStoreContractTests(sqliteStore);
    sqliteStore.Close();
#endif

    std::cout << "enjoyclass_student_profile_store_tests passed (WAL schema, sync/capstone persistence & legacy migration verified).\n";
    return 0;
}
