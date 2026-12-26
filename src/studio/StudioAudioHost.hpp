#pragma once

#include <array>
#include <atomic>
#include <cstdint>
#include <mutex>
#include <string>
#include <string_view>
#include <thread>
#include <vector>

#include "enjoyclass/AcousticsEngine.hpp"

namespace aero {
class AeroAppHost;
}

namespace enjoyclass {

// Zero-dependency native Windows (winmm) real-time sound synthesis & microphone capture host
// for EnjoyClass Studio Chapter 1 virtual-physical acoustics labs.
//
// Features:
// - Continuous phase-coherent synthesis (tuning fork sine, flute, violin, plucked ruler,
//   vacuum bell jar with pressure-coupled dB attenuation, noise with 3-stage control, sweep).
// - Real-time 16 kHz mono microphone capture with rising zero-crossing oscilloscope trigger,
//   autocorrelation pitch tracking (Hz), RMS/dB loudness, and 24-bin DFT spectrum.
// - Dual voice recording slots (Slot A / Slot B) supporting live capture, raw PCM replay,
//   and quantitative A/B or live-voice-vs-fork waveform comparison.
// - Strictly non-blocking & hardware-free in headless mode (deterministic formant vocal fallback).
class StudioAudioHost final {
public:
    explicit StudioAudioHost(bool headless = false);
    ~StudioAudioHost() noexcept;

    StudioAudioHost(const StudioAudioHost&) = delete;
    StudioAudioHost& operator=(const StudioAudioHost&) = delete;

    // Handles a single "ec-audio:..." command URI emitted from RealScript via Host_PlaySound.
    void ProcessCommand(std::string_view uri, float volume = 1.0f);

    // Advances simulated vocal capture (when no hardware mic is open) and reports whether
    // fresh telemetry is ready to be pushed to MainWindow::OnNativeAudioTelemetry.
    bool AdvanceFrame(float dtSeconds, std::string& outTelemetryPayload);

    // Deterministic telemetry serializer (also callable from unit tests without AeroAppHost).
    [[nodiscard]] std::string BuildTelemetryPayload() const;
    [[nodiscard]] bool HasPendingTelemetry() const noexcept { return telemetryDirty_.load(); }
    [[nodiscard]] bool IsMicLive() const noexcept { return micActive_.load(); }
    [[nodiscard]] bool IsRealMicHardwareOpen() const noexcept { return micHardwareOpen_.load(); }
    [[nodiscard]] bool HasSlotA() const;
    [[nodiscard]] bool HasSlotB() const;

    void Shutdown() noexcept;

private:
    enum class SynthSource : std::uint8_t {
        Off = 0,
        Sine = 1,
        Flute = 2,
        Violin = 3,
        Ruler = 4,
        Noise = 5,
        BellVacuum = 6,
        Sweep = 7,
        ReplayA = 8,
        ReplayB = 9,
    };

    struct SynthParams {
        SynthSource source = SynthSource::Off;
        double freqHz = 440.0;
        double ampNorm = 0.60;
        double pressureKpa = 101.3;
        int noiseMode = 0; // 0=base, 1=source(-6dB), 2=barrier(-10dB), 3=earmuff(-15dB)
        float masterVolume = 0.70f;
        double pluckDecaySec = 0.0; // >0 for transient pluck envelope
    };

    struct RecordedSlot {
        bool valid = false;
        bool isRealMic = false;
        std::string label;
        std::vector<float> pcm16k;
        CapturedAudioAnalysis analysis{};
    };

    void StartOutputThreadIfNeeded();
    void StopOutputThread() noexcept;
    void OutputThreadMain();
    void FillOutputBuffer(std::int16_t* pcmOut, std::size_t frameCount);

    void StartMicCapture();
    void StopMicCapture() noexcept;
    void MicThreadMain();
    void CaptureSlotFromCurrent(bool slotB);
    void LoadDemoVoicePreset(std::string_view target, std::string_view preset);
    void StepSimulatedMic(float dtSeconds);
    void RenderDemoSamples(std::string_view preset, std::vector<float>& outPcm, std::string& outLabel) const;

    bool headless_ = false;
    std::atomic<bool> shutdown_{false};
    std::atomic<bool> micActive_{false};
    std::atomic<bool> micHardwareOpen_{false};
    std::atomic<bool> telemetryDirty_{false};

    mutable std::mutex synthMutex_;
    SynthParams synth_{};
    double synthPhase_ = 0.0;
    double bellStrikePhase_ = 0.0;
    double pluckAgeSec_ = 0.0;
    std::uint32_t noiseRng_ = 0x13579BDFu;
    std::vector<float> replayPcm_;
    std::size_t replayCursor_ = 0u;
    double replayFrac_ = 0.0;

    std::thread outputThread_;
    std::atomic<bool> outputRunning_{false};

    std::thread micThread_;
    std::atomic<bool> micThreadRunning_{false};

    mutable std::mutex captureMutex_;
    std::vector<float> micRing16k_;
    std::size_t micRingWrite_ = 0u;
    std::size_t micRingFilled_ = 0u;
    CapturedAudioAnalysis liveAnalysis_{};
    bool liveIsRealMic_ = false;
    std::string liveDemoPreset_ = "vowel_a";
    double simClockSec_ = 0.0;
    float telemetryPushAccumSec_ = 0.0f;

    RecordedSlot slotA_{};
    RecordedSlot slotB_{};
};

} // namespace enjoyclass
