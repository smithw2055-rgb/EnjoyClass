#include "StudioAudioHost.hpp"

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstring>

#ifdef _WIN32
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <mmsystem.h>
#endif

namespace enjoyclass {

namespace {

constexpr double kTwoPi = 6.28318530717958647692;
constexpr std::uint32_t kOutSampleRate = 44100u;
constexpr std::size_t kOutChunkFrames = 1024u;
constexpr std::uint32_t kInSampleRate = 16000u;
constexpr std::size_t kInChunkFrames = 512u;
constexpr std::size_t kMicRingCapacity = kInSampleRate * 2u; // 2.0 s rolling capture

double ClampD(double v, double lo, double hi) noexcept {
    return std::max(lo, std::min(hi, v));
}

std::string_view ExtractParam(std::string_view uri, std::string_view key) noexcept {
    std::size_t pos = uri.find('|');
    while (pos != std::string_view::npos) {
        const std::size_t start = pos + 1u;
        const std::size_t next = uri.find('|', start);
        const std::string_view token = (next == std::string_view::npos)
            ? uri.substr(start)
            : uri.substr(start, next - start);
        const std::size_t eq = token.find('=');
        if (eq != std::string_view::npos && token.substr(0u, eq) == key) {
            return token.substr(eq + 1u);
        }
        pos = next;
    }
    return {};
}

double ParseDoubleOr(std::string_view sv, double fallback) noexcept {
    if (sv.empty()) {
        return fallback;
    }
    std::string tmp(sv);
    char* endPtr = nullptr;
    const double val = std::strtod(tmp.c_str(), &endPtr);
    if (endPtr == tmp.c_str() || !std::isfinite(val)) {
        return fallback;
    }
    return val;
}

int ParseIntOr(std::string_view sv, int fallback) noexcept {
    if (sv.empty()) {
        return fallback;
    }
    std::string tmp(sv);
    char* endPtr = nullptr;
    const long val = std::strtol(tmp.c_str(), &endPtr, 10);
    if (endPtr == tmp.c_str()) {
        return fallback;
    }
    return static_cast<int>(val);
}

void AppendIntArray64(std::string& out, const std::array<float, 64>& arr) {
    char buf[16];
    for (std::size_t i = 0u; i < arr.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        const int scaled = static_cast<int>(std::lround(ClampD(static_cast<double>(arr[i]), -1.0, 1.0) * 100.0));
        std::snprintf(buf, sizeof(buf), "%d", scaled);
        out += buf;
    }
}

void AppendIntArray24(std::string& out, const std::array<float, 24>& arr) {
    char buf[16];
    for (std::size_t i = 0u; i < arr.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        const int scaled = static_cast<int>(std::lround(ClampD(static_cast<double>(arr[i]), 0.0, 1.0) * 100.0));
        std::snprintf(buf, sizeof(buf), "%d", scaled);
        out += buf;
    }
}

std::string FormatFixed1(double val) {
    char buf[32];
    std::snprintf(buf, sizeof(buf), "%.1f", val);
    return std::string(buf);
}

} // namespace

StudioAudioHost::StudioAudioHost(bool headless)
    : headless_(headless),
      micRing16k_(kMicRingCapacity, 0.0f) {}

StudioAudioHost::~StudioAudioHost() noexcept {
    Shutdown();
}

void StudioAudioHost::Shutdown() noexcept {
    shutdown_.store(true);
    StopMicCapture();
    StopOutputThread();
}

bool StudioAudioHost::HasSlotA() const {
    std::lock_guard<std::mutex> lock(captureMutex_);
    return slotA_.valid;
}

bool StudioAudioHost::HasSlotB() const {
    std::lock_guard<std::mutex> lock(captureMutex_);
    return slotB_.valid;
}

void StudioAudioHost::ProcessCommand(std::string_view uri, float volume) {
    if (uri.rfind("ec-audio:", 0u) != 0u) {
        return;
    }
    const std::size_t sep = uri.find('|');
    const std::string_view verb = (sep == std::string_view::npos)
        ? uri.substr(9u)
        : uri.substr(9u, sep - 9u);

    if (verb == "stop") {
        std::lock_guard<std::mutex> lock(synthMutex_);
        synth_.source = SynthSource::Off;
        return;
    }

    if (verb == "update") {
        const double freq = ClampD(ParseDoubleOr(ExtractParam(uri, "freq"), 440.0), 1.0, 60000.0);
        const double amp = ClampD(ParseDoubleOr(ExtractParam(uri, "amp"), 0.60), 0.0, 1.0);
        const double pressure = ClampD(ParseDoubleOr(ExtractParam(uri, "pressure"), 101.3), 0.0, 101.3);
        const int noiseMode = std::max(0, std::min(3, ParseIntOr(ExtractParam(uri, "noise_mode"), 0)));
        std::lock_guard<std::mutex> lock(synthMutex_);
        synth_.freqHz = freq;
        synth_.ampNorm = amp;
        synth_.pressureKpa = pressure;
        synth_.noiseMode = noiseMode;
        synth_.masterVolume = static_cast<float>(ClampD(static_cast<double>(volume), 0.0, 1.0));
        return;
    }

    if (verb == "play" || verb == "pluck") {
        const std::string_view srcStr = ExtractParam(uri, "src");
        const double freq = ClampD(ParseDoubleOr(ExtractParam(uri, "freq"), 440.0), 1.0, 60000.0);
        const double amp = ClampD(ParseDoubleOr(ExtractParam(uri, "amp"), 0.60), 0.0, 1.0);
        const double pressure = ClampD(ParseDoubleOr(ExtractParam(uri, "pressure"), 101.3), 0.0, 101.3);
        const int noiseMode = std::max(0, std::min(3, ParseIntOr(ExtractParam(uri, "noise_mode"), 0)));

        SynthSource parsed = SynthSource::Sine;
        if (srcStr == "flute") {
            parsed = SynthSource::Flute;
        } else if (srcStr == "violin") {
            parsed = SynthSource::Violin;
        } else if (srcStr == "ruler") {
            parsed = SynthSource::Ruler;
        } else if (srcStr == "noise") {
            parsed = SynthSource::Noise;
        } else if (srcStr == "bell_vacuum" || srcStr == "bell") {
            parsed = SynthSource::BellVacuum;
        } else if (srcStr == "sweep") {
            parsed = SynthSource::Sweep;
        } else {
            parsed = SynthSource::Sine;
        }

        {
            std::lock_guard<std::mutex> lock(synthMutex_);
            synth_.source = parsed;
            synth_.freqHz = freq;
            synth_.ampNorm = amp;
            synth_.pressureKpa = pressure;
            synth_.noiseMode = noiseMode;
            synth_.masterVolume = static_cast<float>(ClampD(static_cast<double>(volume), 0.0, 1.0));
            if (verb == "pluck") {
                synth_.pluckDecaySec = (parsed == SynthSource::Ruler) ? 2.40 : 0.85;
                pluckAgeSec_ = 0.0;
            } else {
                synth_.pluckDecaySec = 0.0;
            }
        }
        StartOutputThreadIfNeeded();
        return;
    }

    if (verb == "mic") {
        const std::string_view action = ExtractParam(uri, "action");
        if (action == "start" || action == "on") {
            StartMicCapture();
        } else {
            StopMicCapture();
        }
        telemetryDirty_.store(true);
        return;
    }

    if (verb == "capture") {
        const std::string_view slot = ExtractParam(uri, "slot");
        const bool isB = (slot == "B" || slot == "b" || slot == "slot_b");
        CaptureSlotFromCurrent(isB);
        telemetryDirty_.store(true);
        return;
    }

    if (verb == "demo_voice") {
        const std::string_view slot = ExtractParam(uri, "slot");
        const std::string_view preset = ExtractParam(uri, "preset");
        LoadDemoVoicePreset(slot.empty() ? "live" : slot, preset.empty() ? "vowel_a" : preset);
        telemetryDirty_.store(true);
        return;
    }

    if (verb == "replay") {
        const std::string_view slot = ExtractParam(uri, "slot");
        const bool isB = (slot == "B" || slot == "b" || slot == "slot_b");
        std::vector<float> pcmCopy;
        {
            std::lock_guard<std::mutex> lock(captureMutex_);
            const RecordedSlot& rs = isB ? slotB_ : slotA_;
            if (rs.valid && !rs.pcm16k.empty()) {
                pcmCopy = rs.pcm16k;
            }
        }
        if (!pcmCopy.empty()) {
            {
                std::lock_guard<std::mutex> lock(synthMutex_);
                replayPcm_ = std::move(pcmCopy);
                replayCursor_ = 0u;
                replayFrac_ = 0.0;
                synth_.source = isB ? SynthSource::ReplayB : SynthSource::ReplayA;
                synth_.masterVolume = static_cast<float>(ClampD(static_cast<double>(volume), 0.1, 1.0));
            }
            StartOutputThreadIfNeeded();
        }
        return;
    }
}

bool StudioAudioHost::AdvanceFrame(float dtSeconds, std::string& outTelemetryPayload) {
    if (micActive_.load() && !micHardwareOpen_.load()) {
        StepSimulatedMic(dtSeconds);
    }
    telemetryPushAccumSec_ += (dtSeconds > 0.0f ? dtSeconds : 0.016f);
    const bool dueLive = micActive_.load() && (telemetryPushAccumSec_ >= 0.045f);
    if (telemetryDirty_.exchange(false) || dueLive) {
        telemetryPushAccumSec_ = 0.0f;
        outTelemetryPayload = BuildTelemetryPayload();
        return true;
    }
    return false;
}

void StudioAudioHost::RenderDemoSamples(
    std::string_view preset,
    std::vector<float>& outPcm,
    std::string& outLabel) const {
    const std::size_t n = static_cast<std::size_t>(kInSampleRate); // 1.0 s at 16 kHz
    outPcm.resize(n);
    double freq = 260.0;
    double amp = 0.65;
    int vowel = 0;
    bool isRuler = false;

    if (preset == "soft_high") {
        freq = 440.0;
        amp = 0.36;
        vowel = 1;
        outLabel = "模拟人声·轻唱高音";
    } else if (preset == "loud_low") {
        freq = 180.0;
        amp = 0.86;
        vowel = 2;
        outLabel = "模拟人声·大声低音";
    } else if (preset == "ruler_short") {
        freq = 420.0;
        amp = 0.72;
        isRuler = true;
        outLabel = "模拟塑料尺·伸出短";
    } else if (preset == "ruler_long") {
        freq = 195.0;
        amp = 0.72;
        isRuler = true;
        outLabel = "模拟塑料尺·伸出长";
    } else {
        freq = 260.0;
        amp = 0.65;
        vowel = 0;
        outLabel = "模拟人声·发“啊”音";
    }

    for (std::size_t i = 0u; i < n; ++i) {
        const double tSec = static_cast<double>(i) / static_cast<double>(kInSampleRate);
        // Gentle natural fade-in/out envelope
        double env = 1.0;
        if (i < 400u) {
            env = static_cast<double>(i) / 400.0;
        } else if (i + 400u > n) {
            env = static_cast<double>(n - i) / 400.0;
        }
        if (isRuler) {
            env *= std::exp(-tSec * 1.6);
            outPcm[i] = static_cast<float>(
                AcousticsEngine::EvaluateWaveform(tSec, freq, amp * env, WaveformType::Ruler));
        } else {
            outPcm[i] = static_cast<float>(
                AcousticsEngine::EvaluateVoiceFormant(tSec, freq, amp * env, vowel));
        }
    }
}

void StudioAudioHost::LoadDemoVoicePreset(std::string_view target, std::string_view preset) {
    std::vector<float> pcm;
    std::string label;
    RenderDemoSamples(preset, pcm, label);
    const std::size_t analyzeOffset = std::min<std::size_t>(pcm.size() / 4u, 2000u);
    const std::size_t analyzeCount = std::min<std::size_t>(pcm.size() - analyzeOffset, 1024u);
    const CapturedAudioAnalysis an = AcousticsEngine::AnalyzePcmFrame(
        pcm.data() + analyzeOffset, analyzeCount, static_cast<double>(kInSampleRate));

    std::lock_guard<std::mutex> lock(captureMutex_);
    if (target == "A" || target == "a" || target == "slot_a") {
        slotA_.valid = true;
        slotA_.isRealMic = false;
        slotA_.label = label;
        slotA_.pcm16k = std::move(pcm);
        slotA_.analysis = an;
    } else if (target == "B" || target == "b" || target == "slot_b") {
        slotB_.valid = true;
        slotB_.isRealMic = false;
        slotB_.label = label;
        slotB_.pcm16k = std::move(pcm);
        slotB_.analysis = an;
    } else {
        liveDemoPreset_ = std::string(preset);
        liveIsRealMic_ = false;
        liveAnalysis_ = an;
    }
}

void StudioAudioHost::StepSimulatedMic(float dtSeconds) {
    simClockSec_ += (dtSeconds > 0.0f ? static_cast<double>(dtSeconds) : 0.016);
    std::array<float, 640> frame{};
    double baseFreq = 260.0;
    double amp = 0.65;
    int vowel = 0;
    {
        std::lock_guard<std::mutex> lock(captureMutex_);
        if (liveDemoPreset_ == "soft_high") {
            baseFreq = 440.0;
            amp = 0.36;
            vowel = 1;
        } else if (liveDemoPreset_ == "loud_low") {
            baseFreq = 180.0;
            amp = 0.85;
            vowel = 2;
        }
    }
    // Slight realistic vocal vibrato (±1.5%)
    const double fLive = baseFreq * (1.0 + 0.015 * std::sin(kTwoPi * 4.5 * simClockSec_));
    for (std::size_t i = 0u; i < frame.size(); ++i) {
        const double tSec = simClockSec_ + static_cast<double>(i) / static_cast<double>(kInSampleRate);
        frame[i] = static_cast<float>(AcousticsEngine::EvaluateVoiceFormant(tSec, fLive, amp, vowel));
    }
    const CapturedAudioAnalysis an = AcousticsEngine::AnalyzePcmFrame(
        frame.data(), frame.size(), static_cast<double>(kInSampleRate));
    std::lock_guard<std::mutex> lock(captureMutex_);
    liveIsRealMic_ = false;
    liveAnalysis_ = an;
}

void StudioAudioHost::CaptureSlotFromCurrent(bool slotB) {
    std::lock_guard<std::mutex> lock(captureMutex_);
    RecordedSlot& dst = slotB ? slotB_ : slotA_;
    if (micHardwareOpen_.load() && micRingFilled_ >= 1024u) {
        const std::size_t take = std::min<std::size_t>(micRingFilled_, static_cast<std::size_t>(kInSampleRate) * 3u / 2u);
        dst.pcm16k.resize(take);
        const std::size_t startIdx = (micRingWrite_ + kMicRingCapacity - take) % kMicRingCapacity;
        for (std::size_t i = 0u; i < take; ++i) {
            dst.pcm16k[i] = micRing16k_[(startIdx + i) % kMicRingCapacity];
        }
        const std::size_t tailN = std::min<std::size_t>(take, 1024u);
        dst.analysis = AcousticsEngine::AnalyzePcmFrame(
            dst.pcm16k.data() + (take - tailN), tailN, static_cast<double>(kInSampleRate));
        dst.valid = true;
        dst.isRealMic = true;
        dst.label = slotB ? "实采人声 B" : "实采人声 A";
    } else {
        // Graceful deterministic demo capture when no mic hardware is open (explicitly labeled)
        const std::string_view preset = slotB ? "loud_low" : "soft_high";
        std::vector<float> pcm;
        std::string label;
        RenderDemoSamples(preset, pcm, label);
        const std::size_t offset = std::min<std::size_t>(pcm.size() / 4u, 2000u);
        const std::size_t count = std::min<std::size_t>(pcm.size() - offset, 1024u);
        dst.analysis = AcousticsEngine::AnalyzePcmFrame(
            pcm.data() + offset, count, static_cast<double>(kInSampleRate));
        dst.pcm16k = std::move(pcm);
        dst.valid = true;
        dst.isRealMic = false;
        dst.label = label;
    }
}

std::string StudioAudioHost::BuildTelemetryPayload() const {
    std::lock_guard<std::mutex> lock(captureMutex_);
    std::string out;
    out.reserve(1024u);

    const char* srcTag = !micActive_.load()
        ? (slotA_.valid || slotB_.valid ? (slotA_.isRealMic || slotB_.isRealMic ? "mic" : "sim") : "off")
        : (liveIsRealMic_ ? "mic" : "sim");

    out += srcTag;
    out.push_back('|');
    out += micActive_.load() ? "1" : "0";
    out.push_back('|');
    out += slotA_.valid ? "1" : "0";
    out.push_back('|');
    out += slotB_.valid ? "1" : "0";
    out.push_back('|');
    out += FormatFixed1(liveAnalysis_.pitchHz);
    out.push_back('|');
    out += FormatFixed1(liveAnalysis_.rmsAmp * 100.0);
    out.push_back('|');
    out += FormatFixed1(liveAnalysis_.approxDb);
    out.push_back('|');
    out += liveAnalysis_.voiced ? "1" : "0";
    out.push_back('|');
    AppendIntArray64(out, liveAnalysis_.lockedWave);
    out.push_back('|');
    AppendIntArray24(out, liveAnalysis_.spectrum24);
    out.push_back('|');
    out += FormatFixed1(slotA_.analysis.pitchHz);
    out.push_back('|');
    out += FormatFixed1(slotA_.analysis.rmsAmp * 100.0);
    out.push_back('|');
    out += FormatFixed1(slotA_.analysis.approxDb);
    out.push_back('|');
    AppendIntArray64(out, slotA_.analysis.lockedWave);
    out.push_back('|');
    out += FormatFixed1(slotB_.analysis.pitchHz);
    out.push_back('|');
    out += FormatFixed1(slotB_.analysis.rmsAmp * 100.0);
    out.push_back('|');
    out += FormatFixed1(slotB_.analysis.approxDb);
    out.push_back('|');
    AppendIntArray64(out, slotB_.analysis.lockedWave);
    out.push_back('|');

    // Quantitative comparison summary
    if (slotA_.valid && slotB_.valid) {
        const VoiceComparisonMetrics cmp = AcousticsEngine::CompareCaptures(slotA_.analysis, slotB_.analysis);
        std::string pitchCmp = cmp.higherPitchIndex == 1
            ? "A音调更高"
            : (cmp.higherPitchIndex == 2 ? "B音调更高" : "A/B音调相近");
        std::string loudCmp = cmp.louderIndex == 1
            ? "A响度更大"
            : (cmp.louderIndex == 2 ? "B响度更大" : "A/B响度相近");
        const int simPct = static_cast<int>(std::lround(std::fabs(cmp.waveformCorrelation) * 100.0));
        out += pitchCmp + " · " + loudCmp + " · 波形相似度 " + std::to_string(simPct) + "%";
    } else if (micActive_.load()) {
        out += liveIsRealMic_
            ? (liveAnalysis_.voiced ? "实采人声已锁相，可对比同频音叉波形差异" : "麦克风监听中，请发“啊——”长音或拨动钢尺")
            : "演示模式(未检测到麦克风)：对比人声与同频纯音叉波形";
    } else {
        out += "点击“麦克风采集”或“录人声A/B”开启虚实波形对比";
    }
    return out;
}

void StudioAudioHost::FillOutputBuffer(std::int16_t* pcmOut, std::size_t frameCount) {
    std::lock_guard<std::mutex> lock(synthMutex_);
    if (synth_.source == SynthSource::Off) {
        std::memset(pcmOut, 0, frameCount * sizeof(std::int16_t));
        return;
    }

    if (synth_.source == SynthSource::ReplayA || synth_.source == SynthSource::ReplayB) {
        const double step = static_cast<double>(kInSampleRate) / static_cast<double>(kOutSampleRate);
        const double gain = 0.65 * static_cast<double>(synth_.masterVolume);
        for (std::size_t i = 0u; i < frameCount; ++i) {
            if (replayCursor_ + 1u >= replayPcm_.size()) {
                pcmOut[i] = 0;
                synth_.source = SynthSource::Off;
                continue;
            }
            const double s0 = static_cast<double>(replayPcm_[replayCursor_]);
            const double s1 = static_cast<double>(replayPcm_[replayCursor_ + 1u]);
            const double sample = (s0 + (s1 - s0) * replayFrac_) * gain;
            pcmOut[i] = static_cast<std::int16_t>(ClampD(sample, -0.95, 0.95) * 30000.0);
            replayFrac_ += step;
            while (replayFrac_ >= 1.0) {
                replayFrac_ -= 1.0;
                ++replayCursor_;
            }
        }
        return;
    }

    const double dt = 1.0 / static_cast<double>(kOutSampleRate);
    // Keep ear-safe headroom (max ~0.38 full-scale)
    const double baseGain = 0.36 * static_cast<double>(synth_.masterVolume);

    for (std::size_t i = 0u; i < frameCount; ++i) {
        double sample = 0.0;
        double env = 1.0;

        if (synth_.pluckDecaySec > 0.0) {
            pluckAgeSec_ += dt;
            if (pluckAgeSec_ >= synth_.pluckDecaySec) {
                synth_.source = SynthSource::Off;
                pcmOut[i] = 0;
                continue;
            }
            const double attack = ClampD(pluckAgeSec_ / 0.008, 0.0, 1.0);
            const double tailStart = std::max(0.0, synth_.pluckDecaySec - 0.15);
            const double tailFade = (pluckAgeSec_ > tailStart)
                ? ClampD((synth_.pluckDecaySec - pluckAgeSec_) / 0.15, 0.0, 1.0)
                : 1.0;
            env = attack * std::exp(-pluckAgeSec_ * (3.6 / synth_.pluckDecaySec)) * tailFade;
        }

        if (synth_.source == SynthSource::Sweep) {
            // Physics invariant: inaudible (<20 Hz infrasound or >20 kHz ultrasound) outputs silence
            if (synth_.freqHz < 20.0 || synth_.freqHz > 18500.0) {
                sample = 0.0;
            } else {
                synthPhase_ += kTwoPi * synth_.freqHz * dt;
                if (synthPhase_ >= kTwoPi) {
                    synthPhase_ = std::fmod(synthPhase_, kTwoPi);
                }
                sample = synth_.ampNorm * std::sin(synthPhase_);
            }
        } else if (synth_.source == SynthSource::BellVacuum) {
            // Electric bell striker vibrates continuously (~16 Hz strike), audible gain tracks vacuum pressure!
            const double audibleDb = AcousticsEngine::ComputeBellJarAudibleDb(synth_.pressureKpa * 1000.0, 75.0);
            const double vacGain = ClampD(audibleDb / 75.0, 0.0, 1.0);
            bellStrikePhase_ += kTwoPi * 16.0 * dt;
            if (bellStrikePhase_ >= kTwoPi) {
                bellStrikePhase_ -= kTwoPi;
            }
            const double pulse = 0.35 + 0.65 * std::pow(0.5 + 0.5 * std::sin(bellStrikePhase_), 3.0);
            synthPhase_ += kTwoPi * 920.0 * dt;
            if (synthPhase_ >= kTwoPi) {
                synthPhase_ = std::fmod(synthPhase_, kTwoPi);
            }
            const double bell =
                0.55 * std::sin(synthPhase_) +
                0.28 * std::sin(2.41 * synthPhase_) +
                0.17 * std::sin(3.87 * synthPhase_);
            sample = bell * pulse * vacGain * synth_.ampNorm;
        } else if (synth_.source == SynthSource::Noise) {
            // Fast xorshift32 white noise + 3-stage control attenuation (0 / -6 / -10 / -15 dB)
            noiseRng_ ^= (noiseRng_ << 13u);
            noiseRng_ ^= (noiseRng_ >> 17u);
            noiseRng_ ^= (noiseRng_ << 5u);
            const double white = (static_cast<double>(noiseRng_ & 0xFFFFu) / 32768.0) - 1.0;
            const double attenDb = synth_.noiseMode == 1 ? 6.0 : (synth_.noiseMode == 2 ? 10.0 : (synth_.noiseMode == 3 ? 15.0 : 0.0));
            const double gainDb = std::pow(10.0, -attenDb / 20.0);
            sample = white * 0.55 * synth_.ampNorm * gainDb;
        } else {
            const double f = ClampD(synth_.freqHz, 60.0, 4000.0);
            synthPhase_ += kTwoPi * f * dt;
            if (synthPhase_ >= kTwoPi) {
                synthPhase_ = std::fmod(synthPhase_, kTwoPi);
            }
            const double th = synthPhase_;
            if (synth_.source == SynthSource::Flute) {
                sample = 0.78 * std::sin(th) + 0.28 * std::sin(2.0 * th) + 0.10 * std::sin(3.0 * th);
            } else if (synth_.source == SynthSource::Violin) {
                sample = 0.65 * std::sin(th) - 0.32 * std::sin(2.0 * th) + 0.21 * std::sin(3.0 * th) - 0.14 * std::sin(4.0 * th);
            } else if (synth_.source == SynthSource::Ruler) {
                if (synth_.pluckDecaySec > 0.0) {
                    const double h2 = std::exp(-pluckAgeSec_ * 1.00);
                    const double h3 = std::exp(-pluckAgeSec_ * 2.10);
                    const double h5 = std::exp(-pluckAgeSec_ * 3.50);
                    sample = ClampD(
                        0.62 * std::sin(th) +
                        0.26 * h2 * std::sin(2.0 * th + 0.35) +
                        0.16 * h3 * std::sin(3.0 * th - 0.55) +
                        0.11 * h5 * std::sin(5.0 * th + 0.85),
                        -1.0, 1.0);
                } else {
                    sample = ClampD(
                        0.62 * std::sin(th) +
                        0.26 * std::sin(2.0 * th + 0.35) +
                        0.16 * std::sin(3.0 * th - 0.55) +
                        0.11 * std::sin(5.0 * th + 0.85),
                        -1.0, 1.0);
                }
            } else {
                sample = std::sin(th);
            }
            sample *= synth_.ampNorm * env;
        }

        pcmOut[i] = static_cast<std::int16_t>(ClampD(sample * baseGain, -0.95, 0.95) * 32000.0);
    }
}

void StudioAudioHost::StartOutputThreadIfNeeded() {
    if (headless_ || shutdown_.load()) {
        return;
    }
    bool expected = false;
    if (!outputRunning_.compare_exchange_strong(expected, true)) {
        return;
    }
    outputThread_ = std::thread(&StudioAudioHost::OutputThreadMain, this);
}

void StudioAudioHost::StopOutputThread() noexcept {
    outputRunning_.store(false);
    if (outputThread_.joinable()) {
        outputThread_.join();
    }
}

void StudioAudioHost::OutputThreadMain() {
#ifdef _WIN32
    WAVEFORMATEX wf{};
    wf.wFormatTag = WAVE_FORMAT_PCM;
    wf.nChannels = 1;
    wf.nSamplesPerSec = kOutSampleRate;
    wf.wBitsPerSample = 16;
    wf.nBlockAlign = static_cast<WORD>((wf.nChannels * wf.wBitsPerSample) / 8);
    wf.nAvgBytesPerSec = wf.nSamplesPerSec * wf.nBlockAlign;

    HWAVEOUT hOut = nullptr;
    if (waveOutOpen(&hOut, WAVE_MAPPER, &wf, 0, 0, CALLBACK_NULL) != MMSYSERR_NOERROR) {
        outputRunning_.store(false);
        return;
    }

    constexpr std::size_t kBufCount = 3u;
    std::array<std::vector<std::int16_t>, kBufCount> bufs;
    std::array<WAVEHDR, kBufCount> hdrs{};
    for (std::size_t i = 0u; i < kBufCount; ++i) {
        bufs[i].assign(kOutChunkFrames, 0);
        hdrs[i].lpData = reinterpret_cast<LPSTR>(bufs[i].data());
        hdrs[i].dwBufferLength = static_cast<DWORD>(bufs[i].size() * sizeof(std::int16_t));
        waveOutPrepareHeader(hOut, &hdrs[i], sizeof(WAVEHDR));
        FillOutputBuffer(bufs[i].data(), kOutChunkFrames);
        waveOutWrite(hOut, &hdrs[i], sizeof(WAVEHDR));
    }

    while (outputRunning_.load() && !shutdown_.load()) {
        bool wroteAny = false;
        for (std::size_t i = 0u; i < kBufCount; ++i) {
            if ((hdrs[i].dwFlags & WHDR_DONE) != 0u) {
                FillOutputBuffer(bufs[i].data(), kOutChunkFrames);
                waveOutWrite(hOut, &hdrs[i], sizeof(WAVEHDR));
                wroteAny = true;
            }
        }
        if (!wroteAny) {
            std::this_thread::sleep_for(std::chrono::milliseconds(6));
        }
    }

    waveOutReset(hOut);
    for (std::size_t i = 0u; i < kBufCount; ++i) {
        waveOutUnprepareHeader(hOut, &hdrs[i], sizeof(WAVEHDR));
    }
    waveOutClose(hOut);
#endif
    outputRunning_.store(false);
}

void StudioAudioHost::StartMicCapture() {
    if (micActive_.exchange(true)) {
        return;
    }
    if (headless_ || shutdown_.load()) {
        micHardwareOpen_.store(false);
        StepSimulatedMic(0.016f);
        return;
    }
    if (!micThreadRunning_.exchange(true)) {
        micThread_ = std::thread(&StudioAudioHost::MicThreadMain, this);
    }
}

void StudioAudioHost::StopMicCapture() noexcept {
    micActive_.store(false);
    micHardwareOpen_.store(false);
    if (micThread_.joinable()) {
        micThread_.join();
    }
    micThreadRunning_.store(false);
}

void StudioAudioHost::MicThreadMain() {
#ifdef _WIN32
    WAVEFORMATEX wf{};
    wf.wFormatTag = WAVE_FORMAT_PCM;
    wf.nChannels = 1;
    wf.nSamplesPerSec = kInSampleRate;
    wf.wBitsPerSample = 16;
    wf.nBlockAlign = static_cast<WORD>((wf.nChannels * wf.wBitsPerSample) / 8);
    wf.nAvgBytesPerSec = wf.nSamplesPerSec * wf.nBlockAlign;

    HWAVEIN hIn = nullptr;
    if (waveInOpen(&hIn, WAVE_MAPPER, &wf, 0, 0, CALLBACK_NULL) != MMSYSERR_NOERROR) {
        // No microphone hardware or permission denied -> fall back seamlessly to simulated vocal demo.
        micHardwareOpen_.store(false);
        micThreadRunning_.store(false);
        return;
    }

    micHardwareOpen_.store(true);
    constexpr std::size_t kBufCount = 4u;
    std::array<std::vector<std::int16_t>, kBufCount> bufs;
    std::array<WAVEHDR, kBufCount> hdrs{};
    for (std::size_t i = 0u; i < kBufCount; ++i) {
        bufs[i].assign(kInChunkFrames, 0);
        hdrs[i].lpData = reinterpret_cast<LPSTR>(bufs[i].data());
        hdrs[i].dwBufferLength = static_cast<DWORD>(bufs[i].size() * sizeof(std::int16_t));
        waveInPrepareHeader(hIn, &hdrs[i], sizeof(WAVEHDR));
        waveInAddBuffer(hIn, &hdrs[i], sizeof(WAVEHDR));
    }
    waveInStart(hIn);

    std::vector<float> analysisWindow(1024u, 0.0f);
    while (micActive_.load() && !shutdown_.load()) {
        bool gotData = false;
        for (std::size_t i = 0u; i < kBufCount; ++i) {
            if ((hdrs[i].dwFlags & WHDR_DONE) != 0u) {
                const std::size_t samplesRead = static_cast<std::size_t>(hdrs[i].dwBytesRecorded) / sizeof(std::int16_t);
                if (samplesRead > 0u) {
                    std::lock_guard<std::mutex> lock(captureMutex_);
                    for (std::size_t k = 0u; k < samplesRead; ++k) {
                        const float norm = static_cast<float>(bufs[i][k]) / 32768.0f;
                        micRing16k_[micRingWrite_] = norm;
                        micRingWrite_ = (micRingWrite_ + 1u) % kMicRingCapacity;
                        if (micRingFilled_ < kMicRingCapacity) {
                            ++micRingFilled_;
                        }
                    }
                    if (micRingFilled_ >= analysisWindow.size()) {
                        const std::size_t startIdx = (micRingWrite_ + kMicRingCapacity - analysisWindow.size()) % kMicRingCapacity;
                        for (std::size_t k = 0u; k < analysisWindow.size(); ++k) {
                            analysisWindow[k] = micRing16k_[(startIdx + k) % kMicRingCapacity];
                        }
                        liveAnalysis_ = AcousticsEngine::AnalyzePcmFrame(
                            analysisWindow.data(), analysisWindow.size(), static_cast<double>(kInSampleRate));
                        liveIsRealMic_ = true;
                        telemetryDirty_.store(true);
                    }
                    gotData = true;
                }
                hdrs[i].dwFlags &= ~WHDR_DONE;
                waveInAddBuffer(hIn, &hdrs[i], sizeof(WAVEHDR));
            }
        }
        if (!gotData) {
            std::this_thread::sleep_for(std::chrono::milliseconds(8));
        }
    }

    waveInStop(hIn);
    waveInReset(hIn);
    for (std::size_t i = 0u; i < kBufCount; ++i) {
        waveInUnprepareHeader(hIn, &hdrs[i], sizeof(WAVEHDR));
    }
    waveInClose(hIn);
#endif
    micHardwareOpen_.store(false);
    micThreadRunning_.store(false);
}

} // namespace enjoyclass
