module EnjoyClass.Ch5DualGraph;

import Aero.Native;
import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// 2D Linear Motion Track with cobalt ruler, cart, amber velocity vector & teal strobe marks.
public class MotionTrackCanvas : CustomDrawElement
{
    public float PositionM { get; set; } = 5.0f;
    public float VelocityMs { get; set; } = 0.0f;
    public float MaxTrackM { get; set; } = 25.0f;
    public float CurrentTimeSec { get; set; } = 0.0f;

    private float[] _strobePositions;
    private int _strobeCount = 0;

    public MotionTrackCanvas() : base()
    {
        _strobePositions = new float[0];
        int i = 0;
        while (i < 12)
        {
            _strobePositions.Push(0.0f);
            i = i + 1;
        }
    }

    public override string GetTypeName()
    {
        return "MotionTrackCanvas";
    }

    public void SetState(float tSec, float posM, float velMs, float[] strobes, int strobeCount)
    {
        CurrentTimeSec = tSec;
        PositionM = posM;
        VelocityMs = velMs;
        if (strobeCount > 12) { strobeCount = 12; }
        if (strobeCount < 0) { strobeCount = 0; }
        _strobeCount = strobeCount;
        int i = 0;
        while (i < strobeCount)
        {
            _strobePositions[i] = strobes[i];
            i = i + 1;
        }
        InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 860.0f;
        float h = this.ActualHeight > 100.0f ? this.ActualHeight : 180.0f;
        float padX = 44.0f;
        float railY = h - 52.0f;
        float railW = w - padX * 2.0f;
        if (railW <= 20.0f) { return; }

        // Card container
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.CardSurface());
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);
        dc.DrawText("直线运动实验轨道（点击下方任意图表可双向拖动回放时刻）", 16.0f, 10.0f, w - 32.0f, 20.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        // Track rail & meter ticks (0 m .. 25 m)
        dc.DrawLine(padX, railY, padX + railW, railY, PhysicsThemeTokens.AxisInk(), 2.5f);
        int tick = 0;
        while (tick <= 5)
        {
            float frac = tick * 0.2f;
            float tx = padX + railW * frac;
            dc.DrawLine(tx, railY, tx, railY + 10.0f, PhysicsThemeTokens.AxisInk(), 1.5f);
            string label = ("" + (tick * 5)) + " m";
            dc.DrawText(label, tx - 16.0f, railY + 14.0f, 36.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());
            tick = tick + 1;
        }

        // Teal strobe afterimages (equal dt snapshots)
        int si = 0;
        while (si < _strobeCount)
        {
            float sn = Math.Clampf(_strobePositions[si] / MaxTrackM, 0.0f, 1.0f);
            float sx = padX + sn * railW;
            dc.StrokeRoundedRect(sx - 18.0f, railY - 30.0f, 36.0f, 22.0f, 4.0f, 4.0f, PhysicsThemeTokens.TealSecondary(), 1.2f);
            si = si + 1;
        }

        // Cart body (Cobalt)
        float normPos = Math.Clampf(PositionM / MaxTrackM, 0.0f, 1.0f);
        float cartX = padX + normPos * railW;
        dc.FillRoundedRect(cartX - 22.0f, railY - 34.0f, 44.0f, 24.0f, 5.0f, 5.0f, PhysicsThemeTokens.CobaltPrimary());
        dc.FillEllipse(cartX - 12.0f, railY - 7.0f, 6.0f, 6.0f, PhysicsThemeTokens.TelemetrySurface());
        dc.FillEllipse(cartX + 12.0f, railY - 7.0f, 6.0f, 6.0f, PhysicsThemeTokens.TelemetrySurface());

        // Velocity vector arrow (Amber)
        if (VelocityMs > 0.05f)
        {
            float arrowLen = Math.Clampf(VelocityMs * 22.0f, 14.0f, 130.0f);
            float ay = railY - 46.0f;
            dc.DrawLine(cartX, ay, cartX + arrowLen, ay, PhysicsThemeTokens.AmberAccent(), 3.0f);
            dc.DrawLine(cartX + arrowLen, ay, cartX + arrowLen - 8.0f, ay - 5.0f, PhysicsThemeTokens.AmberAccent(), 2.5f);
            dc.DrawLine(cartX + arrowLen, ay, cartX + arrowLen - 8.0f, ay + 5.0f, PhysicsThemeTokens.AmberAccent(), 2.5f);
        }
    }
}

