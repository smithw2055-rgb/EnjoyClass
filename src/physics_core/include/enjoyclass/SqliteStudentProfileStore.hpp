#pragma once

#include <cstddef>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/IStudentProfileStore.hpp"

struct sqlite3;

namespace enjoyclass {

// Crash-safe SQLite3 WAL persistence backend for desktop / tablet apps (ENJOYCLASS_ENABLE_SQLITE=ON).
// Stores anonymized student_id across 6 unified tables:
//   student_progress, misconception_records, lab_action_snapshots,
//   transfer_attempts, sync_lesson_progress, and capstone_records.
class SqliteStudentProfileStore final : public IStudentProfileStore {
public:
    explicit SqliteStudentProfileStore(std::string dbPath);
    ~SqliteStudentProfileStore() override;

    SqliteStudentProfileStore(const SqliteStudentProfileStore&) = delete;
    SqliteStudentProfileStore& operator=(const SqliteStudentProfileStore&) = delete;

    [[nodiscard]] bool Open();
    void Close() noexcept;
    [[nodiscard]] bool IsOpen() const noexcept { return db_ != nullptr; }

    bool SaveProgress(const StudentProgressRecord& record) override;
    [[nodiscard]] std::vector<StudentProgressRecord> LoadAllProgress(
        std::string_view studentId) const override;

    bool SaveMisconception(const PersistedMisconceptionRecord& record) override;
    [[nodiscard]] std::vector<PersistedMisconceptionRecord> LoadAllMisconceptions(
        std::string_view studentId) const override;

    bool AppendLabSnapshot(const LabSnapshotRecord& record) override;
    [[nodiscard]] std::vector<LabSnapshotRecord> LoadRecentSnapshots(
        std::string_view studentId,
        std::size_t maxCount = 20u) const override;

    bool RecordTransferAttempt(const TransferAttemptRecord& record) override;
    [[nodiscard]] std::vector<TransferAttemptRecord> LoadTransferAttempts(
        std::string_view studentId) const override;

    bool SaveSyncLesson(const SyncLessonRecord& record) override;
    [[nodiscard]] std::vector<SyncLessonRecord> LoadAllSyncLessons(
        std::string_view studentId) const override;

    bool SaveCapstone(const CapstoneRecord& record) override;
    [[nodiscard]] std::vector<CapstoneRecord> LoadAllCapstones(
        std::string_view studentId) const override;

    [[nodiscard]] MisconceptionBookSummary BuildMisconceptionBook(
        std::string_view studentId) const override;

    void ClearStudentData(std::string_view studentId) override;

private:
    bool InitSchema();

    std::string dbPath_;
    sqlite3* db_ = nullptr;
};

} // namespace enjoyclass
