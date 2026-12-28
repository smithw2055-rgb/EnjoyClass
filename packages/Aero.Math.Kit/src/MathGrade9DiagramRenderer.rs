module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Dedicated 4-layer MTSDF vector diagram renderer for all 8 Grade-9 Zhongkao Capstone Models (CapstoneId 16..23):
// 16=ZK-M01(Quadratic/Vieta), 17=ZK-M02(Circle/Tangent), 18=ZK-M03(Hidden Circle), 19=ZK-M04(Similarity K-Model),
// 20=ZK-M05(Trig Dual-Rt), 21=ZK-M06(Parabola Area Max), 22=ZK-M07(Existence 2-Lines-1-Circle & Para), 23=ZK-M08(GuaDou/HuBuGui/Apollonius)
public class MathGrade9DiagramRenderer
{
    public static void Render(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        int id = s.CapstoneId;
        if (id == 16) { RenderZk01(dc, s, w, h); return; }
        if (id == 17) { RenderZk02(dc, s, w, h); return; }
        if (id == 18) { RenderZk03(dc, s, w, h); return; }
        if (id == 19) { RenderZk04(dc, s, w, h); return; }
        if (id == 20) { RenderZk05(dc, s, w, h); return; }
        if (id == 21) { RenderZk06(dc, s, w, h); return; }
        if (id == 22) { RenderZk07(dc, s, w, h); return; }
        RenderZk08(dc, s, w, h);
    }

