#include "enjoyclass/chem/EnjoyClassChemCApi.h"

#include <cctype>
#include <cstdlib>
#include <cstring>
#include <memory>
#include <sstream>
#include <string>
#include <string_view>

#include "enjoyclass/chem/ChemLabSessionManager.hpp"

struct EcChemSessionOpaque {
    enjoyclass::chem::ChemLabSessionManager manager;
    explicit EcChemSessionOpaque(std::string sid) : manager(std::move(sid)) {}
};

namespace {

int WriteJsonToBuffer(const std::string& json, char* outBuf, size_t bufCap) noexcept {
    if (outBuf == nullptr || bufCap == 0u) {
        return EC_CHEM_ERR_INVALID_ARG;
    }
    if (json.size() + 1u > bufCap) {
        outBuf[0] = '\0';
        return EC_CHEM_ERR_BUFFER_TOO_SMALL;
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
    ++pos;
    while (pos < json.size() && std::isspace(static_cast<unsigned char>(json[pos]))) ++pos;
    if (pos >= json.size() || json[pos] != '\"') return {};
    ++pos;
    std::string out;
    while (pos < json.size()) {
        if (json[pos] == '\\' && pos + 1u < json.size()) {
            out.push_back(json[pos + 1u]);
            pos += 2u;
        } else if (json[pos] == '\"') {
            break;
        } else {
            out.push_back(json[pos]);
            ++pos;
        }
    }
    return out;
}

double ExtractJsonNumber(std::string_view json, std::string_view key, double defVal = 0.0) {
    const std::string needle = "\"" + std::string(key) + "\"";
    std::size_t pos = json.find(needle);
    if (pos == std::string_view::npos) return defVal;
    pos = json.find(':', pos + needle.size());
    if (pos == std::string_view::npos) return defVal;
    ++pos;
    while (pos < json.size() && std::isspace(static_cast<unsigned char>(json[pos]))) ++pos;
    if (pos >= json.size()) return defVal;
    std::size_t end = pos;
    while (end < json.size() &&
           (std::isdigit(static_cast<unsigned char>(json[end])) || json[end] == '-' ||
            json[end] == '+' || json[end] == '.' || json[end] == 'e' || json[end] == 'E')) {
        ++end;
    }
    if (end == pos) return defVal;
    return std::strtod(std::string(json.substr(pos, end - pos)).c_str(), nullptr);
}

} // namespace

extern "C" {

EcChemSessionHandle ec_chem_session_create(const char* student_id) {
    std::string sid = (student_id != nullptr && student_id[0] != '\0') ? student_id : "student_default";
    return new EcChemSessionOpaque(std::move(sid));
}

void ec_chem_session_destroy(EcChemSessionHandle handle) {
    delete handle;
}

int ec_chem_switch_lab(EcChemSessionHandle handle, const char* lab_id) {
    if (handle == nullptr || lab_id == nullptr) {
        return 0;
    }
    return handle->manager.SwitchLab(lab_id) ? 1 : 0;
}

int ec_chem_dispatch_action_json(
    EcChemSessionHandle handle,
    const char* action_json,
    char* out_buf,
    size_t buf_cap) {
    if (handle == nullptr || action_json == nullptr) {
        return EC_CHEM_ERR_INVALID_ARG;
    }
    const std::string_view json(action_json);
    enjoyclass::chem::ChemActionEvent ev;
    ev.controlId = ExtractJsonString(json, "controlId");
    ev.eventType = ExtractJsonString(json, "eventType");
    ev.stringValue = ExtractJsonString(json, "stringValue");
    ev.numericValue = ExtractJsonNumber(json, "numericValue", 0.0);
    ev.timestampMs = static_cast<std::uint64_t>(ExtractJsonNumber(json, "timestampMs", 0.0));
    if (ev.controlId.empty()) {
        return EC_CHEM_ERR_INVALID_ARG;
    }
    const auto res = handle->manager.DispatchAction(ev);
    if (!res.accepted) {
        return EC_CHEM_ERR_INVALID_ARG;
    }
    return WriteJsonToBuffer(handle->manager.CurrentSnapshot().ToJson(), out_buf, buf_cap);
}

int ec_chem_get_snapshot_json(EcChemSessionHandle handle, char* out_buf, size_t buf_cap) {
    if (handle == nullptr) {
        return EC_CHEM_ERR_INVALID_ARG;
    }
    return WriteJsonToBuffer(handle->manager.CurrentSnapshot().ToJson(), out_buf, buf_cap);
}

int ec_chem_get_misconception_book_json(EcChemSessionHandle handle, char* out_buf, size_t buf_cap) {
    if (handle == nullptr) {
        return EC_CHEM_ERR_INVALID_ARG;
    }
    return WriteJsonToBuffer(handle->manager.Misconceptions().BookToJson(), out_buf, buf_cap);
}

int ec_chem_try_resolve_tag(
    EcChemSessionHandle handle,
    const char* tag_code,
    int rubric_passed,
    uint64_t timestamp_ms) {
    if (handle == nullptr || tag_code == nullptr) {
        return EC_CHEM_ERR_INVALID_ARG;
    }
    if (!enjoyclass::chem::ParseChemTagCode(tag_code).has_value()) {
        return EC_CHEM_ERR_INVALID_ARG;
    }
    return handle->manager.TryResolveTag(tag_code, rubric_passed != 0, timestamp_ms) ? 1 : 0;
}

int ec_chem_check_input_safety_json(
    EcChemSessionHandle handle,
    const char* utterance,
    char* out_buf,
    size_t buf_cap) {
    if (handle == nullptr || utterance == nullptr) {
        return EC_CHEM_ERR_INVALID_ARG;
    }
    const auto safety = handle->manager.CheckInputSafety(utterance);
    std::ostringstream oss;
    oss << "{\"safe\":" << (safety.decision == enjoyclass::chem::ChemSafetyDecision::Safe ? "true" : "false")
        << ",\"decision\":" << static_cast<int>(safety.decision)
        << ",\"reason\":\"" << enjoyclass::chem::JsonEscape(safety.reason) << "\""
        << ",\"redirectReply\":\"" << enjoyclass::chem::JsonEscape(safety.redirectReply) << "\"}";
    return WriteJsonToBuffer(oss.str(), out_buf, buf_cap);
}

int ec_chem_sanitize_tutor_json(
    EcChemSessionHandle handle,
    const char* active_tag_code,
    int socratic_tier,
    const char* reply_text,
    char* out_buf,
    size_t buf_cap) {
    if (handle == nullptr || reply_text == nullptr) {
        return EC_CHEM_ERR_INVALID_ARG;
    }
    enjoyclass::chem::ChemTutorTurnOutput out;
    out.replyText = reply_text;
    const auto rep = handle->manager.SanitizeTutorOutput(
        active_tag_code != nullptr ? std::string_view(active_tag_code) : std::string_view{},
        static_cast<std::uint8_t>(socratic_tier < 1 ? 1 : (socratic_tier > 3 ? 3 : socratic_tier)),
        out);
    std::ostringstream oss;
    oss << "{\"replyText\":\"" << enjoyclass::chem::JsonEscape(out.replyText) << "\""
        << ",\"blockedDirectAnswer\":" << (rep.blockedDirectAnswer ? "true" : "false")
        << ",\"numericalHallucination\":" << (rep.numericalHallucination ? "true" : "false")
        << ",\"blockedTerminologyOrEquationError\":" << (rep.blockedTerminologyOrEquationError ? "true" : "false")
        << ",\"blockedPrematureEquation\":" << (rep.blockedPrematureEquation ? "true" : "false")
        << ",\"reason\":\"" << enjoyclass::chem::JsonEscape(rep.reason) << "\"}";
    return WriteJsonToBuffer(oss.str(), out_buf, buf_cap);
}

} // extern "C"
