#pragma once

#include <cstdint>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "enjoyclass/chem/ChemMisconceptionEngine.hpp"

namespace enjoyclass::chem {

struct ChemActionEvent {
    std::uint64_t timestampMs = 0u;
    std::string controlId;
    std::string eventType; // "set" | "toggle" | "click" | "lock_prediction" | "record_point"
    double numericValue = 0.0;
    std::string stringValue;
};

struct ChemVisualFlag {
    std::string checkId;
    bool achieved = false;
    std::uint64_t achievedAtMs = 0u;
};

struct ChemSensorPoint {
    double tSec = 0.0;
    double value = 0.0;
    std::string marker; // optional event marker e.g. "ignite", "cool_done", "open_clamp"
};

struct ChemAtomCount {
    std::string symbol;
    int beforeCount = 0;
    int afterCount = 0;
};

struct ChemMacroState {
    double pressureKpa = 101.3;
    double temperatureC = 25.0;
    double o2Pct = 21.0;
    double co2Pct = 0.04;
    double balanceMassG = 0.0;
    double expectedMassG = 0.0;
    double liquidVolumeMl = 0.0;
    double apparentVolumeMl = 0.0;
    double waterRiseRatio = 0.0;
    double gasCollectedMl = 0.0;
    double ph = 7.0;
    double buoyancyCorrectionG = 0.0;
    std::string vesselMode = "standard";
    std::string reagentDesc;
    std::string phenomenaText;
    std::string faultState = "none"; // "none"|"leak"|"suckback"|"unsealedFunnel"|"passivated"|"overheated"|"no_cotton"|"splint_inside"|"uncooled"|"gas_product"|"open_gas_escape"|"balloon_buoyancy"|"unsafe_op"
    bool isChemicalChange = false;
    bool hardGatePredictionLocked = false;
    bool hardGateEvidenceMet = false;
    std::vector<std::pair<std::string, double>> extraMetrics;
};

struct ChemMicroState {
    bool microLensUnlocked = false;
    bool microLensActive = false;
    std::string microMode = "locked"; // "locked"|"evaporation"|"electrolysis"|"diffusion"|"mixing"|"atom_builder"|"reaction_rearrange"
    int protons = 0;
    int neutrons = 0;
    int electrons = 0;
    int moleculeSpacingLevel = 1; // 1=solid, 2=liquid, 3=gas
    bool moleculesSplit = false;
    bool atomsConserved = true;
    std::vector<ChemAtomCount> atomLedger;
};

struct ChemSymbolicState {
    // 1 = Ch1-2 word expression only; 2 = Ch3 formulas & valence; 3 = Ch4-5 balanced equations & conservation.
    std::uint8_t unlockStage = 1u;
    std::string wordExpression;
    std::string chemicalFormula;
    std::string balancedEquation;
    bool userEquationBalanced = false;
    bool arrowsValid = true;
    bool conditionValid = true;
    std::string symbolicDiagnostic;
};

struct ChemistrySnapshot {
    std::string schemaVersion = "chem-1.0";
    std::string chapterId;
    std::string labId;
    std::uint64_t timestampMs = 0u;
    ChemMacroState macro{};
    ChemMicroState micro{};
    ChemSymbolicState symbolic{};
    std::vector<ChemSensorPoint> sensorTrace;
    std::vector<ChemVisualFlag> visualChecks;
    std::vector<ChemMisconceptionRecord> activeMisconceptions;

    [[nodiscard]] std::string ToJson() const;
    [[nodiscard]] std::string ToCompactJson() const;
};

[[nodiscard]] std::string JsonEscape(std::string_view text);

} // namespace enjoyclass::chem
