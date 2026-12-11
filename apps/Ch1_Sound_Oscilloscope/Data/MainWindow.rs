module EnjoyClass.Ch1Sound;

import Aero.Native;
import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Vibrating tuning fork & longitudinal air-pressure compression wave visualizer.
public class SoundSourceCanvas : CustomDrawElement
{
    public float FreqHz { get; set; } = 440.0f;
    public float AmpNorm { get; set; } = 0.6f; // 0.15 .. 1.0
    public float PhaseRad { get; set; } = 0.0f;
    public int TimbreKind { get; set; } = 0; // 0=Sine(Fork), 1=Flute, 2=Violin

    private uint _colFork = 0u;
    private uint _colAirDense = 0u;
    private uint _colAirSparse = 0u;

    public SoundSourceCanvas() : base()
    {
        _colFork = ParseUtil.ParseColor("#FF1D4ED8");
        _colAirDense = ParseUtil.ParseColor("#FF0D9488");
        _colAirSparse = ParseUtil.ParseColor("#400D9488");
    }

    public override string GetTypeName()
    {
        return "SoundSourceCanvas";
    }

    public void SetWaveState(float freqHz, float ampNorm, float phaseRad, int timbre)
    {
        FreqHz = freqHz;
        AmpNorm = ampNorm;
        PhaseRad = phaseRad;
        TimbreKind = timbre;
        InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 820.0f;
        float h = this.ActualHeight > 80.0f ? this.ActualHeight : 150.0f;

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.CardSurface());
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);
        dc.DrawText("声源振动与空气疏密纵波传播（频率越快，振动越快且波长越短；振幅越大，摆幅与疏密对比越强）", 14.0f, 8.0f, w - 28.0f, 18.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        // Vibrating Tuning Fork on left
        float forkX = 82.0f;
        float cy = h * 0.57f;
        float vibOffset = Math.Sinf(PhaseRad * 2.0f) * (AmpNorm * 9.0f);

        // Handle & base
        dc.DrawLine(forkX, cy + 16.0f, forkX, cy + 44.0f, _colFork, 5.0f);
        dc.FillRoundedRect(forkX - 18.0f, cy + 42.0f, 36.0f, 8.0f, 3.0f, 3.0f, PhysicsThemeTokens.TelemetrySurface());
        // Left & right prongs flexing symmetrically
        dc.DrawLine(forkX - 14.0f, cy + 16.0f, forkX - 14.0f - vibOffset, cy - 34.0f, _colFork, 4.5f);
        dc.DrawLine(forkX + 14.0f, cy + 16.0f, forkX + 14.0f + vibOffset, cy - 34.0f, _colFork, 4.5f);
        dc.DrawLine(forkX - 14.0f, cy + 16.0f, forkX + 14.0f, cy + 16.0f, _colFork, 4.5f);

        // Longitudinal air particle compression waves propagating rightwards
        float startX = 148.0f;
        float spanW = w - startX - 24.0f;
        if (spanW < 60.0f) { return; }

        int cols = 42;
        float kCycles = (FreqHz / 220.0f) * 2.2f; // higher freq -> shorter wavelength
        float twoPi = 6.2831853f;
        int c = 0;
        while (c < cols)
        {
            float u = (float)c / (float)(cols - 1);
            float baseX = startX + u * spanW;
            float wave = Math.Sinf(u * kCycles * twoPi - PhaseRad);
            float dx = wave * (AmpNorm * 9.5f);
            float px = baseX + dx;

            // Density shading: particles bunching together near compression crests
            float density = 0.5f + 0.5f * Math.Sinf(u * kCycles * twoPi - PhaseRad + 1.57f);
            uint pCol = density > 0.55f ? _colAirDense : _colAirSparse;
            float r = 2.6f + density * 1.4f;

            int row = 0;
            while (row < 4)
            {
                float py = (cy - 28.0f) + (float)row * 18.0f;
                dc.FillEllipse(px, py, r, r, pCol);
                row = row + 1;
            }
            c = c + 1;
        }
    }
}

// Dual-trace Oscilloscope (Active Sound Wave vs 440Hz/50% Reference Trace)
public class OscilloscopeCanvas : CustomDrawElement
{
    public float FreqHz { get; set; } = 440.0f;
    public float AmpNorm { get; set; } = 0.6f;
    public float PhaseRad { get; set; } = 0.0f;
    public int TimbreKind { get; set; } = 0;
    public bool ShowReference { get; set; } = true;
    public Action<float> OnScopeClickedFreq;

