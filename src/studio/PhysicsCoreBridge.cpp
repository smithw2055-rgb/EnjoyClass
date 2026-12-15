#include "PhysicsCoreBridge.hpp"

#include <filesystem>
#include <fstream>
#include <sstream>
#include <utility>

namespace enjoyclass {

namespace {

std::string ReadSmallTextFile(const std::string& path) {
    if (path.empty()) {
        return {};
    }
    std::error_code ec;
    if (!std::filesystem::is_regular_file(path, ec)) {
        return {};
    }
    std::ifstream in(path, std::ios::binary);
    if (!in) {
        return {};
    }
    std::ostringstream ss;
    ss << in.rdbuf();
    return ss.str();
}

} // namespace

PhysicsCoreBridge::PhysicsCoreBridge(StudioBridgeConfig config)
    : config_(std::move(config)) {
    activeStore_ = &memoryStore_;

#ifdef ENJOYCLASS_HAS_SQLITE
    if (!config_.sqliteDbPath.empty()) {
        std::error_code ec;
        const std::filesystem::path dbPath(config_.sqliteDbPath);
        if (dbPath.has_parent_path()) {
            std::filesystem::create_directories(dbPath.parent_path(), ec);
        }
        auto db = std::make_unique<SqliteStudentProfileStore>(config_.sqliteDbPath);
        if (db->Open()) {
            activeStore_ = db.get();
            sqliteStore_ = std::move(db);
            sqliteActive_ = true;
        }
    }
#endif

    session_ = std::make_unique<LabSessionManager>(config_.studentId, activeStore_);

    if (!config_.curriculumRootDir.empty()) {
        loadedTransferCount_ = session_->LoadCurriculumDir(config_.curriculumRootDir);
    }

    if (config_.enableEnvCloudLlm) {
        const CloudLlmConfig llmCfg = CloudLlmConfig::FromEnvironment();
        if (llmCfg.IsConfigured()) {
            cloudProvider_ = std::make_unique<CloudLlmTutorProvider>(
                httpClient_,
                session_->Misconceptions(),
                llmCfg);
            session_->AttachCloudProvider(cloudProvider_.get(), &httpClient_);
        }
    }

    // One-time legacy plain-text migration when unified store has no sync lessons yet.
    if (!config_.legacyStudyFilePath.empty() &&
        activeStore_->LoadAllSyncLessons(session_->StudentId()).empty()) {
        const std::string legacyText = ReadSmallTextFile(config_.legacyStudyFilePath);
        if (!legacyText.empty()) {
            migratedLegacyCount_ = session_->ImportLegacyStudyText(legacyText, 0u);
        }
    }
}

PhysicsCoreBridge::~PhysicsCoreBridge() {
    httpClient_.JoinAll();
}

bool PhysicsCoreBridge::SwitchLab(std::string_view labId) {
    return session_->SwitchLab(labId);
}

std::string_view PhysicsCoreBridge::ActiveLabId() const noexcept {
    return session_->ActiveLabId();
}

std::string PhysicsCoreBridge::DispatchActionJson(std::string_view actionJson) {
    const auto res = session_->DispatchActionJson(actionJson);
    if (!res.accepted) {
        return "{}";
    }
    return session_->CurrentSnapshotJson();
}

std::string PhysicsCoreBridge::GetSnapshotJson() const {
    return session_->CurrentSnapshotJson();
}

void PhysicsCoreBridge::BeginTutorRespondAsync(std::string_view inputJson) {
    session_->RespondTutorAsyncJson(inputJson);
}

bool PhysicsCoreBridge::PollTutorEventJson(std::string& outEventJson) {
    return session_->PollTutorEventJson(outEventJson);
}

std::string PhysicsCoreBridge::RespondTutorSyncJson(std::string_view inputJson) {
    return session_->RespondTutorJson(inputJson);
}

std::string PhysicsCoreBridge::GetNextTransferItemJson(
    std::string_view tagCode,
    std::string_view excludeItemId) const {
    return session_->GetNextTransferItemJson(tagCode, excludeItemId);
}

bool PhysicsCoreBridge::TryResolveTag(
    std::string_view tagCode,
    bool rubricPassed,
    std::uint64_t timestampMs) {
    return session_->TryResolveTag(tagCode, rubricPassed, timestampMs);
}

bool PhysicsCoreBridge::RecordTransferAttempt(
    std::string_view itemId,
    std::string_view tagCode,
    std::string_view mathGapId,
    bool passed,
    std::uint64_t timestampMs) {
    return session_->RecordTransferAttempt(itemId, tagCode, mathGapId, passed, timestampMs);
}

bool PhysicsCoreBridge::SaveSyncLesson(const SyncLessonRecord& record) {
    return session_->SaveSyncLesson(record);
}

bool PhysicsCoreBridge::SaveCapstone(const CapstoneRecord& record) {
    return session_->SaveCapstone(record);
}

std::string PhysicsCoreBridge::GetSyncStateJson() const {
    return session_->BuildSyncStateJson();
}

std::string PhysicsCoreBridge::GetMisconceptionBookJson() const {
    return session_->BuildMisconceptionBookJson();
}

} // namespace enjoyclass
