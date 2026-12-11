module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;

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
    public uint SeriesColorRgba { get; set; } = 0x1D4ED8FFu;

    private float[] _xs;
    private float[] _ys;
    private int _sampleCount = 0;
    private float _plotW = 420.0f;
    private float _plotH = 220.0f;

    public InteractiveChartElement() : base()
    {
        _xs = new float[256];
        _ys = new float[256];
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

    public void SetViewportSize(float w, float h)
    {
        _plotW = w > 120.0f ? w : 120.0f;
        _plotH = h > 80.0f ? h : 80.0f;
        InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float padL = 44.0f;
        float padR = 16.0f;
        float padT = 28.0f;
        float padB = 30.0f;
        float innerW = _plotW - padL - padR;
        float innerH = _plotH - padT - padB;
        if (innerW <= 4.0f || innerH <= 4.0f) { return; }

        // Card surface & subtle border
        dc.FillRoundedRect(0.0f, 0.0f, _plotW, _plotH, 8.0f, 8.0f, PhysicsThemeTokens.CardSurface());
        dc.StrokeRoundedRect(0.0f, 0.0f, _plotW, _plotH, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);

        // Title & axis labels
        dc.DrawText(Title, padL, 6.0f, innerW, 20.0f, "Noto Sans CJK SC", 13.0f, PhysicsThemeTokens.AxisInk());
        dc.DrawText(XAxisLabel, padL + innerW - 44.0f, padT + innerH + 6.0f, 44.0f, 18.0f, "Noto Sans CJK SC", 11.0f, PhysicsThemeTokens.AxisInk());
        dc.DrawText(YAxisLabel, 6.0f, padT, 36.0f, 18.0f, "Noto Sans CJK SC", 11.0f, PhysicsThemeTokens.AxisInk());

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

        // Active scrub cursor line
        float cx = padL + ((CursorX - MinX) / spanX) * innerW;
        if (cx >= padL && cx <= padL + innerW)
        {
            dc.DrawLine(cx, padT, cx, padT + innerH, PhysicsThemeTokens.AmberAccent(), 1.5f);
        }
    }
}
