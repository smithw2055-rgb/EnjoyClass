module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 5 (一次函数, Stage 5) 4-layer MTSDF vector diagram renderer.
// SubMode: 0=5.1(Domain & Vertical Scan), 1=5.2(k!=0 Degenerate), 2=5.3(kb & x-Shift), 3=5.4(Piecewise Origin), 4=5.5★(Intersection Ineq & Two Circles)
public class MathCh5LinearFuncRenderer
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
        float ox = w * 0.30f;
        float oy = topY + panelH * 0.58f;
        float u = 22.0f;

        if (s.SubMode == 4)
        {
            // 5.5 ★ Hard Gate: Two-Line Intersection P(-1,2) & Upper-Line Region x < -1
            s.DrawBackdrop(dc, w, h, "5.5 ★ 一次函数与二元一次方程 · 交点竖直分界线与不等式解集射线");
            dc.DrawLine(30.0f, oy, w * 0.56f, oy, ink, 1.8f);
            dc.DrawLine(ox, topY + 14.0f, ox, topY + panelH - 12.0f, ink, 1.8f);

            // Intersection P(-1, 2)
            float px = ox - 1.0f * u;
            float py = oy - 2.0f * u;
            // Shaded left half-plane (x < -1) where l1 > l2
            dc.FillRoundedRect(30.0f, topY + 14.0f, px - 30.0f, panelH - 26.0f, 0.0f, 0.0f, ParseUtil.ParseColor("#223FE0C0"));
            // Vertical divider x = -1
            dc.DrawLine(px, topY + 14.0f, px, topY + panelH - 12.0f, amber, 1.8f);

            // Line l1 (steeper decreasing: y1 = -x + 1 -> passes (-1,2), (1,0), (-4,5))
            dc.DrawLine(ox - 4.0f * u, oy - 5.0f * u, ox + 3.0f * u, oy + 2.0f * u, teal, 2.6f);
            // Line l2 (increasing: y2 = x + 3 -> passes (-1,2), (-3,0), (2,5))
            dc.DrawLine(ox - 4.0f * u, oy + 1.0f * u, ox + 2.0f * u, oy - 5.0f * u, cyan, 2.6f);

            // Draggable vertical scan ruler driven by PoseParam (0..1 -> x in [-3.5, 2.0])
            float scanX = ox + (-3.5f + pose * 5.5f) * u;
            bool leftSide = scanX < px;
            dc.DrawLine(scanX, topY + 14.0f, scanX, topY + panelH - 12.0f, leftSide ? teal : red, 1.6f);

            // Highlight x-axis solution ray x < -1
            dc.DrawLine(30.0f, oy, px, oy, teal, 4.2f);
            dc.FillEllipse(px, py, 5.5f, 5.5f, amber);
            dc.DrawText("交点 P(-1, 2)", px + 8.0f, py - 18.0f, 98.0f, 16.0f, "Droid Sans Fallback", 11.0f, amber);
            dc.DrawText("解集射线 x < -1", 40.0f, oy + 8.0f, 120.0f, 16.0f, "Droid Sans Fallback", 11.0f, teal);

            float rx = w * 0.60f;
            float rw = w * 0.36f;
            dc.FillRoundedRect(rx, topY + 10.0f, rw, panelH - 20.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(rx, topY + 10.0f, rw, panelH - 20.0f, 10.0f, 10.0f, leftSide ? teal : amber, 1.3f);
            dc.DrawText("数形结合判读仪表", rx + 12.0f, topY + 18.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.DrawText("• 方程组解：x = -1, y = 2\n• 扫描尺位置：" + (leftSide ? "交点左侧 (y1 > y2 ✓)" : "交点右侧 (y1 < y2)") + "\n• 不等式 kx+b > mx+n：\n  看上方直线投射至 x 轴 ⇒ x < -1\n• 严禁错写成纵坐标 y > 2！", rx + 12.0f, topY + 48.0f, rw - 24.0f, 124.0f, "Droid Sans Fallback", 11.3f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 5, s.CurrentStage, "交点竖直分界 · 上方区域投影 x 轴得 x < -1", leftSide && !s.CounterExampleOn, leftSide ? "x < -1 ✓" : "拖动扫描尺");
            return;
        }

        if (s.SubMode == 1)
        {
            // 5.2 k!=0 Degenerate Flat Line
            s.DrawBackdrop(dc, w, h, "5.2 一次函数的概念 · m=3 斜率归零坍缩常值线反例（k ≠ 0 红线）");
            dc.DrawLine(30.0f, oy, w * 0.56f, oy, ink, 1.8f);
            dc.DrawLine(ox, topY + 14.0f, ox, topY + panelH - 12.0f, ink, 1.8f);
            bool degenerate = s.CounterExampleOn || pose >= 0.5f;
            if (degenerate)
            {
                dc.DrawLine(36.0f, oy - 3.0f * u, w * 0.54f, oy - 3.0f * u, red, 3.0f);
                dc.DrawText("✘ m=3 ⇒ k=0 坍缩为水平线 y=4！", 48.0f, oy - 3.0f * u - 22.0f, 230.0f, 18.0f, "Droid Sans Fallback", 11.5f, red);
            }
            else
            {
                dc.DrawLine(ox - 2.0f * u, oy - 4.0f * u, ox + 2.0f * u, oy + 4.0f * u, teal, 2.8f);
                dc.DrawText("✓ m=-3 ⇒ y=-6x-2（一次函数）", ox + 10.0f, topY + 22.0f, 210.0f, 18.0f, "Droid Sans Fallback", 11.5f, teal);
            }
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 5, s.CurrentStage, "m²-8=1 且 m-3≠0 ⇒ 唯一解 m=-3", !degenerate, degenerate ? "k=0 退化红警" : "m = -3 ✓");
            return;
        }

        if (s.SubMode == 3)
        {
            // 5.4 Piecewise Linear Segment 2 Extended to Negative y-intercept (0, -15)
            s.DrawBackdrop(dc, w, h, "5.4 用一次函数解决问题 · 分段第二段反向延长证伪正比例（y=4x-15）");
            float gx0 = 60.0f;
            float gy0 = topY + panelH - 36.0f;
            dc.DrawLine(gx0, gy0, w * 0.56f, gy0, ink, 1.8f);
            dc.DrawLine(gx0, topY + 16.0f, gx0, topY + panelH - 6.0f, ink, 1.8f);
            // Seg 1: (0,0) -> (15,45)
            float kx = gx0 + 120.0f;
            float ky = gy0 - 72.0f;
            dc.DrawLine(gx0, gy0, kx, ky, cyan, 2.6f);
            // Seg 2: (15,45) -> (20,65)
            float ex = kx + 60.0f;
            float ey = ky - 48.0f;
            dc.DrawLine(kx, ky, ex, ey, teal, 2.8f);
            // Reverse extension of Seg 2 hits y-axis BELOW origin at (0, -15)
            dc.DrawLine(gx0, gy0 + 24.0f, kx, ky, red, 1.6f);
            dc.FillEllipse(kx, ky, 5.0f, 5.0f, amber);
            dc.DrawText("拐点 (15, 45)", kx + 8.0f, ky + 2.0f, 96.0f, 16.0f, "Droid Sans Fallback", 10.8f, amber);
            dc.DrawText("反向延长交 (0,-15) 不过原点！", gx0 + 8.0f, gy0 + 10.0f, 210.0f, 16.0f, "Droid Sans Fallback", 10.8f, red);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 5, s.CurrentStage, "第二段设 y=kx+b 代 (15,45),(20,65) 得 y=4x-15", !s.CounterExampleOn, "分段建模 ✓");
            return;
        }

        // SubMode 0 (5.1 Domain) & SubMode 2 (5.3 Shift)
        bool isShift = (s.SubMode == 2);
        s.DrawBackdrop(dc, w, h, isShift
            ? "5.3 一次函数图象与性质 · 左右平移括号律 y=-2(x-2)+3-1=-2x+6"
            : "5.1 变量与函数 · 竖直扫描线单值检验与定义域数轴挖空");
        dc.DrawLine(30.0f, oy, w * 0.56f, oy, ink, 1.8f);
        dc.DrawLine(ox, topY + 14.0f, ox, topY + panelH - 12.0f, ink, 1.8f);
        if (isShift)
        {
            // Original y=-2x+3 vs shifted y=-2x+6
            dc.DrawLine(ox - 1.0f * u, oy - 5.0f * u, ox + 2.5f * u, oy + 2.0f * u, muted, 2.0f);
            dc.DrawLine(ox + 0.5f * u, oy - 5.0f * u, ox + 4.0f * u, oy + 2.0f * u, teal, 2.8f);
            dc.DrawText("原直线 y=-2x+3", ox - 108.0f, oy - 4.0f * u, 110.0f, 16.0f, "Droid Sans Fallback", 10.8f, muted);
            dc.DrawText("右移2下移1：y=-2x+6", ox + 2.0f * u, oy - 3.0f * u, 150.0f, 16.0f, "Droid Sans Fallback", 11.2f, teal);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 5, s.CurrentStage, "左右平移括号内左加右减 · 不经第四象限 b ≥ 0", !s.CounterExampleOn, "y = -2x + 6 ✓");
        }
        else
        {
            // Number line domain ray [-2, +inf) with hollow hole at x=1
            float rayY = oy;
            float xNeg2 = ox - 2.0f * u;
            float xPos1 = ox + 1.0f * u;
            dc.DrawLine(xNeg2, rayY, w * 0.54f, rayY, teal, 4.0f);
            dc.FillEllipse(xNeg2, rayY, 5.5f, 5.5f, teal);
            dc.FillEllipse(xPos1, rayY, 6.0f, 6.0f, ParseUtil.ParseColor("#FF081424"));
            dc.StrokeEllipse(xPos1, rayY, 6.0f, 6.0f, red, 2.2f);
            dc.DrawText("-2 (实心含)", xNeg2 - 28.0f, rayY + 12.0f, 80.0f, 16.0f, "Droid Sans Fallback", 10.5f, teal);
            dc.DrawText("1 (分母挖空)", xPos1 - 30.0f, rayY - 26.0f, 92.0f, 16.0f, "Droid Sans Fallback", 10.5f, red);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 5, s.CurrentStage, "单值对应(竖线至多1交点) · x ≥ -2 且 x ≠ 1", !s.CounterExampleOn, "定义域交集 ✓");
        }
    }
}
