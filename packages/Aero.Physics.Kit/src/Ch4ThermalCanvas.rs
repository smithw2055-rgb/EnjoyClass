module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// ============================================================================
// Chapter 4 Canvas: Thermal Phase Change (Crystal Melt / Double Cup / White Gas)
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
    public string ActiveHighlightId { get; set; } = "";

    private uint _colBeaker = 0u;
    private uint _colWater = 0u;
    private uint _colDroplet = 0u;
    private RadialGradientBrush _beadSolid;
    private RadialGradientBrush _beadLoose;
    private RadialGradientBrush _lensGlass;
    private LinearGradientBrush _lensMetal;

    public StudioThermalPhaseCanvas() : base()
    {
        _colBeaker = ParseUtil.ParseColor("#FF475569");
        _colWater = ParseUtil.ParseColor("#4438BDF8");
        _colDroplet = ParseUtil.ParseColor("#CC0D9488");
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
        _lensGlass = new RadialGradientBrush(0.52f, 0.44f, 0.33f, 0.32f, 0.69f, 0.69f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF48718B"), 0.0f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF2B4F69"), 0.40f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF193249"), 0.90f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF111E2F"), 1.0f);
        _lensMetal = new LinearGradientBrush(0.18f, 0.05f, 0.85f, 0.94f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FFF6FAFD"), 0.0f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FF9DB0BE"), 0.28f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FF4B6276"), 0.59f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FFD1E4EB"), 0.91f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FF788D9E"), 1.0f);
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

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 820.0f;
        float h = this.ActualHeight > 140.0f ? this.ActualHeight : 320.0f;

        BenchSurface.Draw(dc, w, h);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);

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

    private void Readout(DrawingContext dc, string value, float x, float y, float w, uint color)
    {
        dc.FillRoundedRect(x, y, w, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#F1243445"));
        dc.StrokeRoundedRect(x, y, w, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF5B7080"), 1.0f);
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
        uint iceInk = ParseUtil.ParseColor("#FFE4F4FC");
        uint guide = ParseUtil.ParseColor("#9EB1D2E3");
        string medium = Substance == 0 ? "冰" : (Substance == 1 ? "海波" : "石蜡");
        bool platform = Substance != 2 && LatticeRatio > 0.0f && LatticeRatio < 1.0f;
        dc.DrawText("水浴加热 · " + medium + (platform ? " · 固液共存" : ""), 15.0f, 10.0f,
            w - 30.0f, 21.0f, "Droid Sans Fallback", 14.0f, iceInk);

        float scale = Math.Clampf((h - 66.0f) / 420.0f, 0.1f, 1.0f);
        float artX = 198.0f - 140.0f * scale;
        float artY = 32.0f + Math.Clampf(h - 66.0f - 420.0f, 0.0f, 2000.0f) * 0.5f;
        float ax = artX + 171.0f * scale;
        float ay = artY + 240.0f * scale;
        float lr = Math.Clampf(h * 0.248f, 48.0f, 130.0f);
        float lx = Math.Clampf(w * 0.60f, lr + 10.0f, w - lr - 30.0f);
        float ly = Math.Clampf(h * 0.48f, lr + 37.0f, h - lr - 94.0f);

        dc.DrawLine(ax, ay - 7.0f, lx - lr * 0.69f, ly - lr * 0.73f, guide, 1.2f);
        dc.DrawLine(ax, ay + 6.0f, lx - lr * 0.69f, ly + lr * 0.73f, guide, 1.2f);
        dc.DrawLine(lx + lr * 0.68f, ly + lr * 0.66f, lx + lr * 1.36f, ly + lr * 1.37f, ParseUtil.ParseColor("#FF0C1621"), 26.0f);
        dc.DrawLine(lx + lr * 0.68f, ly + lr * 0.66f, lx + lr * 1.36f, ly + lr * 1.37f, ParseUtil.ParseColor("#FF3D5263"), 19.0f);
        dc.DrawLine(lx + lr * 0.72f, ly + lr * 0.65f, lx + lr * 1.37f, ly + lr * 1.34f, ParseUtil.ParseColor("#FF879EAC"), 3.2f);
        dc.DrawLine(lx + lr * 0.66f, ly + lr * 0.66f, lx + lr * 0.90f, ly + lr * 0.90f, ParseUtil.ParseColor("#FFA1B7C5"), 23.0f);
        dc.FillEllipse(lx, ly + 5.0f, lr + 9.0f, lr + 9.0f, ParseUtil.ParseColor("#A5091420"));
        dc.FillEllipse(lx, ly, lr + 7.0f, lr + 7.0f, _lensMetal);
        dc.StrokeEllipse(lx, ly - 0.9f, lr + 5.9f, lr + 5.9f, ParseUtil.ParseColor("#A2E9F6FD"), 1.25f);
        dc.FillEllipse(lx, ly + 1.0f, lr + 0.5f, lr + 0.5f, ParseUtil.ParseColor("#FF162431"));
        dc.FillEllipse(lx, ly, lr - 3.5f, lr - 3.5f, _lensGlass);

        if (HeaterOn && platform)
        {
            uint heat = ParseUtil.ParseColor("#C9FFBD6A");
            int arrow = -1;
            while (arrow < 2)
            {
                float at = ly + (float)arrow * lr * 0.30f;
                float tail = lx + lr * 0.54f;
                float head = lx + lr * 0.17f;
                dc.DrawLine(tail, at - 1.0f, head, at, heat, 2.0f);
                dc.DrawLine(head, at, head + 7.0f, at - 4.0f, heat, 2.0f);
                dc.DrawLine(head, at, head + 7.0f, at + 4.0f, heat, 2.0f);
                arrow = arrow + 1;
            }
        }
        // A circular visibility test keeps the entire bead inside the lens.
        // Ordered columns give way to dispersed particles as the solid fraction drops.
        int row = 0;
        while (row < 7)
        {
            int col = 0;
            while (col < 8)
            {
                float dx = ((float)col - 3.7f) * lr * 0.212f + (row % 2 == 0 ? 0.0f : lr * 0.10f);
                float dy = ((float)row - 3.0f) * lr * 0.187f;
                bool loose = (float)(col + 1) > (1.0f - LatticeRatio) * 8.0f;
                if (loose)
                {
                    dx = dx + ((row + col) % 3 == 0 ? 1.0f : -1.0f) * lr * 0.11f;
                    dy = dy + (col % 2 == 0 ? -1.0f : 1.0f) * lr * 0.104f;
                }
                float bead = lr * (loose ? 0.077f : 0.104f);
                float limit = lr - bead - 7.0f;
                if (dx * dx + dy * dy < limit * limit && (!loose || (row + col) % 3 == 0))
                {
                    LatticeBead(dc, lx + dx, ly + dy, bead, loose);
                }
                col = col + 1;
            }
            row = row + 1;
        }
        dc.FillEllipse(lx - lr * 0.38f, ly - lr * 0.69f, lr * 0.25f, lr * 0.055f, ParseUtil.ParseColor("#47E7FAFF"));
        dc.FillEllipse(lx - lr * 0.44f, ly - lr * 0.71f, lr * 0.13f, lr * 0.020f, ParseUtil.ParseColor("#67F3FAFF"));
        dc.StrokeEllipse(lx, ly, lr - 3.0f, lr - 3.0f, ParseUtil.ParseColor("#8856AFCC"), 1.2f);
        float tx = artX + 188.0f * scale;
        float ty = artY + 64.0f * scale;
        dc.DrawLine(artX + 166.0f * scale, artY + 98.0f * scale, tx, ty + 16.0f, guide, 1.1f);
        string temp = LabPresetsCatalog.Fmt1(TempC) + " °C";
        Readout(dc, temp, tx, ty, 91.0f, iceInk);
        Readout(dc, platform ? (HeaterOn ? "吸热拆解 · 温度恒定" : "已熄火 · 熔化停滞") : "微观晶格透视", lx - 79.0f,
            ly + lr + 12.0f, 157.0f, iceInk);
        dc.DrawText(HeaterOn ? "酒精灯 · 持续加热" : "酒精灯 · 已熄火（停止熔化）", 19.0f, h - 25.0f,
            205.0f, 18.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AmberAccent());

        float rigRight = artX + 280.0f * scale;
        float railStart = rigRight + 14.0f;
        float barX = w * 0.40f > railStart ? w * 0.40f : railStart;
        if (barX > w - 165.0f) { barX = w - 165.0f; }
        float barW = w - barX - 22.0f;
        float railY = h - 49.0f;
        float split = (barW - 15.0f) * 0.5f;
        float kin = Math.Clampf((TempC + 10.0f) / 80.0f, 0.04f, 1.0f);
        this.EnergyRail(dc, "平均动能", barX, railY, split, kin, PhysicsThemeTokens.CobaltPrimary(),
            ActiveHighlightId == "kinetic_energy_bar");
        this.EnergyRail(dc, "晶格拆解势能", barX + split + 15.0f, railY, split, LatticeRatio, PhysicsThemeTokens.AmberAccent(),
            ActiveHighlightId == "lattice_potential_bar");
    }

    private void EnergyRail(DrawingContext dc, string label, float x, float y, float w,
                            float fraction, uint fill, bool emphasized)
    {
        dc.DrawText(label, x, y, w, 18.0f, "Droid Sans Fallback", 11.0f, fill);
        dc.FillRoundedRect(x, y + 18.0f, w, 11.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF0C1826"));
        if (fraction > 0.0f) { dc.FillRoundedRect(x, y + 18.0f, w * fraction, 11.0f, 4.0f, 4.0f, fill); }
        dc.StrokeRoundedRect(x, y + 18.0f, w, 11.0f, 4.0f, 4.0f,
            emphasized ? PhysicsThemeTokens.PulseOrangeStroke() : PhysicsThemeTokens.GridLine(), emphasized ? 2.0f : 1.0f);
    }

    private void RenderDoubleCup(DrawingContext dc, float w, float h)
    {
        dc.DrawText("双层套杯热流透视与气压沸腾台（沸腾必须同时满足：达到沸点 + 持续吸热 ΔT > 0）", 14.0f, 10.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        float cx = w * 0.36f;
        float topY = 58.0f;
        float outerH = h - 104.0f;
        if (outerH < 80.0f) { outerH = 80.0f; }

        // Support the inner tube from the side, not from the bottom of the bath.
        float baseY = topY + outerH + 7.0f;
        float standX = cx - 142.0f;
        _materials.Metal(dc, standX - 37.0f, baseY, 94.0f, 13.0f, 3.0f);
        BenchSurface.Post(dc, standX, topY - 36.0f, baseY + 1.0f);
        _materials.Metal(dc, standX - 3.0f, topY + 11.0f, 112.0f, 7.0f, 2.0f);
        BenchSurface.Bolt(dc, standX, topY + 14.0f);

        // Outer boiling beaker (100 C)
        dc.FillRoundedRect(cx - 95.0f, topY + 26.0f, 190.0f, outerH - 26.0f, 8.0f, 8.0f, _colWater);
        _materials.Metal(dc, cx - 108.0f, topY + outerH - 1.0f, 216.0f, 13.0f, 4.0f);
        _materials.GlassFace(dc, cx - 95.0f, topY, 190.0f, outerH, 8.0f);
        BenchSurface.Glass(dc, cx - 95.0f, topY, 190.0f, outerH, topY + 26.0f);
        dc.DrawText("大烧杯沸水: 100.0 C", cx - 180.0f, topY + 28.0f, 120.0f, 18.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.CobaltPrimary());

        // Inner test tube
        dc.FillRoundedRect(cx - 30.0f, topY + 42.0f, 60.0f, outerH - 68.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#233C7997"));
        _materials.GlassFace(dc, cx - 32.0f, topY + 18.0f, 64.0f, outerH - 42.0f, 11.0f);
        dc.StrokeEllipse(cx, topY + 18.0f, 32.0f, 6.0f, ParseUtil.ParseColor("#AFD3EDF5"), 1.6f);
        dc.StrokeEllipse(cx, topY + 42.0f, 29.0f, 5.0f, ParseUtil.ParseColor("#9B8ED4E8"), 1.2f);
        // Rubber-lined jaws squeeze the outside of the tube; its mouth stays open.
        _materials.Metal(dc, cx - 39.0f, topY + 14.0f, 9.0f, 15.0f, 3.0f);
        _materials.Metal(dc, cx + 30.0f, topY + 14.0f, 8.0f, 15.0f, 3.0f);
        dc.StrokeEllipse(cx, topY + 26.0f, 32.0f, 5.0f, ParseUtil.ParseColor("#A4A7BEC7"), 2.0f);

        // The pressure setting is for the sealed inner tube only; the
        // surrounding water is still the reference bath.
        dc.FillRoundedRect(cx - 24.0f, topY + 9.0f, 48.0f, 10.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF293745"));
        dc.DrawLine(cx + 6.0f, topY + 10.0f, cx + 6.0f, topY - 3.0f, ParseUtil.ParseColor("#FF91ACBB"), 3.0f);
        dc.DrawLine(cx + 6.0f, topY - 3.0f, cx + 64.0f, topY - 3.0f, ParseUtil.ParseColor("#FF91ACBB"), 3.0f);
        dc.DrawText("内管气路 " + BenchAxis.Format(PressureKpa) + " kPa", cx + 72.0f, topY - 10.0f, 147.0f, 19.0f,
            "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());

        // Heat flux arrows or zero-flux barrier
        bool hiFlux = (ActiveHighlightId == "heat_flux_arrows");
        if (InnerBoiling)
        {
            dc.DrawLine(cx - 72.0f, topY + outerH * 0.52f, cx - 36.0f, topY + outerH * 0.52f, PhysicsThemeTokens.AmberAccent(), 3.2f);
            dc.DrawLine(cx + 72.0f, topY + outerH * 0.52f, cx + 36.0f, topY + outerH * 0.52f, PhysicsThemeTokens.AmberAccent(), 3.2f);
            dc.FillEllipse(cx - 10.0f, topY + outerH * 0.56f, 5.0f, 5.0f, PhysicsThemeTokens.AmberAccent());
            dc.FillEllipse(cx + 8.0f, topY + outerH * 0.44f, 6.0f, 6.0f, PhysicsThemeTokens.AmberAccent());
            dc.FillEllipse(cx, topY + outerH * 0.34f, 7.0f, 7.0f, PhysicsThemeTokens.AmberAccent());
        }
        else
        {
            uint zCol = hiFlux ? PhysicsThemeTokens.PulseOrangeStroke() : PhysicsThemeTokens.SlateMuted();
            dc.DrawLine(cx - 64.0f, topY + outerH * 0.52f, cx - 42.0f, topY + outerH * 0.52f, zCol, 2.0f);
            dc.DrawLine(cx + 42.0f, topY + outerH * 0.52f, cx + 64.0f, topY + outerH * 0.52f, zCol, 2.0f);
        }

        // Right telemetry card (Clausius-Clapeyron boiling point readout)
        float bpC = LabPresetsCatalog.ComputeBoilingPointC(PressureKpa);
        float innerC = bpC < 100.0f ? bpC : 100.0f;
        float deltaT = 100.0f - innerC;
        float rx = w * 0.62f;
        float rw = w - rx - 24.0f;
        dc.FillRoundedRect(rx, 58.0f, rw, outerH, 8.0f, 8.0f, PhysicsThemeTokens.BenchBackground());
        dc.StrokeRoundedRect(rx, 58.0f, rw, outerH, 8.0f, 8.0f, hiFlux ? PhysicsThemeTokens.PulseOrangeStroke() : PhysicsThemeTokens.GridLine(), hiFlux ? 2.4f : 1.0f);
        string statusTxt = InnerBoiling
            ? ("小试管状态：正在剧烈沸腾！(沸点 " + LabPresetsCatalog.Fmt1(bpC) + "°C，ΔT = " + LabPresetsCatalog.Fmt1(deltaT) + "°C)")
            : ("小试管状态：不沸腾！(当前沸点 " + LabPresetsCatalog.Fmt1(bpC) + "°C，ΔT = 0.0°C)");
        dc.DrawText(statusTxt, rx + 12.0f, 74.0f, rw - 24.0f, 38.0f, "Droid Sans Fallback", 12.5f, InnerBoiling ? PhysicsThemeTokens.AmberAccent() : PhysicsThemeTokens.CobaltPrimary());
        dc.DrawText("外杯水温：100.0 °C | 内管水温：" + LabPresetsCatalog.Fmt1(innerC) + " °C", rx + 12.0f, 112.0f, rw - 24.0f, 19.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());
        string pair = InnerBoiling ? "内管较冷：外杯 → 内管有持续净热流"
            : (bpC > 100.1f ? "加压使内管沸点高于外杯水温，达不到沸点" : "内外同温：无持续净热流");
        dc.DrawText(pair, rx + 12.0f, 136.0f, rw - 24.0f, 18.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());
        dc.DrawText("气压越低，液体沸点越低。拖动下方气压-沸点曲线或点击按钮将气压降至 58 kPa，沸点降至约 84.8°C，与外杯恢复温差而复沸。", rx + 12.0f, 164.0f, rw - 24.0f, 80.0f, "Droid Sans Fallback", 11.5f, PhysicsThemeTokens.AxisInk());
    }

    private void RenderWhiteGas(DrawingContext dc, float w, float h)
    {
        string sceneTxt = WhiteGasScene == 0 ? "开水壶嘴（高温水蒸气向上飘遇冷液化）" : "夏日冰棍（周围热空气水蒸气遇冷液化下沉）";
        dc.DrawText("白气微观粒子放大镜 - 场景: " + sceneTxt, 14.0f, 10.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        // Left: Macroscopic spout/popsicle + Zone A & Zone B markers
        float sx = w * 0.26f;
        float sy = h * 0.64f;
        if (WhiteGasScene == 0)
        {
            dc.FillEllipse(sx - 18.0f, sy + 55.0f, 60.0f, 10.0f, ParseUtil.ParseColor("#90060C14"));
            dc.StrokeEllipse(sx - 19.0f, sy - 3.0f, 31.0f, 21.0f, ParseUtil.ParseColor("#FF637C8D"), 6.0f);
            dc.DrawLine(sx + 16.0f, sy + 22.0f, sx + 54.0f, sy - 10.0f, ParseUtil.ParseColor("#FF3A5364"), 16.0f);
            dc.DrawLine(sx + 17.0f, sy + 19.0f, sx + 54.0f, sy - 12.0f, ParseUtil.ParseColor("#FFB5CCD6"), 6.0f);
            _materials.Metal(dc, sx - 64.0f, sy, 86.0f, 54.0f, 14.0f);
            _materials.Metal(dc, sx - 57.0f, sy - 1.0f, 72.0f, 11.0f, 4.0f);
            BenchSurface.Bolt(dc, sx - 21.0f, sy - 6.0f);
            dc.DrawText("A区(紧贴壶嘴:透明)", sx + 56.0f, sy - 38.0f, 130.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(sx + 84.0f, sy - 86.0f, 36.0f, 24.0f, _lensGlass);
            _materials.Drop(dc, sx + 78.0f, sy - 94.0f, 9.0f);
            _materials.Drop(dc, sx + 99.0f, sy - 82.0f, 11.0f);
            _materials.Drop(dc, sx + 65.0f, sy - 81.0f, 6.0f);
            dc.DrawText("B区(上方白气:小水滴)", sx + 56.0f, sy - 118.0f, 140.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.TealSecondary());
        }
        else
        {
            dc.FillRoundedRect(sx - 18.0f, sy - 76.0f, 36.0f, 74.0f, 10.0f, 10.0f, PhysicsThemeTokens.CobaltPrimary());
            _materials.Wood(dc, sx - 4.0f, sy - 2.0f, 8.0f, 36.0f);
            _materials.GlassFace(dc, sx - 18.0f, sy - 76.0f, 36.0f, 74.0f, 10.0f);
            dc.FillEllipse(sx, sy + 22.0f, 44.0f, 24.0f, PhysicsThemeTokens.TealSoftFill());
            dc.DrawText("冷白气向下沉", sx - 36.0f, sy + 52.0f, 100.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.TealSecondary());
        }

        // Right: Microscopic Magnifier Lens
        float mx = w * 0.70f;
        float my = h * 0.54f;
        float mr = Math.Clampf(h * 0.34f, 60.0f, 94.0f);
        dc.DrawLine(mx + mr * 0.68f, my + mr * 0.70f, mx + mr * 1.26f, my + mr * 1.26f, ParseUtil.ParseColor("#FF40596C"), 19.0f);
        dc.DrawLine(mx + mr * 0.74f, my + mr * 0.67f, mx + mr * 1.29f, my + mr * 1.20f, ParseUtil.ParseColor("#B38BA9BA"), 3.0f);
        dc.FillEllipse(mx, my, mr + 6.0f, mr + 6.0f, _lensMetal);
        dc.FillEllipse(mx, my, mr, mr, _lensGlass);
        dc.StrokeEllipse(mx, my, mr, mr, MagnifierZone == 0 ? PhysicsThemeTokens.CobaltPrimary() : PhysicsThemeTokens.AmberAccent(), 1.3f);

        if (MagnifierZone == 0)
        {
            dc.DrawText("放大镜 A 区：无色透明单分子水蒸气", mx - 96.0f, my - mr - 20.0f, 210.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(mx - 34.0f, my - 18.0f, 3.0f, 3.0f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(mx + 22.0f, my - 26.0f, 3.0f, 3.0f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(mx - 10.0f, my + 24.0f, 3.0f, 3.0f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(mx + 30.0f, my + 16.0f, 3.0f, 3.0f, PhysicsThemeTokens.CobaltPrimary());
        }
        else
        {
            dc.DrawText("放大镜 B 区：液化形成的大量小水滴团", mx - 102.0f, my - mr - 20.0f, 220.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AmberAccent());
            _materials.Drop(dc, mx - 26.0f, my - 12.0f, 12.0f);
            _materials.Drop(dc, mx + 18.0f, my - 18.0f, 14.0f);
            _materials.Drop(dc, mx - 4.0f, my + 20.0f, 15.0f);
            _materials.Drop(dc, mx + 34.0f, my + 18.0f, 11.0f);
        }
    }
}