    private uint _colScopeBg = 0u;
    private uint _colScopeGrid = 0u;
    private uint _colScopeAxis = 0u;
    private uint _colActiveWave = 0u;
    private uint _colRefWave = 0u;
    private uint _colTextMuted = 0u;

    public OscilloscopeCanvas() : base()
    {
        this.Focusable = true;
        _colScopeBg = ParseUtil.ParseColor("#FF0F172A");
        _colScopeGrid = ParseUtil.ParseColor("#FF1E293B");
        _colScopeAxis = ParseUtil.ParseColor("#FF475569");
        _colActiveWave = ParseUtil.ParseColor("#FF38BDF8"); // Bright cyan-cobalt on dark scope
        _colRefWave = ParseUtil.ParseColor("#99F59E0B");    // Amber reference trace
        _colTextMuted = ParseUtil.ParseColor("#FF94A3B8");
    }

    public override string GetTypeName()
    {
        return "OscilloscopeCanvas";
    }

    public void SetWaveState(float freqHz, float ampNorm, float phaseRad, int timbre, bool showRef)
    {
        FreqHz = freqHz;
        AmpNorm = ampNorm;
        PhaseRad = phaseRad;
        TimbreKind = timbre;
        ShowReference = showRef;
        InvalidateDraw();
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        this.Focus();
        float w = this.ActualWidth > 160.0f ? this.ActualWidth : 820.0f;
        float padL = 48.0f;
        float padR = 20.0f;
        float innerW = w - padL - padR;
        if (innerW > 20.0f)
        {
            float normX = Math.Clampf((e.X - this.LayoutX - padL) / innerW, 0.0f, 1.0f);
            float targetFreq = 150.0f + normX * 850.0f; // 150 Hz .. 1000 Hz
            var cb = this.OnScopeClickedFreq;
            if (cb != null) { cb(targetFreq); }
        }
        e.Handled = true;
    }

