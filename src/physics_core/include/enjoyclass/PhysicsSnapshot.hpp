#pragma once

#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <string>
#include <string_view>
#include <utility>
#include <variant>
#include <vector>

namespace enjoyclass {

// Reserved AeroGUI2 UiDataBus slot IDs for EnjoyClass M0-M5 physics labs.
// Keeps all cross-domain telemetry under UiDataBus::kMaxSlotBytes (512 bytes) per slot.
namespace UiSlots {
inline constexpr std::uint32_t kActiveChapterId = 1001u;     // Int32 (1..5 for G8 Fall)
inline constexpr std::uint32_t kActiveExperimentId = 1002u;  // Int32 (1..4 per chapter)
inline constexpr std::uint32_t kInquiryStage = 1003u;        // Int32 (0=Conflict,1=HandsOn,2=Model,3=Transfer)
inline constexpr std::uint32_t kSimTimeSec = 1004u;          // Float32
inline constexpr std::uint32_t kSimPaused = 1005u;           // Bool
inline constexpr std::uint32_t kActiveMisconception = 1010u; // Utf8String (e.g. "M_MOTION_AVG_SPEED")
inline constexpr std::uint32_t kSocraticTier = 1011u;        // Int32 (1..3)
inline constexpr std::uint32_t kSnapshotJsonChunk = 1020u;   // Utf8String (compact JSON <= 512B)
inline constexpr std::uint32_t kAiTutorStatus = 1030u;       // Int32 (0=Idle,1=Streaming,2=Fallback,3=Error)
inline constexpr std::uint32_t kAiTutorLatestText = 1031u;   // Utf8String
} // namespace UiSlots

enum class InquiryStage : std::uint8_t {
    CognitiveConflict = 0, // Stage 1: Blind prediction lock-in
    HandsOnInquiry = 1,    // Stage 2: Parameter manipulation & dual-track lab
    MicroModelView = 2,    // Stage 3: Perspective view & synchronized graph
    SocraticTransfer = 3,  // Stage 4: Targeted AI questioning & fault transfer
};

// Five-state misconception lifecycle shared between MisconceptionEngine and PhysicsSnapshot v2.0.
enum class MisconceptionStatus : std::uint8_t {
    Unseen = 0,
    Active = 1,
    Verifying = 2, // Required visual observation achieved; awaiting rubric or transfer pass
    Resolved = 3,
    Relapsed = 4,  // Re-triggered after prior resolution (highest intervention priority)
};

enum class TriggerSource : std::uint8_t {
    BlindPrediction = 0,
    SimulationActionLog = 1,
    DialogueClassifier = 2,
};

[[nodiscard]] inline constexpr std::string_view StatusCode(MisconceptionStatus status) noexcept {
    switch (status) {
        case MisconceptionStatus::Unseen: return "UNSEEN";
        case MisconceptionStatus::Active: return "ACTIVE";
        case MisconceptionStatus::Verifying: return "VERIFYING";
        case MisconceptionStatus::Resolved: return "RESOLVED";
        case MisconceptionStatus::Relapsed: return "RELAPSED";
    }
    return "UNSEEN";
}

[[nodiscard]] inline constexpr std::string_view TriggerSourceCode(TriggerSource source) noexcept {
    switch (source) {
        case TriggerSource::BlindPrediction: return "prediction_lock";
        case TriggerSource::SimulationActionLog: return "action_log";
        case TriggerSource::DialogueClassifier: return "dialogue_nlp";
    }
    return "prediction_lock";
}

struct ActionEvent {
    std::uint64_t timestampMs = 0u;
    std::string controlId;   // e.g. "screen_x_cm", "black_paper_mask", "slider_v2"
    std::string eventType;   // "drag_end" | "drag" | "toggle" | "lock_prediction" | "record_point"
    double numericValue = 0.0;
    std::string stringValue;
};

struct VisualObservationFlag {
    std::string checkId;     // e.g. "half_block_with_ray_overlay", "stop_segment_st_vt_aligned"
    bool achieved = false;
    std::uint64_t achievedAtMs = 0u;
};

struct SnapshotMisconceptionEntry {
    std::string tagId;
    MisconceptionStatus status = MisconceptionStatus::Unseen;
    TriggerSource triggerSource = TriggerSource::BlindPrediction;
    std::uint8_t socraticTier = 1u;
    std::uint8_t stuckTurns = 0u;
    std::uint32_t relapseCount = 0u;
};

// Strongly-typed per-domain deterministic physics payloads (zero-RTTI std::variant).
struct KinematicsState {
    std::string mode = "stationary"; // "stationary" | "uniform_linear" | "uniform_accel" | "free_drag"
    double tSec = 0.0;
    double sM = 0.0;
    double vMs = 0.0;
    double accelMs2 = 0.0;
    double stSlope = 0.0;
    bool stHorizontal = true;
    bool vtHorizontal = true;
    std::string segmentLabel;
    bool cursorLocked = false;
};

struct AcousticsState {
    double channelAFreqHz = 220.0;
    double channelAAmpNorm = 0.88;
    double channelBFreqHz = 660.0;
    double channelBAmpNorm = 0.25;
    std::string waveformType = "sine";
    bool timebaseFrozen = false;
    bool micLive = false;
    std::string medium = "air";
    double temperatureC = 15.0;
    double soundSpeedMs = 340.0;
    double forkStoppedMs = 0.0;
    double wallDistM = 34.0;
    double echoArrivedMs = 200.0;
    double bellJarPressurePa = 101325.0;
    double audibleDb = 75.0;
};

struct OpticsState {
    double fCm = 10.0;
    double uCm = 25.0;
    double vCm = 16.67;
    double screenXCm = 16.67;
    double blurRadius = 0.0;
    double magnification = -0.67;
    bool isAtFocus = false;
    bool isReal = true;
    std::string imageType = "real_inverted_diminished";
    double imageBrightnessRatio = 1.0;
    double imageCompleteness = 1.0;
    std::string blockMask = "none";
    bool rayOverlayOn = false;
    bool eyeViewOn = false;
    std::uint32_t raysTotal = 20u;
    std::uint32_t raysReachingImage = 20u;
};

// Chapter 2 Light Phenomena deterministic payload (aligned with docs/CH02_OPTICS_PHENOMENA_DESIGN.md).
struct OpticsPhenomenaState {
    std::string subMode = "plane_mirror"; // "plane_mirror" | "reflection_protractor" | "pinhole_shadow" | "dispersion_color"
    // Exp 1: Dual-perspective plane mirror
    double objectHeightCm = 160.0;
    double imageHeightCm = 160.0;
    double uCm = 80.0;
    double vCm = 80.0;
    double mirrorTiltDeg = 90.0;
    double visualAngleDeg = 53.1;
    bool screenHasImage = false;
    // Exp 2: Reflection protractor & normal reference
    double surfaceAngleDeg = 30.0;
    double incidentAngleDeg = 60.0;
    double reflectedAngleDeg = 60.0;
    double mirrorRotationDeg = 0.0;
    double reflectedDeflectionDeg = 0.0;
    bool screenFolded = false;
    std::string surfaceType = "mirror"; // "mirror" | "diffuse_paper"
    // Exp 3: Pinhole aperture sweep & shadow contrast
    double apertureMm = 2.0;
    std::string apertureShape = "triangle"; // "circle" | "triangle" | "square"
    bool imageInverted = true;
    double imageMagnification = 1.5;
    std::string pinholeRegime = "sharp_pinhole_image";
    bool shadowCompareOn = false;
    // Exp 4: Prism dispersion & object color filter
    bool prismActive = true;
    bool secondPrismRecombine = false;
    double redDeviationDeg = 37.2;
    double violetDeviationDeg = 41.8;
    std::uint8_t illuminationR = 255u;
    std::uint8_t illuminationG = 255u;
    std::uint8_t illuminationB = 255u;
    std::string objectBaseColor = "red";
    std::string perceivedColor = "red";
};

// Chapter 4 Thermal Phase Change deterministic payload.
struct ThermalState {
    std::string subMode = "crystal_melt"; // "crystal_melt" | "double_cup" | "white_gas"
    std::string substance = "ice";        // "ice" | "hypo" | "paraffin" | "water"
    bool isCrystalline = true;
    double tempC = 0.0;
    double meltingPointC = 0.0;
    double boilingPointC = 100.0;
    std::string phase = "solid";          // "solid" | "solid_liquid" | "liquid" | "boiling" | "vapor" | "condensed_droplets"
    double heatInputW = 50.0;
    bool heaterOn = true;
    bool kineticBarLocked = false;
    double latticePotentialRatio = 0.0;   // [0, 1] fraction of crystal lattice broken
    double elapsedSec = 0.0;
    // Exp 2: Double-cup heat transfer & pressure-boiling curve
    double outerTempC = 100.0;
    double innerTempC = 100.0;
    double deltaTC = 0.0;
    double heatFluxW = 0.0;
    double pressureKpa = 101.325;
    bool innerBoiling = false;
    // Exp 3: White gas microscopic magnifier
    std::string whiteGasScene = "kettle"; // "kettle" | "popsicle"
    double roomTempC = 22.0;
    std::string magnifierZone = "zone_a_gap"; // "zone_a_gap" | "zone_b_cloud"
    std::string particleState = "invisible_vapor_molecules";
    std::string flowDirection = "upward"; // "upward" | "downward"
};

// Chapter 6 Physical Properties of Matter deterministic payload (G8 Spring).
struct DensityState {
    std::string subMode = "balance_measure"; // "balance_measure" | "density_cut" | "density_error" | "attributes"
    std::string material = "copper";         // "copper" | "iron" | "stone" | "wood" | "ice"
    std::string stateForm = "solid";         // "solid" | "liquid" | "clay_ball" | "clay_boat"
    std::string planet = "earth";            // "earth" | "moon"
    double gravityNPerKg = 10.0;
    double massG = 178.0;
    double volCm3 = 20.0;
    double densityGCm3 = 8.9;
    double weightN = 1.78;
    double beamAngleDeg = 0.0;
    double riderG = 0.0;
    int cutDenominator = 1; // 1 | 2 | 4 | 8
    std::string measureOrder = "standard"; // "standard" | "dip_first"
    double waterFilmG = 0.0;
    double bubbleVolCm3 = 0.0;
    double measuredMassG = 178.0;
    double measuredVolCm3 = 20.0;
    double measuredDensityGCm3 = 8.9;
    double errorPercent = 0.0;
    std::string attributeKey = "conductivity";
    std::string attributeSummary;
};

// Chapters 7-8 Force & Dynamics deterministic payload (G8 Spring).
struct MechanicsState {
    std::string subMode = "gravity_slope"; // "elastic_spring" | "gravity_slope" | "friction_bench" | "interaction_pair" | "balance_pair" | "galileo_track" | "inertia_brake"
    double gravityNPerKg = 10.0;
    double massKg = 2.0;
    double weightN = 20.0;
    // Spring (7.1)
    double springK = 100.0; // N/m
    double springExtensionCm = 0.0;
    bool elasticLimitExceeded = false;
    // Gravity & slope (7.2)
    double slopeDeg = 30.0;
    double plumbAngleDeg = 0.0;
    double normalN = 17.32;
    // Friction (7.3)
    double mu = 0.25;
    double pullN = 0.0;
    double maxStaticFrictionN = 5.0;
    double frictionN = 0.0;
    double pullSpeedMs = 0.0;
    bool sliding = false;
    bool walkPushMode = false;
    std::string frictionDirection = "none"; // "none" | "backward" | "forward"
    // Balance vs interaction (7.4 / 8.1)
    bool tablePresent = true;
    bool supportForceActive = true;
    bool reactionForceActive = true;
    bool sameBodyHighlight = true;
    // Galileo track & inertia brake (8.2 / 8.3)
    double v0Ms = 4.0;
    double vMs = 4.0;
    double accelMs2 = 0.0;
    double brakeForceN = 10.0;
    double accelMag = 5.0;
    double stopDistM = 0.0;
    bool infiniteGlide = false;
    double refMassKg = 1.0;
    double refV0Ms = 4.0;
    double refAccelMag = 10.0;
};

// Chapter 9 Pressure & Buoyancy deterministic payload (G8 Spring).
struct FluidBuoyancyState {
    std::string subMode = "liquid_vessels"; // "solid_pressure" | "liquid_vessels" | "atmos_pressure" | "buoyancy_depth" | "float_boat"
    double gravityNPerKg = 10.0;
    // Solid pressure (9.1)
    std::string placementMode = "horizontal"; // "horizontal" | "inclined" | "pressed_down" | "wall_press"
    double massKg = 2.0;
    double weightN = 20.0;
    double slopeDeg = 0.0;
    double handForceN = 0.0;
    double pressN = 20.0;
    double contactAreaM2 = 0.01;
    double solidPressurePa = 2000.0;
    double spongeDepthMm = 2.0;
    // Liquid pressure (9.2)
    std::string vesselShape = "cylinder"; // "wide_top" | "cylinder" | "narrow_tube"
    double liquidDensityKgM3 = 1000.0;
    double depthCm = 20.0;
    double pressurePa = 2000.0;
    double utubeDeltaHCm = 20.0;
    // Atmospheric pressure (9.3)
    double pOutKpa = 101.325;
    double pInKpa = 101.325;
    double deltaPKpa = 0.0;
    double torricelliMmHg = 759.9;
    bool cupSealed = false;
    // Buoyancy depth & Archimedes (9.4)
    double blockHeightCm = 10.0;
    double blockAreaCm2 = 100.0;
    double blockVolumeL = 1.0;
    double winchDepthCm = 0.0;
    double vDispL = 0.0;
    double fBuoyN = 0.0;
    double gDispN = 0.0;
    double springScaleN = 20.0;
    bool submerged = false;
    // Float/sink & stone-in-boat (9.5)
    bool stoneDropped = false;
    double stoneMassKg = 2.0;
    double stoneDensityKgM3 = 2500.0;
    double boatVDispL = 2.0;
    double stoneVDispL = 0.8;
    double poolAreaM2 = 0.20;
    double waterLevelDeltaMm = 0.0;
    double ironVDispL = 1.2;
    double corkVDispL = 0.01;
};

// Chapter 10 Particles to the Universe deterministic payload (G8 Spring).
struct MicroCosmicState {
    std::string subMode = "molecule_zoom"; // "molecule_zoom" | "electrostatic" | "atom_structure" | "solar_system" | "universe_scale"
    double logScale = -5.0; // [-10, 26]
    std::string scaleLabel = "dust_particle";
    bool airflowOn = true;
    bool dustSettling = false;
    bool brownianVisible = false;
    // Electrostatics (10.2)
    std::string rubPair = "glass_silk"; // "glass_silk" | "rubber_fur"
    int rubCount = 0;
    int totalProtons = 10000;
    int totalElectrons = 10000;
    int transferredElectrons = 0;
    int rodNetCharge = 0;
    int clothNetCharge = 0;
    double rodDistCm = 10.0;
    std::string paperNearCharge = "neutral"; // "neutral" | "negative" | "positive"
    bool paperAttracted = false;
};

using DomainStateVariant = std::variant<
    std::monostate,
    KinematicsState,
    AcousticsState,
    OpticsState,
    OpticsPhenomenaState,
    ThermalState,
    DensityState,
    MechanicsState,
    FluidBuoyancyState,
    MicroCosmicState>;

// Cross-chapter PhysicsSnapshot v2.0 envelope (Single Source of Truth for UI, storage, and AI Tutor).
struct PhysicsSnapshot {
    static constexpr std::size_t kMaxRecentActions = 10u;
    static constexpr std::string_view kSchemaVersion = "2.0.0";

