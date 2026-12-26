module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// ============================================================================
// Chapter 4 Canvas: Thermal Phase Change (Crystal Melt / Double Cup / White Gas)
// Unified dark blueprint stage + deterministic 60fps boiling, bubble, steam,
// flame, heat-flux, and microscopic condensation animations.
// ============================================================================
public class StudioThermalPhaseCanvas : CustomDrawElement
{
    private BenchMaterials _materials = new BenchMaterials();
    public int SubMode { get; set; } = 0; // 0=CrystalMelt, 1=DoubleCup, 2=WhiteGas
    public int Substance { get; set; } = 0; // 0=Ice(0C), 1=Hypo(48C), 2=Paraffin
    public float TempC { get; set; } = 0.0f;
    public float LatticeRatio { get; set; } = 0.5f;
    public bool HeaterOn { get; set; } = true;
    public float PressureKpa { get; set; } = 101.3f;
    public bool InnerBoiling { get; set; } = false;
    public int WhiteGasScene { get; set; } = 0; // 0=Kettle, 1=Popsicle
    public int MagnifierZone { get; set; } = 0; // 0=ZoneA(gap), 1=ZoneB(cloud)
    public float AnimTime { get; set; } = 0.0f;
    public string ActiveHighlightId { get; set; } = "";

    public Action<int> OnZoneSelected;
    public Action OnPressureToggle;

    private uint _colWaterDeep = 0u;
    private uint _colWaterTop = 0u;
    private uint _colSteam = 0u;
    private uint _colSteamWarm = 0u;
    private uint _colBubbleRim = 0u;
    private uint _colBubbleCore = 0u;
    private uint _colGlint = 0u;
    private uint _colCyan = 0u;
    private uint _colAmber = 0u;
    private uint _colTeal = 0u;
    private uint _colFlameOuter = 0u;
    private uint _colFlameInner = 0u;
    private uint _colFlameCore = 0u;
    private uint _colHalo = 0u;
    private uint _colInk = 0u;
    private uint _colMuted = 0u;
    private uint _colCardBg = 0u;
    private uint _colCardBorder = 0u;
    private RadialGradientBrush _beadSolid;
    private RadialGradientBrush _beadLoose;
    private RadialGradientBrush _lensGlass;
    private LinearGradientBrush _lensMetal;
    private RadialGradientBrush _mistPuff;
    private RadialGradientBrush _dropletGlow;

    public StudioThermalPhaseCanvas() : base()
    {
        this.Focusable = true;
        _colWaterDeep = ParseUtil.ParseColor("#5A1278A8");
        _colWaterTop = ParseUtil.ParseColor("#4238BDF8");
        _colSteam = ParseUtil.ParseColor("#CBE6F6FF");
        _colSteamWarm = ParseUtil.ParseColor("#88A9DCEB");
        _colBubbleRim = ParseUtil.ParseColor("#C8D8F7FF");
        _colBubbleCore = ParseUtil.ParseColor("#4084DCF5");
        _colGlint = ParseUtil.ParseColor("#E6FFFFFF");
        _colCyan = ParseUtil.ParseColor("#FF38D9F5");
        _colAmber = ParseUtil.ParseColor("#FFF59E38");
        _colTeal = ParseUtil.ParseColor("#FF2DD4BF");
        _colFlameOuter = ParseUtil.ParseColor("#E8FF7B24");
        _colFlameInner = ParseUtil.ParseColor("#FFF5C84B");
        _colFlameCore = ParseUtil.ParseColor("#E65CD2FF");
        _colHalo = ParseUtil.ParseColor("#42FF8C2B");
        _colInk = ParseUtil.ParseColor("#FFE4F4FC");
        _colMuted = ParseUtil.ParseColor("#FF8DA6BC");
        _colCardBg = ParseUtil.ParseColor("#DF0E1A28");
        _colCardBorder = ParseUtil.ParseColor("#FF29425A");

        _beadSolid = new RadialGradientBrush(0.46f, 0.46f, 0.30f, 0.27f, 0.70f, 0.70f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FFE3F7FB"), 0.0f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FFABDCE9"), 0.21f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FF579AB6"), 0.57f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FF265574"), 0.92f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FF285171"), 1.0f);

        _beadLoose = new RadialGradientBrush(0.48f, 0.46f, 0.30f, 0.26f, 0.71f, 0.71f);
        _beadLoose.AddStop(ParseUtil.ParseColor("#FFD3F1F9"), 0.0f);
        _beadLoose.AddStop(ParseUtil.ParseColor("#FF83C3DB"), 0.30f);
        _beadLoose.AddStop(ParseUtil.ParseColor("#FF3E789C"), 0.71f);
        _beadLoose.AddStop(ParseUtil.ParseColor("#FF24435E"), 1.0f);

        _lensGlass = new RadialGradientBrush(0.50f, 0.44f, 0.32f, 0.30f, 0.70f, 0.70f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF305A75"), 0.0f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF18344B"), 0.55f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF0A1724"), 1.0f);

