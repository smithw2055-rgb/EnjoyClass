module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 2 (实数的初步认识, Stage 2) 4-layer MTSDF vector diagram renderer.
// SubMode: 0=2.1★(Sqrt Nested Box), 1=2.2(Cube Root Sign), 2=2.3(Real Number Line Compass), 3=2.4(Approx Place Ruler)
public class MathCh2RealRenderer
{
    public static void Render(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint royal = ParseUtil.ParseColor("#FF438BFF");
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF8DA8C4");

        float pose = Math.Clampf(s.PoseParam, 0.0f, 1.0f);
        float topY = s.CounterExampleOn ? 78.0f : 52.0f;
        float panelH = h - topY - 56.0f;

        if (s.SubMode == 0)
        {
            // 2.1 ★ Hard Gate: Double-Layer Unboxer √16 -> 4 -> ±2 + |a| Non-Negative Gate
            s.DrawBackdrop(dc, w, h, "2.1 ★ 平方根 · 双层拆盒器（√16 的平方根）与 √(a²)=|a| 非负门禁");
            bool unboxed = pose >= 0.45f || s.AuxLineReveal;

            float b1x = 28.0f;
            float by = topY + 26.0f;
            float bw = 152.0f;
            float bh = 74.0f;
            dc.FillRoundedRect(b1x, by, bw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF122B4A"));
            dc.StrokeRoundedRect(b1x, by, bw, bh, 10.0f, 10.0f, amber, 1.5f);
            dc.DrawText("原题双层表述", b1x + 12.0f, by + 10.0f, bw - 24.0f, 16.0f, "Droid Sans Fallback", 10.8f, muted);
            dc.DrawText("求 √16 的平方根", b1x + 12.0f, by + 34.0f, bw - 24.0f, 24.0f, "Droid Sans Fallback", 14.0f, amber);

            float b2x = b1x + bw + 44.0f;
            dc.DrawLine(b1x + bw + 4.0f, by + bh * 0.5f, b2x - 6.0f, by + bh * 0.5f, cyan, 2.2f);
            dc.FillRoundedRect(b2x, by, bw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102840"));
            dc.StrokeRoundedRect(b2x, by, bw, bh, 10.0f, 10.0f, unboxed ? cyan : muted, 1.5f);
            dc.DrawText("第 1 层：先拆 √16", b2x + 12.0f, by + 10.0f, bw - 24.0f, 16.0f, "Droid Sans Fallback", 10.8f, cyan);
            dc.DrawText(unboxed ? "√16 = 4（唯一正值）" : "等待拆盒...", b2x + 12.0f, by + 34.0f, bw - 24.0f, 24.0f, "Droid Sans Fallback", 13.0f, unboxed ? ink : muted);

            float b3x = b2x + bw + 44.0f;
            dc.DrawLine(b2x + bw + 4.0f, by + bh * 0.5f, b3x - 6.0f, by + bh * 0.5f, unboxed ? teal : muted, 2.2f);
            dc.FillRoundedRect(b3x, by, w - b3x - 24.0f, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F2638"));
            dc.StrokeRoundedRect(b3x, by, w - b3x - 24.0f, bh, 10.0f, 10.0f, s.CounterExampleOn ? red : (unboxed ? teal : muted), 1.6f);
            dc.DrawText("第 2 层：再求 4 的平方根", b3x + 12.0f, by + 10.0f, 180.0f, 16.0f, "Droid Sans Fallback", 10.8f, teal);
            dc.DrawText(s.CounterExampleOn ? "✘ 误答 ±4 或 4（跳过了拆盒！）" : (unboxed ? "✓ 分叉得 +2 与 -2（即 ±2）" : "拖动滑块完成第 2 层分叉"), b3x + 12.0f, by + 34.0f, w - b3x - 42.0f, 24.0f, "Droid Sans Fallback", 13.0f, s.CounterExampleOn ? red : teal);

            // Bottom Non-Negative Gate √((-5)²) = |-5| = 5
            float gy = by + bh + 22.0f;
            dc.FillRoundedRect(28.0f, gy, w - 56.0f, 64.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102033"));
            dc.StrokeRoundedRect(28.0f, gy, w - 56.0f, 64.0f, 10.0f, 10.0f, royal, 1.2f);
            dc.DrawText("算术平方根非负安检门：√(a²) = |a| ≥ 0   |   输入 a=-5 → (-5)²=25 → 算术根输出 5（严禁输出 -5！）", 42.0f, gy + 12.0f, w - 84.0f, 20.0f, "Droid Sans Fallback", 11.8f, ink);
            dc.DrawText("相反数两平方根求原正数：(2a-1)+(-a+2)=0 ⇒ a=-1 ⇒ 平方根 -3 ⇒ 平方还原原正数 = 9！", 42.0f, gy + 36.0f, w - 84.0f, 20.0f, "Droid Sans Fallback", 11.4f, amber);

            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 2, s.CurrentStage, "先化简内层 √16=4 再开平方根 · √(a²)=|a|", unboxed && !s.CounterExampleOn, unboxed ? "拆盒完成 ±2" : "待拆盒取证");
            return;
        }

        if (s.SubMode == 2)
        {
            // 2.3 Real Number Line Compass Arc from non-origin A(1), radius √5
            s.DrawBackdrop(dc, w, h, "2.3 实数 · 无理数筛分漏斗与数轴非原点圆规落点（1 ± √5）");
            float axisY = topY + panelH * 0.64f;
            float originX = w * 0.36f;
            float unit = 56.0f;
            dc.DrawLine(34.0f, axisY, w - 34.0f, axisY, ink, 2.0f);
            int k = -2;
            while (k <= 4)
            {
                float tx = originX + (float)k * unit;
                dc.DrawLine(tx, axisY - 6.0f, tx, axisY + 6.0f, cyan, 1.5f);
                dc.DrawText("" + k, tx - 5.0f, axisY + 10.0f, 22.0f, 16.0f, "Consolas", 11.0f, muted);
                k = k + 1;
            }
            // Right triangle with legs 2 and 1 starting at A(1)
            float ax = originX + unit;
            float bx = ax + 2.0f * unit;
            float by = axisY - unit;
            dc.DrawLine(ax, axisY, bx, axisY, amber, 2.4f);
            dc.DrawLine(bx, axisY, bx, by, amber, 2.4f);
            dc.DrawLine(ax, axisY, bx, by, teal, 2.6f);
            dc.DrawText("直角边 2, 1 ⇒ 斜边 √5", ax + 18.0f, by - 22.0f, 160.0f, 18.0f, "Droid Sans Fallback", 11.2f, teal);
            // Compass circle centered at A(1) with radius √5 * unit
            float rad = 2.236f * unit;
            dc.StrokeEllipse(ax, axisY, rad, rad, cyan, 1.5f);
            dc.FillEllipse(ax + rad, axisY, 5.5f, 5.5f, teal);
            dc.FillEllipse(ax - rad, axisY, 5.5f, 5.5f, amber);
            dc.DrawText("1+√5", ax + rad - 18.0f, axisY - 24.0f, 56.0f, 16.0f, "Consolas", 11.0f, teal);
            dc.DrawText("1-√5", ax - rad - 18.0f, axisY - 24.0f, 56.0f, 16.0f, "Consolas", 11.0f, amber);

            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 2, s.CurrentStage, "π/3 为伪分数(无理数) · √13 小数部分 = √13 - 3", !s.CounterExampleOn, "实数数轴一一对应");
            return;
        }

        if (s.SubMode == 3)
        {
            // 2.4 Approximation Place Value Ruler (3.20×10^4 -> 32000 hundreds place)
            s.DrawBackdrop(dc, w, h, "2.4 近似值 · 科学记数法数位对齐标尺与左闭右开真值区间");
            float gx = 36.0f;
            float gy = topY + 24.0f;
            float cellW = 76.0f;
            string[] places = "万位|千位|百位|十位|个位".Split("|");
            string[] digits = "3|2|0|0|0".Split("|");
            int i = 0;
            while (i < 5)
            {
                float cx = gx + (float)i * (cellW + 8.0f);
                bool hit = (i == 2);
                dc.FillRoundedRect(cx, gy, cellW, 74.0f, 8.0f, 8.0f, hit ? ParseUtil.ParseColor("#333FE0C0") : ParseUtil.ParseColor("#FF102338"));
                dc.StrokeRoundedRect(cx, gy, cellW, 74.0f, 8.0f, 8.0f, hit ? teal : royal, hit ? 2.0f : 1.1f);
                dc.DrawText(places[i], cx + 18.0f, gy + 8.0f, 44.0f, 16.0f, "Droid Sans Fallback", 11.0f, hit ? teal : muted);
                dc.DrawText(digits[i], cx + 30.0f, gy + 36.0f, 24.0f, 24.0f, "Consolas", 18.0f, hit ? amber : ink);
                i = i + 1;
            }
            dc.DrawText("3.20 × 10⁴ = 32000 → 末位有效数字 0 精确落于【百位】格！", gx, gy + 88.0f, w - 72.0f, 20.0f, "Droid Sans Fallback", 12.2f, teal);
            dc.DrawText("52.4 kg 真实范围：[52.35, 52.45) —— 左端实心含等号，右端空心不含等号！", gx, gy + 116.0f, w - 72.0f, 20.0f, "Droid Sans Fallback", 11.8f, amber);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 2, s.CurrentStage, "先还原原数定数位 · 2.40 与 2.4 精确度不同", !s.CounterExampleOn, "百位精确度 ✓");
            return;
        }

        // SubMode 1: 2.2 Cube Root Unique Sign Match vs Square Root
        s.DrawBackdrop(dc, w, h, "2.2 立方根 · 平方偶对称(二对一) vs 立方单调唯一保号(一对一)");
        float bx = 36.0f;
        float cw = (w - 92.0f) * 0.48f;
        dc.FillRoundedRect(bx, topY + 14.0f, cw, panelH - 28.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102236"));
        dc.StrokeRoundedRect(bx, topY + 14.0f, cw, panelH - 28.0f, 10.0f, 10.0f, amber, 1.3f);
        dc.DrawText("平方根（偶对称）", bx + 14.0f, topY + 24.0f, cw - 28.0f, 20.0f, "Droid Sans Fallback", 12.5f, amber);
        dc.DrawText("• 正数有 ± 两个互为相反数根\n• 0 的平方根为 0\n• 负数没有实数平方根", bx + 14.0f, topY + 56.0f, cw - 28.0f, 96.0f, "Droid Sans Fallback", 11.5f, ink);

        float rx = bx + cw + 20.0f;
        dc.FillRoundedRect(rx, topY + 14.0f, cw, panelH - 28.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F2638"));
        dc.StrokeRoundedRect(rx, topY + 14.0f, cw, panelH - 28.0f, 10.0f, 10.0f, teal, 1.5f);
        dc.DrawText("立方根（单调一对一保号）", rx + 14.0f, topY + 24.0f, cw - 28.0f, 20.0f, "Droid Sans Fallback", 12.5f, teal);
        dc.DrawText("• 正数 → 唯一正立方根 (+8 → +2)\n• 负数 → 唯一负立方根 (-8 → -2)\n• ∛(-a) = -∛a，绝不加 ± 号！", rx + 14.0f, topY + 56.0f, cw - 28.0f, 96.0f, "Droid Sans Fallback", 11.5f, ink);
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 2, s.CurrentStage, "立方根唯一保号 · ∛(2x-1)+∛(x-5)=0 ⇒ x=2", !s.CounterExampleOn, "立方根保号 ✓");
    }
}