    private float EvalTimbre(float theta, int timbre)
    {
        if (timbre == 0)
        {
            // Tuning fork: pure sine
            return Math.Sinf(theta);
        }
        if (timbre == 1)
        {
            // Flute-like: fundamental + 2nd + weak 3rd harmonic
            return 0.78f * Math.Sinf(theta) + 0.28f * Math.Sinf(2.0f * theta) + 0.10f * Math.Sinf(3.0f * theta);
        }
        // Violin / sawtooth-like rich harmonics
        return 0.65f * Math.Sinf(theta) - 0.32f * Math.Sinf(2.0f * theta) + 0.21f * Math.Sinf(3.0f * theta) - 0.14f * Math.Sinf(4.0f * theta);
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 160.0f ? this.ActualWidth : 820.0f;
        float h = this.ActualHeight > 100.0f ? this.ActualHeight : 280.0f;
        float padL = 48.0f;
        float padR = 20.0f;
        float padT = 30.0f;
        float padB = 26.0f;
        float innerW = w - padL - padR;
        float innerH = h - padT - padB;
        if (innerW <= 20.0f || innerH <= 20.0f) { return; }

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, _colScopeBg);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.AxisInk(), 1.0f);

        dc.DrawText("实时示波器（时间窗口 0 ~ 10 ms | 点击屏幕横向位置可直接调频）", padL, 8.0f, innerW - 180.0f, 18.0f, "Droid Sans Fallback", 12.0f, _colTextMuted);
        if (ShowReference)
        {
            dc.DrawText("虚线/橙: 440Hz 50% 参考波", w - 185.0f, 8.0f, 170.0f, 18.0f, "Droid Sans Fallback", 11.0f, _colRefWave);
        }

        // Scope graticule (10 x 6)
        int gx = 1;
        while (gx < 10)
        {
            float x = padL + innerW * ((float)gx * 0.1f);
            dc.DrawLine(x, padT, x, padT + innerH, _colScopeGrid, 1.0f);
            gx = gx + 1;
        }
        int gy = 1;
        while (gy < 6)
        {
            float y = padT + innerH * ((float)gy / 6.0f);
            dc.DrawLine(padL, y, padL + innerW, y, _colScopeGrid, 1.0f);
            gy = gy + 1;
        }

        float midY = padT + innerH * 0.5f;
        float maxAmpPx = innerH * 0.42f;
        dc.DrawLine(padL, midY, padL + innerW, midY, _colScopeAxis, 1.2f);
        dc.DrawLine(padL, padT, padL, padT + innerH, _colScopeAxis, 1.2f);
        dc.DrawText("+A", 14.0f, padT + 2.0f, 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, _colTextMuted);
        dc.DrawText("0", 22.0f, midY - 8.0f, 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, _colTextMuted);
        dc.DrawText("-A", 14.0f, padT + innerH - 16.0f, 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, _colTextMuted);
        dc.DrawText("10 ms", padL + innerW - 42.0f, padT + innerH + 4.0f, 44.0f, 16.0f, "Droid Sans Fallback", 11.0f, _colTextMuted);

        float twoPi = 6.2831853f;
        float windowSec = 0.010f; // 10 ms timebase
        int samples = 160;

        // Reference trace (440 Hz, 50% sine)
        if (ShowReference)
        {
            float prevRx = padL;
            float prevRy = midY - Math.Sinf(-PhaseRad) * (maxAmpPx * 0.5f);
            int i = 1;
            while (i <= samples)
            {
                float u = (float)i / (float)samples;
                float rx = padL + u * innerW;
                float theta = twoPi * 440.0f * (u * windowSec) - PhaseRad;
                float ry = midY - Math.Sinf(theta) * (maxAmpPx * 0.5f);
                if (i % 2 == 1)
                {
                    dc.DrawLine(prevRx, prevRy, rx, ry, _colRefWave, 1.5f);
                }
                prevRx = rx;
                prevRy = ry;
                i = i + 1;
            }
        }

        // Active sound trace
        float prevX = padL;
        float prevY = midY - EvalTimbre(-PhaseRad, TimbreKind) * (maxAmpPx * AmpNorm);
        int s = 1;
        while (s <= samples)
        {
            float u = (float)s / (float)samples;
            float x = padL + u * innerW;
            float theta = twoPi * FreqHz * (u * windowSec) - PhaseRad;
            float y = midY - EvalTimbre(theta, TimbreKind) * (maxAmpPx * AmpNorm);
            dc.DrawLine(prevX, prevY, x, y, _colActiveWave, 2.5f);
            prevX = x;
            prevY = y;
            s = s + 1;
        }
    }
}

[Observable]
public partial class MainWindow : Window
{
    public string TelemetryReadout { get; set; } = "f = 440 Hz | A = 60% | T = 2.27 ms";
    public string PlayButtonLabel { get; set; } = "暂停振动";
    public string RefButtonLabel { get; set; } = "隐藏参考波";
    public string WaveFeatureText { get; set; } = "音色: 音叉(纯音正弦波) | 10 ms 窗口内包含 4.4 个完整周期";
    public string MisconceptionBadge { get; set; } = "标签：M_SOUND_PITCH_LOUDNESS | 状态：UNSEEN";
    public string TutorMessage { get; set; } = "先完成上方盲猜预测，再调节频率(音调)、振幅(响度)与音色，对比蓝色实时波与橙色 440Hz 参考波的差异。";
    public string SnapshotPreview { get; set; } = "{\"chapter\":1,\"freq_hz\":440,\"amp_pct\":60,\"timbre\":\"sine\",\"playing\":true}";

    private float _freqHz = 440.0f;
    private float _ampNorm = 0.60f;
    private int _timbre = 0; // 0=sine, 1=flute, 2=violin
    private float _phaseRad = 0.0f;
    private bool _isPlaying = true;
    private bool _showRef = true;
    private int _tagStatus = 0; // 0=UNSEEN, 1=ACTIVE, 2=RESOLVED
    private int _socraticTier = 1;

    public MainWindow()
    {
        this.InitializeComponent();
        this.DataContext = this;
        WireEvents();
        SyncAudioUi();
    }

