module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// 统一暖纸质数学互动舞台（支持全 42 节 + 23 压轴模型）：
// - WorkbenchMode=false：用于同步课与压轴页内的紧凑暖纸矢量图
// - WorkbenchMode=true ：全屏三栏设计图 2 风格（左预测/解析/挑战达成，中纯白发光画板，右自适应「参数调节」或「几何操控」，底栏悬浮控制）
public class MathDiagramStage : CustomDrawElement
{
    public int Chapter { get; set; } = 1;       // 1..12
    public int SubMode { get; set; } = 0;       // 0..4
    public int CapstoneId { get; set; } = 0;    // 0=Sync, 1..15=G8, 16..23=G9 Zhongkao (21=ZK-M06 Quadratic)
    public int CurrentStage { get; set; } = 1;
    public float PoseParam { get; set; } = 0.0f;
    public bool ClueHighlight { get; set; } = true;
    public bool AuxLineReveal { get; set; } = false;
    public bool CounterExampleOn { get; set; } = false;
    public int CaseIndex { get; set; } = 0;
    public string CounterExampleLabel { get; set; } = "";
    public float AnimClock { get; private set; } = 0.0f;

    public float OrbitYaw { get; set; } = 0.58f;
    public float OrbitPitch { get; set; } = 0.38f;
    public bool AutoPlay { get; set; } = false;
    public float DragNormX { get; set; } = 0.5f;
    public float DragNormY { get; set; } = 0.5f;
    public float DragLocalX { get; set; } = -1.0f;
    public float DragLocalY { get; set; } = -1.0f;
    public bool HasCustomDrag { get; set; } = false;
    public bool ShowTruncatedAxis { get; set; } = false;

    public bool WorkbenchMode { get; set; } = false;
    public bool MinimalChrome { get; set; } = false;
    private bool _outerBackdropDrawn = false;
    public string LessonTitle { get; set; } = "";
    public string LessonSubtitle { get; set; } = "";

    // 函数直操状态
    public float ParamA { get; set; } = 1.0f;
    public float ParamH { get; set; } = 1.0f;
    public float ParamK { get; set; } = -2.0f;
    public float TangentX { get; set; } = 2.0f;
    public bool TangentOn { get; set; } = true;
    public bool ExplanationOpen { get; set; } = true;
    public bool[] PredictChecked { get; private set; }

    // 回调至 MathG8AWorkbenchController
    public Action<int> OnPredictToggled;
    public Action OnInteractiveActivity;
    public Action OnDecodeClue;
    public Action OnToggleAux;
    public Action OnToggleCounter;
    public Action OnToggleCase;
    public Action<float> OnPoseChanged;
    public Action OnResetClicked;
    public Action OnOpenTransfer;
    public Action OnToggleAiDrawer;

    private int _dragMode = 0; // 0=none, 1=A, 2=H/x0, 3=K, 4=vertex, 5=probeP, 6=geomPose, 7=orbit3D, 8=drag2D
    private float _lastDragX = 0.0f;
    private float _lastDragY = 0.0f;
    private float _previewW = 760.0f;
    private float _previewH = 295.0f;
    private float _previewTx = 0.0f;
    private float _previewTy = 0.0f;
    private float _previewS = 1.0f;
    private float _leftX = 16.0f; private float _leftY = 14.0f; private float _leftW = 300.0f; private float _leftH = 680.0f;
    private float _graphX = 334.0f; private float _graphY = 14.0f; private float _graphW = 680.0f; private float _graphH = 620.0f;
    private float _rightX = 1030.0f; private float _rightY = 14.0f; private float _rightW = 286.0f; private float _rightH = 610.0f;
    private float _dockX = 900.0f; private float _dockY = 660.0f; private float _dockW = 486.0f; private float _dockH = 44.0f;
    private float _expHdrY = 306.0f;
    private float _sliderCardH = 88.0f;

    public MathDiagramStage() : base()
    {
        this.Focusable = true;
        PredictChecked = new bool[4];
        PredictChecked[0] = false; PredictChecked[1] = false; PredictChecked[2] = false; PredictChecked[3] = false;
    }

    public override string GetTypeName() { return "MathDiagramStage"; }
    public bool IsDraggingVertex() { return _dragMode == 4; }
    public bool IsAllPredicted() { return PredictChecked[0] && PredictChecked[1] && PredictChecked[2] && PredictChecked[3]; }
    public bool HasAnyPrediction() { return PredictChecked[0] || PredictChecked[1] || PredictChecked[2] || PredictChecked[3]; }

    public int UnlockStage()
    {
        if (Chapter <= 1) { return 1; }
        if (Chapter >= 12) { return 12; }
        return Chapter;
    }

    public bool Is3DStage()
    {
        if (CapstoneId == 5) { return true; }
        if (CapstoneId != 0) { return false; }
        if (Chapter == 3 && SubMode == 2) { return true; }
        if (Chapter == 2 && SubMode == 1) { return true; }
        if (Chapter == 1 && SubMode == 3) { return true; }
        if (Chapter == 4 && SubMode == 1) { return true; }
        if (Chapter == 8 && SubMode == 1) { return true; }
        return false;
    }

    public void ResetOrbit()
    {
        if (Chapter == 2 && SubMode == 1) { OrbitYaw = 0.62f; OrbitPitch = 0.42f; }
        else if ((Chapter == 3 && SubMode == 2) || CapstoneId == 5) { OrbitYaw = 0.56f; OrbitPitch = 0.40f; }
        else { OrbitYaw = 0.34f; OrbitPitch = 0.48f; }
    }

    public string SemanticSliderLabel()
    {
        if (CapstoneId == 1) { return "倍长/截点进度"; }
        if (CapstoneId == 2) { return "旋转/穿线进度"; }
        if (CapstoneId == 3) { return "对称展开角"; }
        if (CapstoneId == 4) { return "夹逼缩放进度"; }
        if (CapstoneId == 5) { return CaseIndex == 0 ? "3D翻折角" : "3D展开进度"; }
        if (CapstoneId == 6) { return "铅垂/旋转进度"; }
        if (CapstoneId == 7) { return "行驶时刻 t"; }
        if (CapstoneId == 8) { return "动点 P 位置"; }
        if (CapstoneId == 9) { return "校准温度进度"; }
        if (CapstoneId == 10) { return "反推步进"; }
        if (CapstoneId == 11) { return "对称动点位置"; }
        if (CapstoneId == 12) { return "参数 m 扫描"; }
        if (CapstoneId == 13) { return "动点 P 位置"; }
        if (CapstoneId == 14) { return "扫线位置 x"; }
        if (CapstoneId == 15) { return "参数 a 探测"; }
        if (CapstoneId != 0) { return "解题推演进度"; }
        if (Chapter == 1)
        {
            if (SubMode == 0) { return CaseIndex == 1 ? "第三边 c" : "顶点 A 的位置"; }
            if (SubMode == 1) { return "重影对齐角"; }
            if (SubMode == 2) { return "圆规摆臂角"; }
            if (SubMode == 3) { return "对称掀页角"; }
            return "等腰开合/三线";
        }
        if (Chapter == 2)
        {
            if (SubMode == 0) { return "被开方数 S"; }
            if (SubMode == 1) { return "水平扫线 y=c"; }
            if (SubMode == 2) { return "圆规落弧进度"; }
            return "放大倍率/测试值";
        }
        if (Chapter == 3)
        {
            if (SubMode == 0) { return "弦图重组进度"; }
            if (SubMode == 1) { return "逆定理检验进度"; }
            return CaseIndex == 0 ? "3D翻折角" : "3D展开进度";
        }
        if (Chapter == 4) { return SubMode == 0 ? "点 P 的横坐标" : "平移/3D掀页角"; }
        if (Chapter == 5)
        {
            if (SubMode == 0) { return "竖直扫线 x=c"; }
            if (SubMode == 1) { return "参数 m 变化"; }
            if (SubMode == 2) { return "平移偏移进度"; }
            if (SubMode == 3) { return "用量 x 扫描"; }
            return "竖直扫线 x=c";
        }
        if (Chapter == 6)
        {
            if (SubMode == 0) { return "样本容量 n"; }
            if (SubMode == 1) { return "纵轴起点切换"; }
            if (SubMode == 2) { return "频数比例调节"; }
            return "测试分数线 x";
        }
        if (Chapter == 7)
        {
            if (SubMode == 0) { return "概率尺定位"; }
            if (SubMode == 1) { return "红球/扇形占比"; }
            return "试验次数 N";
        }
        if (Chapter == 8)
        {
            if (SubMode == 0) { return "旋转角 θ"; }
            if (SubMode == 1) { return "旋转/掀页角"; }
            if (SubMode == 2) { return "腰 BC 摆角"; }
            if (SubMode == 3) { return "边角/偏移演化"; }
            return "顶点变形进度";
        }
        if (Chapter == 9)
        {
            if (SubMode == 0) { return "扫描值 x"; }
            if (SubMode == 1) { return "约分/通分步进"; }
            if (SubMode == 2) { return "检验值 x"; }
            if (SubMode == 3) { return "化简步进"; }
            return "参数 m 扫描";
        }
        if (Chapter == 10)
        {
            if (SubMode == 0) { return "系数 k 探测"; }
            if (SubMode == 1) { return "扫线/动点 P"; }
            return "接触面积 S";
        }
        if (Chapter == 11)
        {
            if (SubMode == 0) { return "参数 a 探测"; }
            if (SubMode == 1) { return "拼块/共轭变形"; }
            return "直角边展开角";
        }
        return "探索进度";
    }