    private static void DrawBox(DrawingContext dc, float x, float y, float w, float h, uint border, string title, string body)
    {
        dc.FillRoundedRect(x, y, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
        dc.StrokeRoundedRect(x, y, w, h, 10.0f, 10.0f, border, 1.35f);
        dc.DrawText(title, x + 12.0f, y + 11.0f, w - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, ParseUtil.ParseColor("#FF38E2FF"));
        dc.DrawText(body, x + 12.0f, y + 36.0f, w - 24.0f, h - 44.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FFEAF6FF"));
    }

    // ZK-M01: 一元二次方程判别式 + 首项 a=0 分类 + 韦达降次
    private static void RenderZk01(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M01 · 一元二次方程判别式、首项分类（a=0防漏）与韦达降次求值");

        float bw = (w - 84.0f) / 3.0f; float by = topY + 12.0f; float bh = panelH - 24.0f;
        DrawBox(dc, 26.0f, by, bw, bh, s.CounterExampleOn ? red : amber,
            "① 首项分类红线（有实根）",
            "方程 mx² - 2x + 1 = 0 有实根：\n• 若未限定“一元二次”：\n  支A：m=0 ⇒ -2x+1=0 有实根 ✓\n  支B：m≠0 且 Δ=4-4m≥0 ⇒ m≤1\n• 综合：m ≤ 1（含 m=0！）");
        DrawBox(dc, 26.0f + bw + 16.0f, by, bw, bh, cyan,
            "② 韦达定理对称恒等式",
            "x² - 3x + 1 = 0 两根 x1, x2：\n• x1 + x2 = 3,  x1·x2 = 1\n• x1² + x2² = (x1+x2)² - 2x1x2\n            = 9 - 2 = 7 ✓\n• 先验 Δ = 9-4 = 5 > 0 存在实根");
        DrawBox(dc, 26.0f + 2.0f * (bw + 16.0f), by, bw, bh, teal,
            "③ 高次降次技巧（根代入）",
            "由 x1² = 3x1 - 1：\n求 x1² + 3x2 = (3x1-1) + 3x2\n            = 3(x1+x2) - 1 = 8 ✓\n（杜绝硬套求根公式展开出错！）");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "有实根检 a=0 · 韦达先验 Δ≥0 · 根代入整体降次", !s.CounterExampleOn, "中考代数 ✓");
    }

    // ZK-M02: 圆的垂径定理 + 切线证垂直 + 同弦优劣弧圆周角互补 (40°/140°)
    private static void RenderZk02(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M02 · 垂径直角三角形、圆周角双解（40°/140°）与切线连半径证垂直");

        float cx = w * 0.25f; float cy = topY + panelH * 0.50f; float r = 68.0f;
        dc.StrokeEllipse(cx, cy, r, r, cyan, 2.2f);
        dc.FillEllipse(cx, cy, 4.5f, 4.5f, ink);
        // Chord AB at y = cy + 32
        float chordY = cy + 30.0f; float half = 61.0f;
        dc.DrawLine(cx - half, chordY, cx + half, chordY, amber, 2.6f);
        // Perpendicular radius OM ⊥ AB
        dc.DrawLine(cx, cy, cx, chordY, teal, 2.2f);
        dc.DrawLine(cx, cy, cx + half, chordY, teal, 2.0f);
        // Inscribed angle points P (major arc -> 40°) and Q (minor arc -> 140°)
        float px = cx - 18.0f; float py = cy - 66.0f;
        float qx = cx + 16.0f; float qy = cy + 66.0f;
        dc.DrawLine(px, py, cx - half, chordY, teal, 1.8f);
        dc.DrawLine(px, py, cx + half, chordY, teal, 1.8f);
        if (s.CaseIndex == 1 || s.AuxLineReveal || s.CounterExampleOn)
        {
            dc.DrawLine(qx, qy, cx - half, chordY, red, 2.0f);
            dc.DrawLine(qx, qy, cx + half, chordY, red, 2.0f);
            dc.DrawText("Q(劣弧140°)", qx + 8.0f, qy - 6.0f, 84.0f, 16.0f, "Droid Sans Fallback", 10.2f, red);
        }
        // Tangent line at right point (cx + r, cy)
        dc.DrawLine(cx + r, cy - 58.0f, cx + r, cy + 58.0f, amber, 2.0f);
        dc.DrawLine(cx, cy, cx + r, cy, cyan, 1.8f);
        dc.DrawText("O", cx - 14.0f, cy - 14.0f, 18.0f, 16.0f, "Consolas", 11.0f, ink);
        dc.DrawText("P(优弧40°)", px - 40.0f, py - 18.0f, 82.0f, 16.0f, "Droid Sans Fallback", 10.2f, teal);
        dc.DrawText("切线⊥半径", cx + r + 6.0f, cy - 18.0f, 76.0f, 16.0f, "Droid Sans Fallback", 10.2f, amber);

        DrawBox(dc, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, s.CounterExampleOn ? red : teal,
            "圆压轴三大必考通法",
            "1. 垂径定理：r² = d² + (c/2)²（r=5, d=3 ⇒ 弦=8）\n2. 同弦圆周角双解：圆心角 80° ⇒ 优弧 40°\n   或劣弧 180°-40° = 140°（防漏钝角！）\n3. 切线证明：有交点“连半径证垂直”，\n   无交点“作垂直证距离等于半径”！");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "垂径勾股 · 同弦优劣弧互补(40°/140°) · 切线双通法", !s.CounterExampleOn, "圆压轴 ✓");
    }

