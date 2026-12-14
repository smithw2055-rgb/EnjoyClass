#pragma once

#include <cstddef>
#include <string_view>
#include <vector>

#include "enjoyclass/IStudentProfileStore.hpp"

namespace enjoyclass {

// Zero-dependency in-memory StudentProfileStore backend for CI tests and WASM sandboxes.
class InMemoryStudentProfileStore final : public IStudentProfileStore {
public:
    InMemoryStudentProfileStore() = default;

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

    [[nodiscard]] MisconceptionBookSummary BuildMisconceptionBook(
        std::string_view studentId) const override;

    void ClearStudentData(std::string_view studentId) override;

private:
    std::vector<StudentProgressRecord> progress_;
    std::vector<PersistedMisconceptionRecord> misconceptions_;
    std::vector<LabSnapshotRecord> snapshots_;
    std::vector<TransferAttemptRecord> attempts_;
};

} // namespace enjoyclass
