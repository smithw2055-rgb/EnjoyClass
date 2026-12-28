#include "enjoyclass/math/EnjoyClassMathCApi.h"

#include <cstdlib>
#include <cstring>
#include <memory>
#include <sstream>
#include <string>
#include <string_view>

#include "enjoyclass/math/MathCoachSessionManager.hpp"

struct EcMathSessionOpaque {
    std::unique_ptr<enjoyclass::math::MathCoachSessionManager> mgr;
};

namespace {

int WriteJsonToBuffer(const std::string& json, char* outBuf, size_t bufCap) {
    if (!outBuf || bufCap == 0) {
        return EC_MATH_ERR_INVALID_ARG;
    }
    if (json.size() + 1u > bufCap) {
        return EC_MATH_ERR_BUFFER_TOO_SMALL;
    }
    std::memcpy(outBuf, json.data(), json.size());
    outBuf[json.size()] = '\0';
    return static_cast<int>(json.size());
}

std::string ExtractJsonString(std::string_view json, std::string_view key) {
    const std::string needle = "\"" + std::string(key) + "\"";
    std::size_t pos = json.find(needle);
    if (pos == std::string_view::npos) return {};
    pos = json.find(':', pos + needle.size());
    if (pos == std::string_view::npos) return {};
    pos = json.find('"', pos + 1);
    if (pos == std::string_view::npos) return {};
    ++pos;
    std::string out;
    while (pos < json.size()) {
        if (json[pos] == '\\' && pos + 1 < json.size()) {
            out.push_back(json[pos + 1]);
            pos += 2;
        } else if (json[pos] == '"') {
            break;
        } else {
            out.push_back(json[pos]);
            ++pos;
        }
    }
    return out;
}

double ExtractJsonNumber(std::string_view json, std::string_view key, double fallback = 0.0) {
    const std::string needle = "\"" + std::string(key) + "\"";
    std::size_t pos = json.find(needle);
    if (pos == std::string_view::npos) return fallback;
    pos = json.find(':', pos + needle.size());
    if (pos == std::string_view::npos) return fallback;
    ++pos;
    while (pos < json.size() && (json[pos] == ' ' || json[pos] == '\t')) ++pos;
    if (pos >= json.size()) return fallback;
    const std::string tail(json.substr(pos));
    char* endPtr = nullptr;
    const double val = std::strtod(tail.c_str(), &endPtr);
    if (endPtr == tail.c_str()) return fallback;
    return val;
}

} // namespace

