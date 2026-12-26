#pragma once

#include <array>
#include <cstddef>
#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/ILabEngine.hpp"

namespace enjoyclass {

enum class AcousticsLabMode : std::uint8_t {
    Oscilloscope = 0, // ch01_oscilloscope
    EchoVacuum = 1,   // ch01_echo_vacuum
};

enum class WaveformType : std::uint8_t {
    Sine = 0,       // Tuning fork (pure fundamental)
    Flute = 1,      // Fundamental + 2nd/3rd harmonics
    Violin = 2,     // Rich odd/even harmonics
    Noise = 3,      // Non-periodic irregular waveform
    Ruler = 4,      // Plucked elastic ruler / bar harmonics
    VoiceVowel = 5, // Human vocal formant-rich periodic waveform
};

enum class AcousticMedium : std::uint8_t {
    Air = 0,
    Water = 1,
    Steel = 2,
    Vacuum = 3,
};

enum class HearingBand : std::uint8_t {
    Infrasound = 0, // < 20 Hz
    Audible = 1,    // 20 Hz .. 20,000 Hz
    Ultrasound = 2, // > 20,000 Hz
};

struct AcousticChannelConfig {
    double freqHz = 440.0;
    double ampNorm = 0.60; // [0.0, 1.0]
    WaveformType timbre = WaveformType::Sine;
};

struct WaveformSample {
    double tMs = 0.0;
    double value = 0.0;
};

struct CapturedAudioAnalysis {
    double pitchHz = 0.0;
    double rmsAmp = 0.0;
    double peakAmp = 0.0;
    double approxDb = 0.0;
    bool voiced = false;
    std::array<float, 64> lockedWave{};
    std::array<float, 24> spectrum24{};
};

struct VoiceComparisonMetrics {
    double freqRatio = 1.0;
    double ampRatio = 1.0;
    double waveformCorrelation = 0.0;
    int higherPitchIndex = 0; // 0=similar, 1=A higher, 2=B higher
    int louderIndex = 0;      // 0=similar, 1=A louder, 2=B louder
};

struct DualTubeRaceResult {
    double distanceM = 340.0;
    double soundSpeedMs = 340.0;
    double lightTapTimeSec = 0.0;
    double heavyTapTimeSec = 0.0;
    double arrivalDeltaSec = 0.0;
    bool soundPropagated = true;
};

struct EchoVacuumResult {
    double soundSpeedMs = 340.0;
    double forkStoppedMs = 20.0;
    double wallDistM = 34.0;
    double echoArrivedMs = 200.0;
    double minDistinguishableDistM = 17.0;
    bool echoDistinguishable = true;
    bool waveContinuesAfterStop = true;
    double bellJarPressurePa = 101325.0;
    double audibleDb = 75.0;
    double airParticleDensityRatio = 1.0;
};

// Deterministic Chapter 1 Acoustics Engine (Oscilloscope, Speed of Sound, Echo & Vacuum Bell Jar).
class AcousticsEngine final : public ILabEngine {
public:
    static constexpr double kStdAtmPressurePa = 101325.0;
    static constexpr double kDefaultBaseDb = 75.0;

    explicit AcousticsEngine(AcousticsLabMode mode = AcousticsLabMode::Oscilloscope);

    // ILabEngine unified contract
    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "g8a_ch01"; }
    [[nodiscard]] std::string_view LabId() const noexcept override;
    void Reset() override;
    LabDispatchResult DispatchAction(
        const ActionEvent& action,
        MisconceptionEngine* misconceptions = nullptr) override;
    [[nodiscard]] PhysicsSnapshot Snapshot(
        const MisconceptionEngine* misconceptions = nullptr) const override;

    // Oscilloscope configuration & deterministic waveform synthesis
    void SetLabMode(AcousticsLabMode mode) noexcept;
    void ConfigureChannelA(double freqHz, double ampNorm, WaveformType timbre) noexcept;
    void ConfigureChannelB(double freqHz, double ampNorm, WaveformType timbre) noexcept;
    void SetTimebaseFrozen(bool frozen) noexcept { timebaseFrozen_ = frozen; }
    void SetMicLive(bool live) noexcept { micLive_ = live; }

    [[nodiscard]] static double EvaluateWaveform(
        double timeSec,
        double freqHz,
        double ampNorm,
        WaveformType timbre,
        double phaseRad = 0.0) noexcept;

    [[nodiscard]] static double EvaluateVoiceFormant(
        double timeSec,
        double freqHz,
        double ampNorm,
        int vowelKind = 0,
        double phaseRad = 0.0) noexcept;

    [[nodiscard]] static CapturedAudioAnalysis AnalyzePcmFrame(
        const float* samples,
        std::size_t count,
        double sampleRateHz) noexcept;

    [[nodiscard]] static VoiceComparisonMetrics CompareCaptures(
        const CapturedAudioAnalysis& a,
        const CapturedAudioAnalysis& b) noexcept;

    [[nodiscard]] static double PeriodMs(double freqHz) noexcept;
    [[nodiscard]] static double CyclesInWindow(double freqHz, double windowSec) noexcept;
    [[nodiscard]] static HearingBand ClassifyHearingBand(double freqHz) noexcept;

    [[nodiscard]] std::vector<WaveformSample> SampleChannelSeries(
        bool channelB,
        double windowSec,
        std::size_t sampleCount,
        double phaseRad = 0.0) const;

    // Speed of sound across media & air temperature: v_air ≈ 331 + 0.6 * t(°C)
    [[nodiscard]] static double ComputeSoundSpeedMs(
        AcousticMedium medium,
        double temperatureC = 15.0) noexcept;

    [[nodiscard]] static DualTubeRaceResult ComputeDualSourceRace(
        double distanceM,
        AcousticMedium medium,
        double temperatureC,
        double lightTapAmp,
        double heavyTapAmp) noexcept;

    // Echo delay after fork stops vibrating & vacuum bell jar attenuation curve
    void ConfigureMedium(AcousticMedium medium, double temperatureC = 15.0) noexcept;
    void ConfigureEchoVacuum(double forkStoppedMs, double wallDistM, double bellJarPressurePa) noexcept;

    [[nodiscard]] static double ComputeBellJarAudibleDb(
        double pressurePa,
        double baseDb = kDefaultBaseDb) noexcept;

    [[nodiscard]] EchoVacuumResult EvaluateEchoVacuum() const noexcept;
    [[nodiscard]] AcousticsState BuildAcousticsState() const;

    // Compact <= 512B JSON snapshot for AeroGUI2 UiDataBus slots.
    [[nodiscard]] std::string BuildCompactSnapshotJson(
        InquiryStage stage,
        MisconceptionTag activeTag) const;

private:
    AcousticsLabMode labMode_ = AcousticsLabMode::Oscilloscope;
    AcousticChannelConfig channelA_{220.0, 0.88, WaveformType::Sine};
    AcousticChannelConfig channelB_{660.0, 0.25, WaveformType::Sine};
    bool timebaseFrozen_ = false;
    bool micLive_ = false;

    AcousticMedium medium_ = AcousticMedium::Air;
    double temperatureC_ = 15.0;
    double forkStoppedMs_ = 0.0;
    double wallDistM_ = 34.0;
    double bellJarPressurePa_ = kStdAtmPressurePa;

    bool freqChanged_ = false;
    bool ampChanged_ = false;
    bool voiceSlotACaptured_ = false;
    bool voiceSlotBCaptured_ = false;
    PhysicsSnapshot sessionSnapshot_{};
};

} // namespace enjoyclass