    std::string schemaVersion = std::string(kSchemaVersion);
    std::string sessionId;
    std::string chapterId; // e.g. "g8a_ch05"
    std::string labId;     // e.g. "ch05_dual_graph"
    std::uint64_t tickMs = 0u;

    InquiryStage stage = InquiryStage::CognitiveConflict;
    std::string lockedPredictionId; // Immutable once locked via LockPrediction() until ResetSession()
    std::vector<VisualObservationFlag> visualChecks;
    std::vector<ActionEvent> recentActions;
    std::vector<SnapshotMisconceptionEntry> misconceptions;
    DomainStateVariant domainState = std::monostate{};

    // Locks blind prediction once; returns false without modifying if empty or already locked.
    bool LockPrediction(std::string_view predictionId);

    [[nodiscard]] bool IsPredictionLocked() const noexcept {
        return !lockedPredictionId.empty();
    }

    // Appends an action event while keeping recentActions bounded to kMaxRecentActions (FIFO).
    void PushAction(ActionEvent event);

    // Inserts or updates a visual observation gate record.
    void SetVisualCheck(std::string_view checkId, bool achieved, std::uint64_t achievedAtMs = 0u);

    [[nodiscard]] bool IsVisualCheckAchieved(std::string_view checkId) const noexcept;

