#include "enjoyclass/EnjoyClassCApi.h"

#include <cstring>
#include <new>
#include <string>
#include <string_view>

#include "enjoyclass/LabSessionManager.hpp"

namespace {

int CopyStringToBuffer(const std::string& src, char* outBuf, std::size_t bufCap) noexcept {
    if (outBuf == nullptr || bufCap == 0u) {
        return EC_ERR_BUFFER_TOO_SMALL;
    }
    if (src.size() + 1u > bufCap) {
        const std::size_t copyLen = bufCap - 1u;
        if (copyLen > 0u) {
            std::memcpy(outBuf, src.data(), copyLen);
        }
        outBuf[copyLen] = '\0';
        return EC_ERR_BUFFER_TOO_SMALL;
    }
    if (!src.empty()) {
        std::memcpy(outBuf, src.data(), src.size());
    }
    outBuf[src.size()] = '\0';
    return static_cast<int>(src.size());
}

enjoyclass::LabSessionManager* AsManager(EcSessionHandle handle) noexcept {
    return reinterpret_cast<enjoyclass::LabSessionManager*>(handle);
}

} // namespace

extern "C" {

EcSessionHandle ec_session_create(const char* student_id) {
    const std::string id = (student_id != nullptr && student_id[0] != '\0')
        ? std::string(student_id)
        : std::string("local_student_01");
    auto* mgr = new (std::nothrow) enjoyclass::LabSessionManager(id);
    return reinterpret_cast<EcSessionHandle>(mgr);
}

void ec_session_destroy(EcSessionHandle handle) {
    delete AsManager(handle);
}

int ec_session_load_curriculum_dir(EcSessionHandle handle, const char* curriculum_dir) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr || curriculum_dir == nullptr) {
        return EC_ERR_INVALID_ARG;
    }
    return static_cast<int>(mgr->LoadCurriculumDir(std::string(curriculum_dir)));
}

int ec_session_switch_lab(EcSessionHandle handle, const char* lab_id) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr || lab_id == nullptr) {
        return 0;
    }
    return mgr->SwitchLab(std::string_view(lab_id)) ? 1 : 0;
}

int ec_dispatch_action_json(
    EcSessionHandle handle,
    const char* action_json,
    char* out_buf,
    size_t buf_cap) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr || action_json == nullptr) {
        return EC_ERR_INVALID_ARG;
    }
    const auto res = mgr->DispatchActionJson(std::string_view(action_json));
    if (!res.accepted) {
        return EC_ERR_INVALID_ARG;
    }
    const std::string snapJson = mgr->CurrentSnapshotJson();
    return CopyStringToBuffer(snapJson, out_buf, buf_cap);
}

int ec_get_snapshot_json(
    EcSessionHandle handle,
    char* out_buf,
    size_t buf_cap) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr) {
        return EC_ERR_INVALID_ARG;
    }
    return CopyStringToBuffer(mgr->CurrentSnapshotJson(), out_buf, buf_cap);
}

int ec_tutor_respond_json(
    EcSessionHandle handle,
    const char* input_json,
    char* out_buf,
    size_t buf_cap) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr) {
        return EC_ERR_INVALID_ARG;
    }
    const std::string_view payload = (input_json != nullptr) ? std::string_view(input_json) : std::string_view("{}");
    return CopyStringToBuffer(mgr->RespondTutorJson(payload), out_buf, buf_cap);
}

int ec_tutor_respond_async(
    EcSessionHandle handle,
    const char* input_json) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr) {
        return 0;
    }
    const std::string_view payload = (input_json != nullptr) ? std::string_view(input_json) : std::string_view("{}");
    mgr->RespondTutorAsyncJson(payload);
    return 1;
}

int ec_tutor_poll_event_json(
    EcSessionHandle handle,
    char* out_buf,
    size_t buf_cap) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr) {
        return EC_ERR_INVALID_ARG;
    }
    std::string ev;
    if (!mgr->PollTutorEventJson(ev)) {
        if (out_buf != nullptr && buf_cap > 0u) {
            out_buf[0] = '\0';
        }
        return 0;
    }
    return CopyStringToBuffer(ev, out_buf, buf_cap);
}

