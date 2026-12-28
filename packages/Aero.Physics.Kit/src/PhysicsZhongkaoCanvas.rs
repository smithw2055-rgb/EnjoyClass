// @aero-asset guid=e4b83c11-9a20-4f7e-b134-8d2f6a901c02
module Aero.Physics.Kit;

import Aero.UI;
import RealScript.Math;

// Dedicated interactive MTSDF vector diagram stage for all 8 Jiangsu Zhongkao Physics Capstone Models (ZK-P01..ZK-P08).
public class PhysicsZhongkaoCanvas : CustomDrawElement
{
    public int ModelIndex { get; set; } = 0;       // 0..7 -> ZK-P01..ZK-P08
    public int CurrentStage { get; set; } = 0;     // 0=审题译码, 1=模型构造, 2=满分步骤, 3=避坑安检
    public bool AuxReveal { get; set; } = true;    // show forces / current / formula overlays
    public int CaseIndex { get; set; } = 0;        // 0 or 1: dual-state toggle
    public bool CounterExampleOn { get; set; } = false;

    private float _t = 0.0f;

    public override string GetTypeName() { return "Aero.Physics.Kit.PhysicsZhongkaoCanvas"; }

    public void StepAnim(float dt)
    {
        _t = _t + dt;
        if (_t > 600.0f) { _t = 0.0f; }
        this.InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 60.0f || h < 60.0f) { return; }

