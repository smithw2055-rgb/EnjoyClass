// @aero-asset guid=5abc7521-ee7f-5f17-a20c-700832a11df6
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Chapter 5 Kinematics Dual-Graph & Free-Drag track controller.
public class Ch5MotionController
{
    private MainWindow _win;
    public int Mode { get; set; } = 0;
    public float TSec { get; set; } = 0.0f;
    public float TMax { get; set; } = 10.0f;
    public bool Playing { get; set; } = false;
    public float InclineDeg { get; set; } = 3.5f;
    private float[] _ts;
    private float[] _ss;
    private float[] _vs;
    private float[] _strobes;

    public Ch5MotionController(MainWindow win)
    {
        _win = win;
        _ts = new float[0];
        _ss = new float[0];
        _vs = new float[0];
        _strobes = new float[0];
        int i = 0;
        while (i < 101)
        {
            _ts.Push(i * 0.1f);
            _ss.Push(0.0f);
            _vs.Push(0.0f);
            i = i + 1;
        }
        int s = 0;
        while (s < 12)
        {
            _strobes.Push(0.0f);
            s = s + 1;
        }
    }

    private void DispatchCore(string controlId, string eventType, float numVal, string strVal)
    {
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.DispatchAction("ch05_dual_graph", controlId, eventType, numVal, strVal);
        }
    }

    public void ConfigureCharts()
    {
        if (_win.ChartST != null)
        {
            _win.ChartST.Title = "路程-时间图像 (s-t) | 青色";
            _win.ChartST.XAxisLabel = "t / s";
            _win.ChartST.YAxisLabel = "s / m";
            _win.ChartST.MinX = 0.0f;
            _win.ChartST.MaxX = TMax;
            _win.ChartST.MinY = 0.0f;
            _win.ChartST.MaxY = 25.0f;
            _win.ChartST.SeriesColorRgba = PhysicsThemeTokens.CobaltPrimary();
            _win.ChartST.OnCursorScrubbed = (float scrubbedT) => {
                Playing = false;
                _win.Ch5PlayLabel = "播放";
                DispatchCore("scrub_time_s", "drag_end", scrubbedT, "");
                SyncAtTime(scrubbedT);
            };
        }
        if (_win.ChartVT != null)
        {
            _win.ChartVT.Title = "速度-时间图像 (v-t) | 琥珀橙";
            _win.ChartVT.XAxisLabel = "t / s";
            _win.ChartVT.YAxisLabel = "v (m/s)";
            _win.ChartVT.MinX = 0.0f;
            _win.ChartVT.MaxX = TMax;
            _win.ChartVT.MinY = 0.0f;
            _win.ChartVT.MaxY = 10.0f;
            _win.ChartVT.SeriesColorRgba = PhysicsThemeTokens.AmberAccent();
            _win.ChartVT.OnCursorScrubbed = (float scrubbedT) => {
                Playing = false;
                _win.Ch5PlayLabel = "播放";
                DispatchCore("scrub_time_s", "drag_end", scrubbedT, "");
                SyncAtTime(scrubbedT);
            };
        }
    }

    public void Wire()
    {
        if (_win.BtnCh5Stationary != null) { _win.BtnCh5Stationary.Click += (object s, RoutedEventArgs e) => { ApplyMode(0); }; }
        if (_win.BtnCh5Uniform != null) { _win.BtnCh5Uniform.Click += (object s, RoutedEventArgs e) => { ApplyMode(1); }; }
        if (_win.BtnCh5Accel != null) { _win.BtnCh5Accel.Click += (object s, RoutedEventArgs e) => { ApplyMode(2); }; }
        if (_win.BtnCh5FreeDrag != null) { _win.BtnCh5FreeDrag.Click += (object s, RoutedEventArgs e) => { ApplyMode(3); }; }
        if (_win.BtnCh5StopSegment != null) { _win.BtnCh5StopSegment.Click += (object s, RoutedEventArgs e) => { ApplyMode(4); }; }

        if (_win.BtnCh5PlayPause != null)
        {
            _win.BtnCh5PlayPause.Click += (object s, RoutedEventArgs e) => {
                Playing = !Playing;
                _win.Ch5PlayLabel = Playing ? "暂停" : "播放";
                BindingEngine.Flush();
            };
        }
        if (_win.BtnCh5Reset != null)
        {
            _win.BtnCh5Reset.Click += (object s, RoutedEventArgs e) => {
                Playing = false;
                _win.Ch5PlayLabel = "播放";
                SyncAtTime(0.0f);
            };
        }
        if (_win.TrackCanvas != null)
        {
            _win.TrackCanvas.OnCartDraggedM = (float newPosM) => {
                if (Mode != 3) { return; }
                int idx = (int)(TSec * 10.0f + 0.5f);
                if (idx < 0) { idx = 0; }
                if (idx > 100) { idx = 100; }
                float prevS = idx > 0 ? _ss[idx - 1] : newPosM;
                float instV = Math.Clampf(Math.Absf(newPosM - prevS) / 0.1f, 0.0f, 6.0f);
                int k = idx;
                while (k < 101)
                {
                    _ss[k] = newPosM;
                    _vs[k] = (k == idx) ? instV : 0.0f;
                    k = k + 1;
                }
                if (_win.ChartST != null) { _win.ChartST.SetSamples(_ts, _ss, 101); }
                if (_win.ChartVT != null) { _win.ChartVT.SetSamples(_ts, _vs, 101); }
                DispatchCore("cart_free_drag_m", "drag_end", newPosM, "");
                SyncAtTime(TSec);
            };
        }
    }

    public void DispatchControl(string controlId, string eventType, float numVal, string strVal)
    {
        DispatchCore(controlId, eventType, numVal, strVal);
    }

    public float AccelMs2()
    {
        float sinRef = Math.Sinf(3.5f * 0.01745329f);
        float sinCur = Math.Sinf(Math.Clampf(InclineDeg, 1.5f, 12.0f) * 0.01745329f);
        return 0.50f * (sinCur / sinRef);
    }

    public float[] SampleSArray() { return _ss; }
    public float[] SampleVArray() { return _vs; }

    public void RecordFreeDragPos(float newPosM)
    {
        float clampedS = Math.Clampf(newPosM, 0.0f, 25.0f);
        int idx = (int)(TSec * 10.0f + 0.5f);
        if (idx < 0) { idx = 0; }
        if (idx > 100) { idx = 100; }
        float prevS = idx > 0 ? _ss[idx - 1] : clampedS;
        float instV = Math.Clampf(Math.Absf(clampedS - prevS) / 0.1f, 0.0f, 6.0f);
        int k = idx;
        while (k < 101)
        {
            _ss[k] = clampedS;
            _vs[k] = (k == idx) ? instV : 0.0f;
            k = k + 1;
        }
        if (_win.ChartST != null) { _win.ChartST.SetSamples(_ts, _ss, 101); }
        if (_win.ChartVT != null) { _win.ChartVT.SetSamples(_ts, _vs, 101); }
        DispatchCore("cart_free_drag_m", "drag_end", clampedS, "");
        SyncAtTime(TSec);
    }

    public float TimeAtDistance(float targetS)
    {
        if (Mode == 0) { return -1.0f; }
        if (Mode == 1) { return targetS / 2.0f; }
        if (Mode == 2)
        {
            float a = AccelMs2();
            return a > 0.01f ? Math.Sqrtf((2.0f * targetS) / a) : -1.0f;
        }
        if (Mode == 4)
        {
            if (targetS <= 5.0f) { return targetS / 2.5f; }
            return 5.0f + (targetS - 5.0f) / 4.0f;
        }
        int i = 0;
        while (i < 101)
        {
            if (_ss[i] >= targetS) { return _ts[i]; }
            i = i + 1;
        }
        return -1.0f;
    }

    public float EvalS(float t)
    {
        if (Mode == 0) { return 5.0f; }
        if (Mode == 1) { return Math.Clampf(2.0f * t, 0.0f, 25.0f); }
        if (Mode == 2)
        {
            float a = AccelMs2();
            float s = 0.5f * a * t * t;
            return s >= 25.0f ? 25.0f : s;
        }
        if (Mode == 4)
        {
            if (t <= 2.0f) { return 2.5f * t; }
            if (t <= 5.0f) { return 5.0f; }
            return Math.Clampf(5.0f + 4.0f * (t - 5.0f), 0.0f, 25.0f);
        }
        int idx = (int)(Math.Clampf(t, 0.0f, TMax) * 10.0f + 0.5f);
        if (idx < 0) { idx = 0; }
        if (idx > 100) { idx = 100; }
        return _ss[idx];
    }

    public float EvalV(float t)
    {
        if (Mode == 0) { return 0.0f; }
        if (Mode == 1) { return (2.0f * t >= 25.0f) ? 0.0f : 2.0f; }
        if (Mode == 2)
        {
            float a = AccelMs2();
            return (0.5f * a * t * t >= 25.0f) ? 0.0f : (a * t);
        }
        if (Mode == 4)
        {
            if (t <= 2.0f) { return 2.5f; }
            if (t <= 5.0f) { return 0.0f; }
            return (5.0f + 4.0f * (t - 5.0f) >= 25.0f) ? 0.0f : 4.0f;
        }
        int idx = (int)(Math.Clampf(t, 0.0f, TMax) * 10.0f + 0.5f);
        if (idx < 0) { idx = 0; }
        if (idx > 100) { idx = 100; }
        return _vs[idx];
    }

    public void ApplyMode(int mode)
    {
        float prevS = EvalS(TSec);
        Mode = mode;
        string modeStr = mode == 0 ? "stationary" : (mode == 1 ? "uniform_linear" : (mode == 2 ? "uniform_accel" : (mode == 3 ? "free_drag" : "stop_segment")));
        DispatchCore("mode_switch", "toggle", (float)mode, modeStr);
        int i = 0;
        if (mode == 3)
        {
            while (i < 101)
            {
                _ss[i] = prevS;
                _vs[i] = 0.0f;
                i = i + 1;
            }
        }
        else
        {
            while (i < 101)
            {
                float t = _ts[i];
                _ss[i] = EvalS(t);
                _vs[i] = EvalV(t);
                i = i + 1;
            }
        }
        if (_win.ChartST != null) { _win.ChartST.SetSamples(_ts, _ss, 101); }
        if (_win.ChartVT != null) { _win.ChartVT.SetSamples(_ts, _vs, 101); }
        if (_win.StateCh5 != null && _win.StateCh5.StageIndex < 2 && mode != 0) { _win.StateCh5.StageIndex = 2; }
        SyncAtTime(TSec);
        if (_win.ActiveRoute == 5) { _win.BookMap.SyncSidebarFromActiveState(); }
    }

    public void SyncAtTime(float tSec)
    {
        TSec = Math.Clampf(tSec, 0.0f, TMax);
        float sVal = EvalS(TSec);
        if (_win.ActiveRoute == 5) { _win.Instruments.ReadInstrument(); }
        float vVal = EvalV(TSec);

        int strobeCount = 0;
        float st = 0.0f;
        while (st <= TSec && strobeCount < 11)
        {
            _strobes[strobeCount] = EvalS(st);
            strobeCount = strobeCount + 1;
            st = st + 1.0f;
        }

        if (_win.TrackCanvas != null) { _win.TrackCanvas.SetState(TSec, sVal, vVal, _strobes, strobeCount, Mode == 3); }
        if (_win.ChartST != null) { _win.ChartST.SetCursor(TSec, sVal); }
        if (_win.ChartVT != null) { _win.ChartVT.SetCursor(TSec, vVal); }

        if (_win.ActiveRoute == 5)
        {
            _win.TelemetryReadout = "t=" + LabPresetsCatalog.Fmt1(TSec) + "s · s=" + LabPresetsCatalog.Fmt1(sVal) + "m · v=" + LabPresetsCatalog.Fmt1(vVal) + "m/s";
        }
        RefreshSnapshot();
        if (_win.ActiveRoute == 5 && _win.StateCh5 != null) { _win.SnapshotPreview = _win.StateCh5.SnapshotJson; }
        if (_win.ActiveRoute == 5 && _win.Stage != null) { _win.Stage.SyncAll(); }
        BindingEngine.Flush();
    }

    public void Step(float dt)
    {
        if (!Playing) { return; }
        float nextT = TSec + dt;
        if (nextT >= TMax)
        {
            nextT = TMax;
            Playing = false;
            _win.Ch5PlayLabel = "播放";
        }
        SyncAtTime(nextT);
    }

    public void RefreshSnapshot()
    {
        InquiryLabState st = _win.StateCh5;
        if (st == null) { return; }
        float sVal = EvalS(TSec);
        float vVal = EvalV(TSec);
        string modeStr = Mode == 0 ? "stationary" : (Mode == 1 ? "uniform_linear" : (Mode == 2 ? "uniform_accel" : (Mode == 3 ? "free_drag" : "stop_segment")));
        st.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch05\",\"lab_id\":\"ch05_dual_graph\",\"state\":\"" + st.MisconceptionStatus + "\",\"domain_state\":{\"kind\":\"kinematics\",\"mode\":\"" + modeStr + "\",\"t_s\":" + LabPresetsCatalog.Fmt1(TSec) + ",\"s_m\":" + LabPresetsCatalog.Fmt1(sVal) + ",\"v_ms\":" + LabPresetsCatalog.Fmt1(vVal) + "}}";
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.RecordNativeSnapshot("ch05_dual_graph", st.SnapshotJson);
        }
    }
}
