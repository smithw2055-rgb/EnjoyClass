#pragma once

#include <cstddef>
#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/PhysicsSnapshot.hpp"

namespace enjoyclass {

// Table 1: student_progress
struct StudentProgressRecord {
    std::string studentId; // Anonymized local student ID (no PII)
    std::string chapterId;
    std::string labId;
    std::uint8_t stageIndex = 0u; // 0..3
    std::uint64_t updatedAtMs = 0u;
};

// Table 2: misconception_records (5-state lifecycle across all 18 chapters / 48 tags)
struct PersistedMisconceptionRecord {
    std::string studentId;
    std::string tagCode;
    MisconceptionStatus status = MisconceptionStatus::Unseen;
    TriggerSource lastTriggerSource = TriggerSource::BlindPrediction;
    std::uint8_t socraticTier = 1u;
    std::uint8_t stuckTurns = 0u;
    std::uint32_t triggerCount = 0u;
    std::uint32_t relapseCount = 0u;
    bool observationVerified = false;
    bool transferPassed = false;
    bool rubricPassed = false;
    std::uint64_t resolvedAtMs = 0u;
    std::uint64_t updatedAtMs = 0u;
};

// Table 3: lab_action_snapshots
struct LabSnapshotRecord {
    std::string studentId;
    std::string chapterId;
    std::string labId;
    std::string lockedPredictionId;
    std::string snapshotJson;
    std::uint64_t recordedAtMs = 0u;
};

// Table 4: transfer_attempts
struct TransferAttemptRecord {
    std::string studentId;
    std::string itemId;
    std::string targetTag;
    std::string mathGapId;
    bool passed = false;
    std::uint64_t attemptedAtMs = 0u;
};

// Table 5: sync_lesson_progress (22 Grade-8 Fall FallLesson sections)
struct SyncLessonRecord {
    std::string studentId;
    int sectionIndex = 0;      // 0..21
    int phase = 0;             // 0=Check, 1=Observe/Evidence, 2=Transfer, 3=Completed
    int observedMask = 0;      // Bitmask of observed cases (bits 0..2)
    int misses = 0;
    int prediction = 0;        // 0=none, 1/2=option
    std::string recordA;
    std::string recordB;
    std::string reason;
    std::uint64_t updatedAtMs = 0u;
};

// Table 6: capstone_records (9 Grade-8 Fall intro/capstone/interdisciplinary projects)
struct CapstoneRecord {
    std::string studentId;
    int capstoneIndex = 0;     // 0..8
    std::string evidenceText;
    std::uint64_t updatedAtMs = 0u;
};

struct MisconceptionBookItem {
    std::string tagCode;
    std::uint8_t chapter = 0u;
    MisconceptionStatus status = MisconceptionStatus::Unseen;
    TriggerSource lastTriggerSource = TriggerSource::BlindPrediction;
    std::uint32_t triggerCount = 0u;
    std::uint32_t relapseCount = 0u;
    std::string mathLinkId;
    std::string mathProbeCue;
    std::string recommendedLabId;
};

struct MathGapSummary {
    std::string mathGapId;
    std::uint32_t missCount = 0u;
};

struct MisconceptionBookSummary {
    std::string studentId;
    std::size_t relapsedCount = 0u;
    std::size_t activeCount = 0u;
    std::size_t verifyingCount = 0u;
    std::size_t resolvedCount = 0u;
    std::vector<MisconceptionBookItem> items; // Sorted: RELAPSED -> ACTIVE -> VERIFYING -> RESOLVED
    std::vector<MathGapSummary> mathGaps;     // Sorted by descending missCount
};

// Persistence abstraction for local student profile, sync lessons, capstones & Misconception Book.
// Zero-RTTI, /GR- safe; supports InMemory (CI / WASM) and crash-safe SQLite3 WAL backends.
class IStudentProfileStore {
public:
    virtual ~IStudentProfileStore() = default;

    virtual bool SaveProgress(const StudentProgressRecord& record) = 0;
    [[nodiscard]] virtual std::vector<StudentProgressRecord> LoadAllProgress(
        std::string_view studentId) const = 0;

    virtual bool SaveMisconception(const PersistedMisconceptionRecord& record) = 0;
    [[nodiscard]] virtual std::vector<PersistedMisconceptionRecord> LoadAllMisconceptions(
        std::string_view studentId) const = 0;

    virtual bool AppendLabSnapshot(const LabSnapshotRecord& record) = 0;
    [[nodiscard]] virtual std::vector<LabSnapshotRecord> LoadRecentSnapshots(
        std::string_view studentId,
        std::size_t maxCount = 20u) const = 0;

    virtual bool RecordTransferAttempt(const TransferAttemptRecord& record) = 0;
    [[nodiscard]] virtual std::vector<TransferAttemptRecord> LoadTransferAttempts(
        std::string_view studentId) const = 0;

    virtual bool SaveSyncLesson(const SyncLessonRecord& record) = 0;
    [[nodiscard]] virtual std::vector<SyncLessonRecord> LoadAllSyncLessons(
        std::string_view studentId) const = 0;

    virtual bool SaveCapstone(const CapstoneRecord& record) = 0;
    [[nodiscard]] virtual std::vector<CapstoneRecord> LoadAllCapstones(
        std::string_view studentId) const = 0;

    [[nodiscard]] virtual MisconceptionBookSummary BuildMisconceptionBook(
        std::string_view studentId) const = 0;

    virtual void ClearStudentData(std::string_view studentId) = 0;
};

// Helper shared by all store backends to assemble priority-sorted MisconceptionBookSummary & JSON.
[[nodiscard]] MisconceptionBookSummary AssembleMisconceptionBook(
    std::string_view studentId,
    const std::vector<PersistedMisconceptionRecord>& misconceptions,
    const std::vector<TransferAttemptRecord>& attempts);

[[nodiscard]] std::string SerializeMisconceptionBookJson(const MisconceptionBookSummary& book);

// Migrates legacy plain-text `g8a-study-v1.txt` (tab-delimited 32-row format) into unified store.
// Returns total count of imported sync-lesson + capstone records.
std::size_t ImportLegacyStudyText(
    IStudentProfileStore& store,
    std::string_view studentId,
    std::string_view legacyText,
    std::uint64_t timestampMs = 0u);

} // namespace enjoyclass
