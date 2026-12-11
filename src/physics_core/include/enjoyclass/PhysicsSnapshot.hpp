#pragma once

#include <cstdint>
#include <cstdio>
#include <string>
#include <string_view>
#include <vector>

namespace enjoyclass {

// Reserved AeroGUI2 UiDataBus slot IDs for EnjoyClass M0-M5 physics labs.
// Keeps all cross-domain telemetry under UiDataBus::kMaxSlotBytes (512 bytes) per slot.
namespace UiSlots {
inline constexpr std::uint32_t kActiveChapterId = 1001u;       // Int32 (1..5 for G8 Fall)
inline constexpr std::uint32_t kActiveExperimentId = 1002u;    // Int32 (1..4 per chapter)
inline constexpr std::uint32_t kInquiryStage = 1003u;          // Int32 (0=Conflict,1=HandsOn,2=Model,3=Transfer)
inline constexpr std::uint32_t kSimTimeSec = 1004u;            // Float32
inline constexpr std::uint32_t kSimPaused = 1005u;             // Bool
inline constexpr std::uint32_t kActiveMisconception = 1010u;   // Utf8String (e.g. "M_MOTION_AVG_SPEED")
inline constexpr std::uint32_t kSocraticTier = 1011u;          // Int32 (1..3)
inline constexpr std::uint32_t kSnapshotJsonChunk = 1020u;     // Utf8String (compact JSON <= 512B)
inline constexpr std::uint32_t kAiTutorStatus = 1030u;         // Int32 (0=Idle,1=Streaming,2=Fallback,3=Error)
inline constexpr std::uint32_t kAiTutorLatestText = 1031u;     // Utf8String
} // namespace UiSlots

enum class InquiryStage : std::uint8_t {
    CognitiveConflict = 0, // Stage 1: Blind prediction lock-in
    HandsOnInquiry = 1,    // Stage 2: Parameter manipulation & dual-track lab
    MicroModelView = 2,    // Stage 3: Perspective view & synchronized graph
    SocraticTransfer = 3,  // Stage 4: Targeted AI questioning & fault transfer
};

struct MetricField {
    std::string key;
    std::string jsonValue; // Pre-formatted JSON literal (number, bool, or quoted string)
};

// Zero-RTTI, zero-dependency deterministic JSON snapshot builder.
// Every physical quantity sent to the AI tutor MUST originate from this snapshot.
class PhysicsSnapshotBuilder final {
public:
    PhysicsSnapshotBuilder& SetContext(
        std::uint8_t chapter,
        std::uint8_t experiment,
        InquiryStage stage,
        std::string_view activeTag = {}) {
        chapter_ = chapter;
        experiment_ = experiment;
        stage_ = stage;
        activeTag_ = std::string(activeTag);
        return *this;
    }

    PhysicsSnapshotBuilder& AddNumber(std::string_view key, double value, int precision = 3) {
        char buf[64];
        std::snprintf(buf, sizeof(buf), "%.*f", precision, value);
        fields_.push_back(MetricField{std::string(key), std::string(buf)});
        return *this;
    }

    PhysicsSnapshotBuilder& AddInt(std::string_view key, std::int64_t value) {
        fields_.push_back(MetricField{std::string(key), std::to_string(value)});
        return *this;
    }

    PhysicsSnapshotBuilder& AddBool(std::string_view key, bool value) {
        fields_.push_back(MetricField{std::string(key), value ? "true" : "false"});
        return *this;
    }

    PhysicsSnapshotBuilder& AddString(std::string_view key, std::string_view value) {
        std::string escaped;
        escaped.reserve(value.size() + 2u);
        escaped.push_back('"');
        for (char c : value) {
            switch (c) {
                case '"': escaped += "\\\""; break;
                case '\\': escaped += "\\\\"; break;
                case '\n': escaped += "\\n"; break;
                case '\r': escaped += "\\r"; break;
                case '\t': escaped += "\\t"; break;
                default: escaped.push_back(c); break;
            }
        }
        escaped.push_back('"');
        fields_.push_back(MetricField{std::string(key), std::move(escaped)});
        return *this;
    }

    [[nodiscard]] std::string BuildJson() const {
        std::string out;
        out.reserve(256u);
        out += "{\"chapter\":";
        out += std::to_string(chapter_);
        out += ",\"experiment\":";
        out += std::to_string(experiment_);
        out += ",\"stage\":";
        out += std::to_string(static_cast<int>(stage_));
        if (!activeTag_.empty()) {
            out += ",\"tag\":\"";
            out += activeTag_;
            out += "\"";
        }
        out += ",\"metrics\":{";
        for (std::size_t i = 0; i < fields_.size(); ++i) {
            if (i > 0u) {
                out.push_back(',');
            }
            out.push_back('"');
            out += fields_[i].key;
            out += "\":";
            out += fields_[i].jsonValue;
        }
        out += "}}";
        return out;
    }

private:
    std::uint8_t chapter_ = 0u;
    std::uint8_t experiment_ = 0u;
    InquiryStage stage_ = InquiryStage::CognitiveConflict;
    std::string activeTag_;
    std::vector<MetricField> fields_;
};

} // namespace enjoyclass
