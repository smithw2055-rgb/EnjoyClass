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

    private static void DrawBox(DrawingContext dc, MathDiagramStage s, float x, float y, float w, float h, uint border, string title, string body)
    {
        dc.FillRoundedRect(x, y, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFFDFBF6"));
        dc.StrokeRoundedRect(x, y, w, h, 10.0f, 10.0f, border, 1.35f);
        FormulaDraw.Text(dc, title, x + 12.0f, y + 11.0f, w - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, ParseUtil.ParseColor("#FF157A8E"));
        FormulaDraw.Text(dc, s.Reasoning(body), x + 12.0f, y + 36.0f, w - 24.0f, h - 44.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FF1F252B"));
    }

    // ZK-M01: 一元二次方程判别式 + 首项 a=0 分类 + 韦达降次
    private static void RenderZk01(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M01 · 一元二次方程判别式、首项分类（a=0防漏）与韦达降次求值");

        float bw = (w - 84.0f) / 3.0f; float by = topY + 12.0f; float bh = panelH - 24.0f;
        DrawBox(dc, s, 26.0f, by, bw, bh, s.CounterExampleOn ? red : amber,
            "① 首项分类红线（有实根）",
            "方程 mx² - 2x + 1 = 0 有实根：\n• 若未限定“一元二次”：\n  支A：m=0 ⇒ -2x+1=0 有实根 ✓\n  支B：m≠0 且 Δ=4-4m≥0 ⇒ m≤1\n• 综合：m ≤ 1（含 m=0！）");
        if (s.AuxLineReveal || s.CaseIndex == 1) DrawBox(dc, s, 26.0f + bw + 16.0f, by, bw, bh, cyan,
            "② 韦达定理对称恒等式",
            "x² - 3x + 1 = 0 两根 x1, x2：\n• x1 + x2 = 3,  x1·x2 = 1\n• x1² + x2² = (x1+x2)² - 2x1x2\n            = 9 - 2 = 7 ✓\n• 先验 Δ = 9-4 = 5 > 0 存在实根");
        if (s.CurrentStage >= 3 || s.CaseIndex == 1) DrawBox(dc, s, 26.0f + 2.0f * (bw + 16.0f), by, bw, bh, teal,
            "③ 高次降次技巧（根代入）",
            "由 x1² = 3x1 - 1：\n求 x1² + 3x2 = (3x1-1) + 3x2\n            = 3(x1+x2) - 1 = 8 ✓\n（杜绝硬套求根公式展开出错！）");
        float start = s.CaseIndex == 0 ? -0.8f : 0.2f;
        float m = start + 1.6f * s.Sweep();
        string kind = m > 1.0f ? "无实根" : "两个实根";
        if (Math.Absf(m) < 0.005f) { kind = "一次方程"; }
        if (Math.Absf(m - 1.0f) < 0.005f) { kind = "重根"; }
        s.ParameterAxis(dc, 36.0f, by + bh - 12.0f, w - 72.0f, start, start + 1.6f, s.CaseIndex == 0 ? 0.0f : 1.0f, "m",
            "Δ = " + MathCoreClient.Fmt2(4.0f - 4.0f * m) + "   " + kind);
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "有实根检 a=0 · 韦达先验 Δ≥0 · 根代入整体降次", !s.CounterExampleOn, "中考代数 ✓");
    }

    // ZK-M02: 圆的垂径定理 + 切线证垂直 + 同弦优劣弧圆周角互补 (40°/140°)
    private static void RenderZk02(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M02 · 垂径直角三角形、圆周角双解（40°/140°）与切线连半径证垂直");

        float cx = w * 0.25f; float cy = topY + panelH * 0.50f; float r = Math.Minf(68.0f, panelH * 0.31f);
        dc.StrokeEllipse(cx, cy, r, r, cyan, 2.2f);
        dc.FillEllipse(cx, cy, 4.5f, 4.5f, ink);
        if (s.CaseIndex == 1)
        {
            // AB is a diameter. The tangent at D meets ray AC at E.
            float t = 0.78f + 0.40f * s.Sweep();
            float vx = r * Math.Cosf(t); float vy = -r * Math.Sinf(t);
            float dx = cx + vx; float dy = cy + vy;
            float ex = cx - r + (1.0f + Math.Cosf(t)) * vx;
            float ey = cy + (1.0f + Math.Cosf(t)) * vy;
            float endX = cx + r * Math.Cosf(2.0f * t);
            float endY = cy - r * Math.Sinf(2.0f * t);
            dc.DrawLine(cx - r, cy, cx + r, cy, cyan, 2.0f);
            dc.DrawLine(cx - r, cy, ex, ey, teal, 2.0f);
            dc.DrawLine(cx - r, cy, dx, dy, amber, 2.0f);
            dc.DrawLine(ex, ey, dx - vy * 0.58f, dy + vx * 0.58f, amber, 2.0f);
            if (s.AuxLineReveal) { dc.DrawLine(cx, cy, dx, dy, teal, 2.4f); }
            s.Mark(dc, cx - r, cy, "A", ink); s.Mark(dc, cx + r, cy, "B", ink);
            dc.FillEllipse(endX, endY, 3.5f, 3.5f, ink);
            FormulaDraw.Text(dc, "C", endX - 14.0f, endY, 16.0f, 16.0f, "Consolas", 11.5f, ink); s.Mark(dc, dx, dy, "D", ink);
            s.Mark(dc, ex, ey, "E", ink); s.Mark(dc, cx, cy, "O", ink);
            DrawBox(dc, s, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, teal,
                "角平分线与切线判定", "AB 为直径，AD 平分 ∠BAC。\n连接 OD，利用 OA=OD。\n∠ODA=∠OAD=∠CAD，故 OD∥AC。\n由 DE⊥AC 得 OD⊥DE。\nD 在圆上，所以 DE 是切线。");
            StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "连接半径，再证垂直", true, "切线判定");
            return;
        }
        // A chord subtending 80 degrees at the center.
        float chordY = cy + 0.766044f * r; float half = 0.642788f * r;
        dc.DrawLine(cx - half, chordY, cx + half, chordY, amber, 2.6f);
        // Perpendicular radius OM ⊥ AB
        dc.DrawLine(cx, cy, cx, chordY, teal, 2.2f);
        dc.DrawLine(cx, cy, cx + half, chordY, teal, 2.0f);
        // Inscribed angle points P (major arc -> 40°) and Q (minor arc -> 140°)
        float angle = 0.9f * Math.Sinf(s.AnimClock);
        float px = cx + r * Math.Sinf(angle); float py = cy - r * Math.Cosf(angle);
        float qx = cx + r * Math.Sinf(angle * 0.52f); float qy = cy + r * Math.Cosf(angle * 0.52f);
        dc.DrawLine(px, py, cx - half, chordY, teal, 1.8f);
        dc.DrawLine(px, py, cx + half, chordY, teal, 1.8f);
        if (s.AuxLineReveal || s.CounterExampleOn)
        {
            dc.DrawLine(qx, qy, cx - half, chordY, red, 2.0f);
            dc.DrawLine(qx, qy, cx + half, chordY, red, 2.0f);
            FormulaDraw.Text(dc, "Q(劣弧140°)", qx + 8.0f, qy - 6.0f, 84.0f, 16.0f, "Droid Sans Fallback", 10.2f, red);
        }
        // Tangent line at right point (cx + r, cy)
        dc.DrawLine(cx + r, cy - 58.0f, cx + r, cy + 58.0f, amber, 2.0f);
        dc.DrawLine(cx, cy, cx + r, cy, cyan, 1.8f);
        FormulaDraw.Text(dc, "O", cx - 14.0f, cy - 14.0f, 18.0f, 16.0f, "Consolas", 11.0f, ink);
        FormulaDraw.Text(dc, "P(优弧40°)", px - 40.0f, py - 18.0f, 82.0f, 16.0f, "Droid Sans Fallback", 10.2f, teal);
        FormulaDraw.Text(dc, "切线⊥半径", cx + r + 6.0f, cy - 18.0f, 76.0f, 16.0f, "Droid Sans Fallback", 10.2f, amber);

        DrawBox(dc, s, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, s.CounterExampleOn ? red : teal,
            "圆压轴三大必考通法",
            "1. 垂径定理：r² = d² + (c/2)²（r=5, d=3 ⇒ 弦=8）\n2. 同弦圆周角双解：圆心角 80° ⇒ 优弧 40°\n   或劣弧 180°-40° = 140°（防漏钝角！）\n3. 切线证明：有交点“连半径证垂直”，\n   无交点“作垂直证距离等于半径”！");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "垂径勾股 · 同弦优劣弧互补(40°/140°) · 切线双通法", !s.CounterExampleOn, "圆压轴 ✓");
    }

    // ZK-M03: 隐圆（定弦定角 90° 直径圆 + 一箭穿心最短距 OC - r = √5 - 1）
    private static void RenderZk03(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M03 · 隐圆「定弦定角」（90°直径圆）与一箭穿心最值（√5 - 1）");

        // Square ABCD side=2 -> scale 68 -> 136px
        float sx = 72.0f; float sy = topY + 24.0f; float side = panelH - 48.0f;
        if (side > w * 0.32f) { side = w * 0.32f; }
        dc.StrokeRoundedRect(sx, sy, side, side, 0.0f, 0.0f, cyan, 2.0f);
        // Hidden circle with diameter AB (top edge): center O(sx + 68, sy), radius r = 68
        float ox = sx + side * 0.5f; float oy = sy; float r = side * 0.5f;
        if (s.AuxLineReveal)
        {
            int j = 0;
            while (j < 48)
            {
                float a = (float)j * 3.141593f / 48.0f;
                float b = (float)(j + 1) * 3.141593f / 48.0f;
                dc.DrawLine(ox + r * Math.Cosf(a), oy + r * Math.Sinf(a), ox + r * Math.Cosf(b), oy + r * Math.Sinf(b), amber, 1.8f);
                j = j + 1;
            }
        }
        // Point C is bottom-right (sx + side, sy + side); line OC hits circle at optimal P!
        float cx = sx + side; float cy = sy + side;
        float angle = s.CaseIndex == 1 ? 1.107149f + 0.45f * (1.0f - s.Sweep()) : 1.57f + 1.30f * Math.Sinf(s.AnimClock);
        float px = ox + r * Math.Cosf(angle);
        float py = oy + r * Math.Sinf(angle);
        dc.DrawLine(px, py, cx, cy, red, 1.8f);
        if (s.AuxLineReveal) { dc.DrawLine(ox, oy, cx, cy, teal, 2.4f); }
        dc.DrawLine(sx, sy, px, py, cyan, 1.6f);
        dc.DrawLine(sx + side, sy, px, py, cyan, 1.6f);
        dc.FillEllipse(ox, oy, 4.5f, 4.5f, amber);
        dc.FillEllipse(px, py, 5.5f, 5.5f, teal);
        dc.FillEllipse(cx, cy, 4.5f, 4.5f, red);
        FormulaDraw.Text(dc, "A", sx - 16.0f, sy - 8.0f, 18.0f, 16.0f, "Consolas", 11.0f, ink);
        FormulaDraw.Text(dc, "O(圆心)", ox - 20.0f, sy - 20.0f, 62.0f, 16.0f, "Droid Sans Fallback", 10.2f, amber);
        FormulaDraw.Text(dc, "B", sx + side + 6.0f, sy - 8.0f, 18.0f, 16.0f, "Consolas", 11.0f, ink);
        FormulaDraw.Text(dc, "C(2,2)", cx + 6.0f, cy - 8.0f, 56.0f, 16.0f, "Consolas", 10.6f, red);
        FormulaDraw.Text(dc, s.CaseIndex == 1 ? "P(趋近最短)" : "P", px + 8.0f, py - 10.0f, 62.0f, 16.0f, "Droid Sans Fallback", 10.4f, teal);

        DrawBox(dc, s, w * 0.50f, topY + 8.0f, w * 0.47f, panelH - 16.0f, teal,
            "隐圆四大判定 + 一箭穿心",
            "• 题型：边长 2 正方形内动点 P 满足 ∠APB=90°\n• 隐圆判定：定弦 AB=2 对定角 90°\n  ⇒ P 轨迹是以 AB 中点 O 为圆心、r=1 的半圆！\n• 一箭穿心求 CP 最小值：\n  OC = √(1² + 2²) = √5 ⇒ CP_min = OC - r = √5 - 1 ✓");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "定弦定角锁隐圆(r=1) · 一箭穿心 CP_min = OC - r = √5 - 1", true, "隐圆最值 ✓");
    }

    // ZK-M04: 一线三等角相似 (△ACD ∽ △CBE) & 直角双垂直射影定理 (CD²=AD·BD)
    private static void RenderZk04(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M04 · 一线三等角相似（△ACD ∽ △CBE）与双垂直射影定理（CD²=AD·BD）");

        // Right triangle ABC with altitude CD to hypotenuse AB (AD=4, BD=9 => CD=6!)
        float ax = 52.0f; float bx = Math.Minf(w * 0.46f, ax + (panelH - 64.0f) * 13.0f / 6.0f); float by = topY + panelH - 36.0f;
        float dx = ax + (bx - ax) * (4.0f / 13.0f);
        float cy = by - (bx - ax) * 6.0f / 13.0f;
        dc.DrawLine(ax, by, bx, by, cyan, 2.6f);
        dc.DrawLine(ax, by, dx, cy, amber, s.CaseIndex == 0 ? 4.0f : 1.5f);
        dc.DrawLine(bx, by, dx, cy, teal, s.CaseIndex == 1 ? 4.0f : 1.5f);
        if (s.AuxLineReveal) { dc.DrawLine(dx, cy, dx, by, redOrAmber(s.CounterExampleOn), 2.8f); }
        if (s.CaseIndex == 0) { s.Trace(dc, ax, by, dx, cy, amber); }
        else { s.Trace(dc, bx, by, dx, cy, teal); }
        FormulaDraw.Text(dc, "A", ax - 14.0f, by + 4.0f, 18.0f, 16.0f, "Consolas", 11.2f, ink);
        FormulaDraw.Text(dc, "D(AD=4)", dx - 24.0f, by + 6.0f, 64.0f, 16.0f, "Consolas", 10.6f, amber);
        FormulaDraw.Text(dc, "B(BD=9)", bx - 22.0f, by + 6.0f, 64.0f, 16.0f, "Consolas", 10.6f, teal);
        FormulaDraw.Text(dc, "C(90°)", dx - 18.0f, cy - 20.0f, 56.0f, 16.0f, "Droid Sans Fallback", 11.0f, ink);
        FormulaDraw.Text(dc, "CD=6", dx + 8.0f, (cy + by) * 0.5f - 8.0f, 48.0f, 16.0f, "Consolas", 11.2f, teal);

        DrawBox(dc, s, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, teal,
            "相似母模型升级（九年级解锁）",
            "• 射影定理（双垂直）：Rt△ADC ∽ Rt△CDB\n  ⇒ CD² = AD · BD = 4 × 9 = 36 ⇒ CD = 6 ✓\n  另 AC² = AD·AB，BC² = BD·AB\n• 一线三等角：三个相等角 α 落在同一直线\n  ⇒ 由外角定理导角直接证 △ACD ∽ △CBE！");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "射影定理 CD²=AD·BD=36 ⇒ CD=6 · 一线三等角证相似", true, "相似母模型 ✓");
    }

    private static uint redOrAmber(bool warn)
    {
        return warn ? ParseUtil.ParseColor("#FFB63B32") : ParseUtil.ParseColor("#FF1EA872");
    }

    // ZK-M05: 锐角三角函数双直角母子型测高建模 (30°, 60°, 间距40m => h = 20√3 m)
    private static void RenderZk05(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, s.CaseIndex == 0 ? "ZK-M05 · 同侧测高（相距 40 m）" : "ZK-M05 · 异侧测高（相距 40 m）");

        float bx = w * (s.CaseIndex == 0 ? 0.44f : 0.32f); float by = topY + panelH - 34.0f;
        float run = s.CaseIndex == 0 ? 66.0f : 42.0f;
        float topTowerY = by - run * 1.732051f;
        float d1x = s.CaseIndex == 0 ? bx - run : bx + run;  // 60° point D
        float c1x = bx - 3.0f * run; // 30° point C (CD = 40 m)
        dc.DrawLine(c1x - 16.0f, by, Math.Maxf(bx,d1x) + 20.0f, by, ink, 1.8f);
        dc.DrawLine(bx, topTowerY, bx, by, teal, 3.2f);
        dc.DrawLine(c1x, by, bx, topTowerY, cyan, s.CaseIndex == 0 ? 3.6f : 1.4f);
        if (s.AuxLineReveal) { dc.DrawLine(d1x, by, bx, topTowerY, amber, s.CaseIndex == 1 ? 3.6f : 1.4f); }
        s.Trace(dc, s.CaseIndex == 0 ? c1x : d1x, by, bx, topTowerY, ink);
        FormulaDraw.Text(dc, "塔顶 A", bx - 12.0f, topTowerY - 20.0f, 58.0f, 16.0f, "Droid Sans Fallback", 10.6f, teal);
        FormulaDraw.Text(dc, "C(30°)", c1x - 18.0f, by + 6.0f, 52.0f, 16.0f, "Droid Sans Fallback", 10.6f, cyan);
        FormulaDraw.Text(dc, "D(60°)", d1x - 18.0f, by + 6.0f, 52.0f, 16.0f, "Droid Sans Fallback", 10.6f, amber);
        FormulaDraw.Text(dc, "CD = 40m", (c1x + d1x) * 0.5f - 28.0f, by - 20.0f, 72.0f, 16.0f, "Consolas", 10.6f, ink);
        FormulaDraw.Text(dc, "h=?", bx + 8.0f, (topTowerY + by) * 0.5f, 34.0f, 16.0f, "Consolas", 11.2f, teal);

        DrawBox(dc, s, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, teal,
            "双直角共高设 h 建方程通法",
            "• 设塔高 AB = h（保留精确根式，最后再近似！）\n• Rt△ABD：BD = h / tan60° = (√3/3)h\n• Rt△ABC：BC = h / tan30° = √3·h\n" + (s.CaseIndex == 0 ? "同侧 BC−BD=40，h=20√3 m" : "异侧 BC+BD=40，h=10√3 m"));
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, s.CaseIndex == 0 ? "同侧作差，塔高 20√3 m" : "异侧相加，塔高 10√3 m", true, "精确测高 ✓");
    }

    // ZK-M06: 二次函数铅锤高面积最值 (y=-x²+2x+3 与直线 y=-x+3 间 △PAB 最大面积 = 8)
    private static void RenderZk06(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M06 · 二次函数铅锤高面积最值（S = ½ · 水平宽 · 铅锤高_max）");

        float ox = w * 0.16f; float oy = topY + panelH * 0.75f; float ux = w * 0.068f; float uy = panelH * 0.14f;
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
        float t = s.CaseIndex == 1 ? 1.0f + s.Sweep() : 2.0f + 1.92f * Math.Sinf(s.AnimClock);
        float px = ox + t * ux;
        float py = oy - (4.0f + 3.0f * t - t * t) * uy * 0.72f;
        float qy = oy - (4.0f - t) * uy * 0.72f;
        if (s.AuxLineReveal) { dc.DrawLine(px, py, px, qy, teal, 3.0f); }
        dc.DrawLine(ax, ay, px, py, teal, 1.8f); dc.DrawLine(bx, by, px, py, teal, 1.8f);
        FormulaDraw.Text(dc, "t = " + MathCoreClient.Fmt2(t) + "   PQ = " + MathCoreClient.Fmt2(t * (4.0f - t))
            + "   面积 = " + MathCoreClient.Fmt2(2.0f * t * (4.0f - t)), 32.0f, oy + 13.0f, w * 0.48f, 18.0f, "Droid Sans Fallback", 11.0f, ink);
        dc.FillEllipse(px, py, 5.0f, 5.0f, teal); dc.FillEllipse(px, qy, 4.5f, 4.5f, amber);
        FormulaDraw.Text(dc, "P", px + 8.0f, py - 10.0f, 108.0f, 16.0f, "Droid Sans Fallback", 10.4f, teal);
        FormulaDraw.Text(dc, "Q", px + 8.0f, qy - 6.0f, 52.0f, 16.0f, "Consolas", 10.4f, amber);

        DrawBox(dc, s, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, teal,
            "铅锤高万能公式（S = ½·w·h）",
            "• 抛物线 y=-x²+3x+4 与直线 y=-x+4\n  交于 A(0,4)、B(4,0) ⇒ 水平宽 w = 4\n• 设 P(t,-t²+3t+4), Q(t,-t+4) (0<t<4)\n• 铅锤高 PQ = -t²+4t = -(t-2)² + 4\n• t = 2 时最大 h=4 ⇒ S_max = ½×4×4 = 8 ✓");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "S△PAB = ½·水平宽·(y_P - y_Q) · 配方 t=2 得 S_max = 8", true, "面积最值 = 8 ✓");
    }

    // ZK-M07: 二次函数几何存在性（直角「两线一圆」+ 平行四边形对角线中点平移 3 解）
    private static void RenderZk07(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M07 · 二次函数存在性终极通法（直角「两线一圆」& 平行四边形三对角线）");

        // A(-1,0), B(3,0), C(0,3). Both cases use equal scales on the two axes.
        float u = Math.Minf(panelH / 8.4f, w * 0.047f);
        float ox = w * 0.25f;
        float oy = topY + panelH * (s.CaseIndex == 0 ? 0.53f : 0.63f);
        float bx = ox + 3.0f * u;
        float cy = oy - 3.0f * u;
        dc.DrawLine(ox - 4.7f*u, oy, ox + 4.7f*u, oy, ink, 1.0f);
        dc.DrawLine(ox, topY + 6.0f, ox, topY + panelH - 4.0f, ink, 1.0f);
        if (s.CaseIndex == 1) { dc.DrawLine(bx, oy, ox, cy, cyan, 2.0f); }
        if (s.CaseIndex == 0)
        {
            float ax = ox - u;
            int pair = (int)(s.Sweep() * 2.99f);
            float dx = ox + (pair == 0 ? 2.0f : (pair == 1 ? -4.0f : 4.0f)) * u;
            float dy = pair == 0 ? oy + 3.0f*u : cy;
            float x1 = pair == 2 ? bx : ax;
            float y1 = oy;
            float x2 = pair == 0 ? bx : ox;
            float y2 = pair == 0 ? oy : cy;
            float x3 = pair == 0 ? ox : (pair == 1 ? bx : ax);
            float y3 = pair == 0 ? cy : oy;
            dc.DrawLine(x1,y1,x3,y3,cyan,2.0f);
            dc.DrawLine(x2,y2,x3,y3,cyan,2.0f);
            dc.DrawLine(x1,y1,dx,dy,amber,2.0f);
            dc.DrawLine(x2,y2,dx,dy,amber,2.0f);
            if (s.AuxLineReveal)
            {
                dc.DrawLine(x1,y1,x2,y2,teal,1.8f);
                dc.DrawLine(x3,y3,dx,dy,teal,1.8f);
                dc.FillEllipse((x1+x2)*0.5f,(y1+y2)*0.5f,4.5f,4.5f,teal);
            }
            s.Mark(dc, ax, oy, "A", ink);
            s.Mark(dc, dx, dy, pair == 0 ? "D1" : (pair == 1 ? "D2" : "D3"), amber);
            DrawBox(dc,s,w*0.52f,topY+8.0f,w*0.45f,panelH-16.0f,teal,
                pair == 0 ? "AB 是对角线" : (pair == 1 ? "AC 是对角线" : "BC 是对角线"),
                "A(−1,0)，B(3,0)，C(0,3)\n两条对角线的中点重合。\nD1=A+B−C=(2,−3)\nD2=A+C−B=(−4,3)\nD3=B+C−A=(4,3)");
        }
        else
        {
            float px = ox + u;
            float root = Math.Sqrtf(17.0f);
            float t = s.Sweep() * 3.99f;
            float m = t < 1.0f ? -2.0f : (t < 2.0f ? 4.0f : (3.0f + (t < 3.0f ? -root : root))*0.5f);
            float py = oy - m*u;
            dc.DrawLine(px,topY+4.0f,px,topY+panelH-4.0f,amber,1.6f);
            if (s.AuxLineReveal)
            {
                dc.DrawLine(ox+0.5f*u,oy+2.5f*u,bx+u,oy-u,teal,1.5f);
                dc.DrawLine(ox-u,cy+u,ox+1.5f*u,cy-1.5f*u,teal,1.5f);
                dc.StrokeEllipse(ox+1.5f*u,oy-1.5f*u,2.12132f*u,2.12132f*u,teal,1.6f);
            }
            dc.DrawLine(px,py,bx,oy,amber,2.2f);
            dc.DrawLine(px,py,ox,cy,amber,2.2f);
            s.Mark(dc,px,py,"P",ink);
            DrawBox(dc,s,w*0.52f,topY+8.0f,w*0.45f,panelH-16.0f,teal,
                "P(1, m)  m ≈ " + MathCoreClient.Fmt2(m),
                "对称轴 x=1，BC²=18。\n分别过 B、C 作 BC 的垂线，再作直径圆。\n∠B=90° 时 m=−2；∠C=90° 时 m=4。\n∠P=90° 时 PB²+PC²=18，\n即 m²−3m−2=0，m=(3±√17)/2。");
        }
        s.Mark(dc,bx,oy,"B",cyan);
        s.Mark(dc,ox,cy,"C",cyan);
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "直角「两线一圆」 · 平行四边形三对角线中点公式（3 解）", !s.CounterExampleOn, "存在性全齐 ✓");
    }

    // ZK-M08: 江苏中考最值终极三杰：胡不归 (PA + ½PB) & 瓜豆/阿氏圆
    private static void RenderZk08(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        s.DrawBackdrop(dc, w, h, "ZK-M08 · 中考最值终极三杰：胡不归（PA+½PB 垂线拉直）、瓜豆原理与阿氏圆");

        if (s.CaseIndex == 1)
        {
            float radius = Math.Minf(panelH * 0.33f, w * 0.10f);
            float ox = w * 0.20f; float oy = topY + panelH * 0.55f;
            float angle = 0.22f + 2.7f * s.Sweep();
            float pointX = ox + radius * Math.Cosf(angle);
            float pointY = oy - radius * Math.Sinf(angle);
            float fixedX = ox + 2.0f * radius;
            float qx = ox + 0.5f * radius;
            float dist = Math.Sqrtf((pointX - qx)*(pointX - qx) + (pointY - oy)*(pointY - oy));
            dc.StrokeEllipse(ox, oy, radius, radius, cyan, 2.0f);
            dc.DrawLine(ox, oy, fixedX, oy, ink, 1.6f);
            dc.DrawLine(ox, oy, pointX, pointY, cyan, 2.2f);
            dc.DrawLine(fixedX, oy, pointX, pointY, amber, 2.2f);
            dc.FillEllipse(pointX, pointY, 4.0f, 4.0f, ink);
            FormulaDraw.Text(dc, "O", ox - 8.0f, oy + 6.0f, 20.0f, 16.0f, "Consolas", 12.0f, ink);
            FormulaDraw.Text(dc, "B", fixedX + 4.0f, oy, 20.0f, 16.0f, "Consolas", 12.0f, amber);
            FormulaDraw.Text(dc, "P", pointX - 4.0f, pointY - 20.0f, 20.0f, 16.0f, "Consolas", 12.0f, ink);
            if (s.AuxLineReveal)
            {
                dc.DrawLine(qx, oy, pointX, pointY, teal, 2.4f);
                dc.FillEllipse(qx, oy, 4.0f, 4.0f, teal);
                FormulaDraw.Text(dc, "Q", qx, oy + 6.0f, 20.0f, 16.0f, "Consolas", 12.0f, teal);
                FormulaDraw.Text(dc, "PQ = " + MathCoreClient.Fmt2(2.0f * dist / radius) + "   PB = " + MathCoreClient.Fmt2(4.0f * dist / radius), 26.0f, topY, 200.0f, 16.0f, "Consolas", 11.0f, teal);
            }
            DrawBox(dc, s, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, teal,
                "阿氏圆 · 构造定点 Q", "OP = 2，OB = 4，Q 在线段 OB 上。\n取 OQ = 1，比较两组边的比。\nOQ/OP = OP/OB = ½，∠POQ = ∠BOP。\n由 SAS，△OPQ ∽ △OBP。\n所以 PQ = ½PB，PA + PQ ≥ AQ。");
            StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "OQ · OB = OP²，故 PQ = ½PB", true, "圆上动点");
            return;
        }

        // HuBuGui: Line l horizontal, B on l, ray BM at 30° below l -> sin30° = 1/2 -> PH = 1/2 PB!
        float bx = 74.0f; float by = topY + panelH * 0.52f;
        dc.DrawLine(34.0f, by, w * 0.48f, by, cyan, 2.2f); // Track l for P
        if (s.AuxLineReveal) { dc.DrawLine(bx, by, bx + 132.0f, by + 76.21f, amber, 2.2f); }
        float ax = bx + 103.923f; float ay = by - 60.0f;
        // Optimal perpendicular from A to ray BM
        float pb = 103.923f * s.Sweep();
        float px = bx + pb;
        float hx = bx + pb * 0.75f; float hy = by + pb * 0.433013f;
        float length = Math.Sqrtf((ax - px) * (ax - px) + (ay - by) * (ay - by)) / 30.0f + pb / 60.0f;
        FormulaDraw.Text(dc, "PA + ½PB = " + MathCoreClient.Fmt2(length), 28.0f, topY + 4.0f, 145.0f, 18.0f, "Droid Sans Fallback", 11.0f, ink);
        dc.DrawLine(ax, ay, px, by, teal, 2.4f);
        if (s.AuxLineReveal) { dc.DrawLine(px, by, hx, hy, teal, 2.4f); }
        dc.DrawLine(bx, by, px, by, red, 2.0f);
        dc.FillEllipse(ax, ay, 5.0f, 5.0f, teal); dc.FillEllipse(bx, by, 5.0f, 5.0f, amber); dc.FillEllipse(px, by, 4.5f, 4.5f, ink);
        FormulaDraw.Text(dc, "A", ax + 6.0f, ay - 10.0f, 20.0f, 16.0f, "Consolas", 11.2f, teal);
        FormulaDraw.Text(dc, "B(∠=30°)", bx - 22.0f, by + 8.0f, 64.0f, 16.0f, "Droid Sans Fallback", 10.4f, amber);
        FormulaDraw.Text(dc, "P(动点)", px + 4.0f, by - 18.0f, 58.0f, 16.0f, "Droid Sans Fallback", 10.4f, ink);
        if (s.AuxLineReveal) { FormulaDraw.Text(dc, "PH=½PB", hx - 48.0f, hy + 4.0f, 58.0f, 16.0f, "Droid Sans Fallback", 10.4f, teal); }

        DrawBox(dc, s, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, teal,
            "带系数加权最值与轨迹三绝",
            "1. 胡不归（P在直线上, k<1）：作锐角 sinθ=k，\n   把 k·PB 化为垂线段 PH，垂线段最短！\n   （如 AB=4, ∠ABM=60° ⇒ PA+½PB ≥ 2√3）\n2. 阿氏圆（P在定圆上）：找点 Q 使 OQ/OP=OP/OB=k\n   构母子相似转化 k·PB = PQ！\n3. 瓜豆原理：主从定角定比 ⇒ 轨迹同形！");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 12, s.CurrentStage, "胡不归 sinθ=k · 阿氏圆母子相似 · 瓜豆主从同轨", true, "中考终极最值 ✓");
    }
}
