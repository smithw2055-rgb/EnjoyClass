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

// Persistence abstraction for local student profile & "My Physics Misconception Book".
// Zero-RTTI, /GR- safe; supports InMemory (CI / WASM) and SQLite3 backends.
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

} // namespace enjoyclass
