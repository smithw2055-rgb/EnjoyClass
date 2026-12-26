module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 6 (Physical Properties of Matter) modular vector renderer.
public class Ch6DensityRenderer
{
    public static void Render(DrawingContext dc, SpringLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF4CDCC9");
        uint ink = ParseUtil.ParseColor("#FFE8F4FC");
        uint muted = ParseUtil.ParseColor("#FF9DB1C6");
        uint red = ParseUtil.ParseColor("#FFFF6B6B");
        uint steel = ParseUtil.ParseColor("#FF7A95AC");
        uint panel = ParseUtil.ParseColor("#FF142434");

        if (c.SubMode == 0)
        {
            // 6.1 Balance measure & Moon/shape/state invariance
            bool onMoon = c.ToggleA;
            bool reshaped = c.ToggleB;
            float gEff = onMoon ? 1.63f : c.Gravity;
            float massG = 178.0f;
            float weightN = (massG / 1000.0f) * gEff;
            float riderG = Math.Clampf(c.ParamA, 0.0f, 5.0f);
            c.DrawBackdrop(dc, w, h, "6.1 托盘天平 · 质量不变性对照台");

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
        if (c.SubMode == 1)
        {
            // 6.2 Laser cut & m-V scatter plot
            int denom = c.ModeTag == 0 ? 1 : (c.ModeTag == 1 ? 2 : (c.ModeTag == 2 ? 4 : 8));
            float rho = 8.9f;
            float m = 178.0f / (float)denom;
            float v = m / rho;
            c.DrawBackdrop(dc, w, h, "6.2 激光切割 · m-V 斜率点阵台");
            float bw = 160.0f / Math.Sqrtf((float)denom);
            float bh = 110.0f / Math.Sqrtf((float)denom);
            dc.FillRoundedRect(80.0f, h * 0.45f - bh * 0.5f, bw, bh, 6.0f, 6.0f, ParseUtil.ParseColor("#FFB87333"));
            dc.DrawText("切割比例：1/" + denom, 80.0f, h * 0.72f, 180.0f, 22.0f, "Droid Sans Fallback", 14.0f, cyan);
            dc.DrawText("m = " + LabPresetsCatalog.Fmt1(m) + " g", 80.0f, h * 0.78f, 180.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
            dc.DrawText("V = " + LabPresetsCatalog.Fmt1(v) + " cm^3", 80.0f, h * 0.84f, 180.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
            dc.DrawText("ρ = m/V = " + LabPresetsCatalog.Fmt2(rho) + " g/cm^3", 80.0f, h * 0.90f, 210.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
            float ox = w * 0.42f;
            float oy = h * 0.82f;
            float aw = w * 0.50f;
            float ah = h * 0.58f;
            c.DrawArrow(dc, ox, oy, ox + aw, oy, ink, 2.0f);
            c.DrawArrow(dc, ox, oy, ox, oy - ah, ink, 2.0f);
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
        if (c.SubMode == 2)
        {
            // 6.3 Density measurement order error
            bool dipFirst = c.ToggleA;
            float filmG = dipFirst ? Math.Clampf(c.ParamA, 0.0f, 5.0f) : 0.0f;
            if (dipFirst && filmG < 0.1f) { filmG = 1.8f; }
            float bubbleV = Math.Clampf(c.ParamB, 0.0f, 5.0f);
            float mMeas = 54.0f + filmG;
            float vMeas = 20.0f + bubbleV;
            float rhoMeas = mMeas / vMeas;
            float errPct = (rhoMeas - 2.70f) / 2.70f * 100.0f;
            c.DrawBackdrop(dc, w, h, "6.3 测密度误差 · 水膜与气泡显微台");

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
        c.DrawBackdrop(dc, w, h, "6.4 物质的物理属性 · 材料对比矩阵");
        string[] rows = "导电/导热|弹性|硬度|磁性|透光性".Split("|");
        string[] best = "铜 / 铝 (优良)，塑料 (绝缘)|弹簧钢 / 橡胶|金刚石 (最高)，铅 (较软)|铁 / 钴 / 镍|玻璃 / 亚克力".Split("|");
        int ri = 0;
        while (ri < rows.Length)
        {
            float ry = 82.0f + (float)ri * 54.0f;
            dc.FillRoundedRect(36.0f, ry, w - 72.0f, 44.0f, 8.0f, 8.0f, ri == c.ModeTag ? ParseUtil.ParseColor("#FF19354D") : panel);
            dc.DrawText(rows[ri], 54.0f, ry + 12.0f, 150.0f, 20.0f, "Droid Sans Fallback", 14.0f, cyan);
            dc.DrawText(best[ri], 210.0f, ry + 12.0f, w - 260.0f, 20.0f, "Droid Sans Fallback", 14.0f, ink);
            ri = ri + 1;
        }
    }
}
