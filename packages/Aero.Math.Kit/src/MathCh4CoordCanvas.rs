module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 4 (平面直角坐标系, Stage 4) 4-layer MTSDF vector diagram renderer.
// SubMode: 0=4.1(Quadrant & Axis Distance Swap), 1=4.2(Mirror/Shift & Bounding-Box Area)
public class MathCh4CoordRenderer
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
        float ox = w * 0.30f;
        float oy = topY + panelH * 0.56f;
        float u = 22.0f;

        // Coordinate Axes (Layer 0)
        dc.DrawLine(30.0f, oy, w * 0.56f, oy, ink, 1.8f);
        dc.DrawLine(ox, topY + 14.0f, ox, topY + panelH - 12.0f, ink, 1.8f);
        dc.DrawText("x", w * 0.56f + 4.0f, oy - 8.0f, 16.0f, 16.0f, "Consolas", 11.5f, ink);
        dc.DrawText("y", ox + 6.0f, topY + 10.0f, 16.0f, 16.0f, "Consolas", 11.5f, ink);

        if (s.SubMode == 0)
        {
            s.DrawBackdrop(dc, w, h, "4.1 点的位置与坐标 · 到 x 轴看 |y|、到 y 轴看 |x| 双向垂线反指图");
            // Re-draw axes above backdrop
            dc.DrawLine(30.0f, oy, w * 0.56f, oy, ink, 1.8f);
            dc.DrawLine(ox, topY + 14.0f, ox, topY + panelH - 12.0f, ink, 1.8f);
            float px = ox - 3.0f * u;
            float py = oy - 4.0f * u;
            // Perpendicular to x-axis (vertical -> |y|=4)
            dc.DrawLine(px, py, px, oy, teal, 2.8f);
            // Perpendicular to y-axis (horizontal -> |x|=3)
            dc.DrawLine(px, py, ox, py, amber, 2.8f);
            dc.FillEllipse(px, py, 5.5f, 5.5f, cyan);
            dc.DrawText("P(-3, 4)", px - 58.0f, py - 22.0f, 76.0f, 16.0f, "Consolas", 11.2f, cyan);
            dc.DrawText("|y|=4 (到x轴)", px - 78.0f, (py + oy) * 0.5f - 8.0f, 84.0f, 16.0f, "Droid Sans Fallback", 10.5f, teal);
            dc.DrawText("|x|=3 (到y轴)", (px + ox) * 0.5f - 36.0f, py - 18.0f, 84.0f, 16.0f, "Droid Sans Fallback", 10.5f, amber);

            float rx = w * 0.60f;
            float rw = w * 0.36f;
            dc.FillRoundedRect(rx, topY + 10.0f, rw, panelH - 20.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(rx, topY + 10.0f, rw, panelH - 20.0f, 10.0f, 10.0f, s.CounterExampleOn ? red : royal, 1.3f);
            dc.DrawText("坐标轴与距离铁律", rx + 12.0f, topY + 20.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.DrawText("• 到 x 轴距离 = |y|（竖直垂线）\n• 到 y 轴距离 = |x|（水平垂线）\n• 在 y 轴上 ⇒ 横坐标 = 0\n• 平行 x 轴 ⇒ 纵坐标相等", rx + 12.0f, topY + 52.0f, rw - 24.0f, 114.0f, "Droid Sans Fallback", 11.4f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 4, s.CurrentStage, "到 x 轴看 |y| · 到 y 轴看 |x|", !s.CounterExampleOn, "距离垂线 ✓");
            return;
        }

        // 4.2 Mirror & Bounding-Box Area Cut (MODEL-M06)
        s.DrawBackdrop(dc, w, h, "4.2 图形平移、轴对称变号与外接矩形割补求面积（MODEL-M06）");
        dc.DrawLine(30.0f, oy, w * 0.56f, oy, ink, 1.8f);
        dc.DrawLine(ox, topY + 14.0f, ox, topY + panelH - 12.0f, ink, 1.8f);

        // Bounding box for A(-1,4), B(-4,-1), C(2,1) -> x in [-4, 2], y in [-1, 4]
        float bx0 = ox - 4.0f * u;
        float by0 = oy - 4.0f * u;
        float bw = 6.0f * u;
        float bh = 5.0f * u;
        dc.StrokeRoundedRect(bx0, by0, bw, bh, 0.0f, 0.0f, amber, 1.6f);
        float ax = ox - 1.0f * u; float ay = oy - 4.0f * u;
        float bx = ox - 4.0f * u; float by = oy + 1.0f * u;
        float cx = ox + 2.0f * u; float cy = oy - 1.0f * u;
        dc.DrawLine(ax, ay, bx, by, teal, 2.5f);
        dc.DrawLine(bx, by, cx, cy, teal, 2.5f);
        dc.DrawLine(cx, cy, ax, ay, teal, 2.5f);
        dc.FillEllipse(ax, ay, 4.5f, 4.5f, cyan);
        dc.FillEllipse(bx, by, 4.5f, 4.5f, cyan);
        dc.FillEllipse(cx, cy, 4.5f, 4.5f, cyan);

        float rx = w * 0.60f;
        float rw = w * 0.36f;
        dc.FillRoundedRect(rx, topY + 10.0f, rw, panelH - 20.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
        dc.StrokeRoundedRect(rx, topY + 10.0f, rw, panelH - 20.0f, 10.0f, 10.0f, royal, 1.3f);
        dc.DrawText("对称法则与割补面积账单", rx + 12.0f, topY + 20.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
        dc.DrawText("• 关于 x 轴对称：(x, -y)\n• 关于 y 轴对称：(-x, y)\n• 外接矩形 6×5 = 30\n• 减三块直角三角形 7.5+4.5+6=18\n• 精确面积 S△ABC = 12！", rx + 12.0f, topY + 52.0f, rw - 24.0f, 122.0f, "Droid Sans Fallback", 11.4f, ink);
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 4, s.CurrentStage, "关于哪轴对称哪轴不变 · 外接矩形割补 S=12", !s.CounterExampleOn, "割补+K字旋转");
    }
}
