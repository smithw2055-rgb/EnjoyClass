#include "enjoyclass/chem/ChemistrySnapshot.hpp"

#include <cmath>
#include <cstdio>
#include <sstream>

namespace enjoyclass::chem {

namespace {

std::string FormatNum(double v) {
    if (!std::isfinite(v)) {
        return "0";
    }
    if (std::fabs(v) < 1e-9) {
        v = 0.0;
    }
    char buf[64];
    std::snprintf(buf, sizeof(buf), "%.4f", v);
    std::string s(buf);
    while (!s.empty() && s.back() == '0') {
        s.pop_back();
    }
    if (!s.empty() && s.back() == '.') {
        s.pop_back();
    }
    return s.empty() ? "0" : s;
}

} // namespace

std::string JsonEscape(std::string_view text) {
    std::string out;
    out.reserve(text.size() + 8u);
    for (const char c : text) {
        switch (c) {
            case '\"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (static_cast<unsigned char>(c) < 0x20u) {
                    char buf[8];
                    std::snprintf(buf, sizeof(buf), "\\u%04x", static_cast<unsigned char>(c));
                    out += buf;
                } else {
                    out.push_back(c);
                }
                break;
        }
    }
    return out;
}

std::string ChemistrySnapshot::ToJson() const {
    std::ostringstream oss;
    oss << "{"
        << "\"schemaVersion\":\"" << JsonEscape(schemaVersion) << "\""
        << ",\"chapterId\":\"" << JsonEscape(chapterId) << "\""
        << ",\"labId\":\"" << JsonEscape(labId) << "\""
        << ",\"timestampMs\":" << timestampMs
        << ",\"macro\":{"
        << "\"pressureKpa\":" << FormatNum(macro.pressureKpa)
        << ",\"temperatureC\":" << FormatNum(macro.temperatureC)
        << ",\"o2Pct\":" << FormatNum(macro.o2Pct)
        << ",\"co2Pct\":" << FormatNum(macro.co2Pct)
        << ",\"balanceMassG\":" << FormatNum(macro.balanceMassG)
        << ",\"expectedMassG\":" << FormatNum(macro.expectedMassG)
        << ",\"liquidVolumeMl\":" << FormatNum(macro.liquidVolumeMl)
        << ",\"apparentVolumeMl\":" << FormatNum(macro.apparentVolumeMl)
        << ",\"waterRiseRatio\":" << FormatNum(macro.waterRiseRatio)
        << ",\"gasCollectedMl\":" << FormatNum(macro.gasCollectedMl)
        << ",\"ph\":" << FormatNum(macro.ph)
        << ",\"buoyancyCorrectionG\":" << FormatNum(macro.buoyancyCorrectionG)
        << ",\"vesselMode\":\"" << JsonEscape(macro.vesselMode) << "\""
        << ",\"reagentDesc\":\"" << JsonEscape(macro.reagentDesc) << "\""
        << ",\"phenomenaText\":\"" << JsonEscape(macro.phenomenaText) << "\""
        << ",\"faultState\":\"" << JsonEscape(macro.faultState) << "\""
        << ",\"isChemicalChange\":" << (macro.isChemicalChange ? "true" : "false")
        << ",\"hardGatePredictionLocked\":" << (macro.hardGatePredictionLocked ? "true" : "false")
        << ",\"hardGateEvidenceMet\":" << (macro.hardGateEvidenceMet ? "true" : "false");
    if (!macro.extraMetrics.empty()) {
        oss << ",\"extraMetrics\":{";
        for (std::size_t i = 0; i < macro.extraMetrics.size(); ++i) {
            if (i > 0u) oss << ',';
            oss << "\"" << JsonEscape(macro.extraMetrics[i].first) << "\":" << FormatNum(macro.extraMetrics[i].second);
        }
        oss << "}";
    }
    oss << "}";

    oss << ",\"micro\":{"
        << "\"microLensUnlocked\":" << (micro.microLensUnlocked ? "true" : "false")
        << ",\"microLensActive\":" << (micro.microLensActive ? "true" : "false")
        << ",\"microMode\":\"" << JsonEscape(micro.microMode) << "\""
        << ",\"protons\":" << micro.protons
        << ",\"neutrons\":" << micro.neutrons
        << ",\"electrons\":" << micro.electrons
        << ",\"moleculeSpacingLevel\":" << micro.moleculeSpacingLevel
        << ",\"moleculesSplit\":" << (micro.moleculesSplit ? "true" : "false")
        << ",\"atomsConserved\":" << (micro.atomsConserved ? "true" : "false")
        << ",\"atomLedger\":[";
    for (std::size_t i = 0; i < micro.atomLedger.size(); ++i) {
        if (i > 0u) oss << ',';
        oss << "{\"symbol\":\"" << JsonEscape(micro.atomLedger[i].symbol) << "\""
            << ",\"before\":" << micro.atomLedger[i].beforeCount
            << ",\"after\":" << micro.atomLedger[i].afterCount << "}";
    }
    oss << "]}";

    oss << ",\"symbolic\":{"
        << "\"unlockStage\":" << static_cast<int>(symbolic.unlockStage)
        << ",\"wordExpression\":\"" << JsonEscape(symbolic.wordExpression) << "\""
        << ",\"chemicalFormula\":\"" << JsonEscape(symbolic.unlockStage >= 2u ? symbolic.chemicalFormula : "") << "\""
        << ",\"balancedEquation\":\"" << JsonEscape(symbolic.unlockStage >= 3u ? symbolic.balancedEquation : "") << "\""
        << ",\"userEquationBalanced\":" << (symbolic.userEquationBalanced ? "true" : "false")
        << ",\"arrowsValid\":" << (symbolic.arrowsValid ? "true" : "false")
        << ",\"conditionValid\":" << (symbolic.conditionValid ? "true" : "false")
        << ",\"diagnostic\":\"" << JsonEscape(symbolic.symbolicDiagnostic) << "\""
        << "}";

    oss << ",\"sensorTrace\":[";
    for (std::size_t i = 0; i < sensorTrace.size(); ++i) {
        if (i > 0u) oss << ',';
        oss << "{\"t\":" << FormatNum(sensorTrace[i].tSec)
            << ",\"v\":" << FormatNum(sensorTrace[i].value);
        if (!sensorTrace[i].marker.empty()) {
            oss << ",\"m\":\"" << JsonEscape(sensorTrace[i].marker) << "\"";
        }
        oss << "}";
    }
    oss << "]";

    oss << ",\"visualChecks\":[";
    for (std::size_t i = 0; i < visualChecks.size(); ++i) {
        if (i > 0u) oss << ',';
        oss << "{\"checkId\":\"" << JsonEscape(visualChecks[i].checkId) << "\""
            << ",\"achieved\":" << (visualChecks[i].achieved ? "true" : "false") << "}";
    }
    oss << "]";

    oss << ",\"activeMisconceptions\":[";
    for (std::size_t i = 0; i < activeMisconceptions.size(); ++i) {
        if (i > 0u) oss << ',';
        const auto& rec = activeMisconceptions[i];
        oss << "{\"tagId\":\"" << ChemTagCode(rec.tag) << "\""
            << ",\"status\":\"" << StatusCode(rec.status) << "\""
            << ",\"tier\":" << static_cast<int>(rec.socraticTier) << "}";
    }
    oss << "]}";
    return oss.str();
}

std::string ChemistrySnapshot::ToCompactJson() const {
    std::ostringstream oss;
    oss << "{\"lab\":\"" << JsonEscape(labId) << "\""
        << ",\"stage\":" << static_cast<int>(symbolic.unlockStage)
        << ",\"p\":" << FormatNum(macro.pressureKpa)
        << ",\"T\":" << FormatNum(macro.temperatureC)
        << ",\"m\":" << FormatNum(macro.balanceMassG)
        << ",\"fault\":\"" << JsonEscape(macro.faultState) << "\""
        << "}";
    return oss.str();
}

} // namespace enjoyclass::chem
