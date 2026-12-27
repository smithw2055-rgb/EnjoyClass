module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Animated Macro-Micro-Symbolic interactive canvas dispatcher for Grade-9 Fall Chemistry (Ch1-Ch5).
// Routes rendering to 5 modular chapter renderers, overlays MicroLensOverlay & SymbolicBar,
// and exposes reversible fault alert styling.
public class ChemLabCanvas : CustomDrawElement
{
    public int Chapter { get; set; } = 2;     // 1..5
    public int SubMode { get; set; } = 0;     // 0..3 within chapter
    public float ParamA { get; set; } = 1.0f;
    public float ParamB { get; set; } = 0.0f;
    public bool ToggleA { get; set; } = false;
    public bool ToggleB { get; set; } = false;
    public int ModeTag { get; set; } = 0;
    public bool MicroLensOn { get; set; } = true;
    public string FaultState { get; set; } = "none";
    public string ControlHint { get; set; } = "";
    public float AnimClock { get; private set; } = 0.0f;

    public override string GetTypeName() { return "ChemLabCanvas"; }

    public int UnlockStage()
    {
        return ChemCoreClient.UnlockStageForChapter(Chapter);
    }

    public void StepAnim(float dt)
    {
        AnimClock = AnimClock + dt;
        if (AnimClock > 628.3185f) { AnimClock = AnimClock - 628.3185f; }
        InvalidateDraw();
    }

    public void DrawBackdrop(DrawingContext dc, float w, float h, string badge)
    {
        uint bg = ParseUtil.ParseColor("#FF091522");
        uint grid = ParseUtil.ParseColor("#FF132538");
        uint border = ParseUtil.ParseColor("#FF25425C");
        uint violet = ParseUtil.ParseColor("#FFD4A8FF");

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, bg);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, border, 1.1f);
        float gx = 40.0f;
        while (gx < w)
        {
            dc.DrawLine(gx, 0.0f, gx, h, grid, 0.7f);
            gx = gx + 40.0f;
        }
        float gy = 40.0f;
        while (gy < h)
        {
            dc.DrawLine(0.0f, gy, w, gy, grid, 0.7f);
            gy = gy + 40.0f;
        }

        dc.FillRoundedRect(14.0f, 12.0f, 410.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF1A1733"));
        dc.StrokeRoundedRect(14.0f, 12.0f, 410.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF6847A6"), 1.0f);
        dc.DrawText(badge, 24.0f, 17.0f, 392.0f, 18.0f, "Droid Sans Fallback", 12.5f, violet);

        int stage = UnlockStage();
        string stageBadge = Chapter >= 6 ? "九下 · Stage 3 金属/溶液/酸碱盐"
            : (stage == 1 ? "九上 · Stage 1 宏观现象" : (stage == 2 ? "九上 · Stage 2 微粒透视" : "九上 · Stage 3 定量守恒"));
        dc.FillRoundedRect(w - 178.0f, 12.0f, 164.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF172B3E"));
        dc.StrokeRoundedRect(w - 178.0f, 12.0f, 164.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF38D9F5"), 1.0f);
        dc.DrawText(stageBadge, w - 168.0f, 17.0f, 148.0f, 18.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FF38E2FF"));

        if (FaultState != null && FaultState != "" && FaultState != "none")
        {
            dc.FillRoundedRect(14.0f, 44.0f, w - 28.0f, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#44EF5350"));
            dc.StrokeRoundedRect(14.0f, 44.0f, w - 28.0f, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFEF6D6D"), 1.1f);
            dc.DrawText("可逆故障演练态：" + FaultState + "（可点击修正按钮恢复规范操作）", 24.0f, 49.0f, w - 48.0f, 16.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FFFFB0A8"));
        }
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 120.0f || h < 120.0f) { return; }

        if (Chapter == 1) { ChemCh1IntroRenderer.Render(dc, this, w, h); }
        else if (Chapter == 2) { ChemCh2AirWaterRenderer.Render(dc, this, w, h); }
        else if (Chapter == 3) { ChemCh3MicroRenderer.Render(dc, this, w, h); }
        else if (Chapter == 4) { ChemCh4ReactionRenderer.Render(dc, this, w, h); }
        else if (Chapter == 5) { ChemCh5CarbonRenderer.Render(dc, this, w, h); }
        else if (Chapter == 6) { ChemCh6MetalRenderer.Render(dc, this, w, h); }
        else if (Chapter == 7) { ChemCh7SolutionRenderer.Render(dc, this, w, h); }
        else if (Chapter == 8) { ChemCh8AcidBaseRenderer.Render(dc, this, w, h); }
        else { ChemCh9SocietyRenderer.Render(dc, this, w, h); }
    }
}
