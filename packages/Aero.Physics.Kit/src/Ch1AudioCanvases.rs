module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// ============================================================================
// Chapter 1 Canvases: Acoustic Source & Dual-Trace Oscilloscope
// ============================================================================
public class StudioSoundSourceCanvas : CustomDrawElement
{
    public MotionView Device;
    public float FreqHz { get; set; } = 440.0f;
    public float AmpNorm { get; set; } = 0.6f;
    public float PhaseRad { get; set; } = 0.0f;
    public int TimbreKind { get; set; } = 0;

    private uint _colFork = 0u;
    private uint _colAirDense = 0u;
    private uint _colAirSparse = 0u;

    public StudioSoundSourceCanvas() : base()
    {
        _colFork = ParseUtil.ParseColor("#FF1D4ED8");
        _colAirDense = ParseUtil.ParseColor("#FF0D9488");
        _colAirSparse = ParseUtil.ParseColor("#400D9488");
    }

    public override string GetTypeName()
    {
        return "StudioSoundSourceCanvas";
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
        float h = this.ActualHeight > 80.0f ? this.ActualHeight : 156.0f;

        BenchSurface.Draw(dc, w, h);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);
        dc.DrawText("声源振动与空气疏密纵波传播（频率决定波峰疏密，振幅决定摆幅与疏密对比度）", 14.0f, 8.0f, w - 28.0f, 18.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        float forkX = 82.0f;
        float cy = h * 0.57f;
        float vibOffset = Math.Sinf(PhaseRad) * (AmpNorm * 7.0f);
        if (Device == null || !Device.IsSourceLoaded)
        {
            dc.DrawLine(forkX, cy + 16.0f, forkX, cy + 44.0f, _colFork, 5.0f);
            dc.FillRoundedRect(forkX - 18.0f, cy + 42.0f, 36.0f, 8.0f, 3.0f, 3.0f, PhysicsThemeTokens.TelemetrySurface());
            dc.DrawLine(forkX - 14.0f, cy + 16.0f, forkX - 14.0f - vibOffset, cy - 34.0f, _colFork, 4.5f);
            dc.DrawLine(forkX + 14.0f, cy + 16.0f, forkX + 14.0f + vibOffset, cy - 34.0f, _colFork, 4.5f);
            dc.DrawLine(forkX - 14.0f, cy + 16.0f, forkX + 14.0f, cy + 16.0f, _colFork, 4.5f);
        }

        // Wavefront accents remain local to the fork; the calibrated particle grid is separate.
        int ring = 0;
        while (ring < 3)
        {
            float offset = 24.0f + 7.0f * (float)ring + vibOffset * 0.3f;
            int side = -1;
            while (side <= 1)
            {
                float lastX = forkX + (float)side * offset * 0.77f;
                float lastY = cy - 22.0f;
                int pt = 1;
                while (pt <= 13)
                {
                    float a = -0.69f + 1.38f * (float)pt / 13.0f;
                    float ux = forkX + (float)side * offset * Math.Cosf(a);
                    float uy = cy + offset * Math.Sinf(a) * 1.42f;
                    if (pt > 1) { dc.DrawLine(lastX, lastY, ux, uy, ParseUtil.ParseColor("#255DDAE9"), 3.5f); }
                    if (pt > 1) { dc.DrawLine(lastX, lastY, ux, uy, ParseUtil.ParseColor("#9C64D0E0"), 1.0f); }
                    lastX = ux;
                    lastY = uy;
                    pt = pt + 1;
                }
                side = side + 2;
            }
            ring = ring + 1;
        }
        float startX = 143.0f;
        float spanW = w - startX - 27.0f;
        if (spanW < 60.0f) { return; }

        int cols = 42;
        float kCycles = (FreqHz / 220.0f) * 2.2f;
        float twoPi = 6.2831853f;
        int c = 0;
        while (c < cols)
        {
            float u = (float)c / (float)(cols - 1);
            float baseX = startX + u * spanW;
            float wave = Math.Sinf(u * kCycles * twoPi - PhaseRad);
            float px = baseX + wave * (AmpNorm * 9.5f);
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

public class StudioOscilloscopeCanvas : CustomDrawElement
{
    public float FreqHz { get; set; } = 440.0f;
    public float AmpNorm { get; set; } = 0.6f;
    public float PhaseRad { get; set; } = 0.0f;
    public int TimbreKind { get; set; } = 0;
    public string ActiveHighlightId { get; set; } = "";
    public Action<float> OnScopeClickedFreq;

    private uint _colScopeBg = 0u;
    private uint _colScopeGrid = 0u;
    private uint _colScopeAxis = 0u;
    private uint _colActiveWave = 0u;
    private uint _colRefWave = 0u;
    private uint _colTextMuted = 0u;

    public StudioOscilloscopeCanvas() : base()
    {
        this.Focusable = true;
        _colScopeBg = ParseUtil.ParseColor("#FF0F172A");
        _colScopeGrid = ParseUtil.ParseColor("#FF1E293B");
        _colScopeAxis = ParseUtil.ParseColor("#FF475569");
        _colActiveWave = ParseUtil.ParseColor("#FF38BDF8");
        _colRefWave = ParseUtil.ParseColor("#99F59E0B");
        _colTextMuted = ParseUtil.ParseColor("#FF94A3B8");
    }

    public override string GetTypeName()
    {
        return "StudioOscilloscopeCanvas";
    }

    public void SetWaveState(float freqHz, float ampNorm, float phaseRad, int timbre, string highlightId)
    {
        FreqHz = freqHz;
        AmpNorm = ampNorm;
        PhaseRad = phaseRad;
        TimbreKind = timbre;
        ActiveHighlightId = highlightId;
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
            float targetFreq = 150.0f + normX * 850.0f;
            var cb = this.OnScopeClickedFreq;
            if (cb != null) { cb(targetFreq); }
        }
        e.Handled = true;
    }

    private float EvalTimbre(float theta, int timbre)
    {
        if (timbre == 0) { return Math.Sinf(theta); }
        if (timbre == 1)
        {
            return 0.78f * Math.Sinf(theta) + 0.28f * Math.Sinf(2.0f * theta) + 0.10f * Math.Sinf(3.0f * theta);
        }
        return 0.65f * Math.Sinf(theta) - 0.32f * Math.Sinf(2.0f * theta) + 0.21f * Math.Sinf(3.0f * theta) - 0.14f * Math.Sinf(4.0f * theta);
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 820.0f;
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

        dc.DrawText("双通道示波器（10 ms 时间窗口 | 蓝波: 实时波形 | 橙波: 440Hz 50% 参考基准）", padL, 8.0f, innerW - 20.0f, 18.0f, "Droid Sans Fallback", 12.0f, _colTextMuted);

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

        float twoPi = 6.2831853f;
        float windowSec = 0.010f;
        int samples = 160;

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

        if (ActiveHighlightId == "channelB_blue_peaks")
        {
            float periodSec = 1.0f / FreqHz;
            float tPeak = periodSec * 0.25f;
            while (tPeak < windowSec)
            {
                float px = padL + (tPeak / windowSec) * innerW;
                float py = midY - (maxAmpPx * AmpNorm);
                dc.FillEllipse(px, py, 5.0f, 5.0f, _colActiveWave);
                dc.StrokeEllipse(px, py, 8.0f, 8.0f, PhysicsThemeTokens.CardSurface(), 1.5f);
                tPeak = tPeak + periodSec;
            }
        }
        else if (ActiveHighlightId == "channelA_amp_arrow")
        {
            float ax = padL + innerW * 0.18f;
            float topY = midY - maxAmpPx * AmpNorm;
            dc.DrawLine(ax, midY, ax, topY, PhysicsThemeTokens.PulseOrangeStroke(), 3.0f);
            dc.FillEllipse(ax, topY, 5.0f, 5.0f, PhysicsThemeTokens.PulseOrangeStroke());
            dc.DrawText("振幅 A", ax + 8.0f, (midY + topY) * 0.5f - 8.0f, 56.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.PulseOrangeStroke());
        }
    }
}
