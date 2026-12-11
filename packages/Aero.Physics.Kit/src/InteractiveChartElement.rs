module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Reusable retained 2D scientific chart (s-t, v-t, T-t) with bidirectional time-scrubbing.
// Built on AeroGUI2 CustomDrawElement (VisualKind.CanvasDraw) with zero per-frame allocations.
public class InteractiveChartElement : CustomDrawElement
{
    public string Title { get; set; } = "s-t 图像";
    public string XAxisLabel { get; set; } = "t / s";
    public string YAxisLabel { get; set; } = "s / m";
    public float MinX { get; set; } = 0.0f;
    public float MaxX { get; set; } = 10.0f;
    public float MinY { get; set; } = 0.0f;
    public float MaxY { get; set; } = 20.0f;
    public float CursorX { get; set; } = 0.0f;
    public float CursorY { get; set; } = 0.0f;
    public uint SeriesColorRgba { get; set; } = 0u;
    public Action<float> OnCursorScrubbed;

    private float[] _xs;
    private float[] _ys;
    private int _sampleCount = 0;
    private bool _isDragging = false;
    private float _plotW = 420.0f;
    private float _plotH = 200.0f;

    public InteractiveChartElement() : base()
    {
        this.Focusable = true;
        this.SeriesColorRgba = PhysicsThemeTokens.CobaltPrimary();
        _xs = new float[0];
        _ys = new float[0];
        int i = 0;
        while (i < 256)
        {
            _xs.Push(0.0f);
            _ys.Push(0.0f);
            i = i + 1;
        }
    }

    public override string GetTypeName()
    {
        return "InteractiveChartElement";
    }

    public void SetSamples(float[] xs, float[] ys, int count)
    {
        if (count < 0) { count = 0; }
        if (count > 256) { count = 256; }
        _sampleCount = count;
        int i = 0;
        while (i < count)
        {
            _xs[i] = xs[i];
            _ys[i] = ys[i];
            i = i + 1;
        }
        InvalidateDraw();
    }

    public void SetCursor(float x, float y)
    {
        CursorX = Math.Clampf(x, MinX, MaxX);
        CursorY = y;
        InvalidateDraw();
    }

    private void ScrubAtLocalX(float localX)
    {
        float w = this.ActualWidth > 120.0f ? this.ActualWidth : _plotW;
        float padL = 46.0f;
        float padR = 18.0f;
        float innerW = w - padL - padR;
        if (innerW <= 4.0f) { return; }

        float norm = Math.Clampf((localX - padL) / innerW, 0.0f, 1.0f);
        float targetX = MinX + norm * (MaxX - MinX);
        CursorX = targetX;
        InvalidateDraw();
        var cb = this.OnCursorScrubbed;
        if (cb != null)
        {
            cb(targetX);
        }
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        _isDragging = true;
        this.Focus();
        ScrubAtLocalX(e.X - this.LayoutX);
        e.Handled = true;
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        if (!_isDragging) { return; }
        ScrubAtLocalX(e.X - this.LayoutX);
        e.Handled = true;
    }

    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        _isDragging = false;
        e.Handled = true;
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 120.0f ? this.ActualWidth : _plotW;
        float h = this.ActualHeight > 80.0f ? this.ActualHeight : _plotH;
        float padL = 46.0f;
        float padR = 18.0f;
        float padT = 28.0f;
        float padB = 30.0f;
        float innerW = w - padL - padR;
        float innerH = h - padT - padB;
        if (innerW <= 4.0f || innerH <= 4.0f) { return; }

        // Card surface & border
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.CardSurface());
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);

        // Title & axis labels
        dc.DrawText(Title, padL, 6.0f, innerW, 20.0f, "Droid Sans Fallback", 13.0f, PhysicsThemeTokens.AxisInk());
        dc.DrawText(XAxisLabel, padL + innerW - 44.0f, padT + innerH + 6.0f, 44.0f, 18.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());
        dc.DrawText(YAxisLabel, 6.0f, padT, 38.0f, 18.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());

        // Gridlines (4x4)
        int g = 1;
        while (g <= 4)
        {
            float gx = padL + innerW * (g * 0.25f);
            float gy = padT + innerH * (g * 0.25f);
            dc.DrawLine(gx, padT, gx, padT + innerH, PhysicsThemeTokens.GridLine(), 1.0f);
            dc.DrawLine(padL, gy, padL + innerW, gy, PhysicsThemeTokens.GridLine(), 1.0f);
            g = g + 1;
        }

        // Axes
        dc.DrawLine(padL, padT, padL, padT + innerH, PhysicsThemeTokens.AxisInk(), 1.5f);
        dc.DrawLine(padL, padT + innerH, padL + innerW, padT + innerH, PhysicsThemeTokens.AxisInk(), 1.5f);

        // Plot polyline segments
        float spanX = (MaxX - MinX) > 0.0001f ? (MaxX - MinX) : 1.0f;
        float spanY = (MaxY - MinY) > 0.0001f ? (MaxY - MinY) : 1.0f;
        int i = 1;
        while (i < _sampleCount)
        {
            float x0 = padL + ((_xs[i - 1] - MinX) / spanX) * innerW;
            float y0 = padT + innerH - ((_ys[i - 1] - MinY) / spanY) * innerH;
            float x1 = padL + ((_xs[i] - MinX) / spanX) * innerW;
            float y1 = padT + innerH - ((_ys[i] - MinY) / spanY) * innerH;
            dc.DrawLine(x0, y0, x1, y1, SeriesColorRgba, 2.5f);
            i = i + 1;
        }

        // Active scrub cursor line & point marker
        float cx = padL + ((CursorX - MinX) / spanX) * innerW;
        float cy = padT + innerH - ((CursorY - MinY) / spanY) * innerH;
        if (cx >= padL && cx <= padL + innerW)
        {
            dc.DrawLine(cx, padT, cx, padT + innerH, PhysicsThemeTokens.TealSecondary(), 1.5f);
            float clampedCy = Math.Clampf(cy, padT, padT + innerH);
            dc.FillEllipse(cx, clampedCy, 5.0f, 5.0f, SeriesColorRgba);
            dc.StrokeEllipse(cx, clampedCy, 5.0f, 5.0f, PhysicsThemeTokens.CardSurface(), 1.5f);
        }
    }
}