extern "C" {

EcMathSessionHandle ec_math_session_create(const char* student_id) {
    auto* opaque = new EcMathSessionOpaque();
    opaque->mgr = std::make_unique<enjoyclass::math::MathCoachSessionManager>(
        student_id ? std::string(student_id) : std::string("student_default"));
    return opaque;
}

void ec_math_session_destroy(EcMathSessionHandle handle) {
    delete handle;
}

int ec_math_switch_coach(EcMathSessionHandle handle, const char* coach_id) {
    if (!handle || !handle->mgr || !coach_id) {
        return 0;
    }
    return handle->mgr->SwitchCoach(coach_id) ? 1 : 0;
}

int ec_math_dispatch_action_json(
    EcMathSessionHandle handle,
    const char* action_json,
    char* out_buf,
    size_t buf_cap) {
    if (!handle || !handle->mgr || !action_json) {
        return EC_MATH_ERR_INVALID_ARG;
    }
    const std::string_view json(action_json);
    enjoyclass::math::MathActionEvent ev{};
    ev.controlId = ExtractJsonString(json, "controlId");
    ev.eventType = ExtractJsonString(json, "eventType");
    ev.stringValue = ExtractJsonString(json, "stringValue");
    ev.numericValue = ExtractJsonNumber(json, "numericValue", 0.0);
    ev.timestampMs = static_cast<std::uint64_t>(ExtractJsonNumber(json, "timestampMs", 0.0));

    (void)handle->mgr->DispatchAction(ev);
    const std::string snapJson = handle->mgr->CurrentSnapshot().ToJson();
    return WriteJsonToBuffer(snapJson, out_buf, buf_cap);
}

int ec_math_get_snapshot_json(
    EcMathSessionHandle handle,
    char* out_buf,
    size_t buf_cap) {
    if (!handle || !handle->mgr) {
        return EC_MATH_ERR_INVALID_ARG;
    }
    return WriteJsonToBuffer(handle->mgr->CurrentSnapshot().ToJson(), out_buf, buf_cap);
}

int ec_math_get_misconception_book_json(
    EcMathSessionHandle handle,
    char* out_buf,
    size_t buf_cap) {
    if (!handle || !handle->mgr) {
        return EC_MATH_ERR_INVALID_ARG;
    }
    return WriteJsonToBuffer(handle->mgr->Misconceptions().BookToJson(), out_buf, buf_cap);
}

int ec_math_try_resolve_tag(
    EcMathSessionHandle handle,
    const char* tag_code,
    int transfer_passed,
    int pass_increment,
    uint64_t timestamp_ms) {
    if (!handle || !handle->mgr || !tag_code) {
        return EC_MATH_ERR_INVALID_ARG;
    }
    if (!enjoyclass::math::ParseMathTagCode(tag_code).has_value()) {
        return EC_MATH_ERR_INVALID_ARG;
    }
    const std::uint8_t inc = (pass_increment <= 0) ? 1u : static_cast<std::uint8_t>(pass_increment);
    return handle->mgr->TryResolveTag(tag_code, transfer_passed != 0, timestamp_ms, inc) ? 1 : 0;
}

int ec_math_check_input_json(
    EcMathSessionHandle handle,
    const char* utterance,
    char* out_buf,
    size_t buf_cap) {
    if (!handle || !handle->mgr || !utterance) {
        return EC_MATH_ERR_INVALID_ARG;
    }
    const auto r = handle->mgr->CheckStudentInput(utterance);
    std::ostringstream os;
    os << "{\"safe\":" << (r.decision == enjoyclass::math::MathInputDecision::Safe ? "true" : "false")
       << ",\"reason\":\"" << enjoyclass::math::JsonEscape(r.reason)
       << "\",\"redirectReply\":\"" << enjoyclass::math::JsonEscape(r.redirectReply) << "\"}";
    return WriteJsonToBuffer(os.str(), out_buf, buf_cap);
}

int ec_math_sanitize_tutor_json(
    EcMathSessionHandle handle,
    const char* active_tag_code,
    int socratic_tier,
    const char* reply_text,
    char* out_buf,
    size_t buf_cap) {
    if (!handle || !handle->mgr || !reply_text) {
        return EC_MATH_ERR_INVALID_ARG;
    }
    enjoyclass::math::MathTutorTurnOutput turn{};
    turn.replyText = reply_text;
    const auto report = handle->mgr->SanitizeTutorOutput(
        active_tag_code ? std::string_view(active_tag_code) : std::string_view{},
        static_cast<std::uint8_t>(socratic_tier < 1 ? 1 : (socratic_tier > 3 ? 3 : socratic_tier)),
        turn);

    std::ostringstream os;
    os << "{\"replyText\":\"" << enjoyclass::math::JsonEscape(turn.replyText) << "\","
       << "\"blockedDirectAnswer\":" << (report.blockedDirectAnswer ? "true" : "false") << ","
       << "\"blockedOutOfScopeSyllabus\":" << (report.blockedOutOfScopeSyllabus ? "true" : "false") << ","
       << "\"blockedCrossChapterSpoiler\":" << (report.blockedCrossChapterSpoiler ? "true" : "false") << ","
       << "\"truthOrMultiCaseMismatch\":" << (report.truthOrMultiCaseMismatch ? "true" : "false") << ","
       << "\"blockedMathRigorError\":" << (report.blockedMathRigorError ? "true" : "false") << ","
       << "\"trimmedReplyLength\":" << (report.trimmedReplyLength ? "true" : "false") << ","
       << "\"reason\":\"" << enjoyclass::math::JsonEscape(report.reason) << "\","
       << "\"detail\":\"" << enjoyclass::math::JsonEscape(report.detail) << "\","
       << "\"quickChips\":[";
    for (std::size_t i = 0; i < turn.quickChips.size(); ++i) {
        if (i > 0) os << ",";
        os << "\"" << enjoyclass::math::JsonEscape(turn.quickChips[i]) << "\"";
    }
    os << "]}";
    return WriteJsonToBuffer(os.str(), out_buf, buf_cap);
}

} // extern "C"
