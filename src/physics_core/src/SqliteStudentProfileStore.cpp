#include "enjoyclass/SqliteStudentProfileStore.hpp"

#ifdef ENJOYCLASS_HAS_SQLITE

#include <sqlite3.h>

#include <algorithm>

namespace enjoyclass {

namespace {

std::string ColumnText(sqlite3_stmt* stmt, int col) {
    const unsigned char* raw = sqlite3_column_text(stmt, col);
    return raw != nullptr ? std::string(reinterpret_cast<const char*>(raw)) : std::string{};
}

} // namespace

SqliteStudentProfileStore::SqliteStudentProfileStore(std::string dbPath)
    : dbPath_(std::move(dbPath)) {}

SqliteStudentProfileStore::~SqliteStudentProfileStore() {
    Close();
}

bool SqliteStudentProfileStore::Open() {
    if (db_ != nullptr) {
        return true;
    }
    if (sqlite3_open(dbPath_.c_str(), &db_) != SQLITE_OK) {
        Close();
        return false;
    }
    // Enable WAL mode for crash-safe immediate state persistence (ignored harmlessly on :memory:).
    char* errMsg = nullptr;
    sqlite3_exec(db_, "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;", nullptr, nullptr, &errMsg);
    if (errMsg != nullptr) {
        sqlite3_free(errMsg);
    }
    return InitSchema();
}

void SqliteStudentProfileStore::Close() noexcept {
    if (db_ != nullptr) {
        sqlite3_close(db_);
        db_ = nullptr;
    }
}

bool SqliteStudentProfileStore::InitSchema() {
    static constexpr const char* kSchemaSql =
        "CREATE TABLE IF NOT EXISTS student_progress ("
        "  student_id TEXT NOT NULL,"
        "  chapter_id TEXT NOT NULL,"
        "  lab_id TEXT NOT NULL,"
        "  stage_index INTEGER NOT NULL,"
        "  updated_at_ms INTEGER NOT NULL,"
        "  PRIMARY KEY (student_id, lab_id)"
        ");"
        "CREATE TABLE IF NOT EXISTS misconception_records ("
        "  student_id TEXT NOT NULL,"
        "  tag_code TEXT NOT NULL,"
        "  status INTEGER NOT NULL,"
        "  last_trigger_source INTEGER NOT NULL,"
        "  socratic_tier INTEGER NOT NULL,"
        "  stuck_turns INTEGER NOT NULL,"
        "  trigger_count INTEGER NOT NULL,"
        "  relapse_count INTEGER NOT NULL,"
        "  observation_verified INTEGER NOT NULL,"
        "  transfer_passed INTEGER NOT NULL,"
        "  rubric_passed INTEGER NOT NULL,"
        "  resolved_at_ms INTEGER NOT NULL,"
        "  updated_at_ms INTEGER NOT NULL,"
        "  PRIMARY KEY (student_id, tag_code)"
        ");"
        "CREATE TABLE IF NOT EXISTS lab_action_snapshots ("
        "  id INTEGER PRIMARY KEY AUTOINCREMENT,"
        "  student_id TEXT NOT NULL,"
        "  chapter_id TEXT NOT NULL,"
        "  lab_id TEXT NOT NULL,"
        "  locked_prediction_id TEXT NOT NULL,"
        "  snapshot_json TEXT NOT NULL,"
        "  recorded_at_ms INTEGER NOT NULL"
        ");"
        "CREATE TABLE IF NOT EXISTS transfer_attempts ("
        "  id INTEGER PRIMARY KEY AUTOINCREMENT,"
        "  student_id TEXT NOT NULL,"
        "  item_id TEXT NOT NULL,"
        "  target_tag TEXT NOT NULL,"
        "  math_gap_id TEXT NOT NULL,"
        "  passed INTEGER NOT NULL,"
        "  attempted_at_ms INTEGER NOT NULL"
        ");"
        "CREATE TABLE IF NOT EXISTS sync_lesson_progress ("
        "  student_id TEXT NOT NULL,"
        "  section_index INTEGER NOT NULL,"
        "  phase INTEGER NOT NULL,"
        "  observed_mask INTEGER NOT NULL,"
        "  misses INTEGER NOT NULL,"
        "  prediction INTEGER NOT NULL,"
        "  record_a TEXT NOT NULL,"
        "  record_b TEXT NOT NULL,"
        "  reason TEXT NOT NULL,"
        "  updated_at_ms INTEGER NOT NULL,"
        "  PRIMARY KEY (student_id, section_index)"
        ");"
        "CREATE TABLE IF NOT EXISTS capstone_records ("
        "  student_id TEXT NOT NULL,"
        "  capstone_index INTEGER NOT NULL,"
        "  evidence_text TEXT NOT NULL,"
        "  updated_at_ms INTEGER NOT NULL,"
        "  PRIMARY KEY (student_id, capstone_index)"
        ");";
    char* errMsg = nullptr;
    const int rc = sqlite3_exec(db_, kSchemaSql, nullptr, nullptr, &errMsg);
    if (errMsg != nullptr) {
        sqlite3_free(errMsg);
    }
    return rc == SQLITE_OK;
}

bool SqliteStudentProfileStore::SaveProgress(const StudentProgressRecord& record) {
    if (db_ == nullptr) {
        return false;
    }
    static constexpr const char* kSql =
        "INSERT OR REPLACE INTO student_progress "
        "(student_id, chapter_id, lab_id, stage_index, updated_at_ms) "
        "VALUES (?, ?, ?, ?, ?);";
    sqlite3_stmt* stmt = nullptr;
    if (sqlite3_prepare_v2(db_, kSql, -1, &stmt, nullptr) != SQLITE_OK) {
        return false;
    }
    sqlite3_bind_text(stmt, 1, record.studentId.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_text(stmt, 2, record.chapterId.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_text(stmt, 3, record.labId.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_int(stmt, 4, static_cast<int>(record.stageIndex));
    sqlite3_bind_int64(stmt, 5, static_cast<sqlite3_int64>(record.updatedAtMs));
    const bool ok = (sqlite3_step(stmt) == SQLITE_DONE);
    sqlite3_finalize(stmt);
    return ok;
}

std::vector<StudentProgressRecord> SqliteStudentProfileStore::LoadAllProgress(
    std::string_view studentId) const {
    std::vector<StudentProgressRecord> out;
    if (db_ == nullptr) {
        return out;
    }
    static constexpr const char* kSql =
        "SELECT student_id, chapter_id, lab_id, stage_index, updated_at_ms "
        "FROM student_progress WHERE student_id = ?;";
    sqlite3_stmt* stmt = nullptr;
    if (sqlite3_prepare_v2(db_, kSql, -1, &stmt, nullptr) != SQLITE_OK) {
        return out;
    }
    sqlite3_bind_text(stmt, 1, studentId.data(), static_cast<int>(studentId.size()), SQLITE_TRANSIENT);
    while (sqlite3_step(stmt) == SQLITE_ROW) {
        StudentProgressRecord rec;
        rec.studentId = ColumnText(stmt, 0);
        rec.chapterId = ColumnText(stmt, 1);
        rec.labId = ColumnText(stmt, 2);
        rec.stageIndex = static_cast<std::uint8_t>(sqlite3_column_int(stmt, 3));
        rec.updatedAtMs = static_cast<std::uint64_t>(sqlite3_column_int64(stmt, 4));
        out.push_back(std::move(rec));
    }
    sqlite3_finalize(stmt);
    return out;
}

bool SqliteStudentProfileStore::SaveMisconception(const PersistedMisconceptionRecord& record) {
    if (db_ == nullptr) {
        return false;
    }
    static constexpr const char* kSql =
        "INSERT OR REPLACE INTO misconception_records "
        "(student_id, tag_code, status, last_trigger_source, socratic_tier, stuck_turns, "
        " trigger_count, relapse_count, observation_verified, transfer_passed, rubric_passed, "
        " resolved_at_ms, updated_at_ms) "
        "VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?);";
    sqlite3_stmt* stmt = nullptr;
    if (sqlite3_prepare_v2(db_, kSql, -1, &stmt, nullptr) != SQLITE_OK) {
        return false;
    }
    sqlite3_bind_text(stmt, 1, record.studentId.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_text(stmt, 2, record.tagCode.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_int(stmt, 3, static_cast<int>(record.status));
    sqlite3_bind_int(stmt, 4, static_cast<int>(record.lastTriggerSource));
    sqlite3_bind_int(stmt, 5, static_cast<int>(record.socraticTier));
    sqlite3_bind_int(stmt, 6, static_cast<int>(record.stuckTurns));
    sqlite3_bind_int64(stmt, 7, static_cast<sqlite3_int64>(record.triggerCount));
    sqlite3_bind_int64(stmt, 8, static_cast<sqlite3_int64>(record.relapseCount));
    sqlite3_bind_int(stmt, 9, record.observationVerified ? 1 : 0);
    sqlite3_bind_int(stmt, 10, record.transferPassed ? 1 : 0);
    sqlite3_bind_int(stmt, 11, record.rubricPassed ? 1 : 0);
    sqlite3_bind_int64(stmt, 12, static_cast<sqlite3_int64>(record.resolvedAtMs));
    sqlite3_bind_int64(stmt, 13, static_cast<sqlite3_int64>(record.updatedAtMs));
    const bool ok = (sqlite3_step(stmt) == SQLITE_DONE);
    sqlite3_finalize(stmt);
    return ok;
}

std::vector<PersistedMisconceptionRecord> SqliteStudentProfileStore::LoadAllMisconceptions(
    std::string_view studentId) const {
    std::vector<PersistedMisconceptionRecord> out;
    if (db_ == nullptr) {
        return out;
    }
    static constexpr const char* kSql =
        "SELECT student_id, tag_code, status, last_trigger_source, socratic_tier, stuck_turns, "
        "       trigger_count, relapse_count, observation_verified, transfer_passed, rubric_passed, "
        "       resolved_at_ms, updated_at_ms "
        "FROM misconception_records WHERE student_id = ?;";
    sqlite3_stmt* stmt = nullptr;
    if (sqlite3_prepare_v2(db_, kSql, -1, &stmt, nullptr) != SQLITE_OK) {
        return out;
    }
    sqlite3_bind_text(stmt, 1, studentId.data(), static_cast<int>(studentId.size()), SQLITE_TRANSIENT);
    while (sqlite3_step(stmt) == SQLITE_ROW) {
        PersistedMisconceptionRecord rec;
        rec.studentId = ColumnText(stmt, 0);
        rec.tagCode = ColumnText(stmt, 1);
        rec.status = static_cast<MisconceptionStatus>(sqlite3_column_int(stmt, 2));
        rec.lastTriggerSource = static_cast<TriggerSource>(sqlite3_column_int(stmt, 3));
        rec.socraticTier = static_cast<std::uint8_t>(sqlite3_column_int(stmt, 4));
        rec.stuckTurns = static_cast<std::uint8_t>(sqlite3_column_int(stmt, 5));
        rec.triggerCount = static_cast<std::uint32_t>(sqlite3_column_int64(stmt, 6));
        rec.relapseCount = static_cast<std::uint32_t>(sqlite3_column_int64(stmt, 7));
        rec.observationVerified = (sqlite3_column_int(stmt, 8) != 0);
        rec.transferPassed = (sqlite3_column_int(stmt, 9) != 0);
        rec.rubricPassed = (sqlite3_column_int(stmt, 10) != 0);
        rec.resolvedAtMs = static_cast<std::uint64_t>(sqlite3_column_int64(stmt, 11));
        rec.updatedAtMs = static_cast<std::uint64_t>(sqlite3_column_int64(stmt, 12));
        out.push_back(std::move(rec));
    }
    sqlite3_finalize(stmt);
    return out;
}

bool SqliteStudentProfileStore::AppendLabSnapshot(const LabSnapshotRecord& record) {
    if (db_ == nullptr) {
        return false;
    }
    static constexpr const char* kSql =
        "INSERT INTO lab_action_snapshots "
        "(student_id, chapter_id, lab_id, locked_prediction_id, snapshot_json, recorded_at_ms) "
        "VALUES (?, ?, ?, ?, ?, ?);";
    sqlite3_stmt* stmt = nullptr;
    if (sqlite3_prepare_v2(db_, kSql, -1, &stmt, nullptr) != SQLITE_OK) {
        return false;
    }
    sqlite3_bind_text(stmt, 1, record.studentId.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_text(stmt, 2, record.chapterId.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_text(stmt, 3, record.labId.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_text(stmt, 4, record.lockedPredictionId.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_text(stmt, 5, record.snapshotJson.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_int64(stmt, 6, static_cast<sqlite3_int64>(record.recordedAtMs));
    const bool ok = (sqlite3_step(stmt) == SQLITE_DONE);
    sqlite3_finalize(stmt);
    return ok;
}

std::vector<LabSnapshotRecord> SqliteStudentProfileStore::LoadRecentSnapshots(
    std::string_view studentId,
    std::size_t maxCount) const {
    std::vector<LabSnapshotRecord> out;
    if (db_ == nullptr) {
        return out;
    }
    static constexpr const char* kSql =
        "SELECT student_id, chapter_id, lab_id, locked_prediction_id, snapshot_json, recorded_at_ms "
        "FROM lab_action_snapshots WHERE student_id = ? ORDER BY id DESC LIMIT ?;";
    sqlite3_stmt* stmt = nullptr;
    if (sqlite3_prepare_v2(db_, kSql, -1, &stmt, nullptr) != SQLITE_OK) {
        return out;
    }
    sqlite3_bind_text(stmt, 1, studentId.data(), static_cast<int>(studentId.size()), SQLITE_TRANSIENT);
    sqlite3_bind_int64(stmt, 2, static_cast<sqlite3_int64>(maxCount));
    while (sqlite3_step(stmt) == SQLITE_ROW) {
        LabSnapshotRecord rec;
        rec.studentId = ColumnText(stmt, 0);
        rec.chapterId = ColumnText(stmt, 1);
        rec.labId = ColumnText(stmt, 2);
        rec.lockedPredictionId = ColumnText(stmt, 3);
        rec.snapshotJson = ColumnText(stmt, 4);
        rec.recordedAtMs = static_cast<std::uint64_t>(sqlite3_column_int64(stmt, 5));
        out.push_back(std::move(rec));
    }
    sqlite3_finalize(stmt);
    std::reverse(out.begin(), out.end());
    return out;
}

bool SqliteStudentProfileStore::RecordTransferAttempt(const TransferAttemptRecord& record) {
    if (db_ == nullptr) {
        return false;
    }
    static constexpr const char* kSql =
        "INSERT INTO transfer_attempts "
        "(student_id, item_id, target_tag, math_gap_id, passed, attempted_at_ms) "
        "VALUES (?, ?, ?, ?, ?, ?);";
    sqlite3_stmt* stmt = nullptr;
    if (sqlite3_prepare_v2(db_, kSql, -1, &stmt, nullptr) != SQLITE_OK) {
        return false;
    }
    sqlite3_bind_text(stmt, 1, record.studentId.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_text(stmt, 2, record.itemId.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_text(stmt, 3, record.targetTag.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_text(stmt, 4, record.mathGapId.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_int(stmt, 5, record.passed ? 1 : 0);
    sqlite3_bind_int64(stmt, 6, static_cast<sqlite3_int64>(record.attemptedAtMs));
    const bool ok = (sqlite3_step(stmt) == SQLITE_DONE);
    sqlite3_finalize(stmt);
    return ok;
}

std::vector<TransferAttemptRecord> SqliteStudentProfileStore::LoadTransferAttempts(
    std::string_view studentId) const {
    std::vector<TransferAttemptRecord> out;
    if (db_ == nullptr) {
        return out;
    }
    static constexpr const char* kSql =
        "SELECT student_id, item_id, target_tag, math_gap_id, passed, attempted_at_ms "
        "FROM transfer_attempts WHERE student_id = ? ORDER BY id ASC;";
    sqlite3_stmt* stmt = nullptr;
    if (sqlite3_prepare_v2(db_, kSql, -1, &stmt, nullptr) != SQLITE_OK) {
        return out;
    }
    sqlite3_bind_text(stmt, 1, studentId.data(), static_cast<int>(studentId.size()), SQLITE_TRANSIENT);
    while (sqlite3_step(stmt) == SQLITE_ROW) {
        TransferAttemptRecord rec;
        rec.studentId = ColumnText(stmt, 0);
        rec.itemId = ColumnText(stmt, 1);
        rec.targetTag = ColumnText(stmt, 2);
        rec.mathGapId = ColumnText(stmt, 3);
        rec.passed = (sqlite3_column_int(stmt, 4) != 0);
        rec.attemptedAtMs = static_cast<std::uint64_t>(sqlite3_column_int64(stmt, 5));
        out.push_back(std::move(rec));
    }
    sqlite3_finalize(stmt);
    return out;
}

bool SqliteStudentProfileStore::SaveSyncLesson(const SyncLessonRecord& record) {
    if (db_ == nullptr || record.studentId.empty() || record.sectionIndex < 0) {
        return false;
    }
    static constexpr const char* kSql =
        "INSERT OR REPLACE INTO sync_lesson_progress "
        "(student_id, section_index, phase, observed_mask, misses, prediction, "
        " record_a, record_b, reason, updated_at_ms) "
        "VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?);";
    sqlite3_stmt* stmt = nullptr;
    if (sqlite3_prepare_v2(db_, kSql, -1, &stmt, nullptr) != SQLITE_OK) {
        return false;
    }
    sqlite3_bind_text(stmt, 1, record.studentId.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_int(stmt, 2, record.sectionIndex);
    sqlite3_bind_int(stmt, 3, record.phase);
    sqlite3_bind_int(stmt, 4, record.observedMask);
    sqlite3_bind_int(stmt, 5, record.misses);
    sqlite3_bind_int(stmt, 6, record.prediction);
    sqlite3_bind_text(stmt, 7, record.recordA.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_text(stmt, 8, record.recordB.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_text(stmt, 9, record.reason.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_int64(stmt, 10, static_cast<sqlite3_int64>(record.updatedAtMs));
    const bool ok = (sqlite3_step(stmt) == SQLITE_DONE);
    sqlite3_finalize(stmt);
    return ok;
}

std::vector<SyncLessonRecord> SqliteStudentProfileStore::LoadAllSyncLessons(
    std::string_view studentId) const {
    std::vector<SyncLessonRecord> out;
    if (db_ == nullptr) {
        return out;
    }
    static constexpr const char* kSql =
        "SELECT student_id, section_index, phase, observed_mask, misses, prediction, "
        "       record_a, record_b, reason, updated_at_ms "
        "FROM sync_lesson_progress WHERE student_id = ? ORDER BY section_index ASC;";
    sqlite3_stmt* stmt = nullptr;
    if (sqlite3_prepare_v2(db_, kSql, -1, &stmt, nullptr) != SQLITE_OK) {
        return out;
    }
    sqlite3_bind_text(stmt, 1, studentId.data(), static_cast<int>(studentId.size()), SQLITE_TRANSIENT);
    while (sqlite3_step(stmt) == SQLITE_ROW) {
        SyncLessonRecord rec;
        rec.studentId = ColumnText(stmt, 0);
        rec.sectionIndex = sqlite3_column_int(stmt, 1);
        rec.phase = sqlite3_column_int(stmt, 2);
        rec.observedMask = sqlite3_column_int(stmt, 3);
        rec.misses = sqlite3_column_int(stmt, 4);
        rec.prediction = sqlite3_column_int(stmt, 5);
        rec.recordA = ColumnText(stmt, 6);
        rec.recordB = ColumnText(stmt, 7);
        rec.reason = ColumnText(stmt, 8);
        rec.updatedAtMs = static_cast<std::uint64_t>(sqlite3_column_int64(stmt, 9));
        out.push_back(std::move(rec));
    }
    sqlite3_finalize(stmt);
    return out;
}

bool SqliteStudentProfileStore::SaveCapstone(const CapstoneRecord& record) {
    if (db_ == nullptr || record.studentId.empty() || record.capstoneIndex < 0) {
        return false;
    }
    static constexpr const char* kSql =
        "INSERT OR REPLACE INTO capstone_records "
        "(student_id, capstone_index, evidence_text, updated_at_ms) "
        "VALUES (?, ?, ?, ?);";
    sqlite3_stmt* stmt = nullptr;
    if (sqlite3_prepare_v2(db_, kSql, -1, &stmt, nullptr) != SQLITE_OK) {
        return false;
    }
    sqlite3_bind_text(stmt, 1, record.studentId.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_int(stmt, 2, record.capstoneIndex);
    sqlite3_bind_text(stmt, 3, record.evidenceText.c_str(), -1, SQLITE_TRANSIENT);
    sqlite3_bind_int64(stmt, 4, static_cast<sqlite3_int64>(record.updatedAtMs));
    const bool ok = (sqlite3_step(stmt) == SQLITE_DONE);
    sqlite3_finalize(stmt);
    return ok;
}

std::vector<CapstoneRecord> SqliteStudentProfileStore::LoadAllCapstones(
    std::string_view studentId) const {
    std::vector<CapstoneRecord> out;
    if (db_ == nullptr) {
        return out;
    }
    static constexpr const char* kSql =
        "SELECT student_id, capstone_index, evidence_text, updated_at_ms "
        "FROM capstone_records WHERE student_id = ? ORDER BY capstone_index ASC;";
    sqlite3_stmt* stmt = nullptr;
    if (sqlite3_prepare_v2(db_, kSql, -1, &stmt, nullptr) != SQLITE_OK) {
        return out;
    }
    sqlite3_bind_text(stmt, 1, studentId.data(), static_cast<int>(studentId.size()), SQLITE_TRANSIENT);
    while (sqlite3_step(stmt) == SQLITE_ROW) {
        CapstoneRecord rec;
        rec.studentId = ColumnText(stmt, 0);
        rec.capstoneIndex = sqlite3_column_int(stmt, 1);
        rec.evidenceText = ColumnText(stmt, 2);
        rec.updatedAtMs = static_cast<std::uint64_t>(sqlite3_column_int64(stmt, 3));
        out.push_back(std::move(rec));
    }
    sqlite3_finalize(stmt);
    return out;
}

MisconceptionBookSummary SqliteStudentProfileStore::BuildMisconceptionBook(
    std::string_view studentId) const {
    return AssembleMisconceptionBook(
        studentId,
        LoadAllMisconceptions(studentId),
        LoadTransferAttempts(studentId));
}

void SqliteStudentProfileStore::ClearStudentData(std::string_view studentId) {
    if (db_ == nullptr) {
        return;
    }
    static constexpr const char* kTables[6] = {
        "DELETE FROM student_progress WHERE student_id = ?;",
        "DELETE FROM misconception_records WHERE student_id = ?;",
        "DELETE FROM lab_action_snapshots WHERE student_id = ?;",
        "DELETE FROM transfer_attempts WHERE student_id = ?;",
        "DELETE FROM sync_lesson_progress WHERE student_id = ?;",
        "DELETE FROM capstone_records WHERE student_id = ?;",
    };
    for (const char* sql : kTables) {
        sqlite3_stmt* stmt = nullptr;
        if (sqlite3_prepare_v2(db_, sql, -1, &stmt, nullptr) == SQLITE_OK) {
            sqlite3_bind_text(stmt, 1, studentId.data(), static_cast<int>(studentId.size()), SQLITE_TRANSIENT);
            sqlite3_step(stmt);
            sqlite3_finalize(stmt);
        }
    }
}

} // namespace enjoyclass

#endif // ENJOYCLASS_HAS_SQLITE
