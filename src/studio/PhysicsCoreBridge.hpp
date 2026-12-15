#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>
#include <string>
#include <string_view>

#include "enjoyclass/CloudLlmTutorProvider.hpp"
#include "enjoyclass/IStudentProfileStore.hpp"
#include "enjoyclass/InMemoryStudentProfileStore.hpp"
#include "enjoyclass/LabSessionManager.hpp"
#include "enjoyclass/WinHttpStreamClient.hpp"

#ifdef ENJOYCLASS_HAS_SQLITE
#include "enjoyclass/SqliteStudentProfileStore.hpp"
#endif

namespace enjoyclass {

struct StudioBridgeConfig {
    std::string studentId = "local_student_01";
    std::string sqliteDbPath;        // Empty => InMemory fallback; non-empty => SQLite WAL when ENJOYCLASS_HAS_SQLITE=1
    std::string curriculumRootDir;   // Directory containing transfer/*.json & tutor_rules_g8a.json
    std::string legacyStudyFilePath; // Optional path to g8a-study-v1.txt for one-time migration
    bool enableEnvCloudLlm = true;   // Auto-attach CloudLlmTutorProvider when ENJOYCLASS_LLM_* env vars are set
};

// Single-Source-of-Truth native host bridge connecting EnjoyClass_Studio to enjoyclass_physics_core.
// Owns the deterministic LabSessionManager, WinHttpStreamClient + optional CloudLlmTutorProvider,
// unified crash-safe store (SQLite WAL / InMemory), and CurriculumAssetLoader.
class PhysicsCoreBridge final {
public:
    explicit PhysicsCoreBridge(StudioBridgeConfig config = {});
    ~PhysicsCoreBridge();

    PhysicsCoreBridge(const PhysicsCoreBridge&) = delete;
    PhysicsCoreBridge& operator=(const PhysicsCoreBridge&) = delete;

    // Core session boundary (mirrors EnjoyClassCApi for direct host or RealScript native binding)
    bool SwitchLab(std::string_view labId);
    [[nodiscard]] std::string_view ActiveLabId() const noexcept;
    [[nodiscard]] std::string DispatchActionJson(std::string_view actionJson);
    [[nodiscard]] std::string GetSnapshotJson() const;

    // Non-blocking AI tutor boundary (keeps AeroGUI2 0% CPU Idle Sleep)
    void BeginTutorRespondAsync(std::string_view inputJson);
    [[nodiscard]] bool PollTutorEventJson(std::string& outEventJson);
    [[nodiscard]] std::string RespondTutorSyncJson(std::string_view inputJson);

    // Dynamic 29-item transfer quiz & dual-gate resolution
    [[nodiscard]] std::string GetNextTransferItemJson(
        std::string_view tagCode,
        std::string_view excludeItemId = {}) const;
    bool TryResolveTag(std::string_view tagCode, bool rubricPassed, std::uint64_t timestampMs = 0u);
    bool RecordTransferAttempt(
        std::string_view itemId,
        std::string_view tagCode,
        std::string_view mathGapId,
        bool passed,
        std::uint64_t timestampMs = 0u);

    // Unified sync-lesson, capstone & misconception book access
    bool SaveSyncLesson(const SyncLessonRecord& record);
    bool SaveCapstone(const CapstoneRecord& record);
    [[nodiscard]] std::string GetSyncStateJson() const;
    [[nodiscard]] std::string GetMisconceptionBookJson() const;

    [[nodiscard]] bool IsCloudLlmEnabled() const noexcept { return cloudProvider_ != nullptr; }
    [[nodiscard]] bool IsSqliteActive() const noexcept { return sqliteActive_; }
    [[nodiscard]] std::size_t LoadedTransferCount() const noexcept { return loadedTransferCount_; }
    [[nodiscard]] std::size_t MigratedLegacyCount() const noexcept { return migratedLegacyCount_; }
    [[nodiscard]] LabSessionManager& Session() noexcept { return *session_; }
    [[nodiscard]] const LabSessionManager& Session() const noexcept { return *session_; }

private:
    StudioBridgeConfig config_;
    WinHttpStreamClient httpClient_{};
    InMemoryStudentProfileStore memoryStore_{};
#ifdef ENJOYCLASS_HAS_SQLITE
    std::unique_ptr<SqliteStudentProfileStore> sqliteStore_;
#endif
    IStudentProfileStore* activeStore_ = nullptr;
    bool sqliteActive_ = false;
    std::unique_ptr<LabSessionManager> session_;
    std::unique_ptr<CloudLlmTutorProvider> cloudProvider_;
    std::size_t loadedTransferCount_ = 0u;
    std::size_t migratedLegacyCount_ = 0u;
};

} // namespace enjoyclass
