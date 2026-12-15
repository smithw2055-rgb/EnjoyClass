module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Reusable retained 2D scientific chart (s-t, v-t, T-t) with bidirectional time-scrubbing
// and AI UiHighlightDirective visual cues (Y-axis pulse, interval band, cursor halo).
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

    // AI highlight directive bindings
    public bool HighlightYAxis { get; set; } = false;
    public bool HighlightCursor { get; set; } = false;
    public bool ShowHighlightBand { get; set; } = false;
    public float BandMinX { get; set; } = 0.0f;
    public float BandMaxX { get; set; } = 0.0f;
    public string BandLabel { get; set; } = "";
    public float PulseAlpha { get; set; } = 1.0f;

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

    public void SetSampleAt(int idx, float x, float y)
    {
        if (idx < 0 || idx >= 256) { return; }
        _xs[idx] = x;
        _ys[idx] = y;
        if (idx + 1 > _sampleCount)
        {
            _sampleCount = idx + 1;
        }
        InvalidateDraw();
    }

    public float SampleYAtX(float targetX)
    {
        if (_sampleCount <= 0) { return 0.0f; }
        if (_sampleCount == 1 || targetX <= _xs[0]) { return _ys[0]; }
        if (targetX >= _xs[_sampleCount - 1]) { return _ys[_sampleCount - 1]; }

        int i = 1;
        while (i < _sampleCount)
        {
            float x0 = _xs[i - 1];
            float x1 = _xs[i];
            if (targetX >= x0 && targetX <= x1)
            {
                float span = x1 - x0;
                if (span <= 0.00001f) { return _ys[i]; }
                float alpha = (targetX - x0) / span;
                return _ys[i - 1] + (_ys[i] - _ys[i - 1]) * alpha;
            }
            i = i + 1;
        }
        return _ys[_sampleCount - 1];
    }

    public void SetCursor(float x, float y)
    {
        CursorX = Math.Clampf(x, MinX, MaxX);
        CursorY = y;
        InvalidateDraw();
    }

    public void SetHighlightFlags(
        bool yAxis,
        bool cursor,
        bool band,
        float bandMinX,
        float bandMaxX,
        string bandLabel,
        float pulseAlpha)
    {
        HighlightYAxis = yAxis;
        HighlightCursor = cursor;
        ShowHighlightBand = band;
        BandMinX = bandMinX;
        BandMaxX = bandMaxX;
        BandLabel = bandLabel;
        PulseAlpha = pulseAlpha;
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
        CursorY = SampleYAtX(targetX);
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

        float spanX = (MaxX - MinX) > 0.0001f ? (MaxX - MinX) : 1.0f;
        float spanY = (MaxY - MinY) > 0.0001f ? (MaxY - MinY) : 1.0f;

        // Card surface & border
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.CardSurface());
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);

        // Optional AI interval highlight band (e.g. stop_segment_highlight 2s..5s)
        if (ShowHighlightBand && BandMaxX > BandMinX)
        {
            float bx0 = padL + Math.Clampf((BandMinX - MinX) / spanX, 0.0f, 1.0f) * innerW;
            float bx1 = padL + Math.Clampf((BandMaxX - MinX) / spanX, 0.0f, 1.0f) * innerW;
            if (bx1 > bx0 + 2.0f)
            {
                dc.FillRoundedRect(bx0, padT, bx1 - bx0, innerH, 4.0f, 4.0f, PhysicsThemeTokens.PulseOrangeFill());
                dc.StrokeRoundedRect(bx0, padT, bx1 - bx0, innerH, 4.0f, 4.0f, PhysicsThemeTokens.PulseOrangeStroke(), 1.5f);
                if (BandLabel != "")
                {
                    dc.DrawText(BandLabel, bx0 + 6.0f, padT + 4.0f, bx1 - bx0 - 8.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.PulseOrangeStroke());
                }
            }
        }

        // Title & axis labels
        dc.DrawText(Title, padL, 6.0f, innerW, 20.0f, "Droid Sans Fallback", 13.0f, PhysicsThemeTokens.AxisInk());
        dc.DrawText(XAxisLabel, padL + innerW - 44.0f, padT + innerH + 6.0f, 44.0f, 18.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());

        if (HighlightYAxis)
        {
            dc.FillRoundedRect(3.0f, padT - 4.0f, 42.0f, 24.0f, 5.0f, 5.0f, PhysicsThemeTokens.PulseOrangeFill());
            dc.StrokeRoundedRect(3.0f, padT - 4.0f, 42.0f, 24.0f, 5.0f, 5.0f, PhysicsThemeTokens.PulseOrangeStroke(), 1.8f);
            dc.DrawText(YAxisLabel, 6.0f, padT, 38.0f, 18.0f, "Droid Sans Fallback", 11.5f, PhysicsThemeTokens.PulseOrangeStroke());
        }
        else
        {
            dc.DrawText(YAxisLabel, 6.0f, padT, 38.0f, 18.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());
        }

        // Five intervals for distance, six for speed, four for temperature.
        int rows = MaxY == 25.0f ? 5 : (MaxY == 6.0f ? 6 : 4);
        int g = 0;
        while (g <= rows)
        {
            float gy = padT + innerH * (float)g / (float)rows;
            float yVal = MaxY - spanY * (float)g / (float)rows;
            if (g > 0)
            {
                dc.DrawText("" + (int)yVal, 12.0f, gy - 7.0f, 32.0f, 15.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.SlateMuted());
            }
            dc.DrawLine(padL, gy, padL + innerW, gy, PhysicsThemeTokens.GridLine(), 1.0f);
            g = g + 1;
        }

        int cols = MaxX == 120.0f ? 6 : 5;
        g = 0;
        while (g <= cols)
        {
            float gx = padL + innerW * (float)g / (float)cols;
            dc.DrawLine(gx, padT, gx, padT + innerH, PhysicsThemeTokens.GridLine(), 1.0f);
            float xVal = MinX + spanX * (float)g / (float)cols;
            dc.DrawText("" + (int)xVal, gx - 7.0f, padT + innerH + 6.0f, 30.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.SlateMuted());
            g = g + 1;
        }
        uint yAxisCol = HighlightYAxis ? PhysicsThemeTokens.PulseOrangeStroke() : PhysicsThemeTokens.AxisInk();
        float yAxisW = HighlightYAxis ? 3.2f : 1.5f;
        dc.DrawLine(padL, padT, padL, padT + innerH, yAxisCol, yAxisW);
        dc.DrawLine(padL, padT + innerH, padL + innerW, padT + innerH, PhysicsThemeTokens.AxisInk(), 1.5f);

        // Plot polyline segments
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
            uint cursorCol = HighlightCursor ? PhysicsThemeTokens.PulseOrangeStroke() : PhysicsThemeTokens.TealSecondary();
            float cursorW = HighlightCursor ? 2.6f : 1.5f;
            dc.DrawLine(cx, padT, cx, padT + innerH, cursorCol, cursorW);
            float clampedCy = Math.Clampf(cy, padT, padT + innerH);
            if (HighlightCursor)
            {
                float haloR = 8.0f + PulseAlpha * 4.0f;
                dc.StrokeEllipse(cx, clampedCy, haloR, haloR, PhysicsThemeTokens.PulseOrangeStroke(), 2.0f);
            }
            dc.FillEllipse(cx, clampedCy, 5.0f, 5.0f, SeriesColorRgba);
            dc.StrokeEllipse(cx, clampedCy, 5.0f, 5.0f, PhysicsThemeTokens.CardSurface(), 1.5f);
        }
    }
}