    public float TriangleScale(float width)
    {
        float height = WorkbenchMode ? _graphH - 8.0f : (MinimalChrome ? _previewH : this.ActualHeight);
        float limit = Math.Clampf((height - (CounterExampleOn ? 134.0f : 108.0f)) / 150.0f, 0.45f, 1.6f);
        return Math.Clampf(width / 620.0f, 0.45f, limit);
    }

    private float PointerPose()
    {
        if (Chapter != 1 || SubMode != 0 || CapstoneId != 0) { return SnapPoseKey(DragNormX); }
        float width = WorkbenchMode ? _graphW - 8.0f : (MinimalChrome ? _previewW : this.ActualWidth);
        float x = DragLocalX / TriangleScale(width);
        if (CaseIndex == 1)
        {
            float t = Math.Clampf((x - 24.0f) / 296.0f, 0.0f, 1.0f);
            if (Math.Absf(t - 0.2f) < 0.012f) { return 0.2f; }
            if (Math.Absf(t - 0.8f) < 0.012f) { return 0.8f; }
            return t;
        }
        if (Math.Absf(x - 128.0f) < 3.0f) { return 0.296f; }
        if (Math.Absf(x - 292.0f) < 3.0f) { return 0.952f; }
        return Math.Clampf((x - 54.0f) / 250.0f, 0.0f, 1.0f);
    }

    private float SnapPoseKey(float t)
    {
        float v = Math.Clampf(t, 0.0f, 1.0f);
        if (Math.Absf(v - 0.0f) < 0.025f) { return 0.0f; }
        if (Math.Absf(v - 0.5f) < 0.025f) { return 0.5f; }
        if (Math.Absf(v - 1.0f) < 0.025f) { return 1.0f; }
        if (CapstoneId == 12 || (CapstoneId == 0 && Chapter == 9 && SubMode == 4))
        {
            if (Math.Absf(v - 0.25f) < 0.028f) { return 0.25f; }
            if (Math.Absf(v - 0.75f) < 0.028f) { return 0.75f; }
        }
        if (CapstoneId == 0 && Chapter == 5 && SubMode == 1)
        {
            if (Math.Absf(v - 0.875f) < 0.03f) { return 0.875f; }
            if (Math.Absf(v - 0.125f) < 0.03f) { return 0.125f; }
        }
        return v;
    }

    // 仅纯单曲线探索态保留通用画板，其余课节/压轴全部走专属数形结合画板（消除覆盖劫持）
    public int FuncKind()
    {
        if (CapstoneId == 0 && Chapter == 5 && SubMode == 2) { return 1; }
        if (CapstoneId == 0 && Chapter == 10 && SubMode == 0) { return 2; }
        return -1;
    }

    public float EvalF(float x)
    {
        int fn = FuncKind();
        if (fn == 0) { float d = x - ParamH; return ParamA * d * d + ParamK; }
        if (fn == 1) { return ParamA * x + ParamH; }
        if (Math.Absf(ParamA) < 0.05f) { return 0.0f; }
        float safeX = Math.Absf(x) < 0.05f ? (x >= 0.0f ? 0.05f : -0.05f) : x;
        return ParamA / safeX;
    }

    public float EvalSlope(float x)
    {
        int fn = FuncKind();
        if (fn == 0) { return 2.0f * ParamA * (x - ParamH); }
        if (fn == 1) { return ParamA; }
        if (Math.Absf(ParamA) < 0.05f) { return 0.0f; }
        float safeX = Math.Absf(x) < 0.05f ? 0.05f : x;
        return -ParamA / (safeX * safeX);
    }

    public int RealInterceptCount()
    {
        int fn = FuncKind();
        if (fn == 0)
        {
            if (Math.Absf(ParamA) < 0.01f) { return 0; }
            float disc = -ParamK / ParamA;
            if (disc > 0.002f) { return 2; }
            if (Math.Absf(ParamK) < 0.04f) { return 1; }
            return 0;
        }
        if (fn == 1) { return Math.Absf(ParamA) > 0.02f ? 1 : 0; }
        return 0;
    }

    public void ResetDefaultsForCurrent()
    {
        int fn = FuncKind();
        if (fn == 0) { ParamA = 1.0f; ParamH = 1.0f; ParamK = -2.0f; TangentX = 2.0f; }
        else if (fn == 1) { ParamA = 1.5f; ParamH = -1.0f; ParamK = 0.0f; TangentX = 1.0f; }
        else if (fn == 2) { ParamA = 2.0f; ParamH = 0.0f; ParamK = 0.0f; TangentX = 1.5f; }
        else { PoseParam = 0.0f; HasCustomDrag = false; DragLocalX = -1.0f; DragLocalY = -1.0f; }
        AutoPlay = false;
        ResetOrbit();
        TangentOn = true;
        InvalidateDraw();
    }

    public void StepAnim(float dt)
    {
        if (!AutoPlay) { return; }
        AnimClock = AnimClock + (dt > 0.1f ? 0.05f : dt);
        if (AnimClock > 628.3185f) { AnimClock = AnimClock - 628.3185f; }
        PoseParam = 0.5f - 0.5f * Math.Cosf(AnimClock * 1.15f);
        HasCustomDrag = false; DragLocalX = -1.0f; DragLocalY = -1.0f;
        InvalidateDraw();
    }

    public string Reasoning(string body)
    {
        if (CurrentStage >= 3 && AuxLineReveal) { return body; }
        if (!AuxLineReveal) { return "先在图中定位已知量和待求量。\n开启辅助线检查构造依据。"; }
        string[] rows = body.Split("\n");
        if (rows.Length < 3) { return rows[0]; }
        return rows[0] + "\n" + rows[1];
    }

