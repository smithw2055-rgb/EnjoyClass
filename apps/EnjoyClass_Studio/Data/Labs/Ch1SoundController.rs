// @aero-asset guid=b279d889-14d5-549b-9fe4-59171ba21139
module EnjoyClass.Studio;

import Aero.Native;
import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Chapter 1 Acoustics Controller split into 3 focused sub-experiments:
//   SubMode 0: 音叉发声与停振 (Tuning Fork & Ping-Pong Ball)
//   SubMode 1: 真空罩与传声介质 (Vacuum Bell Jar & Pressure Gauge)
//   SubMode 2: 示波器与多声源播放 (Full-Stage Oscilloscope + Multi-Source Audio + Live Mic Voice Compare)
public class Ch1SoundController
{
    private MainWindow _win;
    public int SubMode { get; set; } = 0; // 0=Fork, 1=Vacuum, 2=Oscilloscope
    public float FreqHz { get; set; } = 440.0f;
    public float AmpNorm { get; set; } = 0.60f;
    public int Timbre { get; set; } = 0; // 0=Sine, 1=Flute, 2=Violin, 3=Ruler, 4=Noise, 5=BellVacuum
    public float PhaseRad { get; set; } = 0.0f;
    public float BouncePhase { get; set; } = 0.18f;
    public bool Playing { get; set; } = true;
    public float RulerDecayAge { get; set; } = 0.0f;
    public float RulerEnv { get; set; } = 1.0f;
    public float RulerDecaySec { get; set; } = 2.40f;
    public bool RulerPluckActive { get; set; } = false;

    // Virtual-Physical Real Audio & Microphone Comparison State
    public bool AudioOutOn { get; set; } = false;
    public bool MicLive { get; set; } = false;
    public int CompareMode { get; set; } = 0; // 0=Sim Dual, 1=Live Voice vs Fork, 2=Voice A vs B
    public string VoiceSourceTag { get; set; } = "off";
    public float MicPitchHz { get; set; } = 0.0f;
    public float MicRmsPct { get; set; } = 0.0f;
    public float MicDb { get; set; } = 0.0f;
    public bool MicVoiced { get; set; } = false;
    public bool HasSlotA { get; set; } = false;
    public bool HasSlotB { get; set; } = false;
    public float SlotAPitchHz { get; set; } = 0.0f;
    public float SlotARmsPct { get; set; } = 0.0f;
    public float SlotBPitchHz { get; set; } = 0.0f;
    public float SlotBRmsPct { get; set; } = 0.0f;
    public string CompareSummary { get; set; } = "";
    public bool AudioEvidenceObserved { get; set; } = false;
    private bool _replayNextB = false;

    public Ch1SoundController(MainWindow win)
    {
        _win = win;
    }

