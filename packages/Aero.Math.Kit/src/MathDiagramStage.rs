module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Controlled 4-layer dynamic vector diagram stage for Grade-8 Fall Math (Ch1-Ch5).
// Layer 0: Base figure / coordinate grid
// Layer 1: Clue decode highlight
// Layer 2: Auxiliary line reveal / red dead-end counter-example frame
// Layer 3: Multi-case pose toggle (Case A / Case B) & single pose parameter slider
public class MathDiagramStage : CustomDrawElement
{
    public int Chapter { get; set; } = 1;       // 1..11
    public int SubMode { get; set; } = 0;       // 0..4 within chapter
    public int CapstoneId { get; set; } = 0;    // 0=Sync Lesson, 1..9=G8A Capstones, 10..15=G8B Capstones
    public int CurrentStage { get; set; } = 1;  // 1..4
    public float PoseParam { get; set; } = 0.0f; // 0.0..1.0
    public bool ClueHighlight { get; set; } = true;
    public bool AuxLineReveal { get; set; } = false;
    public bool CounterExampleOn { get; set; } = false;
    public int CaseIndex { get; set; } = 0;     // 0=PoseA, 1=PoseB, 2=Model
    public string CounterExampleLabel { get; set; } = "";
    public float AnimClock { get; private set; } = 0.0f;

    public override string GetTypeName() { return "MathDiagramStage"; }

    public int UnlockStage()
    {
        if (Chapter <= 1) { return 1; }
        if (Chapter >= 11) { return 11; }
        return Chapter;
    }

    public void StepAnim(float dt)
    {
        AnimClock = AnimClock + dt;
        if (AnimClock > 628.3185f) { AnimClock = AnimClock - 628.3185f; }
        InvalidateDraw();
    }

    public void DrawBackdrop(DrawingContext dc, float w, float h, string badge)
    {
        uint bg = ParseUtil.ParseColor("#FF081424");
        uint grid = ParseUtil.ParseColor("#FF12263D");
        uint border = ParseUtil.ParseColor("#FF254870");
        uint royal = ParseUtil.ParseColor("#FF9CC5FF");

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, bg);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, border, 1.2f);
        float gx = 40.0f;
        while (gx < w)
        {
            dc.DrawLine(gx, 0.0f, gx, h, grid, 0.65f);
            gx = gx + 40.0f;
        }
        float gy = 40.0f;
        while (gy < h)
        {
            dc.DrawLine(0.0f, gy, w, gy, grid, 0.65f);
            gy = gy + 40.0f;
        }

        // Top-left problem header pill (Royal Blue #438BFF theme)
        dc.FillRoundedRect(14.0f, 12.0f, 440.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF102848"));
        dc.StrokeRoundedRect(14.0f, 12.0f, 440.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF438BFF"), 1.0f);
        dc.DrawText(badge, 24.0f, 17.0f, 422.0f, 18.0f, "Droid Sans Fallback", 12.2f, royal);

        // Top-right cognitive unlockStage badge
        int stage = UnlockStage();
        string stageBadge = CapstoneId >= 16 ? "九年级 · Stage 12 中考压轴"
            : (stage == 1 ? "八上 · Stage 1 三角形定理箱"
            : (stage == 2 ? "八上 · Stage 2 实数与根号"
            : (stage == 3 ? "八上 · Stage 3 勾股定理"
            : (stage == 4 ? "八上 · Stage 4 平面坐标系"
            : (stage == 5 ? "八上 · Stage 5 一次函数综合"
            : (stage <= 7 ? "八下 · Stage 6-7 统计与概率"
            : (stage == 8 ? "八下 · Stage 8 平行四边形"
            : (stage == 9 ? "八下 · Stage 9 分式与方程"
            : (stage == 10 ? "八下 · Stage 10 反比例函数" : "八下 · Stage 11 二次根式")))))))));
        dc.FillRoundedRect(w - 196.0f, 12.0f, 182.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF122C4A"));
        dc.StrokeRoundedRect(w - 196.0f, 12.0f, 182.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF38E2FF"), 1.0f);
        dc.DrawText(stageBadge, w - 186.0f, 17.0f, 166.0f, 18.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF38E2FF"));

        // Layer 2 Dead-end / Counter-Example red alert ribbon
        if (CounterExampleOn)
        {
            dc.FillRoundedRect(14.0f, 44.0f, w - 28.0f, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#44EF5350"));
            dc.StrokeRoundedRect(14.0f, 44.0f, w - 28.0f, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFEF6D6D"), 1.15f);
            string msg = (CounterExampleLabel != null && CounterExampleLabel != "") ? CounterExampleLabel : "死胡同 / 反例证伪态：当前构造缺少条件或触发几何/代数矛盾！";
            dc.DrawText("反例证伪层：" + msg, 24.0f, 49.0f, w - 48.0f, 16.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FFFFB0A8"));
        }
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 120.0f || h < 120.0f) { return; }

        if (CapstoneId >= 16 && CapstoneId <= 23) { MathGrade9DiagramRenderer.Render(dc, this, w, h); return; }
        if (CapstoneId > 0) { MathCapstoneDiagramRenderer.Render(dc, this, w, h); return; }

        if (Chapter == 1) { MathCh1TriangleRenderer.Render(dc, this, w, h); }
        else if (Chapter == 2) { MathCh2RealRenderer.Render(dc, this, w, h); }
        else if (Chapter == 3) { MathCh3PythagorasRenderer.Render(dc, this, w, h); }
        else if (Chapter == 4) { MathCh4CoordRenderer.Render(dc, this, w, h); }
        else if (Chapter == 5) { MathCh5LinearFuncRenderer.Render(dc, this, w, h); }
        else if (Chapter == 6 || Chapter == 7) { MathCh6StatsProbRenderer.Render(dc, this, w, h); }
        else if (Chapter == 8) { MathCh8ParallelogramRenderer.Render(dc, this, w, h); }
        else if (Chapter == 9) { MathCh9FractionRenderer.Render(dc, this, w, h); }
        else if (Chapter == 10) { MathCh10InverseFuncRenderer.Render(dc, this, w, h); }
        else { MathCh11RadicalRenderer.Render(dc, this, w, h); }
    }
}
