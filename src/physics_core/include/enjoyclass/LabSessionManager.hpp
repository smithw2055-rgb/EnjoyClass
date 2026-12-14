#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/AcousticsEngine.hpp"
#include "enjoyclass/CloudLlmTutorProvider.hpp"
#include "enjoyclass/HybridTutorRouter.hpp"
#include "enjoyclass/IHttpStreamClient.hpp"
#include "enjoyclass/ILabEngine.hpp"
#include "enjoyclass/IStudentProfileStore.hpp"
#include "enjoyclass/InMemoryStudentProfileStore.hpp"
#include "enjoyclass/KinematicsEngine.hpp"
#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/OpticsEngine.hpp"
#include "enjoyclass/ThermalPhaseEngine.hpp"

namespace enjoyclass {

// Unified session facade coordinating all Grade 8 Fall (Ch1-Ch5) deterministic ILabEngine instances,
// shared MisconceptionEngine, L1/L2 HybridTutorRouter, and IStudentProfileStore persistence.
class LabSessionManager final {
public:
    explicit LabSessionManager(
        std::string studentId = "local_student_01",
        IStudentProfileStore* externalStore = nullptr,
        CloudLlmTutorProvider* cloudProvider = nullptr,
        const IHttpStreamClient* transportStatus = nullptr);

    // Restores persisted misconception states & progress from store on app startup.
    void RestoreFromStore();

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

    // Runs L1/L2 HybridTutorRouter grounded in CurrentSnapshot().
    TutorTurnOutput RespondTutor(
        std::string_view studentUtterance,
        std::string_view inputMode = "system_event",
        bool reverseErrorMode = false);
    [[nodiscard]] std::string RespondTutorJson(std::string_view inputJson);

    // Dual-gate resolution check against current lab snapshot visual checks.
    bool TryResolveTag(std::string_view tagCode, bool rubricPassed, std::uint64_t timestampMs = 0u);

    // Records transfer quiz attempt; passes -> promotes resolution, fails -> re-triggers tag (Active/Relapsed).
    bool RecordTransferAttempt(
        std::string_view itemId,
        std::string_view targetTagCode,
        std::string_view mathGapId,
        bool passed,
        std::uint64_t timestampMs = 0u);

    [[nodiscard]] MisconceptionBookSummary BuildMisconceptionBook() const;
    [[nodiscard]] std::string BuildMisconceptionBookJson() const;

    [[nodiscard]] const MisconceptionEngine& Misconceptions() const noexcept { return misconceptions_; }
    [[nodiscard]] const HybridTutorRouter& TutorRouter() const noexcept { return tutorRouter_; }
    [[nodiscard]] const std::string& StudentId() const noexcept { return studentId_; }

    // Serialization helper for TutorTurnOutput (consumed by C ABI / FFI callers).
    [[nodiscard]] static std::string SerializeTutorOutputJson(const TutorTurnOutput& output);

private:
    [[nodiscard]] ILabEngine* ActiveEngine() noexcept;
    [[nodiscard]] const ILabEngine* ActiveEngine() const noexcept;
    void PersistAllMisconceptions(std::uint64_t timestampMs);
    void PersistCurrentProgress(std::uint64_t timestampMs);

    std::string studentId_;
    InMemoryStudentProfileStore ownedStore_{};
    IStudentProfileStore* store_ = nullptr;

    AcousticsEngine ch1Engine_{AcousticsLabMode::Oscilloscope};
    OpticsEngine ch2Engine_{OpticsLabMode::PlaneMirror};
    OpticsEngine ch3Engine_{OpticsLabMode::ConvexLens};
    ThermalPhaseEngine ch4Engine_{ThermalLabMode::CrystalMelt};
    KinematicsEngine ch5Engine_{};
    MisconceptionEngine misconceptions_{};
    HybridTutorRouter tutorRouter_;

    std::string activeLabId_ = "ch05_dual_graph";
};

} // namespace enjoyclass
