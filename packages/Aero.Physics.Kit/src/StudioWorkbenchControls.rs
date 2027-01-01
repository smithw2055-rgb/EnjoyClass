module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// ============================================================================
// High-Skeuomorphism Studio Workbench Controls (matching design/01..05)
//   - StudioSlider: tactile linear slider with glowing cyan track & thumb
//   - VerticalInquiryFlowElement: 4-stage vertical inquiry progress card
//   - ApparatusShelfElement: 2x3 interactive illustrated apparatus grid
//   - LiveTelemetryCard: key-value live telemetry readout table
//   - RightScienceChartCard: per-chapter real-time scientific visualization
//   - StudioStageOverlayCanvas: interactive 2.5D physics overlay over MotionView
// ============================================================================

public class StudioSlider : CustomDrawElement
{
    public string Label { get; set; } = "参数";
    public string Unit { get; set; } = "";
    public float Minimum { get; set; } = 0.0f;
    public float Maximum { get; set; } = 100.0f;
    public float Step { get; set; } = 1.0f;
    public float Value { get; set; } = 50.0f;
    public uint AccentColor { get; set; } = 0u;
    public Action<float> ValueChanged;

    private bool _dragging = false;

    public StudioSlider() : base()
    {
        this.Focusable = true;
        AccentColor = ParseUtil.ParseColor("#FF157A8E");
    }

    public override string GetTypeName() { return "StudioSlider"; }

    public void Configure(string label, string unit, float minVal, float maxVal, float stepVal, float curVal)
    {
        Label = label;
        Unit = unit;
        Minimum = minVal;
        Maximum = maxVal > minVal ? maxVal : (minVal + 1.0f);
        Step = stepVal > 0.0001f ? stepVal : 0.1f;
        Value = Math.Clampf(curVal, Minimum, Maximum);
        InvalidateDraw();
    }

    public void SetValueSilent(float v)
    {
        Value = Math.Clampf(v, Minimum, Maximum);
        InvalidateDraw();
    }

    private void UpdateFromLocalX(float localX)
    {
        float w = this.ActualWidth > 80.0f ? this.ActualWidth : 180.0f;
        float pad = 10.0f;
        float span = w - pad * 2.0f;
        if (span < 20.0f) { return; }
        float t = Math.Clampf((localX - pad) / span, 0.0f, 1.0f);
        float raw = Minimum + t * (Maximum - Minimum);
        int steps = (int)((raw - Minimum) / Step + 0.50001f);
        float snapped = Math.Clampf(Minimum + (float)steps * Step, Minimum, Maximum);
        Value = snapped;
        InvalidateDraw();
        var cb = ValueChanged;
        if (cb != null) { cb(snapped); }
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        _dragging = true;
        this.CaptureMouse();
        this.Focus();
        UpdateFromLocalX(e.X - this.LayoutX);
        e.Handled = true;
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        if (!_dragging) { return; }
        UpdateFromLocalX(e.X - this.LayoutX);
        e.Handled = true;
    }

    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        if (_dragging)
        {
            _dragging = false;
            this.ReleaseMouseCapture();
            e.Handled = true;
        }
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 80.0f ? this.ActualWidth : 180.0f;
        float h = this.ActualHeight > 32.0f ? this.ActualHeight : 44.0f;
        float pad = 10.0f;
        float span = w - pad * 2.0f;
        if (span < 16.0f) { return; }

        float t = Math.Clampf((Value - Minimum) / (Maximum - Minimum), 0.0f, 1.0f);
        float trackY = h - 13.0f;
        float thumbX = pad + span * t;

        string valStr = LabPresetsCatalog.Fmt1(Value) + (Unit.Length > 0 ? (" " + Unit) : "");
        dc.DrawText(Label, pad, 2.0f, w * 0.62f, 16.0f, "Droid Sans Fallback", 11.5f, ParseUtil.ParseColor("#FF1F252B"));
        dc.DrawText(valStr, w * 0.52f, 2.0f, w * 0.48f - pad, 16.0f, "Droid Sans Fallback", 11.5f, AccentColor, HorizontalAlignment.Right, VerticalAlignment.Top);

        // Recessed track groove
        dc.FillRoundedRect(pad, trackY - 3.0f, span, 6.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFEAE4D8"));
        dc.StrokeRoundedRect(pad, trackY - 3.0f, span, 6.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFD4CBB8"), 1.0f);

        // Luminous filled track
        float fillW = span * t;
        if (fillW > 2.0f)
        {
            dc.FillRoundedRect(pad, trackY - 3.0f, fillW, 6.0f, 3.0f, 3.0f, AccentColor);
        }

        // Glowing circular thumb
        dc.FillEllipse(thumbX, trackY, _dragging ? 11.0f : 9.0f, _dragging ? 11.0f : 9.0f, ParseUtil.ParseColor("#4038D9F5"));
        dc.FillEllipse(thumbX, trackY, 6.5f, 6.5f, AccentColor);
        dc.FillEllipse(thumbX, trackY, 3.0f, 3.0f, ParseUtil.ParseColor("#FF157A8E"));
    }
}

public class VerticalInquiryFlowElement : CustomDrawElement
{
    public int StageIndex { get; set; } = 0; // 0..3
    public string StatusBadge { get; set; } = "UNSEEN";
    public Action<int> OnStageSelected;

    public VerticalInquiryFlowElement() : base() {}

    public override string GetTypeName() { return "VerticalInquiryFlowElement"; }

    public void SetStage(int idx, string badge)
    {
        StageIndex = idx;
        StatusBadge = badge;
        InvalidateDraw();
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        float ly = e.Y - this.LayoutY;
        int idx = (int)((ly - 30.0f) / 34.0f);
        if (idx >= 0 && idx < 4)
        {
            var cb = OnStageSelected;
            if (cb != null) { cb(idx); }
        }
        e.Handled = true;
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 140.0f ? this.ActualWidth : 230.0f;
        float h = this.ActualHeight > 120.0f ? this.ActualHeight : 172.0f;

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFFEFDFB"));
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);

        dc.DrawText("探究步骤", 12.0f, 9.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 12.5f, ParseUtil.ParseColor("#FF1F252B"));

        string[] titles = new string[0];
        titles.Push("1. 猜想");
        titles.Push("2. 实验");
        titles.Push("3. 建构");
        titles.Push("4. 验收");

        int i = 0;
        while (i < 4)
        {
            float ry = 32.0f + (float)i * 33.0f;
            bool done = i < StageIndex || StatusBadge == "RESOLVED";
            bool active = !done && (i == StageIndex);

            uint rowBg = active ? ParseUtil.ParseColor("#FFE2F4F7") : (done ? ParseUtil.ParseColor("#FFE6F7EF") : ParseUtil.ParseColor("#FFF9F6F0"));
            uint rowBorder = active ? ParseUtil.ParseColor("#FF157A8E") : (done ? ParseUtil.ParseColor("#FF9CD9BE") : ParseUtil.ParseColor("#FFE4DDD0"));
            uint textCol = active ? ParseUtil.ParseColor("#FF157A8E") : (done ? ParseUtil.ParseColor("#FF146444") : ParseUtil.ParseColor("#FF5C6670"));
            string tag = done ? "完成" : (active ? "当前" : "待办");
            uint tagCol = done ? ParseUtil.ParseColor("#FF0F8B6C") : (active ? ParseUtil.ParseColor("#FF157A8E") : ParseUtil.ParseColor("#FF68707A"));

            dc.FillRoundedRect(10.0f, ry, w - 20.0f, 28.0f, 6.0f, 6.0f, rowBg);
            dc.StrokeRoundedRect(10.0f, ry, w - 20.0f, 28.0f, 6.0f, 6.0f, rowBorder, active ? 1.5f : 1.0f);
            dc.FillEllipse(22.0f, ry + 14.0f, 4.0f, 4.0f, tagCol);
            dc.DrawText(titles[i], 32.0f, ry + 6.0f, w - 92.0f, 17.0f, "Droid Sans Fallback", 11.5f, textCol);
            dc.DrawText(tag, w - 62.0f, ry + 6.0f, 46.0f, 17.0f, "Droid Sans Fallback", 10.5f, tagCol, HorizontalAlignment.Right, VerticalAlignment.Top);
            i = i + 1;
        }
    }
}

public class ApparatusShelfElement : CustomDrawElement
{
    public int Chapter { get; set; } = 1;
    public int SelectedIndex { get; set; } = 0;
    public Action<int> OnItemClicked;

    public ApparatusShelfElement() : base() {}

    public override string GetTypeName() { return "ApparatusShelfElement"; }

    public void SetChapter(int chapter, int selectedIdx)
    {
        Chapter = chapter;
        SelectedIndex = selectedIdx;
        InvalidateDraw();
    }