int ec_get_next_transfer_item_json(
    EcSessionHandle handle,
    const char* tag_code,
    const char* exclude_item_id,
    char* out_buf,
    size_t buf_cap) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr || tag_code == nullptr) {
        return EC_ERR_INVALID_ARG;
    }
    const std::string_view excl = (exclude_item_id != nullptr) ? std::string_view(exclude_item_id) : std::string_view{};
    return CopyStringToBuffer(mgr->GetNextTransferItemJson(std::string_view(tag_code), excl), out_buf, buf_cap);
}

int ec_try_resolve_tag(
    EcSessionHandle handle,
    const char* tag_code,
    int rubric_passed) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr || tag_code == nullptr) {
        return EC_ERR_INVALID_ARG;
    }
    return mgr->TryResolveTag(std::string_view(tag_code), rubric_passed != 0) ? 1 : 0;
}

int ec_record_transfer_attempt(
    EcSessionHandle handle,
    const char* item_id,
    const char* tag_code,
    const char* math_gap_id,
    int passed,
    uint64_t timestamp_ms) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr || item_id == nullptr || tag_code == nullptr) {
        return EC_ERR_INVALID_ARG;
    }
    const std::string_view mathGap = (math_gap_id != nullptr) ? std::string_view(math_gap_id) : std::string_view{};
    return mgr->RecordTransferAttempt(
        std::string_view(item_id),
        std::string_view(tag_code),
        mathGap,
        passed != 0,
        timestamp_ms) ? 1 : 0;
}

int ec_save_sync_lesson(
    EcSessionHandle handle,
    int section_index,
    int phase,
    int observed_mask,
    int misses,
    int prediction,
    const char* record_a,
    const char* record_b,
    const char* reason,
    uint64_t timestamp_ms) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr || section_index < 0) {
        return EC_ERR_INVALID_ARG;
    }
    enjoyclass::SyncLessonRecord rec;
    rec.sectionIndex = section_index;
    rec.phase = phase;
    rec.observedMask = observed_mask;
    rec.misses = misses;
    rec.prediction = prediction;
    rec.recordA = (record_a != nullptr) ? std::string(record_a) : std::string{};
    rec.recordB = (record_b != nullptr) ? std::string(record_b) : std::string{};
    rec.reason = (reason != nullptr) ? std::string(reason) : std::string{};
    rec.updatedAtMs = timestamp_ms;
    return mgr->SaveSyncLesson(rec) ? 1 : 0;
}

int ec_save_capstone(
    EcSessionHandle handle,
    int capstone_index,
    const char* evidence_text,
    uint64_t timestamp_ms) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr || capstone_index < 0) {
        return EC_ERR_INVALID_ARG;
    }
    enjoyclass::CapstoneRecord rec;
    rec.capstoneIndex = capstone_index;
    rec.evidenceText = (evidence_text != nullptr) ? std::string(evidence_text) : std::string{};
    rec.updatedAtMs = timestamp_ms;
    return mgr->SaveCapstone(rec) ? 1 : 0;
}

int ec_get_sync_state_json(
    EcSessionHandle handle,
    char* out_buf,
    size_t buf_cap) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr) {
        return EC_ERR_INVALID_ARG;
    }
    return CopyStringToBuffer(mgr->BuildSyncStateJson(), out_buf, buf_cap);
}

int ec_get_misconception_book_json(
    EcSessionHandle handle,
    char* out_buf,
    size_t buf_cap) {
    auto* mgr = AsManager(handle);
    if (mgr == nullptr) {
        return EC_ERR_INVALID_ARG;
    }
    return CopyStringToBuffer(mgr->BuildMisconceptionBookJson(), out_buf, buf_cap);
}

} // extern "C"