[Observable]
public partial class MainWindow : Window
{
    public string TelemetryReadout { get; set; } = "t = 0.0 s  |  s = 5.0 m  |  v = 0.0 m/s";
    public string PlayButtonLabel { get; set; } = "播放";
    public string MisconceptionBadge { get; set; } = "标签：M_MOTION_GRAPH_CONFUSE | 状态：UNSEEN";
    public string TutorMessage { get; set; } = "先完成上方盲猜预测，再切换「静止 / 匀速 / 加速」或拖动曲线观察 s-t 与 v-t 水平线的区别。";
    public string SnapshotPreview { get; set; } = "{\"chapter\":5,\"experiment\":1,\"mode\":\"stationary\",\"t_s\":0.0,\"s_m\":5.0,\"v_ms\":0.0}";

    private int _mode = 0; // 0=Stationary, 1=UniformLinear, 2=UniformAccel
    private float _tSec = 0.0f;
    private float _tMax = 10.0f;
    private bool _isPlaying = false;
    private int _tagStatus = 0; // 0=UNSEEN, 1=ACTIVE, 2=RESOLVED
    private int _socraticTier = 1;

    private float[] _ts;
    private float[] _ss;
    private float[] _vs;
    private float[] _strobes;

    public MainWindow()
    {
        this.InitializeComponent();
        this.DataContext = this;
        InitArrays();
        ConfigureCharts();
        WireEvents();
        ApplyMode(0);
        BindingEngine.Flush();
    }

