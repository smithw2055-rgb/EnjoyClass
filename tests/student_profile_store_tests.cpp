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

        // Achieve visual gate (stationary + uniform_linear)
        Require(session1.DispatchAction(ActionEvent{1500u, "mode_switch", "toggle", 0.0, "stationary"}).accepted, "stationary");
        Require(session1.DispatchAction(ActionEvent{2000u, "mode_switch", "toggle", 0.0, "uniform_linear"}).accepted, "uniform");
        Require(session1.TryResolveTag("M_MOTION_GRAPH_CONFUSE", true, 2500u), "tag resolves with visual gate + rubric");

        // Wrong transfer attempt on previously resolved tag -> RELAPSED!
        Require(
            !session1.RecordTransferAttempt("tr_ch5_graph_01", "M_MOTION_GRAPH_CONFUSE", "math_coord_slope", false, 3000u),
            "wrong transfer does not resolve");
        Require(
            session1.Misconceptions().GetRecord(MisconceptionTag::M_MOTION_GRAPH_CONFUSE).status ==
                MisconceptionStatus::Relapsed,
            "wrong transfer on resolved tag triggers Relapsed");

        // Trigger a second tag in Ch3 as Active
        Require(session1.SwitchLab("ch03_convex_lens"), "switch to ch03_convex_lens");
        Require(session1.DispatchAction(ActionEvent{
            4000u, "prediction", "lock_prediction", 0.0, "pred_image_missing_top_half"}).accepted,
            "ch3 blind prediction");
    }

    // 2. Simulated Process Restart: Session 2 restores 100% of state from the same store
    {
        LabSessionManager session2(sid, &store);
        const auto& ch5Rec = session2.Misconceptions().GetRecord(MisconceptionTag::M_MOTION_GRAPH_CONFUSE);
        Require(ch5Rec.status == MisconceptionStatus::Relapsed, "restarted session restores Relapsed status");
        Require(ch5Rec.relapseCount == 1u, "restarted session restores relapseCount == 1");

        const auto& ch3Rec = session2.Misconceptions().GetRecord(MisconceptionTag::M_LENS_HALF_BLOCK);
        Require(ch3Rec.status == MisconceptionStatus::Active, "restarted session restores Ch3 Active status");

        // Verify Personal Misconception Book ranks RELAPSED ahead of ACTIVE and aggregates mathGaps
        const MisconceptionBookSummary book = session2.BuildMisconceptionBook();
        Require(book.relapsedCount == 1u, "book relapsedCount == 1");
        Require(book.activeCount == 1u, "book activeCount == 1");
        Require(book.items.size() == 2u, "book tracks 2 misconceptions");
        Require(book.items[0].tagCode == "M_MOTION_GRAPH_CONFUSE", "RELAPSED tag sorts first in book");
        Require(book.items[0].recommendedLabId == "ch05_dual_graph", "book deep-links to ch05_dual_graph");
        Require(book.mathGaps.size() == 1u && book.mathGaps[0].mathGapId == "math_coord_slope",
                "book aggregates math_coord_slope gap");

        const std::string bookJson = session2.BuildMisconceptionBookJson();
        Require(bookJson.find("\"relapsed\":1") != std::string::npos, "book JSON relapsed count");
        Require(bookJson.find("\"math_coord_slope\"") != std::string::npos, "book JSON math_gap_id");

        const auto progress = store.LoadAllProgress(sid);
        Require(progress.size() == 2u, "both Ch5 and Ch3 progress persisted");

        const auto snaps = store.LoadRecentSnapshots(sid, 10u);
        Require(snaps.size() >= 2u, "blind prediction snapshots persisted");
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

    std::cout << "enjoyclass_student_profile_store_tests passed (restart recovery & Misconception Book verified).\n";
    return 0;
}
