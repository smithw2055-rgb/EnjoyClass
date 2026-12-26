#pragma once

#include <cstdint>
#include <mutex>
#include <queue>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/AcousticsEngine.hpp"
#include "enjoyclass/CloudLlmTutorProvider.hpp"
#include "enjoyclass/CurriculumAssetLoader.hpp"
#include "enjoyclass/DensityEngine.hpp"
#include "enjoyclass/FluidBuoyancyEngine.hpp"
#include "enjoyclass/HybridTutorRouter.hpp"
#include "enjoyclass/IHttpStreamClient.hpp"
#include "enjoyclass/ILabEngine.hpp"
#include "enjoyclass/IStudentProfileStore.hpp"
#include "enjoyclass/InMemoryStudentProfileStore.hpp"
#include "enjoyclass/KinematicsEngine.hpp"
#include "enjoyclass/MechanicsEngine.hpp"
#include "enjoyclass/MicroCosmicEngine.hpp"
#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/OpticsEngine.hpp"
#include "enjoyclass/ThermalPhaseEngine.hpp"

namespace enjoyclass {

// Unified session facade coordinating all Grade 8 Fall (Ch1-Ch5) deterministic ILabEngine instances,
// shared MisconceptionEngine, CurriculumAssetLoader (transfer banks & data-driven rules),
// L1/L2 HybridTutorRouter (sync + non-blocking async event queue), and unified profile storage.
class LabSessionManager final {
public:
    explicit LabSessionManager(
        std::string studentId = "local_student_01",
        IStudentProfileStore* externalStore = nullptr,
        CloudLlmTutorProvider* cloudProvider = nullptr,
        const IHttpStreamClient* transportStatus = nullptr);

    void AttachCloudProvider(
        CloudLlmTutorProvider* cloudProvider,
        const IHttpStreamClient* transportStatus = nullptr) noexcept;

    // Restores persisted misconception states & progress from store on app startup.
    void RestoreFromStore();

    // Loads externalized transfer/*.json (29 items) & tutor_rules_g8a.json from curriculum directory.
    std::size_t LoadCurriculumDir(const std::string& curriculumRootDir);

    // Switches active lab across all 5 Grade 8 Fall chapters:
    //   Ch1: ch01_oscilloscope | ch01_echo_vacuum
    //   Ch2: ch02_plane_mirror | ch02_reflection_protractor | ch02_pinhole_shadow | ch02_dispersion_color
    //   Ch3: ch03_convex_lens
    //   Ch4: ch04_crystal_melt | ch04_double_cup | ch04_white_gas
    //   Ch5: ch05_dual_graph
    bool SwitchLab(std::string_view labId);
    [[nodiscard]] std::string_view ActiveLabId() const noexcept;

    // Dispatches structured or JSON ActionEvent to active engine, updates misconceptions, and persists.
    LabDispatchResult DispatchAction(const ActionEvent& action);
    LabDispatchResult DispatchActionJson(std::string_view actionJson);

    [[nodiscard]] PhysicsSnapshot CurrentSnapshot() const;
    [[nodiscard]] std::string CurrentSnapshotJson() const;

    // Runs L1/L2 HybridTutorRouter synchronously grounded in CurrentSnapshot().
    TutorTurnOutput RespondTutor(
        std::string_view studentUtterance,
        std::string_view inputMode = "system_event",
        bool reverseErrorMode = false);
    [[nodiscard]] std::string RespondTutorJson(std::string_view inputJson);

    // Non-blocking async L1/L2 tutor invocation pushing token & complete JSON events into poll queue.
    void RespondTutorAsync(
        std::string_view studentUtterance,
        std::string_view inputMode = "system_event",
        bool reverseErrorMode = false);
    void RespondTutorAsyncJson(std::string_view inputJson);
    [[nodiscard]] bool PollTutorEventJson(std::string& outEventJson);
    [[nodiscard]] bool HasPendingTutorEvents() const;

    // Selects next isomorphic transfer question from loaded transfer/*.json (rotating past excludeItemId).
    [[nodiscard]] std::string GetNextTransferItemJson(
        std::string_view tagCode,
        std::string_view excludeItemId = {}) const;

    // Dual-gate resolution check against current lab snapshot visual checks.
    bool TryResolveTag(std::string_view tagCode, bool rubricPassed, std::uint64_t timestampMs = 0u);

    // Records transfer quiz attempt; passes -> promotes resolution, fails -> re-triggers tag (Active/Relapsed).
    bool RecordTransferAttempt(
        std::string_view itemId,
        std::string_view targetTagCode,
        std::string_view mathGapId,
        bool passed,
        std::uint64_t timestampMs = 0u);

    // Unified sync-lesson & capstone immediate persistence (replaces destructor-only text file).
    bool SaveSyncLesson(const SyncLessonRecord& record);
    bool SaveCapstone(const CapstoneRecord& record);
    std::size_t ImportLegacyStudyText(std::string_view legacyText, std::uint64_t timestampMs = 0u);
    [[nodiscard]] std::string BuildSyncStateJson() const;

    [[nodiscard]] MisconceptionBookSummary BuildMisconceptionBook() const;
    [[nodiscard]] std::string BuildMisconceptionBookJson() const;

    [[nodiscard]] const MisconceptionEngine& Misconceptions() const noexcept { return misconceptions_; }
    [[nodiscard]] const HybridTutorRouter& TutorRouter() const noexcept { return tutorRouter_; }
    [[nodiscard]] const CurriculumAssetLoader& CurriculumAssets() const noexcept { return assets_; }
    [[nodiscard]] const std::string& StudentId() const noexcept { return studentId_; }

    // Serialization helper for TutorTurnOutput (consumed by C ABI / FFI callers).
    [[nodiscard]] static std::string SerializeTutorOutputJson(const TutorTurnOutput& output);

private:
    struct QueuedTutorEvent {
        std::string eventJson;
        std::vector<std::string> detectedTags;
        std::uint64_t tickMs = 0u;
    };

    [[nodiscard]] ILabEngine* ActiveEngine() noexcept;
    [[nodiscard]] const ILabEngine* ActiveEngine() const noexcept;
    void PersistAllMisconceptions(std::uint64_t timestampMs);
    void PersistCurrentProgress(std::uint64_t timestampMs);
    void SyncDetectedTags(const std::vector<std::string>& detectedTags, std::uint64_t tickMs);

    std::string studentId_;
    InMemoryStudentProfileStore ownedStore_{};
    IStudentProfileStore* store_ = nullptr;

    AcousticsEngine ch1Engine_{AcousticsLabMode::Oscilloscope};
    OpticsEngine ch2Engine_{OpticsLabMode::PlaneMirror};
    OpticsEngine ch3Engine_{OpticsLabMode::ConvexLens};
    ThermalPhaseEngine ch4Engine_{ThermalLabMode::CrystalMelt};
    KinematicsEngine ch5Engine_{};
    DensityEngine ch6Engine_{DensityLabMode::BalanceMeasure};
    MechanicsEngine ch78Engine_{MechanicsLabMode::GravitySlope};
    FluidBuoyancyEngine ch9Engine_{FluidLabMode::LiquidVessels};
    MicroCosmicEngine ch10Engine_{MicroCosmicLabMode::MoleculeZoom};
    MisconceptionEngine misconceptions_{};
    CurriculumAssetLoader assets_{};
    HybridTutorRouter tutorRouter_;

    std::string activeLabId_ = "ch05_dual_graph";

    mutable std::mutex asyncMutex_;
    std::queue<QueuedTutorEvent> asyncEvents_;
};

} // namespace enjoyclass
