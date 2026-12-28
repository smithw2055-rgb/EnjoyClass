#include "enjoyclass/math/MathSnapshot.hpp"

#include <cstdio>
#include <sstream>

namespace enjoyclass::math {

std::string JsonEscape(std::string_view text) {
    std::string out;
    out.reserve(text.size() + 8u);
    for (const unsigned char ch : text) {
        switch (ch) {
            case '\"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\b': out += "\\b"; break;
            case '\f': out += "\\f"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (ch < 0x20u) {
                    char buf[8];
                    std::snprintf(buf, sizeof(buf), "\\u%04x", static_cast<unsigned int>(ch));
                    out += buf;
                } else {
                    out.push_back(static_cast<char>(ch));
                }
                break;
        }
    }
    return out;
}

namespace {

std::string FormatDouble(double v) {
    char buf[64];
    std::snprintf(buf, sizeof(buf), "%.4f", v);
    std::string s(buf);
    while (s.size() > 1u && s.back() == '0') {
        s.pop_back();
    }
    if (!s.empty() && s.back() == '.') {
        s.pop_back();
    }
    if (s == "-0") {
        s = "0";
    }
    return s;
}

void WriteStringArray(std::ostringstream& os, const std::vector<std::string>& items) {
    os << "[";
    for (std::size_t i = 0; i < items.size(); ++i) {
        if (i > 0) {
            os << ",";
        }
        os << "\"" << JsonEscape(items[i]) << "\"";
    }
    os << "]";
}

} // namespace

std::string MathSnapshot::ToJson() const {
    std::ostringstream os;
    os << "{"
       << "\"schemaVersion\":\"" << JsonEscape(schemaVersion) << "\","
       << "\"timestampMs\":" << timestampMs << ","
       << "\"sessionMeta\":{"
       << "\"coachId\":\"" << JsonEscape(sessionMeta.coachId) << "\","
       << "\"conceptId\":\"" << JsonEscape(sessionMeta.conceptId) << "\","
       << "\"chapter\":" << static_cast<int>(sessionMeta.chapter) << ","
       << "\"unlockStage\":" << static_cast<int>(sessionMeta.unlockStage) << ","
       << "\"isHardGate\":" << (sessionMeta.isHardGate ? "true" : "false") << ","
       << "\"hardGateCleared\":" << (sessionMeta.hardGateCleared ? "true" : "false") << ","
       << "\"hardGatePhase\":" << static_cast<int>(sessionMeta.hardGatePhase)
       << "},"
       << "\"stepProgress\":{"
       << "\"currentStage\":" << static_cast<int>(stepProgress.currentStage) << ","
       << "\"decodedClues\":[";
    for (std::size_t i = 0; i < stepProgress.decodedClues.size(); ++i) {
        if (i > 0) os << ",";
        os << "{\"clueId\":\"" << JsonEscape(stepProgress.decodedClues[i].clueId)
           << "\",\"implication\":\"" << JsonEscape(stepProgress.decodedClues[i].implication) << "\"}";
    }
    os << "],"
       << "\"selectedStrategyId\":\"" << JsonEscape(stepProgress.selectedStrategyId) << "\","
       << "\"counterExampleState\":\"" << JsonEscape(stepProgress.counterExampleState) << "\","
       << "\"filledSlots\":[";
    for (std::size_t i = 0; i < stepProgress.filledSlots.size(); ++i) {
        if (i > 0) os << ",";
        os << "{\"slotId\":\"" << JsonEscape(stepProgress.filledSlots[i].first)
           << "\",\"value\":\"" << JsonEscape(stepProgress.filledSlots[i].second) << "\"}";
    }
    os << "],"
       << "\"missingCases\":" << static_cast<int>(stepProgress.missingCases) << ","
       << "\"hintTier\":" << static_cast<int>(stepProgress.hintTier) << ","
       << "\"diagnosticMessage\":\"" << JsonEscape(stepProgress.diagnosticMessage) << "\""
       << "},"
       << "\"mathTruth\":{"
       << "\"geometryTruth\":{"
       << "\"congruenceMap\":\"" << JsonEscape(mathTruth.geometry.congruenceMap) << "\","
       << "\"validAuxLineId\":\"" << JsonEscape(mathTruth.geometry.validAuxLineId) << "\","
       << "\"exactValues\":";
    WriteStringArray(os, mathTruth.geometry.exactValues);
    os << ",\"rejectedValues\":[";
    for (std::size_t i = 0; i < mathTruth.geometry.rejectedValues.size(); ++i) {
        if (i > 0) os << ",";
        os << "{\"value\":\"" << JsonEscape(mathTruth.geometry.rejectedValues[i].first)
           << "\",\"reason\":\"" << JsonEscape(mathTruth.geometry.rejectedValues[i].second) << "\"}";
    }
    os << "]},"
       << "\"algebraTruth\":{"
       << "\"hasLinearFormula\":" << (mathTruth.algebra.hasLinearFormula ? "true" : "false") << ","
       << "\"linearK\":" << FormatDouble(mathTruth.algebra.linearK) << ","
       << "\"linearB\":" << FormatDouble(mathTruth.algebra.linearB) << ","
       << "\"linearFormulaText\":\"" << JsonEscape(mathTruth.algebra.linearFormulaText) << "\","
       << "\"domainSpec\":\"" << JsonEscape(mathTruth.algebra.domainSpec) << "\","
       << "\"expectedSolutions\":";
    WriteStringArray(os, mathTruth.algebra.expectedSolutions);
    os << ",\"rejectedSolutions\":[";
    for (std::size_t i = 0; i < mathTruth.algebra.rejectedSolutions.size(); ++i) {
        if (i > 0) os << ",";
        os << "{\"value\":\"" << JsonEscape(mathTruth.algebra.rejectedSolutions[i].first)
           << "\",\"reason\":\"" << JsonEscape(mathTruth.algebra.rejectedSolutions[i].second) << "\"}";
    }
    os << "]}"
       << "},"
       << "\"diagramState\":{"
       << "\"baseFigureId\":\"" << JsonEscape(diagramState.baseFigureId) << "\","
       << "\"activeLayerFlags\":{"
       << "\"clueHighlight\":" << (diagramState.clueHighlight ? "true" : "false") << ","
       << "\"auxLineReveal\":" << (diagramState.auxLineReveal ? "true" : "false") << ","
       << "\"deadEndCounterExample\":" << (diagramState.deadEndCounterExample ? "true" : "false") << ","
       << "\"multiCasePoseA\":" << (diagramState.multiCasePoseA ? "true" : "false") << ","
       << "\"multiCasePoseB\":" << (diagramState.multiCasePoseB ? "true" : "false")
       << "},"
       << "\"poseParam\":" << FormatDouble(diagramState.poseParam) << ","
       << "\"highlightedElements\":";
    WriteStringArray(os, diagramState.highlightedElements);
    os << "},"
       << "\"visualChecks\":[";
    for (std::size_t i = 0; i < visualChecks.size(); ++i) {
        if (i > 0) os << ",";
        os << "{\"checkId\":\"" << JsonEscape(visualChecks[i].checkId)
           << "\",\"achieved\":" << (visualChecks[i].achieved ? "true" : "false")
           << ",\"achievedAtMs\":" << visualChecks[i].achievedAtMs << "}";
    }
    os << "],"
       << "\"activeMisconceptions\":[";
    for (std::size_t i = 0; i < activeMisconceptions.size(); ++i) {
        if (i > 0) os << ",";
        const auto& rec = activeMisconceptions[i];
        os << "{\"tagId\":\"" << JsonEscape(MathTagCode(rec.tag))
           << "\",\"status\":\"" << StatusCode(rec.status)
           << "\",\"visualCheckAchieved\":" << (rec.visualCheckAchieved ? "true" : "false")
           << ",\"consecutiveTransferPasses\":" << static_cast<int>(rec.consecutiveTransferPasses)
           << "}";
    }
    os << "]}";
    return os.str();
}

std::string MathSnapshot::ToCompactJson() const {
    return ToJson();
}

} // namespace enjoyclass::math
