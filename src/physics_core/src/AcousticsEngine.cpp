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
    }
    return a * std::sin(theta);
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
    return baseDb * std::pow(ratio, 0.35);
}

EchoVacuumResult AcousticsEngine::EvaluateEchoVacuum() const noexcept {
    EchoVacuumResult res;
    res.soundSpeedMs = ComputeSoundSpeedMs(medium_, temperatureC_);
    res.forkStoppedMs = forkStoppedMs_;
    res.wallDistM = wallDistM_;
    res.bellJarPressurePa = bellJarPressurePa_;
    res.airParticleDensityRatio = Clamp(bellJarPressurePa_ / kStdAtmPressurePa, 0.0, 1.0);
    res.audibleDb = ComputeBellJarAudibleDb(bellJarPressurePa_, kDefaultBaseDb);

    if (res.soundSpeedMs > 0.0 && wallDistM_ > 0.0) {
        res.echoArrivedMs = (2.0 * wallDistM_ / res.soundSpeedMs) * 1000.0;
        res.minDistinguishableDistM = 0.5 * res.soundSpeedMs * kHumanEchoThresholdSec;
        res.echoDistinguishable = (res.echoArrivedMs >= kHumanEchoThresholdSec * 1000.0 - 1e-6);
        res.waveContinuesAfterStop = true;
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
        sessionSnapshot_.SetVisualCheck("timbre_harmonic_toggled", true, action.timestampMs);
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
        sessionSnapshot_.PushAction(action);
        sessionSnapshot_.SetVisualCheck("dual_tube_simultaneous_arrival", true, action.timestampMs);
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
        sessionSnapshot_.PushAction(action);
        if (bellJarPressurePa_ <= 100.0) {
            sessionSnapshot_.SetVisualCheck("vacuum_extrapolated", true, action.timestampMs);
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