    private string ItemName(int ch, int idx)
    {
        if (ch == 1)
        {
            if (idx == 0) { return "音叉共鸣箱"; }
            if (idx == 1) { return "真空罩电铃"; }
            if (idx == 2) { return "振动钢尺"; }
            if (idx == 3) { return "声级计"; }
            if (idx == 4) { return "麦克风"; }
            return "示波器";
        }
        if (ch == 2)
        {
            if (idx == 0) { return "激光笔"; }
            if (idx == 1) { return "反射量角器"; }
            if (idx == 2) { return "可折转纸板"; }
            if (idx == 3) { return "半透玻璃板"; }
            if (idx == 4) { return "小孔暗盒"; }
            return "刻度蜡烛";
        }
        if (ch == 3)
        {
            if (idx == 0) { return "蜡烛光源"; }
            if (idx == 1) { return "凸透镜"; }
            if (idx == 2) { return "黑纸遮挡片"; }
            if (idx == 3) { return "磨砂光屏"; }
            if (idx == 4) { return "短焦距 f=8cm"; }
            return "长焦距 f=12cm";
        }
        if (ch == 4)
        {
            if (idx == 0) { return "酒精灯"; }
            if (idx == 1) { return "套杯沸腾"; }
            if (idx == 2) { return "白气放大"; }
            if (idx == 3) { return "海波晶体"; }
            if (idx == 4) { return "石蜡样本"; }
            return "微观放大镜";
        }
        if (idx == 0) { return "金属小车"; }
        if (idx == 1) { return "刻度长斜面"; }
        if (idx == 2) { return "光电门组"; }
        if (idx == 3) { return "数字计时器"; }
        if (idx == 4) { return "金属挡板"; }
        return "参照物网格";
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        float w = this.ActualWidth > 140.0f ? this.ActualWidth : 230.0f;
        float lx = e.X - this.LayoutX - 10.0f;
        float ly = e.Y - this.LayoutY - 30.0f;
        float cellW = (w - 26.0f) * 0.5f;
        int col = lx >= cellW + 6.0f ? 1 : 0;
        int row = (int)(ly / 54.0f);
        if (row >= 0 && row < 3)
        {
            SelectedIndex = row * 2 + col;
            InvalidateDraw();
            var cb = OnItemClicked;
            if (cb != null) { cb(SelectedIndex); }
        }
        e.Handled = true;
    }

    private void DrawMiniIcon(DrawingContext dc, int ch, int idx, float cx, float cy, uint accent)
    {
        uint steel = ParseUtil.ParseColor("#FF5C6670");
        uint glass = ParseUtil.ParseColor("#6653DFED");
        if (ch == 1)
        {
            if (idx == 0)
            {
                dc.FillRoundedRect(cx - 12.0f, cy + 5.0f, 24.0f, 8.0f, 2.0f, 2.0f, ParseUtil.ParseColor("#FFA86D3B"));
                dc.DrawLine(cx, cy + 5.0f, cx, cy - 1.0f, steel, 2.2f);
                dc.DrawLine(cx - 5.0f, cy - 1.0f, cx + 5.0f, cy - 1.0f, steel, 2.2f);
                dc.DrawLine(cx - 5.0f, cy - 1.0f, cx - 5.0f, cy - 13.0f, accent, 2.2f);
                dc.DrawLine(cx + 5.0f, cy - 1.0f, cx + 5.0f, cy - 13.0f, accent, 2.2f);
                return;
            }
            if (idx == 1)
            {
                dc.FillEllipse(cx, cy, 11.0f, 12.0f, glass);
                dc.StrokeEllipse(cx, cy, 11.0f, 12.0f, accent, 1.4f);
                dc.FillRoundedRect(cx - 14.0f, cy + 8.0f, 28.0f, 5.0f, 2.0f, 2.0f, steel);
                return;
            }
        }
        if (ch == 2)
        {
            if (idx == 0)
            {
                dc.DrawLine(cx - 13.0f, cy - 8.0f, cx + 1.0f, cy + 2.0f, steel, 5.0f);
                dc.DrawLine(cx + 2.0f, cy + 3.0f, cx + 14.0f, cy + 11.0f, ParseUtil.ParseColor("#FFFF453A"), 2.2f);
                return;
            }
            if (idx == 1)
            {
                dc.StrokeEllipse(cx, cy + 6.0f, 13.0f, 11.0f, accent, 1.5f);
                dc.DrawLine(cx - 14.0f, cy + 8.0f, cx + 14.0f, cy + 8.0f, steel, 3.0f);
                return;
            }
        }
        if (ch == 3)
        {
            if (idx == 0)
            {
                dc.FillRoundedRect(cx - 4.0f, cy - 1.0f, 8.0f, 13.0f, 2.0f, 2.0f, ParseUtil.ParseColor("#FFF2D7A8"));
                dc.FillEllipse(cx, cy - 7.0f, 3.5f, 6.0f, ParseUtil.ParseColor("#FFFFA43A"));
                return;
            }
            if (idx == 1)
            {
                dc.FillEllipse(cx, cy, 5.5f, 13.0f, glass);
                dc.StrokeEllipse(cx, cy, 5.5f, 13.0f, accent, 1.5f);
                return;
            }
        }
        if (ch == 4)
        {
            if (idx == 0)
            {
                dc.FillEllipse(cx, cy + 5.0f, 11.0f, 7.0f, glass);
                dc.StrokeEllipse(cx, cy + 5.0f, 11.0f, 7.0f, steel, 1.2f);
                dc.FillEllipse(cx, cy - 6.0f, 4.0f, 6.5f, ParseUtil.ParseColor("#FFFF9E38"));
                return;
            }
            if (idx == 1)
            {
                dc.FillRoundedRect(cx - 10.0f, cy - 8.0f, 20.0f, 20.0f, 3.0f, 3.0f, glass);
                dc.StrokeRoundedRect(cx - 10.0f, cy - 8.0f, 20.0f, 20.0f, 3.0f, 3.0f, accent, 1.3f);
                return;
            }
        }
        if (ch == 5 && idx == 0)
        {
            dc.FillRoundedRect(cx - 12.0f, cy - 5.0f, 24.0f, 9.0f, 2.0f, 2.0f, steel);
            dc.FillEllipse(cx - 7.0f, cy + 6.0f, 4.0f, 4.0f, accent);
            dc.FillEllipse(cx + 7.0f, cy + 6.0f, 4.0f, 4.0f, accent);
            return;
        }
        // Generic precision instrument badge icon
        dc.FillRoundedRect(cx - 11.0f, cy - 9.0f, 22.0f, 18.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFE8E2D7"));
        dc.StrokeRoundedRect(cx - 11.0f, cy - 9.0f, 22.0f, 18.0f, 4.0f, 4.0f, accent, 1.2f);
        dc.DrawLine(cx - 6.0f, cy + 2.0f, cx - 1.0f, cy - 4.0f, accent, 1.6f);
        dc.DrawLine(cx - 1.0f, cy - 4.0f, cx + 6.0f, cy + 3.0f, ParseUtil.ParseColor("#FF9A5A12"), 1.6f);
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 140.0f ? this.ActualWidth : 230.0f;
        float h = this.ActualHeight > 160.0f ? this.ActualHeight : 196.0f;

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFFEFDFB"));
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
        dc.DrawText("器材架", 12.0f, 8.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 12.5f, ParseUtil.ParseColor("#FF1F252B"));

        float pad = 10.0f;
        float gap = 6.0f;
        float cellW = (w - pad * 2.0f - gap) * 0.5f;
        float cellH = 48.0f;

        int i = 0;
        while (i < 6)
        {
            int row = i / 2;
            int col = i % 2;
            float x = pad + (float)col * (cellW + gap);
            float y = 30.0f + (float)row * (cellH + gap);
            bool sel = (i == SelectedIndex);

            dc.FillRoundedRect(x, y, cellW, cellH, 7.0f, 7.0f, sel ? ParseUtil.ParseColor("#FFE2F4F7") : ParseUtil.ParseColor("#FFF9F6F0"));
            dc.StrokeRoundedRect(x, y, cellW, cellH, 7.0f, 7.0f, sel ? ParseUtil.ParseColor("#FF157A8E") : ParseUtil.ParseColor("#FFE4DDD0"), sel ? 1.5f : 1.0f);
            DrawMiniIcon(dc, Chapter, i, x + cellW * 0.5f, y + 18.0f, sel ? ParseUtil.ParseColor("#FF157A8E") : ParseUtil.ParseColor("#FF5C6670"));
            dc.DrawText(ItemName(Chapter, i), x + 2.0f, y + 31.0f, cellW - 4.0f, 15.0f, "Droid Sans Fallback", 10.5f,
                sel ? ParseUtil.ParseColor("#FF157A8E") : ParseUtil.ParseColor("#FF1F252B"), HorizontalAlignment.Center, VerticalAlignment.Top);
            i = i + 1;
        }
    }
}

public class LiveTelemetryCard : CustomDrawElement
{
    private string[] _keys;
    private string[] _vals;
    private uint[] _cols;
    private int _count = 0;

    public LiveTelemetryCard() : base()
    {
        _keys = new string[0];
        _vals = new string[0];
        _cols = new uint[0];
        int i = 0;
        while (i < 5)
        {
            _keys.Push("");
            _vals.Push("");
            _cols.Push(ParseUtil.ParseColor("#FF157A8E"));
            i = i + 1;
        }
    }

    public override string GetTypeName() { return "LiveTelemetryCard"; }