    // Resets mutable session state for a new lab run (clears lockedPredictionId and history).
    void ResetSession();

    // Deterministic RFC 8259 JSON serialization of the complete v2.0 envelope + domain_state.
    [[nodiscard]] std::string ToJson() const;
};

struct MetricField {
    std::string key;
    std::string jsonValue; // Pre-formatted JSON literal (number, bool, or quoted string)
};

// Compact (<= 512B) deterministic JSON snapshot builder preserved for AeroGUI2 UiDataBus slots.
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
        const double safe = std::isfinite(value) ? value : 0.0;
        std::snprintf(buf, sizeof(buf), "%.*f", precision, safe);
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

    static std::string EscapeJsonString(std::string_view value) {
        std::string escaped;
        escaped.reserve(value.size() + 2u);
        for (unsigned char uc : value) {
            const char c = static_cast<char>(uc);
            switch (c) {
                case '"': escaped += "\\\""; break;
                case '\\': escaped += "\\\\"; break;
                case '\n': escaped += "\\n"; break;
                case '\r': escaped += "\\r"; break;
                case '\t': escaped += "\\t"; break;
                default:
                    if (uc < 0x20u) {
                        char hex[8];
                        std::snprintf(hex, sizeof(hex), "\\u%04x", static_cast<unsigned int>(uc));
                        escaped += hex;
                    } else {
                        escaped.push_back(c);
                    }
                    break;
            }
        }
        return escaped;
    }

    PhysicsSnapshotBuilder& AddString(std::string_view key, std::string_view value) {
        fields_.push_back(MetricField{std::string(key), "\"" + EscapeJsonString(value) + "\""});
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
            out += EscapeJsonString(activeTag_);
            out += "\"";
        }
        out += ",\"metrics\":{";
        for (std::size_t i = 0u; i < fields_.size(); ++i) {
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