    public void Mark(DrawingContext dc, float x, float y, string name, uint color)
    {
        dc.FillEllipse(x, y, 3.5f, 3.5f, color);
        FormulaDraw.Text(dc, name, x + 5.0f, y - 15.0f, 16.0f, 16.0f, "Consolas", 11.5f, color);
    }

    public float Sweep() { return AutoPlay ? (0.5f - 0.5f * Math.Cosf(AnimClock * 1.15f)) : Math.Clampf(PoseParam, 0.0f, 1.0f); }

    public void Trace(DrawingContext dc, float x1, float y1, float x2, float y2, uint color)
    {
        float t = Sweep();
        float x = x1 + (x2 - x1) * t;
        float y = y1 + (y2 - y1) * t;
        dc.DrawLine(x1, y1, x, y, color, 2.6f);
        dc.FillEllipse(x, y, 4.4f, 4.4f, color);
    }

    public void ParameterAxis(DrawingContext dc, float x, float y, float width, float lo, float hi,
        float critical, string name, string note)
    {
        uint ink = MathPaperTheme.Ink();
        uint teal = MathPaperTheme.TealDark();
        float t = Sweep();
        float value = lo + (hi - lo) * t;
        float focus = x + width * (critical - lo) / (hi - lo);
        dc.DrawLine(x, y, x + width, y, ink, 1.4f);
        if (AuxLineReveal) { dc.DrawLine(focus, y - 7.0f, focus, y + 6.0f, teal, 2.0f); }
        dc.FillEllipse(x + width * t, y, 4.5f, 4.5f, teal);
        FormulaDraw.Text(dc, name + " = " + MathCoreClient.Fmt2(value) + "   " + note, x, y - 27.0f, width, 19.0f, "Droid Sans Fallback", 11.2f, ink);
    }