    public void SetRows4(string k0, string v0, uint c0, string k1, string v1, uint c1, string k2, string v2, uint c2, string k3, string v3, uint c3)
    {
        _count = 4;
        _keys[0] = k0; _vals[0] = v0; _cols[0] = c0;
        _keys[1] = k1; _vals[1] = v1; _cols[1] = c1;
        _keys[2] = k2; _vals[2] = v2; _cols[2] = c2;
        _keys[3] = k3; _vals[3] = v3; _cols[3] = c3;
        InvalidateDraw();
    }

    public void SetRows5(string k0, string v0, uint c0, string k1, string v1, uint c1, string k2, string v2, uint c2, string k3, string v3, uint c3, string k4, string v4, uint c4)
    {
        _count = 5;
        _keys[0] = k0; _vals[0] = v0; _cols[0] = c0;
        _keys[1] = k1; _vals[1] = v1; _cols[1] = c1;
        _keys[2] = k2; _vals[2] = v2; _cols[2] = c2;
        _keys[3] = k3; _vals[3] = v3; _cols[3] = c3;
        _keys[4] = k4; _vals[4] = v4; _cols[4] = c4;
        InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 140.0f ? this.ActualWidth : 230.0f;
        float h = this.ActualHeight > 120.0f ? this.ActualHeight : 176.0f;

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFFEFDFB"));
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
        dc.DrawText("关键读数", 12.0f, 9.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 12.5f, ParseUtil.ParseColor("#FF1F252B"));

        float rowH = _count > 4 ? 26.0f : 31.0f;
        int i = 0;
        while (i < _count)
        {
            float ry = 32.0f + (float)i * rowH;
            dc.FillRoundedRect(10.0f, ry, w - 20.0f, rowH - 4.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFF9F6F0"));
            dc.DrawText(_keys[i], 16.0f, ry + 4.0f, w * 0.45f, 17.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF5C6670"));
            uint vc = _cols[i];
            if (vc == ParseUtil.ParseColor("#FF38D9F5") || vc == ParseUtil.ParseColor("#FF53DFED")) { vc = ParseUtil.ParseColor("#FF157A8E"); }
            else if (vc == ParseUtil.ParseColor("#FFFFB65E") || vc == ParseUtil.ParseColor("#FFF59E38")) { vc = ParseUtil.ParseColor("#FF9A5A12"); }
            else if (vc == ParseUtil.ParseColor("#FF4CDCC9") || vc == ParseUtil.ParseColor("#FF2DD4BF")) { vc = ParseUtil.ParseColor("#FF0F8B6C"); }
            else if (vc == ParseUtil.ParseColor("#FFE8F4FC") || vc == ParseUtil.ParseColor("#FFEFFFFF")) { vc = ParseUtil.ParseColor("#FF1F252B"); }
            dc.DrawText(_vals[i], w * 0.40f, ry + 3.0f, w * 0.60f - 16.0f, 18.0f, "Consolas", 12.0f, vc, HorizontalAlignment.Right, VerticalAlignment.Top);
            i = i + 1;
        }
    }
}

// ============================================================================
// Right-Column Real-Time Scientific Chart Card (unique visualization per Ch1-5)
// ============================================================================
public class RightScienceChartCard : CustomDrawElement
{
    public int Chapter { get; set; } = 1;
    // Ch1 Sound & Voice Capture / Comparison
    public float FreqHz { get; set; } = 440.0f;
    public float AmpNorm { get; set; } = 0.6f;
    public float PhaseRad { get; set; } = 0.0f;
    public int Timbre { get; set; } = 0; // 0=Sine, 1=Flute, 2=Violin, 3=Ruler, 4=Noise, 5=Bell
    public float PressureKpa { get; set; } = 101.3f;
    public bool SoundActive { get; set; } = true;
    public float RulerEnv { get; set; } = 1.0f;
    public int CompareMode { get; set; } = 0; // 0=Sim Dual, 1=Live Voice vs Fork, 2=Voice A vs B
    public bool MicLive { get; set; } = false;
    public bool AudioPlaying { get; set; } = false;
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
    private float[] _liveWave;
    private float[] _liveFft;
    private float[] _slotAWave;
    private float[] _slotBWave;
    // Ch2 Light (Mirror / Reflection / Pinhole)
    public int Ch2SubMode { get; set; } = 1;
    public float IncidentDeg { get; set; } = 40.0f;
    public float Ch2MirrorU { get; set; } = 80.0f;
    public float Ch2VisualAngle { get; set; } = 53.1f;
    public float Ch2ApertureMm { get; set; } = 2.0f;
    public bool Ch2ShadowCompare { get; set; } = false;
    // Ch3 Optics
    public float FocalCm { get; set; } = 10.0f;
    public float ObjectCm { get; set; } = 25.0f;
    public float ImageCm { get; set; } = 16.7f;
    // Ch4 Thermal (Melt / DoubleCup / WhiteGas)
    public int Ch4SubMode { get; set; } = 0;
    public int Substance { get; set; } = 1;
    public float TimeSec { get; set; } = 60.0f;
    public float TempC { get; set; } = 48.0f;
    public bool Ch4HeaterOn { get; set; } = true;
    public float Ch4HeaterOffSec { get; set; } = -1.0f;
    public float Ch4HeaterWatt { get; set; } = 150.0f;
    public float Ch4PressureKpa { get; set; } = 101.3f;
    public int Ch4MagZone { get; set; } = 0;
    // Ch5 Motion
    public int MotionMode { get; set; } = 2;
    public float MotionT { get; set; } = 4.0f;
    public float MotionTMax { get; set; } = 10.0f;
    public float MotionS { get; set; } = 4.0f;
    public float MotionV { get; set; } = 2.0f;
    public float MotionAccel { get; set; } = 0.5f;
    private float[] _customS;
    private float[] _customV;
    // AI Tutor Highlight
    public string ActiveHighlightId { get; set; } = "";
    public float HighlightAlpha { get; set; } = 0.0f;
    public Action<float> OnTimeScrubbed;

    private bool _scrubbing = false;

    public RightScienceChartCard() : base()
    {
        this.Focusable = true;
        _liveWave = new float[0];
        _liveFft = new float[0];
        _slotAWave = new float[0];
        _slotBWave = new float[0];
        int i = 0;
        while (i < 64)
        {
            _liveWave.Push(0.0f);
            _slotAWave.Push(0.0f);
            _slotBWave.Push(0.0f);
            i = i + 1;
        }
        int j = 0;
        while (j < 24)
        {
            _liveFft.Push(0.05f);
            j = j + 1;
        }
    }

    public void ApplyVoiceTelemetry(
        string srcTag, bool micOn, bool hasA, bool hasB,
        float livePitch, float liveRms, float liveDb, bool liveVoiced,
        float[] liveWave, float[] liveFft,
        float aPitch, float aRms, float[] aWave,
        float bPitch, float bRms, float[] bWave,
        string cmpSummary)
    {
        VoiceSourceTag = srcTag;
        MicLive = micOn;
        HasSlotA = hasA;
        HasSlotB = hasB;
        MicPitchHz = livePitch;
        MicRmsPct = liveRms;
        MicDb = liveDb;
        MicVoiced = liveVoiced;
        SlotAPitchHz = aPitch;
        SlotARmsPct = aRms;
        SlotBPitchHz = bPitch;
        SlotBRmsPct = bRms;
        CompareSummary = cmpSummary;
        if (liveWave != null && liveWave.Length >= 64) { _liveWave = liveWave; }
        if (liveFft != null && liveFft.Length >= 24) { _liveFft = liveFft; }
        if (aWave != null && aWave.Length >= 64) { _slotAWave = aWave; }
        if (bWave != null && bWave.Length >= 64) { _slotBWave = bWave; }
        InvalidateDraw();
    }

    public override string GetTypeName() { return "RightScienceChartCard"; }

    private void ScrubAtLocalX(float localX)
    {
        if (Chapter != 4 && Chapter != 5) { return; }
        if (Chapter == 4 && Ch4SubMode == 2) { return; }
        float w = this.ActualWidth > 180.0f ? this.ActualWidth : 330.0f;
        float gx = 36.0f;
        float gw = w - 50.0f;
        if (gw < 40.0f) { return; }
        float frac = Math.Clampf((localX - gx) / gw, 0.0f, 1.0f);
        float maxT = Chapter == 4 ? 120.0f : MotionTMax;
        var cb = OnTimeScrubbed;
        if (cb != null) { cb(frac * maxT); }
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        if (Chapter == 4 || Chapter == 5)
        {
            _scrubbing = true;
            this.CaptureMouse();
            ScrubAtLocalX(e.X - this.LayoutX);
            e.Handled = true;
        }
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        if (_scrubbing)
        {
            ScrubAtLocalX(e.X - this.LayoutX);
            e.Handled = true;
        }
    }

    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        if (_scrubbing)
        {
            _scrubbing = false;
            this.ReleaseMouseCapture();
            e.Handled = true;
        }
    }

    private void DrawGlowLine(DrawingContext dc, float x1, float y1, float x2, float y2, uint glowCol, uint coreCol, float coreW)
    {
        dc.DrawLine(x1, y1, x2, y2, glowCol, coreW * 2.8f);
        dc.DrawLine(x1, y1, x2, y2, coreCol, coreW);
    }

    private void DrawGridBox(DrawingContext dc, float x, float y, float w, float h, int cols, int rows)
    {
        dc.FillRoundedRect(x, y, w, h, 6.0f, 6.0f, ParseUtil.ParseColor("#FFFCFBF7"));
        dc.StrokeRoundedRect(x, y, w, h, 6.0f, 6.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
        uint g = ParseUtil.ParseColor("#FFEDE8DF");
        int c = 1;
        while (c < cols)
        {
            float gx = x + w * (float)c / (float)cols;
            dc.DrawLine(gx, y + 2.0f, gx, y + h - 2.0f, g, 1.0f);
            c = c + 1;
        }
        int r = 1;
        while (r < rows)
        {
            float gy = y + h * (float)r / (float)rows;
            dc.DrawLine(x + 2.0f, gy, x + w - 2.0f, gy, g, 1.0f);
            r = r + 1;
        }
    }

    public void SetCustomMotionSamples(float[] ss, float[] vs)
    {
        _customS = ss;
        _customV = vs;
    }

    private float EvalCh1SimWave(float th, int timbre)
    {
        if (timbre == 1) { return 0.78f * Math.Sinf(th) + 0.28f * Math.Sinf(2.0f * th) + 0.10f * Math.Sinf(3.0f * th); }
        if (timbre == 2) { return 0.65f * Math.Sinf(th) - 0.32f * Math.Sinf(2.0f * th) + 0.21f * Math.Sinf(3.0f * th) - 0.14f * Math.Sinf(4.0f * th); }
        if (timbre == 3)
        {
            float env = Math.Clampf(RulerEnv, 0.0f, 1.0f);
            float h2 = 0.25f + 0.75f * env;
            float h3 = 0.10f + 0.90f * env * env;
            float h5 = 0.04f + 0.96f * env * env * env;
            return Math.Clampf(
                0.62f * Math.Sinf(th) +
                0.26f * h2 * Math.Sinf(2.0f * th + 0.35f) +
                0.16f * h3 * Math.Sinf(3.0f * th - 0.55f) +
                0.11f * h5 * Math.Sinf(5.0f * th + 0.85f),
                -1.0f, 1.0f);
        }
        if (timbre == 4)
        {
            return 0.34f * Math.Sinf(1.732f * th + 0.7f) + 0.28f * Math.Sinf(3.1416f * th + 1.9f) +
                   0.22f * Math.Sinf(5.656f * th + 3.1f) + 0.16f * Math.Sinf(9.165f * th + 0.3f);
        }
        if (timbre == 5)
        {
            // Electric bell: 920Hz fundamental + 2.41x / 3.87x metallic overtones (matches StudioAudioHost.cpp)
            return 0.55f * Math.Sinf(th) + 0.28f * Math.Sinf(2.41f * th) + 0.17f * Math.Sinf(3.87f * th);
        }
        return Math.Sinf(th);
    }

    private void RenderCh1(DrawingContext dc, float w, float h)
    {
        uint cyanGlow = ParseUtil.ParseColor("#4438D9F5");
        uint cyanCore = ParseUtil.ParseColor("#FF157A8E");
        uint amberGlow = ParseUtil.ParseColor("#44F59E38");
        uint amberCore = ParseUtil.ParseColor("#FFD97706");
        uint emerald = ParseUtil.ParseColor("#FF0F8B6C");

        string title = "波形与频谱";
        if (CompareMode == 1)
        {
            title = VoiceSourceTag == "mic" ? "实采人声 vs 音叉" : "演示人声 vs 音叉";
        }
        else if (CompareMode == 2)
        {
            title = "人声 A / B 对比";
        }
        else if (!SoundActive)
        {
            title = Timbre == 3 ? "钢尺 · 已衰减静止" : "声波 · 已停振";
        }
        else if (Timbre == 3)
        {
            title = "钢尺 · 强→弱衰减";
        }
        else if (AudioPlaying)
        {
            title = "波形与频谱 · 发声中";
        }
        dc.DrawText(title, 12.0f, 8.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 12.2f, ParseUtil.ParseColor("#FF1F252B"));

        float x = 12.0f;
        float gw = w - 24.0f;
        float scopeH = (h - 46.0f) * 0.62f;
        float scopeY = 30.0f;
        DrawGridBox(dc, x, scopeY, gw, scopeH, 8, 4);

        float fftY = scopeY + scopeH + 8.0f;
        float fftH = h - fftY - 10.0f;

        if (CompareMode == 1)
        {
            // Mode 1: Overlaid Live Human Voice (Cyan) vs Matched-Frequency Pure Tuning Fork (Amber)
            float mid = scopeY + scopeH * 0.52f;
            float ampPx = scopeH * 0.36f;
            dc.DrawLine(x + 2.0f, mid, x + gw - 2.0f, mid, ParseUtil.ParseColor("#446A89A8"), 1.0f);

            float refF = MicPitchHz > 60.0f ? MicPitchHz : FreqHz;
            float refCycles = refF * 0.010f;
            float px = x + 4.0f;
            float pyRef = mid;
            float pyMic = mid;
            int i = 0;
            while (i < 64)
            {
                float u = (float)i / 63.0f;
                float cx = x + 4.0f + u * (gw - 8.0f);
                float cyRef = mid - Math.Sinf(u * refCycles * 6.2831853f) * (ampPx * 0.72f);
                float mv = i < _liveWave.Length ? _liveWave[i] : 0.0f;
                float cyMic = mid - mv * ampPx;
                if (i > 0)
                {
                    if (i % 2 == 1) { dc.DrawLine(px, pyRef, cx, cyRef, amberCore, 1.5f); }
                    DrawGlowLine(dc, px, pyMic, cx, cyMic, cyanGlow, cyanCore, 1.8f);
                }
                px = cx; pyRef = cyRef; pyMic = cyMic;
                i = i + 1;
            }
            string micLbl = MicVoiced
                ? ("人声 f=" + LabPresetsCatalog.Fmt1(MicPitchHz) + "Hz " + LabPresetsCatalog.Fmt1(MicDb) + "dB")
                : (MicLive ? "监听中: 请发“啊—”长音" : "点击“采集人声”或“演示”");
            dc.DrawText(micLbl, x + 6.0f, scopeY + 3.0f, gw * 0.62f, 14.0f, "Droid Sans Fallback", 9.5f, cyanCore);
            dc.DrawText("橙虚线: 同频纯音叉", x + gw * 0.54f, scopeY + 3.0f, gw * 0.44f, 14.0f, "Droid Sans Fallback", 9.5f, amberCore, HorizontalAlignment.Right, VerticalAlignment.Top);

            if (fftH < 26.0f) { return; }
            DrawGridBox(dc, x, fftY, gw, fftH, 6, 2);
            dc.DrawText("实采人声频谱 (泛音决定音色)", x + 6.0f, fftY + 2.0f, gw - 12.0f, 14.0f, "Droid Sans Fallback", 9.5f, emerald);
            float bw = (gw - 16.0f) / 24.0f;
            int b = 0;
            while (b < 24)
            {
                float hFrac = b < _liveFft.Length ? Math.Clampf(_liveFft[b], 0.05f, 0.95f) : 0.06f;
                float bh = (fftH - 18.0f) * hFrac;
                float bx = x + 8.0f + (float)b * bw;
                uint bc = hFrac > 0.52f ? emerald : ParseUtil.ParseColor("#AA22A5C4");
                dc.FillRoundedRect(bx + 1.0f, fftY + fftH - 4.0f - bh, bw - 2.5f, bh, 1.5f, 1.5f, bc);
                b = b + 1;
            }
            return;
        }

        if (CompareMode == 2)
        {
            // Mode 2: Voice Slot A (Cyan) vs Voice Slot B (Amber) Overlaid Comparison
            float mid = scopeY + scopeH * 0.54f;
            float ampPx = scopeH * 0.34f;
            dc.DrawLine(x + 2.0f, mid, x + gw - 2.0f, mid, ParseUtil.ParseColor("#446A89A8"), 1.0f);

            float scaleA = HasSlotA ? Math.Clampf(0.30f + SlotARmsPct / 110.0f, 0.25f, 1.0f) : 0.0f;
            float scaleB = HasSlotB ? Math.Clampf(0.30f + SlotBRmsPct / 110.0f, 0.25f, 1.0f) : 0.0f;
            float px = x + 4.0f;
            float pyA = mid;
            float pyB = mid;
            int i = 0;
            while (i < 64)
            {
                float u = (float)i / 63.0f;
                float cx = x + 4.0f + u * (gw - 8.0f);
                float va = (HasSlotA && i < _slotAWave.Length) ? _slotAWave[i] : 0.0f;
                float vb = (HasSlotB && i < _slotBWave.Length) ? _slotBWave[i] : 0.0f;
                float cyA = mid - va * ampPx * scaleA;
                float cyB = mid - vb * ampPx * scaleB;
                if (i > 0)
                {
                    if (HasSlotB) { DrawGlowLine(dc, px, pyB, cx, cyB, amberGlow, amberCore, 1.6f); }
                    if (HasSlotA) { DrawGlowLine(dc, px, pyA, cx, cyA, cyanGlow, cyanCore, 1.8f); }
                }
                px = cx; pyA = cyA; pyB = cyB;
                i = i + 1;
            }
            string lblA = HasSlotA ? ("A: " + LabPresetsCatalog.Fmt1(SlotAPitchHz) + "Hz " + LabPresetsCatalog.Fmt1(SlotARmsPct) + "%") : "A: 待录制";
            string lblB = HasSlotB ? ("B: " + LabPresetsCatalog.Fmt1(SlotBPitchHz) + "Hz " + LabPresetsCatalog.Fmt1(SlotBRmsPct) + "%") : "B: 待录制";
            dc.DrawText(lblA, x + 6.0f, scopeY + 3.0f, gw * 0.48f, 14.0f, "Droid Sans Fallback", 9.5f, cyanCore);
            dc.DrawText(lblB, x + gw * 0.50f, scopeY + 3.0f, gw * 0.48f, 14.0f, "Droid Sans Fallback", 9.5f, amberCore, HorizontalAlignment.Right, VerticalAlignment.Top);

            if (fftH < 26.0f) { return; }
            DrawGridBox(dc, x, fftY, gw, fftH, 4, 2);
            dc.DrawText("量化波形对比结论", x + 8.0f, fftY + 4.0f, gw - 16.0f, 14.0f, "Droid Sans Fallback", 9.5f, emerald);
            string cmpTxt = CompareSummary != "" ? CompareSummary : "点击「录人声A」与「录人声B」对比音调疏密与响度振幅";
            dc.DrawText(cmpTxt, x + 8.0f, fftY + 21.0f, gw - 16.0f, fftH - 24.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF1F252B"));
            return;
        }

        // Mode 0: Simulation Dual-Trace (Active Instrument/Source vs 440Hz Reference Fork)
        float effFreq = Timbre == 5 ? 920.0f : FreqHz;
        float effAmp = 0.0f;
        if (SoundActive)
        {
            if (Timbre == 5)
            {
                float vacGain = Math.Clampf(LabPresetsCatalog.ComputeBellJarDb(PressureKpa, 75.0f) / 75.0f, 0.0f, 1.0f);
                effAmp = AmpNorm * vacGain;
            }
            else
            {
                effAmp = AmpNorm;
            }
        }
        effAmp = Math.Clampf(effAmp, 0.0f, 1.0f);

        float mid1 = scopeY + scopeH * 0.28f;
        float mid2 = scopeY + scopeH * 0.72f;
        float ampPx = scopeH * 0.19f;
        dc.DrawLine(x + 2.0f, mid1, x + gw - 2.0f, mid1, ParseUtil.ParseColor("#2A5A7A9A"), 1.0f);
        dc.DrawLine(x + 2.0f, mid2, x + gw - 2.0f, mid2, ParseUtil.ParseColor("#2A5A7A9A"), 1.0f);

        float cycles = effFreq * 0.010f;
        int segs = 72;
        float px1 = x + 4.0f;
        float py1 = mid1;
        float py2 = mid2;
        int i = 0;
        while (i <= segs)
        {
            float u = (float)i / (float)segs;
            float cx = x + 4.0f + u * (gw - 8.0f);
            float th = u * cycles * 6.2831853f - PhaseRad;
            float wv = effAmp > 0.001f ? EvalCh1SimWave(th, Timbre) : 0.0f;
            float cy1 = mid1 - wv * (ampPx * effAmp);
            float cy2 = mid2 - Math.Sinf(u * 4.4f * 6.2831853f - PhaseRad) * (ampPx * 0.50f);
            if (i > 0)
            {
                DrawGlowLine(dc, px1, py1, cx, cy1, cyanGlow, cyanCore, 1.7f);
                DrawGlowLine(dc, px1, py2, cx, cy2, amberGlow, amberCore, 1.5f);
            }
            px1 = cx; py1 = cy1; py2 = cy2;
            i = i + 1;
        }
        if (ActiveHighlightId == "channelA_amp_arrow" && HighlightAlpha > 0.05f && effAmp > 0.02f)
        {
            float ax = x + gw * 0.20f;
            float topY = mid1 - ampPx * effAmp;
            dc.DrawLine(ax, mid1, ax, topY, amberCore, 2.6f);
            dc.FillEllipse(ax, topY, 4.0f, 4.0f, amberCore);
        }
        else if (ActiveHighlightId == "channelB_blue_peaks" && HighlightAlpha > 0.05f && effAmp > 0.02f)
        {
            dc.StrokeRoundedRect(x + 2.0f, scopeY + 2.0f, gw - 4.0f, scopeH * 0.48f, 4.0f, 4.0f, cyanCore, 2.0f);
        }

        string srcName = Timbre == 0 ? "音叉" : (Timbre == 1 ? "长笛" : (Timbre == 2 ? "小提琴" : (Timbre == 3 ? "钢尺" : (Timbre == 4 ? "噪声" : "电铃"))));
        string topWaveLbl = !SoundActive
            ? (srcName + " (已停振 · 0%)")
            : (Timbre == 5
                ? ("电铃 920Hz (" + LabPresetsCatalog.Fmt1(PressureKpa) + "kPa)")
                : (srcName + " " + LabPresetsCatalog.Fmt1(effFreq) + "Hz " + ("" + (int)(effAmp * 100.0f + 0.5f)) + "%"));
        dc.DrawText(topWaveLbl, x + 6.0f, scopeY + 3.0f, gw - 12.0f, 14.0f, "Droid Sans Fallback", 9.5f, cyanCore);
        dc.DrawText("基准音叉 440Hz 50%", x + 6.0f, scopeY + scopeH * 0.50f + 2.0f, 140.0f, 14.0f, "Droid Sans Fallback", 9.5f, amberCore);

        // Bottom 24-bar FFT spectrum (100 Hz .. 2400 Hz, 100 Hz/bin matching C++ AnalyzePcmFrame)
        if (fftH < 26.0f) { return; }
        DrawGridBox(dc, x, fftY, gw, fftH, 6, 2);
        dc.DrawText("频谱分析 (100–2400 Hz · 基频与谐波)", x + 6.0f, fftY + 2.0f, gw - 12.0f, 14.0f, "Droid Sans Fallback", 9.5f, ParseUtil.ParseColor("#FF5C6670"));
        int bars = 24;
        float bw = (gw - 16.0f) / (float)bars;
        int b = 0;
        while (b < bars)
        {
            float binFreq = (float)(b + 1) * 100.0f;
            float hFrac = 0.02f;
            if (effAmp > 0.005f)
            {
                if (Timbre == 4)
                {
                    hFrac = 0.18f + 0.52f * effAmp * (0.5f + 0.5f * Math.Sinf((float)b * 2.3f + PhaseRad));
                }
                else
                {
                    float d1 = (binFreq - effFreq) / 100.0f;
                    hFrac = 0.02f + 0.88f * effAmp / (1.0f + d1 * d1 * 1.3f);
                    if (Timbre == 1)
                    {
                        float d2 = (binFreq - effFreq * 2.0f) / 100.0f;
                        hFrac = hFrac + 0.32f * effAmp / (1.0f + d2 * d2 * 1.4f);
                        float d3 = (binFreq - effFreq * 3.0f) / 100.0f;
                        hFrac = hFrac + 0.12f * effAmp / (1.0f + d3 * d3 * 1.5f);
                    }
                    else if (Timbre == 2)
                    {
                        float d2 = (binFreq - effFreq * 2.0f) / 100.0f;
                        hFrac = hFrac + 0.43f * effAmp / (1.0f + d2 * d2 * 1.4f);
                        float d3 = (binFreq - effFreq * 3.0f) / 100.0f;
                        hFrac = hFrac + 0.28f * effAmp / (1.0f + d3 * d3 * 1.5f);
                        float d4 = (binFreq - effFreq * 4.0f) / 100.0f;
                        hFrac = hFrac + 0.19f * effAmp / (1.0f + d4 * d4 * 1.6f);
                    }
                    else if (Timbre == 3)
                    {
                        float envR = Math.Clampf(RulerEnv, 0.0f, 1.0f);
                        float d2 = (binFreq - effFreq * 2.0f) / 100.0f;
                        hFrac = hFrac + 0.38f * effAmp * envR / (1.0f + d2 * d2 * 1.4f);
                        float d3 = (binFreq - effFreq * 3.0f) / 100.0f;
                        hFrac = hFrac + 0.22f * effAmp * envR * envR / (1.0f + d3 * d3 * 1.5f);
                        float d5 = (binFreq - effFreq * 5.0f) / 100.0f;
                        hFrac = hFrac + 0.14f * effAmp * envR * envR * envR / (1.0f + d5 * d5 * 1.6f);
                    }
                    else if (Timbre == 5)
                    {
                        float db2 = (binFreq - effFreq * 2.41f) / 100.0f;
                        hFrac = hFrac + 0.46f * effAmp / (1.0f + db2 * db2 * 1.3f);
                    }
                }
            }
            hFrac = Math.Clampf(hFrac, 0.02f, 0.94f);
            float bh = (fftH - 18.0f) * hFrac;
            float bx = x + 8.0f + (float)b * bw;
            uint bc = effAmp <= 0.005f ? ParseUtil.ParseColor("#5538526B") : (hFrac > 0.55f ? cyanCore : ParseUtil.ParseColor("#AA22A5C4"));
            dc.FillRoundedRect(bx + 1.0f, fftY + fftH - 4.0f - bh, bw - 2.5f, bh, 1.5f, 1.5f, bc);
            b = b + 1;
        }
    }

    private void RenderCh2(DrawingContext dc, float w, float h)
    {
        float x = 34.0f;
        float y = 32.0f;
        float gw = w - 48.0f;
        float gh = h - 56.0f;

        if (Ch2SubMode == 0)
        {
            dc.DrawText("平面镜成像：像高恒定 vs 视角 α(u)", 12.0f, 8.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 12.2f, ParseUtil.ParseColor("#FF1F252B"));
            DrawGridBox(dc, x, y, gw, gh, 6, 5);
            // Constant image height horizontal line (160cm = 80% height in cyan)
            float hY = y + gh * 0.24f;
            DrawGlowLine(dc, x, hY, x + gw, hY, ParseUtil.ParseColor("#3838D9F5"), ParseUtil.ParseColor("#FF157A8E"), 1.8f);
            // Visual angle alpha(u) decreasing curve in amber
            float px = x; float py = y;
            int k = 0;
            while (k <= 32)
            {
                float u = 40.0f + (float)k * (280.0f / 32.0f);
                float alpha = LabPresetsCatalog.PlaneMirrorVisualAngleDeg(160.0f, u);
                float cx = x + ((u - 40.0f) / 280.0f) * gw;
                float cy = y + gh - Math.Clampf(alpha / 90.0f, 0.0f, 1.0f) * gh;
                if (k > 0) { DrawGlowLine(dc, px, py, cx, cy, ParseUtil.ParseColor("#38F59E38"), ParseUtil.ParseColor("#FFD97706"), 1.8f); }
                px = cx; py = cy;
                k = k + 1;
            }
            float curX = x + Math.Clampf((Ch2MirrorU - 40.0f) / 280.0f, 0.0f, 1.0f) * gw;
            float curY = y + gh - Math.Clampf(Ch2VisualAngle / 90.0f, 0.0f, 1.0f) * gh;
            dc.DrawLine(curX, y, curX, y + gh, ParseUtil.ParseColor("#5538D9F5"), 1.0f);
            dc.FillEllipse(curX, hY, 4.2f, 4.2f, ParseUtil.ParseColor("#FF157A8E"));
            dc.FillEllipse(curX, curY, 5.0f, 5.0f, ParseUtil.ParseColor("#FFD97706"));
            dc.DrawText("像高恒 160cm (青)", x + 6.0f, y + 4.0f, 120.0f, 14.0f, "Droid Sans Fallback", 9.5f, ParseUtil.ParseColor("#FF157A8E"));
            dc.DrawText("视角 α=" + LabPresetsCatalog.Fmt1(Ch2VisualAngle) + "° (橙)", x + gw - 122.0f, y + 4.0f, 118.0f, 14.0f, "Droid Sans Fallback", 9.5f, ParseUtil.ParseColor("#FFD97706"), HorizontalAlignment.Right, VerticalAlignment.Top);
            dc.DrawText("物距 u (40–320 cm)", x + gw * 0.5f - 48.0f, y + gh + 4.0f, 96.0f, 15.0f, "Droid Sans Fallback", 10.0f, ParseUtil.ParseColor("#FF5C6670"));
            return;
        }
        if (Ch2SubMode == 2)
        {
            dc.DrawText("小孔成像：孔径 d 与像清晰度关系", 12.0f, 8.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 12.2f, ParseUtil.ParseColor("#FF1F252B"));
            DrawGridBox(dc, x, y, gw, gh, 6, 4);
            float splitX = x + (8.0f / 40.0f) * gw;
            dc.FillRoundedRect(x + 2.0f, y + 2.0f, splitX - x - 2.0f, gh - 4.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#222DD4BF"));
            float px = x; float py = y;
            int k = 0;
            while (k <= 32)
            {
                float d = 1.0f + (float)k * (39.0f / 32.0f);
                float sharp = 1.0f / (1.0f + (d / 8.0f) * (d / 8.0f));
                float cx = x + (d / 40.0f) * gw;
                float cy = y + gh - sharp * (gh - 8.0f) - 4.0f;
                if (k > 0) { DrawGlowLine(dc, px, py, cx, cy, ParseUtil.ParseColor("#3838D9F5"), ParseUtil.ParseColor("#FF157A8E"), 1.8f); }
                px = cx; py = cy;
                k = k + 1;
            }
            float curX = x + Math.Clampf(Ch2ApertureMm / 40.0f, 0.0f, 1.0f) * gw;
            float curSharp = 1.0f / (1.0f + (Ch2ApertureMm / 8.0f) * (Ch2ApertureMm / 8.0f));
            float curY = y + gh - curSharp * (gh - 8.0f) - 4.0f;
            dc.DrawLine(curX, y, curX, y + gh, ParseUtil.ParseColor("#5538D9F5"), 1.0f);
            dc.FillEllipse(curX, curY, 5.5f, 5.5f, ParseUtil.ParseColor("#FF157A8E"));
            string stTxt = Ch2ShadowCompare ? "影子对照模式" : (Ch2ApertureMm <= 8.0f ? "清晰倒像(与孔形无关)" : "大孔光斑(呈现孔形)");
            dc.DrawText("d=" + LabPresetsCatalog.Fmt1(Ch2ApertureMm) + "mm · " + stTxt, x + 6.0f, y + 4.0f, gw - 12.0f, 15.0f, "Droid Sans Fallback", 9.5f, ParseUtil.ParseColor("#FF0F8B6C"));
            dc.DrawText("孔径 d (1–40 mm)", x + gw * 0.5f - 44.0f, y + gh + 4.0f, 88.0f, 15.0f, "Droid Sans Fallback", 10.0f, ParseUtil.ParseColor("#FF5C6670"));
            return;
        }

        dc.DrawText("反射规律拟合 (r - i 图像)", 12.0f, 8.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 12.5f, ParseUtil.ParseColor("#FF1F252B"));
        DrawGridBox(dc, x, y, gw, gh, 6, 6);

        // r = i fitted diagonal (0..90 deg)
        DrawGlowLine(dc, x, y + gh, x + gw, y, ParseUtil.ParseColor("#4438D9F5"), ParseUtil.ParseColor("#FF157A8E"), 1.8f);

        // Reference sample dots (10, 20, 30, 50, 60 deg)
        int s = 1;
        while (s <= 6)
        {
            float ang = (float)s * 12.0f;
            float px = x + (ang / 90.0f) * gw;
            float py = y + gh - (ang / 90.0f) * gh;
            dc.FillEllipse(px, py, 3.0f, 3.0f, ParseUtil.ParseColor("#FF0F8B6C"));
            s = s + 1;
        }

        // Active glowing measurement point (i, r)
        float clampedI = Math.Clampf(IncidentDeg, 0.0f, 89.0f);
        float ax = x + (clampedI / 90.0f) * gw;
        float ay = y + gh - (clampedI / 90.0f) * gh;
        dc.DrawLine(ax, y, ax, y + gh, ParseUtil.ParseColor("#4438D9F5"), 1.0f);
        dc.DrawLine(x, ay, x + gw, ay, ParseUtil.ParseColor("#4438D9F5"), 1.0f);
        dc.FillEllipse(ax, ay, 8.5f, 8.5f, ParseUtil.ParseColor("#4438D9F5"));
        dc.FillEllipse(ax, ay, 4.5f, 4.5f, ParseUtil.ParseColor("#FF157A8E"));
        dc.DrawText("i=r=" + LabPresetsCatalog.Fmt1(clampedI) + "°", x + 8.0f, y + 6.0f, 110.0f, 16.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF157A8E"));
        dc.DrawText("入射角 i (°)", x + gw * 0.5f - 36.0f, y + gh + 4.0f, 80.0f, 15.0f, "Droid Sans Fallback", 10.0f, ParseUtil.ParseColor("#FF5C6670"));
        dc.DrawText("r", 12.0f, y + 4.0f, 18.0f, 15.0f, "Consolas", 10.5f, ParseUtil.ParseColor("#FF5C6670"));
    }

    private void RenderCh3(DrawingContext dc, float w, float h)
    {
        dc.DrawText("成像规律拟合 (v - u 图像)", 12.0f, 8.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 12.5f, ParseUtil.ParseColor("#FF1F252B"));
        float x = 34.0f;
        float y = 32.0f;
        float gw = w - 48.0f;
        float gh = h - 56.0f;
        DrawGridBox(dc, x, y, gw, gh, 6, 5);

        float maxU = 40.0f;
        float maxV = 50.0f;
        float prevX = 0.0f;
        float prevY = 0.0f;
        bool hasPrev = false;
        int k = 0;
        while (k <= 48)
        {
            float u = FocalCm + 1.2f + (maxU - FocalCm - 1.2f) * (float)k / 48.0f;
            float v = (u * FocalCm) / (u - FocalCm);
            if (v > 0.0f && v <= maxV)
            {
                float px = x + (u / maxU) * gw;
                float py = y + gh - (v / maxV) * gh;
                if (hasPrev)
                {
                    DrawGlowLine(dc, prevX, prevY, px, py, ParseUtil.ParseColor("#4438D9F5"), ParseUtil.ParseColor("#FF157A8E"), 1.8f);
                }
                prevX = px; prevY = py; hasPrev = true;
            }
            k = k + 1;
        }
        // Focal asymptote u = f
        float fx = x + (FocalCm / maxU) * gw;
        dc.DrawLine(fx, y, fx, y + gh, ParseUtil.ParseColor("#55FFB65E"), 1.2f);
        dc.DrawText("f=" + LabPresetsCatalog.Fmt1(FocalCm), fx + 3.0f, y + 4.0f, 54.0f, 14.0f, "Consolas", 10.0f, ParseUtil.ParseColor("#FF9A5A12"));

        if (ObjectCm > FocalCm + 0.2f && ImageCm > 0.0f && ImageCm <= maxV)
        {
            float ax = x + Math.Clampf(ObjectCm / maxU, 0.0f, 1.0f) * gw;
            float ay = y + gh - Math.Clampf(ImageCm / maxV, 0.0f, 1.0f) * gh;
            dc.DrawLine(ax, y, ax, y + gh, ParseUtil.ParseColor("#4438D9F5"), 1.0f);
            dc.DrawLine(x, ay, x + gw, ay, ParseUtil.ParseColor("#4438D9F5"), 1.0f);
            dc.FillEllipse(ax, ay, 8.0f, 8.0f, ParseUtil.ParseColor("#4438D9F5"));
            dc.FillEllipse(ax, ay, 4.0f, 4.0f, ParseUtil.ParseColor("#FF157A8E"));
        }
        dc.DrawText("物距 u (cm)", x + gw * 0.5f - 32.0f, y + gh + 4.0f, 76.0f, 15.0f, "Droid Sans Fallback", 10.0f, ParseUtil.ParseColor("#FF5C6670"));
        dc.DrawText("v", 12.0f, y + 4.0f, 18.0f, 15.0f, "Consolas", 10.5f, ParseUtil.ParseColor("#FF5C6670"));
    }

    private float EvalCh4EffTime(float t)
    {
        float rawT = (!Ch4HeaterOn && Ch4HeaterOffSec >= 0.0f && t > Ch4HeaterOffSec) ? Ch4HeaterOffSec : t;
        float powerScale = Math.Clampf(Ch4HeaterWatt / 150.0f, 0.25f, 2.0f);
        return rawT * powerScale;
    }

    private float EvalCrystalCurve(float t, float mp)
    {
        float effT = EvalCh4EffTime(t);
        if (effT <= 40.0f) { return (mp - 10.0f) + effT * 0.25f; }
        if (effT <= 80.0f) { return mp; }
        return mp + (effT - 80.0f) * 0.25f;
    }

    private void RenderCh4(DrawingContext dc, float w, float h)
    {
        float x = 34.0f;
        float y = 32.0f;
        float gw = w - 48.0f;
        float gh = h - 56.0f;

        if (Ch4SubMode == 1)
        {
            dc.DrawText("套杯沸腾：气压-沸点曲线 (T沸 - P)", 12.0f, 8.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 12.2f, ParseUtil.ParseColor("#FF1F252B"));
            DrawGridBox(dc, x, y, gw, gh, 5, 4);
            float x100 = x + ((101.3f - 50.0f) / 100.0f) * gw;
            dc.FillRoundedRect(x + 2.0f, y + 2.0f, x100 - x - 2.0f, gh - 4.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#20F59E38"));
            float px = x; float py = y;
            int k = 0;
            while (k <= 40)
            {
                float pk = 50.0f + (float)k * 2.5f;
                float bp = LabPresetsCatalog.ComputeBoilingPointC(pk);
                float cx = x + ((pk - 50.0f) / 100.0f) * gw;
                float cy = y + gh - Math.Clampf((bp - 75.0f) / 40.0f, 0.0f, 1.0f) * gh;
                if (k > 0) { DrawGlowLine(dc, px, py, cx, cy, ParseUtil.ParseColor("#4438D9F5"), ParseUtil.ParseColor("#FF157A8E"), 1.8f); }
                px = cx; py = cy;
                k = k + 1;
            }
            float curBp = LabPresetsCatalog.ComputeBoilingPointC(Ch4PressureKpa);
            float ax = x + Math.Clampf((Ch4PressureKpa - 50.0f) / 100.0f, 0.0f, 1.0f) * gw;
            float ay = y + gh - Math.Clampf((curBp - 75.0f) / 40.0f, 0.0f, 1.0f) * gh;
            dc.DrawLine(ax, y, ax, y + gh, ParseUtil.ParseColor("#6638D9F5"), 1.2f);
            dc.FillEllipse(ax, ay, 5.5f, 5.5f, ParseUtil.ParseColor("#FF157A8E"));
            dc.DrawText("P=" + LabPresetsCatalog.Fmt1(Ch4PressureKpa) + "kPa · T沸=" + LabPresetsCatalog.Fmt1(curBp) + "°C", x + 6.0f, y + 4.0f, gw - 12.0f, 15.0f, "Droid Sans Fallback", 9.8f, curBp < 99.9f ? ParseUtil.ParseColor("#FFD97706") : ParseUtil.ParseColor("#FF157A8E"));
            dc.DrawText("气压 P (50–150 kPa)", x + gw * 0.5f - 48.0f, y + gh + 4.0f, 96.0f, 15.0f, "Droid Sans Fallback", 10.0f, ParseUtil.ParseColor("#FF5C6670"));
            return;
        }
        if (Ch4SubMode == 2)
        {
            dc.DrawText("白气微观鉴别：A区 vs B区对比", 12.0f, 8.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 12.2f, ParseUtil.ParseColor("#FF1F252B"));
            float cardH = (h - 50.0f) * 0.46f;
            uint aBorder = Ch4MagZone == 0 ? ParseUtil.ParseColor("#FF157A8E") : ParseUtil.ParseColor("#FFD8D1C4");
            uint bBorder = Ch4MagZone == 1 ? ParseUtil.ParseColor("#FFD97706") : ParseUtil.ParseColor("#FFD8D1C4");
            dc.FillRoundedRect(14.0f, 32.0f, w - 28.0f, cardH, 7.0f, 7.0f, Ch4MagZone == 0 ? ParseUtil.ParseColor("#2038D9F5") : ParseUtil.ParseColor("#FFFCFBF7"));
            dc.StrokeRoundedRect(14.0f, 32.0f, w - 28.0f, cardH, 7.0f, 7.0f, aBorder, Ch4MagZone == 0 ? 1.8f : 1.0f);
            dc.DrawText("A区（紧贴壶嘴透明空白）", 22.0f, 38.0f, w - 44.0f, 16.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF157A8E"));
            dc.DrawText("高温气态水蒸气：单分子无色透明，肉眼看不见。", 22.0f, 58.0f, w - 44.0f, 32.0f, "Droid Sans Fallback", 10.2f, ParseUtil.ParseColor("#FF1F252B"));

            float y2 = 38.0f + cardH;
            dc.FillRoundedRect(14.0f, y2, w - 28.0f, cardH, 7.0f, 7.0f, Ch4MagZone == 1 ? ParseUtil.ParseColor("#20F59E38") : ParseUtil.ParseColor("#FFFCFBF7"));
            dc.StrokeRoundedRect(14.0f, y2, w - 28.0f, cardH, 7.0f, 7.0f, bBorder, Ch4MagZone == 1 ? 1.8f : 1.0f);
            dc.DrawText("B区（可见“白气”雾团）", 22.0f, y2 + 6.0f, w - 44.0f, 16.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FFD97706"));
            dc.DrawText("水蒸气遇冷液化放热形成大量液态小水滴，不是气体！", 22.0f, y2 + 26.0f, w - 44.0f, 32.0f, "Droid Sans Fallback", 10.2f, ParseUtil.ParseColor("#FF1F252B"));
            return;
        }

        dc.DrawText("温度-时间曲线 (T - t 图像 · 可拖动)", 12.0f, 8.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 12.5f, ParseUtil.ParseColor("#FF1F252B"));
        DrawGridBox(dc, x, y, gw, gh, 6, 5);

        float minT = -15.0f;
        float maxT = 85.0f;
        float mp = Substance == 0 ? 0.0f : 48.0f;

        // Draw paraffin (amorphous) curve in amber (respects heater stall & power!)
        int i = 0;
        float px = x; float py = y;
        while (i <= 40)
        {
            float t = (float)i * 3.0f;
            float temp = 30.0f + EvalCh4EffTime(t) * 0.42f;
            float cx = x + (t / 120.0f) * gw;
            float cy = y + gh - Math.Clampf((temp - minT) / (maxT - minT), 0.0f, 1.0f) * gh;
            if (i > 0 && (i % 2 == 1 || Substance == 2))
            {
                dc.DrawLine(px, py, cx, cy, Substance == 2 ? ParseUtil.ParseColor("#FFD97706") : ParseUtil.ParseColor("#77F59E38"), Substance == 2 ? 2.0f : 1.3f);
            }
            px = cx; py = cy;
            i = i + 1;
        }

        // Draw crystal curve (cyan with flat melting plateau & heater-off stall!)
        i = 0;
        while (i <= 40)
        {
            float t = (float)i * 3.0f;
            float temp = EvalCrystalCurve(t, mp);
            float cx = x + (t / 120.0f) * gw;
            float cy = y + gh - Math.Clampf((temp - minT) / (maxT - minT), 0.0f, 1.0f) * gh;
            if (i > 0)
            {
                DrawGlowLine(dc, px, py, cx, cy, ParseUtil.ParseColor("#3838D9F5"), Substance != 2 ? ParseUtil.ParseColor("#FF157A8E") : ParseUtil.ParseColor("#6638D9F5"), Substance != 2 ? 2.0f : 1.2f);
            }
            px = cx; py = cy;
            i = i + 1;
        }

        // Current time cursor
        float ax = x + Math.Clampf(TimeSec / 120.0f, 0.0f, 1.0f) * gw;
        float ay = y + gh - Math.Clampf((TempC - minT) / (maxT - minT), 0.0f, 1.0f) * gh;
        dc.DrawLine(ax, y, ax, y + gh, ParseUtil.ParseColor("#6638D9F5"), 1.2f);
        dc.FillEllipse(ax, ay, 8.0f, 8.0f, ParseUtil.ParseColor("#4438D9F5"));
        dc.FillEllipse(ax, ay, 4.0f, 4.0f, ParseUtil.ParseColor("#FF157A8E"));
        string ch4Tag = !Ch4HeaterOn ? "酒精灯熄火 · 温度/熔化停滞" : (Substance == 2 ? "石蜡(非晶体)" : ("熔化平台 " + LabPresetsCatalog.Fmt1(mp) + "°C"));
        dc.DrawText(ch4Tag, x + 8.0f, y + 5.0f, gw - 16.0f, 15.0f, "Droid Sans Fallback", 10.0f, !Ch4HeaterOn ? ParseUtil.ParseColor("#FFD97706") : ParseUtil.ParseColor("#FF157A8E"));
        dc.DrawText("时间 t (s)", x + gw * 0.5f - 48.0f, y + gh + 4.0f, 96.0f, 15.0f, "Droid Sans Fallback", 10.0f, ParseUtil.ParseColor("#FF5C6670"), HorizontalAlignment.Center, VerticalAlignment.Top);
    }

    private float EvalMotionS(float t)
    {
        if (MotionMode == 0) { return 5.0f; }
        if (MotionMode == 1) { return Math.Clampf(2.0f * t, 0.0f, 25.0f); }
        if (MotionMode == 2)
        {
            float s = 0.5f * MotionAccel * t * t;
            return s >= 25.0f ? 25.0f : s;
        }
        if (MotionMode == 4)
        {
            if (t <= 2.0f) { return 2.5f * t; }
            if (t <= 5.0f) { return 5.0f; }
            return Math.Clampf(5.0f + 4.0f * (t - 5.0f), 0.0f, 25.0f);
        }
        if (_customS != null && _customS.Length >= 101)
        {
            int idx = (int)(Math.Clampf(t, 0.0f, MotionTMax) * 10.0f + 0.5f);
            if (idx < 0) { idx = 0; }
            if (idx > 100) { idx = 100; }
            return _customS[idx];
        }
        return MotionS;
    }

    private float EvalMotionV(float t)
    {
        if (MotionMode == 0) { return 0.0f; }
        if (MotionMode == 1) { return (2.0f * t >= 25.0f) ? 0.0f : 2.0f; }
        if (MotionMode == 2)
        {
            return (0.5f * MotionAccel * t * t >= 25.0f) ? 0.0f : (MotionAccel * t);
        }
        if (MotionMode == 4)
        {
            if (t <= 2.0f) { return 2.5f; }
            if (t <= 5.0f) { return 0.0f; }
            return (5.0f + 4.0f * (t - 5.0f) >= 25.0f) ? 0.0f : 4.0f;
        }
        if (_customV != null && _customV.Length >= 101)
        {
            int idx = (int)(Math.Clampf(t, 0.0f, MotionTMax) * 10.0f + 0.5f);
            if (idx < 0) { idx = 0; }
            if (idx > 100) { idx = 100; }
            return _customV[idx];
        }
        return MotionV;
    }

    private void RenderCh5(DrawingContext dc, float w, float h)
    {
        string modeCn = MotionMode == 0 ? "静止 5m" : (MotionMode == 1 ? "匀速 2m/s" : (MotionMode == 2 ? "斜面加速" : (MotionMode == 3 ? "自由拖拽" : "分段走停")));
        dc.DrawText("双图 · " + modeCn, 12.0f, 8.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 12.5f, ParseUtil.ParseColor("#FF1F252B"));
        float x = 32.0f;
        float gw = w - 44.0f;
        float topY = 30.0f;
        float subH = (h - 52.0f) * 0.46f;
        float botY = topY + subH + 14.0f;

        DrawGridBox(dc, x, topY, gw, subH, 5, 3);
        DrawGridBox(dc, x, botY, gw, subH, 5, 3);

        float tMax = MotionTMax > 0.1f ? MotionTMax : 10.0f;
        float vMax = MotionMode == 2 ? Math.Clampf(Math.Sqrtf(2.0f * MotionAccel * 25.0f) * 1.15f, 6.0f, 12.0f) : 6.0f;
        float prevX = x; float prevSY = topY + subH; float prevVY = botY + subH;
        int i = 0;
        while (i <= 40)
        {
            float t = tMax * (float)i / 40.0f;
            float cx = x + (t / tMax) * gw;
            float sy = topY + subH - Math.Clampf(EvalMotionS(t) / 25.0f, 0.0f, 1.0f) * subH;
            float vy = botY + subH - Math.Clampf(EvalMotionV(t) / vMax, 0.0f, 1.0f) * subH;
            if (i > 0)
            {
                DrawGlowLine(dc, prevX, prevSY, cx, sy, ParseUtil.ParseColor("#4438D9F5"), ParseUtil.ParseColor("#FF157A8E"), 1.8f);
                DrawGlowLine(dc, prevX, prevVY, cx, vy, ParseUtil.ParseColor("#44F59E38"), ParseUtil.ParseColor("#FFD97706"), 1.8f);
            }
            prevX = cx; prevSY = sy; prevVY = vy;
            i = i + 1;
        }

        float curX = x + Math.Clampf(MotionT / tMax, 0.0f, 1.0f) * gw;
        float curSY = topY + subH - Math.Clampf(MotionS / 25.0f, 0.0f, 1.0f) * subH;
        float curVY = botY + subH - Math.Clampf(MotionV / vMax, 0.0f, 1.0f) * subH;
        dc.DrawLine(curX, topY, curX, topY + subH, ParseUtil.ParseColor("#7738D9F5"), 1.2f);
        dc.DrawLine(curX, botY, curX, botY + subH, ParseUtil.ParseColor("#77F59E38"), 1.2f);
        dc.FillEllipse(curX, curSY, 6.0f, 6.0f, ParseUtil.ParseColor("#4438D9F5"));
        dc.FillEllipse(curX, curSY, 3.2f, 3.2f, ParseUtil.ParseColor("#FF157A8E"));
        dc.FillEllipse(curX, curVY, 6.0f, 6.0f, ParseUtil.ParseColor("#44F59E38"));
        dc.FillEllipse(curX, curVY, 3.2f, 3.2f, ParseUtil.ParseColor("#FF9A5A12"));
        dc.DrawText("位移 s-t", x + 6.0f, topY + 3.0f, 70.0f, 14.0f, "Droid Sans Fallback", 9.5f, ParseUtil.ParseColor("#FF157A8E"));
        dc.DrawText("速度 v-t", x + 6.0f, botY + 3.0f, 70.0f, 14.0f, "Droid Sans Fallback", 9.5f, ParseUtil.ParseColor("#FFD97706"));

        if (HighlightAlpha > 0.05f)
        {
            if (ActiveHighlightId == "st_y_axis")
            {
                dc.FillRoundedRect(x - 12.0f, topY, 14.0f, subH, 4.0f, 4.0f, ParseUtil.ParseColor("#3338D9F5"));
                dc.StrokeRoundedRect(x - 12.0f, topY, 14.0f, subH, 4.0f, 4.0f, ParseUtil.ParseColor("#FF157A8E"), 2.2f);
            }
            else if (ActiveHighlightId == "vt_y_axis")
            {
                dc.FillRoundedRect(x - 12.0f, botY, 14.0f, subH, 4.0f, 4.0f, ParseUtil.ParseColor("#33F59E38"));
                dc.StrokeRoundedRect(x - 12.0f, botY, 14.0f, subH, 4.0f, 4.0f, ParseUtil.ParseColor("#FFD97706"), 2.2f);
            }
            else if (ActiveHighlightId == "stop_segment_highlight")
            {
                float sx0 = x + (2.0f / tMax) * gw;
                float sw = (3.0f / tMax) * gw;
                dc.FillRoundedRect(sx0, topY + 2.0f, sw, subH - 4.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#2AF59E38"));
                dc.FillRoundedRect(sx0, botY + 2.0f, sw, subH - 4.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#2AF59E38"));
            }
        }
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 180.0f ? this.ActualWidth : 330.0f;
        float h = this.ActualHeight > 140.0f ? this.ActualHeight : 230.0f;

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFFEFDFB"));
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);

        if (Chapter == 1) { RenderCh1(dc, w, h); }
        else if (Chapter == 2) { RenderCh2(dc, w, h); }
        else if (Chapter == 3) { RenderCh3(dc, w, h); }
        else if (Chapter == 4) { RenderCh4(dc, w, h); }
        else { RenderCh5(dc, w, h); }
    }
}
