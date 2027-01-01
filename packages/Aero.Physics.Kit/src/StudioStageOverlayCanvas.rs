module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// ============================================================================
// Dark Technical Blueprint Grid Backdrop (shared by all 5 chapters)
// ============================================================================
public class StudioStageBackdrop : CustomDrawElement
{
    public StudioStageBackdrop() : base() {}
    public override string GetTypeName() { return "StudioStageBackdrop"; }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 840.0f;
        float h = this.ActualHeight > 160.0f ? this.ActualHeight : 440.0f;
        Wireframe3DApparatus.DrawStudioBench3D(dc, 0.0f, 0.0f, w, h, h * 0.72f);
    }
}

// ============================================================================
// Unified 2.5D Interactive Physics Stage Overlay (composited over MotionView)
// Coordinate mapping matches the 840x440 Uniform-stretched MotionView artboard!
// ============================================================================
public class StudioStageOverlay : CustomDrawElement
{
    public int Chapter { get; set; } = 1;
    public int SubMode { get; set; } = 0;

    // Ch1 Sound & Virtual-Physical Audio/Mic state
    public int SoundSubMode { get; set; } = 0; // 0=Tuning Fork, 1=Vacuum Bell Jar, 2=Oscilloscope
    public bool SoundForkVibrating { get; set; } = true;
    public float SoundFreqHz { get; set; } = 440.0f;
    public float SoundAmpNorm { get; set; } = 0.6f;
    public float SoundPhaseRad { get; set; } = 0.0f;
    public float SoundBounceDeg { get; set; } = 0.0f;
    public float SoundPressureKpa { get; set; } = 101.3f;
    public float SoundDb { get; set; } = 75.0f;
    public bool SoundAudioOn { get; set; } = false;
    public bool SoundMicOn { get; set; } = false;
    public string SoundSourceLabel { get; set; } = "音叉";
    public float SoundMicPitchHz { get; set; } = 0.0f;
    public float SoundMicDb { get; set; } = 0.0f;
    public string SoundCompareText { get; set; } = "";
    public string ActiveHighlightId { get; set; } = "";
    public float HighlightAlpha { get; set; } = 0.0f;

    // Ch2 Light state
    public float IncidentDeg { get; set; } = 40.0f;
    public float MirrorRotDeg { get; set; } = 0.0f;
    public float FoldDeg { get; set; } = 0.0f;

    // Ch3 Optics state
    public float FocalCm { get; set; } = 10.0f;
    public float ObjectCm { get; set; } = 25.0f;
    public float ScreenCm { get; set; } = 16.7f;
    public bool BlockUpper { get; set; } = false;
    public bool RayOverlayOn { get; set; } = true;

    // Shared continuous animation clock
    public float AnimTime { get; set; } = 0.0f;

    // Ch4 Thermal state
    public int Substance { get; set; } = 1; // 0=Ice, 1=Hypo, 2=Paraffin
    public float TempC { get; set; } = 48.0f;
    public float LatticeRatio { get; set; } = 0.5f;
    public bool HeaterOn { get; set; } = true;
    public float ThermalPhase { get; set; } = 0.0f;
    public bool MicroVisible { get; set; } = true;
    public float Ch4HeaterWatt { get; set; } = 150.0f;
    public float Ch4PressureKpa { get; set; } = 101.3f;
    public float Ch4TimeSec { get; set; } = 60.0f;

    // Ch5 Motion state
    public float InclineDeg { get; set; } = 3.5f;
    public float CartNorm { get; set; } = 0.55f; // 0..1 along 0..80cm gate span
    public float CartVelMs { get; set; } = 0.24f;
    public float TimerT1 { get; set; } = 2.80f;
    public float TimerT2 { get; set; } = 1.20f;
    public float TimerTotal { get; set; } = 4.00f;
    public float V1Ms { get; set; } = 0.14f;
    public float V2Ms { get; set; } = 0.33f;
    public float VAvgMs { get; set; } = 0.20f;
    private float[] _ch5Strobes;
    private int _ch5StrobeCount = 0;

    // Direct canvas interaction callbacks
    public Action OnCh1ForkOrBallClicked;
    public Action<float> OnCh1PressureDragged;
    public Action<float> OnCh2IncidentDragged;
    public Action<float> OnCh2FoldDragged;
    public Action<float> OnCh3ObjectDragged;
    public Action<float> OnCh3ScreenDragged;
    public Action OnCh3ScreenDragEnded;
    public Action OnCh3OccluderClicked;
    public Action OnCh4HeaterToggled;
    public Action<float> OnCh5AngleDragged;
    public Action<float> OnCh5CartDragged;

    private int _dragMode = 0; // 0=none, 1=primary, 2=secondary
    private bool _ch3DraggedScreen = false;
    private RadialGradientBrush _beadSolid;
    private RadialGradientBrush _beadLoose;
    private RadialGradientBrush _lensGlass;
    private LinearGradientBrush _lensMetal;
    private RadialGradientBrush _mistPuff;

