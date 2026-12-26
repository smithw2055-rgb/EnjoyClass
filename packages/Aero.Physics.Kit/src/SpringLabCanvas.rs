module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Interactive high-contrast 2.5D scientific vector canvas for Grade-8 Spring (Ch6-Ch10).
// All rendered values strictly mirror the deterministic C++17 formulas (g = 10 / 9.8 N/kg live switch).
public class SpringLabCanvas : CustomDrawElement
{
    public int Chapter { get; set; } = 6;     // 6..10
    public int SubMode { get; set; } = 0;     // sub-mode within chapter
    public float Gravity { get; set; } = 10.0f;
    public float ParamA { get; set; } = 0.0f; // Primary cyan adjustable parameter
    public float ParamB { get; set; } = 0.0f; // Secondary parameter
    public float ParamC { get; set; } = 0.0f; // Tertiary parameter
    public bool ToggleA { get; set; } = false;
    public bool ToggleB { get; set; } = false;
    public int ModeTag { get; set; } = 0;

    public override string GetTypeName() { return "SpringLabCanvas"; }

    private void DrawArrow(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick)
    {
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 2.0f) { return; }
        float ux = dx / len;
        float uy = dy / len;
        dc.DrawLine(x0, y0, x1, y1, col, thick);
        dc.DrawLine(x1, y1, x1 - 10.0f * ux + 4.5f * uy, y1 - 10.0f * uy - 4.5f * ux, col, thick);
        dc.DrawLine(x1, y1, x1 - 10.0f * ux - 4.5f * uy, y1 - 10.0f * uy + 4.5f * ux, col, thick);
    }

    private void DrawBackdrop(DrawingContext dc, float w, float h, string badge)
    {
        uint bg = ParseUtil.ParseColor("#FF0C1826");
        uint grid = ParseUtil.ParseColor("#FF16283B");
        uint border = ParseUtil.ParseColor("#FF29435C");
        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, bg);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, border, 1.2f);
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
        dc.FillRoundedRect(14.0f, 12.0f, 340.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF14273A"));
        dc.StrokeRoundedRect(14.0f, 12.0f, 340.0f, 26.0f, 6.0f, 6.0f, border, 1.0f);
        dc.DrawText(badge, 24.0f, 17.0f, 320.0f, 18.0f, "Droid Sans Fallback", 12.5f, cyan);

        string gTag = "g = " + LabPresetsCatalog.Fmt1(Gravity) + " N/kg";
        dc.FillRoundedRect(w - 134.0f, 12.0f, 120.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF2B241A"));
        dc.StrokeRoundedRect(w - 134.0f, 12.0f, 120.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF805D32"), 1.0f);
        dc.DrawText(gTag, w - 122.0f, 17.0f, 100.0f, 18.0f, "Droid Sans Fallback", 12.0f, ParseUtil.ParseColor("#FFFFB65E"));
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 120.0f || h < 120.0f) { return; }

        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF4CDCC9");
        uint ink = ParseUtil.ParseColor("#FFE8F4FC");
        uint muted = ParseUtil.ParseColor("#FF9DB1C6");
        uint red = ParseUtil.ParseColor("#FFFF6B6B");
        uint steel = ParseUtil.ParseColor("#FF7A95AC");
        uint panel = ParseUtil.ParseColor("#FF142434");

        if (Chapter == 6)
        {
            if (SubMode == 0)
            {
                // 6.1 Balance measure & Moon/shape/state invariance
                bool onMoon = ToggleA;
                bool reshaped = ToggleB;
                float gEff = onMoon ? 1.63f : Gravity;
                float massG = 178.0f;
                float weightN = (massG / 1000.0f) * gEff;
                float riderG = Math.Clampf(ParamA, 0.0f, 5.0f);
                DrawBackdrop(dc, w, h, "6.1 托盘天平 · 质量不变性对照台");

                float cx = w * 0.42f;
                float by = h * 0.54f;
                dc.FillRoundedRect(cx - 12.0f, by, 24.0f, 88.0f, 4.0f, 4.0f, steel);
                dc.FillRoundedRect(cx - 90.0f, by + 84.0f, 180.0f, 18.0f, 5.0f, 5.0f, panel);
                float tilt = Math.Clampf((3.0f - riderG) * 0.03f, -0.14f, 0.14f);
                float dy = Math.Sinf(tilt) * 125.0f;
                dc.DrawLine(cx - 125.0f, by - dy, cx + 125.0f, by + dy, ink, 5.0f);
                // Left pan + sample (clay ball vs boat)
                dc.FillRoundedRect(cx - 165.0f, by - dy + 28.0f, 80.0f, 8.0f, 3.0f, 3.0f, cyan);
                dc.DrawLine(cx - 125.0f, by - dy, cx - 155.0f, by - dy + 28.0f, muted, 1.4f);
                dc.DrawLine(cx - 125.0f, by - dy, cx - 95.0f, by - dy + 28.0f, muted, 1.4f);
                if (reshaped)
                {
                    dc.FillRoundedRect(cx - 154.0f, by - dy + 14.0f, 58.0f, 14.0f, 6.0f, 6.0f, amber);
                }
                else
                {
                    dc.FillEllipse(cx - 125.0f, by - dy + 10.0f, 20.0f, 18.0f, amber);
                }
                // Right pan + weights
                dc.FillRoundedRect(cx + 85.0f, by + dy + 28.0f, 80.0f, 8.0f, 3.0f, 3.0f, cyan);
                dc.DrawLine(cx + 125.0f, by + dy, cx + 95.0f, by + dy + 28.0f, muted, 1.4f);
                dc.DrawLine(cx + 125.0f, by + dy, cx + 155.0f, by + dy + 28.0f, muted, 1.4f);
                dc.FillRoundedRect(cx + 105.0f, by + dy + 2.0f, 40.0f, 26.0f, 3.0f, 3.0f, steel);
                // Right readout card
                float rx = w * 0.70f;
                dc.FillRoundedRect(rx, 80.0f, w - rx - 20.0f, h - 110.0f, 10.0f, 10.0f, panel);
                dc.DrawText(onMoon ? "环境：月球 (1.63 N/kg)" : "环境：地球", rx + 16.0f, 104.0f, 180.0f, 20.0f, "Droid Sans Fallback", 14.0f, onMoon ? amber : teal);
                dc.DrawText(reshaped ? "形状：捏扁/化水" : "形状：球块/固态", rx + 16.0f, 134.0f, 180.0f, 20.0f, "Droid Sans Fallback", 13.0f, muted);
                dc.DrawText("天平质量：" + LabPresetsCatalog.Fmt1(massG) + " g", rx + 16.0f, 178.0f, 180.0f, 24.0f, "Droid Sans Fallback", 16.0f, cyan);
                dc.DrawText("测力计重力：" + LabPresetsCatalog.Fmt2(weightN) + " N", rx + 16.0f, 214.0f, 180.0f, 24.0f, "Droid Sans Fallback", 16.0f, amber);
                dc.DrawText("游码位置：" + LabPresetsCatalog.Fmt1(riderG) + " g", rx + 16.0f, 250.0f, 180.0f, 22.0f, "Droid Sans Fallback", 13.0f, ink);
                dc.DrawText("提示：质量不随位置或形状改变。", rx + 16.0f, 294.0f, 190.0f, 40.0f, "Droid Sans Fallback", 12.0f, teal);
                return;
            }
            if (SubMode == 1)
            {
                // 6.2 Laser cut & m-V scatter plot
                int denom = ModeTag == 0 ? 1 : (ModeTag == 1 ? 2 : (ModeTag == 2 ? 4 : 8));
                float rho = 8.9f;
                float m = 178.0f / (float)denom;
                float v = m / rho;
                DrawBackdrop(dc, w, h, "6.2 激光切割 · m-V 斜率点阵台");
                // Block visual
                float bw = 160.0f / Math.Sqrtf((float)denom);
                float bh = 110.0f / Math.Sqrtf((float)denom);
                dc.FillRoundedRect(80.0f, h * 0.45f - bh * 0.5f, bw, bh, 6.0f, 6.0f, ParseUtil.ParseColor("#FFB87333"));
                dc.DrawText("切割比例：1/" + denom, 80.0f, h * 0.72f, 180.0f, 22.0f, "Droid Sans Fallback", 14.0f, cyan);
                dc.DrawText("m = " + LabPresetsCatalog.Fmt1(m) + " g", 80.0f, h * 0.78f, 180.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
                dc.DrawText("V = " + LabPresetsCatalog.Fmt1(v) + " cm^3", 80.0f, h * 0.84f, 180.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
                dc.DrawText("ρ = m/V = " + LabPresetsCatalog.Fmt2(rho) + " g/cm^3", 80.0f, h * 0.90f, 210.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
                // m-V axes
                float ox = w * 0.42f;
                float oy = h * 0.82f;
                float aw = w * 0.50f;
                float ah = h * 0.58f;
                DrawArrow(dc, ox, oy, ox + aw, oy, ink, 2.0f);
                DrawArrow(dc, ox, oy, ox, oy - ah, ink, 2.0f);
                dc.DrawText("V (cm^3)", ox + aw - 60.0f, oy + 20.0f, 68.0f, 18.0f, "Droid Sans Fallback", 12.0f, muted);
                dc.DrawText("m (g)", ox - 48.0f, oy - ah - 4.0f, 48.0f, 18.0f, "Droid Sans Fallback", 12.0f, muted);
                int ti = 0;
                while (ti <= 4)
                {
                    float frac = (float)ti * 0.25f;
                    float tx = ox + aw * 0.9f * frac;
                    float ty = oy - ah * 0.9f * frac;
                    dc.DrawLine(tx, oy - 3.0f, tx, oy + 4.0f, ink, 1.2f);
                    dc.DrawText("" + (ti * 5), tx - 8.0f, oy + 6.0f, 28.0f, 15.0f, "Droid Sans Fallback", 10.5f, muted);
                    dc.DrawLine(ox - 4.0f, ty, ox + 3.0f, ty, ink, 1.2f);
                    int mv = (int)(178.0f * frac + 0.5f);
                    dc.DrawText("" + mv, ox - 36.0f, ty - 7.0f, 30.0f, 15.0f, "Droid Sans Fallback", 10.5f, muted);
                    ti = ti + 1;
                }
                dc.DrawText("斜率 k = 8.90 g/cm^3", ox + aw * 0.42f, oy - ah * 0.92f, 160.0f, 18.0f, "Droid Sans Fallback", 12.0f, cyan);
                dc.DrawLine(ox, oy, ox + aw * 0.9f, oy - ah * 0.9f, cyan, 2.4f);
                int k = 1;
                while (k <= 8)
                {
                    if (k == 1 || k == 2 || k == 4 || k == 8)
                    {
                        float f = 1.0f / (float)k;
                        float px = ox + aw * 0.9f * f;
                        float py = oy - ah * 0.9f * f;
                        dc.FillEllipse(px, py, k == denom ? 9.0f : 5.5f, k == denom ? 9.0f : 5.5f, k == denom ? amber : cyan);
                    }
                    k = k * 2;
                }
                return;
            }
            if (SubMode == 2)
            {
                // 6.3 Density measurement order error
                bool dipFirst = ToggleA;
                float filmG = dipFirst ? Math.Clampf(ParamA, 0.0f, 5.0f) : 0.0f;
                if (dipFirst && filmG < 0.1f) { filmG = 1.8f; }
                float bubbleV = Math.Clampf(ParamB, 0.0f, 5.0f);
                float mMeas = 54.0f + filmG;
                float vMeas = 20.0f + bubbleV;
                float rhoMeas = mMeas / vMeas;
                float errPct = (rhoMeas - 2.70f) / 2.70f * 100.0f;
                DrawBackdrop(dc, w, h, "6.3 测密度误差 · 水膜与气泡显微台");

                float cx = w * 0.30f;
                float cy = h * 0.50f;
                dc.FillRoundedRect(cx - 56.0f, cy - 42.0f, 112.0f, 84.0f, 22.0f, 22.0f, steel);
                if (dipFirst)
                {
                    dc.StrokeRoundedRect(cx - 64.0f, cy - 50.0f, 128.0f, 100.0f, 26.0f, 26.0f, cyan, 5.0f);
                    dc.DrawText("表面水膜 +" + LabPresetsCatalog.Fmt1(filmG) + " g", cx - 64.0f, cy + 62.0f, 160.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
                }
                if (bubbleV > 0.05f)
                {
                    dc.StrokeEllipse(cx + 50.0f, cy - 30.0f, 14.0f + bubbleV * 2.0f, 14.0f + bubbleV * 2.0f, amber, 2.0f);
                    dc.DrawText("粘附气泡 +" + LabPresetsCatalog.Fmt1(bubbleV) + " cm^3", cx - 64.0f, cy + 86.0f, 170.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
                }
                float bx = w * 0.56f;
                dc.FillRoundedRect(bx, 86.0f, w - bx - 24.0f, h - 120.0f, 10.0f, 10.0f, panel);
                dc.DrawText(dipFirst ? "流程：先排水后称重 (颠倒)" : "流程：先称重后排水 (标准)", bx + 18.0f, 110.0f, 280.0f, 22.0f, "Droid Sans Fallback", 14.0f, dipFirst ? red : teal);
                dc.DrawText("m_测 = " + LabPresetsCatalog.Fmt1(mMeas) + " g (真值 54.0 g)", bx + 18.0f, 152.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
                dc.DrawText("V_测 = " + LabPresetsCatalog.Fmt1(vMeas) + " cm^3 (真值 20.0 cm^3)", bx + 18.0f, 186.0f, 280.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
                dc.DrawText("ρ_测 = " + LabPresetsCatalog.Fmt2(rhoMeas) + " g/cm^3 (真值 2.70)", bx + 18.0f, 226.0f, 280.0f, 24.0f, "Droid Sans Fallback", 16.0f, Math.Absf(errPct) < 0.2f ? teal : amber);
                dc.DrawText("相对偏差：" + (errPct >= 0.0f ? "+" : "") + LabPresetsCatalog.Fmt1(errPct) + "%", bx + 18.0f, 264.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, Math.Absf(errPct) < 0.2f ? teal : red);
                return;
            }
            // 6.4 Attributes matrix
            DrawBackdrop(dc, w, h, "6.4 物质的物理属性 · 材料对比矩阵");
            string[] rows = "导电/导热|弹性|硬度|磁性|透光性".Split("|");
            string[] best = "铜 / 铝 (优良)，塑料 (绝缘)|弹簧钢 / 橡胶|金刚石 (最高)，铅 (较软)|铁 / 钴 / 镍|玻璃 / 亚克力".Split("|");
            int ri = 0;
            while (ri < rows.Length)
            {
                float ry = 82.0f + (float)ri * 54.0f;
                dc.FillRoundedRect(36.0f, ry, w - 72.0f, 44.0f, 8.0f, 8.0f, ri == ModeTag ? ParseUtil.ParseColor("#FF19354D") : panel);
                dc.DrawText(rows[ri], 54.0f, ry + 12.0f, 150.0f, 20.0f, "Droid Sans Fallback", 14.0f, cyan);
                dc.DrawText(best[ri], 210.0f, ry + 12.0f, w - 260.0f, 20.0f, "Droid Sans Fallback", 14.0f, ink);
                ri = ri + 1;
            }
            return;
        }

        if (Chapter == 7)
        {
            if (SubMode == 0)
            {
                // 7.1 Hooke's law spring
                float pull = Math.Clampf(ParamA, 0.0f, 15.0f);
                bool over = pull > 10.0f;
                float extCm = Math.Clampf(pull, 0.0f, 10.0f);
                DrawBackdrop(dc, w, h, "7.1 弹簧测力计 · 胡克定律线性区间");
                float sx = w * 0.36f;
                dc.FillRoundedRect(sx - 40.0f, 66.0f, 80.0f, 12.0f, 3.0f, 3.0f, steel);
                float endY = 120.0f + extCm * 18.0f;
                int coils = 8;
                float py = 78.0f;
                float step = (endY - 78.0f) / (float)coils;
                int ci = 0;
                while (ci < coils)
                {
                    float ny = py + step;
                    dc.DrawLine(sx - (ci % 2 == 0 ? 18.0f : -18.0f), py, sx + (ci % 2 == 0 ? 18.0f : -18.0f), ny, over ? red : cyan, 3.0f);
                    py = ny;
                    ci = ci + 1;
                }
                dc.FillRoundedRect(sx - 24.0f, endY, 48.0f, 36.0f, 5.0f, 5.0f, amber);
                dc.DrawText("拉力 F = " + LabPresetsCatalog.Fmt1(pull) + " N", w * 0.56f, 130.0f, 220.0f, 24.0f, "Droid Sans Fallback", 16.0f, cyan);
                dc.DrawText("伸长量 Δx = " + LabPresetsCatalog.Fmt1(extCm) + " cm", w * 0.56f, 168.0f, 220.0f, 24.0f, "Droid Sans Fallback", 16.0f, amber);
                dc.DrawText(over ? "⚠ 超出弹性限度 (10 N)！" : "线性关系：F = k · Δx (k = 100 N/m)", w * 0.56f, 212.0f, 290.0f, 24.0f, "Droid Sans Fallback", 14.0f, over ? red : teal);
                return;
            }
            if (SubMode == 1)
            {
                // 7.2 Gravity slope vs plumb line
                float deg = Math.Clampf(ParamA, 0.0f, 45.0f);
                float rad = deg * 0.01745329252f;
                float gVal = 2.0f * Gravity;
                float nVal = gVal * Math.Cosf(rad);
                DrawBackdrop(dc, w, h, "7.2 斜面倾角与铅垂线 · 重力方向恒竖直向下");
                float x0 = 90.0f;
                float y0 = h * 0.78f;
                float len = 320.0f;
                float x1 = x0 + len * Math.Cosf(rad);
                float y1 = y0 - len * Math.Sinf(rad);
                dc.DrawLine(x0, y0, x0 + len + 20.0f, y0, muted, 2.0f);
                dc.DrawLine(x0, y0, x1, y1, steel, 5.0f);
                float bx = (x0 + x1) * 0.52f;
                float by = (y0 + y1) * 0.52f - 18.0f;
                dc.FillEllipse(bx, by, 14.0f, 14.0f, ink);
                DrawArrow(dc, bx, by, bx, by + 110.0f, amber, 3.6f); // Gravity always vertical!
                DrawArrow(dc, bx, by, bx + 95.0f * Math.Sinf(rad), by + 95.0f * Math.Cosf(rad), cyan, 2.2f); // Slope normal
                dc.DrawText("G = " + LabPresetsCatalog.Fmt1(gVal) + " N (竖直向下)", bx + 12.0f, by + 96.0f, 210.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
                dc.DrawText("斜面倾角 θ = " + LabPresetsCatalog.Fmt1(deg) + "°", w * 0.62f, 110.0f, 220.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
                dc.DrawText("法向夹角 = " + LabPresetsCatalog.Fmt1(deg) + "°", w * 0.62f, 144.0f, 220.0f, 22.0f, "Droid Sans Fallback", 15.0f, ink);
                dc.DrawText("垂直压力 G cosθ = " + LabPresetsCatalog.Fmt1(nVal) + " N", w * 0.62f, 178.0f, 250.0f, 22.0f, "Droid Sans Fallback", 14.0f, teal);
                return;
            }
            if (SubMode == 2)
            {
                // 7.3 Dual-gauge friction bench + walking push-off
                float mu = Math.Clampf(ParamB, 0.0f, 0.8f);
                float pull = Math.Clampf(ParamA, 0.0f, 15.0f);
                float nVal = 2.0f * Gravity;
                float fMax = mu * nVal;
                bool walk = ToggleA;
                bool sliding = !walk && pull > fMax + 0.01f;
                float fActual = walk ? (mu > 0.001f ? Math.Clampf(4.0f, 0.0f, fMax) : 0.0f) : (sliding ? fMax : pull);
                float accel = walk ? (fActual / 2.0f) : (sliding ? (pull - fActual) / 2.0f : 0.0f);
                DrawBackdrop(dc, w, h, walk ? "7.3 蹬地起步 · 静摩擦力向前作动力" : "7.3 双表盘拉动台 · 静/动摩擦切换");
                float tx = w * 0.28f;
                float ty = h * 0.56f;
                dc.DrawLine(60.0f, ty + 32.0f, w - 60.0f, ty + 32.0f, mu < 0.01f ? cyan : steel, 4.0f);
                dc.FillRoundedRect(tx, ty - 26.0f, 112.0f, 58.0f, 6.0f, 6.0f, panel);
                dc.StrokeRoundedRect(tx, ty - 26.0f, 112.0f, 58.0f, 6.0f, 6.0f, amber, 1.5f);
                dc.DrawText(walk ? "鞋底蹬地" : "2.0 kg 木块", tx + 18.0f, ty - 6.0f, 90.0f, 20.0f, "Droid Sans Fallback", 13.0f, ink);
                if (walk)
                {
                    if (fActual > 0.01f) { DrawArrow(dc, tx + 60.0f, ty + 28.0f, tx + 165.0f, ty + 28.0f, teal, 3.8f); }
                    dc.DrawText(mu < 0.01f ? "光滑冰面：f = 0，原地打滑！" : "静摩擦力向前推人：f = " + LabPresetsCatalog.Fmt1(fActual) + " N", 80.0f, 96.0f, 380.0f, 24.0f, "Droid Sans Fallback", 15.0f, mu < 0.01f ? red : teal);
                }
                else
                {
                    DrawArrow(dc, tx + 112.0f, ty, tx + 112.0f + pull * 14.0f, ty, cyan, 3.4f);
                    DrawArrow(dc, tx + 20.0f, ty + 26.0f, tx + 20.0f - fActual * 14.0f, ty + 26.0f, amber, 3.4f);
                    dc.DrawText("拉力 F = " + LabPresetsCatalog.Fmt1(pull) + " N", 80.0f, 96.0f, 220.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
                    dc.DrawText("接触面实际摩擦 f = " + LabPresetsCatalog.Fmt1(fActual) + " N", 80.0f, 128.0f, 280.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
                    dc.DrawText((sliding ? "状态：滑动加速 a = " : "状态：静止平衡 a = ") + LabPresetsCatalog.Fmt2(accel) + " m/s^2", 80.0f, 160.0f, 320.0f, 22.0f, "Droid Sans Fallback", 14.0f, sliding ? teal : muted);
                }
                return;
            }
            // 7.4 Interaction pair
            float fPair = Math.Clampf(ParamA, 1.0f, 15.0f);
            DrawBackdrop(dc, w, h, "7.4 双测力计对拉 · 相互作用力等大反向异体");
            float cy = h * 0.50f;
            dc.FillRoundedRect(w * 0.16f, cy - 28.0f, 110.0f, 56.0f, 8.0f, 8.0f, panel);
            dc.FillRoundedRect(w * 0.68f, cy - 28.0f, 110.0f, 56.0f, 8.0f, 8.0f, panel);
            DrawArrow(dc, w * 0.16f + 110.0f, cy, w * 0.16f + 110.0f + fPair * 9.0f, cy, cyan, 3.6f);
            DrawArrow(dc, w * 0.68f, cy, w * 0.68f - fPair * 9.0f, cy, amber, 3.6f);
            dc.DrawText("左表受：" + LabPresetsCatalog.Fmt1(fPair) + " N →", w * 0.16f + 10.0f, cy - 52.0f, 180.0f, 20.0f, "Droid Sans Fallback", 14.0f, cyan);
            dc.DrawText("← 右表受：" + LabPresetsCatalog.Fmt1(fPair) + " N", w * 0.68f - 10.0f, cy - 52.0f, 180.0f, 20.0f, "Droid Sans Fallback", 14.0f, amber);
            return;
        }

        if (Chapter == 8)
        {
            if (SubMode == 0)
            {
                // 8.1 Balance vs interaction
                bool tableOn = !ToggleA;
                float gVal = 2.0f * Gravity;
                DrawBackdrop(dc, w, h, "8.1 受力对象分离器 · 平衡力 vs 相互作用力");
                float cx = w * 0.44f;
                float by = h * 0.50f;
                if (tableOn) { dc.FillRoundedRect(cx - 140.0f, by + 32.0f, 280.0f, 18.0f, 4.0f, 4.0f, steel); }
                dc.FillRoundedRect(cx - 56.0f, by - 26.0f, 112.0f, 58.0f, 6.0f, 6.0f, panel);
                dc.StrokeRoundedRect(cx - 56.0f, by - 26.0f, 112.0f, 58.0f, 6.0f, 6.0f, ink, 1.4f);
                dc.DrawText("书本 (2 kg)", cx - 34.0f, by - 8.0f, 80.0f, 20.0f, "Droid Sans Fallback", 13.0f, ink);
                DrawArrow(dc, cx, by + 4.0f, cx, by + 95.0f, amber, 3.6f); // Gravity always exists!
                if (tableOn)
                {
                    DrawArrow(dc, cx, by - 26.0f, cx, by - 105.0f, cyan, 3.6f);
                    DrawArrow(dc, cx + 82.0f, by + 32.0f, cx + 82.0f, by + 100.0f, teal, 3.0f);
                    dc.DrawText("支持力 N = " + LabPresetsCatalog.Fmt1(gVal) + " N (作用于书)", cx + 22.0f, by - 96.0f, 240.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
                    dc.DrawText("对桌压力 = " + LabPresetsCatalog.Fmt1(gVal) + " N (作用于桌)", cx + 98.0f, by + 62.0f, 240.0f, 20.0f, "Droid Sans Fallback", 13.0f, teal);
                }
                else
                {
                    dc.DrawText("已撤除桌面：支持力与对桌压力同步消失，重力仍在！", 80.0f, 96.0f, 460.0f, 24.0f, "Droid Sans Fallback", 15.0f, red);
                }
                dc.DrawText("重力 G = " + LabPresetsCatalog.Fmt1(gVal) + " N (始终作用于书)", cx - 220.0f, by + 76.0f, 220.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
                return;
            }
            if (SubMode == 1)
            {
                // 8.2 Galileo frictionless track
                float mu = ModeTag == 0 ? 0.4f : (ModeTag == 1 ? 0.1f : (ModeTag == 2 ? 0.02f : 0.0f));
                string surf = ModeTag == 0 ? "毛巾 (μ=0.40)" : (ModeTag == 1 ? "棉布 (μ=0.10)" : (ModeTag == 2 ? "光滑木板 (μ=0.02)" : "理想无摩擦 (μ=0.00)"));
                float v0 = Math.Clampf(ParamA, 2.0f, 8.0f);
                float dist = mu > 0.001f ? (v0 * v0) / (2.0f * mu * Gravity) : 999.0f;
                DrawBackdrop(dc, w, h, "8.2 伽利略轨道 · 牛顿第一定律外推");
                dc.DrawText("轨道材质：" + surf, 56.0f, 82.0f, 300.0f, 22.0f, "Droid Sans Fallback", 15.0f, mu < 0.001f ? teal : cyan);
                dc.DrawText(mu < 0.001f ? "滑行距离：∞（恒速 " + LabPresetsCatalog.Fmt1(v0) + " m/s 直线运动）" : "停下距离 s = " + LabPresetsCatalog.Fmt1(dist) + " m", 56.0f, 114.0f, 380.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
                float ty = h * 0.66f;
                dc.DrawLine(56.0f, ty, w - 56.0f, ty, mu < 0.001f ? teal : steel, 5.0f);
                float normDist = mu < 0.001f ? 0.90f : Math.Clampf(dist / 40.0f, 0.08f, 0.85f);
                float cx = 76.0f + normDist * (w - 200.0f);
                dc.FillRoundedRect(cx - 28.0f, ty - 34.0f, 56.0f, 28.0f, 6.0f, 6.0f, cyan);
                DrawArrow(dc, cx + 28.0f, ty - 20.0f, cx + 28.0f + v0 * 10.0f, ty - 20.0f, amber, 3.0f);
                return;
            }
            // 8.3 Inertia equal braking force
            float m1 = Math.Clampf(ParamA, 0.5f, 5.0f);
            float v1 = Math.Clampf(ParamB, 2.0f, 10.0f);
            float brake = 10.0f;
            float a1 = brake / m1;
            float aRef = brake / 1.0f;
            DrawBackdrop(dc, w, h, "8.3 同制动力双控台 · 惯性只由质量决定");
            dc.DrawText("固定制动力 F = 10 N · 参考车 m = 1.0 kg，减速度 |a| = " + LabPresetsCatalog.Fmt2(aRef) + " m/s^2", 56.0f, 84.0f, 540.0f, 22.0f, "Droid Sans Fallback", 14.0f, teal);
            dc.DrawText("测试车 m = " + LabPresetsCatalog.Fmt1(m1) + " kg · 初速 " + LabPresetsCatalog.Fmt1(v1) + " m/s · 减速度 |a| = " + LabPresetsCatalog.Fmt2(a1) + " m/s^2", 56.0f, 118.0f, 540.0f, 22.0f, "Droid Sans Fallback", 14.0f, amber);
            float maxW = w - 180.0f;
            dc.FillRoundedRect(120.0f, 178.0f, Math.Clampf(aRef / 20.0f, 0.05f, 1.0f) * maxW, 34.0f, 6.0f, 6.0f, teal);
            dc.DrawText("参考车 |a|", 42.0f, 186.0f, 80.0f, 20.0f, "Droid Sans Fallback", 12.5f, ink);
            dc.FillRoundedRect(120.0f, 232.0f, Math.Clampf(a1 / 20.0f, 0.05f, 1.0f) * maxW, 34.0f, 6.0f, 6.0f, amber);
            dc.DrawText("测试车 |a|", 42.0f, 240.0f, 80.0f, 20.0f, "Droid Sans Fallback", 12.5f, ink);
            dc.DrawText("结论：改变初速度不影响减速度；只有改变质量才改变惯性大小。", 56.0f, 300.0f, 520.0f, 22.0f, "Droid Sans Fallback", 13.5f, cyan);
            return;
        }

        if (Chapter == 9)
        {
            if (SubMode == 0)
            {
                // 9.1 Solid pressure F vs G
                int pMode = ModeTag; // 0=horiz, 1=inclined, 2=pressed, 3=wall
                float gVal = 2.0f * Gravity;
                float extra = Math.Clampf(ParamA, 0.0f, 30.0f);
                float deg = Math.Clampf(ParamB, 0.0f, 45.0f);
                float fPress = pMode == 0 ? gVal : (pMode == 1 ? gVal * Math.Cosf(deg * 0.01745329252f) : (pMode == 2 ? gVal + extra : extra));
                float pa = fPress / 0.01f;
                string mName = pMode == 0 ? "水平自由放置" : (pMode == 1 ? "斜面放置 (" + LabPresetsCatalog.Fmt1(deg) + "°)" : (pMode == 2 ? "手向下按压" : "水平压竖直墙"));
                DrawBackdrop(dc, w, h, "9.1 固体压强 · 压力 F_压 与重力 G 分离对照");
                dc.DrawText("模式：" + mName, 56.0f, 86.0f, 300.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
                dc.DrawText("重力 G = " + LabPresetsCatalog.Fmt1(gVal) + " N", 56.0f, 130.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
                dc.DrawText("实际压力 F_压 = " + LabPresetsCatalog.Fmt1(fPress) + " N", 56.0f, 166.0f, 260.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
                dc.DrawText("压强 p = F/S = " + LabPresetsCatalog.Fmt1(pa) + " Pa (S=0.01 m^2)", 56.0f, 202.0f, 340.0f, 22.0f, "Droid Sans Fallback", 15.0f, ink);
                float barMax = 260.0f;
                dc.FillRoundedRect(56.0f, 252.0f, Math.Clampf(gVal / 50.0f, 0.04f, 1.0f) * barMax, 24.0f, 5.0f, 5.0f, amber);
                dc.FillRoundedRect(56.0f, 288.0f, Math.Clampf(fPress / 50.0f, 0.04f, 1.0f) * barMax, 24.0f, 5.0f, 5.0f, teal);
                return;
            }
            if (SubMode == 1)
            {
                // 9.2 Liquid pressure vessels
                float depthCm = Math.Clampf(ParamA, 0.0f, 50.0f);
                float rho = Math.Clampf(ParamB, 800.0f, 1400.0f);
                float pa = rho * Gravity * (depthCm / 100.0f);
                DrawBackdrop(dc, w, h, "9.2 异形连通器 · 等深处 p = ρgh 完全一致");
                int v = 0;
                while (v < 3)
                {
                    float vx = 100.0f + (float)v * 185.0f;
                    float fillH = depthCm * 2.6f;
                    float baseY = h * 0.78f;
                    float topW = v == 0 ? 120.0f : (v == 1 ? 80.0f : 34.0f);
                    dc.FillRoundedRect(vx - topW * 0.5f, baseY - fillH, topW, fillH, 4.0f, 4.0f, ParseUtil.ParseColor("#6638BDF8"));
                    dc.StrokeRoundedRect(vx - topW * 0.5f, baseY - 150.0f, topW, 150.0f, 4.0f, 4.0f, steel, 2.0f);
                    string lbl = v == 0 ? "上宽下窄" : (v == 1 ? "直筒" : "细管");
                    dc.DrawText(lbl, vx - 28.0f, baseY + 8.0f, 64.0f, 18.0f, "Droid Sans Fallback", 12.5f, muted);
                    dc.DrawText(LabPresetsCatalog.Fmt1(pa) + " Pa", vx - 40.0f, baseY + 28.0f, 88.0f, 18.0f, "Droid Sans Fallback", 12.5f, cyan);
                    v = v + 1;
                }
                dc.DrawText("竖直深度 h = " + LabPresetsCatalog.Fmt1(depthCm) + " cm | 液体密度 ρ = " + LabPresetsCatalog.Fmt1(rho) + " kg/m^3", 56.0f, 62.0f, 520.0f, 20.0f, "Droid Sans Fallback", 14.0f, amber);
                // Vertical depth ruler ticks (0..50 cm)
                float rx = 28.0f;
                float baseR = h * 0.78f;
                dc.DrawLine(rx, baseR - 130.0f, rx, baseR, steel, 1.5f);
                int di = 0;
                while (di <= 5)
                {
                    float ry = baseR - (float)di * 26.0f;
                    dc.DrawLine(rx - 4.0f, ry, rx + 5.0f, ry, ink, 1.2f);
                    dc.DrawText("" + (di * 10), rx - 22.0f, ry - 7.0f, 20.0f, 14.0f, "Droid Sans Fallback", 9.5f, muted);
                    di = di + 1;
                }
                float markerY = baseR - depthCm * 2.6f;
                dc.DrawLine(rx + 6.0f, markerY, 540.0f, markerY, amber, 1.2f);
                return;
            }
            if (SubMode == 2)
            {
                // 9.3 Atmospheric pressure & suction
                float pIn = Math.Clampf(ParamA, 20.0f, 101.3f);
                float pOut = 101.325f;
                bool cupSealed = ToggleA;
                float dp = cupSealed ? 0.0f : (pOut - pIn);
                float mmHg = (pOut * 1000.0f) / (13600.0f * Gravity) * 1000.0f;
                DrawBackdrop(dc, w, h, "9.3 大气压与压差 · 外部气压压入而非“吸力”");
                float cx = w * 0.34f;
                dc.FillRoundedRect(cx - 28.0f, 100.0f, 56.0f, 190.0f, 8.0f, 8.0f, panel);
                float colH = Math.Clampf(dp / 85.0f, 0.0f, 1.0f) * 170.0f;
                dc.FillRoundedRect(cx - 18.0f, 286.0f - colH, 36.0f, colH, 4.0f, 4.0f, cyan);
                dc.DrawText("p_外 = " + LabPresetsCatalog.Fmt1(pOut) + " kPa", w * 0.54f, 106.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
                dc.DrawText("p_内 = " + LabPresetsCatalog.Fmt1(pIn) + " kPa", w * 0.54f, 140.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
                dc.DrawText("净压差 Δp = " + LabPresetsCatalog.Fmt1(dp) + " kPa", w * 0.54f, 178.0f, 240.0f, 24.0f, "Droid Sans Fallback", 16.0f, cupSealed ? red : amber);
                dc.DrawText("托里拆利水银柱 ≈ " + LabPresetsCatalog.Fmt1(mmHg) + " mmHg", w * 0.54f, 218.0f, 280.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
                if (cupSealed) { dc.DrawText("⚠ 杯口已密封：外界大气压无法推入！", w * 0.54f, 256.0f, 290.0f, 22.0f, "Droid Sans Fallback", 13.5f, red); }
                return;
            }
            if (SubMode == 3)
            {
                // 9.4 Buoyancy depth piecewise F_buoy(h)
                float hCm = Math.Clampf(ParamA, 0.0f, 30.0f);
                float rho = Math.Clampf(ParamB, 800.0f, 1400.0f);
                float imm = Math.Clampf(hCm, 0.0f, 10.0f);
                float vDispL = imm * 0.1f; // area=100cm2 -> 0.1L per cm
                float fBuoy = rho * Gravity * (vDispL * 0.001f);
                float gBlock = 2.0f * Gravity;
                float scaleN = Math.Clampf(gBlock - fBuoy, 0.0f, 40.0f);
                DrawBackdrop(dc, w, h, "9.4 绞车浮力实验 · 浸没后 F_浮-h 曲线进入平台");
                // Tank + block
                float tx = 64.0f;
                float ty = 136.0f;
                dc.FillRoundedRect(tx, ty, 140.0f, 180.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#4A38BDF8"));
                dc.StrokeRoundedRect(tx, ty - 28.0f, 140.0f, 208.0f, 6.0f, 6.0f, steel, 2.0f);
                float blockBottom = ty + hCm * 5.2f;
                dc.FillRoundedRect(tx + 40.0f, blockBottom - 52.0f, 60.0f, 52.0f, 4.0f, 4.0f, amber);
                dc.DrawText("h = " + LabPresetsCatalog.Fmt1(hCm) + " cm | V排 = " + LabPresetsCatalog.Fmt2(vDispL) + " L", 56.0f, 336.0f, 240.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
                dc.DrawText("F浮 = " + LabPresetsCatalog.Fmt2(fBuoy) + " N | 测力计 = " + LabPresetsCatalog.Fmt2(scaleN) + " N", 56.0f, 360.0f, 260.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
                // F_buoy-h plot
                float ox = w * 0.44f;
                float oy = h * 0.78f;
                float aw = w * 0.48f;
                float ah = h * 0.50f;
                DrawArrow(dc, ox, oy, ox + aw, oy, ink, 2.0f);
                DrawArrow(dc, ox, oy, ox, oy - ah, ink, 2.0f);
                dc.DrawText("h (cm)", ox + aw - 44.0f, oy + 20.0f, 50.0f, 16.0f, "Droid Sans Fallback", 11.5f, muted);
                dc.DrawText("F浮 (N)", ox - 48.0f, oy - ah - 6.0f, 52.0f, 16.0f, "Droid Sans Fallback", 11.5f, muted);
                float fMax = rho * Gravity * 0.001f;
                float platX = ox + (10.0f / 30.0f) * aw * 0.92f;
                float platY = oy - ah * 0.75f;
                int hi = 0;
                while (hi <= 3)
                {
                    float hx = ox + ((float)hi / 3.0f) * aw * 0.92f;
                    dc.DrawLine(hx, oy - 3.0f, hx, oy + 4.0f, ink, 1.2f);
                    dc.DrawText("" + (hi * 10), hx - 8.0f, oy + 6.0f, 26.0f, 15.0f, "Droid Sans Fallback", 10.5f, muted);
                    hi = hi + 1;
                }
                int fi = 0;
                while (fi <= 2)
                {
                    float fy = oy - ((float)fi * 0.5f) * ah * 0.75f;
                    dc.DrawLine(ox - 4.0f, fy, ox + 3.0f, fy, ink, 1.2f);
                    dc.DrawText(LabPresetsCatalog.Fmt1(fMax * (float)fi * 0.5f), ox - 40.0f, fy - 7.0f, 34.0f, 15.0f, "Droid Sans Fallback", 10.5f, muted);
                    fi = fi + 1;
                }
                // Inflection dashed vertical guide at h = 10 cm
                float dyG = oy;
                while (dyG > platY + 6.0f)
                {
                    dc.DrawLine(platX, dyG, platX, dyG - 5.0f, teal, 1.2f);
                    dyG = dyG - 10.0f;
                }
                dc.DrawLine(ox, oy, platX, platY, cyan, 3.0f);
                dc.DrawLine(platX, platY, ox + aw * 0.92f, platY, teal, 3.0f);
                float curX = ox + (hCm / 30.0f) * aw * 0.92f;
                float curY = oy - (fBuoy / fMax) * ah * 0.75f;
                dc.FillEllipse(curX, curY, 8.0f, 8.0f, amber);
                dc.DrawText("h=10 cm 完全浸没拐点", platX - 50.0f, platY - 26.0f, 160.0f, 18.0f, "Droid Sans Fallback", 12.0f, teal);
                return;
            }
            // 9.5 Float/sink & stone in boat
            bool dropped = ToggleA;
            float deltaMm = dropped ? -6.0f : 0.0f;
            DrawBackdrop(dc, w, h, "9.5 浮沉排液比较 · 船载石块抛入水池");
            dc.DrawText("沉底铁块 V排 = 1.20 L (F浮 = " + LabPresetsCatalog.Fmt1(1.2f * Gravity) + " N)", 56.0f, 84.0f, 340.0f, 22.0f, "Droid Sans Fallback", 14.0f, cyan);
            dc.DrawText("漂浮木塞 V排 = 0.01 L (F浮 = " + LabPresetsCatalog.Fmt2(0.01f * Gravity) + " N)", 56.0f, 114.0f, 340.0f, 22.0f, "Droid Sans Fallback", 14.0f, muted);
            dc.DrawText("船载 2 kg 石块：V排1 = 2.00 L", 56.0f, 174.0f, 260.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
            dc.DrawText("沉底石块：V排2 = 0.80 L", 56.0f, 208.0f, 260.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
            dc.FillRoundedRect(56.0f, 250.0f, 280.0f, 28.0f, 6.0f, 6.0f, amber);
            dc.FillRoundedRect(56.0f, 290.0f, 112.0f, 28.0f, 6.0f, 6.0f, teal);
            dc.DrawText(dropped ? "已扔石沉底！液面变化 Δh = -6.0 mm (下降)" : "当前：石块在船上，Δh = 0.0 mm", w * 0.48f, 204.0f, 330.0f, 28.0f, "Droid Sans Fallback", 16.0f, dropped ? red : cyan);
            dc.DrawText("提示：1.2 L 体积差除以水池面积 0.20 m^2 = 6.0 mm。", w * 0.48f, 248.0f, 360.0f, 24.0f, "Droid Sans Fallback", 13.0f, muted);
            return;
        }

        // Chapter 10: 从粒子到宇宙
        if (SubMode == 1)
        {
            // 10.2 Electrostatics & conservation ledger
            int rubs = (int)(Math.Clampf(ParamA, 0.0f, 20.0f) + 0.5f);
            float dist = Math.Clampf(ParamB, 1.0f, 20.0f);
            int xfer = rubs * 50;
            bool polar = rubs > 0 && dist <= 5.0f;
            DrawBackdrop(dc, w, h, "10.2 摩擦起电守恒账本 & 静电感应");
            dc.FillRoundedRect(64.0f, 110.0f, 180.0f, 32.0f, 14.0f, 14.0f, amber);
            dc.DrawText("玻璃棒 +" + xfer + "e", 94.0f, 116.0f, 120.0f, 20.0f, "Droid Sans Fallback", 14.0f, ParseUtil.ParseColor("#FF0C1826"));
            dc.FillRoundedRect(320.0f, 110.0f, 180.0f, 32.0f, 14.0f, 14.0f, cyan);
            dc.DrawText("丝绸 -" + xfer + "e", 360.0f, 116.0f, 120.0f, 20.0f, "Droid Sans Fallback", 14.0f, ParseUtil.ParseColor("#FF0C1826"));
            dc.DrawText("总质子数 = 10000（不变） | 总电子数 = 10000（守恒）", 64.0f, 174.0f, 480.0f, 24.0f, "Droid Sans Fallback", 15.0f, teal);
            dc.DrawText("棒与纸屑距离：" + LabPresetsCatalog.Fmt1(dist) + " cm", 64.0f, 214.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
            dc.DrawText(polar ? "感应极化：纸屑近端聚负电(-)，远端留正电(+) → 净相吸！" : "距离较远或未摩擦：纸屑保持电中性分布。", 64.0f, 250.0f, 520.0f, 24.0f, "Droid Sans Fallback", 15.0f, polar ? amber : muted);
            return;
        }
        // 10.1 / 10.3 / 10.4 / 10.5 Log scale hierarchy
        float logS = Math.Clampf(ParamA, -15.0f, 26.0f);
        bool airOn = !ToggleA;
        string lbl = logS <= -14.0f ? "原子核 / 夸克 (~10^-15 m)" : (logS <= -9.0f ? "水分子 (~3×10^-10 m)" : (logS <= -7.0f ? "病毒 (~10^-7 m)" : (logS <= -4.0f ? "阳光灰尘 (~10^-5 m)" : (logS <= 12.0f ? "太阳系 (~10^11 m)" : "银河系 / 可观测宇宙 (~10^22+ m)"))));
        DrawBackdrop(dc, w, h, "10.1–10.5 尺度阶梯视窗 · 从微粒到宇宙");
        dc.DrawText("当前尺度数量级：10^" + LabPresetsCatalog.Fmt1(logS) + " m", 60.0f, 108.0f, 380.0f, 26.0f, "Droid Sans Fallback", 18.0f, cyan);
        dc.DrawText("代表对象：" + lbl, 60.0f, 152.0f, 440.0f, 24.0f, "Droid Sans Fallback", 16.0f, amber);
        dc.DrawLine(60.0f, 228.0f, w - 60.0f, 228.0f, steel, 4.0f);
        string[] marks = "-15|-10|-5|0|11|22|26".Split("|");
        string[] names = "核|分子|灰尘|宏观|太阳系|银河|宇宙".Split("|");
        float[] mVals = new float[7];
        mVals[0] = -15.0f; mVals[1] = -10.0f; mVals[2] = -5.0f; mVals[3] = 0.0f; mVals[4] = 11.0f; mVals[5] = 22.0f; mVals[6] = 26.0f;
        int mi = 0;
        while (mi < 7)
        {
            float mt = (mVals[mi] + 15.0f) / 41.0f;
            float mx = 60.0f + mt * (w - 120.0f);
            dc.DrawLine(mx, 220.0f, mx, 236.0f, ink, 1.4f);
            dc.DrawText("10^" + marks[mi], mx - 18.0f, 200.0f, 44.0f, 15.0f, "Droid Sans Fallback", 10.0f, muted);
            dc.DrawText(names[mi], mx - 16.0f, 240.0f, 40.0f, 15.0f, "Droid Sans Fallback", 10.5f, cyan);
            mi = mi + 1;
        }
        float t = (logS + 15.0f) / 41.0f;
        float px = 60.0f + t * (w - 120.0f);
        dc.FillEllipse(px, 228.0f, 12.0f, 12.0f, amber);
        if (logS >= -6.0f && logS <= -3.0f)
        {
            dc.DrawText(airOn ? "气流开启：灰尘随空气流动飞舞（机械运动）" : "气流关闭：灰尘在重力作用下慢慢沉降！", 60.0f, 276.0f, 480.0f, 24.0f, "Droid Sans Fallback", 15.0f, airOn ? amber : teal);
        }
        else if (logS <= -9.0f)
        {
            dc.DrawText("分子尺度：无规则热运动永不停息，比灰尘小约 10^5 倍。", 60.0f, 276.0f, 480.0f, 24.0f, "Droid Sans Fallback", 15.0f, teal);
        }
    }
}