    private void WireEvents()
    {
        if (this.ScopeCanvas != null)
        {
            this.ScopeCanvas.OnScopeClickedFreq = (float targetFreq) => {
                // Snap to nearest 10 Hz
                int rounded = ((int)((targetFreq + 5.0f) / 10.0f)) * 10;
                _freqHz = Math.Clampf((float)rounded, 150.0f, 1000.0f);
                SyncAudioUi();
            };
        }

        if (this.BtnPitchLow != null) { this.BtnPitchLow.Click += (object s, RoutedEventArgs e) => { _freqHz = 220.0f; SyncAudioUi(); }; }
        if (this.BtnPitchMid != null) { this.BtnPitchMid.Click += (object s, RoutedEventArgs e) => { _freqHz = 440.0f; SyncAudioUi(); }; }
        if (this.BtnPitchHigh != null) { this.BtnPitchHigh.Click += (object s, RoutedEventArgs e) => { _freqHz = 880.0f; SyncAudioUi(); }; }

        if (this.BtnFreqDown != null) { this.BtnFreqDown.Click += (object s, RoutedEventArgs e) => { _freqHz = Math.Clampf(_freqHz - 50.0f, 150.0f, 1000.0f); SyncAudioUi(); }; }
        if (this.BtnFreqUp != null) { this.BtnFreqUp.Click += (object s, RoutedEventArgs e) => { _freqHz = Math.Clampf(_freqHz + 50.0f, 150.0f, 1000.0f); SyncAudioUi(); }; }
        if (this.BtnAmpDown != null) { this.BtnAmpDown.Click += (object s, RoutedEventArgs e) => { _ampNorm = Math.Clampf(_ampNorm - 0.15f, 0.15f, 1.0f); SyncAudioUi(); }; }
        if (this.BtnAmpUp != null) { this.BtnAmpUp.Click += (object s, RoutedEventArgs e) => { _ampNorm = Math.Clampf(_ampNorm + 0.15f, 0.15f, 1.0f); SyncAudioUi(); }; }

        if (this.BtnTimbreSine != null) { this.BtnTimbreSine.Click += (object s, RoutedEventArgs e) => { _timbre = 0; SyncAudioUi(); }; }
        if (this.BtnTimbreFlute != null) { this.BtnTimbreFlute.Click += (object s, RoutedEventArgs e) => { _timbre = 1; SyncAudioUi(); }; }
        if (this.BtnTimbreViolin != null) { this.BtnTimbreViolin.Click += (object s, RoutedEventArgs e) => { _timbre = 2; SyncAudioUi(); }; }

        if (this.BtnPlayPause != null)
        {
            this.BtnPlayPause.Click += (object s, RoutedEventArgs e) => {
                _isPlaying = !_isPlaying;
                PlayButtonLabel = _isPlaying ? "暂停振动" : "继续振动";
                SyncAudioUi();
            };
        }
        if (this.BtnToggleRef != null)
        {
            this.BtnToggleRef.Click += (object s, RoutedEventArgs e) => {
                _showRef = !_showRef;
                RefButtonLabel = _showRef ? "隐藏参考波" : "显示参考波";
                SyncAudioUi();
            };
        }

        if (this.BtnGuessPitch != null)
        {
            this.BtnGuessPitch.Click += (object s, RoutedEventArgs e) => {
                _tagStatus = 1;
                _socraticTier = 1;
                UpdateTutorUi();
            };
        }
        if (this.BtnGuessAmp != null)
        {
            this.BtnGuessAmp.Click += (object s, RoutedEventArgs e) => {
                _tagStatus = 2;
                MisconceptionBadge = "标签：M_SOUND_PITCH_LOUDNESS | 状态：RESOLVED";
                TutorMessage = "预测准确！用力敲击增大了音叉的振幅（响度变大），示波器波形上下变高；而频率（音调）由音叉本身决定，波形疏密不变。";
                BindingEngine.Flush();
            };
        }
        if (this.BtnNextHint != null)
        {
            this.BtnNextHint.Click += (object s, RoutedEventArgs e) => {
                if (_tagStatus == 0) { _tagStatus = 1; }
                if (_socraticTier < 3) { _socraticTier = _socraticTier + 1; }
                UpdateTutorUi();
            };
        }
        if (this.BtnVerifyResolved != null)
        {
            this.BtnVerifyResolved.Click += (object s, RoutedEventArgs e) => {
                _tagStatus = 2;
                MisconceptionBadge = "标签：M_SOUND_PITCH_LOUDNESS | 状态：RESOLVED";
                TutorMessage = "闭环消解完成：音调看疏密(频率 f)，响度看高低(振幅 A)，音色看波形形状(泛音结构)！";
                BindingEngine.Flush();
            };
        }
    }

