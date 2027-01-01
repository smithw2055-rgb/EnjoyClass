module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import Aero.UI.Motion;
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
            // Displacement xi = sin(phi) => density perturbation delta_rho ~ -d(xi)/dx = -cos(phi)
            float density = 0.5f - 0.5f * Math.Cosf(u * kCycles * twoPi - PhaseRad);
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
    public int TimbreKind { get; set; } = 0; // 0=Sine, 1=Flute, 2=Violin, 3=Ruler, 4=Noise
    public string ActiveHighlightId { get; set; } = "";
    public Action<float> OnScopeClickedFreq;

    // Multi-source playback + Live Microphone + Voice A/B Comparison state
    public int CompareMode { get; set; } = 0; // 0=Sim Dual, 1=Live Voice vs Fork, 2=Voice A vs B
    public bool AudioPlaying { get; set; } = false;
    public bool MicLive { get; set; } = false;
    public float RulerEnv { get; set; } = 1.0f;
    public bool RulerDecaying { get; set; } = false;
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
    private float[] _slotAWave;
    private float[] _slotBWave;

    private uint _colScopeBg = 0u;
    private uint _colScopeGrid = 0u;
    private uint _colScopeAxis = 0u;
    private uint _colActiveWave = 0u;
    private uint _colActiveGlow = 0u;
    private uint _colRefWave = 0u;
    private uint _colRefGlow = 0u;
    private uint _colTextMuted = 0u;
    private uint _colTeal = 0u;

    public StudioOscilloscopeCanvas() : base()
    {
        this.Focusable = true;
        _colScopeBg = ParseUtil.ParseColor("#FFFEFDFB");
        _colScopeGrid = ParseUtil.ParseColor("#FFEDE8DF");
        _colScopeAxis = ParseUtil.ParseColor("#FF9CA6B0");
        _colActiveWave = ParseUtil.ParseColor("#FF157A8E");
        _colActiveGlow = ParseUtil.ParseColor("#331D9CB5");
        _colRefWave = ParseUtil.ParseColor("#FFD97706");
        _colRefGlow = ParseUtil.ParseColor("#33D97706");
        _colTextMuted = ParseUtil.ParseColor("#FF5C6670");
        _colTeal = ParseUtil.ParseColor("#FF0F8B6C");

        _liveWave = new float[0];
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

    public void ApplyVoiceState(
        int compareMode, bool audioPlaying, bool micLive, string srcTag,
        bool hasA, bool hasB, float micPitch, float micRms, float micDb, bool micVoiced,
        float[] liveWave, float aPitch, float aRms, float[] aWave,
        float bPitch, float bRms, float[] bWave, string cmpSummary)
    {
        CompareMode = compareMode;
        AudioPlaying = audioPlaying;
        MicLive = micLive;
        VoiceSourceTag = srcTag;
        HasSlotA = hasA;
        HasSlotB = hasB;
        MicPitchHz = micPitch;
        MicRmsPct = micRms;
        MicDb = micDb;
        MicVoiced = micVoiced;
        SlotAPitchHz = aPitch;
        SlotARmsPct = aRms;
        SlotBPitchHz = bPitch;
        SlotBRmsPct = bRms;
        CompareSummary = cmpSummary;
        if (liveWave != null && liveWave.Length >= 64) { _liveWave = liveWave; }
        if (aWave != null && aWave.Length >= 64) { _slotAWave = aWave; }
        if (bWave != null && bWave.Length >= 64) { _slotBWave = bWave; }
        InvalidateDraw();
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        this.Focus();
        float w = this.ActualWidth > 160.0f ? this.ActualWidth : 820.0f;
        float padL = 64.0f;
        float padR = 24.0f;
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
        if (timbre == 1)
        {
            return 0.78f * Math.Sinf(theta) + 0.28f * Math.Sinf(2.0f * theta) + 0.10f * Math.Sinf(3.0f * theta);
        }
        if (timbre == 2)
        {
            return 0.65f * Math.Sinf(theta) - 0.32f * Math.Sinf(2.0f * theta) + 0.21f * Math.Sinf(3.0f * theta) - 0.14f * Math.Sinf(4.0f * theta);
        }
        if (timbre == 3)
        {
            float env = Math.Clampf(RulerEnv, 0.0f, 1.0f);
            float h2 = 0.25f + 0.75f * env;
            float h3 = 0.10f + 0.90f * env * env;
            float h5 = 0.04f + 0.96f * env * env * env;
            return Math.Clampf(
                0.62f * Math.Sinf(theta) +
                0.26f * h2 * Math.Sinf(2.0f * theta + 0.35f) +
                0.16f * h3 * Math.Sinf(3.0f * theta - 0.55f) +
                0.11f * h5 * Math.Sinf(5.0f * theta + 0.85f),
                -1.0f, 1.0f);
        }
        if (timbre == 4)
        {
            return 0.34f * Math.Sinf(1.732f * theta + 0.7f) + 0.28f * Math.Sinf(3.1416f * theta + 1.9f) +
                   0.22f * Math.Sinf(5.656f * theta + 3.1f) + 0.16f * Math.Sinf(9.165f * theta + 0.3f);
        }
        return Math.Sinf(theta);
    }

    private string SourceNameCn()
    {
        if (TimbreKind == 1) { return "长笛"; }
        if (TimbreKind == 2) { return "小提琴"; }
        if (TimbreKind == 3) { return "钢尺"; }
        if (TimbreKind == 4) { return "噪声"; }
        return "音叉";
    }

    private void DrawGlow(DrawingContext dc, float x1, float y1, float x2, float y2, uint glow, uint core, float w)
    {
        dc.DrawLine(x1, y1, x2, y2, glow, w * 2.6f);
        dc.DrawLine(x1, y1, x2, y2, core, w);
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 840.0f;
        float h = this.ActualHeight > 120.0f ? this.ActualHeight : 440.0f;
        float padL = 64.0f;
        float padR = 24.0f;
        float padT = 54.0f;
        float padB = 56.0f;
        float innerW = w - padL - padR;
        float innerH = h - padT - padB;
        if (innerW <= 40.0f || innerH <= 40.0f) { return; }

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, _colScopeBg);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.2f);

        // Top header bar with live mode & playback status badge
        string headerTitle = "示波器 · 10 ms";
        if (CompareMode == 1)
        {
            headerTitle = VoiceSourceTag == "mic" ? "实采人声 vs 音叉" : "演示人声 vs 音叉";
        }
        else if (CompareMode == 2)
        {
            headerTitle = "人声 A vs B";
        }
        else if (TimbreKind == 3)
        {
            headerTitle = "钢尺衰减振动 · 10 ms";
        }
        dc.DrawText(headerTitle, 18.0f, 12.0f, w - 340.0f, 20.0f, "Droid Sans Fallback", 13.5f, ParseUtil.ParseColor("#FF1F252B"));

        // Compact animated clamped steel-ruler visual (shows strong-to-weak damping!)
        if (CompareMode == 0 && TimbreKind == 3)
        {
            float rx = w - 340.0f;
            float ry = 10.0f;
            float env = Math.Clampf(RulerEnv, 0.0f, 1.0f);
            float bend = Math.Sinf(PhaseRad * 0.65f) * env * 8.5f;
            dc.FillRoundedRect(rx, ry, 146.0f, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFF9F6F0"));
            dc.StrokeRoundedRect(rx, ry, 146.0f, 24.0f, 6.0f, 6.0f, env > 0.02f ? _colActiveWave : ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
            // Desk edge clamp on left
            dc.FillRoundedRect(rx + 6.0f, ry + 7.0f, 20.0f, 10.0f, 2.0f, 2.0f, ParseUtil.ParseColor("#FF6E5338"));
            // Clamped steel ruler blade bending from strong -> weak
            string blade = "M " + (rx + 25.0f) + " " + (ry + 12.0f)
                + " Q " + (rx + 56.0f) + " " + (ry + 12.0f + bend * 0.35f)
                + " " + (rx + 84.0f) + " " + (ry + 12.0f + bend);
            if (env > 0.05f)
            {
                dc.DrawPath(blade, 0.0f, 0.0f, w, h, 0u, ParseUtil.ParseColor("#4438D9F5"), 5.0f);
            }
            dc.DrawPath(blade, 0.0f, 0.0f, w, h, 0u, ParseUtil.ParseColor("#FFC8E2EE"), 2.0f);
            int pct = (int)(env * 100.0f + 0.5f);
            dc.DrawText(env > 0.01f ? ("" + pct + "%") : "静止", rx + 92.0f, ry + 5.0f, 48.0f, 15.0f, "Droid Sans Fallback", 10.5f, env > 0.01f ? _colActiveWave : _colTextMuted, HorizontalAlignment.Right, VerticalAlignment.Top);
        }

        // Status pill on top right (warm-paper high contrast)
        string pillTxt = MicLive ? "● 采集中" : (TimbreKind == 3 ? (RulerDecaying ? "● 衰减中" : "● 点钢尺重拨") : (AudioPlaying ? "● 发声中" : "● 待机"));
        uint pillCol = MicLive ? _colTeal : ((AudioPlaying || RulerDecaying) ? _colRefWave : _colActiveWave);
        dc.FillRoundedRect(w - 186.0f, 10.0f, 168.0f, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFF9F6F0"));
        dc.StrokeRoundedRect(w - 186.0f, 10.0f, 168.0f, 24.0f, 6.0f, 6.0f, pillCol, 1.2f);
        dc.DrawText(pillTxt, w - 180.0f, 14.0f, 156.0f, 17.0f, "Droid Sans Fallback", 11.0f, pillCol, HorizontalAlignment.Center, VerticalAlignment.Top);

        // 3D Wireframe Oscilloscope screen bezel (warm-paper aligned)
        Wireframe3DApparatus.DrawWireBox3D(dc, padL, padT, innerW, innerH, 10.0f,
            ParseUtil.ParseColor("#FFFAF8F3"), ParseUtil.ParseColor("#FFECE6DB"), ParseUtil.ParseColor("#FFE0D8CA"),
            Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());

        // 10 ms time grid (1 ms per division) + 6 amplitude divisions
        int gx = 1;
        while (gx < 10)
        {
            float x = padL + innerW * ((float)gx * 0.1f);
            dc.DrawLine(x, padT, x, padT + innerH, _colScopeGrid, 1.0f);
            dc.DrawText(("" + gx) + "ms", x - 12.0f, padT + innerH + 4.0f, 28.0f, 14.0f, "Consolas", 10.0f, _colTextMuted);
            gx = gx + 1;
        }
        dc.DrawText("0ms", padL - 6.0f, padT + innerH + 4.0f, 28.0f, 14.0f, "Consolas", 10.0f, _colTextMuted);
        dc.DrawText("10ms", padL + innerW - 26.0f, padT + innerH + 4.0f, 34.0f, 14.0f, "Consolas", 10.0f, _colTextMuted);

        int gy = 1;
        while (gy < 6)
        {
            float y = padT + innerH * ((float)gy / 6.0f);
            dc.DrawLine(padL, y, padL + innerW, y, _colScopeGrid, 1.0f);
            gy = gy + 1;
        }

        float midY = padT + innerH * 0.5f;
        float maxAmpPx = innerH * 0.42f;
        dc.DrawLine(padL, midY, padL + innerW, midY, _colScopeAxis, 1.3f);
        dc.DrawText("+100%", 4.0f, padT + 4.0f, 54.0f, 16.0f, "Droid Sans Fallback", 10.5f, _colTextMuted, HorizontalAlignment.Right, VerticalAlignment.Top);
        dc.DrawText("0", 4.0f, midY - 7.0f, 54.0f, 16.0f, "Droid Sans Fallback", 10.5f, _colTextMuted, HorizontalAlignment.Right, VerticalAlignment.Top);
        dc.DrawText("-100%", 4.0f, padT + innerH - 18.0f, 54.0f, 16.0f, "Droid Sans Fallback", 10.5f, _colTextMuted, HorizontalAlignment.Right, VerticalAlignment.Top);

        float twoPi = 6.2831853f;
        float windowSec = 0.010f;

        if (CompareMode == 1)
        {
            // Full-stage Live Human Voice (Cyan) vs Matched-Frequency Pure Tuning Fork (Amber dashed)
            float refF = MicPitchHz > 60.0f ? MicPitchHz : FreqHz;
            float refCycles = refF * windowSec;
            float px = padL;
            float pyRef = midY;
            float pyMic = midY;
            int i = 0;
            while (i < 64)
            {
                float u = (float)i / 63.0f;
                float cx = padL + u * innerW;
                float cyRef = midY - Math.Sinf(u * refCycles * twoPi) * (maxAmpPx * 0.70f);
                float mv = i < _liveWave.Length ? _liveWave[i] : 0.0f;
                float cyMic = midY - mv * (maxAmpPx * 0.90f);
                if (i > 0)
                {
                    if (i % 2 == 1) { dc.DrawLine(px, pyRef, cx, cyRef, _colRefWave, 1.8f); }
                    DrawGlow(dc, px, pyMic, cx, cyMic, _colActiveGlow, _colActiveWave, 2.6f);
                }
                px = cx; pyRef = cyRef; pyMic = cyMic;
                i = i + 1;
            }
            string micInfo = MicVoiced
                ? ("实采/演示人声 f0 = " + LabPresetsCatalog.Fmt1(MicPitchHz) + " Hz | 响度 " + LabPresetsCatalog.Fmt1(MicDb) + " dB | 橙虚线为同频纯音叉")
                : "请对麦克风发长音“啊——”或点击「录A / 录B」体验人声波形对比";
            dc.DrawText(micInfo, padL, h - 28.0f, innerW, 20.0f, "Droid Sans Fallback", 12.0f, _colTeal, HorizontalAlignment.Center, VerticalAlignment.Top);
            return;
        }

        if (CompareMode == 2)
        {
            // Full-stage Voice Slot A (Cyan) vs Voice Slot B (Amber)
            float scaleA = HasSlotA ? Math.Clampf(0.32f + SlotARmsPct / 110.0f, 0.28f, 0.95f) : 0.0f;
            float scaleB = HasSlotB ? Math.Clampf(0.32f + SlotBRmsPct / 110.0f, 0.28f, 0.95f) : 0.0f;
            float px = padL;
            float pyA = midY;
            float pyB = midY;
            int i = 0;
            while (i < 64)
            {
                float u = (float)i / 63.0f;
                float cx = padL + u * innerW;
                float va = (HasSlotA && i < _slotAWave.Length) ? _slotAWave[i] : 0.0f;
                float vb = (HasSlotB && i < _slotBWave.Length) ? _slotBWave[i] : 0.0f;
                float cyA = midY - va * maxAmpPx * scaleA;
                float cyB = midY - vb * maxAmpPx * scaleB;
                if (i > 0)
                {
                    if (HasSlotB) { DrawGlow(dc, px, pyB, cx, cyB, _colRefGlow, _colRefWave, 2.3f); }
                    if (HasSlotA) { DrawGlow(dc, px, pyA, cx, cyA, _colActiveGlow, _colActiveWave, 2.6f); }
                }
                px = cx; pyA = cyA; pyB = cyB;
                i = i + 1;
            }
            string abLegend = "槽A(青): " + (HasSlotA ? (LabPresetsCatalog.Fmt1(SlotAPitchHz) + "Hz " + LabPresetsCatalog.Fmt1(SlotARmsPct) + "%") : "未录")
                + "   |   槽B(橙): " + (HasSlotB ? (LabPresetsCatalog.Fmt1(SlotBPitchHz) + "Hz " + LabPresetsCatalog.Fmt1(SlotBRmsPct) + "%") : "未录")
                + (CompareSummary != "" ? ("   |   " + CompareSummary) : "");
            dc.DrawText(abLegend, padL, h - 28.0f, innerW, 20.0f, "Droid Sans Fallback", 12.0f, ParseUtil.ParseColor("#FF1F252B"), HorizontalAlignment.Center, VerticalAlignment.Top);
            return;
        }

        // Mode 0: Multi-source waveform playback (Active selected sound source vs 440Hz 50% Reference Tuning Fork)
        int samples = 180;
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
                dc.DrawLine(prevRx, prevRy, rx, ry, _colRefWave, 1.6f);
            }
            prevRx = rx;
            prevRy = ry;
            i = i + 1;
        }

        float prevX = padL;
        float prevY = midY - EvalTimbre(-PhaseRad, TimbreKind) * (maxAmpPx * AmpNorm);
        // For steel ruler mode, overlay subtle strong->weak decay envelope guide lines across window
        if (TimbreKind == 3 && AmpNorm > 0.01f)
        {
            float ePrevX = padL;
            float ePrevTop = midY - maxAmpPx * AmpNorm;
            float ePrevBot = midY + maxAmpPx * AmpNorm;
            int es = 1;
            while (es <= 24)
            {
                float eu = (float)es / 24.0f;
                float ex = padL + eu * innerW;
                float eDecay = LabPresetsCatalog.Exp(-eu * 1.4f);
                float eTop = midY - maxAmpPx * AmpNorm * eDecay;
                float eBot = midY + maxAmpPx * AmpNorm * eDecay;
                if (es % 2 == 1)
                {
                    dc.DrawLine(ePrevX, ePrevTop, ex, eTop, ParseUtil.ParseColor("#552DD4BF"), 1.2f);
                    dc.DrawLine(ePrevX, ePrevBot, ex, eBot, ParseUtil.ParseColor("#552DD4BF"), 1.2f);
                }
                ePrevX = ex; ePrevTop = eTop; ePrevBot = eBot;
                es = es + 1;
            }
        }
        int s = 1;
        while (s <= samples)
        {
            float u = (float)s / (float)samples;
            float x = padL + u * innerW;
            float theta = twoPi * FreqHz * (u * windowSec) - PhaseRad;
            float spatialDamp = TimbreKind == 3 ? LabPresetsCatalog.Exp(-u * 1.4f) : 1.0f;
            float y = midY - EvalTimbre(theta, TimbreKind) * (maxAmpPx * AmpNorm * spatialDamp);
            DrawGlow(dc, prevX, prevY, x, y, _colActiveGlow, _colActiveWave, 2.5f);
            prevX = x;
            prevY = y;
            s = s + 1;
        }

        if (ActiveHighlightId == "channelB_blue_peaks")
        {
            float periodSec = 1.0f / FreqHz;
            float phaseShiftSec = (PhaseRad / twoPi) * periodSec;
            float tPeak = periodSec * 0.25f + phaseShiftSec;
            while (tPeak >= periodSec) { tPeak = tPeak - periodSec; }
            while (tPeak < 0.0f) { tPeak = tPeak + periodSec; }
            while (tPeak < windowSec)
            {
                float px = padL + (tPeak / windowSec) * innerW;
                float thetaP = twoPi * FreqHz * tPeak - PhaseRad;
                float py = midY - EvalTimbre(thetaP, TimbreKind) * (maxAmpPx * AmpNorm);
                dc.FillEllipse(px, py, 5.5f, 5.5f, _colActiveWave);
                dc.StrokeEllipse(px, py, 9.0f, 9.0f, ParseUtil.ParseColor("#FFEFFFFF"), 1.5f);
                tPeak = tPeak + periodSec;
            }
        }
        else if (ActiveHighlightId == "channelA_amp_arrow")
        {
            float ax = padL + innerW * 0.18f;
            float topY = midY - maxAmpPx * AmpNorm;
            dc.DrawLine(ax, midY, ax, topY, PhysicsThemeTokens.PulseOrangeStroke(), 3.0f);
            dc.FillEllipse(ax, topY, 5.5f, 5.5f, PhysicsThemeTokens.PulseOrangeStroke());
            dc.DrawText("振幅 A", ax + 8.0f, (midY + topY) * 0.5f - 8.0f, 56.0f, 16.0f, "Droid Sans Fallback", 11.5f, PhysicsThemeTokens.PulseOrangeStroke());
        }

        float cycles = FreqHz * windowSec;
        string footer = TimbreKind == 3
            ? ("青: 钢尺 " + LabPresetsCatalog.Fmt1(FreqHz) + " Hz (强→弱阻尼 · 强度 " + ("" + (int)(Math.Clampf(RulerEnv, 0.0f, 1.0f) * 100.0f + 0.5f)) + "%)  |  橙虚线: 440 Hz 音叉")
            : ("青: " + SourceNameCn() + " " + LabPresetsCatalog.Fmt1(FreqHz) + " Hz (" + LabPresetsCatalog.Fmt1(cycles) + "周期)  |  橙虚线: 440 Hz 音叉");
        dc.DrawText(footer, padL, h - 28.0f, innerW, 20.0f, "Droid Sans Fallback", 12.0f, ParseUtil.ParseColor("#FFD8EEFA"), HorizontalAlignment.Center, VerticalAlignment.Top);
    }
}
