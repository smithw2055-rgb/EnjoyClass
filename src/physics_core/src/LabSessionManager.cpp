#include "enjoyclass/LabSessionManager.hpp"

#include <cctype>
#include <cstdio>
#include <cstdlib>

namespace enjoyclass {

namespace {

void AppendJsonEscaped(std::string& out, std::string_view value) {
    out.push_back('"');
    for (char ch : value) {
        const auto uc = static_cast<unsigned char>(ch);
        switch (ch) {
            case '"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\b': out += "\\b"; break;
            case '\f': out += "\\f"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (uc < 0x20u) {
                    char buf[8];
                    std::snprintf(buf, sizeof(buf), "\\u%04x", static_cast<unsigned int>(uc));
                    out += buf;
                } else {
                    out.push_back(ch);
                }
                break;
        }
    }
    out.push_back('"');
}

void AppendUtf8Codepoint(std::string& out, std::uint32_t cp) {
    if (cp <= 0x7Fu) {
        out.push_back(static_cast<char>(cp));
    } else if (cp <= 0x7FFu) {
        out.push_back(static_cast<char>(0xC0u | (cp >> 6u)));
        out.push_back(static_cast<char>(0x80u | (cp & 0x3Fu)));
    } else if (cp <= 0xFFFFu) {
        out.push_back(static_cast<char>(0xE0u | (cp >> 12u)));
        out.push_back(static_cast<char>(0x80u | ((cp >> 6u) & 0x3Fu)));
        out.push_back(static_cast<char>(0x80u | (cp & 0x3Fu)));
    } else if (cp <= 0x10FFFFu) {
        out.push_back(static_cast<char>(0xF0u | (cp >> 18u)));
        out.push_back(static_cast<char>(0x80u | ((cp >> 12u) & 0x3Fu)));
        out.push_back(static_cast<char>(0x80u | ((cp >> 6u) & 0x3Fu)));
        out.push_back(static_cast<char>(0x80u | (cp & 0x3Fu)));
    }
}

bool ParseHex4(std::string_view json, std::size_t pos, std::uint32_t& out) noexcept {
    if (pos + 4u > json.size()) {
        return false;
    }
    std::uint32_t val = 0u;
    for (std::size_t i = 0u; i < 4u; ++i) {
        const char c = json[pos + i];
        std::uint32_t digit = 0u;
        if (c >= '0' && c <= '9') {
            digit = static_cast<std::uint32_t>(c - '0');
        } else if (c >= 'a' && c <= 'f') {
            digit = static_cast<std::uint32_t>(10 + (c - 'a'));
        } else if (c >= 'A' && c <= 'F') {
            digit = static_cast<std::uint32_t>(10 + (c - 'A'));
        } else {
            return false;
        }
        val = (val << 4u) | digit;
    }
    out = val;
    return true;
}

bool SkipWs(std::string_view json, std::size_t& pos) noexcept {
    while (pos < json.size() && std::isspace(static_cast<unsigned char>(json[pos]))) {
        ++pos;
    }
    return pos < json.size();
}

bool ParseJsonString(std::string_view json, std::size_t& pos, std::string& out) {
    if (!SkipWs(json, pos) || json[pos] != '"') {
        return false;
    }
    ++pos;
    out.clear();
    while (pos < json.size()) {
        const char ch = json[pos++];
        if (ch == '"') {
            return true;
        }
        if (ch == '\\') {
            if (pos >= json.size()) {
                return false;
            }
            const char esc = json[pos++];
            switch (esc) {
                case '"': out.push_back('"'); break;
                case '\\': out.push_back('\\'); break;
                case '/': out.push_back('/'); break;
                case 'b': out.push_back('\b'); break;
                case 'f': out.push_back('\f'); break;
                case 'n': out.push_back('\n'); break;
                case 'r': out.push_back('\r'); break;
                case 't': out.push_back('\t'); break;
                case 'u': {
                    std::uint32_t cp = 0u;
                    if (!ParseHex4(json, pos, cp)) {
                        return false;
                    }
                    pos += 4u;
                    if (cp >= 0xD800u && cp <= 0xDBFFu &&
                        pos + 6u <= json.size() && json[pos] == '\\' && json[pos + 1u] == 'u') {
                        std::uint32_t low = 0u;
                        if (ParseHex4(json, pos + 2u, low) && low >= 0xDC00u && low <= 0xDFFFu) {
                            pos += 6u;
                            cp = 0x10000u + (((cp - 0xD800u) << 10u) | (low - 0xDC00u));
                        }
                    }
                    AppendUtf8Codepoint(out, cp);
                    break;
                }
                default: out.push_back(esc); break;
            }
        } else {
            out.push_back(ch);
        }
    }
    return false;
}

std::optional<std::size_t> FindFieldValuePos(std::string_view json, std::string_view key) {
    std::size_t pos = 0u;
    if (!SkipWs(json, pos) || json[pos] != '{') {
        return std::nullopt;
    }
    ++pos;

    int depth = 1;
    bool expectKey = true;
    while (pos < json.size()) {
        if (!SkipWs(json, pos)) {
            return std::nullopt;
        }
        const char ch = json[pos];
        if (ch == '"') {
            if (depth == 1 && expectKey) {
                std::string parsedKey;
                if (!ParseJsonString(json, pos, parsedKey)) {
                    return std::nullopt;
                }
                if (!SkipWs(json, pos) || json[pos] != ':') {
                    return std::nullopt;
                }
                ++pos;
                if (!SkipWs(json, pos)) {
                    return std::nullopt;
                }
                if (parsedKey == key) {
                    return pos;
                }
                expectKey = false;
            } else {
                ++pos;
                while (pos < json.size()) {
                    if (json[pos] == '\\') {
                        pos += 2u;
                        continue;
                    }
                    if (json[pos] == '"') {
                        ++pos;
                        break;
                    }
                    ++pos;
                }
            }
            continue;
        }
        if (ch == '{' || ch == '[') {
            ++depth;
            ++pos;
            continue;
        }
        if (ch == '}' || ch == ']') {
            --depth;
            ++pos;
            if (depth <= 0) {
                return std::nullopt;
            }
            continue;
        }
        if (ch == ',' && depth == 1) {
            expectKey = true;
            ++pos;
            continue;
        }
        ++pos;
    }
    return std::nullopt;
}

bool ExtractString(std::string_view json, std::string_view key, std::string& out) {
    const auto valPos = FindFieldValuePos(json, key);
    if (!valPos.has_value()) {
        return false;
    }
    std::size_t pos = *valPos;
    return ParseJsonString(json, pos, out);
}

bool ExtractDouble(std::string_view json, std::string_view key, double& out) {
    const auto valPos = FindFieldValuePos(json, key);
    if (!valPos.has_value()) {
        return false;
    }
    std::size_t pos = *valPos;
    if (pos >= json.size() || (!std::isdigit(static_cast<unsigned char>(json[pos])) && json[pos] != '-')) {
        return false;
    }
    std::size_t end = pos;
    if (json[end] == '-') {
        ++end;
    }
    while (end < json.size() && (std::isdigit(static_cast<unsigned char>(json[end])) || json[end] == '.')) {
        ++end;
    }
    out = std::strtod(std::string(json.substr(pos, end - pos)).c_str(), nullptr);
    return true;
}

bool ExtractUInt64(std::string_view json, std::string_view key, std::uint64_t& out) {
    const auto valPos = FindFieldValuePos(json, key);
    if (!valPos.has_value()) {
        return false;
    }
    std::size_t pos = *valPos;
    if (pos >= json.size() || !std::isdigit(static_cast<unsigned char>(json[pos]))) {
        return false;
    }
    std::size_t end = pos;
    while (end < json.size() && std::isdigit(static_cast<unsigned char>(json[end]))) {
        ++end;
    }
    out = static_cast<std::uint64_t>(std::strtoull(std::string(json.substr(pos, end - pos)).c_str(), nullptr, 10));
    return true;
}

bool ExtractBool(std::string_view json, std::string_view key, bool& out) {
    const auto valPos = FindFieldValuePos(json, key);
    if (!valPos.has_value()) {
        return false;
    }
    const std::string_view tail = json.substr(*valPos);
    if (tail.size() >= 4u && tail.substr(0u, 4u) == "true") {
        out = true;
        return true;
    }
    if (tail.size() >= 5u && tail.substr(0u, 5u) == "false") {
        out = false;
        return true;
    }
    return false;
}

bool IsCh2Lab(std::string_view labId) noexcept {
    return labId == "ch02_plane_mirror" ||
           labId == "ch02_reflection_protractor" ||
           labId == "ch02_pinhole_shadow" ||
           labId == "ch02_dispersion_color";
}

bool IsCh4Lab(std::string_view labId) noexcept {
    return labId == "ch04_crystal_melt" ||
           labId == "ch04_double_cup" ||
           labId == "ch04_white_gas";
}

bool IsCh6Lab(std::string_view labId) noexcept {
    return labId == "ch06_balance_measure" ||
           labId == "ch06_density_cut" ||
           labId == "ch06_density_error" ||
           labId == "bench_204";
}

bool IsCh78Lab(std::string_view labId) noexcept {
    return labId == "bench_205" ||
           labId == "ch07_gravity_slope" ||
           labId == "ch07_friction_bench" ||
           labId == "bench_208" ||
           labId == "ch08_balance_pair" ||
           labId == "ch08_galileo_track" ||
           labId == "ch08_inertia_brake";
}

bool IsCh9Lab(std::string_view labId) noexcept {
    return labId == "ch09_solid_pressure" ||
           labId == "ch09_liquid_vessels" ||
           labId == "ch09_atmos_pressure" ||
           labId == "ch09_buoyancy_depth" ||
           labId == "ch09_float_boat";
}

bool IsCh10Lab(std::string_view labId) noexcept {
    return labId == "ch10_molecule_zoom" ||
           labId == "ch10_electrostatic" ||
           labId == "bench_219" ||
           labId == "bench_220" ||
           labId == "bench_221";
}

} // namespace

LabSessionManager::LabSessionManager(
    std::string studentId,
    IStudentProfileStore* externalStore,
    CloudLlmTutorProvider* cloudProvider,
    const IHttpStreamClient* transportStatus)
    : studentId_(studentId.empty() ? "local_student_01" : std::move(studentId)),
      store_(externalStore != nullptr ? externalStore : &ownedStore_),
      tutorRouter_(misconceptions_, cloudProvider, transportStatus) {
    RestoreFromStore();
}

void LabSessionManager::AttachCloudProvider(
    CloudLlmTutorProvider* cloudProvider,
    const IHttpStreamClient* transportStatus) noexcept {
    tutorRouter_.SetCloudProvider(cloudProvider, transportStatus);
}

void LabSessionManager::RestoreFromStore() {
    if (store_ == nullptr) {
        return;
    }
    const auto savedTags = store_->LoadAllMisconceptions(studentId_);
    for (const auto& persisted : savedTags) {
        const auto parsed = MisconceptionEngine::TagFromCode(persisted.tagCode);
        if (!parsed.has_value()) {
            continue;
        }
        MisconceptionRecord rec;
        rec.status = persisted.status;
        rec.lastTrigger = persisted.lastTriggerSource;
        rec.socraticTier = persisted.socraticTier;
        rec.stuckTurns = persisted.stuckTurns;
        rec.triggerCount = persisted.triggerCount;
        rec.relapseCount = persisted.relapseCount;
        rec.observationVerified = persisted.observationVerified;
        rec.transferPassed = persisted.transferPassed;
        rec.rubricPassed = persisted.rubricPassed;
        misconceptions_.RestoreRecord(*parsed, rec);
    }
}

std::size_t LabSessionManager::LoadCurriculumDir(const std::string& curriculumRootDir) {
    return assets_.LoadCurriculumRoot(curriculumRootDir);
}

ILabEngine* LabSessionManager::ActiveEngine() noexcept {
    if (activeLabId_ == "ch01_oscilloscope" || activeLabId_ == "ch01_echo_vacuum") {
        return &ch1Engine_;
    }
    if (IsCh2Lab(activeLabId_)) {
        return &ch2Engine_;
    }
    if (activeLabId_ == "ch03_convex_lens") {
        return &ch3Engine_;
    }
    if (IsCh4Lab(activeLabId_)) {
        return &ch4Engine_;
    }
    if (IsCh6Lab(activeLabId_)) {
        return &ch6Engine_;
    }
    if (IsCh78Lab(activeLabId_)) {
        return &ch78Engine_;
    }
    if (IsCh9Lab(activeLabId_)) {
        return &ch9Engine_;
    }
    if (IsCh10Lab(activeLabId_)) {
        return &ch10Engine_;
    }
    return &ch5Engine_;
}

const ILabEngine* LabSessionManager::ActiveEngine() const noexcept {
    if (activeLabId_ == "ch01_oscilloscope" || activeLabId_ == "ch01_echo_vacuum") {
        return &ch1Engine_;
    }
    if (IsCh2Lab(activeLabId_)) {
        return &ch2Engine_;
    }
    if (activeLabId_ == "ch03_convex_lens") {
        return &ch3Engine_;
    }
    if (IsCh4Lab(activeLabId_)) {
        return &ch4Engine_;
    }
    if (IsCh6Lab(activeLabId_)) {
        return &ch6Engine_;
    }
    if (IsCh78Lab(activeLabId_)) {
        return &ch78Engine_;
    }
    if (IsCh9Lab(activeLabId_)) {
        return &ch9Engine_;
    }
    if (IsCh10Lab(activeLabId_)) {
        return &ch10Engine_;
    }
    return &ch5Engine_;
}

bool LabSessionManager::SwitchLab(std::string_view labId) {
    if (labId == "ch01_oscilloscope") {
        ch1Engine_.SetLabMode(AcousticsLabMode::Oscilloscope);
        activeLabId_ = "ch01_oscilloscope";
    } else if (labId == "ch01_echo_vacuum") {
        ch1Engine_.SetLabMode(AcousticsLabMode::EchoVacuum);
        activeLabId_ = "ch01_echo_vacuum";
    } else if (labId == "ch02_plane_mirror") {
        ch2Engine_.SetLabMode(OpticsLabMode::PlaneMirror);
        activeLabId_ = "ch02_plane_mirror";
    } else if (labId == "ch02_reflection_protractor") {
        ch2Engine_.SetLabMode(OpticsLabMode::ReflectionProtractor);
        activeLabId_ = "ch02_reflection_protractor";
    } else if (labId == "ch02_pinhole_shadow") {
        ch2Engine_.SetLabMode(OpticsLabMode::PinholeShadow);
        activeLabId_ = "ch02_pinhole_shadow";
    } else if (labId == "ch02_dispersion_color") {
        ch2Engine_.SetLabMode(OpticsLabMode::DispersionColor);
        activeLabId_ = "ch02_dispersion_color";
    } else if (labId == "ch03_convex_lens") {
        activeLabId_ = "ch03_convex_lens";
    } else if (labId == "ch04_crystal_melt") {
        ch4Engine_.SetLabMode(ThermalLabMode::CrystalMelt);
        activeLabId_ = "ch04_crystal_melt";
    } else if (labId == "ch04_double_cup") {
        ch4Engine_.SetLabMode(ThermalLabMode::DoubleCup);
        activeLabId_ = "ch04_double_cup";
    } else if (labId == "ch04_white_gas") {
        ch4Engine_.SetLabMode(ThermalLabMode::WhiteGas);
        activeLabId_ = "ch04_white_gas";
    } else if (labId == "ch05_dual_graph") {
        activeLabId_ = "ch05_dual_graph";
    } else if (labId == "ch06_balance_measure") {
        ch6Engine_.SetLabMode(DensityLabMode::BalanceMeasure);
        activeLabId_ = "ch06_balance_measure";
    } else if (labId == "ch06_density_cut") {
        ch6Engine_.SetLabMode(DensityLabMode::DensityCut);
        activeLabId_ = "ch06_density_cut";
    } else if (labId == "ch06_density_error") {
        ch6Engine_.SetLabMode(DensityLabMode::DensityError);
        activeLabId_ = "ch06_density_error";
    } else if (labId == "bench_204") {
        ch6Engine_.SetLabMode(DensityLabMode::Attributes);
        activeLabId_ = "bench_204";
    } else if (labId == "bench_205") {
        ch78Engine_.SetLabMode(MechanicsLabMode::ElasticSpring);
        activeLabId_ = "bench_205";
    } else if (labId == "ch07_gravity_slope") {
        ch78Engine_.SetLabMode(MechanicsLabMode::GravitySlope);
        activeLabId_ = "ch07_gravity_slope";
    } else if (labId == "ch07_friction_bench") {
        ch78Engine_.SetLabMode(MechanicsLabMode::FrictionBench);
        activeLabId_ = "ch07_friction_bench";
    } else if (labId == "bench_208") {
        ch78Engine_.SetLabMode(MechanicsLabMode::InteractionPair);
        activeLabId_ = "bench_208";
    } else if (labId == "ch08_balance_pair") {
        ch78Engine_.SetLabMode(MechanicsLabMode::BalancePair);
        activeLabId_ = "ch08_balance_pair";
    } else if (labId == "ch08_galileo_track") {
        ch78Engine_.SetLabMode(MechanicsLabMode::GalileoTrack);
        activeLabId_ = "ch08_galileo_track";
    } else if (labId == "ch08_inertia_brake") {
        ch78Engine_.SetLabMode(MechanicsLabMode::InertiaBrake);
        activeLabId_ = "ch08_inertia_brake";
    } else if (labId == "ch09_solid_pressure") {
        ch9Engine_.SetLabMode(FluidLabMode::SolidPressure);
        activeLabId_ = "ch09_solid_pressure";
    } else if (labId == "ch09_liquid_vessels") {
        ch9Engine_.SetLabMode(FluidLabMode::LiquidVessels);
        activeLabId_ = "ch09_liquid_vessels";
    } else if (labId == "ch09_atmos_pressure") {
        ch9Engine_.SetLabMode(FluidLabMode::AtmosPressure);
        activeLabId_ = "ch09_atmos_pressure";
    } else if (labId == "ch09_buoyancy_depth") {
        ch9Engine_.SetLabMode(FluidLabMode::BuoyancyDepth);
        activeLabId_ = "ch09_buoyancy_depth";
    } else if (labId == "ch09_float_boat") {
        ch9Engine_.SetLabMode(FluidLabMode::FloatBoat);
        activeLabId_ = "ch09_float_boat";
    } else if (labId == "ch10_molecule_zoom") {
        ch10Engine_.SetLabMode(MicroCosmicLabMode::MoleculeZoom);
        activeLabId_ = "ch10_molecule_zoom";
    } else if (labId == "ch10_electrostatic") {
        ch10Engine_.SetLabMode(MicroCosmicLabMode::Electrostatic);
        activeLabId_ = "ch10_electrostatic";
    } else if (labId == "bench_219") {
        ch10Engine_.SetLabMode(MicroCosmicLabMode::AtomStructure);
        activeLabId_ = "bench_219";
    } else if (labId == "bench_220") {
        ch10Engine_.SetLabMode(MicroCosmicLabMode::SolarSystem);
        activeLabId_ = "bench_220";
    } else if (labId == "bench_221") {
        ch10Engine_.SetLabMode(MicroCosmicLabMode::UniverseScale);
        activeLabId_ = "bench_221";
    } else {
        return false;
    }
    PersistCurrentProgress(0u);
    return true;
}

std::string_view LabSessionManager::ActiveLabId() const noexcept {
    return activeLabId_;
}

void LabSessionManager::PersistAllMisconceptions(std::uint64_t timestampMs) {
    if (store_ == nullptr) {
        return;
    }
    for (std::size_t idx = 0u; idx < MisconceptionEngine::kTagCount; ++idx) {
        const auto tag = static_cast<MisconceptionTag>(idx);
        const auto& rec = misconceptions_.GetRecord(tag);
        if (rec.status == MisconceptionStatus::Unseen) {
            continue;
        }
        PersistedMisconceptionRecord persisted;
        persisted.studentId = studentId_;
        persisted.tagCode = std::string(MisconceptionEngine::TagCode(tag));
        persisted.status = rec.status;
        persisted.lastTriggerSource = rec.lastTrigger;
        persisted.socraticTier = rec.socraticTier;
        persisted.stuckTurns = rec.stuckTurns;
        persisted.triggerCount = rec.triggerCount;
        persisted.relapseCount = rec.relapseCount;
        persisted.observationVerified = rec.observationVerified;
        persisted.transferPassed = rec.transferPassed;
        persisted.rubricPassed = rec.rubricPassed;
        persisted.resolvedAtMs = (rec.status == MisconceptionStatus::Resolved) ? timestampMs : 0u;
        persisted.updatedAtMs = timestampMs;
        store_->SaveMisconception(persisted);
    }
}

void LabSessionManager::PersistCurrentProgress(std::uint64_t timestampMs) {
    if (store_ == nullptr) {
        return;
    }
    const PhysicsSnapshot snap = CurrentSnapshot();
    StudentProgressRecord prog;
    prog.studentId = studentId_;
    prog.chapterId = snap.chapterId;
    prog.labId = snap.labId;
    prog.stageIndex = static_cast<std::uint8_t>(snap.stage);
    prog.updatedAtMs = timestampMs;
    store_->SaveProgress(prog);
}

void LabSessionManager::SyncDetectedTags(
    const std::vector<std::string>& detectedTags,
    std::uint64_t tickMs) {
    if (detectedTags.empty()) {
        return;
    }
    std::vector<MisconceptionTag> parsedTags;
    for (const auto& code : detectedTags) {
        if (const auto tag = MisconceptionEngine::TagFromCode(code); tag.has_value()) {
            parsedTags.push_back(*tag);
        }
    }
    if (!parsedTags.empty()) {
        misconceptions_.OnDialogueClassified("", parsedTags);
        PersistAllMisconceptions(tickMs);
    }
}

LabDispatchResult LabSessionManager::DispatchAction(const ActionEvent& action) {
    ILabEngine* engine = ActiveEngine();
    LabDispatchResult res = engine->DispatchAction(action, &misconceptions_);
    if (res.accepted) {
        PersistCurrentProgress(action.timestampMs);
        PersistAllMisconceptions(action.timestampMs);
        if (store_ != nullptr &&
            (action.eventType == "lock_prediction" || !res.newlyTriggeredTags.empty())) {
            const PhysicsSnapshot snap = CurrentSnapshot();
            store_->AppendLabSnapshot(LabSnapshotRecord{
                studentId_,
                snap.chapterId,
                snap.labId,
                snap.lockedPredictionId,
                snap.ToJson(),
                action.timestampMs,
            });
        }
    }
    return res;
}

LabDispatchResult LabSessionManager::DispatchActionJson(std::string_view actionJson) {
    ActionEvent action;
    ExtractUInt64(actionJson, "timestamp_ms", action.timestampMs);
    const bool hasControl = ExtractString(actionJson, "control_id", action.controlId);
    ExtractString(actionJson, "event_type", action.eventType);
    ExtractDouble(actionJson, "numeric_value", action.numericValue);
    ExtractString(actionJson, "string_value", action.stringValue);

    if (!hasControl && action.eventType != "lock_prediction") {
        LabDispatchResult err;
        err.accepted = false;
        err.errorMessage = "missing control_id in action_json";
        return err;
    }
    return DispatchAction(action);
}

PhysicsSnapshot LabSessionManager::CurrentSnapshot() const {
    PhysicsSnapshot snap = ActiveEngine()->Snapshot(&misconceptions_);
    snap.sessionId = studentId_;
    return snap;
}

std::string LabSessionManager::CurrentSnapshotJson() const {
    return CurrentSnapshot().ToJson();
}

TutorTurnOutput LabSessionManager::RespondTutor(
    std::string_view studentUtterance,
    std::string_view inputMode,
    bool reverseErrorMode) {
    TutorTurnInput input;
    input.snapshot = CurrentSnapshot();
    input.studentUtterance = std::string(studentUtterance);
    input.inputMode = inputMode.empty() ? "system_event" : std::string(inputMode);
    input.reverseErrorMode = reverseErrorMode;

    TutorTurnOutput out = tutorRouter_.RespondSync(input);
    if (!out.rubricPassed) {
        SyncDetectedTags(out.detectedTags, input.snapshot.tickMs);
    }
    return out;
}

void LabSessionManager::RespondTutorAsync(
    std::string_view studentUtterance,
    std::string_view inputMode,
    bool reverseErrorMode) {
    TutorTurnInput input;
    input.snapshot = CurrentSnapshot();
    input.studentUtterance = std::string(studentUtterance);
    input.inputMode = inputMode.empty() ? "system_event" : std::string(inputMode);
    input.reverseErrorMode = reverseErrorMode;
    const std::uint64_t tickMs = input.snapshot.tickMs;

    tutorRouter_.RespondStream(
        input,
        [this](std::string_view chunk) {
            if (chunk.empty()) {
                return;
            }
            std::string ev = "{\"type\":\"token\",\"delta\":";
            AppendJsonEscaped(ev, chunk);
            ev.push_back('}');
            std::lock_guard<std::mutex> lock(asyncMutex_);
            asyncEvents_.push(QueuedTutorEvent{std::move(ev), {}, 0u});
        },
        [this, tickMs](const TutorTurnOutput& out) {
            std::string ev = "{\"type\":\"complete\",\"output\":";
            ev += SerializeTutorOutputJson(out);
            ev.push_back('}');
            // Defer SyncDetectedTags() to PollTutorEventJson() on the main/UI thread
            // so background HTTP workers never mutate misconceptions_ or store_ concurrently.
            std::lock_guard<std::mutex> lock(asyncMutex_);
            asyncEvents_.push(QueuedTutorEvent{std::move(ev), out.rubricPassed ? std::vector<std::string>{} : out.detectedTags, tickMs});
        });
}

void LabSessionManager::RespondTutorAsyncJson(std::string_view inputJson) {
    std::string utterance;
    std::string inputMode = "system_event";
    bool reverseErrorMode = false;
    ExtractString(inputJson, "student_utterance", utterance);
    ExtractString(inputJson, "input_mode", inputMode);
    ExtractBool(inputJson, "reverse_error_mode", reverseErrorMode);
    RespondTutorAsync(utterance, inputMode, reverseErrorMode);
}

bool LabSessionManager::PollTutorEventJson(std::string& outEventJson) {
    QueuedTutorEvent item;
    {
        std::lock_guard<std::mutex> lock(asyncMutex_);
        if (asyncEvents_.empty()) {
            return false;
        }
        item = std::move(asyncEvents_.front());
        asyncEvents_.pop();
    }
    if (!item.detectedTags.empty()) {
        SyncDetectedTags(item.detectedTags, item.tickMs);
    }
    outEventJson = std::move(item.eventJson);
    return true;
}

bool LabSessionManager::HasPendingTutorEvents() const {
    std::lock_guard<std::mutex> lock(asyncMutex_);
    return !asyncEvents_.empty();
}

std::string LabSessionManager::GetNextTransferItemJson(
    std::string_view tagCode,
    std::string_view excludeItemId) const {
    const auto item = assets_.SelectQuestionForTag(tagCode, excludeItemId);
    if (!item.has_value()) {
        return "{}";
    }
    return CurriculumAssetLoader::SerializeTransferItemJson(*item);
}

std::string LabSessionManager::SerializeTutorOutputJson(const TutorTurnOutput& output) {
    std::string out;
    out.reserve(384u);
    out += "{\"route\":";
    AppendJsonEscaped(
        out,
        output.routeUsed == TutorRoute::CloudLlmStream ? "cloud_llm_stream" : "local_rule_fast_track");
    out += ",\"reply_text\":";
    AppendJsonEscaped(out, output.replyText);
    out += ",\"next_socratic_tier\":";
    out += std::to_string(static_cast<unsigned int>(output.nextSocraticTier));
    out += ",\"rubric_passed\":";
    out += output.rubricPassed ? "true" : "false";
    out += ",\"guardrail_triggered\":";
    out += output.guardrailTriggered ? "true" : "false";
    out += ",\"guardrail_reason\":";
    AppendJsonEscaped(out, output.guardrailReason);

    out += ",\"quick_chips\":[";
    for (std::size_t i = 0u; i < output.quickChips.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        AppendJsonEscaped(out, output.quickChips[i]);
    }
    out += "],\"highlights\":[";
    for (std::size_t i = 0u; i < output.highlights.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        out += "{\"target_element_id\":";
        AppendJsonEscaped(out, output.highlights[i].targetElementId);
        out += ",\"style\":";
        AppendJsonEscaped(out, output.highlights[i].style);
        out += ",\"duration_ms\":";
        out += std::to_string(output.highlights[i].durationMs);
        out.push_back('}');
    }
    out += "],\"preset_action\":{\"enabled\":";
    out += output.presetAction.enabled ? "true" : "false";
    out += ",\"button_label\":";
    AppendJsonEscaped(out, output.presetAction.buttonLabel);
    out += ",\"action_json\":";
    AppendJsonEscaped(out, output.presetAction.actionJson);
    out += "},\"detected_tags\":[";
    for (std::size_t i = 0u; i < output.detectedTags.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        AppendJsonEscaped(out, output.detectedTags[i]);
    }
    out += "]}";
    return out;
}

std::string LabSessionManager::RespondTutorJson(std::string_view inputJson) {
    std::string utterance;
    std::string inputMode = "system_event";
    bool reverseErrorMode = false;
    ExtractString(inputJson, "student_utterance", utterance);
    ExtractString(inputJson, "input_mode", inputMode);
    ExtractBool(inputJson, "reverse_error_mode", reverseErrorMode);
    return SerializeTutorOutputJson(RespondTutor(utterance, inputMode, reverseErrorMode));
}

bool LabSessionManager::TryResolveTag(
    std::string_view tagCode,
    bool rubricPassed,
    std::uint64_t timestampMs) {
    const auto parsed = MisconceptionEngine::TagFromCode(tagCode);
    if (!parsed.has_value()) {
        return false;
    }
    const PhysicsSnapshot snap = CurrentSnapshot();
    const bool resolved = misconceptions_.TryResolve(*parsed, rubricPassed, snap.visualChecks);
    PersistAllMisconceptions(timestampMs);
    if (resolved) {
        PersistCurrentProgress(timestampMs);
    }
    return resolved;
}

bool LabSessionManager::RecordTransferAttempt(
    std::string_view itemId,
    std::string_view targetTagCode,
    std::string_view mathGapId,
    bool passed,
    std::uint64_t timestampMs) {
    if (store_ != nullptr) {
        store_->RecordTransferAttempt(TransferAttemptRecord{
            studentId_,
            std::string(itemId),
            std::string(targetTagCode),
            std::string(mathGapId),
            passed,
            timestampMs,
        });
    }

    const auto parsed = MisconceptionEngine::TagFromCode(targetTagCode);
    if (!parsed.has_value()) {
        return passed;
    }

    const PhysicsSnapshot snap = CurrentSnapshot();
    if (passed) {
        misconceptions_.MarkTransferPassed(*parsed);
        misconceptions_.SyncVisualObservations(snap.visualChecks);
        const bool resolved = misconceptions_.TryResolve(*parsed);
        PersistAllMisconceptions(timestampMs);
        return resolved;
    }

    misconceptions_.Trigger(*parsed, TriggerSource::SimulationActionLog);
    PersistAllMisconceptions(timestampMs);
    return false;
}

bool LabSessionManager::SaveSyncLesson(const SyncLessonRecord& record) {
    if (store_ == nullptr) {
        return false;
    }
    SyncLessonRecord copy = record;
    if (copy.studentId.empty()) {
        copy.studentId = studentId_;
    }
    return store_->SaveSyncLesson(copy);
}

bool LabSessionManager::SaveCapstone(const CapstoneRecord& record) {
    if (store_ == nullptr) {
        return false;
    }
    CapstoneRecord copy = record;
    if (copy.studentId.empty()) {
        copy.studentId = studentId_;
    }
    return store_->SaveCapstone(copy);
}

std::size_t LabSessionManager::ImportLegacyStudyText(
    std::string_view legacyText,
    std::uint64_t timestampMs) {
    if (store_ == nullptr) {
        return 0u;
    }
    return enjoyclass::ImportLegacyStudyText(*store_, studentId_, legacyText, timestampMs);
}

std::string LabSessionManager::BuildSyncStateJson() const {
    if (store_ == nullptr) {
        return "{\"lessons\":[],\"capstones\":[]}";
    }
    const auto lessons = store_->LoadAllSyncLessons(studentId_);
    const auto capstones = store_->LoadAllCapstones(studentId_);

    std::string out;
    out.reserve(512u);
    out += "{\"lessons\":[";
    for (std::size_t i = 0u; i < lessons.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        const auto& l = lessons[i];
        out += "{\"section\":";
        out += std::to_string(l.sectionIndex);
        out += ",\"phase\":";
        out += std::to_string(l.phase);
        out += ",\"observed_mask\":";
        out += std::to_string(l.observedMask);
        out += ",\"misses\":";
        out += std::to_string(l.misses);
        out += ",\"prediction\":";
        out += std::to_string(l.prediction);
        out += ",\"record_a\":";
        AppendJsonEscaped(out, l.recordA);
        out += ",\"record_b\":";
        AppendJsonEscaped(out, l.recordB);
        out += ",\"reason\":";
        AppendJsonEscaped(out, l.reason);
        out.push_back('}');
    }
    out += "],\"capstones\":[";
    for (std::size_t i = 0u; i < capstones.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        out += "{\"index\":";
        out += std::to_string(capstones[i].capstoneIndex);
        out += ",\"evidence\":";
        AppendJsonEscaped(out, capstones[i].evidenceText);
        out.push_back('}');
    }
    out += "]}";
    return out;
}

MisconceptionBookSummary LabSessionManager::BuildMisconceptionBook() const {
    if (store_ != nullptr) {
        return store_->BuildMisconceptionBook(studentId_);
    }
    return MisconceptionBookSummary{};
}

std::string LabSessionManager::BuildMisconceptionBookJson() const {
    return SerializeMisconceptionBookJson(BuildMisconceptionBook());
}

} // namespace enjoyclass