    private void InitArrays()
    {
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

    private void ConfigureCharts()
    {
        if (this.ChartST != null)
        {
            this.ChartST.Title = "路程-时间图像 (s-t) | 钴蓝";
            this.ChartST.XAxisLabel = "t / s";
            this.ChartST.YAxisLabel = "s / m";
            this.ChartST.MinX = 0.0f;
            this.ChartST.MaxX = _tMax;
            this.ChartST.MinY = 0.0f;
            this.ChartST.MaxY = 25.0f;
            this.ChartST.SeriesColorRgba = PhysicsThemeTokens.CobaltPrimary();
            this.ChartST.OnCursorScrubbed = (float scrubbedT) => {
                _isPlaying = false;
                PlayButtonLabel = "播放";
                SyncAtTime(scrubbedT);
            };
        }
        if (this.ChartVT != null)
        {
            this.ChartVT.Title = "速度-时间图像 (v-t) | 琥珀橙";
            this.ChartVT.XAxisLabel = "t / s";
            this.ChartVT.YAxisLabel = "v (m/s)";
            this.ChartVT.MinX = 0.0f;
            this.ChartVT.MaxX = _tMax;
            this.ChartVT.MinY = 0.0f;
            this.ChartVT.MaxY = 6.0f;
            this.ChartVT.SeriesColorRgba = PhysicsThemeTokens.AmberAccent();
            this.ChartVT.OnCursorScrubbed = (float scrubbedT) => {
                _isPlaying = false;
                PlayButtonLabel = "播放";
                SyncAtTime(scrubbedT);
            };
        }
    }

    private void WireEvents()
    {
        if (this.BtnStationary != null) { this.BtnStationary.Click += (object s, RoutedEventArgs e) => { ApplyMode(0); }; }
        if (this.BtnUniform != null) { this.BtnUniform.Click += (object s, RoutedEventArgs e) => { ApplyMode(1); }; }
        if (this.BtnAccel != null) { this.BtnAccel.Click += (object s, RoutedEventArgs e) => { ApplyMode(2); }; }
        if (this.BtnPlayPause != null)
        {
            this.BtnPlayPause.Click += (object s, RoutedEventArgs e) => {
                _isPlaying = !_isPlaying;
                PlayButtonLabel = _isPlaying ? "暂停" : "播放";
                BindingEngine.Flush();
            };
        }
        if (this.BtnReset != null)
        {
            this.BtnReset.Click += (object s, RoutedEventArgs e) => {
                _isPlaying = false;
                PlayButtonLabel = "播放";
                SyncAtTime(0.0f);
            };
        }
        if (this.BtnGuessUniform != null)
        {
            this.BtnGuessUniform.Click += (object s, RoutedEventArgs e) => {
                _tagStatus = 1;
                _socraticTier = 1;
                UpdateTutorUi();
            };
        }
        if (this.BtnGuessStationary != null)
        {
            this.BtnGuessStationary.Click += (object s, RoutedEventArgs e) => {
                _tagStatus = 2;
                TutorMessage = "预测准确！s-t 水平线表示路程不随时间改变（静止）。试着切到「匀速 (2 m/s)」看看哪张图变成了水平线。";
                MisconceptionBadge = "标签：M_MOTION_GRAPH_CONFUSE | 状态：RESOLVED";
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
                MisconceptionBadge = "标签：M_MOTION_GRAPH_CONFUSE | 状态：RESOLVED";
                TutorMessage = "闭环消解完成：s-t 水平线 = 静止，v-t 非零水平线 = 匀速直线运动。可以进入实验 2 极值赛道继续挑战。";
                BindingEngine.Flush();
            };
        }
    }

    private float EvalS(float t)
    {
        if (_mode == 0) { return 5.0f; }
        if (_mode == 1) { return 2.0f * t; }
        return 0.25f * t * t;
    }

    private float EvalV(float t)
    {
        if (_mode == 0) { return 0.0f; }
        if (_mode == 1) { return 2.0f; }
        return 0.5f * t;
    }

    private void ApplyMode(int mode)
    {
        _mode = mode;
        int i = 0;
        while (i < 101)
        {
            float t = _ts[i];
            _ss[i] = EvalS(t);
            _vs[i] = EvalV(t);
            i = i + 1;
        }
        if (this.ChartST != null) { this.ChartST.SetSamples(_ts, _ss, 101); }
        if (this.ChartVT != null) { this.ChartVT.SetSamples(_ts, _vs, 101); }
        SyncAtTime(_tSec);
    }

    private string Fmt1(float v)
    {
        int scaled = (int)(v * 10.0f + 0.5f);
        int whole = scaled / 10;
        int frac = scaled - whole * 10;
        return ("" + whole) + "." + ("" + frac);
    }

    private void SyncAtTime(float tSec)
    {
        _tSec = Math.Clampf(tSec, 0.0f, _tMax);
        float sVal = EvalS(_tSec);
        float vVal = EvalV(_tSec);

        int strobeCount = 0;
        float st = 0.0f;
        while (st <= _tSec && strobeCount < 11)
        {
            _strobes[strobeCount] = EvalS(st);
            strobeCount = strobeCount + 1;
            st = st + 1.0f;
        }

        if (this.TrackCanvas != null) { this.TrackCanvas.SetState(_tSec, sVal, vVal, _strobes, strobeCount); }
        if (this.ChartST != null) { this.ChartST.SetCursor(_tSec, sVal); }
        if (this.ChartVT != null) { this.ChartVT.SetCursor(_tSec, vVal); }

        string modeStr = _mode == 0 ? "stationary" : (_mode == 1 ? "uniform_linear" : "uniform_accel");
        TelemetryReadout = "t = " + Fmt1(_tSec) + " s  |  s = " + Fmt1(sVal) + " m  |  v = " + Fmt1(vVal) + " m/s";
        SnapshotPreview = "{\"chapter\":5,\"experiment\":1,\"mode\":\"" + modeStr + "\",\"t_s\":" + Fmt1(_tSec) + ",\"s_m\":" + Fmt1(sVal) + ",\"v_ms\":" + Fmt1(vVal) + "}";
        BindingEngine.Flush();
    }

    private void UpdateTutorUi()
    {
        MisconceptionBadge = "标签：M_MOTION_GRAPH_CONFUSE | 状态：ACTIVE（第 " + ("" + _socraticTier) + " 阶）";
        if (_socraticTier == 1)
        {
            TutorMessage = "【一阶|现象定位】点击顶部「静止 (5 m)」，观察上方 s-t 图和下方 v-t 图分别画出了一条什么样的线？";
        }
        else if (_socraticTier == 2)
        {
            TutorMessage = "【二阶|对比脚手架】切到「匀速 (2 m/s)」并拖动时间游标：s-t 图现在是斜直线，v-t 图反而是水平线——两张图的纵坐标分别代表什么？";
        }
        else
        {
            TutorMessage = "【三阶|迁移检验】总结规律：s-t 水平线意味着位置不变（静止）；v-t 非零水平线才表示速度恒定（匀速直线运动）。";
        }
        BindingEngine.Flush();
    }

    public void StepGame(float dt)
    {
        StepLab(dt);
    }

    public void StepLab(float dt)
    {
        if (!_isPlaying) { return; }
        float nextT = _tSec + dt;
        if (nextT >= _tMax)
        {
            nextT = _tMax;
            _isPlaying = false;
            PlayButtonLabel = "播放";
        }
        SyncAtTime(nextT);
    }
}

public MainWindow CreateMainWindow()
{
    return new MainWindow();
}