    // 暖纸质纯白画板背景（供 MathCh1..Ch11 与压轴渲染器调用）
    public void DrawBackdrop(DrawingContext dc, float w, float h, string badge)
    {
        uint border = MathPaperTheme.CardBorder();
        if (!_outerBackdropDrawn)
        {
            uint bg = MathPaperTheme.GraphBg();
            uint grid = MathPaperTheme.GridLine();
            dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, bg);
            dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, border, 1.15f);
            float gx = 40.0f; while (gx < w) { dc.DrawLine(gx, 0.0f, gx, h, grid, 0.7f); gx = gx + 40.0f; }
            float gy = 40.0f; while (gy < h) { dc.DrawLine(0.0f, gy, w, gy, grid, 0.7f); gy = gy + 40.0f; }
        }

        if (!MinimalChrome)
        {
            dc.FillRoundedRect(12.0f, 10.0f, w - 180.0f, 26.0f, 6.0f, 6.0f, MathPaperTheme.CardInsetBg());
            dc.StrokeRoundedRect(12.0f, 10.0f, w - 180.0f, 26.0f, 6.0f, 6.0f, border, 1.0f);
            FormulaDraw.Text(dc, badge, 22.0f, 15.0f, w - 200.0f, 18.0f, "Droid Sans Fallback", 11.8f, MathPaperTheme.Ink());


        }

        if (CounterExampleOn)
        {
            float cy = MinimalChrome ? 10.0f : 42.0f;
            float bannerW = MinimalChrome ? w - 182.0f : w - 24.0f;
            dc.FillRoundedRect(12.0f, cy, bannerW, 24.0f, 6.0f, 6.0f, MathPaperTheme.CoralBg());
            dc.StrokeRoundedRect(12.0f, cy, bannerW, 24.0f, 6.0f, 6.0f, MathPaperTheme.CoralBorder(), 1.15f);
            string msg = (CounterExampleLabel != null && CounterExampleLabel != "") ? CounterExampleLabel : "反例警示：当前构造缺少条件或触发矛盾！";
            FormulaDraw.Text(dc, "反例证伪层：" + msg, 22.0f, cy + 5.0f, bannerW - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, MathPaperTheme.CoralText());
        }
    }

    private float Snap1(float v)
    {
        float cl = Math.Clampf(v, -3.0f, 3.0f);
        int q = (int)(cl >= 0.0f ? (cl * 10.0f + 0.5f) : (cl * 10.0f - 0.5f));
        return (float)q / 10.0f;
    }

    private void ComputeLayout(float w, float h)
    {
        _leftX = 16.0f; _leftY = 14.0f; _leftW = Math.Clampf(w * 0.22f, 290.0f, 336.0f); _leftH = h - 28.0f;
        if (_leftH > 720.0f) { _leftH = 720.0f; }
        _rightW = Math.Clampf(w * 0.21f, 270.0f, 320.0f); _rightX = w - _rightW - 18.0f; _rightY = 14.0f; _rightH = h - 84.0f;
        _graphX = _leftX + _leftW + 16.0f; _graphY = 14.0f; _graphW = _rightX - _graphX - 16.0f; _graphH = h - 84.0f;
        _dockW = 386.0f; _dockH = 44.0f; _dockX = w - _dockW - 18.0f; _dockY = h - _dockH - 16.0f;
        _expHdrY = _leftY + 294.0f;
        _sliderCardH = 88.0f;
    }

    private bool HitRect(float lx, float ly, float x, float y, float w, float h)
    {
        return lx >= x && lx <= x + w && ly >= y && ly <= y + h;
    }

    private void UpdateSliderFromX(int idx, float lx)
    {
        float cx = _rightX + 14.0f; float cw = _rightW - 28.0f;
        float trkX = cx + 14.0f; float trkW = cw - 92.0f;
        float t = Math.Clampf((lx - trkX) / trkW, 0.0f, 1.0f);
        if (idx == 6)
        {
            AutoPlay = false;
            HasCustomDrag = false; DragLocalX = -1.0f; DragLocalY = -1.0f;
            PoseParam = SnapPoseKey(t);
            var pc = OnPoseChanged; if (pc != null) { pc(PoseParam); }
        }
        else
        {
            float val = Snap1(-3.0f + t * 6.0f);
            if (idx == 1) { ParamA = val; }
            else if (idx == 2) { if (FuncKind() == 2) { TangentX = Math.Clampf(val, -3.0f, 3.5f); } else { ParamH = val; } }
            else if (idx == 3) { ParamK = val; }
            var ia = OnInteractiveActivity; if (ia != null) { ia(); }
        }
        InvalidateDraw();
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        float w = this.ActualWidth; float h = this.ActualHeight;
        if (w < 160.0f || h < 120.0f) { return; }
        float lx = e.X - this.ViewportX; float ly = e.Y - this.ViewportY;

        if (!WorkbenchMode)
        {
            float lw = MinimalChrome ? ((lx - _previewTx) / _previewS) : lx;
            float lh = MinimalChrome ? ((ly - _previewTy) / _previewS) : ly;
            float cw0 = MinimalChrome ? _previewW : w;
            if (Is3DStage() && HitRect(lw, lh, cw0 - 156.0f, 8.0f, 68.0f, 22.0f))
            {
                ResetOrbit(); InvalidateDraw(); e.Handled = true; return;
            }
            if (HitRect(lw, lh, cw0 - 82.0f, 8.0f, 70.0f, 22.0f))
            {
                AutoPlay = !AutoPlay; if (!AutoPlay) { var syncPose = OnPoseChanged; if (syncPose != null) { syncPose(PoseParam); } } InvalidateDraw(); e.Handled = true; return;
            }
            _lastDragX = lx; _lastDragY = ly;
            if (Is3DStage())
            {
                _dragMode = 7; this.CaptureMouse(); e.Handled = true; return;
            }
            _dragMode = 8;
            AutoPlay = false;
            float ch0 = MinimalChrome ? _previewH : h;
            DragLocalX = lw;
            DragLocalY = lh;
            DragNormX = Math.Clampf(lw / (cw0 > 1.0f ? cw0 : 1.0f), 0.0f, 1.0f);
            DragNormY = Math.Clampf(lh / (ch0 > 1.0f ? ch0 : 1.0f), 0.0f, 1.0f);
            PoseParam = PointerPose();
            HasCustomDrag = true;
            var pc0 = OnPoseChanged; if (pc0 != null) { pc0(PoseParam); }
            this.CaptureMouse(); InvalidateDraw(); e.Handled = true; return;
        }
        if (w < 400.0f || h < 260.0f) { return; }
        ComputeLayout(w, h);

        int ci = 0;
        while (ci < 4)
        {
            float rowY = _leftY + 132.0f + (float)ci * 33.0f;
            if (HitRect(lx, ly, _leftX + 16.0f, rowY, _leftW - 32.0f, 30.0f))
            {
                PredictChecked[ci] = !PredictChecked[ci];
                var pt = OnPredictToggled; if (pt != null) { pt(ci); }
                InvalidateDraw(); e.Handled = true; return;
            }
            ci = ci + 1;
        }
        if (HitRect(lx, ly, _leftX + 16.0f, _expHdrY, _leftW - 32.0f, 32.0f))
        {
            ExplanationOpen = !ExplanationOpen; InvalidateDraw(); e.Handled = true; return;
        }
        float exH = ExplanationOpen ? 124.0f : 36.0f;
        float clY = _expHdrY + exH + 16.0f;
        float clH = (_leftY + _leftH - 16.0f) - clY;
        if (HitRect(lx, ly, _leftX + 16.0f, clY, _leftW - 32.0f, clH > 90.0f ? clH : 90.0f))
        {
            var tr = OnOpenTransfer; if (tr != null) { tr(); } e.Handled = true; return;
        }

        int fn = FuncKind();
        float cx = _rightX + 14.0f; float cw = _rightW - 28.0f;
        if (fn >= 0)
        {
            int count = fn == 0 ? 3 : 2;
            int si = 0;
            while (si < count)
            {
                float cy = _rightY + 48.0f + (float)si * (_sliderCardH + 14.0f);
                float by = cy + _sliderCardH - 36.0f;
                if (HitRect(lx, ly, cx + cw - 64.0f, by, 24.0f, 24.0f))
                {
                    if (si == 0) { ParamA = Snap1(ParamA - 0.1f); }
                    else if (fn == 2) { TangentX = Math.Clampf(TangentX - 0.2f, -3.0f, 3.5f); }
                    else if (si == 1) { ParamH = Snap1(ParamH - 0.1f); }
                    else { ParamK = Snap1(ParamK - 0.1f); }
                    var ia = OnInteractiveActivity; if (ia != null) { ia(); }
                    InvalidateDraw(); e.Handled = true; return;
                }
                if (HitRect(lx, ly, cx + cw - 34.0f, by, 24.0f, 24.0f))
                {
                    if (si == 0) { ParamA = Snap1(ParamA + 0.1f); }
                    else if (fn == 2) { TangentX = Math.Clampf(TangentX + 0.2f, -3.0f, 3.5f); }
                    else if (si == 1) { ParamH = Snap1(ParamH + 0.1f); }
                    else { ParamK = Snap1(ParamK + 0.1f); }
                    var ia = OnInteractiveActivity; if (ia != null) { ia(); }
                    InvalidateDraw(); e.Handled = true; return;
                }
                if (HitRect(lx, ly, cx, cy, cw - 70.0f, _sliderCardH))
                {
                    _dragMode = si + 1; this.CaptureMouse(); UpdateSliderFromX(_dragMode, lx); e.Handled = true; return;
                }
                si = si + 1;
            }
        }
        else
        {
            // 几何操控右侧栏：1 个连续姿态滑块 + 4 个轻质开关卡片
            float sy0 = _rightY + 48.0f;
            float by = sy0 + _sliderCardH - 36.0f;
            if (HitRect(lx, ly, cx + cw - 64.0f, by, 24.0f, 24.0f))
            {
                AutoPlay = false; HasCustomDrag = false; DragLocalX = -1.0f; DragLocalY = -1.0f;
                PoseParam = Math.Clampf(PoseParam - 0.1f, 0.0f, 1.0f);
                var pc = OnPoseChanged; if (pc != null) { pc(PoseParam); }
                InvalidateDraw(); e.Handled = true; return;
            }
            if (HitRect(lx, ly, cx + cw - 34.0f, by, 24.0f, 24.0f))
            {
                AutoPlay = false; HasCustomDrag = false; DragLocalX = -1.0f; DragLocalY = -1.0f;
                PoseParam = Math.Clampf(PoseParam + 0.1f, 0.0f, 1.0f);
                var pc = OnPoseChanged; if (pc != null) { pc(PoseParam); }
                InvalidateDraw(); e.Handled = true; return;
            }
            if (HitRect(lx, ly, cx, sy0, cw - 70.0f, _sliderCardH))
            {
                _dragMode = 6; this.CaptureMouse(); UpdateSliderFromX(6, lx); e.Handled = true; return;
            }
            float ty = sy0 + _sliderCardH + 14.0f;
            if (HitRect(lx, ly, cx, ty, cw, 44.0f)) { var dc = OnDecodeClue; if (dc != null) { dc(); } InvalidateDraw(); e.Handled = true; return; }
            if (HitRect(lx, ly, cx, ty + 52.0f, cw, 44.0f)) { var ta = OnToggleAux; if (ta != null) { ta(); } InvalidateDraw(); e.Handled = true; return; }
            if (HitRect(lx, ly, cx, ty + 104.0f, cw, 44.0f)) { var tc = OnToggleCounter; if (tc != null) { tc(); } InvalidateDraw(); e.Handled = true; return; }
            if (HitRect(lx, ly, cx, ty + 156.0f, cw, 44.0f)) { var cs = OnToggleCase; if (cs != null) { cs(); } InvalidateDraw(); e.Handled = true; return; }
        }

        // 底栏
        if (HitRect(lx, ly, _dockX, _dockY, _dockW, _dockH))
        {
            if (fn >= 0 && lx <= _dockX + 128.0f)
            {
                TangentOn = !TangentOn;
                InvalidateDraw(); e.Handled = true; return;
            }
            if (lx >= _dockX + 134.0f && lx <= _dockX + 198.0f)
            {
                ResetDefaultsForCurrent();
                var rs = OnResetClicked; if (rs != null) { rs(); }
                e.Handled = true; return;
            }
            e.Handled = true; return;
        }

        // 函数画板直接拖拽顶点/探针点 P，或几何画板 3D 旋转/直拖
        if (HitRect(lx, ly, _graphX, _graphY, _graphW, _graphH))
        {
            if (fn >= 0)
            {
                float scale = MathInteractiveGraphRenderer.ComputeScale(_graphW, _graphH);
                float ox = MathInteractiveGraphRenderer.OriginX(_graphX, _graphW, scale);
                float oy = MathInteractiveGraphRenderer.OriginY(_graphY, _graphH, scale);
                if (TangentOn)
                {
                    float pxW = fn == 2 && Math.Absf(TangentX) < 0.25f ? 0.5f : TangentX;
                    float dx = lx - (ox + pxW * scale); float dy = ly - (oy - EvalF(pxW) * scale);
                    if (dx * dx + dy * dy <= 26.0f * 26.0f) { _dragMode = 5; this.CaptureMouse(); e.Handled = true; return; }
                }
                if (fn != 2)
                {
                    float dx = lx - (ox + (fn == 1 ? 0.0f : ParamH) * scale);
                    float dy = ly - (oy - (fn == 1 ? ParamH : ParamK) * scale);
                    if (dx * dx + dy * dy <= 28.0f * 28.0f) { _dragMode = 4; this.CaptureMouse(); e.Handled = true; return; }
                }
            }
            else
            {
                if (Is3DStage() && HitRect(lx, ly, _graphX + _graphW - 160.0f, _graphY + 8.0f, 68.0f, 22.0f))
                {
                    ResetOrbit(); InvalidateDraw(); e.Handled = true; return;
                }
                if (HitRect(lx, ly, _graphX + _graphW - 86.0f, _graphY + 8.0f, 70.0f, 22.0f))
                {
                    AutoPlay = !AutoPlay; if (!AutoPlay) { var syncPose = OnPoseChanged; if (syncPose != null) { syncPose(PoseParam); } } InvalidateDraw(); e.Handled = true; return;
                }
                _lastDragX = lx; _lastDragY = ly;
                if (Is3DStage())
                {
                    _dragMode = 7; this.CaptureMouse(); e.Handled = true; return;
                }
                _dragMode = 8;
                AutoPlay = false;
                float cw1 = _graphW - 8.0f; if (cw1 < 1.0f) { cw1 = 1.0f; }
                float ch1 = _graphH - 8.0f; if (ch1 < 1.0f) { ch1 = 1.0f; }
                float dlx = lx - (_graphX + 4.0f);
                float dly = ly - (_graphY + 4.0f);
                DragLocalX = dlx;
                DragLocalY = dly;
                DragNormX = Math.Clampf(dlx / cw1, 0.0f, 1.0f);
                DragNormY = Math.Clampf(dly / ch1, 0.0f, 1.0f);
                PoseParam = PointerPose();
                HasCustomDrag = true;
                var pc2 = OnPoseChanged; if (pc2 != null) { pc2(PoseParam); }
                var ia2 = OnInteractiveActivity; if (ia2 != null) { ia2(); }
                this.CaptureMouse(); InvalidateDraw(); e.Handled = true; return;
            }
        }
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        if (_dragMode == 0) { return; }
        float lx = e.X - this.ViewportX; float ly = e.Y - this.ViewportY;
        if (_dragMode == 7)
        {
            float dx = lx - _lastDragX; float dy = ly - _lastDragY;
            _lastDragX = lx; _lastDragY = ly;
            OrbitYaw = OrbitYaw + dx * 0.012f;
            OrbitPitch = Math.Clampf(OrbitPitch + dy * 0.010f, -1.25f, 1.25f);
            InvalidateDraw(); e.Handled = true; return;
        }
        if (_dragMode == 8)
        {
            if (WorkbenchMode)
            {
                float cw1 = _graphW - 8.0f; if (cw1 < 1.0f) { cw1 = 1.0f; }
                float ch1 = _graphH - 8.0f; if (ch1 < 1.0f) { ch1 = 1.0f; }
                float dlx = lx - (_graphX + 4.0f);
                float dly = ly - (_graphY + 4.0f);
                DragLocalX = dlx;
                DragLocalY = dly;
                DragNormX = Math.Clampf(dlx / cw1, 0.0f, 1.0f);
                DragNormY = Math.Clampf(dly / ch1, 0.0f, 1.0f);
            }
            else
            {
                float lw = MinimalChrome ? ((lx - _previewTx) / _previewS) : lx;
                float lh = MinimalChrome ? ((ly - _previewTy) / _previewS) : ly;
                float cw0 = MinimalChrome ? _previewW : this.ActualWidth;
                float ch0 = MinimalChrome ? _previewH : this.ActualHeight;
                DragLocalX = lw;
                DragLocalY = lh;
                DragNormX = Math.Clampf(lw / (cw0 > 1.0f ? cw0 : 1.0f), 0.0f, 1.0f);
                DragNormY = Math.Clampf(lh / (ch0 > 1.0f ? ch0 : 1.0f), 0.0f, 1.0f);
            }
            HasCustomDrag = true;
            PoseParam = PointerPose();
            var pc8 = OnPoseChanged; if (pc8 != null) { pc8(PoseParam); }
            var ia8 = OnInteractiveActivity; if (ia8 != null) { ia8(); }
            InvalidateDraw(); e.Handled = true; return;
        }
        if ((_dragMode >= 1 && _dragMode <= 3) || _dragMode == 6)
        {
            UpdateSliderFromX(_dragMode, lx); e.Handled = true; return;
        }
        float scale = MathInteractiveGraphRenderer.ComputeScale(_graphW, _graphH);
        float ox = MathInteractiveGraphRenderer.OriginX(_graphX, _graphW, scale);
        float oy = MathInteractiveGraphRenderer.OriginY(_graphY, _graphH, scale);
        if (_dragMode == 4)
        {
            if (FuncKind() == 1) { ParamH = Snap1((oy - ly) / scale); }
            else { ParamH = Snap1((lx - ox) / scale); ParamK = Snap1((oy - ly) / scale); }
            var ia = OnInteractiveActivity; if (ia != null) { ia(); }
            InvalidateDraw(); e.Handled = true;
        }
        else if (_dragMode == 5)
        {
            TangentX = Math.Clampf((lx - ox) / scale, -3.0f, 3.5f);
            var ia = OnInteractiveActivity; if (ia != null) { ia(); }
            InvalidateDraw(); e.Handled = true;
        }
    }

    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        if (_dragMode != 0) { _dragMode = 0; this.ReleaseMouseCapture(); InvalidateDraw(); e.Handled = true; }
    }

    private string FormulaHeading()
    {
        int fn = FuncKind();
        if (fn == 0) { return "f(x) = a(x - h)^2 + k"; }
        if (fn == 1) { return "f(x) = kx + b"; }
        if (fn == 2) { return "f(x) = k / x"; }
        return LessonTitle != "" ? LessonTitle : ("第 " + Chapter + " 章 · 数形结合");
    }

    private string FormulaSub()
    {
        int fn = FuncKind();
        if (fn == 0) { return "二次函数 · 顶点式精装画板"; }
        if (fn == 1) { return "一次函数 · 斜截式与不等式"; }
        if (fn == 2) { return "反比例函数 · 双曲线与 |k| 面积"; }
        return LessonSubtitle != "" ? LessonSubtitle : "几何构造与四阶拆解";
    }

    private string PredictText(int idx)
    {
        int fn = FuncKind();
        if (fn == 0)
        {
            if (idx == 0) { return "顶点位于 (h, k) = (" + MathCoreClient.Fmt1(ParamH) + ", " + MathCoreClient.Fmt1(ParamK) + ")"; }
            if (idx == 1) { return ParamA > 0.01f ? "a > 0，抛物线开口向上" : (ParamA < -0.01f ? "a < 0，抛物线开口向下" : "a = 0 退化为水平直线"); }
            if (idx == 2) { return "存在 " + RealInterceptCount() + " 个实数 x 轴交点"; }
            return "对称轴为直线 x = " + MathCoreClient.Fmt1(ParamH);
        }
        if (fn == 1)
        {
            if (idx == 0) { return "y 轴截距位于 (0, " + MathCoreClient.Fmt1(ParamH) + ")"; }
            if (idx == 1)
            {
                if (Math.Absf(ParamA) <= 0.01f) { return "k = 0 退化为常值水平线（非一次函数）"; }
                return ParamA > 0.01f ? "k > 0，随 x 增大而增大" : "k < 0，随 x 增大而减小";
            }
            if (idx == 2) { return "斜率比 Δy / Δx = " + MathCoreClient.Fmt1(ParamA); }
            return "观察截距 b 决定与 y 轴交点";
        }
        if (fn == 2)
        {
            if (idx == 0)
            {
                if (Math.Absf(ParamA) < 0.05f) { return "k = 0 非法：反比例必有 k ≠ 0"; }
                return ParamA > 0.0f ? "图像位于第一、三象限" : "图像位于第二、四象限";
            }
            if (idx == 1)
            {
                if (Math.Absf(ParamA) < 0.05f) { return "需拖动 k 离开 0 形成双曲线"; }
                return "矩形面积 |x·y| = |k| = " + MathCoreClient.Fmt1(Math.Absf(ParamA));
            }
            if (idx == 2) { return "渐近线为 x = 0 和 y = 0"; }
            return "单调性必在“每个象限内”讨论";
        }
        if (idx == 0) { return "① 高亮题干已知条件与目标"; }
        if (idx == 1) { return "② 尝试开启辅助线观察构造"; }
        if (idx == 2) { return "③ 切换反例核查易错前提"; }
        return "④ 拖动姿态滑块对比多解";
    }

    private void DrawWorkbenchUI(DrawingContext dc, float w, float h)
    {
        ComputeLayout(w, h);
        uint ink = MathPaperTheme.Ink(); uint muted = MathPaperTheme.Muted(); uint div = MathPaperTheme.LineDivider();
        int fn = FuncKind();

        dc.FillRect(0.0f, 0.0f, w, h, MathPaperTheme.BgCream());

        // 左栏：学习卡
        MathPaperTheme.DrawShadowCard(dc, _leftX, _leftY, _leftW, _leftH, 14.0f, MathPaperTheme.CardBg(), MathPaperTheme.CardBorder());
        string hd = FormulaHeading();
        MathPaperTheme.DrawTextMid(dc, hd, _leftX + 16.0f, _leftY + 18.0f, _leftW - 32.0f, 34.0f, "Droid Sans Fallback", hd.Length > 18 ? 16.8f : 19.5f, ink, HorizontalAlignment.Left);
        dc.DrawText(FormulaSub(), _leftX + 16.0f, _leftY + 54.0f, _leftW - 32.0f, 18.0f, "Droid Sans Fallback", 11.2f, muted);
        dc.DrawLine(_leftX + 16.0f, _leftY + 84.0f, _leftX + _leftW - 16.0f, _leftY + 84.0f, div, 1.1f);

        float predY = _leftY + 98.0f;
        dc.FillRoundedRect(_leftX + 16.0f, predY, _leftW - 32.0f, 178.0f, 10.0f, 10.0f, MathPaperTheme.CardInsetBg());
        dc.StrokeRoundedRect(_leftX + 16.0f, predY, _leftW - 32.0f, 178.0f, 10.0f, 10.0f, div, 1.0f);
        dc.DrawText("直觉预测", _leftX + 30.0f, predY + 11.0f, _leftW - 60.0f, 18.0f, "Droid Sans Fallback", 12.2f, ink);
        int i = 0;
        while (i < 4)
        {
            float ry = predY + 34.0f + (float)i * 33.0f;
            MathPaperTheme.DrawCheckbox(dc, _leftX + 30.0f, ry + 5.0f, 17.5f, PredictChecked[i]);
            MathPaperTheme.DrawTextMid(dc, PredictText(i), _leftX + 56.0f, ry, _leftW - 76.0f, 27.0f, "Droid Sans Fallback", 11.8f, ink, HorizontalAlignment.Left);
            i = i + 1;
        }

        float exY = _expHdrY; float exH = ExplanationOpen ? 124.0f : 36.0f;
        dc.FillRoundedRect(_leftX + 16.0f, exY, _leftW - 32.0f, exH, 10.0f, 10.0f, MathPaperTheme.CardBg());
        dc.StrokeRoundedRect(_leftX + 16.0f, exY, _leftW - 32.0f, exH, 10.0f, 10.0f, div, 1.0f);
        dc.FillRoundedRect(_leftX + 16.0f, exY, _leftW - 32.0f, 32.0f, 10.0f, 10.0f, MathPaperTheme.CardInsetBg());
        if (ExplanationOpen) { dc.FillRect(_leftX + 16.0f, exY + 24.0f, _leftW - 32.0f, 8.0f, MathPaperTheme.CardInsetBg()); }
        dc.DrawText("原理解析", _leftX + 30.0f, exY + 8.0f, 140.0f, 18.0f, "Droid Sans Fallback", 12.2f, ink);
        float chX = _leftX + _leftW - 40.0f; float chY = exY + 15.0f;
        if (ExplanationOpen)
        {
            dc.DrawLine(chX - 5.0f, chY - 2.0f, chX, chY + 3.0f, muted, 1.6f);
            dc.DrawLine(chX, chY + 3.0f, chX + 5.0f, chY - 2.0f, muted, 1.6f);
            dc.DrawText(fn == 0 ? "注意 (h, k) 如何\n平移抛物线顶点" : (fn == 1 ? "斜率 k 决定单位\n横移的纵变化量" : (fn == 2 ? "乘积 x·y 恒定\n等于常数 k" : "用辅助线与反例\n校验推理严密性")),
                _leftX + 30.0f, exY + 46.0f, _leftW * 0.44f, 62.0f, "Droid Sans Fallback", 11.8f, ink);
            float mx = _leftX + _leftW * 0.50f; float my = exY + 38.0f; float mw = _leftW * 0.39f; float mh = 74.0f;
            if (fn == 0)
            {
                MathPaperTheme.DrawShiftDiagram(dc, mx, my, mw, mh, ParamH, ParamK);
            }
            else if (fn == 2)
            {
                dc.FillRoundedRect(mx, my, mw, mh, 6.0f, 6.0f, MathPaperTheme.CardInsetBg());
                dc.DrawLine(mx + 12.0f, my + mh - 14.0f, mx + mw - 10.0f, my + mh - 14.0f, muted, 1.1f);
                dc.DrawLine(mx + 12.0f, my + mh - 14.0f, mx + 12.0f, my + 10.0f, muted, 1.1f);
                dc.FillRect(mx + 12.0f, my + 30.0f, 44.0f, mh - 44.0f, ParseUtil.ParseColor("#331EA872"));
                dc.StrokeRect(mx + 12.0f, my + 30.0f, 44.0f, mh - 44.0f, MathPaperTheme.Emerald(), 1.3f);
                dc.DrawText("|k|", mx + 12.0f, my + 36.0f, 44.0f, 18.0f, "Consolas", 11.0f, MathPaperTheme.Emerald(), HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else
            {
                dc.FillRoundedRect(mx, my, mw, mh, 6.0f, 6.0f, MathPaperTheme.CardInsetBg());
                dc.DrawLine(mx + 16.0f, my + mh - 16.0f, mx + mw - 16.0f, my + mh - 16.0f, ink, 1.4f);
                dc.DrawLine(mx + 16.0f, my + mh - 16.0f, mx + 16.0f, my + 16.0f, ink, 1.4f);
                dc.DrawLine(mx + 16.0f, my + 16.0f, mx + mw - 16.0f, my + mh - 16.0f, MathPaperTheme.Violet(), 1.6f);
                MathPaperTheme.DrawDashedLine(dc, mx + 16.0f, my + mh - 16.0f, mx + mw * 0.56f, my + mh * 0.44f, MathPaperTheme.Cyan(), 1.4f, 5.0f);
            }
        }
        else
        {
            dc.DrawLine(chX - 5.0f, chY + 2.0f, chX, chY - 3.0f, muted, 1.6f);
            dc.DrawLine(chX, chY - 3.0f, chX + 5.0f, chY + 2.0f, muted, 1.6f);
        }

        float clY = exY + exH + 16.0f; float clH = (_leftY + _leftH - 16.0f) - clY;
        if (clH < 92.0f) { clH = 92.0f; }
        dc.FillRoundedRect(_leftX + 16.0f, clY, _leftW - 32.0f, clH, 10.0f, 10.0f, MathPaperTheme.CardBg());
        dc.StrokeRoundedRect(_leftX + 16.0f, clY, _leftW - 32.0f, clH, 10.0f, 10.0f, div, 1.0f);
        dc.FillRoundedRect(_leftX + 16.0f, clY, _leftW - 32.0f, 32.0f, 10.0f, 10.0f, MathPaperTheme.CardInsetBg());
        dc.FillRect(_leftX + 16.0f, clY + 24.0f, _leftW - 32.0f, 8.0f, MathPaperTheme.CardInsetBg());
        dc.DrawText("挑战达成", _leftX + 30.0f, clY + 8.0f, 140.0f, 18.0f, "Droid Sans Fallback", 12.2f, ink);
        float bw = Math.Clampf(_leftW - 76.0f, 180.0f, 224.0f);
        MathPaperTheme.DrawCompletedBadge(dc, _leftX + (_leftW - bw) * 0.5f, clY + 32.0f + (clH - 32.0f - 40.0f) * 0.5f, bw, 40.0f, IsAllPredicted());

        // 中栏：纯白坐标画板或几何舞台
        if (fn >= 0) { MathInteractiveGraphRenderer.RenderGraph(dc, this, _graphX, _graphY, _graphW, _graphH); }
        else
        {
            MathPaperTheme.DrawShadowCard(dc, _graphX, _graphY, _graphW, _graphH, 14.0f, MathPaperTheme.GraphBg(), MathPaperTheme.CardBorder());
            dc.PushClip(_graphX + 2.0f, _graphY + 2.0f, _graphW - 4.0f, _graphH - 4.0f);
            dc.PushTransform(_graphX + 4.0f, _graphY + 4.0f, 1.0f, 1.0f, 0.0f);
            RenderInnerDiagram(dc, _graphW - 8.0f, _graphH - 8.0f);
            DrawStageHudPills(dc, _graphW - 8.0f);
            dc.PopTransform();
            dc.PopClip();
        }

        // 右栏：自适应「参数调节」（函数）或「几何操控」（几何）
        MathPaperTheme.DrawShadowCard(dc, _rightX, _rightY, _rightW, _rightH, 14.0f, MathPaperTheme.CardBg(), MathPaperTheme.CardBorder());
        float cx = _rightX + 14.0f; float cw = _rightW - 28.0f;
        if (fn >= 0)
        {
            dc.DrawText("参数调节", _rightX + 16.0f, _rightY + 16.0f, _rightW - 32.0f, 20.0f, "Droid Sans Fallback", 12.6f, ink);
            string l0 = fn == 0 ? ("a = " + MathCoreClient.Fmt1(ParamA)) : ("k = " + MathCoreClient.Fmt1(ParamA));
            string l1 = fn == 1 ? ("b = " + MathCoreClient.Fmt1(ParamH)) : (fn == 2 ? ("x₀ = " + MathCoreClient.Fmt1(TangentX)) : ("h = " + MathCoreClient.Fmt1(ParamH)));
            float y0 = _rightY + 48.0f; float y1 = y0 + _sliderCardH + 14.0f; float y2 = y1 + _sliderCardH + 14.0f;
            MathPaperTheme.DrawParamSliderCard(dc, cx, y0, cw, _sliderCardH, l0, MathCoreClient.Fmt1(ParamA), (ParamA + 3.0f) / 6.0f, MathPaperTheme.Cyan(), MathPaperTheme.CyanGlow(), _dragMode == 1);
            float v1 = fn == 2 ? TangentX : ParamH;
            MathPaperTheme.DrawParamSliderCard(dc, cx, y1, cw, _sliderCardH, l1, MathCoreClient.Fmt1(v1), (v1 + 3.0f) / 6.0f, MathPaperTheme.Violet(), MathPaperTheme.VioletGlow(), _dragMode == 2);
            if (fn == 0)
            {
                MathPaperTheme.DrawParamSliderCard(dc, cx, y2, cw, _sliderCardH, "k = " + MathCoreClient.Fmt1(ParamK), MathCoreClient.Fmt1(ParamK), (ParamK + 3.0f) / 6.0f, MathPaperTheme.Violet(), MathPaperTheme.VioletGlow(), _dragMode == 3);
            }
            float hy = (fn == 0 ? y2 : y1) + _sliderCardH + 20.0f;
            if (hy + 58.0f < _rightY + _rightH)
            {
                dc.FillRoundedRect(cx, hy, cw, 58.0f, 10.0f, 10.0f, MathPaperTheme.CardInsetBg());
                dc.StrokeRoundedRect(cx, hy, cw, 58.0f, 10.0f, 10.0f, div, 1.0f);
                string dragHint = fn == 0
                    ? "可直接拖拽图中紫点移动顶点\n或拖拽橙点沿曲线滑动"
                    : (fn == 1 ? "可拖拽图中紫点改变截距 b\n或拖动橙点 P 观察 Δy/Δx" : "可拖拽图中橙点 P 沿双曲线\n滑动观察矩形面积 |k| 守恒");
                dc.DrawText(dragHint, cx + 10.0f, hy + 13.0f, cw - 20.0f, 36.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FF4A525A"), HorizontalAlignment.Center, VerticalAlignment.Top);
            }
        }
        else
        {
            dc.DrawText("几何操控", _rightX + 16.0f, _rightY + 16.0f, _rightW - 32.0f, 20.0f, "Droid Sans Fallback", 12.6f, ink);
            float sy0 = _rightY + 48.0f;
            int posePct = (int)(PoseParam * 100.0f + 0.5f);
            MathPaperTheme.DrawParamSliderCard(dc, cx, sy0, cw, _sliderCardH, SemanticSliderLabel(), Chapter == 1 && SubMode == 0 && CapstoneId == 0 && CaseIndex == 1 ? MathCoreClient.Fmt2(2.0f + PoseParam * 10.0f) : posePct + "%", PoseParam, MathPaperTheme.Cyan(), MathPaperTheme.CyanGlow(), _dragMode == 6);
            float ty = sy0 + _sliderCardH + 14.0f;
            MathPaperTheme.DrawGeomToggleCard(dc, cx, ty, cw, 44.0f, "① 审题译码高亮", ClueHighlight, MathPaperTheme.Teal(), MathPaperTheme.TealSoft());
            MathPaperTheme.DrawGeomToggleCard(dc, cx, ty + 52.0f, cw, 44.0f, "② 辅助线构造", AuxLineReveal, MathPaperTheme.Violet(), ParseUtil.ParseColor("#FFF1ECFA"));
            MathPaperTheme.DrawGeomToggleCard(dc, cx, ty + 104.0f, cw, 44.0f, "③ 反例证伪层", CounterExampleOn, MathPaperTheme.CoralBorder(), MathPaperTheme.CoralBg());
            MathPaperTheme.DrawGeomToggleCard(dc, cx, ty + 156.0f, cw, 44.0f, Chapter == 1 && SubMode == 0 && CapstoneId == 0 ? "④ 三边不等式铰链" : "④ 切换双解姿态", CaseIndex > 0, MathPaperTheme.Amber(), ParseUtil.ParseColor("#FFFBF1E3"));
        }

        // 底部右侧悬浮控制栏（八年级严禁微积分切线与 f'(x₀)）
        MathPaperTheme.DrawShadowCard(dc, _dockX, _dockY, _dockW, _dockH, 10.0f, ParseUtil.ParseColor("#F5FCFBF7"), MathPaperTheme.CardBorder());
        if (fn >= 0)
        {
            MathPaperTheme.DrawPlainMid(dc, "参考线", _dockX + 14.0f, _dockY, 44.0f, _dockH, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Left);
            MathPaperTheme.DrawPillToggle(dc, _dockX + 60.0f, _dockY + 10.0f, 56.0f, 24.0f, TangentOn);
        }
        else { MathPaperTheme.DrawPlainMid(dc, AutoPlay ? "演示中" : "手动探索", _dockX + 10.0f, _dockY, 106.0f, _dockH, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Center); }
        dc.DrawLine(_dockX + 126.0f, _dockY + 9.0f, _dockX + 126.0f, _dockY + _dockH - 9.0f, div, 1.1f);
        MathPaperTheme.DrawPlainMid(dc, "重置", _dockX + 136.0f, _dockY, 36.0f, _dockH, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Left);
        dc.DrawPath("M 78 24 A 34 34 0 1 0 82 58 M 62 24 L 82 24 L 82 6", _dockX + 172.0f, _dockY + 14.0f, 16.0f, 16.0f, 0u, ink, 1.45f);
        dc.DrawLine(_dockX + 198.0f, _dockY + 9.0f, _dockX + 198.0f, _dockY + _dockH - 9.0f, div, 1.1f);
        string readout = fn == 1
            ? (Math.Absf(ParamA) <= 0.01f ? "k = 0（非一次函数）" : ("斜率 k = " + MathCoreClient.Fmt2(ParamA)))
            : (fn == 2
                ? (Math.Absf(ParamA) < 0.05f ? "k = 0（非法）" : ("面积 |k| = " + MathCoreClient.Fmt2(Math.Absf(ParamA))))
                : (fn == 0 ? ("a = " + MathCoreClient.Fmt2(ParamA) + "  Δ=" + RealInterceptCount() + "交点")
                    : ("进度: " + (int)(PoseParam * 100.0f + 0.5f) + "%  构型" + (CaseIndex + 1))));
        MathPaperTheme.DrawTextMid(dc, readout, _dockX + 208.0f, _dockY, 158.0f, _dockH, "Droid Sans Fallback", 11.8f, ink, HorizontalAlignment.Left);


    }

    private void RenderInnerDiagram(DrawingContext dc, float w, float h)
    {
        if (CapstoneId >= 16 && CapstoneId <= 23) { MathGrade9DiagramRenderer.Render(dc, this, w, h); return; }
        if (CapstoneId > 0) { MathCapstoneDiagramRenderer.Render(dc, this, w, h); return; }
        if (Chapter == 1) { MathCh1TriangleRenderer.Render(dc, this, w, h); }
        else if (Chapter == 2) { MathCh2RealRenderer.Render(dc, this, w, h); }
        else if (Chapter == 3) { MathCh3PythagorasRenderer.Render(dc, this, w, h); }
        else if (Chapter == 4) { MathCh4CoordRenderer.Render(dc, this, w, h); }
        else if (Chapter == 5) { MathCh5LinearFuncRenderer.Render(dc, this, w, h); }
        else if (Chapter == 6 || Chapter == 7) { MathCh6StatsProbRenderer.Render(dc, this, w, h); }
        else if (Chapter == 8) { MathCh8ParallelogramRenderer.Render(dc, this, w, h); }
        else if (Chapter == 9) { MathCh9FractionRenderer.Render(dc, this, w, h); }
        else if (Chapter == 10) { MathCh10InverseFuncRenderer.Render(dc, this, w, h); }
        else { MathCh11RadicalRenderer.Render(dc, this, w, h); }
    }

    private void DrawStageHudPills(DrawingContext dc, float w)
    {
        if (Is3DStage())
        {
            float rx = w - 156.0f;
            dc.FillRoundedRect(rx, 8.0f, 68.0f, 22.0f, 11.0f, 11.0f, MathPaperTheme.CardInsetBg());
            dc.StrokeRoundedRect(rx, 8.0f, 68.0f, 22.0f, 11.0f, 11.0f, MathPaperTheme.CardBorder(), 1.0f);
            MathPaperTheme.DrawPlainMid(dc, "复位视角", rx, 8.0f, 68.0f, 22.0f, "Droid Sans Fallback", 10.2f, MathPaperTheme.InkSoft(), HorizontalAlignment.Center);
        }
        float px = w - 82.0f;
        uint pBg = AutoPlay ? MathPaperTheme.TealSoft() : MathPaperTheme.CardInsetBg();
        uint pBd = AutoPlay ? MathPaperTheme.Teal() : MathPaperTheme.CardBorder();
        uint pTx = AutoPlay ? MathPaperTheme.TealDark() : MathPaperTheme.InkSoft();
        dc.FillRoundedRect(px, 8.0f, 70.0f, 22.0f, 11.0f, 11.0f, pBg);
        dc.StrokeRoundedRect(px, 8.0f, 70.0f, 22.0f, 11.0f, 11.0f, pBd, 1.0f);
        MathPaperTheme.DrawPlainMid(dc, AutoPlay ? "暂停 ⏸" : "演示 ▶", px, 8.0f, 70.0f, 22.0f, "Droid Sans Fallback", 10.2f, pTx, HorizontalAlignment.Center);
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth; float h = this.ActualHeight;
        if (w < 120.0f || h < 120.0f) { return; }
        if (WorkbenchMode) { DrawWorkbenchUI(dc, w, h); return; }
        if (MinimalChrome)
        {
            uint bg = MathPaperTheme.GraphBg();
            uint grid = MathPaperTheme.GridLine();
            uint border = MathPaperTheme.CardBorder();
            dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, bg);
            float gx = 40.0f; while (gx < w) { dc.DrawLine(gx, 0.0f, gx, h, grid, 0.7f); gx = gx + 40.0f; }
            float gy = 40.0f; while (gy < h) { dc.DrawLine(0.0f, gy, w, gy, grid, 0.7f); gy = gy + 40.0f; }
            dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, border, 1.15f);

            float refW = 760.0f;
            float refH = 295.0f;
            float sx = (w - 16.0f) / refW;
            float sy = (h - 12.0f) / refH;
            float s = sx < sy ? sx : sy;
            if (s < 0.5f) { s = 0.5f; }
            float tx = (w - refW * s) * 0.5f;
            float ty = (h - refH * s) * 0.5f;
            _previewW = refW; _previewH = refH; _previewS = s; _previewTx = tx; _previewTy = ty;
            _outerBackdropDrawn = true;
            StepReasoningPanel.SuppressRender = true;
            dc.PushTransform(tx, ty, s, s, 0.0f);
            RenderInnerDiagram(dc, refW, refH);
            DrawStageHudPills(dc, refW);
            dc.PopTransform();
            StepReasoningPanel.SuppressRender = false;
            _outerBackdropDrawn = false;
            return;
        }
        RenderInnerDiagram(dc, w, h);
    }
}
