module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Chapter 1 Acoustics Oscilloscope lab controller.
public class Ch1SoundController
{
    private MainWindow _win;
    public float FreqHz { get; set; } = 440.0f;
    public float AmpNorm { get; set; } = 0.60f;
    public int Timbre { get; set; } = 0;
    public float PhaseRad { get; set; } = 0.0f;
    public bool Playing { get; set; } = true;

    public Ch1SoundController(MainWindow win)
    {
        _win = win;
    }

    private void DispatchCore(string controlId, string eventType, float numVal, string strVal)
    {
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.DispatchAction("ch01_oscilloscope", controlId, eventType, numVal, strVal);
        }
    }

    public void Wire()
    {
        if (_win.ScopeCanvas != null)
        {
            _win.ScopeCanvas.OnScopeClickedFreq = (float targetFreq) => {
                int rounded = ((int)((targetFreq + 5.0f) / 10.0f)) * 10;
                FreqHz = Math.Clampf((float)rounded, 150.0f, 1000.0f);
                DispatchCore("set_channel_a_freq", "drag_end", FreqHz, "");
                Sync();
            };
        }
        if (_win.BtnCh1Low != null) { _win.BtnCh1Low.Click += (object s, RoutedEventArgs e) => { FreqHz = 220.0f; DispatchCore("set_channel_a_freq", "toggle", FreqHz, ""); Sync(); }; }
        if (_win.BtnCh1Mid != null) { _win.BtnCh1Mid.Click += (object s, RoutedEventArgs e) => { FreqHz = 440.0f; DispatchCore("set_channel_a_freq", "toggle", FreqHz, ""); Sync(); }; }
        if (_win.BtnCh1High != null) { _win.BtnCh1High.Click += (object s, RoutedEventArgs e) => { FreqHz = 880.0f; DispatchCore("set_channel_a_freq", "toggle", FreqHz, ""); Sync(); }; }
        if (_win.BtnCh1AmpDown != null) { _win.BtnCh1AmpDown.Click += (object s, RoutedEventArgs e) => { AmpNorm = Math.Clampf(AmpNorm - 0.15f, 0.15f, 1.0f); DispatchCore("set_channel_a_amp", "drag_end", AmpNorm, ""); Sync(); }; }
        if (_win.BtnCh1AmpUp != null) { _win.BtnCh1AmpUp.Click += (object s, RoutedEventArgs e) => { AmpNorm = Math.Clampf(AmpNorm + 0.15f, 0.15f, 1.0f); DispatchCore("set_channel_a_amp", "drag_end", AmpNorm, ""); Sync(); }; }
        if (_win.BtnCh1TimbreSine != null) { _win.BtnCh1TimbreSine.Click += (object s, RoutedEventArgs e) => { Timbre = 0; DispatchCore("set_timbre", "toggle", 0.0f, "sine"); Sync(); }; }
        if (_win.BtnCh1TimbreFlute != null) { _win.BtnCh1TimbreFlute.Click += (object s, RoutedEventArgs e) => { Timbre = 1; DispatchCore("set_timbre", "toggle", 1.0f, "flute"); Sync(); }; }
        if (_win.BtnCh1TimbreViolin != null) { _win.BtnCh1TimbreViolin.Click += (object s, RoutedEventArgs e) => { Timbre = 2; DispatchCore("set_timbre", "toggle", 2.0f, "violin"); Sync(); }; }
        if (_win.BtnCh1PlayPause != null)
        {
            _win.BtnCh1PlayPause.Click += (object s, RoutedEventArgs e) => {
                Playing = !Playing;
                _win.Ch1PlayLabel = Playing ? "暂停振动" : "继续振动";
                Sync();
            };
        }
    }

    public void Sync()
    {
        InquiryLabState st = _win.StateCh1;
        string hiId = (st != null && st.ActiveHighlight != null) ? st.ActiveHighlight.TargetElementId : "";
        if (_win.ActiveRoute == 1) { _win.Instruments.ReadInstrument(); }
        if (_win.SourceCanvas != null) { _win.SourceCanvas.SetWaveState(FreqHz, AmpNorm, PhaseRad, Timbre); }
        if (_win.ScopeCanvas != null) { _win.ScopeCanvas.SetWaveState(FreqHz, AmpNorm, PhaseRad, Timbre, hiId); }

        int freqInt = (int)(FreqHz + 0.5f);
        int ampPct = (int)(AmpNorm * 100.0f + 0.5f);
        float cyclesIn10Ms = FreqHz * 0.010f;
        string timbreCn = Timbre == 0 ? "音叉(纯音正弦波)" : (Timbre == 1 ? "长笛(奇偶泛音叠加)" : "小提琴(丰富锯齿泛音)");
        _win.Ch1WaveFeatureText = "音色: " + timbreCn + " | 10 ms 窗口内包含 " + LabPresetsCatalog.Fmt1(cyclesIn10Ms) + " 个完整周期（频率决定音调，振幅决定响度）";

        if (_win.ActiveRoute == 1) { _win.TelemetryReadout = "Ch1 声学 | f = " + ("" + freqInt) + " Hz | A = " + ("" + ampPct) + "%"; }
        RefreshSnapshot();
        if (_win.ActiveRoute == 1 && st != null) { _win.SnapshotPreview = st.SnapshotJson; }
        BindingEngine.Flush();
    }

    public void Step(float dt, InquiryLabState st)
    {
        if (!Playing) { return; }
        PhaseRad = PhaseRad + dt * (FreqHz / 440.0f) * 10.5f;
        if (PhaseRad > 628.3185f) { PhaseRad = PhaseRad - 628.3185f; }
        if (_win.SourceCanvas != null) { _win.SourceCanvas.SetWaveState(FreqHz, AmpNorm, PhaseRad, Timbre); }
        string hiId = (st.ActiveHighlight != null) ? st.ActiveHighlight.TargetElementId : "";
        if (_win.ScopeCanvas != null) { _win.ScopeCanvas.SetWaveState(FreqHz, AmpNorm, PhaseRad, Timbre, hiId); }
    }

    public void RefreshSnapshot()
    {
        InquiryLabState st = _win.StateCh1;
        if (st == null) { return; }
        int freqInt = (int)(FreqHz + 0.5f);
        int ampPct = (int)(AmpNorm * 100.0f + 0.5f);
        string waveType = Timbre == 0 ? "sine" : (Timbre == 1 ? "flute" : "violin");
        st.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch01\",\"lab_id\":\"ch01_oscilloscope\",\"state\":\"" + st.MisconceptionStatus + "\",\"domain_state\":{\"kind\":\"acoustics\",\"freq_hz\":" + ("" + freqInt) + ",\"amp_pct\":" + ("" + ampPct) + ",\"waveform_type\":\"" + waveType + "\"}}";
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.RecordNativeSnapshot("ch01_oscilloscope", st.SnapshotJson);
        }
    }
}
