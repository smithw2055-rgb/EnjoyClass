#pragma once

#include <array>
#include <cstddef>
#include <cstdint>
#include <optional>
#include <string_view>
#include <vector>

#include "enjoyclass/PhysicsSnapshot.hpp"

namespace enjoyclass {

// Core misconception tags for Grade 8 Fall (SuKe 2024-2026 Chapters 1-5).
enum class MisconceptionTag : std::uint8_t {
    // Chapter 1: Sound
    M_SOUND_PITCH_LOUDNESS = 0,
    M_SOUND_SPEED_LOUDNESS = 1,
    M_SOUND_STOP_VIBRATION = 2,
    // Chapter 2: Light Phenomena
    M_OPT_MIRROR_SIZE = 3,
    M_OPT_REFLECT_ANGLE = 4,
    M_OPT_SHADOW_IMAGE = 5,
    // Chapter 3: Refraction & Lenses
    M_LENS_HALF_BLOCK = 6,
    M_LENS_VIRTUAL_UNSEEN = 7,
    M_OPT_REFRACT_ALWAYS_NORMAL = 8,
    // Chapter 4: Phase Changes
    M_PHASE_WHITE_GAS = 9,
    M_PHASE_TEMP_RISE = 10,
    M_PHASE_BOIL_AT_100 = 11,
    // Chapter 5: Motion of Objects
    M_MOTION_AVG_SPEED = 12,
    M_MOTION_GRAPH_CONFUSE = 13,
    // Chapter 2 Exp 4: Color & Dispersion (migrated from legacy CH02_COLOR_DISPERSION)
    M_OPT_COLOR_DISPERSION = 14,
    Count = 15,
};

struct MisconceptionRecord {
    MisconceptionStatus status = MisconceptionStatus::Unseen;
    TriggerSource lastTrigger = TriggerSource::BlindPrediction;
    std::uint8_t socraticTier = 1u; // 1=Phenomenon, 2=Method/ControlVar, 3=Counterexample
    std::uint8_t stuckTurns = 0u;
    std::uint32_t triggerCount = 0u;
    std::uint32_t relapseCount = 0u;
    bool observationVerified = false;
    bool transferPassed = false;
    bool rubricPassed = false;
};

struct MisconceptionDescriptor {
    MisconceptionTag tag;
    std::uint8_t chapter;
    std::string_view code;
    std::string_view requiredVisualCheckId;
    std::string_view tier1Prompt;
    std::string_view tier2Prompt;
    std::string_view tier3Prompt;
};

// Contextual snapshot slice consumed by EvaluateActionWindow() for action-sequence triggers.
struct ActionWindowContext {
    bool opticsLensLabActive = false;
    double lensUCm = 25.0;
    double lensFCm = 10.0;
    bool lensEyeViewOn = false;

    bool motionDualGraphActive = false;
};

class MisconceptionEngine final {
public:
    static constexpr std::size_t kTagCount = static_cast<std::size_t>(MisconceptionTag::Count);
    static constexpr std::uint64_t kVirtualScreenDragWindowMs = 8000u;
    static constexpr std::size_t kVirtualScreenDragThreshold = 3u;

    MisconceptionEngine() = default;

    [[nodiscard]] static const MisconceptionDescriptor& Describe(MisconceptionTag tag) noexcept;
    [[nodiscard]] static std::string_view TagCode(MisconceptionTag tag) noexcept;
    [[nodiscard]] static std::optional<MisconceptionTag> TagFromCode(std::string_view code) noexcept;
    [[nodiscard]] static std::string_view RequiredVisualCheckId(MisconceptionTag tag) noexcept;

    void Reset() noexcept;

    // Restores a persisted MisconceptionRecord verbatim (used on session restart recovery).
    void RestoreRecord(MisconceptionTag tag, const MisconceptionRecord& record) noexcept;

    // Direct trigger: UNSEEN/ACTIVE/VERIFYING -> ACTIVE; RESOLVED -> RELAPSED (highest priority).
    void Trigger(MisconceptionTag tag, TriggerSource source) noexcept;

    // Trigger 1: Blind prediction lock-in lookup.
    std::optional<MisconceptionTag> OnPredictionLocked(std::string_view predictionId) noexcept;
    std::optional<MisconceptionTag> OnPredictionLocked(
        PhysicsSnapshot& snapshot,
        std::string_view predictionId);

    // Trigger 2: Sliding action-window anomaly detector (e.g., M_LENS_VIRTUAL_UNSEEN).
    std::vector<MisconceptionTag> EvaluateActionWindow(
        const std::vector<ActionEvent>& recentActions,
        const ActionWindowContext& ctx);

    // Trigger 3: Dialogue lexicon fast-check + optional L2 LLM detected tags.
    std::vector<MisconceptionTag> OnDialogueClassified(
        std::string_view utterance,
        const std::vector<MisconceptionTag>& llmDetectedTags = {});

    void AdvanceSocraticTier(MisconceptionTag tag) noexcept;
    void RecordStuckTurn(MisconceptionTag tag) noexcept;

    // Marks visual observation gate achieved; promotes ACTIVE/RELAPSED -> VERIFYING.
    void MarkObservationVerified(MisconceptionTag tag) noexcept;

    // Synchronizes achieved visual checks from a PhysicsSnapshot into matching tags.
    void SyncVisualObservations(const std::vector<VisualObservationFlag>& visualChecks) noexcept;

    void MarkTransferPassed(MisconceptionTag tag) noexcept;

    // Dual-gate resolution: requires BOTH visual observation AND (rubricPassed || transferPassed).
    [[nodiscard]] bool TryResolve(MisconceptionTag tag) noexcept;
    [[nodiscard]] bool TryResolve(MisconceptionTag tag, bool rubricPassed) noexcept;
    [[nodiscard]] bool TryResolve(
        MisconceptionTag tag,
        bool rubricPassed,
        const std::vector<VisualObservationFlag>& visualChecks) noexcept;

    [[nodiscard]] const MisconceptionRecord& GetRecord(MisconceptionTag tag) const noexcept;
    [[nodiscard]] std::string_view GetDeterministicFallbackPrompt(MisconceptionTag tag) const noexcept;

    // ActiveCount() counts all currently unresolved misconceptions (Active + Verifying + Relapsed).
    [[nodiscard]] std::size_t ActiveCount() const noexcept;
    [[nodiscard]] std::size_t VerifyingCount() const noexcept;
    [[nodiscard]] std::size_t RelapsedCount() const noexcept;
    [[nodiscard]] std::size_t ResolvedCount() const noexcept;
    [[nodiscard]] std::size_t CountByStatus(MisconceptionStatus status) const noexcept;

    // Exports non-UNSEEN records sorted by intervention priority (Relapsed -> Active -> Verifying -> Resolved).
    [[nodiscard]] std::vector<SnapshotMisconceptionEntry> ExportSnapshotEntries() const;
    void PopulateSnapshot(PhysicsSnapshot& snapshot) const;

private:
    [[nodiscard]] bool TryResolveInternal(
        MisconceptionTag tag,
        bool hasExplicitRubricResult,
        bool rubricPassed,
        bool visualCheckSatisfiedInSnapshot) noexcept;

    std::array<MisconceptionRecord, kTagCount> records_{};
};

} // namespace enjoyclass