    public StudioStageOverlay() : base()
    {
        this.Focusable = true;
        _ch5Strobes = new float[0];
        int si = 0;
        while (si < 12)
        {
            _ch5Strobes.Push(0.0f);
            si = si + 1;
        }
        _beadSolid = new RadialGradientBrush(0.42f, 0.40f, 0.28f, 0.25f, 0.72f, 0.72f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FFF0FCFF"), 0.0f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FF9AE2F5"), 0.28f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FF3A8FB8"), 0.72f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FF1B4B6B"), 1.0f);

        _beadLoose = new RadialGradientBrush(0.44f, 0.42f, 0.28f, 0.25f, 0.72f, 0.72f);
        _beadLoose.AddStop(ParseUtil.ParseColor("#FFE5F9FF"), 0.0f);
        _beadLoose.AddStop(ParseUtil.ParseColor("#FF68C9E8"), 0.35f);
        _beadLoose.AddStop(ParseUtil.ParseColor("#FF28729A"), 0.78f);
        _beadLoose.AddStop(ParseUtil.ParseColor("#FF153B56"), 1.0f);

        _lensGlass = new RadialGradientBrush(0.50f, 0.45f, 0.32f, 0.30f, 0.70f, 0.70f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF2A4F6B"), 0.0f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF173147"), 0.55f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF0B1926"), 1.0f);

        _lensMetal = new LinearGradientBrush(0.12f, 0.06f, 0.88f, 0.94f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FFF4FAFD"), 0.0f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FF8DA8BA"), 0.30f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FF3E5568"), 0.62f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FFD4E6F0"), 0.90f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FF60798C"), 1.0f);

        _mistPuff = new RadialGradientBrush(0.50f, 0.50f, 0.48f, 0.48f, 0.50f, 0.50f);
        _mistPuff.AddStop(ParseUtil.ParseColor("#DCEFFCFF"), 0.0f);
        _mistPuff.AddStop(ParseUtil.ParseColor("#7ACDECF8"), 0.52f);
        _mistPuff.AddStop(ParseUtil.ParseColor("#00A7D7EC"), 1.0f);
    }

    public void SetCh5Strobes(float[] norms, int count)
    {
        if (count < 0) { count = 0; }
        if (count > 12) { count = 12; }
        _ch5StrobeCount = count;
        int i = 0;
        while (i < count)
        {
            _ch5Strobes[i] = Math.Clampf(norms[i], 0.0f, 1.0f);
            i = i + 1;
        }
    }

    private float Frac01(float x)
    {
        float y = x - (float)((int)x);
        if (y < 0.0f) { y = y + 1.0f; }
        return y;
    }

    private void DrawPhotonPulse(DrawingContext dc, float x1, float y1, float x2, float y2, float tNorm, uint glowCol, uint coreCol, float radius)
    {
        float px = x1 + (x2 - x1) * tNorm;
        float py = y1 + (y2 - y1) * tNorm;
        float env = Math.Sinf(tNorm * 3.14159f);
        if (env < 0.05f) { return; }
        dc.PushOpacity(env * 0.60f);
        dc.FillEllipse(px, py, radius * 2.2f, radius * 2.2f, glowCol);
        dc.PopOpacity();
        dc.PushOpacity(Math.Clampf(env * 1.15f, 0.0f, 1.0f));
        dc.FillEllipse(px, py, radius, radius, coreCol);
        dc.PopOpacity();
    }

    public override string GetTypeName() { return "StudioStageOverlay"; }

    // Map 840x440 artboard coordinates cleanly to Uniform-stretched canvas space
    private float StageScale(float w, float h)
    {
        float sx = w / 840.0f;
        float sy = h / 440.0f;
        return sx < sy ? sx : sy;
    }

    private float StageOffX(float w, float h) { return (w - 840.0f * StageScale(w, h)) * 0.5f; }
    private float StageOffY(float w, float h) { return (h - 440.0f * StageScale(w, h)) * 0.5f; }

    private void CalloutBadge(DrawingContext dc, string text, float x, float y, float bw, uint accent)
    {
        dc.FillRoundedRect(x, y, bw, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#F2FCFBF7"));
        dc.StrokeRoundedRect(x, y, bw, 24.0f, 6.0f, 6.0f, accent, 1.1f);
        dc.DrawText(text, x + 7.0f, y + 4.0f, bw - 14.0f, 17.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF1F252B"), HorizontalAlignment.Center, VerticalAlignment.Top);
    }

    private void AnchorDot(DrawingContext dc, float x, float y, uint col)
    {
        dc.FillEllipse(x, y, 6.5f, 6.5f, ParseUtil.ParseColor("#4438D9F5"));
        dc.FillEllipse(x, y, 3.2f, 3.2f, col);
    }

    private void DrawLaserBeam(DrawingContext dc, float x1, float y1, float x2, float y2)
    {
        dc.DrawLine(x1, y1, x2, y2, ParseUtil.ParseColor("#2AFF2E22"), 12.0f);
        dc.DrawLine(x1, y1, x2, y2, ParseUtil.ParseColor("#66FF3B30"), 6.0f);
        dc.DrawLine(x1, y1, x2, y2, ParseUtil.ParseColor("#FFFF4F42"), 2.8f);
        dc.DrawLine(x1, y1, x2, y2, ParseUtil.ParseColor("#FFFFF4F0"), 1.2f);
    }

    private void DrawDashedLine(DrawingContext dc, float x1, float y1, float x2, float y2, uint col, float width)
    {
        float dx = x2 - x1;
        float dy = y2 - y1;
        float dist = Math.Sqrtf(dx * dx + dy * dy);
        if (dist < 2.0f) { return; }
        int segs = (int)(dist / 10.0f);
        if (segs < 2) { segs = 2; }
        if (segs > 32) { segs = 32; }
        int i = 0;
        while (i < segs)
        {
            float t0 = (float)i / (float)segs;
            float t1 = ((float)i + 0.55f) / (float)segs;
            if (t1 > 1.0f) { t1 = 1.0f; }
            dc.DrawLine(x1 + dx * t0, y1 + dy * t0, x1 + dx * t1, y1 + dy * t1, col, width);
            i = i + 1;
        }
    }

    // ==================== MOUSE DIRECT MANIPULATION ====================
    private void ProcessPointer(float localX, float localY, bool isDown)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 840.0f;
        float h = this.ActualHeight > 160.0f ? this.ActualHeight : 440.0f;
        float sc = StageScale(w, h);
        float ax = (localX - StageOffX(w, h)) / sc;
        float ay = (localY - StageOffY(w, h)) / sc;

        if (Chapter == 1)
        {
            if (SoundSubMode == 0)
            {
                if (isDown && ax >= 270.0f && ax <= 590.0f && ay >= 52.0f && ay <= 362.0f)
                {
                    var cbFork = OnCh1ForkOrBallClicked;
                    if (cbFork != null) { cbFork(); }
                }
                return;
            }
            if (SoundSubMode != 1) { return; }
            if (isDown && ax > 420.0f) { _dragMode = 1; }
            if (_dragMode == 1)
            {
                float p = Math.Clampf((ay - 120.0f) / 180.0f, 0.0f, 1.0f);
                float kpa = Math.Clampf((1.0f - p) * 101.3f, 0.0f, 101.3f);
                var cb = OnCh1PressureDragged;
                if (cb != null) { cb(kpa); }
            }
            return;
        }
        if (Chapter == 2)
        {
            if (isDown)
            {
                if (ax > 440.0f && ay > 110.0f && ay < 330.0f) { _dragMode = 2; }
                else { _dragMode = 1; }
            }
            if (_dragMode == 1)
            {
                // Drag incident laser along left arc around (420, 330)
                float dx = 420.0f - ax;
                float dy = 330.0f - ay;
                if (dx < 2.0f) { dx = 2.0f; }
                if (dy < 2.0f) { dy = 2.0f; }
                float deg = Math.Clampf(LabPresetsCatalog.AtanDeg(dx / dy), 5.0f, 82.0f);
                var cb = OnCh2IncidentDragged;
                if (cb != null) { cb(deg); }
            }
            else if (_dragMode == 2)
            {
                float fold = Math.Clampf((640.0f - ax) / 170.0f * 75.0f, 0.0f, 75.0f);
                var cb2 = OnCh2FoldDragged;
                if (cb2 != null) { cb2(fold); }
            }
            return;
        }
        if (Chapter == 3)
        {
            float pxPerCm = 9.2f;
            float cmFromLens = (ax - 420.0f) / pxPerCm;
            if (isDown)
            {
                if (Math.Absf(ax - 420.0f) < 36.0f && ay < 215.0f)
                {
                    var cbOcc = OnCh3OccluderClicked;
                    if (cbOcc != null) { cbOcc(); }
                    _dragMode = 0;
                    return;
                }
                _dragMode = (ax < 420.0f) ? 1 : 2;
            }
            if (_dragMode == 1)
            {
                float u = Math.Clampf(-cmFromLens, 4.0f, 38.0f);
                var cbU = OnCh3ObjectDragged;
                if (cbU != null) { cbU(u); }
            }
            else if (_dragMode == 2)
            {
                _ch3DraggedScreen = true;
                float s = Math.Clampf(cmFromLens, 5.0f, 39.0f);
                var cbS = OnCh3ScreenDragged;
                if (cbS != null) { cbS(s); }
            }
            return;
        }
        if (Chapter == 4)
        {
            if (isDown && ax > 170.0f && ax < 285.0f && ay > 275.0f && ay < 390.0f)
            {
                var cbH = OnCh4HeaterToggled;
                if (cbH != null) { cbH(); }
            }
            return;
        }
        if (Chapter == 5)
        {
            if (isDown)
            {
                if (ax < 155.0f && ay > 260.0f) { _dragMode = 2; }
                else { _dragMode = 1; }
            }
            if (_dragMode == 2)
            {
                float ang = Math.Clampf((370.0f - ay) / 90.0f * 10.0f + 1.5f, 1.5f, 12.0f);
                var cbA = OnCh5AngleDragged;
                if (cbA != null) { cbA(ang); }
            }
            else if (_dragMode == 1)
            {
                float norm = Math.Clampf((ax - 156.0f) / 448.0f, 0.0f, 1.0f);
                var cbC = OnCh5CartDragged;
                if (cbC != null) { cbC(norm); }
            }
        }
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        this.CaptureMouse();
        this.Focus();
        ProcessPointer(e.X - this.LayoutX, e.Y - this.LayoutY, true);
        e.Handled = true;
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        if (_dragMode == 0) { return; }
        ProcessPointer(e.X - this.LayoutX, e.Y - this.LayoutY, false);
        e.Handled = true;
    }

    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        if (_dragMode != 0)
        {
            bool endCh3Screen = (Chapter == 3 && _ch3DraggedScreen);
            _dragMode = 0;
            _ch3DraggedScreen = false;
            this.ReleaseMouseCapture();
            if (endCh3Screen)
            {
                var cbEnd = OnCh3ScreenDragEnded;
                if (cbEnd != null) { cbEnd(); }
            }
            e.Handled = true;
        }
    }

    // ==================== PER-CHAPTER RENDERING ====================
    private void RenderCh1Overlay(DrawingContext dc)
    {
        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint teal = ParseUtil.ParseColor("#FF2DD4BF");
        uint amber = ParseUtil.ParseColor("#FFF59E38");

        if (SoundSubMode == 0)
        {
            // 3D Wireframe Resonance Box + U-Shaped Tuning Fork + Retort Stand + Swinging Ping-Pong Ball
            float forkCx = 398.0f;
            float boxTopY = 252.0f;
            Wireframe3DApparatus.DrawWireBox3D(dc, forkCx - 76.0f, boxTopY, 152.0f, 62.0f, 34.0f,
                ParseUtil.ParseColor("#FFF4E7D3"), ParseUtil.ParseColor("#FFEAD9BE"), ParseUtil.ParseColor("#FFD8C3A3"),
                Wireframe3DApparatus.Amber(), Wireframe3DApparatus.HiddenInk());
            // Sound-hole ellipse on resonance box front face
            dc.FillEllipse(forkCx - 2.0f, boxTopY + 31.0f, 20.0f, 14.0f, ParseUtil.ParseColor("#33242A30"));
            dc.StrokeEllipse(forkCx - 2.0f, boxTopY + 31.0f, 20.0f, 14.0f, Wireframe3DApparatus.Ink(), 1.4f);

            // 3D wireframe stem & U-shaped tuning fork prongs with live vibration jitter
            float jit = SoundForkVibrating ? Math.Sinf(SoundPhaseRad) * (2.5f + 5.0f * SoundAmpNorm) : 0.0f;
            Wireframe3DApparatus.DrawWireCylinder3D(dc, forkCx, boxTopY - 40.0f, 6.0f, 2.5f, 40.0f, 0.0f, 0u,
                Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
            // U base crossbar
            Wireframe3DApparatus.DrawWireBox3D(dc, forkCx - 28.0f, boxTopY - 52.0f, 56.0f, 12.0f, 8.0f,
                Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(),
                Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
            // Left & right prongs (3D extruded + vibration ghost)
            if (SoundForkVibrating)
            {
                dc.PushOpacity(0.32f);
                Wireframe3DApparatus.DrawWireBox3D(dc, forkCx - 30.0f - jit, boxTopY - 178.0f, 11.0f, 126.0f, 8.0f,
                    0u, 0u, 0u, Wireframe3DApparatus.Teal(), Wireframe3DApparatus.TealHidden());
                Wireframe3DApparatus.DrawWireBox3D(dc, forkCx + 19.0f + jit, boxTopY - 178.0f, 11.0f, 126.0f, 8.0f,
                    0u, 0u, 0u, Wireframe3DApparatus.Teal(), Wireframe3DApparatus.TealHidden());
                dc.PopOpacity();
            }
            Wireframe3DApparatus.DrawWireBox3D(dc, forkCx - 30.0f + jit * 0.5f, boxTopY - 178.0f, 11.0f, 126.0f, 8.0f,
                Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(),
                Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
            Wireframe3DApparatus.DrawWireBox3D(dc, forkCx + 19.0f - jit * 0.5f, boxTopY - 178.0f, 11.0f, 126.0f, 8.0f,
                Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(),
                Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());

            // Retort stand holding suspended ping-pong ball on right
            Wireframe3DApparatus.DrawRetortStand3D(dc, 536.0f, 326.0f, 54.0f, 62.0f, 449.5f);
            float bRad = SoundBounceDeg * 0.01745329f;
            float ballX = 449.5f + Math.Sinf(bRad) * 86.0f;
            float ballY = 62.0f + Math.Cosf(bRad) * 86.0f;
            dc.DrawLine(449.5f, 62.0f, ballX, ballY, Wireframe3DApparatus.Ink(), 1.3f);
            Wireframe3DApparatus.DrawWireSphere3D(dc, ballX, ballY, 13.0f,
                ParseUtil.ParseColor("#FFFBE6C8"), Wireframe3DApparatus.Amber(), Wireframe3DApparatus.HiddenInk());

            string forkBadge = !SoundForkVibrating ? "已停振 · 点击恢复" : "振动中 · 点击停振";
            CalloutBadge(dc, forkBadge, 326.0f, 14.0f, 166.0f, SoundForkVibrating ? cyan : amber);
            dc.DrawLine(409.0f, 38.0f, 409.0f, 74.0f, Wireframe3DApparatus.TealHidden(), 1.2f);
            AnchorDot(dc, 409.0f, 74.0f, SoundForkVibrating ? cyan : amber);

            // Expanding concentric acoustic wavefront rings
            if (SoundForkVibrating)
            {
                float waveSpd = 0.72f + Math.Clampf((SoundFreqHz - 150.0f) / 850.0f, 0.0f, 1.0f) * 0.95f;
                int wIdx = 0;
                while (wIdx < 4)
                {
                    float ph = Frac01(AnimTime * waveSpd + (float)wIdx * 0.25f);
                    float rWave = 34.0f + ph * (96.0f + 42.0f * SoundAmpNorm);
                    float alpha = (1.0f - ph) * (0.28f + 0.52f * SoundAmpNorm);
                    if (alpha > 0.03f)
                    {
                        dc.PushOpacity(alpha);
                        dc.StrokeEllipse(forkCx, 148.0f, rWave, rWave * 0.76f, Wireframe3DApparatus.Teal(), 2.2f - ph * 1.0f);
                        dc.PopOpacity();
                    }
                    wIdx = wIdx + 1;
                }
            }

            if (SoundForkVibrating && SoundBounceDeg < 3.4f)
            {
                dc.StrokeEllipse(432.0f, 148.0f, 11.0f, 11.0f, Wireframe3DApparatus.Teal(), 1.8f);
                dc.FillEllipse(432.0f, 148.0f, 4.5f, 4.5f, ParseUtil.ParseColor("#CCFFE0A8"));
            }

            string ballBadge = SoundForkVibrating ? "乒乓球弹开" : "贴叉静止";
            CalloutBadge(dc, ballBadge, 558.0f, 82.0f, 108.0f, SoundForkVibrating ? teal : amber);
            dc.DrawLine(558.0f, 96.0f, ballX + 12.0f, ballY - 4.0f, Wireframe3DApparatus.TealHidden(), 1.2f);
            AnchorDot(dc, ballX + 12.0f, ballY - 4.0f, SoundForkVibrating ? teal : amber);

            dc.FillRoundedRect(230.0f, 386.0f, 380.0f, 28.0f, 14.0f, 14.0f, ParseUtil.ParseColor("#F4FEFDFB"));
            dc.StrokeRoundedRect(230.0f, 386.0f, 380.0f, 28.0f, 14.0f, 14.0f, Wireframe3DApparatus.CardBorder(), 1.1f);
            string forkSummary = SoundForkVibrating
                ? (LabPresetsCatalog.Fmt1(SoundFreqHz) + " Hz · 振幅 " + LabPresetsCatalog.Fmt1(SoundAmpNorm * 100.0f) + "% · " + (SoundAudioOn ? "发声中" : "已静音"))
                : "已停振 · 振幅归零 · 静音";
            dc.DrawText(forkSummary, 240.0f, 391.0f, 360.0f, 18.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FF1F252B"), HorizontalAlignment.Center, VerticalAlignment.Top);
            return;
        }

        // Focused Experiment 2: 3D Wireframe Vacuum Bell Jar & Sound Transmission Medium
        Wireframe3DApparatus.DrawGlassJar3D(dc, 286.0f, 92.0f, 208.0f, 232.0f, 0.0f, 0u, Wireframe3DApparatus.Teal(), false, false, true);
        // Connected vacuum pump pipe & valve on right side of base plate
        dc.DrawLine(494.0f, 314.0f, 582.0f, 314.0f, Wireframe3DApparatus.Ink(), 5.0f);
        dc.DrawLine(494.0f, 314.0f, 582.0f, 314.0f, Wireframe3DApparatus.MetalTop(), 2.6f);
        Wireframe3DApparatus.DrawWireBox3D(dc, 560.0f, 270.0f, 64.0f, 48.0f, 16.0f,
            Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(),
            Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        dc.DrawText("抽气泵", 564.0f, 286.0f, 56.0f, 16.0f, "Droid Sans Fallback", 10.5f, Wireframe3DApparatus.Ink(), HorizontalAlignment.Center, VerticalAlignment.Top);
        // Foam isolation pad + 3D electric bell inside dome
        Wireframe3DApparatus.DrawWireBox3D(dc, 344.0f, 282.0f, 92.0f, 18.0f, 12.0f,
            ParseUtil.ParseColor("#FFFBE6C8"), ParseUtil.ParseColor("#FFF7DCAA"), ParseUtil.ParseColor("#FFE4C58D"),
            Wireframe3DApparatus.Amber(), Wireframe3DApparatus.HiddenInk());
        float bellVib = SoundPressureKpa >= 0.0f ? Math.Sinf(AnimTime * 22.0f) * 1.4f : 0.0f;
        Wireframe3DApparatus.DrawWireSphere3D(dc, 390.0f + bellVib, 224.0f, 28.0f,
            ParseUtil.ParseColor("#44FFB65E"), Wireframe3DApparatus.Amber(), Wireframe3DApparatus.HiddenInk());
        dc.DrawLine(390.0f, 252.0f, 390.0f, 282.0f, Wireframe3DApparatus.Ink(), 3.0f);
        dc.DrawText("隔振棉", 356.0f, 284.0f, 68.0f, 14.0f, "Droid Sans Fallback", 9.6f, Wireframe3DApparatus.Amber(), HorizontalAlignment.Center, VerticalAlignment.Top);

        float pNorm = Math.Clampf(SoundPressureKpa / 101.3f, 0.0f, 1.0f);
        int activeMols = (int)(pNorm * 26.0f + 0.4f);
        int mIdx = 0;
        while (mIdx < activeMols)
        {
            float sd = (float)mIdx * 1.73f;
            float mx = 390.0f + Math.Sinf(AnimTime * (1.8f + 0.9f * Frac01(sd)) + sd * 2.1f) * 76.0f;
            float my = 204.0f + Math.Cosf(AnimTime * (1.6f + 0.8f * Frac01(sd * 1.3f)) + sd * 1.7f) * 70.0f;
            float dxn = (mx - 390.0f) / 86.0f;
            float dyn = (my - 204.0f) / 86.0f;
            if (dxn * dxn + dyn * dyn < 0.96f)
            {
                dc.PushOpacity(0.32f + 0.52f * pNorm);
                dc.FillEllipse(mx, my, 2.8f, 2.8f, Wireframe3DApparatus.Teal());
                dc.PopOpacity();
            }
            mIdx = mIdx + 1;
        }
        float vacGain = Math.Clampf(LabPresetsCatalog.ComputeBellJarDb(SoundPressureKpa, 75.0f) / 75.0f, 0.0f, 1.0f);
        if (vacGain > 0.04f)
        {
            int bw = 0;
            while (bw < 3)
            {
                float bph = Frac01(AnimTime * 0.95f + (float)bw * 0.333f);
                float br = 44.0f + bph * 96.0f;
                float ba = (1.0f - bph) * vacGain * 0.72f;
                if (ba > 0.03f)
                {
                    dc.PushOpacity(ba);
                    dc.StrokeEllipse(390.0f, 210.0f, br, br, Wireframe3DApparatus.Teal(), 2.2f - bph * 1.0f);
                    dc.PopOpacity();
                }
                bw = bw + 1;
            }
        }

        string bellText = SoundPressureKpa < 5.0f ? "近真空 · 罩外无声" : "电铃持续振动";
        CalloutBadge(dc, bellText, 316.0f, 26.0f, 148.0f, Wireframe3DApparatus.Teal());
        dc.DrawLine(390.0f, 50.0f, 390.0f, 82.0f, Wireframe3DApparatus.TealHidden(), 1.2f);
        AnchorDot(dc, 390.0f, 82.0f, Wireframe3DApparatus.Teal());

        // Analog wireframe vacuum pressure gauge on right
        dc.FillEllipse(582.0f, 168.0f, 34.0f, 34.0f, ParseUtil.ParseColor("#FFFEFDFB"));
        dc.StrokeEllipse(582.0f, 168.0f, 34.0f, 34.0f, Wireframe3DApparatus.Ink(), 1.6f);
        float pAng = (-130.0f + pNorm * 260.0f) * 0.01745329f;
        dc.DrawLine(582.0f, 168.0f, 582.0f + Math.Sinf(pAng) * 24.0f, 168.0f - Math.Cosf(pAng) * 24.0f, Wireframe3DApparatus.Crimson(), 2.0f);
        dc.DrawLine(582.0f, 202.0f, 582.0f, 270.0f, Wireframe3DApparatus.Ink(), 2.0f);
        dc.FillRoundedRect(544.0f, 208.0f, 76.0f, 22.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFF9F6F0"));
        dc.StrokeRoundedRect(544.0f, 208.0f, 76.0f, 22.0f, 5.0f, 5.0f, Wireframe3DApparatus.Teal(), 1.0f);
        dc.DrawText(LabPresetsCatalog.Fmt1(SoundPressureKpa) + " kPa", 544.0f, 212.0f, 76.0f, 16.0f, "Consolas", 10.2f, Wireframe3DApparatus.Teal(), HorizontalAlignment.Center, VerticalAlignment.Top);
        CalloutBadge(dc, "拖动调气压", 530.0f, 96.0f, 104.0f, Wireframe3DApparatus.Teal());

        dc.FillRoundedRect(230.0f, 386.0f, 380.0f, 28.0f, 14.0f, 14.0f, ParseUtil.ParseColor("#F4FEFDFB"));
        dc.StrokeRoundedRect(230.0f, 386.0f, 380.0f, 28.0f, 14.0f, 14.0f, Wireframe3DApparatus.CardBorder(), 1.1f);
        dc.DrawText("P = " + LabPresetsCatalog.Fmt1(SoundPressureKpa) + " kPa → " + LabPresetsCatalog.Fmt1(SoundDb) + " dB · 真空不传声",
            240.0f, 391.0f, 360.0f, 18.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FF1F252B"), HorizontalAlignment.Center, VerticalAlignment.Top);
    }

    private void RenderCh2Overlay(DrawingContext dc)
    {
        float cx = 420.0f;
        float cy = 330.0f;
        float r = 206.0f;
        float degToRad = 0.01745329f;
        float rotRad = MirrorRotDeg * degToRad;
        float incRad = (IncidentDeg - MirrorRotDeg) * degToRad; // angle left of vertical normal
        float refRad = (IncidentDeg + MirrorRotDeg) * degToRad; // angle right of vertical normal

        // 3D Wireframe mirror slab rotated by MirrorRotDeg + left fixed & right folding paperboards
        dc.PushTransform(cx, cy, 1.0f, 1.0f, MirrorRotDeg);
        Wireframe3DApparatus.DrawWireBox3D(dc, -88.0f, 0.0f, 176.0f, 12.0f, 26.0f,
            ParseUtil.ParseColor("#FFE2F4F7"), ParseUtil.ParseColor("#FFCBEBF2"), ParseUtil.ParseColor("#FFA8D0DA"),
            Wireframe3DApparatus.Teal(), Wireframe3DApparatus.TealHidden());
        dc.PopTransform();

        // Vertical glowing cyan dashed normal line (0 deg)
        float nx = cx + Math.Sinf(rotRad) * (r + 22.0f);
        float ny = cy - Math.Cosf(rotRad) * (r + 22.0f);
        DrawDashedLine(dc, cx, cy, nx, ny, Wireframe3DApparatus.Teal(), 2.0f);
        CalloutBadge(dc, "法线 (0°)", nx - 44.0f, ny - 28.0f, 88.0f, Wireframe3DApparatus.Teal());

        // Foldable 3D wireframe paperboards (left fixed, right foreshortened by cos(FoldDeg))
        float foldCos = Math.Cosf(FoldDeg * degToRad);
        float foldSin = Math.Sinf(FoldDeg * degToRad);
        float leafW = 196.0f * (0.28f + 0.72f * foldCos);
        float skewY = foldSin * 28.0f;
        Wireframe3DApparatus.DrawWirePlane3D(dc, cx - 202.0f, 328.0f, cx - 2.0f, 328.0f, 210.0f, -6.0f, -5.0f,
            ParseUtil.ParseColor("#38FAF6EE"), Wireframe3DApparatus.Teal());
        Wireframe3DApparatus.DrawWirePlane3D(dc, cx, 328.0f, cx + leafW, 328.0f - skewY * 0.35f, 210.0f, 6.0f, -5.0f,
            ParseUtil.ParseColor("#44DCEEF4"), Wireframe3DApparatus.Teal());
        // Cyan circular drag handle on right paperboard leaf
        float hdlX = cx + leafW * 0.78f;
        float hdlY = 175.0f + skewY * 0.5f;
        dc.FillEllipse(hdlX, hdlY, 11.0f, 11.0f, ParseUtil.ParseColor("#3838D9F5"));
        dc.FillEllipse(hdlX, hdlY, 6.0f, 6.0f, ParseUtil.ParseColor("#FF38D9F5"));
        dc.FillEllipse(hdlX, hdlY, 2.5f, 2.5f, ParseUtil.ParseColor("#FFFFFFFF"));
        CalloutBadge(dc, FoldDeg > 4.0f ? ("右板折转 θ = " + LabPresetsCatalog.Fmt1(FoldDeg) + "°") : "拖柄折转纸板", 564.0f, 64.0f, 148.0f, ParseUtil.ParseColor("#FF38D9F5"));

        // Incident Laser Beam (from rail-mounted laser nozzle to mirror incidence point)
        float incWorld = (-90.0f - IncidentDeg + MirrorRotDeg) * degToRad;
        float ix = cx + Math.Cosf(incWorld) * 196.0f;
        float iy = cy + Math.Sinf(incWorld) * 196.0f;
        DrawLaserBeam(dc, ix, iy, cx, cy);
        // Animated traveling photon wavelets along incident beam
        int ip = 0;
        while (ip < 3)
        {
            DrawPhotonPulse(dc, ix, iy, cx, cy, Frac01(AnimTime * 1.15f + (float)ip * 0.333f),
                ParseUtil.ParseColor("#66FF4F42"), ParseUtil.ParseColor("#FFFFFFFF"), 3.6f);
            ip = ip + 1;
        }
        // Subtle expanding ripple at mirror incidence point
        float flarePh = Frac01(AnimTime * 1.4f);
        dc.PushOpacity((1.0f - flarePh) * 0.55f);
        dc.StrokeEllipse(cx, cy, 5.0f + flarePh * 18.0f, 2.0f + flarePh * 7.0f, ParseUtil.ParseColor("#FFFFB65E"), 1.5f);
        dc.PopOpacity();
        CalloutBadge(dc, "入射光线 i = " + LabPresetsCatalog.Fmt1(IncidentDeg) + "°", 118.0f, 134.0f, 134.0f, ParseUtil.ParseColor("#FFFF574A"));

        // Reflected Laser Beam (visible on right board ONLY when coplanar FoldDeg < 6 deg!)
        float refWorld = (-90.0f + IncidentDeg + MirrorRotDeg) * degToRad;
        float rx = cx + Math.Cosf(refWorld) * 212.0f;
        float ry = cy + Math.Sinf(refWorld) * 212.0f;
        if (FoldDeg < 6.0f)
        {
            DrawLaserBeam(dc, cx, cy, rx, ry);
            int rp = 0;
            while (rp < 3)
            {
                DrawPhotonPulse(dc, cx, cy, rx, ry, Frac01(AnimTime * 1.15f + (float)rp * 0.333f),
                    ParseUtil.ParseColor("#6638D9F5"), ParseUtil.ParseColor("#FFEFFFFF"), 3.6f);
                rp = rp + 1;
            }
            CalloutBadge(dc, "反射光线 r = " + LabPresetsCatalog.Fmt1(IncidentDeg) + "°", 564.0f, 134.0f, 134.0f, ParseUtil.ParseColor("#FF38D9F5"));
        }
        else
        {
            // Faint dashed ghost showing ray still exists in space off the folded board
            DrawDashedLine(dc, cx, cy, rx, ry, ParseUtil.ParseColor("#55FF574A"), 1.6f);
            DrawPhotonPulse(dc, cx, cy, rx, ry, Frac01(AnimTime * 0.90f),
                ParseUtil.ParseColor("#33FF574A"), ParseUtil.ParseColor("#AAFFD0C8"), 2.8f);
            CalloutBadge(dc, "板上反射光迹消失 (非共面)", 548.0f, 218.0f, 184.0f, ParseUtil.ParseColor("#FFFFB65E"));
        }

        // Angle sector arcs (i left in red, r right in cyan)
        int step = 0;
        float arcR = 72.0f;
        float prevLX = cx; float prevLY = cy - arcR;
        float prevRX = cx; float prevRY = cy - arcR;
        while (step <= 12)
        {
            float f = (float)step / 12.0f;
            float aL = (MirrorRotDeg - IncidentDeg * f) * degToRad;
            float aR = (MirrorRotDeg + IncidentDeg * f) * degToRad;
            float lx = cx + Math.Sinf(aL) * arcR;
            float ly = cy - Math.Cosf(aL) * arcR;
            float rrx = cx + Math.Sinf(aR) * arcR;
            float rry = cy - Math.Cosf(aR) * arcR;
            if (step > 0)
            {
                dc.DrawLine(prevLX, prevLY, lx, ly, ParseUtil.ParseColor("#FFFF574A"), 2.2f);
                if (FoldDeg < 6.0f) { dc.DrawLine(prevRX, prevRY, rrx, rry, ParseUtil.ParseColor("#FF38D9F5"), 2.2f); }
            }
            prevLX = lx; prevLY = ly; prevRX = rrx; prevRY = rry;
            step = step + 1;
        }

        // Bottom takeaway pill (warm-paper aligned)
        dc.FillRoundedRect(240.0f, 392.0f, 360.0f, 28.0f, 14.0f, 14.0f, ParseUtil.ParseColor("#F4FEFDFB"));
        dc.StrokeRoundedRect(240.0f, 392.0f, 360.0f, 28.0f, 14.0f, 14.0f, Wireframe3DApparatus.CardBorder(), 1.1f);
        dc.DrawText("拖动激光或纸板 · i = r = " + LabPresetsCatalog.Fmt1(IncidentDeg) + "°",
            250.0f, 397.0f, 340.0f, 18.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FF1F252B"), HorizontalAlignment.Center, VerticalAlignment.Top);
    }

    private void RenderCh3Overlay(DrawingContext dc)
    {
        float lensX = 420.0f;
        float axisY = 210.0f;
        float pxPerCm = 9.2f;
        float objX = lensX - ObjectCm * pxPerCm;
        float tipY = axisY - 46.0f;
        float screenX = lensX + ScreenCm * pxPerCm;
        float denom = ObjectCm - FocalCm;
        bool isAtFocus = Math.Absf(denom) <= 0.25f;
        bool isReal = denom > 0.25f;
        float imgDistCm = isAtFocus ? 999.0f : (ObjectCm * FocalCm) / denom;
        float mag = isAtFocus ? 0.0f : (-imgDistCm / ObjectCm);
        float imgX = lensX + imgDistCm * pxPerCm;
        float imgTipY = axisY - 46.0f * mag;

        // 3D Wireframe Optical Bench Rail + Pedestals + Candle + Convex Lens + Screen
        Wireframe3DApparatus.DrawWireBox3D(dc, 36.0f, 342.0f, 768.0f, 14.0f, 28.0f,
            Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(),
            Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        // Candle on 3D holder
        Wireframe3DApparatus.DrawWireBox3D(dc, objX - 16.0f, 326.0f, 32.0f, 16.0f, 12.0f,
            Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(),
            Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        Wireframe3DApparatus.DrawWireCylinder3D(dc, objX, axisY - 12.0f, 6.5f, 2.5f, 326.0f - (axisY - 12.0f), 0.0f, 0u,
            ParseUtil.ParseColor("#FFF4E4CA"), Wireframe3DApparatus.Amber(), Wireframe3DApparatus.HiddenInk());
        Wireframe3DApparatus.DrawFlame3D(dc, objX, axisY - 16.0f, 0.92f, ParseUtil.ParseColor("#FFEFA038"), ParseUtil.ParseColor("#FFFFF3B0"), AnimTime);
        // 3D Wireframe Biconvex Lens & mount
        Wireframe3DApparatus.DrawWireBox3D(dc, lensX - 18.0f, 324.0f, 36.0f, 18.0f, 14.0f,
            Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(),
            Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        dc.FillEllipse(lensX, axisY, 17.0f, 92.0f, ParseUtil.ParseColor("#2E5CA8D4"));
        dc.StrokeEllipse(lensX, axisY, 17.0f, 92.0f, Wireframe3DApparatus.Teal(), 1.9f);
        dc.StrokeEllipse(lensX, axisY, 5.5f, 92.0f, Wireframe3DApparatus.TealHidden(), 1.0f);
        dc.DrawLine(lensX - 17.0f, axisY, lensX + 17.0f, axisY, Wireframe3DApparatus.TealHidden(), 0.9f);
        dc.DrawLine(lensX, axisY + 92.0f, lensX, 324.0f, Wireframe3DApparatus.Ink(), 3.2f);
        // Optional upper-half black paper occluder
        if (BlockUpper)
        {
            Wireframe3DApparatus.DrawWireBox3D(dc, lensX - 36.0f, axisY - 94.0f, 14.0f, 94.0f, 14.0f,
                ParseUtil.ParseColor("#DD2D353E"), ParseUtil.ParseColor("#DD4A545E"), ParseUtil.ParseColor("#DD1E242B"),
                Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        }
        // 3D Wireframe Projection Screen
        Wireframe3DApparatus.DrawWireBox3D(dc, screenX - 14.0f, 326.0f, 28.0f, 16.0f, 14.0f,
            Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(),
            Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        Wireframe3DApparatus.DrawWirePlane3D(dc, screenX - 4.0f, 326.0f, screenX + 4.0f, 326.0f, 210.0f, 22.0f, -14.0f,
            ParseUtil.ParseColor("#88FEFDFB"), Wireframe3DApparatus.Ink());

        // Principal optical axis
        DrawDashedLine(dc, 36.0f, axisY, 804.0f, axisY, ParseUtil.ParseColor("#665C6670"), 1.2f);

        // Metric ruler ticks & focal-zone brackets (0..80 cm)
        int cm = -40;
        while (cm <= 40)
        {
            float tx = lensX + (float)cm * pxPerCm;
            dc.DrawLine(tx, 356.0f, tx, 366.0f, ParseUtil.ParseColor("#FF5C6670"), 1.2f);
            dc.DrawText("" + (cm + 40), tx - 10.0f, 367.0f, 22.0f, 14.0f, "Consolas", 9.5f, ParseUtil.ParseColor("#FF5C6670"), HorizontalAlignment.Center, VerticalAlignment.Top);
            cm = cm + 10;
        }
        float fPx = FocalCm * pxPerCm;
        float x2FL = lensX - 2.0f * fPx;
        float xFL = lensX - fPx;
        float xFR = lensX + fPx;
        float x2FR = lensX + 2.0f * fPx;
        // Color-coded focal zone bars under ruler
        dc.DrawLine(52.0f, 392.0f, x2FL, 392.0f, ParseUtil.ParseColor("#FFA78BFA"), 2.4f);
        dc.DrawText("u > 2f", (52.0f + x2FL) * 0.5f - 22.0f, 396.0f, 44.0f, 14.0f, "Consolas", 9.5f, ParseUtil.ParseColor("#FFA78BFA"), HorizontalAlignment.Center, VerticalAlignment.Top);
        dc.DrawLine(x2FL, 392.0f, xFL, 392.0f, ParseUtil.ParseColor("#FFF59E38"), 2.4f);
        dc.DrawText("f<u<2f", (x2FL + xFL) * 0.5f - 24.0f, 396.0f, 48.0f, 14.0f, "Consolas", 9.5f, ParseUtil.ParseColor("#FFF59E38"), HorizontalAlignment.Center, VerticalAlignment.Top);
        dc.DrawLine(xFL, 392.0f, lensX, 392.0f, ParseUtil.ParseColor("#FFFF5447"), 2.4f);
        dc.DrawText("u < f", (xFL + lensX) * 0.5f - 20.0f, 396.0f, 40.0f, 14.0f, "Consolas", 9.5f, ParseUtil.ParseColor("#FFFF5447"), HorizontalAlignment.Center, VerticalAlignment.Top);

        // F / 2F markers
        dc.FillEllipse(x2FL, axisY, 4.0f, 4.0f, ParseUtil.ParseColor("#FFA78BFA"));
        dc.DrawText("2F", x2FL - 8.0f, axisY + 8.0f, 20.0f, 14.0f, "Consolas", 10.0f, ParseUtil.ParseColor("#FFA78BFA"));
        dc.FillEllipse(xFL, axisY, 4.0f, 4.0f, ParseUtil.ParseColor("#FFF59E38"));
        dc.DrawText("F", xFL - 5.0f, axisY + 8.0f, 16.0f, 14.0f, "Consolas", 10.0f, ParseUtil.ParseColor("#FFF59E38"));
        dc.FillEllipse(xFR, axisY, 4.0f, 4.0f, ParseUtil.ParseColor("#FF38D9F5"));
        dc.DrawText("F'", xFR - 5.0f, axisY + 8.0f, 16.0f, 14.0f, "Consolas", 10.0f, ParseUtil.ParseColor("#FF38D9F5"));
        dc.FillEllipse(x2FR, axisY, 4.0f, 4.0f, ParseUtil.ParseColor("#FF38D9F5"));
        dc.DrawText("2F'", x2FR - 10.0f, axisY + 8.0f, 24.0f, 14.0f, "Consolas", 10.0f, ParseUtil.ParseColor("#FF38D9F5"));

        // Dynamic Dual-Color Multi-Ray Optical Bundle (Violet & Amber)
        if (RayOverlayOn)
        {
            int rIdx = 0;
            while (rIdx < 9)
            {
                float frac = -0.82f + (1.64f * (float)rIdx) / 8.0f;
                float hitY = axisY + frac * 84.0f;
                bool blocked = BlockUpper && (hitY < axisY);
                uint col = (rIdx % 2 == 0) ? ParseUtil.ParseColor("#CCA78BFA") : ParseUtil.ParseColor("#CCF59E38");
                uint glow = (rIdx % 2 == 0) ? ParseUtil.ParseColor("#33A78BFA") : ParseUtil.ParseColor("#33F59E38");
                if (blocked)
                {
                    dc.DrawLine(objX, tipY, lensX - 38.0f, hitY, ParseUtil.ParseColor("#5594A3B8"), 1.2f);
                    float bp = Frac01(AnimTime * 0.92f + (float)rIdx * 0.14f);
                    DrawPhotonPulse(dc, objX, tipY, lensX - 38.0f, hitY, bp,
                        ParseUtil.ParseColor("#44FF5447"), ParseUtil.ParseColor("#CCFFD4CC"), 2.6f);
                    if (bp > 0.85f)
                    {
                        float sp = (bp - 0.85f) / 0.15f;
                        dc.PushOpacity((1.0f - sp) * 0.85f);
                        dc.StrokeEllipse(lensX - 38.0f, hitY, 3.0f + sp * 6.0f, 3.0f + sp * 6.0f, ParseUtil.ParseColor("#FFFF6A55"), 1.3f);
                        dc.PopOpacity();
                    }
                    dc.FillEllipse(lensX - 38.0f, hitY, 2.5f, 2.5f, ParseUtil.ParseColor("#FFFF5447"));
                }
                else
                {
                    dc.DrawLine(objX, tipY, lensX, hitY, glow, 4.0f);
                    dc.DrawLine(objX, tipY, lensX, hitY, col, 1.5f);
                    float p0 = Frac01(AnimTime * 0.95f + (float)rIdx * 0.11f);
                    DrawPhotonPulse(dc, objX, tipY, lensX, hitY, p0, glow, col, 2.8f);
                    if (isAtFocus)
                    {
                        float pSlope = 46.0f / fPx;
                        float endX = 760.0f;
                        float endY = hitY + pSlope * (endX - lensX);
                        dc.DrawLine(lensX, hitY, endX, endY, glow, 4.0f);
                        dc.DrawLine(lensX, hitY, endX, endY, col, 1.5f);
                        float pPar = Frac01(AnimTime * 0.92f + (float)rIdx * 0.11f + 0.45f);
                        DrawPhotonPulse(dc, lensX, hitY, endX, endY, pPar, glow, ParseUtil.ParseColor("#FFFFFFFF"), 2.6f);
                    }
                    else if (isReal)
                    {
                        float endX = screenX > imgX ? screenX : imgX;
                        if (endX > 790.0f) { endX = 790.0f; }
                        float tEnd = (imgX > lensX + 1.0f) ? ((endX - lensX) / (imgX - lensX)) : 1.0f;
                        float endY = hitY + (imgTipY - hitY) * tEnd;
                        dc.DrawLine(lensX, hitY, endX, endY, glow, 4.0f);
                        dc.DrawLine(lensX, hitY, endX, endY, col, 1.5f);
                        float p1 = Frac01(AnimTime * 0.95f + (float)rIdx * 0.11f + 0.50f);
                        DrawPhotonPulse(dc, lensX, hitY, endX, endY, p1, glow, ParseUtil.ParseColor("#FFFFFFFF"), 2.8f);
                    }
                    else if (!isAtFocus)
                    {
                        float slope = (hitY - imgTipY) / (lensX - imgX);
                        float endX = 760.0f;
                        float endY = hitY + slope * (endX - lensX);
                        dc.DrawLine(lensX, hitY, endX, endY, col, 1.5f);
                        float p2 = Frac01(AnimTime * 0.90f + (float)rIdx * 0.11f + 0.45f);
                        DrawPhotonPulse(dc, lensX, hitY, endX, endY, p2, glow, ParseUtil.ParseColor("#FFFFFFFF"), 2.6f);
                        DrawDashedLine(dc, lensX, hitY, imgX, imgTipY, ParseUtil.ParseColor("#8838D9F5"), 1.2f);
                    }
                }
                rIdx = rIdx + 1;
            }
        }

        if (BlockUpper)
        {
            CalloutBadge(dc, "黑纸遮挡上半部 (光线被截断50%)", 314.0f, 36.0f, 212.0f, ParseUtil.ParseColor("#FFFFB65E"));
        }
        else
        {
            CalloutBadge(dc, "点击透镜上方可插入黑纸遮挡片", 322.0f, 36.0f, 196.0f, ParseUtil.ParseColor("#FF38D9F5"));
        }

        // Bottom-right Circular Inset Magnifying Loupe showing complete inverted flame with defocus & 50% brightness!
        float lx = 746.0f;
        float ly = 330.0f;
        float lr = 52.0f;
        dc.FillEllipse(lx, ly + 3.0f, lr + 5.0f, lr + 5.0f, ParseUtil.ParseColor("#A0040A12"));
        dc.FillEllipse(lx, ly, lr + 4.0f, lr + 4.0f, _lensMetal);
        dc.FillEllipse(lx, ly, lr - 2.0f, lr - 2.0f, _lensGlass);
        if (isReal && !isAtFocus)
        {
            float defocus = Math.Clampf(Math.Absf(ScreenCm - imgDistCm) / 10.0f, 0.0f, 1.0f);
            float lum = BlockUpper ? 0.52f : 1.0f;
            float flScale = Math.Clampf(Math.Absf(mag) * 0.85f, 0.45f, 1.25f);
            float wobbleX = Math.Sinf(AnimTime * 9.2f) * 1.4f * flScale;
            float wobbleY = Math.Cosf(AnimTime * 11.4f) * 0.08f + 1.0f;
            dc.PushOpacity(lum);
            // Inverted candle wax body (pointing DOWN inside loupe to clearly prove inversion!)
            float bodyW = 9.0f * flScale;
            float bodyH = 22.0f * flScale;
            dc.FillRoundedRect(lx - bodyW * 0.5f, ly - bodyH - 2.0f, bodyW, bodyH, 3.0f, 3.0f, ParseUtil.ParseColor("#FFEFE7D4"));
            dc.DrawLine(lx, ly - 2.0f, lx, ly + 4.0f, ParseUtil.ParseColor("#FF4A3B31"), 1.6f);
            // Soft outer defocus halo grows with |ScreenCm - v|
            float haloR = (12.0f + defocus * 16.0f) * flScale;
            dc.FillEllipse(lx + wobbleX * 0.5f, ly + 12.0f, haloR * (1.0f + 0.05f * Math.Sinf(AnimTime * 7.5f)), haloR * 1.22f * wobbleY, ParseUtil.ParseColor("#55FF8C2B"));
            dc.FillEllipse(lx + wobbleX, ly + 13.0f, (6.5f + defocus * 7.0f) * flScale, (12.0f + defocus * 9.0f) * flScale * wobbleY, ParseUtil.ParseColor("#CCFFA63A"));
            dc.FillEllipse(lx + wobbleX * 0.6f, ly + 9.0f, (3.0f + defocus * 2.5f) * flScale, (6.0f + defocus * 3.5f) * flScale * wobbleY, ParseUtil.ParseColor("#FFFFF7D6"));
            dc.PopOpacity();
            dc.DrawText(BlockUpper ? "完整倒像 · 亮度50%" : "完整倒像 · 亮度100%", lx - 58.0f, ly + lr + 5.0f, 116.0f, 15.0f, "Droid Sans Fallback", 9.8f, ParseUtil.ParseColor("#FF38D9F5"), HorizontalAlignment.Center, VerticalAlignment.Top);
        }
        else if (isAtFocus)
        {
            dc.DrawText("不成像 (平行光)", lx - 48.0f, ly - 8.0f, 96.0f, 16.0f, "Droid Sans Fallback", 10.2f, ParseUtil.ParseColor("#FF38D9F5"), HorizontalAlignment.Center, VerticalAlignment.Top);
        }
        else
        {
            dc.DrawText("虚像不可承接", lx - 48.0f, ly - 8.0f, 96.0f, 16.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FFFFB65E"), HorizontalAlignment.Center, VerticalAlignment.Top);
        }
        dc.StrokeEllipse(lx, ly, lr - 2.0f, lr - 2.0f, ParseUtil.ParseColor("#9968D4F5"), 1.3f);
        if (ActiveHighlightId == "screen_preview_brightness" && HighlightAlpha > 0.05f)
        {
            dc.StrokeEllipse(lx, ly, lr + 7.0f, lr + 7.0f, ParseUtil.ParseColor("#FFFF9E38"), 3.2f);
        }
        else if (ActiveHighlightId == "lens_lower_rays" && HighlightAlpha > 0.05f)
        {
            dc.StrokeRoundedRect(lensX - 32.0f, axisY + 2.0f, 64.0f, 96.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFFF9E38"), 2.8f);
        }
        else if (ActiveHighlightId == "lens_diverging_rays" && HighlightAlpha > 0.05f)
        {
            dc.StrokeRoundedRect(lensX + 10.0f, 118.0f, 220.0f, 186.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FFFF9E38"), 2.6f);
        }
    }

    private void RenderCh4Overlay(DrawingContext dc)
    {
        uint cyan = Wireframe3DApparatus.Teal();
        uint amber = Wireframe3DApparatus.Amber();

        // Unified Cross-Disciplinary 3D Wireframe Thermal Rig (identical to Chemistry!)
        Wireframe3DApparatus.DrawMetalTray3D(dc, 118.0f, 344.0f, 224.0f, 46.0f);
        Wireframe3DApparatus.DrawRetortStand3D(dc, 134.0f, 362.0f, 64.0f, 128.0f, 228.0f);
        Wireframe3DApparatus.DrawAlcoholLamp3D(dc, 228.0f, 360.0f, 1.05f, HeaterOn, false, AnimTime);
        Wireframe3DApparatus.DrawBeaker3D(dc, 174.0f, 180.0f, 108.0f, 104.0f, 0.70f, ParseUtil.ParseColor("#5538BDF8"), Wireframe3DApparatus.Teal(), true);
        uint subCol = Substance == 0 ? ParseUtil.ParseColor("#669CE6F8") : (Substance == 1 ? ParseUtil.ParseColor("#66E8B060") : ParseUtil.ParseColor("#66D8A068"));
        Wireframe3DApparatus.DrawTestTube3D(dc, 214.0f, 126.0f, 28.0f, 138.0f, 0.52f, subCol, Wireframe3DApparatus.Ink(), false, false);
        float tHeat = Math.Clampf((TempC + 10.0f) / 80.0f, 0.06f, 1.0f);
        Wireframe3DApparatus.DrawThermometer3D(dc, 260.0f, 92.0f, 262.0f, tHeat, TempC);

        // Thermometer live temperature readout badge
        CalloutBadge(dc, "T = " + LabPresetsCatalog.Fmt1(TempC) + " °C", 296.0f, 90.0f, 108.0f, cyan);

        string flameLbl = HeaterOn ? "酒精灯 · 持续加热 (点击开关)" : "酒精灯 · 已熄火 (点击点燃)";
        CalloutBadge(dc, flameLbl, 106.0f, 408.0f, 196.0f, HeaterOn ? amber : Wireframe3DApparatus.Muted());

        // Physically grounded warm water-bath animation (stage_ch4.svg beaker x:168..290, y:176..286)
        float bpC = LabPresetsCatalog.ComputeBoilingPointC(Ch4PressureKpa);
        float pwrNorm = Math.Clampf(Ch4HeaterWatt / 150.0f, 0.25f, 1.65f);
        float bathTempC = HeaterOn ? Math.Clampf(52.0f + (Ch4TimeSec / 120.0f) * 34.0f * pwrNorm, 52.0f, bpC) : Math.Clampf(46.0f + TempC * 0.2f, 25.0f, bpC);
        bool bathBoiling = HeaterOn && (bathTempC >= bpC - 0.8f);
        float steamDensity = HeaterOn ? Math.Clampf((bathTempC - 42.0f) / 48.0f * (bathBoiling ? 1.0f : 0.72f), 0.16f, 0.96f) : 0.12f;

        // Rising heat-shimmer waves above spirit lamp flame (y: 288 -> 266)
        if (HeaterOn)
        {
            int hw = 0;
            while (hw < 4)
            {
                float hph = Frac01(AnimTime * (0.95f + 0.35f * pwrNorm) + (float)hw * 0.25f);
                float hx = 212.0f + (float)hw * 12.0f + Math.Sinf(AnimTime * 8.0f + (float)hw * 1.9f) * 4.5f;
                float hy = 304.0f - hph * 26.0f;
                float ha = (1.0f - hph) * 0.42f;
                if (ha > 0.04f)
                {
                    dc.PushOpacity(ha);
                    dc.DrawLine(hx - 4.0f, hy + 4.0f, hx + 4.0f, hy - 4.0f, amber, 1.6f);
                    dc.PopOpacity();
                }
                hw = hw + 1;
            }
        }

        // Water-bath bubbles (subcooled: tiny & shrinking on rise; boiling at low P: larger & growing + surface ripples!)
        if (HeaterOn)
        {
            int bCount = bathBoiling ? 14 : 9;
            float bSpd = bathBoiling ? 0.62f : (0.30f + 0.12f * pwrNorm);
            int bi = 0;
            while (bi < bCount)
            {
                float bsd = (float)bi + 3.0f;
                bool rightSide = (bi % 2 == 1);
                float lane = Frac01(bsd * 0.381966f + 0.12f);
                float bph = Frac01(AnimTime * bSpd * (0.74f + 0.52f * Frac01(bsd * 0.618f)) + Frac01(bsd * 0.29f));
                float travel = bathBoiling ? bph : (bph * 0.78f);
                float bx = (rightSide ? 252.0f : 172.0f) + lane * 32.0f + Math.Sinf(AnimTime * 4.2f + bsd * 2.1f) * (bathBoiling ? 3.2f : 1.8f);
                float by = 282.0f - travel * 102.0f;
                float br = bathBoiling ? (1.5f + travel * 3.8f) : (2.7f * (1.0f - travel * 0.80f));
                float ba = bathBoiling
                    ? Math.Clampf(0.85f * (travel < 0.90f ? 1.0f : (1.0f - travel) * 10.0f), 0.0f, 0.92f)
                    : Math.Clampf(0.68f * (1.0f - travel * 0.92f), 0.0f, 0.72f);
                if (br > 0.6f && ba > 0.04f)
                {
                    dc.PushOpacity(ba);
                    dc.FillEllipse(bx, by, br, br * 0.92f, ParseUtil.ParseColor("#4884DCF5"));
                    dc.StrokeEllipse(bx, by, br, br * 0.92f, ParseUtil.ParseColor("#D0E6F8FF"), 1.0f);
                    dc.PopOpacity();
                }
                if (bathBoiling && bph > 0.88f)
                {
                    float rp = (bph - 0.88f) / 0.12f;
                    dc.PushOpacity((1.0f - rp) * 0.65f);
                    dc.StrokeEllipse(bx, 176.0f, 2.0f + rp * 8.0f, (2.0f + rp * 8.0f) * 0.28f, ParseUtil.ParseColor("#CFEFFF"), 1.1f);
                    dc.PopOpacity();
                }
                bi = bi + 1;
            }
        }

        // Translucent curling steam/warm vapor wisps above water bath surface (gap above y=176)
        int sw = 0;
        while (sw < 8)
        {
            float ssd = (float)sw + 7.0f;
            float sph = Frac01(AnimTime * (bathBoiling ? 0.42f : 0.25f) * (0.85f + 0.3f * Frac01(ssd * 0.51f)) + (float)sw * 0.125f);
            float originX = (sw % 2 == 0) ? 188.0f : 270.0f;
            float sx = originX + Math.Sinf(sph * 5.0f + AnimTime * 1.6f + ssd) * (5.0f + sph * 16.0f);
            float sy = 166.0f - sph * (bathBoiling ? 82.0f : 52.0f);
            float srx = 8.0f + sph * (bathBoiling ? 20.0f : 14.0f);
            float sEnv = sph < 0.22f ? (sph / 0.22f) : (1.0f - (sph - 0.22f) / 0.78f);
            float sa = Math.Clampf(sEnv * steamDensity * 0.70f, 0.0f, 0.72f);
            if (sa > 0.03f)
            {
                dc.PushOpacity(sa);
                dc.FillEllipse(sx, sy, srx, srx * 0.76f, _mistPuff);
                dc.PopOpacity();
            }
            sw = sw + 1;
        }
        if (bathBoiling)
        {
            CalloutBadge(dc, "外浴低压沸腾 " + LabPresetsCatalog.Fmt1(bpC) + "°C", 136.0f, 24.0f, 152.0f, amber);
        }

        if (!MicroVisible) { return; }

        // Warm-paper 3D Wireframe Circular Microscopic Crystal-Lattice Magnifier (matches Chemistry MicroLens!)
        float lx = 602.0f;
        float ly = 212.0f;
        float lr = 136.0f;

        // Translucent zoom-cone beam connecting test tube crystal (238, 250) to magnifier
        dc.DrawLine(242.0f, 224.0f, lx - lr * 0.78f, ly - lr * 0.62f, Wireframe3DApparatus.Teal(), 1.2f);
        dc.DrawLine(242.0f, 254.0f, lx - lr * 0.78f, ly + lr * 0.62f, Wireframe3DApparatus.Teal(), 1.2f);

        // Clean warm-paper magnifier bezel (matches Chemistry MicroLens!)
        dc.FillEllipse(lx, ly + 5.0f, lr + 4.0f, lr + 4.0f, Wireframe3DApparatus.ShadowCol());
        dc.FillEllipse(lx, ly, lr, lr, ParseUtil.ParseColor("#FFEBF5FA"));
        dc.FillEllipse(lx + lr * 0.16f, ly + lr * 0.06f, lr * 0.66f, lr * 0.74f, ParseUtil.ParseColor("#3A74CBE8"));

        // Undulating liquid wave region on the right side of the magnifier
        float meltFrontX = lx + (0.5f - LatticeRatio) * lr * 1.35f;
        if (LatticeRatio > 0.05f)
        {
            float waveR = lr - 10.0f;
            float fillW = Math.Clampf((lx + waveR) - meltFrontX, 0.0f, waveR * 2.0f);
            if (fillW > 8.0f)
            {
                dc.FillRoundedRect(meltFrontX, ly - waveR * 0.62f, fillW * 0.86f, waveR * 1.24f, 18.0f, 18.0f, ParseUtil.ParseColor("#2238BDF8"));
            }
        }

        // Molecular Crystal Lattice -> Free-Floating Liquid Particles
        float vibAmp = 1.6f + Math.Clampf((TempC + 10.0f) / 70.0f, 0.0f, 1.0f) * 2.8f;
        int row = 0;
        while (row < 7)
        {
            int col = 0;
            while (col < 8)
            {
                float bx = ((float)col - 3.5f) * 29.0f + (row % 2 == 0 ? 0.0f : 13.0f);
                float by = ((float)row - 3.0f) * 26.0f;
                bool loose = Substance == 2 || ((float)(col + 1) > (1.0f - LatticeRatio) * 8.0f);
                float jitterX = Math.Sinf(ThermalPhase * 5.0f + (float)(row * 3 + col * 5)) * vibAmp;
                float jitterY = Math.Cosf(ThermalPhase * 4.2f + (float)(row * 7 + col * 2)) * vibAmp;
                if (loose)
                {
                    bx = bx + Math.Sinf(ThermalPhase * 2.1f + (float)(row * 5 + col)) * 14.0f;
                    by = by + Math.Cosf(ThermalPhase * 1.7f + (float)(row + col * 4)) * 13.0f;
                }
                else
                {
                    bx = bx + jitterX;
                    by = by + jitterY;
                }
                float br = loose ? 9.5f : 12.2f;
                float lim = lr - br - 9.0f;
                if (bx * bx + by * by < lim * lim)
                {
                    // Draw crystal lattice bond lines between ordered neighbors
                    if (!loose && col < 7 && ((float)(col + 2) <= (1.0f - LatticeRatio) * 8.0f))
                    {
                        dc.DrawLine(lx + bx, ly + by, lx + bx + 29.0f, ly + by, ParseUtil.ParseColor("#4480D8F5"), 1.3f);
                    }
                    dc.FillEllipse(lx + bx, ly + by + 2.0f, br + 0.8f, br + 0.8f, ParseUtil.ParseColor("#8806101B"));
                    dc.FillEllipse(lx + bx, ly + by, br, br, loose ? _beadLoose : _beadSolid);
                }
                col = col + 1;
            }
            row = row + 1;
        }

        // Pulsing orange heat-absorption arrows breaking lattice bonds during melting plateau
        if (HeaterOn && Substance != 2 && LatticeRatio > 0.05f && LatticeRatio < 0.95f)
        {
            int k = -1;
            while (k <= 1)
            {
                float ay = ly + (float)k * 42.0f;
                float pulse = Math.Sinf(ThermalPhase * 4.0f + (float)k) * 5.0f;
                float tail = meltFrontX + 32.0f + pulse;
                float head = meltFrontX - 10.0f + pulse;
                dc.DrawLine(tail, ay, head, ay, ParseUtil.ParseColor("#66FF9E38"), 6.0f);
                dc.DrawLine(tail, ay, head, ay, amber, 2.4f);
                dc.DrawLine(head, ay, head + 8.0f, ay - 5.0f, amber, 2.2f);
                dc.DrawLine(head, ay, head + 8.0f, ay + 5.0f, amber, 2.2f);
                k = k + 1;
            }
        }

        // Specular glass highlight on magnifier
        dc.FillEllipse(lx - lr * 0.36f, ly - lr * 0.66f, lr * 0.28f, lr * 0.06f, ParseUtil.ParseColor("#55E8FAFF"));
        dc.StrokeEllipse(lx, ly, lr - 3.0f, lr - 3.0f, ParseUtil.ParseColor("#9968D4F5"), 1.5f);
        if (ActiveHighlightId == "lattice_potential_bar" && HighlightAlpha > 0.05f)
        {
            dc.StrokeEllipse(lx, ly, lr + 11.0f, lr + 11.0f, amber, 3.2f);
        }
        string microTitle = Substance == 2
            ? "石蜡微观透视 · 无固定晶格"
            : (!HeaterOn ? "微观晶格透视 · 熄火拆解停滞" : (LatticeRatio > 0.0f && LatticeRatio < 1.0f ? "微观晶格透视 · 吸热拆解中" : "微观晶格透视"));
        CalloutBadge(dc, microTitle, lx - 104.0f, ly + lr + 14.0f, 208.0f, cyan);
    }

    private void RenderCh5Overlay(DrawingContext dc)
    {
        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint amber = ParseUtil.ParseColor("#FFF59E38");
        float rad = InclineDeg * 0.01745329f;
        float cosA = Math.Cosf(rad);
        float sinA = Math.Sinf(rad);

        // Pivot is bottom-right hinge (740, 344). Cart moves along local X from -584 (0m) to -136 (25m).
        // Standard 2D clockwise rotation by +InclineDeg (elevating left end):
        //   x' = px + lx*cos - ly*sin,  y' = py + lx*sin + ly*cos
        float localX = -584.0f + Math.Clampf(CartNorm, 0.0f, 1.0f) * 448.0f;
        float localY = -44.0f;
        float cartX = 740.0f + localX * cosA - localY * sinA;
        float cartY = 344.0f + localX * sinA + localY * cosA;

        // 3D Wireframe Inclined Ramp + Wedge Support + Photogates A/B/C + Wheeled Dynamics Cart
        float xStart = 740.0f + (-584.0f) * cosA;
        float yStart = 344.0f + (-584.0f) * sinA;
        float xEnd = 740.0f + (-136.0f) * cosA;
        float yEnd = 344.0f + (-136.0f) * sinA;
        // Support wedge block on left
        Wireframe3DApparatus.DrawWireBox3D(dc, xStart - 22.0f, yStart + 8.0f, 44.0f, Math.Maxf(14.0f, 344.0f - yStart), 20.0f,
            ParseUtil.ParseColor("#FFEADBC4"), ParseUtil.ParseColor("#FFF5EAD6"), ParseUtil.ParseColor("#FFD6C2A5"),
            Wireframe3DApparatus.Amber(), Wireframe3DApparatus.HiddenInk());
        // Tilted ramp rail (3D thick wireframe beam)
        dc.PushTransform(740.0f, 344.0f, 1.0f, 1.0f, InclineDeg);
        Wireframe3DApparatus.DrawWireBox3D(dc, -616.0f, -14.0f, 512.0f, 16.0f, 26.0f,
            Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(),
            Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        // 3 photogates along the rail
        int pg = 0;
        while (pg < 3)
        {
            float pxGate = -584.0f + (float)pg * 224.0f;
            Wireframe3DApparatus.DrawWireBox3D(dc, pxGate - 5.0f, -110.0f, 10.0f, 96.0f, 14.0f,
                ParseUtil.ParseColor("#331D9CB5"), ParseUtil.ParseColor("#221D9CB5"), ParseUtil.ParseColor("#441D9CB5"),
                Wireframe3DApparatus.Teal(), Wireframe3DApparatus.TealHidden());
            dc.DrawLine(pxGate, -92.0f, pxGate, -16.0f, Wireframe3DApparatus.Crimson(), 1.2f);
            pg = pg + 1;
        }
        // 3D Wireframe Wheeled Dynamics Cart
        float cLocalX = -584.0f + Math.Clampf(CartNorm, 0.0f, 1.0f) * 448.0f;
        Wireframe3DApparatus.DrawWireBox3D(dc, cLocalX - 30.0f, -52.0f, 60.0f, 26.0f, 20.0f,
            ParseUtil.ParseColor("#CCE2F4F7"), ParseUtil.ParseColor("#FFF4FAFC"), ParseUtil.ParseColor("#FFBBDCE6"),
            Wireframe3DApparatus.Teal(), Wireframe3DApparatus.TealHidden());
        Wireframe3DApparatus.DrawWireSphere3D(dc, cLocalX - 18.0f, -22.0f, 8.5f,
            Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        Wireframe3DApparatus.DrawWireSphere3D(dc, cLocalX + 18.0f, -22.0f, 8.5f,
            Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        dc.PopTransform();

        // Stroboscopic equal-time-interval trail along the track behind the cart (reveals accel vs uniform!)
        int si = 0;
        while (si < _ch5StrobeCount)
        {
            float sn = _ch5Strobes[si];
            if (sn < CartNorm - 0.015f)
            {
                float slx = -584.0f + sn * 448.0f;
                float stX = 740.0f + slx * cosA - (-26.0f) * sinA;
                float stY = 344.0f + slx * sinA + (-26.0f) * cosA;
                float fade = 0.22f + 0.45f * (float)(si + 1) / (float)(_ch5StrobeCount > 0 ? _ch5StrobeCount : 1);
                dc.PushOpacity(fade);
                dc.StrokeEllipse(stX, stY, 8.0f, 5.0f, cyan, 1.4f);
                dc.FillEllipse(stX, stY, 2.8f, 2.8f, ParseUtil.ParseColor("#FFEFFFFF"));
                dc.PopOpacity();
            }
            si = si + 1;
        }

        // Photogate trigger flash rings expanding when cart passes A (0.0), B (0.5), C (1.0)
        int gi = 0;
        while (gi < 3)
        {
            float gNorm = (float)gi * 0.5f;
            float dist = Math.Absf(CartNorm - gNorm);
            if (dist < 0.09f)
            {
                float flash = 1.0f - dist / 0.09f;
                float glx = -584.0f + gNorm * 448.0f;
                float gpx = 740.0f + glx * cosA - (-46.0f) * sinA;
                float gpy = 344.0f + glx * sinA + (-46.0f) * cosA;
                dc.PushOpacity(flash * 0.85f);
                dc.StrokeEllipse(gpx, gpy, 10.0f + (1.0f - flash) * 26.0f, 10.0f + (1.0f - flash) * 26.0f, amber, 2.4f);
                dc.FillEllipse(gpx, gpy, 6.0f, 6.0f, ParseUtil.ParseColor("#FFFFF4D0"));
                dc.PopOpacity();
            }
            gi = gi + 1;
        }

        // Left knob angle badge (clear of photogate A post)
        CalloutBadge(dc, InclineDeg > 0.2f ? ("倾角 " + LabPresetsCatalog.Fmt1(InclineDeg) + "°") : "水平 0.0°", 26.0f, 232.0f, 96.0f, cyan);

        // Glowing velocity vector arrow ABOVE cart (hidden when cart is stationary!)
        if (CartVelMs > 0.05f)
        {
            float arrLen = Math.Clampf(CartVelMs * 24.0f + 22.0f, 30.0f, 120.0f);
            float vx0 = cartX + sinA * 38.0f;
            float vy0 = cartY - cosA * 38.0f;
            float vx1 = vx0 + cosA * arrLen;
            float vy1 = vy0 + sinA * arrLen;
            dc.DrawLine(vx0, vy0, vx1, vy1, ParseUtil.ParseColor("#4438D9F5"), 7.0f);
            dc.DrawLine(vx0, vy0, vx1, vy1, cyan, 2.5f);
            dc.DrawLine(vx1, vy1, vx1 - cosA * 9.0f - sinA * 5.0f, vy1 - sinA * 9.0f + cosA * 5.0f, cyan, 2.2f);
            dc.DrawLine(vx1, vy1, vx1 - cosA * 9.0f + sinA * 5.0f, vy1 - sinA * 9.0f - cosA * 5.0f, cyan, 2.2f);
            CalloutBadge(dc, "v = " + LabPresetsCatalog.Fmt1(CartVelMs) + " m/s", vx0 - 48.0f, vy0 - 48.0f, 96.0f, cyan);
        }
        else
        {
            float badgeX = CartNorm > 0.78f ? (cartX - 114.0f) : (cartX - 48.0f);
            float badgeY = CartNorm > 0.78f ? (cartY - 62.0f) : (cartY - 68.0f);
            CalloutBadge(dc, "静止 v=0", badgeX, badgeY, 96.0f, amber);
        }

        // Photogate labels A / B / C rotated cleanly above the gates!
        float gaX = 740.0f + (-584.0f) * cosA - (-122.0f) * sinA;
        float gaY = 344.0f + (-584.0f) * sinA + (-122.0f) * cosA;
        float gbX = 740.0f + (-360.0f) * cosA - (-122.0f) * sinA;
        float gbY = 344.0f + (-360.0f) * sinA + (-122.0f) * cosA;
        float gcX = 740.0f + (-136.0f) * cosA - (-122.0f) * sinA;
        float gcY = 344.0f + (-136.0f) * sinA + (-122.0f) * cosA;
        dc.DrawText("A 0m", gaX - 30.0f, gaY - 12.0f, 60.0f, 15.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF5C6670"), HorizontalAlignment.Center, VerticalAlignment.Top);
        dc.DrawText("B 12.5m", gbX - 34.0f, gbY - 16.0f, 68.0f, 15.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF5C6670"), HorizontalAlignment.Center, VerticalAlignment.Top);
        dc.DrawText("C 25m", gcX - 30.0f, gcY - 12.0f, 60.0f, 15.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF5C6670"), HorizontalAlignment.Center, VerticalAlignment.Top);

        // Floating Warm Paper Digital Timer Panel (top-right, synced with Ch5MotionController!)
        float px = 524.0f;
        float py = 20.0f;
        float pw = 290.0f;
        float ph = 98.0f;
        dc.FillRoundedRect(px, py + 4.0f, pw, ph, 10.0f, 10.0f, ParseUtil.ParseColor("#18201E1A"));
        dc.FillRoundedRect(px, py, pw, ph, 10.0f, 10.0f, ParseUtil.ParseColor("#F5FCFBF7"));
        dc.StrokeRoundedRect(px, py, pw, ph, 10.0f, 10.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.4f);
        dc.DrawText("光电门计时 (25m)", px + 12.0f, py + 8.0f, pw - 24.0f, 16.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF5C6670"));
        dc.FillRoundedRect(px + 10.0f, py + 28.0f, pw - 20.0f, 60.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFF9F6F0"));
        dc.StrokeRoundedRect(px + 10.0f, py + 28.0f, pw - 20.0f, 60.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFE4DDD0"), 1.0f);

        string t1Str = TimerT1 > 0.0f ? (LabPresetsCatalog.Fmt1(TimerT1) + " s") : "--";
        string t2Str = TimerT2 > 0.0f ? (LabPresetsCatalog.Fmt1(TimerT2) + " s") : "--";
        string ttStr = TimerTotal > 0.0f ? (LabPresetsCatalog.Fmt1(TimerTotal) + " s") : "--";
        dc.DrawText("t1", px + 22.0f, py + 34.0f, 36.0f, 14.0f, "Consolas", 10.5f, ParseUtil.ParseColor("#FF5C6670"));
        dc.DrawText(t1Str, px + 16.0f, py + 52.0f, 78.0f, 24.0f, "Consolas", 17.0f, ParseUtil.ParseColor("#FF157A8E"));
        dc.DrawText("t2", px + 108.0f, py + 34.0f, 36.0f, 14.0f, "Consolas", 10.5f, ParseUtil.ParseColor("#FF5C6670"));
        dc.DrawText(t2Str, px + 102.0f, py + 52.0f, 78.0f, 24.0f, "Consolas", 17.0f, ParseUtil.ParseColor("#FF157A8E"));
        dc.DrawLine(px + 190.0f, py + 34.0f, px + 190.0f, py + 82.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.2f);
        dc.DrawText("t总", px + 202.0f, py + 34.0f, 36.0f, 14.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF5C6670"));
        dc.DrawText(ttStr, px + 196.0f, py + 52.0f, 82.0f, 24.0f, "Consolas", 17.0f, ParseUtil.ParseColor("#FF1F252B"));

        // Bottom 3-Column Stage Comparison Card
        float cy = 388.0f;
        dc.FillRoundedRect(54.0f, cy, 732.0f, 36.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#F5FCFBF7"));
        dc.StrokeRoundedRect(54.0f, cy, 732.0f, 36.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.1f);
        if (TimerTotal > 0.0f)
        {
            dc.DrawText("v1 = " + LabPresetsCatalog.Fmt1(V1Ms) + " m/s", 80.0f, cy + 9.0f, 160.0f, 18.0f, "Droid Sans Fallback", 12.0f, ParseUtil.ParseColor("#FF157A8E"));
            dc.DrawText("v2 = " + LabPresetsCatalog.Fmt1(V2Ms) + " m/s", 296.0f, cy + 9.0f, 160.0f, 18.0f, "Droid Sans Fallback", 12.0f, ParseUtil.ParseColor("#FF9A5A12"));
            string rel = Math.Absf(V1Ms - V2Ms) > 0.1f ? " ≠ (v1+v2)/2" : " (匀速)";
            dc.DrawText("v均 = " + LabPresetsCatalog.Fmt1(VAvgMs) + " m/s" + rel, 504.0f, cy + 9.0f, 260.0f, 18.0f, "Droid Sans Fallback", 12.0f, ParseUtil.ParseColor("#FF0F8B6C"));
        }
        else
        {
            dc.DrawText("拖动小车或切换模式，观察右侧双图", 90.0f, cy + 9.0f, 660.0f, 18.0f, "Droid Sans Fallback", 12.0f, ParseUtil.ParseColor("#FF0F8B6C"), HorizontalAlignment.Center, VerticalAlignment.Top);
        }
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 840.0f;
        float h = this.ActualHeight > 160.0f ? this.ActualHeight : 440.0f;
        float sc = StageScale(w, h);
        float ox = StageOffX(w, h);
        float oy = StageOffY(w, h);

        dc.PushTransform(ox, oy, sc, sc, 0.0f);
        if (Chapter == 1) { RenderCh1Overlay(dc); }
        else if (Chapter == 2) { RenderCh2Overlay(dc); }
        else if (Chapter == 3) { RenderCh3Overlay(dc); }
        else if (Chapter == 4) { RenderCh4Overlay(dc); }
        else { RenderCh5Overlay(dc); }
        dc.PopTransform();
    }
}
