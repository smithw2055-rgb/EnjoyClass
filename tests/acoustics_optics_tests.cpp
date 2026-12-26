#include <cmath>
#include <cstdlib>
#include <iostream>
#include <string>
#include <vector>

#include "enjoyclass/AcousticsEngine.hpp"
#include "enjoyclass/ILabEngine.hpp"
#include "enjoyclass/KinematicsEngine.hpp"
#include "enjoyclass/OpticsEngine.hpp"

namespace {

bool NearlyEqual(double a, double b, double eps = 1e-2) {
    return std::fabs(a - b) <= eps;
}

void Require(bool condition, const char* message) {
    if (!condition) {
        std::cerr << "[FAIL] " << message << "\n";
        std::exit(1);
    }
}

} // namespace

int main() {
    using namespace enjoyclass;

    // 1. AcousticsEngine: Dual-channel oscilloscope, harmonics, period & hearing bands
    {
        AcousticsEngine ac(AcousticsLabMode::Oscilloscope);
        ac.ConfigureChannelA(220.0, 0.88, WaveformType::Sine);
        ac.ConfigureChannelB(660.0, 0.25, WaveformType::Violin);

        Require(NearlyEqual(AcousticsEngine::PeriodMs(440.0), 2.27, 0.01), "440Hz period ~ 2.27ms");
        Require(NearlyEqual(AcousticsEngine::CyclesInWindow(440.0, 0.010), 4.4, 1e-4), "440Hz has 4.4 cycles in 10ms");
        Require(AcousticsEngine::ClassifyHearingBand(8.0) == HearingBand::Infrasound, "8Hz is infrasound");
        Require(AcousticsEngine::ClassifyHearingBand(440.0) == HearingBand::Audible, "440Hz is audible");
        Require(AcousticsEngine::ClassifyHearingBand(40000.0) == HearingBand::Ultrasound, "40kHz is ultrasound");

        const auto samplesA = ac.SampleChannelSeries(false, 0.010, 101u);
        const auto samplesB = ac.SampleChannelSeries(true, 0.010, 101u);
        Require(samplesA.size() == 101u && samplesB.size() == 101u, "sample series count should be 101");

        // Same freq & amp across Sine vs Flute vs Violin vs Ruler vs Voice must yield distinct harmonic shapes.
        const double tProbe = 0.0004;
        const double vSine = AcousticsEngine::EvaluateWaveform(tProbe, 440.0, 0.8, WaveformType::Sine);
        const double vFlute = AcousticsEngine::EvaluateWaveform(tProbe, 440.0, 0.8, WaveformType::Flute);
        const double vViolin = AcousticsEngine::EvaluateWaveform(tProbe, 440.0, 0.8, WaveformType::Violin);
        const double vRuler = AcousticsEngine::EvaluateWaveform(tProbe, 440.0, 0.8, WaveformType::Ruler);
        const double vVoice = AcousticsEngine::EvaluateWaveform(tProbe, 440.0, 0.8, WaveformType::VoiceVowel);
        Require(!NearlyEqual(vSine, vFlute, 1e-3), "sine and flute harmonics must differ");
        Require(!NearlyEqual(vSine, vViolin, 1e-3), "sine and violin harmonics must differ");
        Require(!NearlyEqual(vSine, vRuler, 1e-3), "sine and ruler harmonics must differ");
        Require(!NearlyEqual(vSine, vVoice, 1e-3), "sine and human voice formant harmonics must differ");

        // Real-time PCM capture analysis & human voice A/B waveform comparison (16 kHz, 640 samples = 40 ms)
        std::vector<float> softHighVoice(640u, 0.0f);
        std::vector<float> loudLowVoice(640u, 0.0f);
        std::vector<float> pureRef440(640u, 0.0f);
        for (std::size_t i = 0u; i < 640u; ++i) {
            const double tSec = static_cast<double>(i) / 16000.0;
            softHighVoice[i] = static_cast<float>(AcousticsEngine::EvaluateVoiceFormant(tSec, 440.0, 0.35, 1));
            loudLowVoice[i] = static_cast<float>(AcousticsEngine::EvaluateVoiceFormant(tSec, 180.0, 0.85, 2));
            pureRef440[i] = static_cast<float>(AcousticsEngine::EvaluateWaveform(tSec, 440.0, 0.35, WaveformType::Sine));
        }
        const auto anHigh = AcousticsEngine::AnalyzePcmFrame(softHighVoice.data(), softHighVoice.size(), 16000.0);
        const auto anLow = AcousticsEngine::AnalyzePcmFrame(loudLowVoice.data(), loudLowVoice.size(), 16000.0);
        const auto anSine = AcousticsEngine::AnalyzePcmFrame(pureRef440.data(), pureRef440.size(), 16000.0);
        Require(anHigh.voiced && NearlyEqual(anHigh.pitchHz, 440.0, 8.0), "autocorrelation detects 440Hz human voice pitch");
        Require(anLow.voiced && NearlyEqual(anLow.pitchHz, 180.0, 6.0), "autocorrelation detects 180Hz deep voice pitch");
        Require(anLow.rmsAmp > anHigh.rmsAmp * 1.8 && anLow.approxDb > anHigh.approxDb, "loud low voice has larger RMS & dB");
        const auto cmpAB = AcousticsEngine::CompareCaptures(anHigh, anLow);
        Require(cmpAB.higherPitchIndex == 1 && cmpAB.louderIndex == 2, "A is higher pitch while B is louder");
        const auto cmpTimbre = AcousticsEngine::CompareCaptures(anHigh, anSine);
        Require(cmpTimbre.higherPitchIndex == 0 && cmpTimbre.waveformCorrelation < 0.95,
                "same-pitch voice vs sine fork shows distinct timbre waveform");

        // Speed of sound across media & air temperature: v = 331 + 0.6 * t
        Require(NearlyEqual(AcousticsEngine::ComputeSoundSpeedMs(AcousticMedium::Air, 0.0), 331.0, 1e-3), "air 0C = 331 m/s");
        Require(NearlyEqual(AcousticsEngine::ComputeSoundSpeedMs(AcousticMedium::Air, 15.0), 340.0, 1e-3), "air 15C = 340 m/s");
        Require(NearlyEqual(AcousticsEngine::ComputeSoundSpeedMs(AcousticMedium::Water, 15.0), 1500.0, 1e-3), "water = 1500 m/s");
        Require(NearlyEqual(AcousticsEngine::ComputeSoundSpeedMs(AcousticMedium::Steel, 15.0), 5200.0, 1e-3), "steel = 5200 m/s");
        Require(NearlyEqual(AcousticsEngine::ComputeSoundSpeedMs(AcousticMedium::Vacuum, 15.0), 0.0, 1e-6), "vacuum = 0 m/s");

        // Dual-source 340m tube race: heavy vs light tap arrive simultaneously (delta == 0)
        const auto race = AcousticsEngine::ComputeDualSourceRace(340.0, AcousticMedium::Air, 15.0, 0.2, 0.95);
        Require(race.soundPropagated, "sound propagates in air");
        Require(NearlyEqual(race.lightTapTimeSec, 1.0, 1e-3), "340m at 340m/s takes 1.0s");
        Require(NearlyEqual(race.heavyTapTimeSec, 1.0, 1e-3), "heavy tap takes identical 1.0s");
        Require(NearlyEqual(race.arrivalDeltaSec, 0.0, 1e-6), "arrival delta must be 0");

        // Echo delay after fork stops & vacuum bell jar attenuation curve
        ac.SetLabMode(AcousticsLabMode::EchoVacuum);
        ac.ConfigureMedium(AcousticMedium::Air, 15.0);
        ac.ConfigureEchoVacuum(20.0, 34.0, 101325.0);
        const auto evAtm = ac.EvaluateEchoVacuum();
        Require(NearlyEqual(evAtm.echoArrivedMs, 200.0, 0.1), "34m round-trip echo at 340m/s = 200ms");
        Require(NearlyEqual(evAtm.minDistinguishableDistM, 17.0, 0.1), "17m critical echo distance");
        Require(evAtm.echoDistinguishable && evAtm.waveContinuesAfterStop, "wave propagates after fork stops");
        Require(NearlyEqual(evAtm.audibleDb, 75.0, 0.1), "1 atm audible dB = 75");

        const double dbMid = AcousticsEngine::ComputeBellJarAudibleDb(5000.0, 75.0);
        const double dbLow = AcousticsEngine::ComputeBellJarAudibleDb(5.0, 75.0);
        const double dbVac = AcousticsEngine::ComputeBellJarAudibleDb(0.0, 75.0);
        Require(dbMid < 75.0 && dbLow < dbMid && NearlyEqual(dbVac, 0.0, 1e-6), "bell jar dB decays monotonically to 0 in vacuum");

        // Action dispatch & PhysicsSnapshot v2.0 JSON alignment
        MisconceptionEngine misconceptions;
        ac.SetLabMode(AcousticsLabMode::Oscilloscope);
        ac.Reset();
        const auto predRes = ac.DispatchAction(
            ActionEvent{1000u, "prediction", "lock_prediction", 0.0, "pred_sound_a_higher_pitch"},
            &misconceptions);
        Require(predRes.accepted && predRes.newlyTriggeredTags.size() == 1u, "blind prediction should trigger M_SOUND_PITCH_LOUDNESS");
        Require(predRes.newlyTriggeredTags[0] == MisconceptionTag::M_SOUND_PITCH_LOUDNESS, "expected M_SOUND_PITCH_LOUDNESS");

        Require(ac.DispatchAction(ActionEvent{1500u, "set_channel_b_freq", "drag_end", 880.0, ""}, &misconceptions).accepted, "freq dispatch");
        Require(ac.DispatchAction(ActionEvent{2000u, "set_channel_a_amp", "drag_end", 0.90, ""}, &misconceptions).accepted, "amp dispatch");
        Require(ac.DispatchAction(ActionEvent{2500u, "set_timbre", "toggle", 0.0, "violin"}, &misconceptions).accepted, "timbre dispatch");
        Require(ac.DispatchAction(ActionEvent{2600u, "toggle_mic", "toggle", 1.0, "on"}, &misconceptions).accepted, "mic toggle dispatch");
        Require(ac.DispatchAction(ActionEvent{2700u, "capture_voice_slot", "toggle", 0.0, "slot_a"}, &misconceptions).accepted, "voice slot A capture");
        Require(ac.DispatchAction(ActionEvent{2800u, "capture_voice_slot", "toggle", 0.0, "slot_b"}, &misconceptions).accepted, "voice slot B capture");
        Require(ac.DispatchAction(ActionEvent{2900u, "play_audio_source", "toggle", 1.0, "flute"}, &misconceptions).accepted, "audio playback dispatch");

        const PhysicsSnapshot snap = ac.Snapshot(&misconceptions);
        Require(snap.IsVisualCheckAchieved("dual_channel_pitch_loudness_compared"), "pitch/loudness visual check achieved");
        Require(snap.IsVisualCheckAchieved("timbre_harmonic_toggled"), "timbre visual check achieved");
        Require(snap.IsVisualCheckAchieved("mic_voice_captured"), "mic voice capture check achieved");
        Require(snap.IsVisualCheckAchieved("voice_waveform_compared"), "voice waveform compare check achieved");
        Require(snap.IsVisualCheckAchieved("audio_playback_verified"), "audio playback check achieved");
        const std::string json = snap.ToJson();
        Require(json.find("\"kind\":\"acoustics\"") != std::string::npos, "acoustics domain_state kind");
        Require(json.find("\"waveform_type\":\"violin\"") != std::string::npos, "acoustics waveform_type");
        Require(json.find("\"sound_speed_ms\":340.0") != std::string::npos, "acoustics sound_speed_ms");
        Require(ac.BuildCompactSnapshotJson(InquiryStage::MicroModelView, MisconceptionTag::M_SOUND_PITCH_LOUDNESS).size() <= 512u,
                "compact acoustics snapshot <= 512B");
    }

    // 2. OpticsEngine: Thin-lens 5 regimes, defocus blur, half-block ray count & action-window trigger
    {
        // u > 2f: u=25, f=10 => v=16.67, m=-0.67, real inverted diminished
        const auto farReal = OpticsEngine::EvaluateThinLens(10.0, 25.0, 16.67, LensBlockMask::None);
        Require(farReal.regime == LensRegime::Beyond2F, "u=25,f=10 should be Beyond2F");
        Require(farReal.isReal && !farReal.isAtFocus, "Beyond2F is real image");
        Require(NearlyEqual(farReal.vCm, 16.67, 0.02), "v = 16.67cm");
        Require(NearlyEqual(farReal.magnification, -0.67, 0.02), "m = -0.67");
        Require(farReal.blurRadius < 0.01, "focused screen has near-zero blur");

        // u == 2f: u=20, f=10 => v=20, m=-1.0, real inverted equal
        const auto at2F = OpticsEngine::EvaluateThinLens(10.0, 20.0, 20.0, LensBlockMask::None);
        Require(at2F.regime == LensRegime::At2F, "u=20,f=10 should be At2F");
        Require(at2F.imageTypeCode == "real_inverted_equal", "At2F image type");
        Require(NearlyEqual(at2F.vCm, 20.0, 1e-3), "At2F v = 20cm");
        Require(NearlyEqual(at2F.magnification, -1.0, 1e-3), "At2F m = -1.0");

        // f < u < 2f: u=15, f=10 => v=30, m=-2.0, real inverted magnified
        const auto midReal = OpticsEngine::EvaluateThinLens(10.0, 15.0, 22.0, LensBlockMask::None);
        Require(midReal.regime == LensRegime::BetweenFAnd2F, "u=15,f=10 should be BetweenFAnd2F");
        Require(NearlyEqual(midReal.vCm, 30.0, 1e-3), "BetweenFAnd2F v = 30cm");
        Require(NearlyEqual(midReal.magnification, -2.0, 1e-3), "BetweenFAnd2F m = -2.0");
        const auto midFocused = OpticsEngine::EvaluateThinLens(10.0, 15.0, 30.0, LensBlockMask::None);
        Require(midReal.blurRadius > midFocused.blurRadius && NearlyEqual(midFocused.blurRadius, 0.0, 1e-6),
                "defocus blur increases away from sharp focus");

        // u == f: u=10, f=10 => parallel rays, no image
        const auto atFocus = OpticsEngine::EvaluateThinLens(10.0, 10.0, 20.0, LensBlockMask::None);
        Require(atFocus.regime == LensRegime::AtFocus, "u=10,f=10 should be AtFocus");
        Require(atFocus.isAtFocus && !atFocus.isReal && !atFocus.screenHasRealImage, "AtFocus produces no image");
        Require(atFocus.imageTypeCode == "none_parallel_rays", "AtFocus image type");

        // u < f: u=6, f=10 => v=-15, m=+2.5, virtual upright magnified
        const auto virt = OpticsEngine::EvaluateThinLens(10.0, 6.0, 20.0, LensBlockMask::None);
        Require(virt.regime == LensRegime::WithinF, "u=6,f=10 should be WithinF");
        Require(!virt.isReal && !virt.screenHasRealImage && !virt.isAtFocus, "WithinF is virtual image");
        Require(NearlyEqual(virt.vCm, -15.0, 1e-3), "WithinF v = -15cm");
        Require(NearlyEqual(virt.magnification, 2.5, 1e-3), "WithinF m = +2.5");
        Require(virt.imageTypeCode == "virtual_upright_magnified", "WithinF image type");

        // Half-lens black paper blocking: image completeness stays 1.0, brightness drops to 0.5 (10/20 rays)
        const auto halfBlocked = OpticsEngine::EvaluateThinLens(10.0, 25.0, 16.67, LensBlockMask::TopHalf, 20u);
        Require(NearlyEqual(halfBlocked.imageCompleteness, 1.0, 1e-6), "half-blocked image remains 100% complete");
        Require(NearlyEqual(halfBlocked.imageBrightnessRatio, 0.5, 1e-6), "half-blocked brightness drops to 0.5");
        Require(halfBlocked.raysTotal == 20u && halfBlocked.raysReachingImage == 10u, "10 of 20 rays reach image");

        // DispatchAction integration with MisconceptionEngine:
        // (a) half block + ray overlay achieves visual gate; (b) u < f frantic screen drags trigger M_LENS_VIRTUAL_UNSEEN
        OpticsEngine optics;
        MisconceptionEngine misconceptions;

        Require(optics.DispatchAction(
            ActionEvent{1000u, "prediction", "lock_prediction", 0.0, "pred_image_missing_top_half"},
            &misconceptions).accepted, "optics prediction lock");
        Require(optics.DispatchAction(
            ActionEvent{1500u, "black_paper_mask", "toggle", 0.0, "top_half"},
            &misconceptions).accepted, "mask toggle");
        Require(optics.DispatchAction(
            ActionEvent{2000u, "ray_overlay", "toggle", 1.0, "on"},
            &misconceptions).accepted, "ray overlay toggle");

        const PhysicsSnapshot halfSnap = optics.Snapshot(&misconceptions);
        Require(halfSnap.IsVisualCheckAchieved("half_block_with_ray_overlay"), "half-block visual gate achieved");
        Require(
            misconceptions.GetRecord(MisconceptionTag::M_LENS_HALF_BLOCK).status == MisconceptionStatus::Verifying,
            "M_LENS_HALF_BLOCK promoted to Verifying");

        const std::string optJson = halfSnap.ToJson();
        Require(optJson.find("\"kind\":\"optics\"") != std::string::npos, "optics domain_state kind");
        Require(optJson.find("\"image_completeness\":1.00") != std::string::npos, "optics image_completeness");
        Require(optJson.find("\"image_brightness_ratio\":0.50") != std::string::npos, "optics image_brightness_ratio");
        Require(optJson.find("\"rays_total\":20") != std::string::npos, "optics rays_total");
        Require(optJson.find("\"rays_reaching_image\":10") != std::string::npos, "optics rays_reaching_image");

        // Move candle inside focal length (u = 6.5 < 10) and drag screen 3 times within 8s without eye view.
        Require(optics.DispatchAction(ActionEvent{5000u, "candle_u_cm", "drag_end", 6.5, ""}, &misconceptions).accepted, "move inside F");
        Require(optics.DispatchAction(ActionEvent{6000u, "screen_x_cm", "drag_end", 12.0, ""}, &misconceptions).accepted, "drag screen 1");
        Require(optics.DispatchAction(ActionEvent{8500u, "screen_x_cm", "drag_end", 24.0, ""}, &misconceptions).accepted, "drag screen 2");
        const auto drag3 = optics.DispatchAction(ActionEvent{11000u, "screen_x_cm", "drag_end", 35.0, ""}, &misconceptions);
        Require(drag3.accepted && drag3.newlyTriggeredTags.size() == 1u, "3rd drag inside F should trigger M_LENS_VIRTUAL_UNSEEN");
        Require(drag3.newlyTriggeredTags[0] == MisconceptionTag::M_LENS_VIRTUAL_UNSEEN, "expected M_LENS_VIRTUAL_UNSEEN");

        // Switch on eye_view -> achieves u_lt_f_eye_view_switched
        Require(optics.DispatchAction(ActionEvent{12000u, "eye_view", "toggle", 1.0, "on"}, &misconceptions).accepted, "eye_view on");
        Require(optics.Snapshot(&misconceptions).IsVisualCheckAchieved("u_lt_f_eye_view_switched"), "virtual eye_view gate achieved");
        Require(optics.BuildCompactSnapshotJson(InquiryStage::MicroModelView, MisconceptionTag::M_LENS_HALF_BLOCK).size() <= 512u,
                "compact optics snapshot <= 512B");
    }

    // 3. ILabEngine polymorphism check across Ch1, Ch3, Ch5
    {
        AcousticsEngine ch1;
        OpticsEngine ch3;
        KinematicsEngine ch5;
        std::vector<ILabEngine*> engines = {&ch1, &ch3, &ch5};
        for (ILabEngine* eng : engines) {
            const PhysicsSnapshot snap = eng->Snapshot();
            Require(!snap.chapterId.empty() && !snap.labId.empty(), "polymorphic engine snapshot has chapter & lab IDs");
            Require(snap.ToJson().find("\"schema_version\":\"2.0.0\"") != std::string::npos, "polymorphic engine emits v2.0 JSON");
        }
    }

    std::cout << "enjoyclass_acoustics_optics_tests passed (ILabEngine, AcousticsEngine, OpticsEngine verified).\n";
    return 0;
}
