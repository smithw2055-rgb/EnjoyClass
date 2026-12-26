module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import Aero.UI.Motion;
import RealScript.Math;

// ============================================================================
// Chapter 5 Canvas: Linear Motion Track with Free-Drag & AI Highlight Support
// ============================================================================
public class StudioMotionTrackCanvas : CustomDrawElement
{
    private BenchMaterials _materials = new BenchMaterials();
    public MotionView Device;
    public float PositionM { get; set; } = 5.0f;
    public float VelocityMs { get; set; } = 0.0f;
    public float MaxTrackM { get; set; } = 25.0f;
    public float CurrentTimeSec { get; set; } = 0.0f;
    public bool FreeDragEnabled { get; set; } = false;
    public bool HighlightCart { get; set; } = false;
    public float PulseAlpha { get; set; } = 0.0f;
    public Action<float> OnCartDraggedM;

    private float[] _strobePositions;
    private int _strobeCount = 0;
    private bool _isDraggingCart = false;

    public StudioMotionTrackCanvas() : base()
    {
        this.Focusable = true;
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
        return "StudioMotionTrackCanvas";
    }

    public void SetState(float tSec, float posM, float velMs, float[] strobes, int strobeCount, bool freeDrag)
    {
        CurrentTimeSec = tSec;
        PositionM = posM;
        VelocityMs = velMs;
        FreeDragEnabled = freeDrag;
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

    public void SetHighlight(bool active, float pulseAlpha)
    {
        HighlightCart = active;
        PulseAlpha = pulseAlpha;
        InvalidateDraw();
    }

    private void DragCartAtLocalX(float localX)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 860.0f;
        float padX = 44.0f;
        float railW = w - padX * 2.0f;
        if (railW <= 20.0f) { return; }
        float norm = Math.Clampf((localX - padX) / railW, 0.0f, 1.0f);
        float newPosM = norm * MaxTrackM;
        PositionM = newPosM;
        InvalidateDraw();
        var cb = this.OnCartDraggedM;
        if (cb != null) { cb(newPosM); }
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        if (!FreeDragEnabled) { return; }
        _isDraggingCart = true;
        this.Focus();
        DragCartAtLocalX(e.X - this.LayoutX);
        e.Handled = true;
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        if (!_isDraggingCart || !FreeDragEnabled) { return; }
        DragCartAtLocalX(e.X - this.LayoutX);
        e.Handled = true;
    }

    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        _isDraggingCart = false;
        e.Handled = true;
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 860.0f;
        float h = this.ActualHeight > 100.0f ? this.ActualHeight : 176.0f;
        float padX = 44.0f;
        float railY = h - 46.0f;
        float railW = w - padX * 2.0f;
        if (railW <= 20.0f) { return; }

        BenchSurface.Draw(dc, w, h);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);

        string header = FreeDragEnabled
            ? "直线运动实验轨道（自由拖拽模式已开启：直接拖动蓝色小车逆向绘制 s-t 与 v-t 折线）"
            : "直线运动实验轨道（拖动下方任意图表可双向回放时刻 | 切到「自由拖拽建图」可直接拖小车）";
        dc.DrawText(header, 16.0f, 9.0f, w - 32.0f, 18.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        _materials.Wood(dc, 18.0f, railY + 5.0f, w - 36.0f, 18.0f);
        _materials.Metal(dc, 9.0f, railY - 4.0f, w - 18.0f, 12.0f, 3.0f);
        dc.DrawLine(12.0f, railY - 3.0f, w - 12.0f, railY - 3.0f, ParseUtil.ParseColor("#D1E2F1F7"), 1.2f);
        float cardX = w - 245.0f;
        dc.FillRoundedRect(cardX, 27.0f, 227.0f, 28.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#CC0B1827"));
        dc.DrawText("t " + BenchAxis.Format(CurrentTimeSec) + " s   s " + BenchAxis.Format(PositionM) + " m   v " + BenchAxis.Format(VelocityMs) + " m/s",
            cardX + 6.0f, 33.0f, 218.0f, 17.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());
        int tick = 0;
        int minor = 0;
        while (minor <= 25)
        {
            float px = padX + railW * (float)minor / 25.0f;
            dc.DrawLine(px, railY, px, railY + 8.0f, ParseUtil.ParseColor("#FF102135"), 1.0f);
            minor = minor + 1;
        }
        while (tick <= 5)
        {
            float frac = tick * 0.2f;
            float tx = padX + railW * frac;
            dc.DrawLine(tx, railY, tx, railY + 12.0f, ParseUtil.ParseColor("#FF132334"), 1.5f);
            string label = ("" + (tick * 5)) + " m";
            dc.DrawText(label, tx - 16.0f, railY + 16.0f, 36.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());
            tick = tick + 1;
        }

        int si = 0;
        while (si < _strobeCount)
        {
            float sn = Math.Clampf(_strobePositions[si] / MaxTrackM, 0.0f, 1.0f);
            float sx = padX + sn * railW;
            dc.StrokeRoundedRect(sx - 18.0f, railY - 28.0f, 36.0f, 20.0f, 4.0f, 4.0f, PhysicsThemeTokens.TealSecondary(), 1.2f);
            si = si + 1;
        }

        float normPos = Math.Clampf(PositionM / MaxTrackM, 0.0f, 1.0f);
        float cartX = padX + normPos * railW;

        if (HighlightCart)
        {
            float padHalo = 6.0f + PulseAlpha * 4.0f;
            dc.FillRoundedRect(cartX - 22.0f - padHalo, railY - 34.0f - padHalo, 44.0f + padHalo * 2.0f, 26.0f + padHalo * 2.0f, 8.0f, 8.0f, PhysicsThemeTokens.PulseOrangeFill());
            dc.StrokeRoundedRect(cartX - 22.0f - padHalo, railY - 34.0f - padHalo, 44.0f + padHalo * 2.0f, 26.0f + padHalo * 2.0f, 8.0f, 8.0f, PhysicsThemeTokens.PulseOrangeStroke(), 2.0f);
        }

        if (Device == null || !Device.IsSourceLoaded)
        {
            dc.FillRoundedRect(cartX - 22.0f, railY - 32.0f, 44.0f, 22.0f, 5.0f, 5.0f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(cartX - 12.0f, railY - 7.0f, 5.5f, 5.5f, PhysicsThemeTokens.TelemetrySurface());
            dc.FillEllipse(cartX + 12.0f, railY - 7.0f, 5.5f, 5.5f, PhysicsThemeTokens.TelemetrySurface());
        }

        if (VelocityMs > 0.05f)
        {
            float arrowLen = Math.Clampf(VelocityMs * 22.0f, 14.0f, 130.0f);
            float ay = railY - 49.0f;
            dc.DrawLine(cartX, ay, cartX + arrowLen, ay, PhysicsThemeTokens.AmberAccent(), 3.0f);
            dc.DrawLine(cartX + arrowLen, ay, cartX + arrowLen - 8.0f, ay - 5.0f, PhysicsThemeTokens.AmberAccent(), 2.5f);
            dc.DrawLine(cartX + arrowLen, ay, cartX + arrowLen - 8.0f, ay + 5.0f, PhysicsThemeTokens.AmberAccent(), 2.5f);
        }
    }
}