    private void DispatchCore(string controlId, string eventType, float numVal, string strVal)
    {
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            string labId = SubMode == 1 ? "ch01_echo_vacuum" : "ch01_oscilloscope";
            _win.Tutor.CoreClient.DispatchAction(labId, controlId, eventType, numVal, strVal);
        }
    }

    public void DispatchPressureCore(float pressureKpa)
    {
        DispatchCore("set_pressure_pa", "drag_end", Math.Clampf(pressureKpa, 0.0f, 101.325f) * 1000.0f, "");
    }

    public void DispatchFreqCore(float freqHz, string eventType)
    {
        DispatchCore("set_channel_a_freq", eventType, freqHz, "");
    }

    public void DispatchAmpCore(float ampNorm, string eventType)
    {
        DispatchCore("set_channel_a_amp", eventType, ampNorm, "");
    }

    public void OnRouteEntered()
    {
        if (SubMode == 0 && Playing && !AudioOutOn && !MicLive)
        {
            AudioOutOn = true;
            _win.Ch1AudioLabel = "静音停止";
            PushLiveAudioParams();
        }
        else if (SubMode == 1 && !AudioOutOn)
        {
            AudioOutOn = true;
            _win.Ch1AudioLabel = "静音停止";
            PushLiveAudioParams();
        }
        Sync();
    }

    public void SetForkVibrating(bool vibrating, bool syncAudio)
    {
        Playing = vibrating;
        _win.Ch1PlayLabel = Playing ? "捏住停振" : "恢复振动";
        if (!Playing)
        {
            BouncePhase = 0.0f;
            AudioOutOn = false;
            _win.Ch1AudioLabel = "敲响试听";
            Host_PlaySound("ec-audio:stop", 0.0f);
            DispatchCore("stop_fork", "toggle", 20.0f, "held");
        }
        else
        {
            if (BouncePhase < 0.02f) { BouncePhase = 0.12f; }
            if (syncAudio || AudioOutOn)
            {
                if (MicLive)
                {
                    MicLive = false;
                    _win.Ch1MicLabel = "采集人声";
                    Host_PlaySound("ec-audio:mic|action=stop", 0.0f);
                }
                AudioOutOn = true;
                AudioEvidenceObserved = true;
                _win.Ch1AudioLabel = "静音停止";
                DispatchCore("play_audio_source", "toggle", 1.0f, SourceCode());
                PushLiveAudioParams();
            }
        }
        Sync();
    }

    public void SetSubMode(int mode)
    {
        int next = mode < 0 ? 0 : (mode > 2 ? 2 : mode);
        if (SubMode != next)
        {
            StopAudioAndMicSilent();
            RulerPluckActive = false;
            RulerEnv = 1.0f;
            RulerDecayAge = 0.0f;
            if (_win.Stage != null) { _win.Stage.Ch1Pumping = false; }
        }
        SubMode = next;
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.SwitchLab(next == 1 ? "ch01_echo_vacuum" : "ch01_oscilloscope");
        }
        if (SubMode == 0)
        {
            Timbre = 0;
            CompareMode = 0;
            if (Playing && _win.ActiveRoute == 1)
            {
                AudioOutOn = true;
                _win.Ch1AudioLabel = "静音停止";
                PushLiveAudioParams();
            }
        }
        else if (SubMode == 1)
        {
            Playing = true;
            _win.Ch1PlayLabel = "捏住停振";
            Timbre = 5;
            CompareMode = 0;
            if (_win.ActiveRoute == 1)
            {
                AudioOutOn = true;
                _win.Ch1AudioLabel = "静音停止";
                PushLiveAudioParams();
            }
        }
        else
        {
            Playing = true;
            _win.Ch1PlayLabel = "捏住停振";
            if (Timbre == 5) { Timbre = 0; }
        }
        UpdateSubToolbarVisibility();
        Sync();
    }

    public void UpdateSubToolbarVisibility()
    {
        if (_win.Ch1ToolsFork != null) { _win.Ch1ToolsFork.Visibility = SubMode == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.Ch1ToolsVacuum != null) { _win.Ch1ToolsVacuum.Visibility = SubMode == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.Ch1ToolsScope != null) { _win.Ch1ToolsScope.Visibility = SubMode == 2 ? Visibility.Visible : Visibility.Collapsed; }
    }

    private string SourceCode()
    {
        if (SubMode == 1 || Timbre == 5) { return "bell_vacuum"; }
        if (SubMode == 0) { return "sine"; }
        if (Timbre == 1) { return "flute"; }
        if (Timbre == 2) { return "violin"; }
        if (Timbre == 3) { return "ruler"; }
        if (Timbre == 4) { return "noise"; }
        return "sine";
    }

    public string SourceNameCn()
    {
        if (SubMode == 1 || Timbre == 5) { return "真空罩电铃"; }
        if (SubMode == 0) { return "音叉"; }
        if (Timbre == 1) { return "长笛"; }
        if (Timbre == 2) { return "小提琴"; }
        if (Timbre == 3) { return "振动钢尺"; }
        if (Timbre == 4) { return "噪声"; }
        return "音叉";
    }

    public float EffectiveAmpNorm()
    {
        if (SubMode == 0 && !Playing) { return 0.0f; }
        if (SubMode == 2 && Timbre == 3) { return AmpNorm * RulerEnv; }
        return AmpNorm;
    }

    public float EffectiveRulerEnv()
    {
        if (SubMode == 2 && Timbre == 3) { return RulerEnv; }
        return 1.0f;
    }

    public void StartRulerPluck()
    {
        RulerDecayAge = 0.0f;
        RulerEnv = 1.0f;
        RulerPluckActive = true;
        AudioOutOn = true;
        AudioEvidenceObserved = true;
        _win.Ch1AudioLabel = "静音停止";
        string uri = "ec-audio:pluck|src=ruler"
            + "|freq=" + LabPresetsCatalog.Fmt1(FreqHz)
            + "|amp=" + LabPresetsCatalog.Fmt2(AmpNorm)
            + "|pressure=101.3|noise_mode=0";
        Host_PlaySound(uri, 0.72f);
    }

    public void PushLiveAudioParams()
    {
        if (SubMode == 0 && !Playing)
        {
            if (AudioOutOn)
            {
                AudioOutOn = false;
                _win.Ch1AudioLabel = "敲响试听";
            }
            Host_PlaySound("ec-audio:stop", 0.0f);
            return;
        }
        if (SubMode == 2 && Timbre == 3)
        {
            float pKpa = 101.3f;
            string upd = "ec-audio:update|src=ruler"
                + "|freq=" + LabPresetsCatalog.Fmt1(FreqHz)
                + "|amp=" + LabPresetsCatalog.Fmt2(AmpNorm)
                + "|pressure=" + LabPresetsCatalog.Fmt1(pKpa)
                + "|noise_mode=0";
            Host_PlaySound(upd, 0.72f);
            return;
        }
        if (!AudioOutOn) { return; }
        float pressureKpa = (SubMode == 1 && _win.Stage != null) ? _win.Stage.Ch1PressureKpa : 101.3f;
        float outFreq = SubMode == 1 ? 920.0f : FreqHz;
        string uri = "ec-audio:play|src=" + SourceCode()
            + "|freq=" + LabPresetsCatalog.Fmt1(outFreq)
            + "|amp=" + LabPresetsCatalog.Fmt2(AmpNorm)
            + "|pressure=" + LabPresetsCatalog.Fmt1(pressureKpa)
            + "|noise_mode=0";
        Host_PlaySound(uri, 0.72f);
    }

    public void ToggleAudioPlayback()
    {
        if (SubMode == 2 && Timbre == 3 && (!AudioOutOn || !RulerPluckActive))
        {
            if (MicLive)
            {
                MicLive = false;
                _win.Ch1MicLabel = "采集人声";
                Host_PlaySound("ec-audio:mic|action=stop", 0.0f);
            }
            CompareMode = 0;
            UpdateCompareLabel();
            DispatchCore("play_audio_source", "toggle", 3.0f, "ruler");
            StartRulerPluck();
            Sync();
            return;
        }
        AudioOutOn = !AudioOutOn;
        if (!AudioOutOn && SubMode == 2 && Timbre == 3)
        {
            RulerPluckActive = false;
            RulerEnv = 0.0f;
            _win.Ch1AudioLabel = "再拨钢尺";
            Host_PlaySound("ec-audio:stop", 0.0f);
            Sync();
            return;
        }
        _win.Ch1AudioLabel = AudioOutOn ? "静音停止" : "发声试听";
        if (AudioOutOn)
        {
            if (MicLive)
            {
                MicLive = false;
                _win.Ch1MicLabel = "采集人声";
                Host_PlaySound("ec-audio:mic|action=stop", 0.0f);
            }
            if (SubMode == 0 && !Playing)
            {
                Playing = true;
                if (BouncePhase < 0.02f) { BouncePhase = 0.12f; }
                _win.Ch1PlayLabel = "捏住停振";
            }
            AudioEvidenceObserved = true;
            DispatchCore("play_audio_source", "toggle", 1.0f, SourceCode());
            PushLiveAudioParams();
        }
        else
        {
            Host_PlaySound("ec-audio:stop", 0.0f);
        }
        Sync();
    }

    public void TriggerPluckOrTone(int timbreKind)
    {
        Timbre = timbreKind;
        if (timbreKind == 5) { SubMode = 1; }
        else if (timbreKind >= 1 && timbreKind <= 4) { SubMode = 2; }
        Playing = true;
        if (SubMode == 0 && BouncePhase < 0.02f) { BouncePhase = 0.12f; }
        _win.Ch1PlayLabel = "捏住停振";
        if (MicLive)
        {
            MicLive = false;
            _win.Ch1MicLabel = "采集人声";
            Host_PlaySound("ec-audio:mic|action=stop", 0.0f);
        }
        if (SubMode == 2) { CompareMode = 0; UpdateCompareLabel(); }
        AudioOutOn = true;
        AudioEvidenceObserved = true;
        _win.Ch1AudioLabel = "静音停止";
        UpdateSubToolbarVisibility();
        DispatchCore("play_audio_source", "toggle", (float)timbreKind, SourceCode());
        if (SubMode == 2 && timbreKind == 3)
        {
            StartRulerPluck();
        }
        else
        {
            RulerPluckActive = false;
            RulerEnv = 1.0f;
            RulerDecayAge = 0.0f;
            PushLiveAudioParams();
        }
        Sync();
    }

    public void StopAudioAndMicSilent()
    {
        RulerPluckActive = false;
        if (AudioOutOn)
        {
            AudioOutOn = false;
            _win.Ch1AudioLabel = "发声试听";
            Host_PlaySound("ec-audio:stop", 0.0f);
        }
        if (MicLive)
        {
            MicLive = false;
            _win.Ch1MicLabel = "采集人声";
            Host_PlaySound("ec-audio:mic|action=stop", 0.0f);
        }
    }

    public void ToggleMicCapture()
    {
        if (SubMode != 2)
        {
            SubMode = 2;
            UpdateSubToolbarVisibility();
        }
        MicLive = !MicLive;
        _win.Ch1MicLabel = MicLive ? "停止采集" : "采集人声";
        if (MicLive)
        {
            if (AudioOutOn)
            {
                AudioOutOn = false;
                _win.Ch1AudioLabel = "发声试听";
                Host_PlaySound("ec-audio:stop", 0.0f);
            }
            CompareMode = 1;
            AudioEvidenceObserved = true;
            UpdateCompareLabel();
            Host_PlaySound("ec-audio:mic|action=start", 1.0f);
            DispatchCore("toggle_mic", "toggle", 1.0f, "on");
        }
        else
        {
            Host_PlaySound("ec-audio:mic|action=stop", 0.0f);
            DispatchCore("toggle_mic", "toggle", 0.0f, "off");
        }
        Sync();
    }

    public void CaptureVoiceSlot(bool isB)
    {
        if (SubMode != 2)
        {
            SubMode = 2;
            UpdateSubToolbarVisibility();
        }
        AudioEvidenceObserved = true;
        string slotCode = isB ? "B" : "A";
        Host_PlaySound("ec-audio:capture|slot=" + slotCode, 1.0f);
        DispatchCore("capture_voice_slot", "toggle", isB ? 2.0f : 1.0f, isB ? "slot_b" : "slot_a");
        if (isB) { HasSlotB = true; } else { HasSlotA = true; }
        CompareMode = (HasSlotA && HasSlotB) ? 2 : 1;
        UpdateCompareLabel();
        Sync();
    }

    public void CycleCompareMode()
    {
        if (SubMode != 2)
        {
            SubMode = 2;
            UpdateSubToolbarVisibility();
        }
        CompareMode = (CompareMode + 1) % 3;
        UpdateCompareLabel();
        if (CompareMode == 1 && !MicLive && VoiceSourceTag == "off")
        {
            Host_PlaySound("ec-audio:demo_voice|slot=live|preset=vowel_a", 1.0f);
        }
        else if (CompareMode == 2 && (!HasSlotA || !HasSlotB))
        {
            if (!HasSlotA) { Host_PlaySound("ec-audio:demo_voice|slot=A|preset=soft_high", 1.0f); }
            if (!HasSlotB) { Host_PlaySound("ec-audio:demo_voice|slot=B|preset=loud_low", 1.0f); }
        }
        AudioEvidenceObserved = true;
        DispatchCore("set_compare_mode", "toggle", (float)CompareMode, CompareMode == 2 ? "voice_a_vs_b" : (CompareMode == 1 ? "voice_vs_ref" : "sim"));
        Sync();
    }

    private void UpdateCompareLabel()
    {
        _win.Ch1CompareLabel = CompareMode == 0 ? "仿真双轨" : (CompareMode == 1 ? "人声vs音叉" : "人声A vs B");
    }

    public void ReplayNextSlot()
    {
        if (!HasSlotA && !HasSlotB)
        {
            Host_PlaySound("ec-audio:demo_voice|slot=A|preset=soft_high", 1.0f);
            Host_PlaySound("ec-audio:demo_voice|slot=B|preset=loud_low", 1.0f);
            HasSlotA = true;
            HasSlotB = true;
            CompareMode = 2;
            UpdateCompareLabel();
        }
        bool playB = _replayNextB && HasSlotB;
        if (!HasSlotA && HasSlotB) { playB = true; }
        _replayNextB = !playB;
        AudioEvidenceObserved = true;
        Host_PlaySound(playB ? "ec-audio:replay|slot=B" : "ec-audio:replay|slot=A", 0.85f);
        DispatchCore("play_audio_source", "toggle", playB ? 2.0f : 1.0f, playB ? "replay_b" : "replay_a");
        Sync();
    }

    private static int ParseSignedInt(string s)
    {
        if (s == null || s.Length == 0) { return 0; }
        bool neg = false;
        int p = 0;
        if (s.Substring(0, 1) == "-") { neg = true; p = 1; }
        string digits = "0123456789";
        int val = 0;
        while (p < s.Length)
        {
            int d = digits.IndexOf(s.Substring(p, 1));
            if (d < 0) { break; }
            val = val * 10 + d;
            p = p + 1;
        }
        return neg ? -val : val;
    }

    private static float ParseFloatSimple(string s)
    {
        if (s == null || s.Length == 0) { return 0.0f; }
        bool neg = false;
        string work = s;
        if (work.Substring(0, 1) == "-") { neg = true; work = work.Substring(1); }
        var parts = work.Split(".");
        int whole = parts.Length > 0 ? ParseSignedInt(parts[0]) : 0;
        float frac = 0.0f;
        if (parts.Length >= 2 && parts[1].Length > 0)
        {
            int fInt = ParseSignedInt(parts[1]);
            float div = 1.0f;
            int k = 0;
            while (k < parts[1].Length) { div = div * 10.0f; k = k + 1; }
            frac = (float)fInt / div;
        }
        float v = (float)whole + frac;
        return neg ? -v : v;
    }

    private static float[] ParseScaledArray(string csv, int expectedLen, float scale)
    {
        float[] arr = new float[0];
        if (csv != null && csv.Length > 0)
        {
            var items = csv.Split(",");
            int i = 0;
            while (i < items.Length && i < expectedLen)
            {
                arr.Push((float)ParseSignedInt(items[i]) * scale);
                i = i + 1;
            }
        }
        while (arr.Length < expectedLen) { arr.Push(0.0f); }
        return arr;
    }

    public void OnNativeAudioTelemetry(string payload)
    {
        if (payload == null || payload.Length == 0) { return; }
        var f = payload.Split("|");
        if (f.Length < 19) { return; }

        VoiceSourceTag = f[0];
        MicLive = (f[1] == "1");
        HasSlotA = (f[2] == "1");
        HasSlotB = (f[3] == "1");
        MicPitchHz = ParseFloatSimple(f[4]);
        MicRmsPct = ParseFloatSimple(f[5]);
        MicDb = ParseFloatSimple(f[6]);
        MicVoiced = (f[7] == "1");
        float[] liveWave = ParseScaledArray(f[8], 64, 0.01f);
        float[] liveFft = ParseScaledArray(f[9], 24, 0.01f);
        SlotAPitchHz = ParseFloatSimple(f[10]);
        SlotARmsPct = ParseFloatSimple(f[11]);
        float[] aWave = ParseScaledArray(f[13], 64, 0.01f);
        SlotBPitchHz = ParseFloatSimple(f[14]);
        SlotBRmsPct = ParseFloatSimple(f[15]);
        float[] bWave = ParseScaledArray(f[17], 64, 0.01f);
        CompareSummary = f[18];

        _win.Ch1MicLabel = MicLive ? "停止采集" : "采集人声";
        if (_win.ScopeCanvas != null)
        {
            _win.ScopeCanvas.ApplyVoiceState(
                CompareMode, AudioOutOn, MicLive, VoiceSourceTag,
                HasSlotA, HasSlotB, MicPitchHz, MicRmsPct, MicDb, MicVoiced,
                liveWave, SlotAPitchHz, SlotARmsPct, aWave,
                SlotBPitchHz, SlotBRmsPct, bWave, CompareSummary);
        }
        if (_win.RightChartCard != null)
        {
            _win.RightChartCard.ApplyVoiceTelemetry(
                VoiceSourceTag, MicLive, HasSlotA, HasSlotB,
                MicPitchHz, MicRmsPct, MicDb, MicVoiced,
                liveWave, liveFft,
                SlotAPitchHz, SlotARmsPct, aWave,
                SlotBPitchHz, SlotBRmsPct, bWave,
                CompareSummary);
        }
        if (_win.ActiveRoute == 1 && _win.Stage != null)
        {
            _win.Stage.SyncAll();
        }
    }

    public void Wire()
    {
        if (_win.BtnCh1ModeFork != null) { _win.BtnCh1ModeFork.Click += (object s, RoutedEventArgs e) => { SetSubMode(0); }; }
        if (_win.BtnCh1ModeVacuum != null) { _win.BtnCh1ModeVacuum.Click += (object s, RoutedEventArgs e) => { SetSubMode(1); }; }
        if (_win.BtnCh1ModeScope != null) { _win.BtnCh1ModeScope.Click += (object s, RoutedEventArgs e) => { SetSubMode(2); }; }

        if (_win.ScopeCanvas != null)
        {
            _win.ScopeCanvas.OnScopeClickedFreq = (float targetFreq) => {
                int rounded = ((int)((targetFreq + 5.0f) / 10.0f)) * 10;
                FreqHz = Math.Clampf((float)rounded, 150.0f, 1000.0f);
                DispatchCore("set_channel_a_freq", "drag_end", FreqHz, "");
                if (SubMode == 2 && Timbre == 3) { StartRulerPluck(); }
                else { PushLiveAudioParams(); }
                Sync();
            };
        }
        if (_win.BtnCh1Low != null) { _win.BtnCh1Low.Click += (object s, RoutedEventArgs e) => { FreqHz = 220.0f; DispatchCore("set_channel_a_freq", "toggle", FreqHz, ""); PushLiveAudioParams(); Sync(); }; }
        if (_win.BtnCh1Mid != null) { _win.BtnCh1Mid.Click += (object s, RoutedEventArgs e) => { FreqHz = 440.0f; DispatchCore("set_channel_a_freq", "toggle", FreqHz, ""); PushLiveAudioParams(); Sync(); }; }
        if (_win.BtnCh1High != null) { _win.BtnCh1High.Click += (object s, RoutedEventArgs e) => { FreqHz = 880.0f; DispatchCore("set_channel_a_freq", "toggle", FreqHz, ""); PushLiveAudioParams(); Sync(); }; }
        if (_win.BtnCh1AmpDown != null) { _win.BtnCh1AmpDown.Click += (object s, RoutedEventArgs e) => { AmpNorm = Math.Clampf(AmpNorm - 0.15f, 0.15f, 1.0f); DispatchCore("set_channel_a_amp", "drag_end", AmpNorm, ""); PushLiveAudioParams(); Sync(); }; }
        if (_win.BtnCh1AmpUp != null) { _win.BtnCh1AmpUp.Click += (object s, RoutedEventArgs e) => { AmpNorm = Math.Clampf(AmpNorm + 0.15f, 0.15f, 1.0f); DispatchCore("set_channel_a_amp", "drag_end", AmpNorm, ""); PushLiveAudioParams(); Sync(); }; }

        if (_win.BtnCh1VacAtm != null) { _win.BtnCh1VacAtm.Click += (object s, RoutedEventArgs e) => { if (_win.Stage != null) { _win.Stage.Ch1PressureKpa = 101.3f; _win.Stage.Ch1Pumping = false; DispatchPressureCore(101.3f); PushLiveAudioParams(); Sync(); } }; }
        if (_win.BtnCh1VacMid != null) { _win.BtnCh1VacMid.Click += (object s, RoutedEventArgs e) => { if (_win.Stage != null) { _win.Stage.Ch1PressureKpa = 32.0f; _win.Stage.Ch1Pumping = false; DispatchPressureCore(32.0f); PushLiveAudioParams(); Sync(); } }; }
        if (_win.BtnCh1VacLow != null) { _win.BtnCh1VacLow.Click += (object s, RoutedEventArgs e) => { if (_win.Stage != null) { _win.Stage.Ch1PressureKpa = 0.1f; _win.Stage.Ch1Pumping = false; DispatchPressureCore(0.1f); PushLiveAudioParams(); Sync(); } }; }

        // In Oscilloscope sub-experiment, clicking any sound source immediately plays & displays its waveform!
        if (_win.BtnCh1TimbreSine != null) { _win.BtnCh1TimbreSine.Click += (object s, RoutedEventArgs e) => { TriggerPluckOrTone(0); }; }
        if (_win.BtnCh1TimbreFlute != null) { _win.BtnCh1TimbreFlute.Click += (object s, RoutedEventArgs e) => { TriggerPluckOrTone(1); }; }
        if (_win.BtnCh1TimbreViolin != null) { _win.BtnCh1TimbreViolin.Click += (object s, RoutedEventArgs e) => { TriggerPluckOrTone(2); }; }
        if (_win.BtnCh1TimbreRuler != null) { _win.BtnCh1TimbreRuler.Click += (object s, RoutedEventArgs e) => { TriggerPluckOrTone(3); }; }
        if (_win.BtnCh1TimbreNoise != null) { _win.BtnCh1TimbreNoise.Click += (object s, RoutedEventArgs e) => { TriggerPluckOrTone(4); }; }

        if (_win.BtnCh1RecA != null) { _win.BtnCh1RecA.Click += (object s, RoutedEventArgs e) => { CaptureVoiceSlot(false); }; }
        if (_win.BtnCh1RecB != null) { _win.BtnCh1RecB.Click += (object s, RoutedEventArgs e) => { CaptureVoiceSlot(true); }; }
        if (_win.BtnCh1CompareMode != null) { _win.BtnCh1CompareMode.Click += (object s, RoutedEventArgs e) => { CycleCompareMode(); }; }
        if (_win.BtnCh1Replay != null) { _win.BtnCh1Replay.Click += (object s, RoutedEventArgs e) => { ReplayNextSlot(); }; }
        if (_win.BtnCh1PlayPause != null)
        {
            _win.BtnCh1PlayPause.Click += (object s, RoutedEventArgs e) => {
                SetForkVibrating(!Playing, true);
            };
        }
    }

    public void Sync()
    {
        if (SubMode == 0 && !Playing && AudioOutOn)
        {
            AudioOutOn = false;
            _win.Ch1AudioLabel = "敲响试听";
            Host_PlaySound("ec-audio:stop", 0.0f);
        }
        InquiryLabState st = _win.StateCh1;
        string hiId = (st != null && st.ActiveHighlight != null) ? st.ActiveHighlight.TargetElementId : "";
        UpdateSubToolbarVisibility();
        if (_win.ActiveRoute == 1) { _win.Instruments.ReadInstrument(); }
        if (_win.SourceCanvas != null) { _win.SourceCanvas.SetWaveState(FreqHz, AmpNorm, PhaseRad, Timbre); }
        if (_win.ScopeCanvas != null)
        {
            _win.ScopeCanvas.CompareMode = CompareMode;
            _win.ScopeCanvas.AudioPlaying = AudioOutOn;
            _win.ScopeCanvas.MicLive = MicLive;
            _win.ScopeCanvas.RulerEnv = EffectiveRulerEnv();
            _win.ScopeCanvas.RulerDecaying = (SubMode == 2 && Timbre == 3 && RulerPluckActive);
            _win.ScopeCanvas.SetWaveState(FreqHz, EffectiveAmpNorm(), PhaseRad, Timbre, hiId);
        }

        float effFreqRead = SubMode == 1 ? 920.0f : FreqHz;
        int freqInt = (int)(effFreqRead + 0.5f);
        int ampPct = (int)(EffectiveAmpNorm() * 100.0f + 0.5f);
        float cyclesIn10Ms = effFreqRead * 0.010f;
        _win.Ch1WaveFeatureText = SourceNameCn() + " · " + LabPresetsCatalog.Fmt1(cyclesIn10Ms) + " 周期/10ms";

        if (_win.ActiveRoute == 1)
        {
            if (SubMode == 1 && _win.Stage != null)
            {
                float pKpa = _win.Stage.Ch1PressureKpa;
                float rawDb = LabPresetsCatalog.ComputeBellJarDb(pKpa, 75.0f);
                float db = pKpa <= 0.001f ? 0.0f : Math.Clampf(rawDb + 8.6858896f * LabPresetsCatalog.Ln(AmpNorm), 0.0f, 120.0f);
                _win.TelemetryReadout = LabPresetsCatalog.Fmt1(pKpa) + " kPa · " + LabPresetsCatalog.Fmt1(db) + " dB";
            }
            else if (SubMode == 0 && !Playing)
            {
                _win.TelemetryReadout = "已停振 · " + ("" + freqInt) + " Hz";
            }
            else if (SubMode == 2 && Timbre == 3)
            {
                int envPct = (int)(RulerEnv * 100.0f + 0.5f);
                _win.TelemetryReadout = "钢尺 " + ("" + freqInt) + " Hz · 强度 " + ("" + envPct) + "%";
            }
            else
            {
                string modeTxt = MicLive ? (" · 麦 " + LabPresetsCatalog.Fmt1(MicPitchHz) + "Hz") : "";
                _win.TelemetryReadout = SourceNameCn() + " " + ("" + freqInt) + " Hz · " + ("" + ampPct) + "%" + modeTxt;
            }
        }
        RefreshSnapshot();
        if (_win.ActiveRoute == 1 && st != null) { _win.SnapshotPreview = st.SnapshotJson; }
        if (_win.ActiveRoute == 1 && _win.Stage != null) { _win.Stage.SyncAll(); }
        BindingEngine.Flush();
    }

    public void Step(float dt, InquiryLabState st)
    {
        if (SubMode == 0 && !Playing) { return; }
        if (SubMode == 2 && Timbre == 3 && RulerPluckActive)
        {
            RulerDecayAge = RulerDecayAge + dt;
            if (RulerDecayAge >= RulerDecaySec)
            {
                RulerDecayAge = RulerDecaySec;
                RulerEnv = 0.0f;
                RulerPluckActive = false;
                AudioOutOn = false;
                _win.Ch1AudioLabel = "再拨钢尺";
                _win.DockPrimaryLabel = "再拨钢尺";
                _win.TelemetryReadout = "钢尺已停振 · 点钢尺重拨";
                if (_win.Stage != null) { _win.Stage.SyncAll(); }
                BindingEngine.Flush();
            }
            else
            {
                float tail = RulerDecayAge > (RulerDecaySec - 0.15f) ? ((RulerDecaySec - RulerDecayAge) / 0.15f) : 1.0f;
                RulerEnv = Math.Clampf(LabPresetsCatalog.Exp(-RulerDecayAge * (3.6f / RulerDecaySec)) * tail, 0.0f, 1.0f);
                int envPct = (int)(RulerEnv * 100.0f + 0.5f);
                _win.TelemetryReadout = "钢尺 " + ("" + (int)(FreqHz + 0.5f)) + " Hz · 强度 " + ("" + envPct) + "%";
            }
        }
        float effFreq = SubMode == 1 ? 920.0f : FreqHz;
        PhaseRad = PhaseRad + dt * (effFreq / 440.0f) * 10.5f;
        if (PhaseRad > 628.3185f) { PhaseRad = PhaseRad - 628.3185f; }
        if (SubMode == 0)
        {
            // Parabolic bounce cycle (0..1 per impact): faster fork frequency -> faster impacts
            float bounceHz = 1.65f + (FreqHz / 440.0f) * 0.55f;
            BouncePhase = BouncePhase + dt * bounceHz;
            while (BouncePhase >= 1.0f) { BouncePhase = BouncePhase - 1.0f; }
        }
        float effAmp = EffectiveAmpNorm();
        if (_win.SourceCanvas != null) { _win.SourceCanvas.SetWaveState(FreqHz, effAmp, PhaseRad, Timbre); }
        string hiId = (st.ActiveHighlight != null) ? st.ActiveHighlight.TargetElementId : "";
        if (_win.ScopeCanvas != null && SubMode == 2)
        {
            _win.ScopeCanvas.RulerEnv = EffectiveRulerEnv();
            _win.ScopeCanvas.RulerDecaying = (Timbre == 3 && RulerPluckActive);
            _win.ScopeCanvas.AudioPlaying = AudioOutOn;
            _win.ScopeCanvas.SetWaveState(FreqHz, effAmp, PhaseRad, Timbre, hiId);
        }
        if (_win.RightChartCard != null && SubMode == 2 && Timbre == 3)
        {
            _win.RightChartCard.AmpNorm = effAmp;
            _win.RightChartCard.RulerEnv = RulerEnv;
            _win.RightChartCard.SoundActive = RulerEnv > 0.005f;
            _win.RightChartCard.AudioPlaying = AudioOutOn;
        }
    }

    public void RefreshSnapshot()
    {
        InquiryLabState st = _win.StateCh1;
        if (st == null) { return; }
        float effFreqSnap = SubMode == 1 ? 920.0f : FreqHz;
        int freqInt = (int)(effFreqSnap + 0.5f);
        int ampPct = (int)(AmpNorm * 100.0f + 0.5f);
        string labId = SubMode == 1 ? "ch01_echo_vacuum" : "ch01_oscilloscope";
        string micStr = MicLive ? "true" : "false";
        st.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch01\",\"lab_id\":\"" + labId + "\",\"state\":\"" + st.MisconceptionStatus + "\",\"domain_state\":{\"kind\":\"acoustics\",\"sub_mode\":" + ("" + SubMode) + ",\"freq_hz\":" + ("" + freqInt) + ",\"amp_pct\":" + ("" + ampPct) + ",\"waveform_type\":\"" + SourceCode() + "\",\"mic_live\":" + micStr + ",\"compare_mode\":" + ("" + CompareMode) + "}}";
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.RecordNativeSnapshot(labId, st.SnapshotJson);
        }
    }
}
