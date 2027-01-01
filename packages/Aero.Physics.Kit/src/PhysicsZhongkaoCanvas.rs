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

    private float Phase()
    {
        float cycles = _t * 0.32f;
        return cycles - (float)(int)cycles;
    }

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

        uint bg = ParseUtil.ParseColor("#FFF8F4EC");
        uint grid = ParseUtil.ParseColor("#FFECE5D7");
        uint border = ParseUtil.ParseColor("#FFD8D1C4");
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
        string msg = "注意 易错陷阱：";
        if (ModelIndex == 0) { msg = "注意 反例陷阱：误以为石块扔水里液面上升！实际 V_排 从 600 cm³ 降至 200 cm³ → 液面下降 Δh=2 cm"; }
        else if (ModelIndex == 1) { msg = "注意 反例陷阱：圆台/叠加物绝不能直接套 p=ρgh；水平切去厚度必须校验 Δh < min(L_A, L_B)"; }
        else if (ModelIndex == 2) { msg = "注意 反例陷阱：水中打捞有用功是 (G-F_浮)h 而非 Gh；绳端功率 v_绳 = n·v_物 切勿漏乘 n"; }
        else if (ModelIndex == 3) { msg = "注意 反例陷阱：必须先看电压表测 R_2 还是测 R_1！若改测 R_1，满偏限制的是最大电流而非最大阻值"; }
        else if (ModelIndex == 4) { msg = "注意 反例陷阱：高温挡并联总功率 P_高 = P_1 + P_2，绝不能直接用 R_2 = U²/P_高 计算支路阻值！"; }
        else if (ModelIndex == 5) { msg = "注意 反例陷阱：第二步切换开关必须「保持滑片位置不动」；且测小灯泡功率严禁求平均值！"; }
        else if (ModelIndex == 6) { msg = "注意 反例陷阱：顶杆给浮子向下的反作用力，故 F_浮 = G + F（不是 F - G）；注意是否含线圈电阻"; }
        else { msg = "注意 反例陷阱：72 km/h 必须换算为 20 m/s；标准大气压下水沸腾最高 100 °C，不可算出 110 °C！"; }

        dc.FillRoundedRect(12.0f, h - 36.0f, w - 24.0f, 28.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFFBE9E6"));
        dc.StrokeRoundedRect(12.0f, h - 36.0f, w - 24.0f, 28.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFB63B32"), 1.3f);
        FormulaDraw.Text(dc, msg, 20.0f, h - 32.0f, w - 40.0f, 22.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FF8C2F24"), HorizontalAlignment.Left, VerticalAlignment.Center);
    }

    // ZK-P01: Boat & stone thrown into water (Case 0: stone in boat, Case 1: stone sunk)
    private void DrawP01Buoyancy(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FF9A5A12");
        uint teal = ParseUtil.ParseColor("#FF147A5E");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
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
        // Reference high water line + subtle 3D back rim
        dc.DrawLine(bx + 12.0f, by - 10.0f, bx + bw + 12.0f, by - 10.0f, ParseUtil.ParseColor("#668BBCE0"), 1.2f);
        dc.DrawLine(bx, by, bx + 12.0f, by - 10.0f, ParseUtil.ParseColor("#668BBCE0"), 1.2f);
        dc.DrawLine(bx + bw, by, bx + bw + 12.0f, by - 10.0f, ParseUtil.ParseColor("#668BBCE0"), 1.2f);
        dc.DrawLine(bx + bw + 12.0f, by - 10.0f, bx + bw + 12.0f, by + bh - 10.0f, ParseUtil.ParseColor("#448BBCE0"), 1.1f);
        dc.DrawLine(bx + bw, by + bh, bx + bw + 12.0f, by + bh - 10.0f, ParseUtil.ParseColor("#448BBCE0"), 1.1f);
        Wireframe3DApparatus.DrawDashed(dc, bx - 6.0f, by + bh * 0.30f, bx + bw + 8.0f, by + bh * 0.30f, amber, 1.25f, 6.0f);
        FormulaDraw.Text(dc, "h₁", bx - 24.0f, by + bh * 0.30f - 10.0f, 20.0f, 18.0f, "Consolas", 10.5f, amber, HorizontalAlignment.Right, VerticalAlignment.Center);
        // Tank U-walls
        dc.DrawLine(bx, by, bx, by + bh, tankCol, 2.6f);
        dc.DrawLine(bx + bw, by, bx + bw, by + bh, tankCol, 2.6f);
        dc.DrawLine(bx, by + bh, bx + bw, by + bh, tankCol, 2.6f);

        // Boat (3D hull shading + rim)
        float boatW = bw * 0.48f;
        float boatX = bx + (bw - boatW) * 0.5f;
        float boatY = CaseIndex == 0 ? (waterTop - 6.0f + wave) : (waterTop - 16.0f + wave);
        dc.FillRoundedRect(boatX, boatY, boatW, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFDCEEF3"));
        dc.DrawLine(boatX + 4.0f, boatY + 2.0f, boatX + boatW - 4.0f, boatY + 2.0f, ParseUtil.ParseColor("#AAFFFFFF"), 1.6f);
        dc.StrokeRoundedRect(boatX, boatY, boatW, 24.0f, 6.0f, 6.0f, ink, 1.4f);
        FormulaDraw.Text(dc, "轻质小船", boatX, boatY + 4.0f, boatW, 18.0f, "Droid Sans Fallback", 10.5f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Stone
        float stX = CaseIndex == 0 ? (boatX + boatW * 0.5f) : (bx + bw * 0.5f);
        float stY = CaseIndex == 0 ? (boatY - 8.0f) : (by + bh - 14.0f);
        dc.FillEllipse(stX, stY, 16.0f, 11.0f, ParseUtil.ParseColor("#FF9EAFC2"));
        dc.StrokeEllipse(stX, stY, 16.0f, 11.0f, ink, 1.2f);
        FormulaDraw.Text(dc, "石", stX - 10.0f, stY - 9.0f, 20.0f, 18.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FFF9F6F0"), HorizontalAlignment.Center, VerticalAlignment.Center);

        if (AuxReveal)
        {
            if (CaseIndex == 0)
            {
                DrawArrow(dc, stX - 24.0f, boatY + 18.0f, stX - 24.0f, boatY - 22.0f, teal, 2.0f);
                DrawArrow(dc, stX + 24.0f, boatY - 8.0f, stX + 24.0f, boatY + 26.0f, amber, 2.0f);
                FormulaDraw.Text(dc, "F_{浮1}=G_{石}=6 N", stX - 96.0f, boatY - 30.0f, 100.0f, 18.0f, "Droid Sans Fallback", 11.0f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
            }
            else
            {
                DrawArrow(dc, bx + bw + 8.0f, by + bh * 0.30f, bx + bw + 8.0f, waterTop, amber, 2.0f);
                FormulaDraw.Text(dc, "Δh↓2cm", bx + bw + 14.0f, (by + bh * 0.30f + waterTop) * 0.5f - 9.0f, 80.0f, 18.0f, "Droid Sans Fallback", 11.5f, amber, HorizontalAlignment.Left, VerticalAlignment.Center);
                DrawArrow(dc, stX, stY - 10.0f, stX, stY - 36.0f, teal, 1.8f);
                FormulaDraw.Text(dc, "F_{浮2}=2 N", stX + 18.0f, stY - 30.0f, 100.0f, 18.0f, "Droid Sans Fallback", 10.8f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
            }
        }

        // Right comparison panel
        float rx = w * 0.62f;
        float rw = w * 0.34f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#F5FEFDFB"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
        FormulaDraw.Text(dc, CaseIndex == 0 ? "状态①：石在船上（漂浮）" : "状态②：石沉水底（浸没）", rx + 10.0f, 32.0f, rw - 20.0f, 22.0f, "Droid Sans Fallback", 12.2f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        FormulaDraw.Text(dc, CaseIndex == 0 ? "核心关系：F_浮1 = G_船 + G_石" : "核心关系：石块排开自身体积 V_石", rx + 10.0f, 60.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, ParseUtil.ParseColor("#FF5C6670"), HorizontalAlignment.Left, VerticalAlignment.Center);
        if (AuxReveal) { FormulaDraw.Text(dc, "V_{排1} = m/ρ_{水} = 600 cm^{3}", rx + 10.0f, 84.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, CaseIndex == 0 ? amber : ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "V_{排2} = m/ρ_{石} = 200 cm^{3}", rx + 10.0f, 108.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, CaseIndex == 1 ? teal : ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "ΔV_排 = 400 cm³ (减小)", rx + 10.0f, 134.0f, rw - 20.0f, 20.0f, "Droid Sans Fallback", 11.2f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "Δh = ΔV_排/S = 2 cm ↓", rx + 10.0f, 158.0f, rw - 20.0f, 20.0f, "Droid Sans Fallback", 11.4f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "Δp = ρ_水gΔh = 200 Pa", rx + 10.0f, 182.0f, rw - 20.0f, 20.0f, "Droid Sans Fallback", 11.4f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage < 2) { FormulaDraw.Text(dc, "提示：点击「满分步骤」展开定量计算", rx + 10.0f, 146.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.2f, ParseUtil.ParseColor("#FF7A838C"), HorizontalAlignment.Left, VerticalAlignment.Center); }
    }

    // ZK-P02: Cubes A & B cut comparison (Case 0: horizontal equal Δh, Case 1: equal Δm)
    private void DrawP02PressureCut(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FF9A5A12");
        uint teal = ParseUtil.ParseColor("#FF147A5E");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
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
        float cutB = 28.0f;
        float pulse = 0.55f + 0.35f * Math.Sinf(_t * 3.0f);
        uint cutCol = ParseUtil.ParseColor(pulse > 0.6f ? "#88FF5C77" : "#55FF5C77");
        dc.FillRect(aX + 1.0f, baseY - aSize + 1.0f, aSize - 2.0f, cutA, cutCol);
        dc.FillRect(bX + 1.0f, baseY - bSize + 1.0f, bSize - 2.0f, cutB, cutCol);
        dc.DrawLine(aX - 10.0f, baseY - aSize + cutA, aX + aSize + 10.0f, baseY - aSize + cutA, ParseUtil.ParseColor("#FFB63B32"), 1.6f);
        dc.DrawLine(bX - 10.0f, baseY - bSize + cutB, bX + bSize + 10.0f, baseY - bSize + cutB, ParseUtil.ParseColor("#FFB63B32"), 1.6f);
        dc.FillEllipse(aX + aSize * Phase(), baseY - aSize + cutA, 4.0f, 4.0f, ink);
        dc.FillEllipse(bX + bSize * Phase(), baseY - bSize + cutB, 4.0f, 4.0f, ink);

        FormulaDraw.Text(dc, "A (L=0.2m, ρ)", aX, baseY - 24.0f, aSize, 20.0f, "Droid Sans Fallback", 10.5f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);
        FormulaDraw.Text(dc, "B (0.1m, 2ρ)", bX - 10.0f, baseY - 22.0f, bSize + 20.0f, 20.0f, "Droid Sans Fallback", 10.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        float rx = w * 0.64f;
        float rw = w * 0.33f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#F5FEFDFB"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
        FormulaDraw.Text(dc, CaseIndex == 0 ? "工况①：水平切等厚 Δh" : "工况②：水平切等重 Δm", rx + 10.0f, 32.0f, rw - 20.0f, 22.0f, "Droid Sans Fallback", 12.0f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        if (AuxReveal) { FormulaDraw.Text(dc, "原压强相等：p_A = p_B", rx + 10.0f, 60.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "ρ_A : ρ_B = L_B : L_A = 1:2", rx + 10.0f, 84.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CaseIndex == 0)
        {
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "Δp = ρgΔh ∝ ρ", rx + 10.0f, 112.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "Δp_A : Δp_B = 1 : 2", rx + 10.0f, 136.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.6f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "剩余：p_A'(3000) > p_B'(2000)", rx + 10.0f, 160.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        }
        else
        {
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "Δp = Δmg/S ∝ 1/S", rx + 10.0f, 112.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "S_A = 4 S_B → Δp_A < Δp_B", rx + 10.0f, 136.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.0f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "剩余：p_A' > p_B'", rx + 10.0f, 160.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.4f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        }
    }

    // ZK-P03: Pulley system lifting metal block (Case 0: submerged in water, Case 1: in air)
    private void DrawP03PulleyBuoyancy(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FF9A5A12");
        uint teal = ParseUtil.ParseColor("#FF147A5E");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float cx = w * 0.28f;
        float topY = 22.0f;
        float bob = Math.Sinf(_t * 2.2f) * 3.0f;

        // The rope starts at the moving block, passes over the fixed wheel,
        // under the moving wheel, and exits upward. The free end travels 3h.
        float fixedY = topY + 34.0f;
        float mpY = (CaseIndex == 0 ? h - 150.0f : h - 202.0f) + bob;
        float endY = topY + 34.0f + 3.0f * bob;
        dc.DrawLine(cx - 56.0f, topY, cx + 56.0f, topY, ink, 2.4f);
        dc.DrawLine(cx - 14.0f, topY, cx - 14.0f, fixedY, ink, 2.0f);
        dc.StrokeEllipse(cx - 14.0f, fixedY, 14.0f, 14.0f, cyan, 2.0f);
        dc.StrokeEllipse(cx + 14.0f, mpY, 14.0f, 14.0f, amber, 2.0f);
        dc.DrawLine(cx - 28.0f, fixedY, cx - 28.0f, mpY + 18.0f, ink, 1.6f);
        dc.DrawLine(cx - 28.0f, mpY + 18.0f, cx + 14.0f, mpY + 18.0f, amber, 2.4f);
        dc.DrawLine(cx + 14.0f, mpY, cx + 14.0f, mpY + 18.0f, amber, 2.4f);
        dc.DrawLine(cx, fixedY, cx, mpY, ink, 1.6f);
        dc.DrawLine(cx + 28.0f, mpY, cx + 28.0f, endY, ink, 1.6f);
        DrawArrow(dc, cx + 28.0f, endY, cx + 28.0f, endY - 21.0f, teal, 2.0f);
        FormulaDraw.Text(dc, CaseIndex == 0 ? "F_1≈173.3 N" : "F_2=240 N", cx + 34.0f, endY - 18.0f, 92.0f, 18.0f, "Droid Sans Fallback", 11.0f, teal);

        // Water tank at bottom
        float waterY = h - 88.0f;
        dc.FillRect(cx - 64.0f, waterY, 128.0f, 44.0f, ParseUtil.ParseColor("#442698D8"));
        dc.DrawLine(cx - 64.0f, waterY, cx + 64.0f, waterY, cyan, 1.6f);

        // Metal block
        float blkY = mpY + 72.0f;
        dc.DrawLine(cx, mpY + 18.0f, cx, blkY, ink, 2.0f);
        dc.FillRoundedRect(cx - 22.0f, blkY, 44.0f, 26.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFD4D8DC"));
        dc.StrokeRoundedRect(cx - 22.0f, blkY, 44.0f, 26.0f, 4.0f, 4.0f, ink, 1.4f);
        FormulaDraw.Text(dc, "600N", cx - 22.0f, blkY + 4.0f, 44.0f, 18.0f, "Consolas", 10.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        if (AuxReveal && CaseIndex == 0)
        {
            DrawArrow(dc, cx - 34.0f, blkY + 24.0f, cx - 34.0f, blkY - 8.0f, cyan, 1.8f);
            FormulaDraw.Text(dc, "F_浮=200N", cx - 98.0f, blkY - 4.0f, 66.0f, 18.0f, "Droid Sans Fallback", 10.2f, cyan, HorizontalAlignment.Right, VerticalAlignment.Center);
        }

        float rx = w * 0.56f;
        float rw = w * 0.40f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#F5FEFDFB"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
        FormulaDraw.Text(dc, CaseIndex == 0 ? "阶段①：完全浸没水中打捞" : "阶段②：完全离水空中提升", rx + 10.0f, 32.0f, rw - 20.0f, 22.0f, "Droid Sans Fallback", 12.0f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        if (AuxReveal) { FormulaDraw.Text(dc, "绳段 n = 3，G_动 = 120 N", rx + 10.0f, 60.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, CaseIndex == 0 ? "有效载荷 F_拉 = G-F_浮 = 400N" : "有效载荷 F_拉 = G = 600 N", rx + 10.0f, 86.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, CaseIndex == 0 ? "η_1 = 400/(400+120) ≈ 76.9%" : "η_2 = 600/(600+120) ≈ 83.3%", rx + 10.0f, 114.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, CaseIndex == 0 ? "F_1 = (400+120)/3 ≈ 173.3 N" : "P_2 = F_2·(3v_物) = 360 W", rx + 10.0f, 142.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center); }
    }

    // ZK-P04: Dynamic circuit safety bounds (Case 0: I_max at R2=0, Case 1: U2_max=3V at R2=10)
    private void DrawP04DynamicCircuit(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FF9A5A12");
        uint teal = ParseUtil.ParseColor("#FF147A5E");
        uint ink = ParseUtil.ParseColor("#FF1F252B");

        float x0 = 32.0f;
        float x1 = w * 0.56f;
        float yTop = 52.0f;
        float yBot = h - 60.0f;

        // Series loop
        // The right lead returns through the moving contact only.
        dc.DrawLine(x1, yTop - 28.0f, x1, yBot, ink, 1.8f);
        dc.DrawLine(x0, yBot, x1, yBot, ink, 1.8f);
        dc.DrawLine(x0, yTop, x0, yBot, ink, 1.8f);

        // Power source 6V on bottom
        float pm = (x0 + x1) * 0.5f;
        dc.FillRect(pm - 18.0f, yBot - 10.0f, 36.0f, 20.0f, ParseUtil.ParseColor("#FFF8F4EC"));
        dc.DrawLine(pm - 6.0f, yBot - 12.0f, pm - 6.0f, yBot + 12.0f, amber, 2.4f);
        dc.DrawLine(pm + 6.0f, yBot - 6.0f, pm + 6.0f, yBot + 6.0f, amber, 3.2f);
        FormulaDraw.Text(dc, "U = 6V", pm - 28.0f, yBot + 8.0f, 56.0f, 18.0f, "Consolas", 11.0f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);

        // R1 on top-left
        float r1X = x0 + 34.0f;
        dc.FillRoundedRect(r1X, yTop - 11.0f, 64.0f, 22.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFE6F3F8"));
        dc.StrokeRoundedRect(r1X, yTop - 11.0f, 64.0f, 22.0f, 3.0f, 3.0f, cyan, 1.6f);
        FormulaDraw.Text(dc, "R1=10Ω", r1X, yTop - 10.0f, 64.0f, 20.0f, "Droid Sans Fallback", 10.4f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        // R2 slider on top-right
        float r2X = r1X + 94.0f;
        float r2W = 80.0f;
        dc.FillRoundedRect(r2X, yTop - 11.0f, r2W, 22.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFFBF1E3"));
        dc.StrokeRoundedRect(r2X, yTop - 11.0f, r2W, 22.0f, 3.0f, 3.0f, amber, 1.6f);
        FormulaDraw.Text(dc, "R2 (50Ω)", r2X, yTop - 10.0f, r2W, 20.0f, "Droid Sans Fallback", 10.2f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);
        float sweep = 0.5f - 0.5f * Math.Cosf(_t * 1.35f);
        float resistance = CaseIndex == 0 ? 10.0f * (1.0f - sweep) : 10.0f * sweep;
        float sliderX = r2X + r2W * resistance / 50.0f;
        dc.DrawLine(x0, yTop, r1X, yTop, ink, 1.8f);
        dc.DrawLine(r1X + 64.0f, yTop, r2X, yTop, ink, 1.8f);
        dc.DrawLine(sliderX, yTop - 28.0f, x1, yTop - 28.0f, teal, 1.8f);
        FormulaDraw.Text(dc, "P", sliderX - 18.0f, yTop - 42.0f, 16.0f, 16.0f, "Consolas", 11.0f, teal);
        dc.FillEllipse(x1, yBot - 28.0f, 3.0f, 3.0f, amber);
        dc.FillEllipse(x1, yBot - 56.0f, 3.0f, 3.0f, amber);
        dc.DrawLine(x1, yBot - 28.0f, x1, yBot - 56.0f, amber, 2.4f);
        FormulaDraw.Text(dc, "S 闭合", x1 - 48.0f, yBot - 50.0f, 46.0f, 18.0f, "Droid Sans Fallback", 10.5f, amber);
        DrawArrow(dc, sliderX, yTop - 28.0f, sliderX, yTop - 11.0f, teal, 2.0f);

        // Voltmeter across R2
        float vmY = yTop + 42.0f;
        float leftTap = r2X - 12.0f;
        float rightTap = x1;
        dc.FillEllipse(leftTap, yTop, 3.0f, 3.0f, teal);
        dc.FillEllipse(rightTap, vmY, 3.0f, 3.0f, teal);
        dc.DrawLine(leftTap, yTop, leftTap, vmY, teal, 1.4f);
        dc.DrawLine(leftTap, vmY, rightTap, vmY, teal, 1.4f);
        dc.FillEllipse(r2X + r2W * 0.5f, vmY, 14.0f, 14.0f, ParseUtil.ParseColor("#FFFEFDFB"));
        dc.StrokeEllipse(r2X + r2W * 0.5f, vmY, 14.0f, 14.0f, teal, 1.8f);
        FormulaDraw.Text(dc, "V", r2X + r2W * 0.5f - 10.0f, vmY - 10.0f, 20.0f, 20.0f, "Consolas", 12.0f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Ammeter on left wire
        float amY = (yTop + yBot) * 0.5f;
        dc.FillEllipse(x0, amY, 13.0f, 13.0f, ParseUtil.ParseColor("#FFECE5D7"));
        dc.StrokeEllipse(x0, amY, 13.0f, 13.0f, cyan, 1.8f);
        FormulaDraw.Text(dc, "A", x0 - 10.0f, amY - 10.0f, 20.0f, 20.0f, "Consolas", 12.0f, cyan, HorizontalAlignment.Center, VerticalAlignment.Center);

        float current = 6.0f / (10.0f + resistance);
        FormulaDraw.Text(dc, "R₂=" + ((int)(resistance * 10.0f + 0.5f))/10.0f + " Ω   I≈" + ((int)(current * 100.0f + 0.5f))/100.0f + " A   U₂≈" + ((int)(current * resistance * 100.0f + 0.5f))/100.0f + " V", x0 + 22.0f, vmY + 24.0f, x1-x0-30.0f, 20.0f, "Droid Sans Fallback", 11.0f, teal);
        // Animated current dot
        if (AuxReveal)
        {
            float frac = (_t * 0.35f) - (float)(int)(_t * 0.35f);
            float dotX = x1 - frac * (x1 - x0);
            dc.FillEllipse(dotX, yBot, 4.0f, 4.0f, cyan);
        }

        // Right safety bounds readout
        float rx = w * 0.60f;
        float rw = w * 0.37f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#F5FEFDFB"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
        FormulaDraw.Text(dc, CaseIndex == 0 ? "极限①：最大电流定最小阻值" : "极限②：电压表满偏定最大阻值", rx + 10.0f, 32.0f, rw - 20.0f, 22.0f, "Droid Sans Fallback", 11.8f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        if (AuxReveal) { FormulaDraw.Text(dc, "电流锁：I ≤ min(0.6, 1) = 0.6A", rx + 10.0f, 60.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, CaseIndex == 0 ? amber : ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "R_{2,min} = 6/0.6 - 10 = 0 Ω", rx + 10.0f, 84.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "电压锁：U2 ≤ 3V → U1 ≥ 3V", rx + 10.0f, 112.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, CaseIndex == 1 ? amber : ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "R_{2,max} = 10 Ω", rx + 10.0f, 136.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "P1 范围：0.9 W ~ 3.6 W", rx + 10.0f, 162.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.0f, ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
    }

    // ZK-P05: 3-gear electric cooker with full GB circuit schematic (220V source, S1, S2, R1, R2)
    private void DrawP05MultiGearPower(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FF9A5A12");
        uint teal = ParseUtil.ParseColor("#FF147A5E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");

        float x0 = 28.0f;
        float x1 = w * 0.55f;
        float yTop = 58.0f;
        float yMid = 114.0f;
        float yBot = h - 68.0f;
        float pm = (x0 + x1) * 0.5f;

        // Outer loop & 220V source
        dc.DrawLine(x0, yTop, x0, yBot, ink, 1.9f);
        dc.DrawLine(x1, yTop, x1, yBot, ink, 1.9f);
        dc.DrawLine(x0, yBot, x1, yBot, ink, 1.9f);
        dc.FillRect(pm - 32.0f, yBot - 11.0f, 64.0f, 22.0f, ParseUtil.ParseColor("#FFF8F4EC"));
        dc.DrawLine(pm - 8.0f, yBot - 12.0f, pm - 8.0f, yBot + 12.0f, amber, 2.4f);
        dc.DrawLine(pm + 8.0f, yBot - 7.0f, pm + 8.0f, yBot + 7.0f, amber, 3.2f);
        FormulaDraw.Text(dc, "U = 220 V", pm - 38.0f, yBot + 10.0f, 76.0f, 18.0f, "Consolas", 10.6f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Main switch S1 on left bottom lead
        float s1x = x0 + 24.0f;
        dc.FillEllipse(s1x, yBot, 3.4f, 3.4f, red);
        dc.FillEllipse(s1x + 24.0f, yBot, 3.4f, 3.4f, red);
        dc.DrawLine(s1x, yBot, s1x + 24.0f, yBot, red, 2.4f);
        FormulaDraw.Text(dc, "S1(闭合)", s1x - 10.0f, yBot - 22.0f, 54.0f, 16.0f, "Droid Sans Fallback", 9.8f, red, HorizontalAlignment.Center, VerticalAlignment.Center);

        if (CaseIndex == 0)
        {
            // Parallel High Gear: S1 closed, S2 closed to R2 branch
            dc.DrawLine(x0, yTop, x1, yTop, red, 2.0f);
            dc.DrawLine(x0, yMid, x1, yMid, amber, 2.0f);
            dc.FillRoundedRect(pm - 32.0f, yTop - 12.0f, 72.0f, 24.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFFBE9E6"));
            dc.StrokeRoundedRect(pm - 32.0f, yTop - 12.0f, 72.0f, 24.0f, 4.0f, 4.0f, red, 1.6f);
            FormulaDraw.Text(dc, "R1=100Ω", pm - 32.0f, yTop - 11.0f, 72.0f, 22.0f, "Droid Sans Fallback", 10.4f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

            // Switch S2 on R2 branch (closed)
            float s2x = x0 + 24.0f;
            dc.FillEllipse(s2x, yMid, 3.4f, 3.4f, red);
            dc.FillEllipse(s2x + 24.0f, yMid, 3.4f, 3.4f, red);
            dc.DrawLine(s2x, yMid, s2x + 24.0f, yMid, red, 2.4f);
            FormulaDraw.Text(dc, "S2(闭合)", s2x - 10.0f, yMid - 22.0f, 54.0f, 16.0f, "Droid Sans Fallback", 9.8f, red, HorizontalAlignment.Center, VerticalAlignment.Center);

            dc.FillRoundedRect(pm - 32.0f, yMid - 12.0f, 72.0f, 24.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFFBF1E3"));
            dc.StrokeRoundedRect(pm - 32.0f, yMid - 12.0f, 72.0f, 24.0f, 4.0f, 4.0f, amber, 1.6f);
            FormulaDraw.Text(dc, "R2=66.7Ω", pm - 32.0f, yMid - 11.0f, 72.0f, 22.0f, "Droid Sans Fallback", 10.4f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

            dc.FillEllipse(x0 + (x1 - x0) * Phase(), yTop, 4.0f, 4.0f, red);
            dc.FillEllipse(x0 + (x1 - x0) * Phase(), yMid, 4.2f, 4.2f, amber);
            FormulaDraw.Text(dc, "S1、S2 均闭合：R1∥R2 高温挡 (1210W)", x0, yMid + 22.0f, x1 - x0, 20.0f, "Droid Sans Fallback", 10.6f, red, HorizontalAlignment.Center, VerticalAlignment.Center);
        }
        else
        {
            // Series Low Gear: S1 closed, S2 switched to series path (no parallel short)
            dc.DrawLine(x0, yTop, x1, yTop, teal, 2.0f);
            float r1x = x0 + 26.0f;
            float r2x = x1 - 98.0f;
            dc.FillRoundedRect(r1x, yTop - 12.0f, 72.0f, 24.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFE6F3F8"));
            dc.StrokeRoundedRect(r1x, yTop - 12.0f, 72.0f, 24.0f, 4.0f, 4.0f, cyan, 1.6f);
            FormulaDraw.Text(dc, "R1=100Ω", r1x, yTop - 11.0f, 72.0f, 22.0f, "Droid Sans Fallback", 10.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

            // Switch S2 open above R2 bypass (showing S2 open prevents shorting R2)
            float s2x = r2x - 4.0f;
            Wireframe3DApparatus.DrawDashed(dc, s2x, yTop, s2x, yMid, ParseUtil.ParseColor("#FF9EA8B0"), 1.2f, 4.0f);
            Wireframe3DApparatus.DrawDashed(dc, s2x, yMid, x1 - 16.0f, yMid, ParseUtil.ParseColor("#FF9EA8B0"), 1.2f, 4.0f);
            Wireframe3DApparatus.DrawDashed(dc, x1 - 16.0f, yMid, x1 - 16.0f, yTop, ParseUtil.ParseColor("#FF9EA8B0"), 1.2f, 4.0f);
            dc.FillEllipse(pm - 8.0f, yMid, 3.4f, 3.4f, amber);
            dc.DrawLine(pm - 8.0f, yMid, pm + 16.0f, yMid - 12.0f, amber, 2.2f);
            FormulaDraw.Text(dc, "S2(断开)", pm - 16.0f, yMid + 5.0f, 58.0f, 16.0f, "Droid Sans Fallback", 9.8f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);

            dc.FillRoundedRect(r2x, yTop - 12.0f, 72.0f, 24.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFE6F3F8"));
            dc.StrokeRoundedRect(r2x, yTop - 12.0f, 72.0f, 24.0f, 4.0f, 4.0f, teal, 1.6f);
            FormulaDraw.Text(dc, "R2=66.7Ω", r2x, yTop - 11.0f, 72.0f, 22.0f, "Droid Sans Fallback", 10.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

            dc.FillEllipse(x0 + (x1 - x0) * Phase(), yTop, 4.0f, 4.0f, teal);
            FormulaDraw.Text(dc, "S1闭合、S2断开：R1与R2串联低温挡 (290.4W)", x0, yMid + 26.0f, x1 - x0, 20.0f, "Droid Sans Fallback", 10.3f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);
        }

        float rx = w * 0.58f;
        float rw = w * 0.39f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#F5FEFDFB"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
        FormulaDraw.Text(dc, "220V 三挡开关与功率阶梯", rx + 10.0f, 32.0f, rw - 20.0f, 22.0f, "Droid Sans Fallback", 12.0f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        if (AuxReveal) { FormulaDraw.Text(dc, "● 高温(S1,S2闭/并联)：1210 W", rx + 10.0f, 64.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, red, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "● 中温(仅S1闭/仅R1)：484 W", rx + 10.0f, 92.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "● 低温(S2断/串联)：290.4 W", rx + 10.0f, 120.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "铁律：U恒定 → P = U²/R_总", rx + 10.0f, 152.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "P_低 = (P1·P2)/(P1+P2)", rx + 10.0f, 176.0f, rw - 20.0f, 18.0f, "Consolas", 10.6f, ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
    }

    // ZK-P06: Special measurement with full GB schematic (Source U, S1, sliding rheostat R_滑+P, SPDT S2)
    private void DrawP06SpecialMeasure(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FF9A5A12");
        uint teal = ParseUtil.ParseColor("#FF147A5E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");

        float x0 = 26.0f;
        float x1 = w * 0.54f;
        float yTop = 58.0f;
        float yBot = h - 68.0f;
        bool second = Phase() >= 0.5f;

        // Outer loop: power source U, switch S1, sliding rheostat R_滑 on bottom
        dc.DrawLine(x0, yTop + 18.0f, x0, yBot, ink, 1.8f);
        dc.DrawLine(x1, yTop + 18.0f, x1, yBot, ink, 1.8f);
        dc.DrawLine(x0, yBot, x1, yBot, ink, 1.8f);

        // Source U on bottom-left
        float srcX = x0 + 54.0f;
        dc.FillRect(srcX - 16.0f, yBot - 10.0f, 32.0f, 20.0f, ParseUtil.ParseColor("#FFF8F4EC"));
        dc.DrawLine(srcX - 6.0f, yBot - 11.0f, srcX - 6.0f, yBot + 11.0f, amber, 2.2f);
        dc.DrawLine(srcX + 6.0f, yBot - 6.0f, srcX + 6.0f, yBot + 6.0f, amber, 3.0f);
        FormulaDraw.Text(dc, "电源U", srcX - 24.0f, yBot + 8.0f, 48.0f, 16.0f, "Droid Sans Fallback", 9.6f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Main switch S1
        float swX = srcX + 44.0f;
        dc.FillEllipse(swX, yBot, 3.2f, 3.2f, red);
        dc.FillEllipse(swX + 20.0f, yBot, 3.2f, 3.2f, red);
        dc.DrawLine(swX, yBot, swX + 20.0f, yBot, red, 2.2f);
        FormulaDraw.Text(dc, "S1", swX - 4.0f, yBot - 20.0f, 28.0f, 15.0f, "Consolas", 9.6f, red, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Sliding rheostat R_滑 with wiper P (locked in step 2!)
        float rhX = x1 - 110.0f;
        float rhW = 72.0f;
        dc.FillRoundedRect(rhX, yBot - 9.0f, rhW, 18.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFFBF1E3"));
        dc.StrokeRoundedRect(rhX, yBot - 9.0f, rhW, 18.0f, 3.0f, 3.0f, amber, 1.5f);
        float wiperX = rhX + rhW * 0.42f;
        DrawArrow(dc, wiperX, yBot - 26.0f, wiperX, yBot - 9.0f, second ? red : teal, 2.0f);
        dc.DrawLine(wiperX, yBot - 26.0f, x1, yBot - 26.0f, second ? red : teal, 1.4f);
        FormulaDraw.Text(dc, second ? "P(滑片不动!)" : "P(调滑变)", wiperX - 38.0f, yBot - 42.0f, 78.0f, 16.0f, "Droid Sans Fallback", 9.4f, second ? red : teal, HorizontalAlignment.Center, VerticalAlignment.Center);
        FormulaDraw.Text(dc, "R_滑", rhX, yBot + 8.0f, rhW, 16.0f, "Droid Sans Fallback", 9.6f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);

        float cx = (x0 + x1) * 0.5f;
        float cy = (yTop + yBot) * 0.44f;
        if (CaseIndex == 0)
        {
            // Ammeter method (parallel L and R0, SPDT switch S2 moves A between R0 branch and main line)
            dc.DrawLine(x0, yTop + 18.0f, x0 + 36.0f, yTop + 18.0f, ink, 1.8f);
            dc.DrawLine(x1 - 36.0f, yTop + 18.0f, x1, yTop + 18.0f, ink, 1.8f);
            dc.DrawLine(x0 + 36.0f, yTop - 16.0f, x0 + 36.0f, yTop + 52.0f, cyan, 1.8f);
            dc.DrawLine(x1 - 36.0f, yTop - 16.0f, x1 - 36.0f, yTop + 52.0f, cyan, 1.8f);
            dc.DrawLine(x0 + 36.0f, yTop - 16.0f, x1 - 36.0f, yTop - 16.0f, cyan, 1.8f);
            dc.DrawLine(x0 + 36.0f, yTop + 52.0f, x1 - 36.0f, yTop + 52.0f, amber, 1.8f);

            // Bulb L on top branch
            dc.FillEllipse(cx, yTop - 16.0f, 14.0f, 14.0f, ParseUtil.ParseColor("#FFFDF3DC"));
            dc.StrokeEllipse(cx, yTop - 16.0f, 14.0f, 14.0f, amber, 1.8f);
            FormulaDraw.Text(dc, "L", cx - 8.0f, yTop - 25.0f, 16.0f, 18.0f, "Consolas", 11.2f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);

            // R0 on bottom branch
            dc.FillRoundedRect(cx - 38.0f, yTop + 42.0f, 44.0f, 20.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFE6F3F8"));
            dc.StrokeRoundedRect(cx - 38.0f, yTop + 42.0f, 44.0f, 20.0f, 3.0f, 3.0f, cyan, 1.5f);
            FormulaDraw.Text(dc, "R0", cx - 38.0f, yTop + 43.0f, 44.0f, 18.0f, "Consolas", 10.4f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

            // SPDT switch S2 + ammeter A
            float meterX = second ? (x0 + 18.0f) : (cx + 28.0f);
            float meterY = second ? (yTop + 18.0f) : (yTop + 52.0f);
            dc.FillEllipse(meterX, meterY, 12.0f, 12.0f, ParseUtil.ParseColor("#FFFEFDFB"));
            dc.StrokeEllipse(meterX, meterY, 12.0f, 12.0f, teal, 1.8f);
            FormulaDraw.Text(dc, "A", meterX - 8.0f, meterY - 9.0f, 16.0f, 18.0f, "Consolas", 10.8f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);
            FormulaDraw.Text(dc, "S2(" + (second ? "干路" : "R0支路") + ")", x0 + 6.0f, yTop - 38.0f, 108.0f, 16.0f, "Droid Sans Fallback", 9.6f, red, HorizontalAlignment.Left, VerticalAlignment.Center);

            dc.FillEllipse(x0 + 36.0f + (x1 - x0 - 72.0f) * Phase(), yTop - 16.0f, 3.8f, 3.8f, cyan);
            FormulaDraw.Text(dc, second ? "S2切干路：I_总=0.55A" : "S2接R0支路：I0=0.25A", x0, cy + 36.0f, x1 - x0, 18.0f, "Droid Sans Fallback", 10.4f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);
        }
        else
        {
            // Voltmeter method (series L + R0 + R_滑, SPDT S2 toggles V between L and L+R0)
            dc.DrawLine(x0, yTop + 18.0f, x1, yTop + 18.0f, cyan, 1.8f);
            dc.FillEllipse(cx - 42.0f, yTop + 18.0f, 14.0f, 14.0f, ParseUtil.ParseColor("#FFFDF3DC"));
            dc.StrokeEllipse(cx - 42.0f, yTop + 18.0f, 14.0f, 14.0f, amber, 1.8f);
            FormulaDraw.Text(dc, "L", cx - 50.0f, yTop + 9.0f, 16.0f, 18.0f, "Consolas", 11.2f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);

            dc.FillRoundedRect(cx + 12.0f, yTop + 7.0f, 52.0f, 22.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFE6F3F8"));
            dc.StrokeRoundedRect(cx + 12.0f, yTop + 7.0f, 52.0f, 22.0f, 3.0f, 3.0f, cyan, 1.5f);
            FormulaDraw.Text(dc, "R0", cx + 12.0f, yTop + 8.0f, 52.0f, 20.0f, "Consolas", 10.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

            float tap = second ? (cx + 76.0f) : (cx - 16.0f);
            dc.DrawLine(cx - 66.0f, yTop + 18.0f, cx - 66.0f, yTop - 22.0f, teal, 1.5f);
            dc.DrawLine(tap, yTop + 18.0f, tap, yTop - 22.0f, teal, 1.5f);
            dc.DrawLine(cx - 66.0f, yTop - 22.0f, tap, yTop - 22.0f, teal, 1.5f);
            dc.FillEllipse(cx - 42.0f, yTop - 22.0f, 12.0f, 12.0f, ParseUtil.ParseColor("#FFFEFDFB"));
            dc.StrokeEllipse(cx - 42.0f, yTop - 22.0f, 12.0f, 12.0f, teal, 1.8f);
            FormulaDraw.Text(dc, "V", cx - 50.0f, yTop - 31.0f, 16.0f, 18.0f, "Consolas", 10.8f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);
            FormulaDraw.Text(dc, second ? "S2切总压：测 U_总(L+R0)" : "S2接灯端：调至 U_额=2.5V", x0, cy + 28.0f, x1 - x0, 18.0f, "Droid Sans Fallback", 10.4f, cyan, HorizontalAlignment.Center, VerticalAlignment.Center);
        }

        float rx = w * 0.57f;
        float rw = w * 0.40f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#F5FEFDFB"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
        FormulaDraw.Text(dc, CaseIndex == 0 ? "安阻法（缺V表 · 并联造等压）" : "伏阻法（缺A表 · 串联造等流）", rx + 10.0f, 32.0f, rw - 20.0f, 22.0f, "Droid Sans Fallback", 11.6f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        if (AuxReveal) { FormulaDraw.Text(dc, CaseIndex == 0 ? "① I_0 = U_额/R_0 = 2.5/10 = 0.25A" : "① 测灯泡，调至 U_额 = 2.5 V", rx + 10.0f, 64.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, CaseIndex == 0 ? "② 滑片不动，S2切干路 I_总=0.55A" : "② 滑片不动，S2改测总压 U_总", rx + 10.0f, 92.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, CaseIndex == 0 ? "③ I_额 = I_总 - I_0 = 0.30 A" : "③ I_额 = (U_总 − U_额)/R₀", rx + 10.0f, 120.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, CaseIndex == 0 ? "④ P_额 = 2.5V × 0.30A = 0.75 W" : "④ P_额 = U_额·(U_总 − U_额)/R₀", rx + 10.0f, 148.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center); }
    }

    // ZK-P07: Buoyancy + Piezoresistive sensor + full GB Control Circuit & Electromagnetic Relay schematic
    private void DrawP07SensorAlarm(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FF9A5A12");
        uint teal = ParseUtil.ParseColor("#FF147A5E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");

        // Left: water tank & float pushing piezoresistive R_F
        float tx = 20.0f;
        float tw = w * 0.25f;
        float ty = 48.0f;
        float th = h - 92.0f;
        float depth = (CaseIndex == 0 ? 12.0f : 20.0f) + Math.Cosf(_t * 1.5f);
        float waterY = ty + th - 14.0f - (th - 34.0f) * depth / 25.0f;

        dc.FillRect(tx + 2.0f, waterY, tw - 4.0f, ty + th - waterY, ParseUtil.ParseColor("#442698D8"));
        dc.DrawLine(tx + 2.0f, waterY, tx + tw - 2.0f, waterY, cyan, 1.8f);
        dc.DrawLine(tx, ty, tx, ty + th, ink, 2.0f);
        dc.DrawLine(tx + tw, ty, tx + tw, ty + th, ink, 2.0f);
        dc.DrawLine(tx, ty + th, tx + tw, ty + th, ink, 2.0f);

        float midX = tx + tw * 0.5f;
        dc.FillRoundedRect(midX - 24.0f, ty - 22.0f, 48.0f, 18.0f, 4.0f, 4.0f, CaseIndex == 1 ? ParseUtil.ParseColor("#FFFBE9E6") : ParseUtil.ParseColor("#FFE6F3F8"));
        dc.StrokeRoundedRect(midX - 24.0f, ty - 22.0f, 48.0f, 18.0f, 4.0f, 4.0f, CaseIndex == 1 ? red : amber, 1.5f);
        FormulaDraw.Text(dc, "R_F", midX - 22.0f, ty - 21.0f, 44.0f, 16.0f, "Consolas", 10.0f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        float flTop = ty + 20.0f;
        float flH = th - 36.0f;
        float threshold = ty + th - 14.0f - flH * 19.0f / 25.0f;
        Wireframe3DApparatus.DrawDashed(dc, tx, threshold, tx + tw, threshold, amber, 1.4f, 4.0f);
        FormulaDraw.Text(dc, "19cm", tx + 4.0f, threshold - 15.0f, 40.0f, 14.0f, "Consolas", 9.0f, amber);
        dc.DrawLine(midX, ty - 4.0f, midX, flTop, amber, 2.4f);
        dc.FillRoundedRect(midX - 20.0f, flTop, 40.0f, flH, 5.0f, 5.0f, ParseUtil.ParseColor("#FFD8E8F0"));
        dc.StrokeRoundedRect(midX - 20.0f, flTop, 40.0f, flH, 5.0f, 5.0f, cyan, 1.4f);
        FormulaDraw.Text(dc, "浮子\n4N", midX - 20.0f, flTop + 14.0f, 40.0f, 34.0f, "Droid Sans Fallback", 9.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Center: Control Circuit Schematic (6V, R0=10Ω, R_F, A, Relay coil K -> alarm LED)
        float cx0 = tx + tw + 18.0f;
        float cx1 = w * 0.62f;
        float cyTop = 52.0f;
        float cyBot = h - 72.0f;
        float cMid = (cx0 + cx1) * 0.5f;
        dc.DrawLine(cx0, cyTop, cx1, cyTop, ink, 1.6f);
        dc.DrawLine(cx0, cyBot, cx1, cyBot, ink, 1.6f);
        dc.DrawLine(cx0, cyTop, cx0, cyBot, ink, 1.6f);
        dc.DrawLine(cx1, cyTop, cx1, cyBot, ink, 1.6f);

        // Battery 6V on bottom
        dc.FillRect(cMid - 14.0f, cyBot - 9.0f, 28.0f, 18.0f, ParseUtil.ParseColor("#FFF8F4EC"));
        dc.DrawLine(cMid - 5.0f, cyBot - 10.0f, cMid - 5.0f, cyBot + 10.0f, amber, 2.2f);
        dc.DrawLine(cMid + 5.0f, cyBot - 6.0f, cMid + 5.0f, cyBot + 6.0f, amber, 3.0f);
        FormulaDraw.Text(dc, "6V", cMid - 16.0f, cyBot + 14.0f, 32.0f, 16.0f, "Consolas", 9.6f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);

        // R0 on top
        dc.FillRoundedRect(cx0 + 18.0f, cyTop - 10.0f, 44.0f, 20.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFE6F3F8"));
        dc.StrokeRoundedRect(cx0 + 18.0f, cyTop - 10.0f, 44.0f, 20.0f, 3.0f, 3.0f, cyan, 1.4f);
        FormulaDraw.Text(dc, "R0=10Ω", cx0 + 16.0f, cyTop - 9.0f, 48.0f, 18.0f, "Consolas", 9.0f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Piezoresistive R_F on top-right
        dc.FillRoundedRect(cx1 - 58.0f, cyTop - 10.0f, 42.0f, 20.0f, 3.0f, 3.0f, CaseIndex == 1 ? ParseUtil.ParseColor("#FFFBE9E6") : ParseUtil.ParseColor("#FFFBF1E3"));
        dc.StrokeRoundedRect(cx1 - 58.0f, cyTop - 10.0f, 42.0f, 20.0f, 3.0f, 3.0f, CaseIndex == 1 ? red : amber, 1.4f);
        FormulaDraw.Text(dc, "R_F", cx1 - 58.0f, cyTop - 9.0f, 42.0f, 18.0f, "Consolas", 9.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Ammeter on left wire
        float amY = (cyTop + cyBot) * 0.5f;
        dc.FillEllipse(cx0, amY, 10.0f, 10.0f, ParseUtil.ParseColor("#FFFEFDFB"));
        dc.StrokeEllipse(cx0, amY, 10.0f, 10.0f, teal, 1.6f);
        FormulaDraw.Text(dc, "A", cx0 - 7.0f, amY - 8.0f, 14.0f, 16.0f, "Consolas", 9.8f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Relay coil K on right wire
        dc.FillRoundedRect(cx1 - 10.0f, amY - 18.0f, 20.0f, 36.0f, 3.0f, 3.0f, CaseIndex == 1 ? ParseUtil.ParseColor("#FFFBE9E6") : ParseUtil.ParseColor("#FFEAE3D5"));
        dc.StrokeRoundedRect(cx1 - 10.0f, amY - 18.0f, 20.0f, 36.0f, 3.0f, 3.0f, CaseIndex == 1 ? red : ink, 1.5f);
        FormulaDraw.Text(dc, "K", cx1 - 8.0f, amY - 9.0f, 16.0f, 18.0f, "Consolas", 10.0f, CaseIndex == 1 ? red : ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        float pulse = 0.5f + 0.5f * Math.Sinf(_t * 6.0f);
        uint ledCol = CaseIndex == 1 ? (pulse > 0.4f ? red : amber) : ParseUtil.ParseColor("#FFD8D1C4");
        dc.FillEllipse(cMid - 28.0f, cyBot - 36.0f, 9.0f, 9.0f, ledCol);
        dc.StrokeEllipse(cMid - 28.0f, cyBot - 36.0f, 9.0f, 9.0f, ink, 1.2f);
        FormulaDraw.Text(dc, CaseIndex == 1 ? "I≥0.2A 吸合报警!" : "I<0.2A 待机监控", cMid - 14.0f, cyBot - 45.0f, 110.0f, 18.0f, "Droid Sans Fallback", 9.6f, CaseIndex == 1 ? red : ink, HorizontalAlignment.Left, VerticalAlignment.Center);
        FormulaDraw.Text(dc, "控制电路与继电器", cx0, cyTop - 28.0f, cx1 - cx0, 16.0f, "Droid Sans Fallback", 10.2f, cyan, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Right readout card
        float rx = w * 0.64f;
        float rw = w * 0.34f;
        dc.FillRoundedRect(rx, 46.0f, rw, h - 92.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#F5FEFDFB"));
        dc.StrokeRoundedRect(rx, 46.0f, rw, h - 92.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
        if (AuxReveal) { FormulaDraw.Text(dc, "力→阻→电 逆向解链", rx + 10.0f, 54.0f, rw - 20.0f, 20.0f, "Droid Sans Fallback", 11.2f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "① R_总=6/0.2=30Ω → R_F=20Ω", rx + 10.0f, 80.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.0f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "② 50-2F=20 → F=15 N", rx + 10.0f, 104.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.0f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "③ F_浮=G+F=4+15=19 N", rx + 10.0f, 128.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.0f, ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "④ h=F_浮/(ρgS)=19 cm", rx + 10.0f, 152.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.2f, red, HorizontalAlignment.Left, VerticalAlignment.Center); }
    }

    // ZK-P08: Multi-stage energy efficiency (Case 0: Electric kettle 80%, Case 1: Gasoline engine 40%)
    private void DrawP08EnergyFlow(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FF9A5A12");
        uint teal = ParseUtil.ParseColor("#FF147A5E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");

        float bx = 24.0f;
        float bw = w - 48.0f;
        bool kettle = (CaseIndex == 0);
        float eff = kettle ? 0.80f : 0.40f;

        FormulaDraw.Text(dc, kettle ? "模块①：车载电热水壶能量流（η_电 = 80%）" : "模块②：混动发动机热效率能量流（η_油 = 40%）", bx, 20.0f, bw, 22.0f, "Droid Sans Fallback", 12.8f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);

        // Sankey bar
        float barY = 58.0f;
        float barH = 34.0f;
        dc.FillRoundedRect(bx, barY, bw, barH, 6.0f, 6.0f, ParseUtil.ParseColor("#FFEAE3D5"));
        dc.FillRoundedRect(bx, barY, bw * eff, barH, 6.0f, 6.0f, ParseUtil.ParseColor("#551A845C"));
        dc.FillRoundedRect(bx + bw * eff, barY, bw * (1.0f - eff), barH, 6.0f, 6.0f, ParseUtil.ParseColor("#44B63B32"));
        dc.StrokeRoundedRect(bx, barY, bw, barH, 6.0f, 6.0f, cyan, 1.2f);

        FormulaDraw.Text(dc, kettle ? "有用 Q_吸 = 3.36×10⁵ J (80%)" : "有用 W_有 = 5.4×10⁷ J (40%)", bx + 8.0f, barY + 6.0f, bw * eff - 12.0f, 22.0f, "Droid Sans Fallback", 11.2f, ink, HorizontalAlignment.Left, VerticalAlignment.Center);
        FormulaDraw.Text(dc, kettle ? "散热 20%" : "尾气/散热损耗 60%", bx + bw * eff + 6.0f, barY + 6.0f, bw * (1.0f - eff) - 10.0f, 22.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF8C2F24"), HorizontalAlignment.Left, VerticalAlignment.Center);
        dc.FillRect(bx, barY + 35.0f, bw * eff * Phase(), 4.0f, ink);
        dc.FillRect(bx + bw * eff, barY + 35.0f, bw * (1.0f - eff) * Phase(), 4.0f, ParseUtil.ParseColor("#FFFF7889"));

        // Formula box
        dc.FillRoundedRect(bx, 110.0f, bw, h - 154.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#F5FEFDFB"));
        dc.StrokeRoundedRect(bx, 110.0f, bw, h - 154.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
        if (kettle)
        {
        if (AuxReveal) { FormulaDraw.Text(dc, "总耗电能：W_电 = Pt = 1500 W × 280 s = 4.20×10⁵ J", bx + 12.0f, 120.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.4f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "水吸收热：Q_吸 = cmΔt = 4.2×10³ × 1.0 × (100-20) = 3.36×10⁵ J", bx + 12.0f, 146.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.4f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "加热效率：η_电 = Q_吸 / W_电 = 80%", bx + 12.0f, 172.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.6f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center); }
        }
        else
        {
        if (AuxReveal) { FormulaDraw.Text(dc, "速度换算：v = 72 km/h = 20 m/s，s = vt = 3.6×10⁴ m", bx + 12.0f, 120.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.4f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "牵引有用功：W_有 = Fs = 1500 × 3.6×10⁴ = 5.4×10⁷ J", bx + 12.0f, 146.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.4f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "汽油放热：Q_放 = mq = 3 × 4.5×10⁷ = 1.35×10⁸ J → η_油 = 40%", bx + 12.0f, 172.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.4f, red, HorizontalAlignment.Left, VerticalAlignment.Center); }
        }
    }
}
