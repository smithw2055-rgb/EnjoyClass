#pragma once

#include <array>
#include <cstdint>
#include <string_view>

namespace enjoyclass {

// All 14 core misconception tags for Grade 8 Fall (SuKe 2024-2026 Chapters 1-5).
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
    Count = 14,
};

enum class MisconceptionStatus : std::uint8_t {
    Unseen = 0,
    Active = 1,
    Resolved = 2,
};

enum class TriggerSource : std::uint8_t {
    BlindPrediction = 0,
    SimulationActionLog = 1,
    DialogueClassifier = 2,
};

struct MisconceptionRecord {
    MisconceptionStatus status = MisconceptionStatus::Unseen;
    TriggerSource lastTrigger = TriggerSource::BlindPrediction;
    std::uint8_t socraticTier = 1u; // 1=Phenomenon, 2=Method/ControlVar, 3=Counterexample
    std::uint32_t triggerCount = 0u;
    bool observationVerified = false;
    bool transferPassed = false;
};

struct MisconceptionDescriptor {
    MisconceptionTag tag;
    std::uint8_t chapter;
    std::string_view code;
    std::string_view tier1Prompt;
    std::string_view tier2Prompt;
    std::string_view tier3Prompt;
};

class MisconceptionEngine final {
public:
    static constexpr std::size_t kTagCount = static_cast<std::size_t>(MisconceptionTag::Count);

    MisconceptionEngine() = default;

    [[nodiscard]] static const MisconceptionDescriptor& Describe(MisconceptionTag tag) noexcept;
    [[nodiscard]] static std::string_view TagCode(MisconceptionTag tag) noexcept;

    void Reset() noexcept;
    void Trigger(MisconceptionTag tag, TriggerSource source) noexcept;
    void AdvanceSocraticTier(MisconceptionTag tag) noexcept;
    void MarkObservationVerified(MisconceptionTag tag) noexcept;
    void MarkTransferPassed(MisconceptionTag tag) noexcept;

    // Transitions ACTIVE -> RESOLVED only when both visual observation and transfer are verified.
    [[nodiscard]] bool TryResolve(MisconceptionTag tag) noexcept;

    [[nodiscard]] const MisconceptionRecord& GetRecord(MisconceptionTag tag) const noexcept;
    [[nodiscard]] std::string_view GetDeterministicFallbackPrompt(MisconceptionTag tag) const noexcept;
    [[nodiscard]] std::size_t ActiveCount() const noexcept;
    [[nodiscard]] std::size_t ResolvedCount() const noexcept;

private:
    std::array<MisconceptionRecord, kTagCount> records_{};
};

} // namespace enjoyclass
