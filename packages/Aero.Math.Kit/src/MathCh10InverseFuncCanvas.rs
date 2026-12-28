module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// G8B Chapter 10 (反比例函数, Stage 10) per-section MTSDF vector renderer.
// SubMode: 0=10.1 Concept & xy=k Pressure Link, 1=10.2★ Cross-Quadrant & 4-Interval Hard Gate, 2=10.3 First-Quadrant Modeling
public class MathCh10InverseFuncRenderer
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

        float topY = s.CounterExampleOn ? 78.0f : 52.0f;
        float panelH = h - topY - 56.0f;

        if (s.SubMode == 0)
        {
            // 10.1 Concept: Three equivalent forms + constant product xy = k table + p = F/S
            s.DrawBackdrop(dc, w, h, "10.1 反比例函数 · 三种等价形态（xy=k, y=k/x, y=kx⁻¹）与压强 p=F/S");
            float bw = (w - 72.0f) * 0.48f; float by = topY + 14.0f; float bh = panelH - 28.0f;
            dc.FillRoundedRect(24.0f, by, bw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(24.0f, by, bw, bh, 10.0f, 10.0f, cyan, 1.4f);
            dc.DrawText("乘积恒定识别表（xy = 600）", 36.0f, by + 12.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.DrawText("面积 S (m²) :  0.2  |  0.4  |  0.5  |  1.0\n压强 p (Pa) : 3000  | 1500  | 1200  |  600\n乘积 p · S  :  600  |  600  |  600  |  600 ✓\n\n• 定义域禁区：x ≠ 0 且 y ≠ 0（永不交坐标轴）", 36.0f, by + 44.0f, bw - 24.0f, bh - 54.0f, "Droid Sans Fallback", 11.2f, ink);

            float rx = 24.0f + bw + 24.0f;
            dc.FillRoundedRect(rx, by, bw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102438"));
            dc.StrokeRoundedRect(rx, by, bw, bh, 10.0f, 10.0f, s.CounterExampleOn ? red : teal, 1.5f);
            dc.DrawText("含参双门槛（防 k = 0 退化）", rx + 12.0f, by + 12.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, teal);
            dc.DrawText("y = (m-2)x^(|m|-3) 为反比例函数：\n1. 指数门槛：|m| - 3 = -1 ⇒ m = ±2\n2. 系数门槛：m - 2 ≠ 0 ⇒ m ≠ 2\n3. 唯一解：m = -2 ✓", rx + 12.0f, by + 44.0f, bw - 24.0f, bh - 54.0f, "Droid Sans Fallback", 11.4f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 10, s.CurrentStage, "xy=k(k≠0) · 指数=-1 且系数非零 ⇒ m=-2", !s.CounterExampleOn, "反比例定义 ✓");
            return;
        }

        if (s.SubMode == 2)
        {
            // 10.3 First-Quadrant Safety Threshold Modeling (p = 600/S <= 1500 => S >= 0.4)
            s.DrawBackdrop(dc, w, h, "10.3 用反比例函数解决问题 · 第一象限单调递减与压强安全阈值（S ≥ 0.4 m²）");
            float gx = 58.0f; float gy = topY + panelH - 32.0f; float gw = w * 0.44f; float gh = panelH - 50.0f;
            dc.DrawLine(gx, gy, gx + gw, gy, ink, 1.8f);
            dc.DrawLine(gx, gy - gh, gx, gy, ink, 1.8f);
            dc.DrawText("面积 S (m²)", gx + gw - 74.0f, gy + 6.0f, 80.0f, 16.0f, "Droid Sans Fallback", 10.4f, ink);
            dc.DrawText("压强 p", gx - 46.0f, gy - gh - 2.0f, 52.0f, 16.0f, "Droid Sans Fallback", 10.4f, ink);

            // First-quadrant hyperbola p = 600 / S (S in [0.22, 1.2], p in [0, 3000])
            int st = 16; int idx = 0;
            while (idx < st)
            {
                float s0 = 0.22f + 0.98f * ((float)idx / (float)st);
                float s1 = 0.22f + 0.98f * ((float)(idx + 1) / (float)st);
                float p0 = 600.0f / s0; float p1 = 600.0f / s1;
                dc.DrawLine(gx + (s0 / 1.25f) * gw, gy - (p0 / 3000.0f) * gh, gx + (s1 / 1.25f) * gw, gy - (p1 / 3000.0f) * gh, cyan, 2.6f);
                idx = idx + 1;
            }
            // Threshold line p = 1500 Pa at S = 0.4 m²
            float ySafe = gy - 0.5f * gh;
            float xSafe = gx + (0.4f / 1.25f) * gw;
            dc.DrawLine(gx, ySafe, gx + gw, ySafe, red, 1.6f);
            dc.DrawLine(xSafe, ySafe, xSafe, gy, amber, 1.6f);
            dc.DrawLine(xSafe, gy, gx + gw, gy, teal, 4.2f);
            dc.FillEllipse(xSafe, ySafe, 5.5f, 5.5f, amber);
            dc.DrawText("安全界 (0.4, 1500)", xSafe + 8.0f, ySafe - 18.0f, 120.0f, 16.0f, "Consolas", 10.5f, amber);
            dc.DrawText("安全区 S ≥ 0.4 m²", xSafe + 14.0f, gy + 6.0f, 128.0f, 16.0f, "Droid Sans Fallback", 10.6f, teal);

            float rx3 = w * 0.55f; float rw3 = w * 0.41f;
            dc.FillRoundedRect(rx3, topY + 10.0f, rw3, panelH - 20.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(rx3, topY + 10.0f, rw3, panelH - 20.0f, 10.0f, 10.0f, teal, 1.3f);
            dc.DrawText("实际反比例建模三步", rx3 + 12.0f, topY + 20.0f, rw3 - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.DrawText("1. 锁定第一象限（S > 0）\n2. 由实测点定 k = F = 600 N\n3. p = 600/S ≤ 1500 ⇒ S ≥ 0.4 m²\n• 工程反比例：8xy = 120 ⇒ y = 15/x", rx3 + 12.0f, topY + 52.0f, rw3 - 24.0f, 118.0f, "Droid Sans Fallback", 11.4f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 10, s.CurrentStage, "第一象限 S>0 单调递减 · 压强安全界 S ≥ 0.4 m²", true, "实际建模 ✓");
            return;
        }

        // 10.2 ★ Hard Gate: Cross-quadrant gap (y=-6/x), |k| vs |k|/2 area, and 4-interval inequality with x=0
        float ox = w * 0.30f; float oy = topY + panelH * 0.52f; float u = 22.0f;
        s.DrawBackdrop(dc, w, h, "10.2 ★ 反比例函数 · 跨象限鸿沟、|k|/2 面积与含 y 轴四区间不等式");
        dc.DrawLine(28.0f, oy, w * 0.56f, oy, ink, 1.8f);
        dc.DrawLine(ox, topY + 12.0f, ox, topY + panelH - 10.0f, red, 2.2f);
        dc.DrawText("x=0 (渐近断开线!)", ox + 6.0f, topY + 10.0f, 122.0f, 16.0f, "Droid Sans Fallback", 10.2f, red);

        int steps = 16; int i = 0;
        while (i < steps)
        {
            float x0 = -4.5f + 3.3f * ((float)i / (float)steps); float x1 = -4.5f + 3.3f * ((float)(i + 1) / (float)steps);
            dc.DrawLine(ox + x0 * u, oy - (-6.0f / x0) * u * 0.65f, ox + x1 * u, oy - (-6.0f / x1) * u * 0.65f, cyan, 2.4f);
            float p0 = 1.2f + 3.3f * ((float)i / (float)steps); float p1 = 1.2f + 3.3f * ((float)(i + 1) / (float)steps);
            dc.DrawLine(ox + p0 * u, oy - (-6.0f / p0) * u * 0.65f, ox + p1 * u, oy - (-6.0f / p1) * u * 0.65f, cyan, 2.4f);
            i = i + 1;
        }
        float ax = ox - 2.0f * u; float ay = oy - 3.0f * u * 0.65f;
        float bx = ox + 3.0f * u; float by = oy + 2.0f * u * 0.65f;
        dc.DrawLine(ox - 3.6f * u, oy - 4.6f * u * 0.65f, ox + 4.2f * u, oy + 3.2f * u * 0.65f, amber, 2.2f);
        dc.DrawLine(ax, ay, ax, oy, teal, 2.0f); dc.DrawLine(ox, oy, ax, ay, teal, 2.0f);
        dc.FillEllipse(ax, ay, 5.0f, 5.0f, teal); dc.FillEllipse(bx, by, 5.0f, 5.0f, amber);
        dc.DrawText("A(-2,3)", ax - 54.0f, ay - 16.0f, 60.0f, 16.0f, "Consolas", 10.5f, teal);
        dc.DrawText("B(3,-2)", bx + 6.0f, by - 6.0f, 60.0f, 16.0f, "Consolas", 10.5f, amber);
        dc.DrawLine(ax, topY + 14.0f, ax, topY + panelH - 12.0f, muted, 1.2f);
        dc.DrawLine(bx, topY + 14.0f, bx, topY + panelH - 12.0f, muted, 1.2f);
        dc.DrawLine(28.0f, oy, ax, oy, teal, 4.0f);
        dc.DrawLine(ox + 3.0f, oy, bx, oy, teal, 4.0f);

        float rx = w * 0.59f; float rw = w * 0.37f;
        dc.FillRoundedRect(rx, topY + 10.0f, rw, panelH - 20.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
        dc.StrokeRoundedRect(rx, topY + 10.0f, rw, panelH - 20.0f, 10.0f, 10.0f, royal, 1.3f);
        dc.DrawText("反比例三大硬核防坑", rx + 12.0f, topY + 18.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
        dc.DrawText("1. 跨象限比大小：A(-2,3) > B(3,-2)\n   必强调“在每个象限内”！\n2. 面积不变量：矩形=|k|=6\n   S△OAx=|k|/2=3 ⇒ 二象限 k=-6\n3. 四区间不等式(含 x=0 分界)：\n   y1>y2 ⇒ x < -2 或 0 < x < 3！", rx + 12.0f, topY + 48.0f, rw - 24.0f, 130.0f, "Droid Sans Fallback", 11.2f, ink);
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 10, s.CurrentStage, "每个象限内单调 · S△=|k|/2 · 必含 y 轴 x=0 分界", !s.CounterExampleOn, "四区间解集 ✓");
    }
}