    // ZK-M03: 隐圆（定弦定角 90° 直径圆 + 一箭穿心最短距 OC - r = √5 - 1）
    private static void RenderZk03(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M03 · 隐圆「定弦定角」（90°直径圆）与一箭穿心最值（√5 - 1）");

        // Square ABCD side=2 -> scale 68 -> 136px
        float sx = 72.0f; float sy = topY + 24.0f; float side = 136.0f;
        dc.StrokeRoundedRect(sx, sy, side, side, 0.0f, 0.0f, cyan, 2.0f);
        // Hidden circle with diameter AB (top edge): center O(sx + 68, sy), radius r = 68
        float ox = sx + side * 0.5f; float oy = sy; float r = side * 0.5f;
        dc.StrokeEllipse(ox, oy, r, r, amber, 1.8f);
        // Point C is bottom-right (sx + side, sy + side); line OC hits circle at optimal P!
        float cx = sx + side; float cy = sy + side;
        float dist = 152.05f; // sqrt(68^2 + 136^2)
        float px = ox + (cx - ox) * (r / dist);
        float py = oy + (cy - oy) * (r / dist);
        dc.DrawLine(ox, oy, cx, cy, teal, 2.4f);
        dc.DrawLine(sx, sy, px, py, cyan, 1.6f);
        dc.DrawLine(sx + side, sy, px, py, cyan, 1.6f);
        dc.FillEllipse(ox, oy, 4.5f, 4.5f, amber);
        dc.FillEllipse(px, py, 5.5f, 5.5f, teal);
        dc.FillEllipse(cx, cy, 4.5f, 4.5f, red);
        dc.DrawText("A", sx - 16.0f, sy - 8.0f, 18.0f, 16.0f, "Consolas", 11.0f, ink);
        dc.DrawText("O(圆心)", ox - 20.0f, sy - 20.0f, 62.0f, 16.0f, "Droid Sans Fallback", 10.2f, amber);
        dc.DrawText("B", sx + side + 6.0f, sy - 8.0f, 18.0f, 16.0f, "Consolas", 11.0f, ink);
        dc.DrawText("C(2,2)", cx + 6.0f, cy - 8.0f, 56.0f, 16.0f, "Consolas", 10.6f, red);
        dc.DrawText("P(最短!)", px + 8.0f, py - 10.0f, 62.0f, 16.0f, "Droid Sans Fallback", 10.4f, teal);

        DrawBox(dc, w * 0.50f, topY + 8.0f, w * 0.47f, panelH - 16.0f, teal,
            "隐圆四大判定 + 一箭穿心",
            "• 题型：边长 2 正方形内动点 P 满足 ∠APB=90°\n• 隐圆判定：定弦 AB=2 对定角 90°\n  ⇒ P 轨迹是以 AB 中点 O 为圆心、r=1 的半圆！\n• 一箭穿心求 CP 最小值：\n  OC = √(1² + 2²) = √5 ⇒ CP_min = OC - r = √5 - 1 ✓");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "定弦定角锁隐圆(r=1) · 一箭穿心 CP_min = OC - r = √5 - 1", true, "隐圆最值 ✓");
    }

    // ZK-M04: 一线三等角相似 (△ACD ∽ △CBE) & 直角双垂直射影定理 (CD²=AD·BD)
    private static void RenderZk04(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M04 · 一线三等角相似（△ACD ∽ △CBE）与双垂直射影定理（CD²=AD·BD）");

        // Right triangle ABC with altitude CD to hypotenuse AB (AD=4, BD=9 => CD=6!)
        float ax = 52.0f; float bx = w * 0.46f; float by = topY + panelH - 36.0f;
        float dx = ax + (bx - ax) * (4.0f / 13.0f);
        float cy = by - 104.0f;
        dc.DrawLine(ax, by, bx, by, cyan, 2.6f);
        dc.DrawLine(ax, by, dx, cy, amber, 2.6f);
        dc.DrawLine(bx, by, dx, cy, teal, 2.6f);
        dc.DrawLine(dx, cy, dx, by, redOrAmber(s.CounterExampleOn), 2.8f);
        dc.DrawText("A", ax - 14.0f, by + 4.0f, 18.0f, 16.0f, "Consolas", 11.2f, ink);
        dc.DrawText("D(AD=4)", dx - 24.0f, by + 6.0f, 64.0f, 16.0f, "Consolas", 10.6f, amber);
        dc.DrawText("B(BD=9)", bx - 22.0f, by + 6.0f, 64.0f, 16.0f, "Consolas", 10.6f, teal);
        dc.DrawText("C(90°)", dx - 18.0f, cy - 20.0f, 56.0f, 16.0f, "Consolas", 11.0f, ink);
        dc.DrawText("CD=6", dx + 8.0f, (cy + by) * 0.5f - 8.0f, 48.0f, 16.0f, "Consolas", 11.2f, teal);

        DrawBox(dc, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, teal,
            "相似母模型升级（九年级解锁）",
            "• 射影定理（双垂直）：Rt△ADC ∽ Rt△CDB\n  ⇒ CD² = AD · BD = 4 × 9 = 36 ⇒ CD = 6 ✓\n  另 AC² = AD·AB，BC² = BD·AB\n• 一线三等角：三个相等角 α 落在同一直线\n  ⇒ 由外角定理导角直接证 △ACD ∽ △CBE！");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "射影定理 CD²=AD·BD=36 ⇒ CD=6 · 一线三等角证相似", true, "相似母模型 ✓");
    }

    private static uint redOrAmber(bool warn)
    {
        return warn ? ParseUtil.ParseColor("#FFEF6D6D") : ParseUtil.ParseColor("#FF3FE0C0");
    }

    // ZK-M05: 锐角三角函数双直角母子型测高建模 (30°, 60°, 间距40m => h = 20√3 m)
    private static void RenderZk05(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M05 · 锐角三角函数双直角母子型测高（d=40, 30°/60° ⇒ h = 20√3）");

        float bx = w * 0.44f; float by = topY + panelH - 34.0f;
        float topTowerY = topY + 28.0f;
        float d1x = bx - 66.0f;  // 60° point D
        float c1x = bx - 198.0f; // 30° point C (CD = 40 m)
        dc.DrawLine(c1x - 16.0f, by, bx + 20.0f, by, ink, 1.8f);
        dc.DrawLine(bx, topTowerY, bx, by, teal, 3.2f);
        dc.DrawLine(c1x, by, bx, topTowerY, cyan, 2.2f);
        dc.DrawLine(d1x, by, bx, topTowerY, amber, 2.2f);
        dc.DrawText("塔顶 A", bx - 12.0f, topTowerY - 20.0f, 58.0f, 16.0f, "Droid Sans Fallback", 10.6f, teal);
        dc.DrawText("C(30°)", c1x - 18.0f, by + 6.0f, 52.0f, 16.0f, "Consolas", 10.6f, cyan);
        dc.DrawText("D(60°)", d1x - 18.0f, by + 6.0f, 52.0f, 16.0f, "Consolas", 10.6f, amber);
        dc.DrawText("CD = 40m", (c1x + d1x) * 0.5f - 28.0f, by - 20.0f, 72.0f, 16.0f, "Consolas", 10.6f, ink);
        dc.DrawText("h=?", bx + 8.0f, (topTowerY + by) * 0.5f, 34.0f, 16.0f, "Consolas", 11.2f, teal);

        DrawBox(dc, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, teal,
            "双直角共高设 h 建方程通法",
            "• 设塔高 AB = h（保留精确根式，最后再近似！）\n• Rt△ABD：BD = h / tan60° = (√3/3)h\n• Rt△ABC：BC = h / tan30° = √3·h\n• 母子型作差：BC - BD = 40\n  ⇒ (2√3/3)h = 40 ⇒ h = 20√3 m ✓");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "母子型作差 h(cot30°-cot60°)=d ⇒ h = 20√3", true, "精确测高 ✓");
    }

    // ZK-M06: 二次函数铅锤高面积最值 (y=-x²+2x+3 与直线 y=-x+3 间 △PAB 最大面积 = 8)
    private static void RenderZk06(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M06 · 二次函数铅锤高面积最值（S = ½ · 水平宽 · 铅锤高_max）");

        float ox = w * 0.16f; float oy = topY + panelH - 36.0f; float ux = 38.0f; float uy = 24.0f;
        dc.DrawLine(28.0f, oy, w * 0.48f, oy, ink, 1.6f);
        dc.DrawLine(ox, topY + 14.0f, ox, topY + panelH - 12.0f, ink, 1.6f);
        // Plot parabola y = -x² + 4x (passes (0,0), (2,4), (4,0)) & chord (0,0)-(4,0) or y=-x²+2x+3 chord (0,3)-(3,0)
        // Use clean parabola y = -x² + 4x with chord A(0,0) to B(4,0) or shifted chord y = -x + 4 -> intersections (0,4)? No: y=-x²+3x+4 & chord y=-x+4 -> ints (0,4) and (4,0), diff = -x²+4x, max=4 at x=2 -> S = 1/2 * 4 * 4 = 8!
        int st = 20; int i = 0;
        while (i < st)
        {
            float x0 = -0.4f + 4.8f * ((float)i / (float)st);
            float x1 = -0.4f + 4.8f * ((float)(i + 1) / (float)st);
            float y0 = -x0 * x0 + 3.0f * x0 + 4.0f;
            float y1 = -x1 * x1 + 3.0f * x1 + 4.0f;
            dc.DrawLine(ox + x0 * ux, oy - y0 * uy * 0.72f, ox + x1 * ux, oy - y1 * uy * 0.72f, cyan, 2.4f);
            i = i + 1;
        }
        // Chord AB: A(0,4) -> B(4,0)
        float ax = ox; float ay = oy - 4.0f * uy * 0.72f;
        float bx = ox + 4.0f * ux; float by = oy;
        dc.DrawLine(ax, ay, bx, by, amber, 2.4f);
        // Optimal P(2, 6) and Q(2, 2) on chord -> plumb height PQ = 4!
        float px = ox + 2.0f * ux; float py = oy - 6.0f * uy * 0.72f; float qy = oy - 2.0f * uy * 0.72f;
        dc.DrawLine(px, py, px, qy, teal, 3.0f);
        dc.DrawLine(ax, ay, px, py, teal, 1.8f); dc.DrawLine(bx, by, px, py, teal, 1.8f);
        dc.FillEllipse(px, py, 5.0f, 5.0f, teal); dc.FillEllipse(px, qy, 4.5f, 4.5f, amber);
        dc.DrawText("P(2,6) 铅锤最大!", px + 8.0f, py - 10.0f, 108.0f, 16.0f, "Droid Sans Fallback", 10.4f, teal);
        dc.DrawText("Q(2,2)", px + 8.0f, qy - 6.0f, 52.0f, 16.0f, "Consolas", 10.4f, amber);

        DrawBox(dc, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, teal,
            "铅锤高万能公式（S = ½·w·h）",
            "• 抛物线 y=-x²+3x+4 与直线 y=-x+4\n  交于 A(0,4)、B(4,0) ⇒ 水平宽 w = 4\n• 设 P(t,-t²+3t+4), Q(t,-t+4) (0<t<4)\n• 铅锤高 PQ = -t²+4t = -(t-2)² + 4\n• t = 2 时最大 h=4 ⇒ S_max = ½×4×4 = 8 ✓");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "S△PAB = ½·水平宽·(y_P - y_Q) · 配方 t=2 得 S_max = 8", true, "面积最值 = 8 ✓");
    }

    // ZK-M07: 二次函数几何存在性（直角「两线一圆」+ 平行四边形对角线中点平移 3 解）
    private static void RenderZk07(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M07 · 二次函数存在性终极通法（直角「两线一圆」& 平行四边形三对角线）");

        float cx = w * 0.26f; float cy = topY + panelH * 0.52f;
        float ax = cx - 64.0f; float ay = cy + 20.0f;
        float bx = cx + 64.0f; float by = cy - 20.0f;
        // Two perpendicular lines at A and B + circle with diameter AB
        dc.DrawLine(ax, ay, bx, by, ink, 2.8f);
        dc.StrokeEllipse(cx, cy, 67.0f, 67.0f, teal, 2.0f);
        // Perp lines (slope of AB = -40/128 -> perp slope = +128/40)
        dc.DrawLine(ax - 22.0f, ay - 70.0f, ax + 22.0f, ay + 70.0f, cyan, 2.0f);
        dc.DrawLine(bx - 22.0f, by - 70.0f, bx + 22.0f, by + 70.0f, amber, 2.0f);
        dc.FillEllipse(ax, ay, 5.0f, 5.0f, cyan); dc.FillEllipse(bx, by, 5.0f, 5.0f, amber);
        dc.DrawText("线1: ∠A=90°", ax - 64.0f, ay - 62.0f, 84.0f, 16.0f, "Droid Sans Fallback", 10.2f, cyan);
        dc.DrawText("线2: ∠B=90°", bx + 8.0f, by - 64.0f, 84.0f, 16.0f, "Droid Sans Fallback", 10.2f, amber);
        dc.DrawText("圆: ∠P=90°(直径AB)", cx - 54.0f, cy + 72.0f, 128.0f, 16.0f, "Droid Sans Fallback", 10.4f, teal);

        DrawBox(dc, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, s.CounterExampleOn ? red : teal,
            "三大几何存在性口诀表",
            "• 等腰三角形：两圆一线（圆A、圆B、中垂线）\n• 直角三角形：两线一圆（过A/B垂线 + 直径圆）\n• 平行四边形（已知三定点 A,B,C 求第四点 D）：\n  按谁作对角线分 3 类中点平移公式：\n  D1=A+B-C、D2=A+C-B、D3=B+C-A（共 3 解！）");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "直角「两线一圆」 · 平行四边形三对角线中点公式（3 解）", !s.CounterExampleOn, "存在性全齐 ✓");
    }

    // ZK-M08: 江苏中考最值终极三杰：胡不归 (PA + ½PB) & 瓜豆/阿氏圆
    private static void RenderZk08(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M08 · 中考最值终极三杰：胡不归（PA+½PB 垂线拉直）、瓜豆原理与阿氏圆");

        // HuBuGui: Line l horizontal, B on l, ray BM at 30° below l -> sin30° = 1/2 -> PH = 1/2 PB!
        float bx = 74.0f; float by = topY + panelH * 0.52f;
        dc.DrawLine(34.0f, by, w * 0.48f, by, cyan, 2.2f); // Track l for P
        dc.DrawLine(bx, by, bx + 200.0f, by + 115.0f, amber, 2.2f); // Auxiliary 30° ray BM
        float ax = bx + 116.0f; float ay = by - 72.0f;
        // Optimal perpendicular from A to ray BM
        float px = bx + 84.0f;
        float hx = bx + 62.0f; float hy = by + 36.0f;
        dc.DrawLine(ax, ay, px, by, teal, 2.4f);
        dc.DrawLine(px, by, hx, hy, teal, 2.4f);
        dc.DrawLine(bx, by, px, by, red, 2.0f);
        dc.FillEllipse(ax, ay, 5.0f, 5.0f, teal); dc.FillEllipse(bx, by, 5.0f, 5.0f, amber); dc.FillEllipse(px, by, 4.5f, 4.5f, ink);
        dc.DrawText("A", ax + 6.0f, ay - 10.0f, 20.0f, 16.0f, "Consolas", 11.2f, teal);
        dc.DrawText("B(∠=30°)", bx - 22.0f, by + 8.0f, 64.0f, 16.0f, "Consolas", 10.4f, amber);
        dc.DrawText("P(动点)", px + 4.0f, by - 18.0f, 58.0f, 16.0f, "Droid Sans Fallback", 10.4f, ink);
        dc.DrawText("PH=½PB", hx - 48.0f, hy + 4.0f, 58.0f, 16.0f, "Consolas", 10.4f, teal);

        DrawBox(dc, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, teal,
            "带系数加权最值与轨迹三绝",
            "1. 胡不归（P在直线上, k<1）：作锐角 sinθ=k，\n   把 k·PB 化为垂线段 PH，垂线段最短！\n   （如 AB=4, ∠=60° ⇒ PA+½PB ≥ 2√3）\n2. 阿氏圆（P在定圆上）：找点 Q 使 OP/r=r/OQ=k\n   构母子相似转化 k·PB = PQ！\n3. 瓜豆原理：主从定角定比 ⇒ 轨迹同形！");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "胡不归 sinθ=k · 阿氏圆母子相似 · 瓜豆主从同轨", true, "中考终极最值 ✓");
    }
}
