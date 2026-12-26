#include "enjoyclass/AcousticsEngine.hpp"

#include <algorithm>
#include <cmath>

namespace enjoyclass {

namespace {

constexpr double kTwoPi = 6.28318530717958647692;
constexpr double kMinFreqHz = 1.0;
constexpr double kMaxFreqHz = 100000.0;
constexpr double kHumanEchoThresholdSec = 0.1;

double Clamp(double value, double lo, double hi) noexcept {
    return std::max(lo, std::min(hi, value));
}

std::string_view WaveformName(WaveformType type) noexcept {
    switch (type) {
        case WaveformType::Sine: return "sine";
        case WaveformType::Flute: return "flute";
        case WaveformType::Violin: return "violin";
        case WaveformType::Noise: return "noise";
        case WaveformType::Ruler: return "ruler";
        case WaveformType::VoiceVowel: return "voice";
    }
    return "sine";
}

bool ParseWaveform(std::string_view name, WaveformType& out) noexcept {
    if (name == "sine") {
        out = WaveformType::Sine;
        return true;
    }
    if (name == "flute") {
        out = WaveformType::Flute;
        return true;
    }
    if (name == "violin") {
        out = WaveformType::Violin;
        return true;
    }
    if (name == "noise") {
        out = WaveformType::Noise;
        return true;
    }
    if (name == "ruler") {
        out = WaveformType::Ruler;
        return true;
    }
    if (name == "voice" || name == "voice_vowel") {
        out = WaveformType::VoiceVowel;
        return true;
    }
    return false;
}

std::string_view MediumName(AcousticMedium medium) noexcept {
    switch (medium) {
        case AcousticMedium::Air: return "air";
        case AcousticMedium::Water: return "water";
        case AcousticMedium::Steel: return "steel";
        case AcousticMedium::Vacuum: return "vacuum";
    }
    return "air";
}

bool ParseMedium(std::string_view name, AcousticMedium& out) noexcept {
    if (name == "air") {
        out = AcousticMedium::Air;
        return true;
    }
    if (name == "water") {
        out = AcousticMedium::Water;
        return true;
    }
    if (name == "steel") {
        out = AcousticMedium::Steel;
        return true;
    }
    if (name == "vacuum") {
        out = AcousticMedium::Vacuum;
        return true;
    }
    return false;
}

} // namespace

AcousticsEngine::AcousticsEngine(AcousticsLabMode mode) : labMode_(mode) {
    Reset();
}

std::string_view AcousticsEngine::LabId() const noexcept {
    return (labMode_ == AcousticsLabMode::EchoVacuum)
        ? "ch01_echo_vacuum"
        : "ch01_oscilloscope";
}

void AcousticsEngine::Reset() {
    channelA_ = AcousticChannelConfig{220.0, 0.88, WaveformType::Sine};
    channelB_ = AcousticChannelConfig{660.0, 0.25, WaveformType::Sine};
    timebaseFrozen_ = false;
    micLive_ = false;
    medium_ = AcousticMedium::Air;
    temperatureC_ = 15.0;
    forkStoppedMs_ = 0.0;
    wallDistM_ = 34.0;
    bellJarPressurePa_ = kStdAtmPressurePa;
    freqChanged_ = false;
    ampChanged_ = false;
    voiceSlotACaptured_ = false;
    voiceSlotBCaptured_ = false;

    sessionSnapshot_.ResetSession();
    sessionSnapshot_.chapterId = std::string(ChapterId());
    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildAcousticsState();
}

void AcousticsEngine::SetLabMode(AcousticsLabMode mode) noexcept {
    labMode_ = mode;
    sessionSnapshot_.labId = std::string(LabId());
}

void AcousticsEngine::ConfigureChannelA(double freqHz, double ampNorm, WaveformType timbre) noexcept {
    channelA_.freqHz = Clamp(freqHz, kMinFreqHz, kMaxFreqHz);
    channelA_.ampNorm = Clamp(ampNorm, 0.0, 1.0);
    channelA_.timbre = timbre;
}

void AcousticsEngine::ConfigureChannelB(double freqHz, double ampNorm, WaveformType timbre) noexcept {
    channelB_.freqHz = Clamp(freqHz, kMinFreqHz, kMaxFreqHz);
    channelB_.ampNorm = Clamp(ampNorm, 0.0, 1.0);
    channelB_.timbre = timbre;
}

void AcousticsEngine::ConfigureMedium(AcousticMedium medium, double temperatureC) noexcept {
    medium_ = medium;
    temperatureC_ = Clamp(temperatureC, -50.0, 100.0);
}

void AcousticsEngine::ConfigureEchoVacuum(
    double forkStoppedMs,
    double wallDistM,
    double bellJarPressurePa) noexcept {
    forkStoppedMs_ = std::max(0.0, forkStoppedMs);
    wallDistM_ = std::max(0.0, wallDistM);
    bellJarPressurePa_ = Clamp(bellJarPressurePa, 0.0, kStdAtmPressurePa);
}

double AcousticsEngine::EvaluateWaveform(
    double timeSec,
    double freqHz,
    double ampNorm,
    WaveformType timbre,
    double phaseRad) noexcept {
    const double f = Clamp(freqHz, kMinFreqHz, kMaxFreqHz);
    const double a = Clamp(ampNorm, 0.0, 1.0);
    const double theta = kTwoPi * f * timeSec - phaseRad;

    switch (timbre) {
        case WaveformType::Sine:
            return a * std::sin(theta);
        case WaveformType::Flute:
            return a * (0.78 * std::sin(theta) +
                        0.28 * std::sin(2.0 * theta) +
                        0.10 * std::sin(3.0 * theta));
        case WaveformType::Violin:
            return a * (0.65 * std::sin(theta) -
                        0.32 * std::sin(2.0 * theta) +
                        0.21 * std::sin(3.0 * theta) -
                        0.14 * std::sin(4.0 * theta));
        case WaveformType::Noise: {
            // Deterministic inharmonic sum so noise waveform is visibly irregular & repeatable.
            const double raw =
                0.34 * std::sin(1.7320508 * theta + 0.7) +
                0.28 * std::sin(3.1415926 * theta + 1.9) +
                0.22 * std::sin(5.6568542 * theta + 3.1) +
                0.16 * std::sin(9.1651513 * theta + 0.3);
            return a * raw;
        }
        case WaveformType::Ruler: {
            // Plucked elastic bar: strong fundamental + bright 2nd/3rd/5th overtones.
            const double raw =
                0.62 * std::sin(theta) +
                0.26 * std::sin(2.0 * theta + 0.35) +
                0.16 * std::sin(3.0 * theta - 0.55) +
                0.11 * std::sin(5.0 * theta + 0.85);
            return a * Clamp(raw, -1.0, 1.0);
        }
        case WaveformType::VoiceVowel:
            return EvaluateVoiceFormant(timeSec, f, a, 0, phaseRad);
    }
    return a * std::sin(theta);
}

double AcousticsEngine::EvaluateVoiceFormant(
    double timeSec,
    double freqHz,
    double ampNorm,
    int vowelKind,
    double phaseRad) noexcept {
    const double f = Clamp(freqHz, kMinFreqHz, kMaxFreqHz);
    const double a = Clamp(ampNorm, 0.0, 1.0);
    const double theta = kTwoPi * f * timeSec - phaseRad;

    double raw = 0.0;
    if (vowelKind == 1) {
        // High bright vowel /i/: clear fundamental + strong 3rd/5th formant cluster
        raw = 0.52 * std::sin(theta) +
              0.16 * std::sin(2.0 * theta + 0.40) +
              0.28 * std::sin(3.0 * theta - 0.25) +
              0.18 * std::sin(5.0 * theta + 0.65) +
              0.09 * std::sin(6.0 * theta - 0.45);
    } else if (vowelKind == 2) {
        // Warm deep vowel /u/: dominant 1st/2nd harmonics with gentle 3rd
        raw = 0.72 * std::sin(theta) +
              0.30 * std::sin(2.0 * theta - 0.35) +
              0.11 * std::sin(3.0 * theta + 0.50) +
              0.05 * std::sin(4.0 * theta);
    } else {
        // Open vowel /a/: glottal pulse with distinct 1st/2nd/3rd/4th formants
        raw = 0.50 * std::sin(theta) +
              0.36 * std::sin(2.0 * theta + 0.45) +
              0.26 * std::sin(3.0 * theta - 0.30) +
              0.16 * std::sin(4.0 * theta + 0.80) +
              0.08 * std::sin(5.0 * theta - 0.55);
    }
    return a * Clamp(raw, -1.0, 1.0);
}

CapturedAudioAnalysis AcousticsEngine::AnalyzePcmFrame(
    const float* samples,
    std::size_t count,
    double sampleRateHz) noexcept {
    CapturedAudioAnalysis out{};
    if (samples == nullptr || count < 64u || sampleRateHz < 2000.0) {
        return out;
    }

    // 1. Remove DC offset and compute RMS / Peak / relative dB.
    double mean = 0.0;
    for (std::size_t i = 0u; i < count; ++i) {
        mean += static_cast<double>(samples[i]);
    }
    mean /= static_cast<double>(count);

    double sumSq = 0.0;
    double peak = 0.0;
    for (std::size_t i = 0u; i < count; ++i) {
        const double v = static_cast<double>(samples[i]) - mean;
        sumSq += v * v;
        const double av = std::fabs(v);
        if (av > peak) {
            peak = av;
        }
    }
    const double rms = std::sqrt(sumSq / static_cast<double>(count));
    out.rmsAmp = Clamp(rms, 0.0, 1.0);
    out.peakAmp = Clamp(peak, 0.0, 1.0);
    if (rms > 1e-5) {
        out.approxDb = Clamp(32.0 + 20.0 * std::log10(rms / 0.004), 0.0, 96.0);
    }

    // 2. Normalized autocorrelation pitch estimator in [70 Hz, 1200 Hz].
    const std::size_t minLag = std::max<std::size_t>(4u, static_cast<std::size_t>(sampleRateHz / 1200.0));
    const std::size_t maxLag = std::min<std::size_t>(count / 2u, static_cast<std::size_t>(sampleRateHz / 70.0));
    if (rms >= 0.012 && maxLag > minLag + 2u) {
        const std::size_t corrWindow = count - maxLag;
        double bestCorr = 0.0;
        std::size_t bestLag = 0u;
        double prevCorr = 0.0;
        double bestLeft = 0.0;
        double bestRight = 0.0;
        bool seekingDip = true;

        std::vector<double> corrBuf(maxLag + 1u, 0.0);
        for (std::size_t lag = minLag; lag <= maxLag; ++lag) {
            double num = 0.0;
            double e0 = 0.0;
            double e1 = 0.0;
            for (std::size_t i = 0u; i < corrWindow; ++i) {
                const double a = static_cast<double>(samples[i]) - mean;
                const double b = static_cast<double>(samples[i + lag]) - mean;
                num += a * b;
                e0 += a * a;
                e1 += b * b;
            }
            const double denom = std::sqrt(e0 * e1);
            const double c = (denom > 1e-12) ? (num / denom) : 0.0;
            corrBuf[lag] = c;
            if (seekingDip && c < 0.25) {
                seekingDip = false;
            }
            if (!seekingDip && c > bestCorr) {
                bestCorr = c;
                bestLag = lag;
            }
            prevCorr = c;
        }
        (void)prevCorr;

        // Prefer the earliest strong harmonic peak (fundamental, avoiding subharmonic octave lock)
        if (bestLag > minLag && bestCorr >= 0.42) {
            const double threshold = bestCorr * 0.88;
            for (std::size_t lag = minLag + 1u; lag + 1u <= maxLag; ++lag) {
                if (corrBuf[lag] >= threshold &&
                    corrBuf[lag] >= corrBuf[lag - 1u] &&
                    corrBuf[lag] >= corrBuf[lag + 1u]) {
                    bestLag = lag;
                    bestCorr = corrBuf[lag];
                    break;
                }
            }
            bestLeft = corrBuf[bestLag - 1u];
            bestRight = (bestLag + 1u <= maxLag) ? corrBuf[bestLag + 1u] : corrBuf[bestLag];
            const double denom = 2.0 * (bestLeft - 2.0 * bestCorr + bestRight);
            double refinedLag = static_cast<double>(bestLag);
            if (std::fabs(denom) > 1e-9) {
                const double delta = Clamp((bestLeft - bestRight) / denom, -0.5, 0.5);
                refinedLag += delta;
            }
            out.pitchHz = Clamp(sampleRateHz / std::max(1.0, refinedLag), 70.0, 1200.0);
            out.voiced = true;
        }
    }

    // 3. Rising zero-crossing trigger for stable 10 ms oscilloscope lock (64 points).
    const std::size_t windowSamples = std::max<std::size_t>(
        16u, std::min<std::size_t>(count - 1u, static_cast<std::size_t>(std::round(sampleRateHz * 0.010))));
    const std::size_t maxTrigger = (count > windowSamples + 2u) ? (count - windowSamples - 1u) : 0u;
    std::size_t triggerIdx = 0u;
    for (std::size_t i = 1u; i <= maxTrigger; ++i) {
        const double prev = static_cast<double>(samples[i - 1u]) - mean;
        const double curr = static_cast<double>(samples[i]) - mean;
        if (prev <= 0.0 && curr > 0.0) {
            triggerIdx = i;
            break;
        }
    }
    const double normScale = (peak > 0.02) ? (1.0 / std::max(peak, 0.15)) : 1.0;
    for (std::size_t k = 0u; k < out.lockedWave.size(); ++k) {
        const double pos = static_cast<double>(triggerIdx) +
            (static_cast<double>(k) / static_cast<double>(out.lockedWave.size() - 1u)) *
            static_cast<double>(windowSamples);
        const std::size_t idx0 = std::min<std::size_t>(count - 1u, static_cast<std::size_t>(pos));
        const std::size_t idx1 = std::min<std::size_t>(count - 1u, idx0 + 1u);
        const double frac = pos - static_cast<double>(idx0);
        const double s0 = static_cast<double>(samples[idx0]) - mean;
        const double s1 = static_cast<double>(samples[idx1]) - mean;
        const double interp = s0 + (s1 - s0) * frac;
        out.lockedWave[k] = static_cast<float>(Clamp(interp * normScale, -1.0, 1.0));
    }

    // 4. 24-bin real DFT spectrum across 100 Hz .. 2400 Hz (100 Hz per bin).
    const std::size_t dftN = std::min<std::size_t>(count, 512u);
    double maxMag = 1e-6;
    std::array<double, 24> rawBins{};
    for (std::size_t b = 0u; b < rawBins.size(); ++b) {
        const double binFreq = 100.0 * static_cast<double>(b + 1u);
        const double omega = kTwoPi * binFreq / sampleRateHz;
        double re = 0.0;
        double im = 0.0;
        for (std::size_t n = 0u; n < dftN; ++n) {
            const double w = 0.5 - 0.5 * std::cos(kTwoPi * static_cast<double>(n) / static_cast<double>(dftN - 1u));
            const double x = (static_cast<double>(samples[n]) - mean) * w;
            const double ang = omega * static_cast<double>(n);
            re += x * std::cos(ang);
            im -= x * std::sin(ang);
        }
        const double mag = std::sqrt(re * re + im * im) / static_cast<double>(dftN);
        rawBins[b] = mag;
        if (mag > maxMag) {
            maxMag = mag;
        }
    }
    const double ampGate = Clamp(rms * 4.5, 0.0, 1.0);
    for (std::size_t b = 0u; b < out.spectrum24.size(); ++b) {
        out.spectrum24[b] = static_cast<float>(Clamp((rawBins[b] / maxMag) * ampGate, 0.0, 1.0));
    }
    return out;
}

VoiceComparisonMetrics AcousticsEngine::CompareCaptures(
    const CapturedAudioAnalysis& a,
    const CapturedAudioAnalysis& b) noexcept {
    VoiceComparisonMetrics m{};
    if (a.voiced && b.voiced && b.pitchHz > 1.0) {
        m.freqRatio = a.pitchHz / b.pitchHz;
        if (m.freqRatio > 1.05) {
            m.higherPitchIndex = 1;
        } else if (m.freqRatio < 0.95) {
            m.higherPitchIndex = 2;
        }
    }
    if (b.rmsAmp > 1e-4) {
        m.ampRatio = a.rmsAmp / b.rmsAmp;
        if (m.ampRatio > 1.08) {
            m.louderIndex = 1;
        } else if (m.ampRatio < 0.92) {
            m.louderIndex = 2;
        }
    } else if (a.rmsAmp > 1e-4) {
        m.ampRatio = 999.0;
        m.louderIndex = 1;
    }

    double dot = 0.0;
    double na = 0.0;
    double nb = 0.0;
    for (std::size_t i = 0u; i < a.lockedWave.size(); ++i) {
        const double va = static_cast<double>(a.lockedWave[i]);
        const double vb = static_cast<double>(b.lockedWave[i]);
        dot += va * vb;
        na += va * va;
        nb += vb * vb;
    }
    const double denom = std::sqrt(na * nb);
    m.waveformCorrelation = (denom > 1e-9) ? Clamp(dot / denom, -1.0, 1.0) : 0.0;
    return m;
}

double AcousticsEngine::PeriodMs(double freqHz) noexcept {
    const double f = Clamp(freqHz, kMinFreqHz, kMaxFreqHz);
    return 1000.0 / f;
}

double AcousticsEngine::CyclesInWindow(double freqHz, double windowSec) noexcept {
    const double f = Clamp(freqHz, kMinFreqHz, kMaxFreqHz);
    return f * std::max(0.0, windowSec);
}

HearingBand AcousticsEngine::ClassifyHearingBand(double freqHz) noexcept {
    if (freqHz < 20.0) {
        return HearingBand::Infrasound;
    }
    if (freqHz > 20000.0) {
        return HearingBand::Ultrasound;
    }
    return HearingBand::Audible;
}

std::vector<WaveformSample> AcousticsEngine::SampleChannelSeries(
    bool channelB,
    double windowSec,
    std::size_t sampleCount,
    double phaseRad) const {
    std::vector<WaveformSample> series;
    if (sampleCount < 2u) {
        sampleCount = 2u;
    }
    const double spanSec = std::max(1e-6, windowSec);
    const AcousticChannelConfig& ch = channelB ? channelB_ : channelA_;
    series.reserve(sampleCount);
    const double dt = spanSec / static_cast<double>(sampleCount - 1u);
    for (std::size_t i = 0u; i < sampleCount; ++i) {
        const double tSec = dt * static_cast<double>(i);
        series.push_back(WaveformSample{
            tSec * 1000.0,
            EvaluateWaveform(tSec, ch.freqHz, ch.ampNorm, ch.timbre, phaseRad),
        });
    }
    return series;
}

double AcousticsEngine::ComputeSoundSpeedMs(AcousticMedium medium, double temperatureC) noexcept {
    switch (medium) {
        case AcousticMedium::Air: {
            const double speed = 331.0 + 0.6 * temperatureC;
            return std::max(0.0, speed);
        }
        case AcousticMedium::Water:
            return 1500.0;
        case AcousticMedium::Steel:
            return 5200.0;
        case AcousticMedium::Vacuum:
            return 0.0;
    }
    return 340.0;
}

DualTubeRaceResult AcousticsEngine::ComputeDualSourceRace(
    double distanceM,
    AcousticMedium medium,
    double temperatureC,
    double lightTapAmp,
    double heavyTapAmp) noexcept {
    (void)lightTapAmp;
    (void)heavyTapAmp;

    DualTubeRaceResult res;
    res.distanceM = std::max(0.0, distanceM);
    res.soundSpeedMs = ComputeSoundSpeedMs(medium, temperatureC);
    if (res.soundSpeedMs <= 0.0) {
        res.soundPropagated = false;
        res.lightTapTimeSec = 0.0;
        res.heavyTapTimeSec = 0.0;
        res.arrivalDeltaSec = 0.0;
        return res;
    }
    // Physical invariant: propagation speed depends on medium & temperature, NOT amplitude.
    const double travelSec = res.distanceM / res.soundSpeedMs;
    res.soundPropagated = true;
    res.lightTapTimeSec = travelSec;
    res.heavyTapTimeSec = travelSec;
    res.arrivalDeltaSec = 0.0;
    return res;
}

double AcousticsEngine::ComputeBellJarAudibleDb(double pressurePa, double baseDb) noexcept {
    const double clampedP = Clamp(pressurePa, 0.0, kStdAtmPressurePa);
    if (clampedP <= 0.0 || baseDb <= 0.0) {
        return 0.0;
    }
    const double ratio = clampedP / kStdAtmPressurePa;
    // Logarithmic attenuation: intensity scales roughly with acoustic impedance (~ P).
    return std::max(0.0, baseDb + 10.0 * std::log10(ratio));
}

EchoVacuumResult AcousticsEngine::EvaluateEchoVacuum() const noexcept {
    EchoVacuumResult res;
    res.bellJarPressurePa = (medium_ == AcousticMedium::Vacuum) ? 0.0 : bellJarPressurePa_;
    const bool inVacuum = (medium_ == AcousticMedium::Vacuum) || (res.bellJarPressurePa <= 0.0);
    res.soundSpeedMs = inVacuum ? 0.0 : ComputeSoundSpeedMs(medium_, temperatureC_);
    res.forkStoppedMs = forkStoppedMs_;
    res.wallDistM = wallDistM_;
    res.airParticleDensityRatio = inVacuum ? 0.0 : Clamp(res.bellJarPressurePa / kStdAtmPressurePa, 0.0, 1.0);
    res.audibleDb = inVacuum ? 0.0 : ComputeBellJarAudibleDb(res.bellJarPressurePa, kDefaultBaseDb);

    if (res.soundSpeedMs > 0.0) {
        res.minDistinguishableDistM = 0.5 * res.soundSpeedMs * kHumanEchoThresholdSec;
        res.waveContinuesAfterStop = true;
        if (wallDistM_ > 0.0) {
            res.echoArrivedMs = (2.0 * wallDistM_ / res.soundSpeedMs) * 1000.0;
            res.echoDistinguishable = (res.echoArrivedMs >= kHumanEchoThresholdSec * 1000.0 - 1e-6);
        } else {
            res.echoArrivedMs = 0.0;
            res.echoDistinguishable = false;
        }
    } else {
        res.echoArrivedMs = 0.0;
        res.minDistinguishableDistM = 0.0;
        res.echoDistinguishable = false;
        res.waveContinuesAfterStop = false;
    }
    return res;
}

AcousticsState AcousticsEngine::BuildAcousticsState() const {
    const EchoVacuumResult ev = EvaluateEchoVacuum();
    AcousticsState state;
    state.channelAFreqHz = channelA_.freqHz;
    state.channelAAmpNorm = channelA_.ampNorm;
    state.channelBFreqHz = channelB_.freqHz;
    state.channelBAmpNorm = channelB_.ampNorm;
    state.waveformType = std::string(WaveformName(channelA_.timbre));
    state.timebaseFrozen = timebaseFrozen_;
    state.micLive = micLive_;
    state.medium = std::string(MediumName(medium_));
    state.temperatureC = temperatureC_;
    state.soundSpeedMs = ev.soundSpeedMs;
    state.forkStoppedMs = ev.forkStoppedMs;
    state.wallDistM = ev.wallDistM;
    state.echoArrivedMs = ev.echoArrivedMs;
    state.bellJarPressurePa = ev.bellJarPressurePa;
    state.audibleDb = ev.audibleDb;
    return state;
}

LabDispatchResult AcousticsEngine::DispatchAction(
    const ActionEvent& action,
    MisconceptionEngine* misconceptions) {
    LabDispatchResult res;
    sessionSnapshot_.tickMs = action.timestampMs;

    if (action.eventType == "lock_prediction" || action.controlId == "prediction") {
        if (!sessionSnapshot_.LockPrediction(action.stringValue)) {
            res.accepted = false;
            res.errorMessage = "prediction already locked or empty";
            return res;
        }
        sessionSnapshot_.PushAction(action);
        if (misconceptions != nullptr) {
            if (const auto tag = misconceptions->OnPredictionLocked(action.stringValue); tag.has_value()) {
                res.newlyTriggeredTags.push_back(*tag);
            }
        }
        sessionSnapshot_.stage = InquiryStage::HandsOnInquiry;
        res.accepted = true;
    } else if (action.controlId == "set_channel_a_freq") {
        channelA_.freqHz = Clamp(action.numericValue, kMinFreqHz, kMaxFreqHz);
        freqChanged_ = true;
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else if (action.controlId == "set_channel_b_freq") {
        channelB_.freqHz = Clamp(action.numericValue, kMinFreqHz, kMaxFreqHz);
        freqChanged_ = true;
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else if (action.controlId == "set_channel_a_amp") {
        channelA_.ampNorm = Clamp(action.numericValue, 0.0, 1.0);
        ampChanged_ = true;
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else if (action.controlId == "set_channel_b_amp") {
        channelB_.ampNorm = Clamp(action.numericValue, 0.0, 1.0);
        ampChanged_ = true;
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else if (action.controlId == "set_timbre") {
        WaveformType parsed = WaveformType::Sine;
        if (!ParseWaveform(action.stringValue, parsed)) {
            res.accepted = false;
            res.errorMessage = "invalid waveform type";
            return res;
        }
        channelA_.timbre = parsed;
        channelB_.timbre = parsed;
        sessionSnapshot_.PushAction(action);
        if (parsed != WaveformType::Sine) {
            sessionSnapshot_.SetVisualCheck("timbre_harmonic_toggled", true, action.timestampMs);
        }
        res.accepted = true;
    } else if (action.controlId == "toggle_freeze") {
        timebaseFrozen_ = (action.stringValue == "on") || (action.numericValue > 0.5);
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else if (action.controlId == "set_medium") {
        AcousticMedium parsed = AcousticMedium::Air;
        if (!ParseMedium(action.stringValue, parsed)) {
            res.accepted = false;
            res.errorMessage = "invalid acoustic medium";
            return res;
        }
        medium_ = parsed;
        if (medium_ == AcousticMedium::Vacuum) {
            bellJarPressurePa_ = 0.0;
        } else if (bellJarPressurePa_ <= 0.0) {
            bellJarPressurePa_ = kStdAtmPressurePa;
        }
        sessionSnapshot_.PushAction(action);
        if (medium_ != AcousticMedium::Vacuum) {
            sessionSnapshot_.SetVisualCheck("dual_tube_simultaneous_arrival", true, action.timestampMs);
        }
        res.accepted = true;
    } else if (action.controlId == "set_temperature") {
        temperatureC_ = Clamp(action.numericValue, -50.0, 100.0);
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else if (action.controlId == "stop_fork") {
        forkStoppedMs_ = std::max(0.0, action.numericValue);
        sessionSnapshot_.PushAction(action);
        if (forkStoppedMs_ > 0.0 && medium_ != AcousticMedium::Vacuum) {
            sessionSnapshot_.SetVisualCheck("post_stop_wave_propagated", true, action.timestampMs);
        }
        res.accepted = true;
    } else if (action.controlId == "set_wall_dist") {
        wallDistM_ = std::max(0.0, action.numericValue);
        sessionSnapshot_.PushAction(action);
        res.accepted = true;
    } else if (action.controlId == "set_pressure_pa") {
        bellJarPressurePa_ = Clamp(action.numericValue, 0.0, kStdAtmPressurePa);
        if (bellJarPressurePa_ <= 0.0) {
            medium_ = AcousticMedium::Vacuum;
        } else if (medium_ == AcousticMedium::Vacuum) {
            medium_ = AcousticMedium::Air;
        }
        sessionSnapshot_.PushAction(action);
        if (bellJarPressurePa_ <= 100.0) {
            sessionSnapshot_.SetVisualCheck("vacuum_extrapolated", true, action.timestampMs);
        }
        res.accepted = true;
    } else if (action.controlId == "toggle_mic") {
        micLive_ = (action.stringValue == "on") || (action.numericValue > 0.5);
        sessionSnapshot_.PushAction(action);
        if (micLive_) {
            sessionSnapshot_.SetVisualCheck("mic_voice_captured", true, action.timestampMs);
        }
        res.accepted = true;
    } else if (action.controlId == "play_audio_source") {
        sessionSnapshot_.PushAction(action);
        sessionSnapshot_.SetVisualCheck("audio_playback_verified", true, action.timestampMs);
        res.accepted = true;
    } else if (action.controlId == "capture_voice_slot") {
        if (action.stringValue == "slot_a") {
            voiceSlotACaptured_ = true;
        } else if (action.stringValue == "slot_b") {
            voiceSlotBCaptured_ = true;
        }
        sessionSnapshot_.PushAction(action);
        sessionSnapshot_.SetVisualCheck("mic_voice_captured", true, action.timestampMs);
        if (voiceSlotACaptured_ && voiceSlotBCaptured_) {
            sessionSnapshot_.SetVisualCheck("voice_waveform_compared", true, action.timestampMs);
            sessionSnapshot_.SetVisualCheck("dual_channel_pitch_loudness_compared", true, action.timestampMs);
        }
        res.accepted = true;
    } else if (action.controlId == "set_compare_mode") {
        sessionSnapshot_.PushAction(action);
        if (action.numericValue >= 1.0 || action.stringValue == "voice_vs_ref" || action.stringValue == "voice_a_vs_b") {
            sessionSnapshot_.SetVisualCheck("voice_waveform_compared", true, action.timestampMs);
        }
        res.accepted = true;
    } else {
        res.accepted = false;
        res.errorMessage = "unhandled acoustics control_id";
        return res;
    }

    if (freqChanged_ && ampChanged_) {
        sessionSnapshot_.SetVisualCheck("dual_channel_pitch_loudness_compared", true, action.timestampMs);
    }
    if (sessionSnapshot_.stage == InquiryStage::CognitiveConflict) {
        sessionSnapshot_.stage = InquiryStage::HandsOnInquiry;
    }
    if (misconceptions != nullptr) {
        misconceptions->SyncVisualObservations(sessionSnapshot_.visualChecks);
    }

    sessionSnapshot_.labId = std::string(LabId());
    sessionSnapshot_.domainState = BuildAcousticsState();
    if (misconceptions != nullptr) {
        misconceptions->PopulateSnapshot(sessionSnapshot_);
    }
    return res;
}

PhysicsSnapshot AcousticsEngine::Snapshot(const MisconceptionEngine* misconceptions) const {
    PhysicsSnapshot out = sessionSnapshot_;
    out.chapterId = std::string(ChapterId());
    out.labId = std::string(LabId());
    out.domainState = BuildAcousticsState();
    if (misconceptions != nullptr) {
        misconceptions->PopulateSnapshot(out);
    }
    return out;
}

std::string AcousticsEngine::BuildCompactSnapshotJson(
    InquiryStage stage,
    MisconceptionTag activeTag) const {
    const EchoVacuumResult ev = EvaluateEchoVacuum();
    PhysicsSnapshotBuilder builder;
    return builder
        .SetContext(1u, labMode_ == AcousticsLabMode::Oscilloscope ? 1u : 3u, stage, MisconceptionEngine::TagCode(activeTag))
        .AddNumber("freqA_hz", channelA_.freqHz, 1)
        .AddNumber("ampA", channelA_.ampNorm, 2)
        .AddNumber("freqB_hz", channelB_.freqHz, 1)
        .AddNumber("ampB", channelB_.ampNorm, 2)
        .AddString("timbre", WaveformName(channelA_.timbre))
        .AddNumber("v_sound_ms", ev.soundSpeedMs, 1)
        .BuildJson();
}

} // namespace enjoyclass