    private string Fmt2(float v)
    {
        int scaled = (int)(v * 100.0f + 0.5f);
        int whole = scaled / 100;
        int frac = scaled - whole * 100;
        string fStr = frac < 10 ? ("0" + ("" + frac)) : ("" + frac);
        return ("" + whole) + "." + fStr;
    }

    private string Fmt1(float v)
    {
        int scaled = (int)(v * 10.0f + 0.5f);
        int whole = scaled / 10;
        int frac = scaled - whole * 10;
        return ("" + whole) + "." + ("" + frac);
    }

    private void SyncAudioUi()
    {
        if (this.SourceCanvas != null)
        {
            this.SourceCanvas.SetWaveState(_freqHz, _ampNorm, _phaseRad, _timbre);
        }
        if (this.ScopeCanvas != null)
        {
            this.ScopeCanvas.SetWaveState(_freqHz, _ampNorm, _phaseRad, _timbre, _showRef);
        }

        int freqInt = (int)(_freqHz + 0.5f);
        int ampPct = (int)(_ampNorm * 100.0f + 0.5f);
        float periodMs = 1000.0f / _freqHz;
        float cyclesIn10Ms = _freqHz * 0.010f;

        string timbreCn = _timbre == 0 ? "音叉(纯音正弦波)" : (_timbre == 1 ? "长笛(奇偶泛音叠加)" : "小提琴(丰富锯齿泛音)");
        string timbreKey = _timbre == 0 ? "sine" : (_timbre == 1 ? "flute" : "violin");

        TelemetryReadout = "f = " + ("" + freqInt) + " Hz | A = " + ("" + ampPct) + "% | T = " + Fmt2(periodMs) + " ms";
        WaveFeatureText = "音色: " + timbreCn + " | 10 ms 窗口内包含 " + Fmt1(cyclesIn10Ms) + " 个完整周期";
        string playStr = _isPlaying ? "true" : "false";
        SnapshotPreview = "{\"chapter\":1,\"freq_hz\":" + ("" + freqInt) + ",\"amp_pct\":" + ("" + ampPct) + ",\"timbre\":\"" + timbreKey + "\",\"period_ms\":" + Fmt2(periodMs) + ",\"playing\":" + playStr + "}";
        BindingEngine.Flush();
    }

    private void UpdateTutorUi()
    {
        MisconceptionBadge = "标签：M_SOUND_PITCH_LOUDNESS | 状态：ACTIVE（第 " + ("" + _socraticTier) + " 阶）";
        if (_socraticTier == 1)
        {
            TutorMessage = "【一阶|控制变量】保持频率 440 Hz 不变，连续点击「+ 15%」和「- 15%」：对比橙色参考波，蓝色波形的高低变了，疏密（周期个数）变了吗？";
        }
        else if (_socraticTier == 2)
        {
            TutorMessage = "【二阶|对比音调】现在保持振幅不变，点击「高音 880 Hz」：窗口里的波峰数量翻倍了，但波峰的高度有变高吗？";
        }
        else
        {
            TutorMessage = "【三阶|三要素归纳】声音变响只增大振幅（波峰更高），不改变频率（波峰疏密）；音调只由振动频率决定，音色则体现为波形轮廓的毛刺差异。";
        }
        BindingEngine.Flush();
    }

    public void StepGame(float dt)
    {
        if (!_isPlaying) { return; }
        // Advance visual phase smoothly (scaled so 440 Hz is clearly observable at 60fps)
        _phaseRad = _phaseRad + dt * (_freqHz / 440.0f) * 10.5f;
        if (_phaseRad > 628.3185f) { _phaseRad = _phaseRad - 628.3185f; }
        if (this.SourceCanvas != null)
        {
            this.SourceCanvas.SetWaveState(_freqHz, _ampNorm, _phaseRad, _timbre);
        }
        if (this.ScopeCanvas != null)
        {
            this.ScopeCanvas.SetWaveState(_freqHz, _ampNorm, _phaseRad, _timbre, _showRef);
        }
    }
}

public MainWindow CreateMainWindow()
{
    return new MainWindow();
}