        _lensMetal = new LinearGradientBrush(0.18f, 0.05f, 0.85f, 0.94f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FFF6FAFD"), 0.0f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FF9DB0BE"), 0.28f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FF4B6276"), 0.59f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FFD1E4EB"), 0.91f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FF788D9E"), 1.0f);

        _mistPuff = new RadialGradientBrush(0.50f, 0.50f, 0.48f, 0.48f, 0.50f, 0.50f);
        _mistPuff.AddStop(ParseUtil.ParseColor("#FFE8F6FF"), 0.0f);
        _mistPuff.AddStop(ParseUtil.ParseColor("#88D4F0FA"), 0.50f);
        _mistPuff.AddStop(ParseUtil.ParseColor("#00A7D7EC"), 1.0f);

        _dropletGlow = new RadialGradientBrush(0.50f, 0.50f, 0.48f, 0.48f, 0.50f, 0.50f);
        _dropletGlow.AddStop(ParseUtil.ParseColor("#88A8EEFF"), 0.0f);
        _dropletGlow.AddStop(ParseUtil.ParseColor("#2E38BDF8"), 0.60f);
        _dropletGlow.AddStop(ParseUtil.ParseColor("#0038BDF8"), 1.0f);
    }

    public override string GetTypeName()
    {
        return "StudioThermalPhaseCanvas";
    }

    public void SetCh4State(int subMode, int substance, float tempC, float latticeRatio, bool heaterOn, float pressureKpa, bool innerBoiling, int wgScene, int magZone, string hiId)
    {
        SubMode = subMode;
        Substance = substance;
        TempC = tempC;
        LatticeRatio = latticeRatio;
        HeaterOn = heaterOn;
        PressureKpa = pressureKpa;
        InnerBoiling = innerBoiling;
        WhiteGasScene = wgScene;
        MagnifierZone = magZone;
        ActiveHighlightId = hiId;
        InvalidateDraw();
    }

    public void SetAnimTime(float animTime)
    {
        AnimTime = animTime;
        InvalidateDraw();
    }

    private float Frac01(float x)
    {
        float y = x - (float)((int)x);
        if (y < 0.0f) { y = y + 1.0f; }
        return y;
    }

    private float Hash01(float n)
    {
        return Frac01(Math.Sinf(n * 12.9898f + 78.233f) * 43758.5453f);
    }

    private void CalloutBadge(DrawingContext dc, string text, float x, float y, float bw, uint accent)
    {
        dc.FillRoundedRect(x, y, bw, 23.0f, 6.0f, 6.0f, _colCardBg);
        dc.StrokeRoundedRect(x, y, bw, 23.0f, 6.0f, 6.0f, accent, 1.1f);
        dc.DrawText(text, x + 6.0f, y + 3.0f, bw - 12.0f, 17.0f, "Droid Sans Fallback", 10.8f, _colInk, HorizontalAlignment.Center, VerticalAlignment.Top);
    }

    private void DrawDashedLine(DrawingContext dc, float x1, float y1, float x2, float y2, uint col, float width)
    {
        float dx = x2 - x1;
        float dy = y2 - y1;
        float dist = Math.Sqrtf(dx * dx + dy * dy);
        if (dist < 2.0f) { return; }
        int segs = (int)(dist / 9.0f);
        if (segs < 2) { segs = 2; }
        if (segs > 28) { segs = 28; }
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

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 840.0f;
        float h = this.ActualHeight > 160.0f ? this.ActualHeight : 440.0f;
        float lx = e.X - this.LayoutX;
        float ly = e.Y - this.LayoutY;

        if (SubMode == 1)
        {
            // Click inner tube pressure badge / valve area to quick-toggle 101.3 <-> 58 kPa
            float cx = w * 0.34f;
            float outerH = Math.Clampf(h - 196.0f, 150.0f, 240.0f);
            float topY = Math.Clampf((h - outerH) * 0.44f, 66.0f, 128.0f);
            if (lx >= cx - 42.0f && lx <= cx + 240.0f && ly >= topY - 30.0f && ly <= topY + 28.0f)
            {
                var cbP = OnPressureToggle;
                if (cbP != null) { cbP(); }
                e.Handled = true;
            }
            return;
        }

        if (SubMode == 2)
        {
            float sx = w * 0.21f;
            float sy = h * 0.66f;
            int picked = -1;
            if (WhiteGasScene == 0)
            {
                if (lx >= sx + 26.0f && lx <= sx + 128.0f && ly >= sy - 58.0f && ly <= sy + 6.0f)
                {
                    picked = 0;
                }
                else if (lx >= sx + 30.0f && lx <= sx + 210.0f && ly >= sy - 205.0f && ly < sy - 58.0f)
                {
                    picked = 1;
                }
            }
            else
            {
                if (lx >= sx - 65.0f && lx <= sx + 75.0f && ly >= sy - 130.0f && ly <= sy - 10.0f)
                {
                    picked = 0;
                }
                else if (lx >= sx - 115.0f && lx <= sx + 115.0f && ly > sy - 10.0f && ly <= sy + 125.0f)
                {
                    picked = 1;
                }
            }
            if (picked >= 0)
            {
                MagnifierZone = picked;
                InvalidateDraw();
                var cbZ = OnZoneSelected;
                if (cbZ != null) { cbZ(picked); }
                e.Handled = true;
            }
        }
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 840.0f;
        float h = this.ActualHeight > 160.0f ? this.ActualHeight : 440.0f;

        BenchSurface.DrawBlueprint(dc, w, h);

        if (SubMode == 0)
        {
            RenderCrystalMelt(dc, w, h);
        }
        else if (SubMode == 1)
        {
            RenderDoubleCup(dc, w, h);
        }
        else
        {
            RenderWhiteGas(dc, w, h);
        }
    }

    // ==================== SHARED PROCEDURAL PHYSICS VFX ====================
    private void DrawBurnerFlame(DrawingContext dc, float cx, float baseY, float scale)
    {
        float f1 = 1.0f + Math.Sinf(AnimTime * 11.4f) * 0.09f;
        float f2 = 1.0f + Math.Cosf(AnimTime * 14.8f) * 0.11f;
        float sway = Math.Sinf(AnimTime * 7.6f) * 2.2f * scale;

        // Warm ambient halo
        dc.PushOpacity(0.55f + 0.18f * Math.Sinf(AnimTime * 9.2f));
        dc.FillEllipse(cx + sway * 0.5f, baseY - 14.0f * scale, 38.0f * scale * f1, 20.0f * scale * f2, _colHalo);
        dc.PopOpacity();

        // Outer amber flame tear
        dc.FillEllipse(cx + sway * 0.6f, baseY - 14.0f * scale * f2, 9.5f * scale * f1, 17.5f * scale * f2, _colFlameOuter);
        // Inner golden lobe
        dc.FillEllipse(cx + sway * 0.3f, baseY - 10.0f * scale * f2, 5.8f * scale * f1, 11.5f * scale * f2, _colFlameInner);
        // Base blue-white oxygen-rich core
        dc.FillEllipse(cx, baseY - 4.0f * scale, 4.2f * scale, 5.0f * scale, _colFlameCore);

        // Rising heat shimmer ribbons above flame
        int s = 0;
        while (s < 3)
        {
            float ph = Frac01(AnimTime * 0.95f + (float)s * 0.33f);
            float sy = baseY - 22.0f * scale - ph * 20.0f * scale;
            float sx = cx + ((float)s - 1.0f) * 14.0f * scale + Math.Sinf(AnimTime * 9.0f + (float)s * 2.1f) * 4.0f;
            float alpha = (1.0f - ph) * 0.36f;
            if (alpha > 0.03f)
            {
                dc.PushOpacity(alpha);
                dc.DrawLine(sx - 5.0f, sy + 4.0f, sx + 4.0f, sy - 4.0f, _colAmber, 1.5f);
                dc.PopOpacity();
            }
            s = s + 1;
        }
    }

    // isBoiling = true  -> bubbles grow as they rise & burst with surface ripples
    // isBoiling = false -> subcooled bubbles shrink & collapse before reaching meniscus
    private void DrawBubbleField(DrawingContext dc, float leftX, float topY, float regionW, float regionH,
                                 int count, float speed, bool isBoiling, float intensity, int seedOffset)
    {
        if (intensity <= 0.02f || regionW < 10.0f || regionH < 16.0f) { return; }
        int i = 0;
        while (i < count)
        {
            float seed = (float)(i + seedOffset);
            float lane = Frac01(seed * 0.381966f + 0.17f);
            float phase = Frac01(AnimTime * speed * (0.72f + 0.56f * Frac01(seed * 0.618f)) + Frac01(seed * 0.293f));
            float travel = isBoiling ? phase : (phase * 0.80f);
            float by = (topY + regionH - 4.0f) - travel * (regionH - 6.0f);
            float wobble = Math.Sinf(AnimTime * (4.0f + 1.4f * (float)(i % 3)) + seed * 1.9f) * (isBoiling ? 4.8f : 2.2f);
            float bx = leftX + 6.0f + lane * (regionW - 12.0f) + wobble;
            if (bx < leftX + 4.0f) { bx = leftX + 4.0f; }
            if (bx > leftX + regionW - 4.0f) { bx = leftX + regionW - 4.0f; }

            float r = isBoiling
                ? (1.9f + travel * 4.9f * (0.70f + 0.30f * intensity))
                : (3.2f * (1.0f - travel * 0.84f));
            float alpha = isBoiling
                ? Math.Clampf((0.42f + 0.52f * intensity) * (travel < 0.90f ? 1.0f : (1.0f - travel) * 10.0f), 0.0f, 0.95f)
                : Math.Clampf(intensity * (1.0f - travel * 0.95f) * 0.78f, 0.0f, 0.82f);

            if (r > 0.7f && alpha > 0.04f)
            {
                dc.PushOpacity(alpha);
                dc.FillEllipse(bx, by, r, r * 0.94f, _colBubbleCore);
                dc.StrokeEllipse(bx, by, r, r * 0.94f, _colBubbleRim, r > 3.5f ? 1.2f : 0.85f);
                if (r > 2.2f)
                {
                    dc.FillEllipse(bx - r * 0.32f, by - r * 0.32f, r * 0.28f, r * 0.24f, _colGlint);
                }
                dc.PopOpacity();
            }

            // Surface burst ripple ring when boiling bubble pops at meniscus
            if (isBoiling && phase > 0.88f)
            {
                float rp = (phase - 0.88f) / 0.12f;
                float rx = 2.0f + rp * 11.0f * (0.6f + 0.4f * intensity);
                float rAlpha = (1.0f - rp) * 0.70f * intensity;
                if (rAlpha > 0.04f)
                {
                    dc.PushOpacity(rAlpha);
                    dc.StrokeEllipse(bx, topY + 1.0f, rx, rx * 0.28f, _colBubbleRim, 1.3f);
                    dc.PopOpacity();
                }
            }
            i = i + 1;
        }
    }

    // Multi-layer curling translucent steam/mist plume with an authentic transparent vapor gap
    private void DrawSteamPlume(DrawingContext dc, float originX, float originY, float gapPx, float riseDist,
                                float dirX, float dirY, float spreadW, int puffCount, float speed, float density, int seedOffset)
    {
        if (density <= 0.02f) { return; }
        int i = 0;
        while (i < puffCount)
        {
            float seed = (float)(i + seedOffset);
            float ph = Frac01(AnimTime * speed * (0.82f + 0.34f * Frac01(seed * 0.47f)) + (float)i / (float)puffCount);
            float dist = gapPx + ph * riseDist;
            float curl = Math.Sinf(ph * 5.2f + AnimTime * 1.9f + seed * 1.37f) * (6.0f + ph * spreadW * 0.42f);
            float px = originX + dirX * dist + curl;
            float py = originY + dirY * dist;
            float rx = (10.0f + ph * spreadW * 0.52f) * (0.82f + 0.30f * Frac01(seed * 0.73f));
            float ry = rx * (dirY > 0.0f ? 0.68f : 0.78f);

            // Fade smoothly in right after the transparent A-zone gap, then dissipate at tail
            float env = ph < 0.22f ? (ph / 0.22f) : (1.0f - (ph - 0.22f) / 0.78f);
            float alpha = Math.Clampf(env * density * 0.76f, 0.0f, 0.78f);
            if (alpha > 0.02f)
            {
                dc.PushOpacity(alpha);
                dc.FillEllipse(px, py, rx, ry, _mistPuff);
                dc.PopOpacity();
            }
            i = i + 1;
        }
    }

    private void DrawHeatFluxStream(DrawingContext dc, float xFrom, float xTo, float y, bool active, float vigor, uint mutedCol)
    {
        float dir = xTo > xFrom ? 1.0f : -1.0f;
        float span = Math.Absf(xTo - xFrom);
        if (active)
        {
            dc.PushOpacity(0.32f + 0.22f * vigor);
            dc.DrawLine(xFrom, y, xTo, y, _colAmber, 6.0f);
            dc.PopOpacity();
            dc.DrawLine(xFrom, y, xTo, y, _colAmber, 2.0f);
            // Moving heat energy dots & arrowhead flowing inward
            int p = 0;
            while (p < 3)
            {
                float ph = Frac01(AnimTime * (0.9f + vigor * 1.1f) + (float)p * 0.333f);
                float px = xFrom + (xTo - xFrom) * ph;
                float a = Math.Sinf(ph * 3.14159f) * 0.95f;
                dc.PushOpacity(a);
                dc.FillEllipse(px, y, 3.6f, 3.6f, _colFlameInner);
                dc.PopOpacity();
                p = p + 1;
            }
            dc.DrawLine(xTo, y, xTo - dir * 8.0f, y - 5.0f, _colAmber, 2.1f);
            dc.DrawLine(xTo, y, xTo - dir * 8.0f, y + 5.0f, _colAmber, 2.1f);
        }
        else
        {
            float pulse = 0.45f + 0.30f * Math.Sinf(AnimTime * 3.2f);
            dc.PushOpacity(pulse);
            float mid = xFrom + dir * span * 0.55f;
            dc.DrawLine(xFrom, y, mid, y, mutedCol, 1.8f);
            // Blocked barrier bar (no net heat transfer)
            dc.DrawLine(mid, y - 9.0f, mid, y + 9.0f, mutedCol, 2.2f);
            dc.PopOpacity();
        }
    }

    // ==================== SUBMODE 0 (legacy fallback if ever shown) ====================
    private void Readout(DrawingContext dc, string value, float x, float y, float w, uint color)
    {
        dc.FillRoundedRect(x, y, w, 24.0f, 6.0f, 6.0f, _colCardBg);
        dc.StrokeRoundedRect(x, y, w, 24.0f, 6.0f, 6.0f, _colCardBorder, 1.0f);
        dc.DrawText(value, x + 7.0f, y + 4.0f, w - 12.0f, 19.0f, "Droid Sans Fallback", 12.0f, color);
    }

    private void LatticeBead(DrawingContext dc, float x, float y, float r, bool loose)
    {
        dc.FillEllipse(x, y + 1.8f, r + 0.9f, r + 0.9f, ParseUtil.ParseColor("#A00B1826"));
        if (loose) { dc.FillEllipse(x, y, r, r, _beadLoose); }
        else { dc.FillEllipse(x, y, r, r, _beadSolid); }
    }

    private void RenderCrystalMelt(DrawingContext dc, float w, float h)
    {
        string medium = Substance == 0 ? "冰" : (Substance == 1 ? "海波" : "石蜡");
        bool platform = Substance != 2 && LatticeRatio > 0.0f && LatticeRatio < 1.0f;
        dc.DrawText("水浴加热 · " + medium + (platform ? " · 固液共存" : ""), 15.0f, 10.0f,
            w - 30.0f, 21.0f, "Droid Sans Fallback", 14.0f, _colInk);
        float lr = Math.Clampf(h * 0.25f, 52.0f, 120.0f);
        float lx = w * 0.56f;
        float ly = h * 0.48f;
        dc.FillEllipse(lx, ly, lr + 7.0f, lr + 7.0f, _lensMetal);
        dc.FillEllipse(lx, ly, lr - 3.5f, lr - 3.5f, _lensGlass);
        int row = 0;
        while (row < 7)
        {
            int col = 0;
            while (col < 8)
            {
                float dx = ((float)col - 3.7f) * lr * 0.21f;
                float dy = ((float)row - 3.0f) * lr * 0.19f;
                bool loose = Substance == 2 || ((float)(col + 1) > (1.0f - LatticeRatio) * 8.0f);
                float bead = lr * (loose ? 0.077f : 0.104f);
                float lim = lr - bead - 7.0f;
                if (dx * dx + dy * dy < lim * lim)
                {
                    LatticeBead(dc, lx + dx, ly + dy, bead, loose);
                }
                col = col + 1;
            }
            row = row + 1;
        }
        Readout(dc, LabPresetsCatalog.Fmt1(TempC) + " °C", lx - 48.0f, ly + lr + 14.0f, 96.0f, _colInk);
    }

    // ==================== SUBMODE 1: DOUBLE-CUP BOILING & PRESSURE ====================
    private void RenderDoubleCup(DrawingContext dc, float w, float h)
    {
        dc.DrawText("双层套杯热流透视与气压沸腾台（沸腾条件：达到沸点 + 持续吸热 ΔT > 0）", 16.0f, 16.0f, w - 32.0f, 20.0f, "Droid Sans Fallback", 12.2f, _colInk);

        float bpC = LabPresetsCatalog.ComputeBoilingPointC(PressureKpa);
        float innerC = bpC < 100.0f ? bpC : 100.0f;
        float deltaT = 100.0f - innerC;
        float boilVigor = InnerBoiling ? Math.Clampf(deltaT / 18.0f, 0.30f, 1.0f) : 0.0f;

        float cx = w * 0.34f;
        float outerH = Math.Clampf(h - 196.0f, 150.0f, 240.0f);
        float topY = Math.Clampf((h - outerH) * 0.44f, 66.0f, 128.0f);
        float outerW = 212.0f;
        float outerLeft = cx - outerW * 0.5f;
        float waterTopY = topY + 26.0f;
        float waterH = outerH - 28.0f;
        float baseY = topY + outerH + 10.0f;

        // Ambient steam plumes rising off the boiling outer bath (with small transparent gap above meniscus)
        DrawSteamPlume(dc, cx - 64.0f, waterTopY, 10.0f, 76.0f, -0.06f, -1.0f, 38.0f, 8, 0.38f, 0.96f, 11);
        DrawSteamPlume(dc, cx + 64.0f, waterTopY, 10.0f, 76.0f, 0.06f, -1.0f, 38.0f, 8, 0.42f, 0.96f, 29);

        // Retort stand & tripod + wire gauze + spirit burner beneath outer beaker
        float standX = cx - 150.0f;
        _materials.Metal(dc, standX - 30.0f, baseY + 46.0f, 292.0f, 11.0f, 3.0f);
        BenchSurface.Post(dc, standX, topY - 26.0f, baseY + 47.0f);
        _materials.Metal(dc, standX - 4.0f, topY + 12.0f, 122.0f, 7.0f, 2.0f);
        BenchSurface.Bolt(dc, standX, topY + 15.0f);

        // Tripod legs & wire gauze
        dc.DrawLine(cx - 78.0f, baseY, cx - 96.0f, baseY + 46.0f, ParseUtil.ParseColor("#FF7A94A6"), 5.5f);
        dc.DrawLine(cx + 78.0f, baseY, cx + 96.0f, baseY + 46.0f, ParseUtil.ParseColor("#FF7A94A6"), 5.5f);
        _materials.Metal(dc, cx - 114.0f, baseY - 10.0f, 228.0f, 11.0f, 3.0f);

        // Burner lamp keeping outer bath at 100 C (fully visible inside stage!)
        _materials.Metal(dc, cx - 28.0f, baseY + 26.0f, 56.0f, 20.0f, 8.0f);
        _materials.Metal(dc, cx - 9.0f, baseY + 18.0f, 18.0f, 9.0f, 2.0f);
        DrawBurnerFlame(dc, cx, baseY + 18.0f, 0.94f);

        // Outer boiling beaker water fill (100 C)
        dc.FillRoundedRect(outerLeft + 2.0f, waterTopY, outerW - 4.0f, waterH, 8.0f, 8.0f, _colWaterDeep);
        dc.FillRoundedRect(outerLeft + 4.0f, waterTopY, outerW - 8.0f, 20.0f, 5.0f, 5.0f, _colWaterTop);

        // Undulating outer bath meniscus shimmer
        int m = 0;
        while (m < 4)
        {
            float mx = outerLeft + 24.0f + (float)m * 50.0f + Math.Sinf(AnimTime * 4.5f + (float)m) * 4.0f;
            dc.DrawLine(mx - 12.0f, waterTopY + 1.0f, mx + 12.0f, waterTopY - 1.0f, _colBubbleRim, 1.5f);
            m = m + 1;
        }

        // Outer bath vigorous boiling bubbles (left & right channels flanking inner test tube)
        DrawBubbleField(dc, outerLeft + 4.0f, waterTopY, 64.0f, waterH, 11, 0.62f, true, 1.0f, 1);
        DrawBubbleField(dc, cx + 38.0f, waterTopY, 64.0f, waterH, 11, 0.68f, true, 1.0f, 19);

        // Inner test tube water column
        float tubeW = 70.0f;
        float tubeLeft = cx - tubeW * 0.5f;
        float tubeTopY = topY + 16.0f;
        float tubeH = outerH - 36.0f;
        float innerWaterTopY = topY + 42.0f;
        float innerWaterH = outerH - 64.0f;

        if (InnerBoiling)
        {
            DrawSteamPlume(dc, cx + 4.0f, innerWaterTopY, 8.0f, 58.0f, 0.03f, -1.0f, 26.0f, 7, 0.45f, 0.72f + 0.28f * boilVigor, 43);
        }

        dc.FillRoundedRect(tubeLeft + 3.0f, innerWaterTopY, tubeW - 6.0f, innerWaterH, 8.0f, 8.0f, InnerBoiling ? ParseUtil.ParseColor("#6638BDF8") : ParseUtil.ParseColor("#3A246482"));
        if (InnerBoiling)
        {
            int innerCount = 6 + (int)(boilVigor * 10.0f);
            DrawBubbleField(dc, tubeLeft + 4.0f, innerWaterTopY, tubeW - 8.0f, innerWaterH, innerCount, 0.50f + 0.35f * boilVigor, true, boilVigor, 37);
            float wobbleY = Math.Sinf(AnimTime * 8.5f) * 1.8f * boilVigor;
            dc.StrokeEllipse(cx, innerWaterTopY + wobbleY, tubeW * 0.45f, 5.5f, _colBubbleRim, 1.6f);
        }
        else
        {
            dc.StrokeEllipse(cx, innerWaterTopY, tubeW * 0.45f, 5.0f, ParseUtil.ParseColor("#888ED4E8"), 1.2f);
        }

        // Front glass faces (drawn cleanly over water & bubbles)
        _materials.GlassFace(dc, outerLeft, topY, outerW, outerH, 8.0f);
        BenchSurface.Glass(dc, outerLeft, topY, outerW, outerH, waterTopY);
        _materials.GlassFace(dc, tubeLeft, tubeTopY, tubeW, tubeH, 12.0f);
        dc.StrokeEllipse(cx, tubeTopY, tubeW * 0.50f, 6.0f, ParseUtil.ParseColor("#B8D3EDF5"), 1.6f);
        _materials.Metal(dc, cx - 42.0f, topY + 12.0f, 10.0f, 14.0f, 3.0f);
        _materials.Metal(dc, cx + 32.0f, topY + 12.0f, 10.0f, 14.0f, 3.0f);

        // Sealed inner tube gas line + clickable pressure toggle badge
        dc.FillRoundedRect(cx - 26.0f, topY + 6.0f, 52.0f, 11.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF293745"));
        dc.DrawLine(cx + 6.0f, topY + 7.0f, cx + 6.0f, topY - 12.0f, ParseUtil.ParseColor("#FF91ACBB"), 3.2f);
        dc.DrawLine(cx + 6.0f, topY - 12.0f, cx + 72.0f, topY - 12.0f, ParseUtil.ParseColor("#FF91ACBB"), 3.2f);
        CalloutBadge(dc, "内管 " + LabPresetsCatalog.Fmt1(PressureKpa) + " kPa · 点击切压", cx + 74.0f, topY - 24.0f, 166.0f, InnerBoiling ? _colAmber : _colCyan);
        // Place outer-bath label cleanly to the left of the retort post without overlapping beaker rim
        CalloutBadge(dc, "外杯沸水 100.0 °C", standX - 120.0f, topY + 46.0f, 112.0f, _colCyan);

        // Heat flux arrows (flowing inward when deltaT > 0, blocked barrier when deltaT == 0)
        bool hiFlux = (ActiveHighlightId == "heat_flux_arrows");
        uint zCol = hiFlux ? PhysicsThemeTokens.PulseOrangeStroke() : _colMuted;
        DrawHeatFluxStream(dc, cx - 90.0f, cx - 38.0f, topY + outerH * 0.48f, InnerBoiling, boilVigor, zCol);
        DrawHeatFluxStream(dc, cx - 90.0f, cx - 38.0f, topY + outerH * 0.68f, InnerBoiling, boilVigor, zCol);
        DrawHeatFluxStream(dc, cx + 90.0f, cx + 38.0f, topY + outerH * 0.48f, InnerBoiling, boilVigor, zCol);
        DrawHeatFluxStream(dc, cx + 90.0f, cx + 38.0f, topY + outerH * 0.68f, InnerBoiling, boilVigor, zCol);

        // Right Telemetry & Concept Card
        float rx = w * 0.60f;
        float rw = w - rx - 22.0f;
        float cardTop = 62.0f;
        float cardH = Math.Clampf(h - 118.0f, 240.0f, 340.0f);
        dc.FillRoundedRect(rx, cardTop, rw, cardH, 10.0f, 10.0f, _colCardBg);
        dc.StrokeRoundedRect(rx, cardTop, rw, cardH, 10.0f, 10.0f, hiFlux ? PhysicsThemeTokens.PulseOrangeStroke() : _colCardBorder, hiFlux ? 2.4f : 1.2f);

        string statusTxt = InnerBoiling
            ? ("内管状态：正在剧烈沸腾！\n沸点 " + LabPresetsCatalog.Fmt1(bpC) + " °C | ΔT = " + LabPresetsCatalog.Fmt1(deltaT) + " °C")
            : ("内管状态：静止不沸腾\n当前沸点 " + LabPresetsCatalog.Fmt1(bpC) + " °C | ΔT = 0.0 °C");
        dc.DrawText(statusTxt, rx + 16.0f, cardTop + 18.0f, rw - 32.0f, 48.0f, "Droid Sans Fallback", 13.0f, InnerBoiling ? _colAmber : _colCyan);

        dc.DrawLine(rx + 16.0f, cardTop + 74.0f, rx + rw - 16.0f, cardTop + 74.0f, _colCardBorder, 1.0f);
        dc.DrawText("外杯水温：100.0 °C（持续加热沸腾）", rx + 16.0f, cardTop + 86.0f, rw - 32.0f, 20.0f, "Droid Sans Fallback", 11.5f, _colInk);
        dc.DrawText("内管水温：" + LabPresetsCatalog.Fmt1(innerC) + " °C（受管内气压控制）", rx + 16.0f, cardTop + 110.0f, rw - 32.0f, 20.0f, "Droid Sans Fallback", 11.5f, _colInk);

        string pair = InnerBoiling
            ? "热量流向：外杯 (100°C) → 内管 (" + LabPresetsCatalog.Fmt1(innerC) + "°C)\n气泡由底部上升不断变大并在水面破裂！"
            : (bpC > 100.1f
                ? "原因：加压后沸点高于外杯水温，无法达到沸点。"
                : "原因：内外同温 (ΔT = 0)，无持续净热流，故不沸腾。");
        dc.DrawText(pair, rx + 16.0f, cardTop + 140.0f, rw - 32.0f, 46.0f, "Droid Sans Fallback", 11.5f, InnerBoiling ? _colTeal : _colMuted);
        dc.DrawText("操作提示：拖动右侧气压-沸点曲线或底部滑块，\n也可点击上方「内管气压」标签切换 101.3 / 58 kPa。", rx + 16.0f, cardTop + cardH - 52.0f, rw - 32.0f, 44.0f, "Droid Sans Fallback", 11.0f, _colMuted);

        // Bottom takeaway pill
        dc.FillRoundedRect(48.0f, h - 42.0f, w - 96.0f, 26.0f, 13.0f, 13.0f, _colCardBg);
        dc.StrokeRoundedRect(48.0f, h - 42.0f, w - 96.0f, 26.0f, 13.0f, 13.0f, InnerBoiling ? _colAmber : _colCyan, 1.0f);
        dc.DrawText("核心规律：沸腾时气泡上升变大；常压下套杯内外同温不沸腾，抽气降压降低沸点即可复沸",
            60.0f, h - 37.0f, w - 120.0f, 18.0f, "Droid Sans Fallback", 11.2f, _colInk, HorizontalAlignment.Center, VerticalAlignment.Top);
    }

    // ==================== SUBMODE 2: WHITE GAS & CONDENSATION LOUPE ====================
    private void RenderWhiteGas(DrawingContext dc, float w, float h)
    {
        string sceneTxt = WhiteGasScene == 0 ? "开水壶嘴（高温水蒸气喷出 → 遇冷液化上飘）" : "夏日冰棍（周围水蒸气遇冷液化 → 冷白气下沉）";
        dc.DrawText("白气微观粒子放大镜 · " + sceneTxt, 16.0f, 16.0f, w - 32.0f, 20.0f, "Droid Sans Fallback", 12.2f, _colInk);

        float sx = w * 0.21f;
        float sy = h * 0.66f;
        float mx = w * 0.75f;
        float my = h * 0.49f;
        float mr = Math.Clampf(h * 0.28f, 74.0f, 118.0f);

        float zoneAX = 0.0f; float zoneAY = 0.0f;
        float zoneBX = 0.0f; float zoneBY = 0.0f;

        if (WhiteGasScene == 0)
        {
            dc.FillEllipse(sx - 20.0f, sy + 59.0f, 64.0f, 12.0f, ParseUtil.ParseColor("#90040910"));
            dc.PushOpacity(0.45f + 0.16f * Math.Sinf(AnimTime * 8.0f));
            dc.FillEllipse(sx - 20.0f, sy + 56.0f, 48.0f, 8.0f, _colFlameOuter);
            dc.PopOpacity();
            _materials.Metal(dc, sx - 64.0f, sy + 52.0f, 88.0f, 10.0f, 4.0f);

            dc.StrokeEllipse(sx - 20.0f, sy - 4.0f, 32.0f, 22.0f, ParseUtil.ParseColor("#FF637C8D"), 6.5f);
            dc.DrawLine(sx + 16.0f, sy + 24.0f, sx + 56.0f, sy - 10.0f, ParseUtil.ParseColor("#FF334A5A"), 18.0f);
            dc.DrawLine(sx + 17.0f, sy + 20.0f, sx + 56.0f, sy - 12.0f, ParseUtil.ParseColor("#FFC0D6E0"), 6.5f);
            _materials.Metal(dc, sx - 66.0f, sy, 90.0f, 54.0f, 14.0f);
            _materials.Metal(dc, sx - 58.0f, sy - 1.0f, 74.0f, 11.0f, 4.0f);
            BenchSurface.Bolt(dc, sx - 21.0f, sy - 6.0f);

            float tipX = sx + 56.0f;
            float tipY = sy - 12.0f;
            int g = 0;
            while (g < 4)
            {
                float ph = Frac01(AnimTime * 2.2f + (float)g * 0.25f);
                float gx0 = tipX + 4.0f + ph * 28.0f;
                float gy0 = tipY - 3.0f - ph * 34.0f;
                dc.PushOpacity((1.0f - ph) * 0.38f);
                dc.DrawLine(gx0, gy0, gx0 + 6.0f, gy0 - 8.0f, _colCyan, 1.4f);
                dc.PopOpacity();
                g = g + 1;
            }
            // Billowing layered white mist cloud starting AFTER the transparent A-zone gap!
            DrawSteamPlume(dc, tipX, tipY, 44.0f, 128.0f, 0.28f, -0.96f, 78.0f, 15, 0.42f, 1.0f, 7);
            DrawSteamPlume(dc, tipX + 4.0f, tipY - 2.0f, 48.0f, 116.0f, 0.42f, -0.90f, 58.0f, 10, 0.50f, 0.80f, 51);

            zoneAX = tipX + 20.0f; zoneAY = tipY - 24.0f;
            zoneBX = tipX + 48.0f; zoneBY = tipY - 108.0f;

            dc.StrokeRoundedRect(zoneAX - 30.0f, zoneAY - 22.0f, 60.0f, 44.0f, 8.0f, 8.0f, MagnifierZone == 0 ? _colCyan : ParseUtil.ParseColor("#6638D9F5"), MagnifierZone == 0 ? 2.2f : 1.1f);
            dc.StrokeRoundedRect(zoneBX - 42.0f, zoneBY - 32.0f, 84.0f, 64.0f, 12.0f, 12.0f, MagnifierZone == 1 ? _colAmber : ParseUtil.ParseColor("#66F59E38"), MagnifierZone == 1 ? 2.2f : 1.1f);
            // Non-overlapping clean badge placement (left of B cloud, right-below of A gap)
            CalloutBadge(dc, "A区: 透明空隙 (水蒸气)", zoneAX + 36.0f, zoneAY + 2.0f, 144.0f, MagnifierZone == 0 ? _colCyan : _colCardBorder);
            CalloutBadge(dc, "B区: 可见白气 (小水滴)", zoneBX - 72.0f, zoneBY - 62.0f, 144.0f, MagnifierZone == 1 ? _colAmber : _colCardBorder);
        }
        else
        {
            dc.PushOpacity(0.36f + 0.12f * Math.Sinf(AnimTime * 2.6f));
            dc.FillEllipse(sx, sy - 40.0f, 54.0f, 68.0f, _dropletGlow);
            dc.PopOpacity();
            DrawSteamPlume(dc, sx - 16.0f, sy - 42.0f, 22.0f, 118.0f, -0.22f, 0.97f, 68.0f, 12, 0.34f, 0.98f, 13);
            DrawSteamPlume(dc, sx + 16.0f, sy - 42.0f, 22.0f, 118.0f, 0.22f, 0.97f, 68.0f, 12, 0.38f, 0.98f, 31);
            dc.PushOpacity(0.42f + 0.12f * Math.Cosf(AnimTime * 2.2f));
            dc.FillEllipse(sx, sy + 76.0f, 96.0f, 22.0f, _mistPuff);
            dc.PopOpacity();

            _materials.Wood(dc, sx - 5.0f, sy - 4.0f, 10.0f, 44.0f);
            dc.FillRoundedRect(sx - 22.0f, sy - 86.0f, 44.0f, 84.0f, 12.0f, 12.0f, _colCyan);
            _materials.GlassFace(dc, sx - 22.0f, sy - 86.0f, 44.0f, 84.0f, 12.0f);
            dc.FillRoundedRect(sx - 12.0f, sy - 76.0f, 7.0f, 58.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#66FFFFFF"));

            zoneAX = sx; zoneAY = sy - 92.0f;
            zoneBX = sx; zoneBY = sy + 44.0f;
            dc.StrokeRoundedRect(zoneAX - 38.0f, zoneAY - 20.0f, 76.0f, 40.0f, 8.0f, 8.0f, MagnifierZone == 0 ? _colCyan : ParseUtil.ParseColor("#6638D9F5"), MagnifierZone == 0 ? 2.2f : 1.1f);
            dc.StrokeRoundedRect(zoneBX - 52.0f, zoneBY - 26.0f, 104.0f, 52.0f, 12.0f, 12.0f, MagnifierZone == 1 ? _colAmber : ParseUtil.ParseColor("#66F59E38"), MagnifierZone == 1 ? 2.2f : 1.1f);
            CalloutBadge(dc, "A区: 空气水蒸气 (透明)", zoneAX + 46.0f, zoneAY - 11.0f, 146.0f, MagnifierZone == 0 ? _colCyan : _colCardBorder);
            CalloutBadge(dc, "B区: 遇冷液化下沉白气", zoneBX + 58.0f, zoneBY - 11.0f, 146.0f, MagnifierZone == 1 ? _colAmber : _colCardBorder);
        }

        float focusX = MagnifierZone == 0 ? zoneAX : zoneBX;
        float focusY = MagnifierZone == 0 ? zoneAY : zoneBY;
        uint coneCol = MagnifierZone == 0 ? ParseUtil.ParseColor("#4438D9F5") : ParseUtil.ParseColor("#44F59E38");
        DrawDashedLine(dc, focusX + 26.0f, focusY - 12.0f, mx - mr * 0.72f, my - mr * 0.62f, coneCol, 1.3f);
        DrawDashedLine(dc, focusX + 26.0f, focusY + 12.0f, mx - mr * 0.72f, my + mr * 0.62f, coneCol, 1.3f);

        // Right: Metallic-bezel Microscopic Magnifier Lens
        dc.DrawLine(mx + mr * 0.68f, my + mr * 0.68f, mx + mr * 1.24f, my + mr * 1.24f, ParseUtil.ParseColor("#FF0B141E"), 24.0f);
        dc.DrawLine(mx + mr * 0.68f, my + mr * 0.68f, mx + mr * 1.24f, my + mr * 1.24f, ParseUtil.ParseColor("#FF40596C"), 18.0f);
        dc.DrawLine(mx + mr * 0.73f, my + mr * 0.66f, mx + mr * 1.24f, my + mr * 1.19f, ParseUtil.ParseColor("#B38BA9BA"), 3.0f);
        dc.FillEllipse(mx, my + 5.0f, mr + 9.0f, mr + 9.0f, ParseUtil.ParseColor("#A0040A12"));
        dc.FillEllipse(mx, my, mr + 7.0f, mr + 7.0f, _lensMetal);
        dc.FillEllipse(mx, my, mr - 2.0f, mr - 2.0f, _lensGlass);
        dc.StrokeEllipse(mx, my, mr - 2.0f, mr - 2.0f, MagnifierZone == 0 ? _colCyan : _colAmber, 1.9f);

        float lim = mr - 18.0f;
        if (MagnifierZone == 0)
        {
            CalloutBadge(dc, "放大镜 A 区：单分子水蒸气（无色不可见）", mx - 128.0f, my - mr - 32.0f, 256.0f, _colCyan);
            // 18 fast, uncorrelated single water-vapor molecules zipping isotropically inside the lens
            int k = 0;
            while (k < 18)
            {
                float fk = (float)(k + 1);
                float fx = 1.4f + Hash01(fk * 3.17f) * 1.9f;
                float fy = 1.3f + Hash01(fk * 7.41f) * 2.1f;
                float px0 = Hash01(fk * 11.3f) * 6.28318f;
                float py0 = Hash01(fk * 19.7f) * 6.28318f;
                float axAmp = (0.36f + 0.46f * Hash01(fk * 5.9f)) * lim;
                float ayAmp = (0.36f + 0.46f * Hash01(fk * 8.3f)) * lim;
                float px = Math.Sinf(AnimTime * fx + px0) * axAmp;
                float py = Math.Cosf(AnimTime * fy + py0) * ayAmp;
                float vx = Math.Cosf(AnimTime * fx + px0) * fx * axAmp * 0.08f;
                float vy = -Math.Sinf(AnimTime * fy + py0) * fy * ayAmp * 0.08f;
                if (px * px + py * py < lim * lim)
                {
                    dc.PushOpacity(0.36f);
                    dc.DrawLine(mx + px - vx, my + py - vy, mx + px, my + py, _colCyan, 1.4f);
                    dc.PopOpacity();
                    dc.FillEllipse(mx + px, my + py, 3.6f, 3.6f, _colCyan);
                    dc.FillEllipse(mx + px - 1.0f, my + py - 1.0f, 1.4f, 1.4f, _colGlint);
                }
                k = k + 1;
            }
            CalloutBadge(dc, "分子间距大 · 不散射可见光 · 肉眼透明", mx - 120.0f, my + mr + 12.0f, 240.0f, _colCyan);
        }
        else
        {
            CalloutBadge(dc, "放大镜 B 区：液化小水滴团（散射白光）", mx - 128.0f, my - mr - 32.0f, 256.0f, _colAmber);
            dc.PushOpacity(0.32f);
            dc.FillEllipse(mx, my, mr * 0.80f, mr * 0.70f, _mistPuff);
            dc.PopOpacity();
            // 11 uncorrelated scattered liquid micro-droplets drifting cleanly up (kettle) or down (popsicle)
            float driftDir = WhiteGasScene == 0 ? 1.0f : -1.0f;
            int d = 0;
            while (d < 11)
            {
                float fd = (float)(d + 1);
                float baseX = (Hash01(fd * 4.73f) - 0.5f) * lim * 1.48f;
                float phOffset = Hash01(fd * 9.19f);
                float spd = 0.20f + 0.16f * Hash01(fd * 6.07f);
                float ph = Frac01(AnimTime * spd + phOffset);
                float dx = baseX + Math.Sinf(AnimTime * 1.5f + fd * 2.4f) * 8.0f;
                float dy = driftDir * ((0.5f - ph) * lim * 1.52f);
                float dr = 7.0f + 6.8f * Hash01(fd * 13.31f);
                if (dx * dx + dy * dy < (lim - dr * 0.5f) * (lim - dr * 0.5f))
                {
                    float glowPulse = 0.54f + 0.22f * Math.Sinf(AnimTime * 3.6f + fd * 2.1f);
                    dc.PushOpacity(glowPulse);
                    dc.FillEllipse(mx + dx, my + dy, dr * 1.85f, dr * 1.85f, _dropletGlow);
                    dc.PopOpacity();
                    _materials.Drop(dc, mx + dx, my + dy, dr);
                }
                d = d + 1;
            }
            CalloutBadge(dc, WhiteGasScene == 0 ? "大量小液滴聚合散射光 · 热白气上飘" : "水蒸气遇冷液化成小水滴 · 冷白气下沉", mx - 130.0f, my + mr + 12.0f, 260.0f, _colAmber);
        }

        dc.FillEllipse(mx - mr * 0.36f, my - mr * 0.66f, mr * 0.26f, mr * 0.055f, ParseUtil.ParseColor("#55E8FAFF"));

        dc.FillRoundedRect(48.0f, h - 42.0f, w - 96.0f, 26.0f, 13.0f, 13.0f, _colCardBg);
        dc.StrokeRoundedRect(48.0f, h - 42.0f, w - 96.0f, 26.0f, 13.0f, 13.0f, _colTeal, 1.0f);
        dc.DrawText("可直接点击左侧画面中的「A区」或「B区」切换放大镜观察部位，对比“水蒸气”与“白气”的本质区别",
            60.0f, h - 37.0f, w - 120.0f, 18.0f, "Droid Sans Fallback", 11.2f, _colInk, HorizontalAlignment.Center, VerticalAlignment.Top);
    }
}