        uint bg = ParseUtil.ParseColor("#FF081421");
        uint grid = ParseUtil.ParseColor("#FF102438");
        uint border = ParseUtil.ParseColor("#FF234B6E");
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, bg);

        float gx = 28.0f;
        while (gx < w) { dc.DrawLine(gx, 0.0f, gx, h, grid, 0.7f); gx = gx + 28.0f; }
        float gy = 28.0f;
        while (gy < h) { dc.DrawLine(0.0f, gy, w, gy, grid, 0.7f); gy = gy + 28.0f; }
        dc.StrokeRoundedRect(0.5f, 0.5f, w - 1.0f, h - 1.0f, 10.0f, 10.0f, border, 1.2f);

        if (ModelIndex == 0) { DrawP01Buoyancy(dc, w, h); }
        else if (ModelIndex == 1) { DrawP02PressureCut(dc, w, h); }
        else if (ModelIndex == 2) { DrawP03PulleyBuoyancy(dc, w, h); }
        else if (ModelIndex == 3) { DrawP04DynamicCircuit(dc, w, h); }
        else if (ModelIndex == 4) { DrawP05MultiGearPower(dc, w, h); }
        else if (ModelIndex == 5) { DrawP06SpecialMeasure(dc, w, h); }
        else if (ModelIndex == 6) { DrawP07SensorAlarm(dc, w, h); }
        else { DrawP08EnergyFlow(dc, w, h); }

        if (CounterExampleOn) { DrawPitfallBanner(dc, w, h); }
    }

    private void DrawArrow(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick)
    {
        dc.DrawLine(x0, y0, x1, y1, col, thick);
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 1.0f) { return; }
        float ux = dx / len;
        float uy = dy / len;
        float ax = x1 - ux * 8.0f - uy * 4.5f;
        float ay = y1 - uy * 8.0f + ux * 4.5f;
        float bx = x1 - ux * 8.0f + uy * 4.5f;
        float by = y1 - uy * 8.0f - ux * 4.5f;
        dc.DrawLine(x1, y1, ax, ay, col, thick);
        dc.DrawLine(x1, y1, bx, by, col, thick);
    }

    private void DrawPitfallBanner(DrawingContext dc, float w, float h)
    {
        string msg = "[警示] 易错陷阱：";
        if (ModelIndex == 0) { msg = "[警示] 反例陷阱：误以为石块扔水里液面上升！实际 V_排 从 600 cm³ 降至 200 cm³ → 液面下降 Δh=2 cm"; }
        else if (ModelIndex == 1) { msg = "[警示] 反例陷阱：圆台/叠加物绝不能直接套 p=ρgh；水平切去厚度必须校验 Δh < min(L_A, L_B)"; }
        else if (ModelIndex == 2) { msg = "[警示] 反例陷阱：水中打捞有用功是 (G-F_浮)h 而非 Gh；绳端功率 v_绳 = n·v_物 切勿漏乘 n"; }
        else if (ModelIndex == 3) { msg = "[警示] 反例陷阱：必须先看电压表测 R_2 还是测 R_1！若改测 R_1，满偏限制的是最大电流而非最大阻值"; }
        else if (ModelIndex == 4) { msg = "[警示] 反例陷阱：高温挡并联总功率 P_高 = P_1 + P_2，绝不能直接用 R_2 = U²/P_高 计算支路阻值！"; }
        else if (ModelIndex == 5) { msg = "[警示] 反例陷阱：第二步切换开关必须「保持滑片位置不动」；且测小灯泡功率严禁求平均值！"; }
        else if (ModelIndex == 6) { msg = "[警示] 反例陷阱：顶杆给浮子向下的反作用力，故 F_浮 = G + F（不是 F - G）；注意是否含线圈电阻"; }
        else { msg = "[警示] 反例陷阱：72 km/h 必须换算为 20 m/s；标准大气压下水沸腾最高 100 °C，不可算出 110 °C！"; }

        dc.FillRoundedRect(12.0f, h - 36.0f, w - 24.0f, 28.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#E847151E"));
        dc.StrokeRoundedRect(12.0f, h - 36.0f, w - 24.0f, 28.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFFF5C77"), 1.3f);
        dc.DrawText(msg, 20.0f, h - 32.0f, w - 40.0f, 22.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FFFFD6DC"), HorizontalAlignment.Left, VerticalAlignment.Center);
    }

    // ZK-P01: Boat & stone thrown into water (Case 0: stone in boat, Case 1: stone sunk)
    private void DrawP01Buoyancy(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint waterCol = ParseUtil.ParseColor("#552698D8");
        uint tankCol = ParseUtil.ParseColor("#FF8BBCE0");

        float bx = w * 0.14f;
        float bw = w * 0.42f;
        float by = 40.0f;
        float bh = h - 78.0f;
        float wave = Math.Sinf(_t * 2.5f) * 2.0f;
        float waterTop = CaseIndex == 0 ? (by + bh * 0.30f) : (by + bh * 0.48f);

        dc.FillRect(bx + 3.0f, waterTop + wave, bw - 6.0f, by + bh - waterTop - wave, waterCol);
        dc.DrawLine(bx + 3.0f, waterTop + wave, bx + bw - 3.0f, waterTop + wave, cyan, 2.0f);
        // Reference high water line
        dc.DrawLine(bx - 10.0f, by + bh * 0.30f, bx + bw + 14.0f, by + bh * 0.30f, amber, 1.2f);
        // Tank U-walls
        dc.DrawLine(bx, by, bx, by + bh, tankCol, 2.6f);
        dc.DrawLine(bx + bw, by, bx + bw, by + bh, tankCol, 2.6f);
        dc.DrawLine(bx, by + bh, bx + bw, by + bh, tankCol, 2.6f);

        // Boat
        float boatW = bw * 0.48f;
        float boatX = bx + (bw - boatW) * 0.5f;
        float boatY = CaseIndex == 0 ? (waterTop - 6.0f + wave) : (waterTop - 16.0f + wave);
        dc.FillRoundedRect(boatX, boatY, boatW, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF325978"));
        dc.StrokeRoundedRect(boatX, boatY, boatW, 24.0f, 6.0f, 6.0f, ink, 1.4f);
        dc.DrawText("轻质小船", boatX, boatY + 4.0f, boatW, 18.0f, "Droid Sans Fallback", 10.5f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Stone
        float stX = CaseIndex == 0 ? (boatX + boatW * 0.5f) : (bx + bw * 0.5f);
        float stY = CaseIndex == 0 ? (boatY - 8.0f) : (by + bh - 14.0f);
        dc.FillEllipse(stX, stY, 16.0f, 11.0f, ParseUtil.ParseColor("#FF9EAFC2"));
        dc.StrokeEllipse(stX, stY, 16.0f, 11.0f, ink, 1.2f);
        dc.DrawText("石", stX - 10.0f, stY - 9.0f, 20.0f, 18.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF0B1927"), HorizontalAlignment.Center, VerticalAlignment.Center);

        if (AuxReveal)
        {
            if (CaseIndex == 0)
            {
                DrawArrow(dc, stX - 24.0f, boatY + 18.0f, stX - 24.0f, boatY - 22.0f, teal, 2.0f);
                DrawArrow(dc, stX + 24.0f, boatY - 8.0f, stX + 24.0f, boatY + 26.0f, amber, 2.0f);
                dc.DrawText("F_浮1=G_石=6N", stX - 96.0f, boatY - 30.0f, 110.0f, 18.0f, "Droid Sans Fallback", 11.0f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
            }
            else
            {
                DrawArrow(dc, bx + bw + 8.0f, by + bh * 0.30f, bx + bw + 8.0f, waterTop, amber, 2.0f);
                dc.DrawText("Δh↓2cm", bx + bw + 14.0f, (by + bh * 0.30f + waterTop) * 0.5f - 9.0f, 80.0f, 18.0f, "Droid Sans Fallback", 11.5f, amber, HorizontalAlignment.Left, VerticalAlignment.Center);
                DrawArrow(dc, stX, stY - 10.0f, stX, stY - 36.0f, teal, 1.8f);
                dc.DrawText("F_浮2=2N", stX + 18.0f, stY - 30.0f, 80.0f, 18.0f, "Droid Sans Fallback", 10.8f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
            }
        }

        // Right comparison panel
        float rx = w * 0.62f;
        float rw = w * 0.34f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA0E2133"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF2A5278"), 1.0f);
        dc.DrawText(CaseIndex == 0 ? "状态①：石在船上（漂浮）" : "状态②：石沉水底（浸没）", rx + 10.0f, 32.0f, rw - 20.0f, 22.0f, "Droid Sans Fallback", 12.2f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("V_排1 = m/ρ_水 = 600 cm³", rx + 10.0f, 62.0f, rw - 20.0f, 20.0f, "Droid Sans Fallback", 11.2f, CaseIndex == 0 ? amber : ink, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("V_排2 = m/ρ_石 = 200 cm³", rx + 10.0f, 86.0f, rw - 20.0f, 20.0f, "Droid Sans Fallback", 11.2f, CaseIndex == 1 ? teal : ink, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("ΔV_排 = 400 cm³ (减小)", rx + 10.0f, 114.0f, rw - 20.0f, 20.0f, "Droid Sans Fallback", 11.2f, amber, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("Δh = ΔV_排/S = 2 cm ↓", rx + 10.0f, 138.0f, rw - 20.0f, 20.0f, "Droid Sans Fallback", 11.4f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("Δp = ρ_水gΔh = 200 Pa", rx + 10.0f, 162.0f, rw - 20.0f, 20.0f, "Droid Sans Fallback", 11.4f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
    }

    // ZK-P02: Cubes A & B cut comparison (Case 0: horizontal equal Δh, Case 1: equal Δm)
    private void DrawP02PressureCut(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        float baseY = h - 54.0f;
        dc.DrawLine(20.0f, baseY, w * 0.62f, baseY, ParseUtil.ParseColor("#FF78A3C4"), 2.4f);

        float aSize = 112.0f;
        float bSize = 56.0f;
        float aX = w * 0.10f;
        float bX = aX + aSize + 44.0f;

        // Cube A
        dc.FillRect(aX, baseY - aSize, aSize, aSize, ParseUtil.ParseColor("#4438E2FF"));
        dc.StrokeRoundedRect(aX, baseY - aSize, aSize, aSize, 2.0f, 2.0f, cyan, 1.8f);
        // Cube B
        dc.FillRect(bX, baseY - bSize, bSize, bSize, ParseUtil.ParseColor("#44FFB84D"));
        dc.StrokeRoundedRect(bX, baseY - bSize, bSize, bSize, 2.0f, 2.0f, amber, 1.8f);

        // Cut highlight
        float cutA = CaseIndex == 0 ? 28.0f : 14.0f;
        float cutB = CaseIndex == 0 ? 28.0f : 28.0f;
        float pulse = 0.55f + 0.35f * Math.Sinf(_t * 3.0f);
        uint cutCol = ParseUtil.ParseColor(pulse > 0.6f ? "#88FF5C77" : "#55FF5C77");
        dc.FillRect(aX + 1.0f, baseY - aSize + 1.0f, aSize - 2.0f, cutA, cutCol);
        dc.FillRect(bX + 1.0f, baseY - bSize + 1.0f, bSize - 2.0f, cutB, cutCol);
        dc.DrawLine(aX - 10.0f, baseY - aSize + cutA, aX + aSize + 10.0f, baseY - aSize + cutA, ParseUtil.ParseColor("#FFFF5C77"), 1.6f);
        dc.DrawLine(bX - 10.0f, baseY - bSize + cutB, bX + bSize + 10.0f, baseY - bSize + cutB, ParseUtil.ParseColor("#FFFF5C77"), 1.6f);

        dc.DrawText("A (L=0.2m, ρ)", aX, baseY - 24.0f, aSize, 20.0f, "Droid Sans Fallback", 10.5f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);
        dc.DrawText("B (0.1m, 2ρ)", bX - 10.0f, baseY - 22.0f, bSize + 20.0f, 20.0f, "Droid Sans Fallback", 10.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        float rx = w * 0.64f;
        float rw = w * 0.33f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA0E2133"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF2A5278"), 1.0f);
        dc.DrawText(CaseIndex == 0 ? "工况①：水平切等厚 Δh" : "工况②：水平切等重 Δm", rx + 10.0f, 32.0f, rw - 20.0f, 22.0f, "Droid Sans Fallback", 12.0f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("原压强相等：p_A = p_B", rx + 10.0f, 60.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, ink, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("ρ_A : ρ_B = L_B : L_A = 1:2", rx + 10.0f, 84.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber, HorizontalAlignment.Left, VerticalAlignment.Center);
        if (CaseIndex == 0)
        {
            dc.DrawText("Δp = ρgΔh ∝ ρ", rx + 10.0f, 112.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
            dc.DrawText("Δp_A : Δp_B = 1 : 2", rx + 10.0f, 136.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.6f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
            dc.DrawText("剩余：p_A'(3000) > p_B'(2000)", rx + 10.0f, 160.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Left, VerticalAlignment.Center);
        }
        else
        {
            dc.DrawText("Δp = Δmg/S ∝ 1/S", rx + 10.0f, 112.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
            dc.DrawText("S_A = 4 S_B → Δp_A < Δp_B", rx + 10.0f, 136.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.0f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
            dc.DrawText("剩余：p_A' > p_B'", rx + 10.0f, 160.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.4f, amber, HorizontalAlignment.Left, VerticalAlignment.Center);
        }
    }

    // ZK-P03: Pulley system lifting metal block (Case 0: submerged in water, Case 1: in air)
    private void DrawP03PulleyBuoyancy(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        float cx = w * 0.28f;
        float topY = 22.0f;
        float bob = Math.Sinf(_t * 2.2f) * 3.0f;

        // Ceiling & fixed pulley
        dc.DrawLine(cx - 56.0f, topY, cx + 56.0f, topY, ink, 2.4f);
        dc.DrawLine(cx, topY, cx, topY + 24.0f, ink, 2.0f);
        dc.StrokeEllipse(cx, topY + 34.0f, 14.0f, 14.0f, cyan, 2.0f);

        // Moving pulley
        float mpY = CaseIndex == 0 ? (topY + 96.0f + bob) : (topY + 72.0f + bob);
        dc.StrokeEllipse(cx, mpY, 14.0f, 14.0f, amber, 2.0f);

        // 3 rope strands (n=3)
        dc.DrawLine(cx - 14.0f, topY + 34.0f, cx - 14.0f, mpY, ink, 1.5f);
        dc.DrawLine(cx + 14.0f, topY + 34.0f, cx + 14.0f, mpY, ink, 1.5f);
        dc.DrawLine(cx + 28.0f, topY + 24.0f, cx + 28.0f, mpY - 8.0f, teal, 1.8f);
        DrawArrow(dc, cx + 28.0f, mpY - 12.0f, cx + 28.0f, topY + 10.0f, teal, 2.0f);
        dc.DrawText(CaseIndex == 0 ? "F_1=173.3N" : "F_2=240N", cx + 34.0f, topY + 14.0f, 92.0f, 18.0f, "Consolas", 11.0f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);

        // Water tank at bottom
        float waterY = h - 78.0f;
        dc.FillRect(cx - 64.0f, waterY, 128.0f, 44.0f, ParseUtil.ParseColor("#442698D8"));
        dc.DrawLine(cx - 64.0f, waterY, cx + 64.0f, waterY, cyan, 1.6f);

        // Metal block
        float blkY = CaseIndex == 0 ? (waterY + 10.0f + bob) : (mpY + 26.0f);
        dc.DrawLine(cx, mpY + 14.0f, cx, blkY, ink, 2.0f);
        dc.FillRoundedRect(cx - 22.0f, blkY, 44.0f, 26.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF4A6B88"));
        dc.StrokeRoundedRect(cx - 22.0f, blkY, 44.0f, 26.0f, 4.0f, 4.0f, ink, 1.4f);
        dc.DrawText("600N", cx - 22.0f, blkY + 4.0f, 44.0f, 18.0f, "Consolas", 10.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        if (AuxReveal && CaseIndex == 0)
        {
            DrawArrow(dc, cx - 34.0f, blkY + 24.0f, cx - 34.0f, blkY - 8.0f, cyan, 1.8f);
            dc.DrawText("F_浮=200N", cx - 98.0f, blkY - 4.0f, 66.0f, 18.0f, "Droid Sans Fallback", 10.2f, cyan, HorizontalAlignment.Right, VerticalAlignment.Center);
        }

        float rx = w * 0.56f;
        float rw = w * 0.40f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA0E2133"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF2A5278"), 1.0f);
        dc.DrawText(CaseIndex == 0 ? "阶段①：完全浸没水中打捞" : "阶段②：完全离水空中提升", rx + 10.0f, 32.0f, rw - 20.0f, 22.0f, "Droid Sans Fallback", 12.0f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("绳段 n = 3，G_动 = 120 N", rx + 10.0f, 60.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, ink, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText(CaseIndex == 0 ? "有效载荷 F_拉 = G-F_浮 = 400N" : "有效载荷 F_拉 = G = 600 N", rx + 10.0f, 86.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText(CaseIndex == 0 ? "η_1 = 400/(400+120) ≈ 76.9%" : "η_2 = 600/(600+120) ≈ 83.3%", rx + 10.0f, 114.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("P_2 = F_2·(3v_物) = 240×1.5 = 360W", rx + 10.0f, 142.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
    }

    // ZK-P04: Dynamic circuit safety bounds (Case 0: I_max at R2=0, Case 1: U2_max=3V at R2=10)
    private void DrawP04DynamicCircuit(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");

        float x0 = 32.0f;
        float x1 = w * 0.56f;
        float yTop = 52.0f;
        float yBot = h - 60.0f;

        // Series loop
        dc.DrawLine(x0, yTop, x1, yTop, ink, 1.8f);
        dc.DrawLine(x1, yTop, x1, yBot, ink, 1.8f);
        dc.DrawLine(x0, yBot, x1, yBot, ink, 1.8f);
        dc.DrawLine(x0, yTop, x0, yBot, ink, 1.8f);

        // Power source 6V on bottom
        float pm = (x0 + x1) * 0.5f;
        dc.FillRect(pm - 18.0f, yBot - 10.0f, 36.0f, 20.0f, ParseUtil.ParseColor("#FF081421"));
        dc.DrawLine(pm - 6.0f, yBot - 12.0f, pm - 6.0f, yBot + 12.0f, amber, 2.4f);
        dc.DrawLine(pm + 6.0f, yBot - 6.0f, pm + 6.0f, yBot + 6.0f, amber, 3.2f);
        dc.DrawText("U = 6V", pm - 28.0f, yBot + 8.0f, 56.0f, 18.0f, "Consolas", 11.0f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);

        // R1 on top-left
        float r1X = x0 + 34.0f;
        dc.FillRoundedRect(r1X, yTop - 11.0f, 64.0f, 22.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF143252"));
        dc.StrokeRoundedRect(r1X, yTop - 11.0f, 64.0f, 22.0f, 3.0f, 3.0f, cyan, 1.6f);
        dc.DrawText("R1=10Ω", r1X, yTop - 10.0f, 64.0f, 20.0f, "Droid Sans Fallback", 10.4f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        // R2 slider on top-right
        float r2X = r1X + 94.0f;
        float r2W = 80.0f;
        dc.FillRoundedRect(r2X, yTop - 11.0f, r2W, 22.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF2A2616"));
        dc.StrokeRoundedRect(r2X, yTop - 11.0f, r2W, 22.0f, 3.0f, 3.0f, amber, 1.6f);
        dc.DrawText("R2 (50Ω)", r2X, yTop - 10.0f, r2W, 20.0f, "Droid Sans Fallback", 10.2f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);
        float sliderX = CaseIndex == 0 ? (r2X + 8.0f) : (r2X + r2W * 0.45f);
        DrawArrow(dc, sliderX, yTop - 28.0f, sliderX, yTop - 11.0f, teal, 2.0f);

        // Voltmeter across R2
        float vmY = yTop + 42.0f;
        dc.DrawLine(r2X + 4.0f, yTop + 11.0f, r2X + 4.0f, vmY, teal, 1.4f);
        dc.DrawLine(r2X + r2W - 4.0f, yTop + 11.0f, r2X + r2W - 4.0f, vmY, teal, 1.4f);
        dc.DrawLine(r2X + 4.0f, vmY, r2X + r2W - 4.0f, vmY, teal, 1.4f);
        dc.FillEllipse(r2X + r2W * 0.5f, vmY, 14.0f, 14.0f, ParseUtil.ParseColor("#FF0B2430"));
        dc.StrokeEllipse(r2X + r2W * 0.5f, vmY, 14.0f, 14.0f, teal, 1.8f);
        dc.DrawText("V", r2X + r2W * 0.5f - 10.0f, vmY - 10.0f, 20.0f, 20.0f, "Consolas", 12.0f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Ammeter on left wire
        float amY = (yTop + yBot) * 0.5f;
        dc.FillEllipse(x0, amY, 13.0f, 13.0f, ParseUtil.ParseColor("#FF102438"));
        dc.StrokeEllipse(x0, amY, 13.0f, 13.0f, cyan, 1.8f);
        dc.DrawText("A", x0 - 10.0f, amY - 10.0f, 20.0f, 20.0f, "Consolas", 12.0f, cyan, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Animated current dot
        if (AuxReveal)
        {
            float frac = (_t * 0.35f) - (float)(int)(_t * 0.35f);
            float dotX = x0 + frac * (x1 - x0);
            dc.FillEllipse(dotX, yBot, 4.0f, 4.0f, cyan);
        }

        // Right safety bounds readout
        float rx = w * 0.60f;
        float rw = w * 0.37f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA0E2133"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF2A5278"), 1.0f);
        dc.DrawText(CaseIndex == 0 ? "极限①：最大电流定 R2_min" : "极限②：V表满偏定 R2_max", rx + 10.0f, 32.0f, rw - 20.0f, 22.0f, "Droid Sans Fallback", 11.8f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("电流锁：I ≤ min(0.6, 1) = 0.6A", rx + 10.0f, 60.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, CaseIndex == 0 ? amber : ink, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("→ R2_min = 6/0.6 - 10 = 0 Ω", rx + 10.0f, 84.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("电压锁：U2 ≤ 3V → U1 ≥ 3V", rx + 10.0f, 112.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, CaseIndex == 1 ? amber : ink, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("→ R2_max = 10 Ω (安全 0~10Ω)", rx + 10.0f, 136.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("P1 范围：0.9 W ~ 3.6 W", rx + 10.0f, 162.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.0f, ink, HorizontalAlignment.Left, VerticalAlignment.Center);
    }

    // ZK-P05: 3-gear electric cooker (Case 0: High parallel, Case 1: Low series)
    private void DrawP05MultiGearPower(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint red = ParseUtil.ParseColor("#FFFF6B6B");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");

        float cx = w * 0.28f;
        float cy = h * 0.45f;
        if (CaseIndex == 0)
        {
            // Parallel High Gear
            dc.DrawLine(cx - 100.0f, cy, cx - 64.0f, cy, ink, 2.0f);
            dc.DrawLine(cx + 64.0f, cy, cx + 100.0f, cy, ink, 2.0f);
            dc.DrawLine(cx - 64.0f, cy - 32.0f, cx - 64.0f, cy + 32.0f, red, 2.0f);
            dc.DrawLine(cx + 64.0f, cy - 32.0f, cx + 64.0f, cy + 32.0f, red, 2.0f);
            dc.DrawLine(cx - 64.0f, cy - 32.0f, cx + 64.0f, cy - 32.0f, red, 2.0f);
            dc.DrawLine(cx - 64.0f, cy + 32.0f, cx + 64.0f, cy + 32.0f, amber, 2.0f);

            dc.FillRoundedRect(cx - 38.0f, cy - 43.0f, 76.0f, 22.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF3B1A22"));
            dc.StrokeRoundedRect(cx - 38.0f, cy - 43.0f, 76.0f, 22.0f, 4.0f, 4.0f, red, 1.6f);
            dc.DrawText("R1=100Ω", cx - 38.0f, cy - 42.0f, 76.0f, 20.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

            dc.FillRoundedRect(cx - 38.0f, cy + 21.0f, 76.0f, 22.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF3D2A14"));
            dc.StrokeRoundedRect(cx - 38.0f, cy + 21.0f, 76.0f, 22.0f, 4.0f, 4.0f, amber, 1.6f);
            dc.DrawText("R2=66.7Ω", cx - 38.0f, cy + 22.0f, 76.0f, 20.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.DrawText("并联高温挡：P_高 = P1+P2 = 1210W", cx - 120.0f, cy + 56.0f, 240.0f, 20.0f, "Droid Sans Fallback", 11.4f, red, HorizontalAlignment.Center, VerticalAlignment.Center);
        }
        else
        {
            // Series Low Gear
            dc.DrawLine(cx - 110.0f, cy, cx + 110.0f, cy, teal, 2.0f);
            dc.FillRoundedRect(cx - 84.0f, cy - 12.0f, 72.0f, 24.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF123648"));
            dc.StrokeRoundedRect(cx - 84.0f, cy - 12.0f, 72.0f, 24.0f, 4.0f, 4.0f, cyan, 1.6f);
            dc.DrawText("R1=100Ω", cx - 84.0f, cy - 11.0f, 72.0f, 22.0f, "Droid Sans Fallback", 10.5f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

            dc.FillRoundedRect(cx + 12.0f, cy - 12.0f, 72.0f, 24.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF123648"));
            dc.StrokeRoundedRect(cx + 12.0f, cy - 12.0f, 72.0f, 24.0f, 4.0f, 4.0f, teal, 1.6f);
            dc.DrawText("R2=66.7Ω", cx + 12.0f, cy - 11.0f, 72.0f, 22.0f, "Droid Sans Fallback", 10.5f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.DrawText("串联低温挡：R_串=166.7Ω → 290.4W", cx - 124.0f, cy + 36.0f, 248.0f, 20.0f, "Droid Sans Fallback", 11.4f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);
        }

        float rx = w * 0.58f;
        float rw = w * 0.39f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA0E2133"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF2A5278"), 1.0f);
        dc.DrawText("220V 三挡功率速算阶梯", rx + 10.0f, 32.0f, rw - 20.0f, 22.0f, "Droid Sans Fallback", 12.0f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("• 高温(并联)：1210 W (R并=40Ω)", rx + 10.0f, 64.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, red, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("• 中温(仅R1)：484 W (R1=100Ω)", rx + 10.0f, 92.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, amber, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("• 低温(串联)：290.4 W (R串=500/3Ω)", rx + 10.0f, 120.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("铁律：U恒定 → P = U²/R_总", rx + 10.0f, 152.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
    }

    // ZK-P06: Special measurement (Case 0: Ammeter+R0 parallel, Case 1: Voltmeter+R0 series)
    private void DrawP06SpecialMeasure(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");

        float cx = w * 0.28f;
        float cy = h * 0.44f;
        if (CaseIndex == 0)
        {
            dc.DrawLine(cx - 90.0f, cy, cx - 56.0f, cy, ink, 1.8f);
            dc.DrawLine(cx + 56.0f, cy, cx + 90.0f, cy, ink, 1.8f);
            dc.DrawLine(cx - 56.0f, cy - 34.0f, cx - 56.0f, cy + 34.0f, cyan, 1.8f);
            dc.DrawLine(cx + 56.0f, cy - 34.0f, cx + 56.0f, cy + 34.0f, cyan, 1.8f);
            dc.DrawLine(cx - 56.0f, cy - 34.0f, cx + 56.0f, cy - 34.0f, cyan, 1.8f);
            dc.DrawLine(cx - 56.0f, cy + 34.0f, cx + 56.0f, cy + 34.0f, amber, 1.8f);

            // Bulb L on top
            dc.FillEllipse(cx, cy - 34.0f, 15.0f, 15.0f, ParseUtil.ParseColor("#FF2E2A14"));
            dc.StrokeEllipse(cx, cy - 34.0f, 15.0f, 15.0f, amber, 1.8f);
            dc.DrawText("L", cx - 8.0f, cy - 44.0f, 16.0f, 20.0f, "Consolas", 12.0f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);

            // R0 + A on bottom
            dc.FillRoundedRect(cx - 38.0f, cy + 23.0f, 44.0f, 22.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF143252"));
            dc.StrokeRoundedRect(cx - 38.0f, cy + 23.0f, 44.0f, 22.0f, 3.0f, 3.0f, cyan, 1.5f);
            dc.DrawText("R0", cx - 38.0f, cy + 24.0f, 44.0f, 20.0f, "Consolas", 11.0f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.FillEllipse(cx + 26.0f, cy + 34.0f, 12.0f, 12.0f, ParseUtil.ParseColor("#FF0B2430"));
            dc.StrokeEllipse(cx + 26.0f, cy + 34.0f, 12.0f, 12.0f, teal, 1.8f);
            dc.DrawText("A", cx + 18.0f, cy + 25.0f, 16.0f, 18.0f, "Consolas", 11.0f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);

            dc.DrawText("安阻法：L // R0，调滑变使 I_0 = 0.25A", cx - 122.0f, cy + 62.0f, 244.0f, 20.0f, "Droid Sans Fallback", 11.2f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);
        }
        else
        {
            dc.DrawLine(cx - 102.0f, cy, cx + 102.0f, cy, cyan, 1.8f);
            dc.FillEllipse(cx - 46.0f, cy, 15.0f, 15.0f, ParseUtil.ParseColor("#FF2E2A14"));
            dc.StrokeEllipse(cx - 46.0f, cy, 15.0f, 15.0f, amber, 1.8f);
            dc.DrawText("L", cx - 54.0f, cy - 10.0f, 16.0f, 20.0f, "Consolas", 12.0f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);

            dc.FillRoundedRect(cx + 16.0f, cy - 11.0f, 54.0f, 22.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF143252"));
            dc.StrokeRoundedRect(cx + 16.0f, cy - 11.0f, 54.0f, 22.0f, 3.0f, 3.0f, cyan, 1.6f);
            dc.DrawText("R0", cx + 16.0f, cy - 10.0f, 54.0f, 20.0f, "Consolas", 11.0f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

            dc.DrawLine(cx - 64.0f, cy, cx - 64.0f, cy - 40.0f, teal, 1.4f);
            dc.DrawLine(cx - 28.0f, cy, cx - 28.0f, cy - 40.0f, teal, 1.4f);
            dc.DrawLine(cx - 64.0f, cy - 40.0f, cx - 28.0f, cy - 40.0f, teal, 1.4f);
            dc.FillEllipse(cx - 46.0f, cy - 40.0f, 12.0f, 12.0f, ParseUtil.ParseColor("#FF0B2430"));
            dc.StrokeEllipse(cx - 46.0f, cy - 40.0f, 12.0f, 12.0f, teal, 1.8f);
            dc.DrawText("V", cx - 54.0f, cy - 49.0f, 16.0f, 18.0f, "Consolas", 11.0f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.DrawText("伏阻法：L 与 R0 串联，滑片不动改测 U_总", cx - 122.0f, cy + 36.0f, 244.0f, 20.0f, "Droid Sans Fallback", 11.2f, cyan, HorizontalAlignment.Center, VerticalAlignment.Center);
        }

        float rx = w * 0.57f;
        float rw = w * 0.40f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA0E2133"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF2A5278"), 1.0f);
        dc.DrawText(CaseIndex == 0 ? "安阻法（缺V表 · 并联造等压）" : "伏阻法（缺A表 · 串联造等流）", rx + 10.0f, 32.0f, rw - 20.0f, 22.0f, "Droid Sans Fallback", 11.6f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("① I_0 = U_额/R_0 = 2.5/10 = 0.25A", rx + 10.0f, 64.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, amber, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("② 滑片不动，测干路 I_总 = 0.55A", rx + 10.0f, 92.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, ink, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("③ I_额 = I_总 - I_0 = 0.30 A", rx + 10.0f, 120.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("④ P_额 = 2.5V × 0.30A = 0.75 W", rx + 10.0f, 148.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.0f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
    }

    // ZK-P07: Buoyancy + Piezoresistive sensor alarm (Case 0: normal water level, Case 1: alarm triggered)
    private void DrawP07SensorAlarm(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint red = ParseUtil.ParseColor("#FFFF5C77");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");

        float tx = 26.0f;
        float tw = w * 0.36f;
        float ty = 52.0f;
        float th = h - 94.0f;
        float waterY = CaseIndex == 0 ? (ty + th * 0.56f) : (ty + th * 0.28f);

        dc.FillRect(tx + 2.0f, waterY, tw - 4.0f, ty + th - waterY, ParseUtil.ParseColor("#442698D8"));
        dc.DrawLine(tx + 2.0f, waterY, tx + tw - 2.0f, waterY, cyan, 1.8f);
        dc.DrawLine(tx, ty, tx, ty + th, ink, 2.0f);
        dc.DrawLine(tx + tw, ty, tx + tw, ty + th, ink, 2.0f);
        dc.DrawLine(tx, ty + th, tx + tw, ty + th, ink, 2.0f);

        // Sensor RF at top
        float midX = tx + tw * 0.5f;
        dc.FillRoundedRect(midX - 28.0f, ty - 24.0f, 56.0f, 20.0f, 4.0f, 4.0f, CaseIndex == 1 ? ParseUtil.ParseColor("#FF4A1822") : ParseUtil.ParseColor("#FF1A3650"));
        dc.StrokeRoundedRect(midX - 28.0f, ty - 24.0f, 56.0f, 20.0f, 4.0f, 4.0f, CaseIndex == 1 ? red : amber, 1.6f);
        dc.DrawText("压敏R_F", midX - 28.0f, ty - 23.0f, 56.0f, 18.0f, "Droid Sans Fallback", 10.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Float + rod
        float flTop = ty + 20.0f;
        float flH = th - 36.0f;
        dc.DrawLine(midX, ty - 4.0f, midX, flTop, amber, 2.6f);
        dc.FillRoundedRect(midX - 24.0f, flTop, 48.0f, flH, 5.0f, 5.0f, ParseUtil.ParseColor("#FF2E5474"));
        dc.StrokeRoundedRect(midX - 24.0f, flTop, 48.0f, flH, 5.0f, 5.0f, cyan, 1.4f);
        dc.DrawText("浮子\n4N", midX - 24.0f, flTop + 14.0f, 48.0f, 36.0f, "Droid Sans Fallback", 10.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Alarm indicator
        float ax = tx + tw + 24.0f;
        float pulse = 0.5f + 0.5f * Math.Sinf(_t * 6.0f);
        uint ledCol = CaseIndex == 1 ? (pulse > 0.4f ? red : amber) : ParseUtil.ParseColor("#FF243B50");
        dc.FillEllipse(ax + 16.0f, ty + 10.0f, 12.0f, 12.0f, ledCol);
        dc.StrokeEllipse(ax + 16.0f, ty + 10.0f, 12.0f, 12.0f, ink, 1.4f);
        dc.DrawText(CaseIndex == 1 ? "吸合报警!" : "待机监控", ax + 34.0f, ty, 80.0f, 20.0f, "Droid Sans Fallback", 11.2f, CaseIndex == 1 ? red : ink, HorizontalAlignment.Left, VerticalAlignment.Center);

        float rx = w * 0.54f;
        float rw = w * 0.43f;
        dc.FillRoundedRect(rx, 52.0f, rw, h - 98.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA0E2133"));
        dc.StrokeRoundedRect(rx, 52.0f, rw, h - 98.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF2A5278"), 1.0f);
        dc.DrawText("力→阻→电 逆向解链（6V, R0=10Ω）", rx + 10.0f, 58.0f, rw - 20.0f, 20.0f, "Droid Sans Fallback", 11.4f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("① I=0.2A → R_总=30Ω → R_F=20Ω", rx + 10.0f, 84.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, amber, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("② 50-2F=20 → 顶杆压力 F=15 N", rx + 10.0f, 108.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("③ F_浮 = G + F = 4+15 = 19 N", rx + 10.0f, 132.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText("④ h = F_浮/(ρgS) = 0.19m = 19cm", rx + 10.0f, 156.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, red, HorizontalAlignment.Left, VerticalAlignment.Center);
    }

    // ZK-P08: Multi-stage energy efficiency (Case 0: Electric kettle 80%, Case 1: Gasoline engine 40%)
    private void DrawP08EnergyFlow(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint red = ParseUtil.ParseColor("#FFFF6B6B");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");

        float bx = 24.0f;
        float bw = w - 48.0f;
        bool kettle = (CaseIndex == 0);
        float eff = kettle ? 0.80f : 0.40f;

        dc.DrawText(kettle ? "模块①：车载电热水壶能量流（η_电 = 80%）" : "模块②：混动发动机热效率能量流（η_油 = 40%）", bx, 20.0f, bw, 22.0f, "Droid Sans Fallback", 12.8f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);

        // Sankey bar
        float barY = 58.0f;
        float barH = 34.0f;
        dc.FillRoundedRect(bx, barY, bw, barH, 6.0f, 6.0f, ParseUtil.ParseColor("#FF15293B"));
        dc.FillRoundedRect(bx, barY, bw * eff, barH, 6.0f, 6.0f, ParseUtil.ParseColor("#AA1FA88A"));
        dc.FillRoundedRect(bx + bw * eff, barY, bw * (1.0f - eff), barH, 6.0f, 6.0f, ParseUtil.ParseColor("#99A63A48"));
        dc.StrokeRoundedRect(bx, barY, bw, barH, 6.0f, 6.0f, cyan, 1.2f);

        dc.DrawText(kettle ? "有用 Q_吸 = 3.36×10⁵ J (80%)" : "有用 W_有 = 5.4×10⁷ J (40%)", bx + 8.0f, barY + 6.0f, bw * eff - 12.0f, 22.0f, "Droid Sans Fallback", 11.2f, ink, HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.DrawText(kettle ? "散热 20%" : "尾气/散热损耗 60%", bx + bw * eff + 6.0f, barY + 6.0f, bw * (1.0f - eff) - 10.0f, 22.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FFFFD6DC"), HorizontalAlignment.Left, VerticalAlignment.Center);

        // Formula box
        dc.FillRoundedRect(bx, 110.0f, bw, h - 154.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA0E2133"));
        dc.StrokeRoundedRect(bx, 110.0f, bw, h - 154.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF2A5278"), 1.0f);
        if (kettle)
        {
            dc.DrawText("总耗电能：W_电 = Pt = 1500 W × 280 s = 4.20×10⁵ J", bx + 12.0f, 120.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.4f, amber, HorizontalAlignment.Left, VerticalAlignment.Center);
            dc.DrawText("水吸收热：Q_吸 = cmΔt = 4.2×10³ × 1.0 × (100-20) = 3.36×10⁵ J", bx + 12.0f, 146.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.4f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
            dc.DrawText("加热效率：η_电 = Q_吸 / W_电 = 80%", bx + 12.0f, 172.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.6f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        }
        else
        {
            dc.DrawText("速度换算：v = 72 km/h = 20 m/s，s = vt = 3.6×10⁴ m", bx + 12.0f, 120.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.4f, amber, HorizontalAlignment.Left, VerticalAlignment.Center);
            dc.DrawText("牵引有用功：W_有 = Fs = 1500 × 3.6×10⁴ = 5.4×10⁷ J", bx + 12.0f, 146.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.4f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
            dc.DrawText("汽油放热：Q_放 = mq = 3 × 4.5×10⁷ = 1.35×10⁸ J → η_油 = 40%", bx + 12.0f, 172.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.4f, red, HorizontalAlignment.Left, VerticalAlignment.Center);
        }
    }
}
