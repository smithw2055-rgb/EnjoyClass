module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 1 (三角形, Stage 1) 4-layer MTSDF vector diagram renderer.
// SubMode: 0=1.1(Seg/Altitude), 1=1.2(Congruence Vertex), 2=1.3★(SSA Compass & HL), 3=1.4(Bisectors & Mirror), 4=1.5★(Isosceles Filter)
public class MathCh1TriangleRenderer
{
    public static void Render(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint royal = ParseUtil.ParseColor("#FF438BFF");
        uint ice = ParseUtil.ParseColor("#FF9CC5FF");
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF8DA8C4");

        float pose = Math.Clampf(s.PoseParam, 0.0f, 1.0f);
        float topY = s.CounterExampleOn ? 78.0f : 52.0f;
        float panelH = h - topY - 56.0f;

        if (s.SubMode == 2)
        {
            // 1.3 ★ Hard Gate: SSA Compass Ambiguous Two-Triangle Counter-Example
            s.DrawBackdrop(dc, w, h, "1.3 ★ 全等三角形的判定 · SSA 圆规摆臂双解反例与 HL 直角锁");
            float bx = 76.0f;
            float by = topY + panelH - 34.0f;
            float ax = bx + 115.0f;
            float ay = by - 118.0f;
            float r = 132.0f;
            float dx = r * Math.Cosf(0.42f); // ~120
            float c1x = ax + 70.0f;          // obtuse triangle apex C1
            float c2x = ax + 195.0f;         // acute triangle apex C2

            // Base ray BC
            dc.DrawLine(bx, by, bx + 360.0f, by, ice, 2.2f);
            // Fixed side AB (Layer 0/1)
            dc.DrawLine(bx, by, ax, ay, s.ClueHighlight ? cyan : royal, 2.8f);
            dc.FillEllipse(bx, by, 4.5f, 4.5f, ink);
            dc.FillEllipse(ax, ay, 4.5f, 4.5f, amber);
            dc.DrawText("B (固定∠B)", bx - 16.0f, by + 6.0f, 92.0f, 16.0f, "Droid Sans Fallback", 11.0f, ice);
            dc.DrawText("A (圆心)", ax - 24.0f, ay - 22.0f, 80.0f, 16.0f, "Droid Sans Fallback", 11.0f, amber);

            // Compass arc circle centered at A (Layer 2 Counter-Example)
            bool showSsa = s.CounterExampleOn || pose >= 0.45f;
            dc.StrokeEllipse(ax, ay, r, r, showSsa ? red : muted, showSsa ? 1.8f : 1.0f);

            // Animated swing arm sweeping between C1 and C2
            float swingX = c1x + (c2x - c1x) * pose;
            dc.DrawLine(ax, ay, c2x, by, teal, 2.4f);
            dc.FillEllipse(c2x, by, 5.0f, 5.0f, teal);
            dc.DrawText("C2 (锐角解)", c2x - 24.0f, by + 6.0f, 92.0f, 16.0f, "Droid Sans Fallback", 11.0f, teal);

            if (showSsa)
            {
                dc.DrawLine(ax, ay, c1x, by, red, 2.6f);
                dc.FillEllipse(c1x, by, 5.5f, 5.5f, red);
                dc.DrawText("C1 (钝角反例)", c1x - 36.0f, by + 6.0f, 102.0f, 16.0f, "Droid Sans Fallback", 11.0f, red);
            }
            else
            {
                dc.DrawLine(ax, ay, swingX, by, amber, 2.0f);
            }

            // Right diagnostic card
            float rx = w * 0.57f;
            float rw = w * 0.39f;
            dc.FillRoundedRect(rx, topY + 6.0f, rw, panelH - 12.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(rx, topY + 6.0f, rw, panelH - 12.0f, 10.0f, 10.0f, showSsa ? red : royal, 1.3f);
            dc.DrawText("全等五判定工具箱（Stage 1）", rx + 12.0f, topY + 16.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.5f, cyan);
            dc.DrawText("合法公理：SSS · SAS(夹角) · ASA · AAS · HL(须先证Rt△)", rx + 12.0f, topY + 44.0f, rw - 24.0f, 34.0f, "Droid Sans Fallback", 11.2f, teal);
            dc.DrawText("伪证拦截：SSA(边边角) 与 AAA(角角角)", rx + 12.0f, topY + 84.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 11.2f, red);
            dc.DrawText(showSsa
                ? "圆规证伪完成！以 A 为圆心画弧与射线 BC 交于 C1、C2 两点，△ABC1 与 △ABC2 满足 SSA 却不全等！"
                : "推动底部姿态滑块或切换反例，亲手旋转圆规摆臂检验 SSA 是否唯一！",
                rx + 12.0f, topY + 112.0f, rw - 24.0f, 70.0f, "Droid Sans Fallback", 11.4f, showSsa ? amber : ink);

            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "SAS 必为夹角 · HL 必先证 90°", !showSsa && s.CurrentStage >= 4, showSsa ? "SSA 证伪中" : "硬门禁演练");
            return;
        }

        if (s.SubMode == 4)
        {
            // 1.5 ★ Hard Gate: Isosceles Two-Case Filter (3,3,7 Collapse vs 7,7,3 Valid)
            s.DrawBackdrop(dc, w, h, "1.5 ★ 等腰三角形 · 分类讨论与三边不等式安检门（3, 7 求周长）");
            bool showCaseB = (s.CaseIndex == 1) || pose >= 0.5f;

            // Left panel: Case A (3,3,7 broken collapse)
            float lx = 24.0f;
            float cw = (w - 64.0f) * 0.48f;
            dc.FillRoundedRect(lx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF112036"));
            dc.StrokeRoundedRect(lx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, !showCaseB ? red : muted, !showCaseB ? 1.8f : 1.0f);
            dc.DrawText("情况①：3 为腰、7 为底（3, 3, 7）", lx + 12.0f, topY + 14.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, red);
            float baseY = topY + panelH - 42.0f;
            float bL = lx + 34.0f;
            float bR = lx + cw - 34.0f;
            float span = bR - bL;
            dc.DrawLine(bL, baseY, bR, baseY, ice, 3.0f);
            dc.DrawText("底边 = 7", (bL + bR) * 0.5f - 28.0f, baseY + 8.0f, 70.0f, 16.0f, "Droid Sans Fallback", 11.0f, ice);
            // Two short legs (3/7 of span each -> gap in middle!)
            float legLen = span * 0.42f;
            dc.DrawLine(bL, baseY, bL + legLen * 0.92f, baseY - 22.0f, red, 3.0f);
            dc.DrawLine(bR, baseY, bR - legLen * 0.92f, baseY - 22.0f, red, 3.0f);
            dc.DrawText("腰=3", bL + 20.0f, baseY - 44.0f, 52.0f, 16.0f, "Droid Sans Fallback", 11.0f, red);
            dc.DrawText("腰=3", bR - 64.0f, baseY - 44.0f, 52.0f, 16.0f, "Droid Sans Fallback", 11.0f, red);
            dc.DrawText("✘ 3 + 3 = 6 < 7 无法闭合，周长 13 舍去！", lx + 14.0f, topY + 46.0f, cw - 28.0f, 22.0f, "Droid Sans Fallback", 11.5f, red);

            // Right panel: Case B (7,7,3 valid)
            float rx = lx + cw + 16.0f;
            dc.FillRoundedRect(rx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F2438"));
            dc.StrokeRoundedRect(rx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, showCaseB ? teal : muted, showCaseB ? 1.8f : 1.0f);
            dc.DrawText("情况②：7 为腰、3 为底（7, 7, 3）", rx + 12.0f, topY + 14.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, teal);
            float mX = rx + cw * 0.5f;
            float tipY = topY + 72.0f;
            dc.DrawLine(mX - 44.0f, baseY, mX + 44.0f, baseY, ice, 3.0f);
            dc.DrawLine(mX - 44.0f, baseY, mX, tipY, teal, 2.8f);
            dc.DrawLine(mX + 44.0f, baseY, mX, tipY, teal, 2.8f);
            if (s.AuxLineReveal)
            {
                dc.DrawLine(mX, tipY, mX, baseY, amber, 1.8f);
                dc.DrawText("顶角底边三线合一 ✓", mX + 8.0f, tipY + 34.0f, 130.0f, 16.0f, "Droid Sans Fallback", 10.5f, amber);
            }
            dc.DrawText("✓ 7 + 3 > 7 严格闭合，唯一合法周长 = 17！", rx + 14.0f, topY + 46.0f, cw - 28.0f, 22.0f, "Droid Sans Fallback", 11.5f, teal);

            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "未定腰底先分类 → 必过三边关系与底角<90°安检", showCaseB, showCaseB ? "合法周长=17 ✓" : "3,3,7 废解淘汰");
            return;
        }

        if (s.SubMode == 3)
        {
            // 1.4 Bisectors & Shortest Path (General's Horse / Plane Mirror)
            s.DrawBackdrop(dc, w, h, "1.4 垂直平分线、角平分线（垂线vs斜线）与将军饮马最短路径");
            float riverY = topY + panelH * 0.62f;
            dc.DrawLine(34.0f, riverY, w * 0.56f, riverY, cyan, 2.2f);
            dc.DrawText("河岸 / 平面镜 l", 40.0f, riverY + 6.0f, 130.0f, 16.0f, "Droid Sans Fallback", 10.8f, cyan);

            float ax = 98.0f;
            float ay = riverY - 68.0f;
            float bx = w * 0.46f;
            float by = riverY - 88.0f;
            float aPrimeY = riverY + 68.0f;
            float px = ax + (bx - ax) * (68.0f / (68.0f + 88.0f));

            dc.FillEllipse(ax, ay, 5.0f, 5.0f, amber);
            dc.FillEllipse(bx, by, 5.0f, 5.0f, teal);
            dc.DrawText("定点 A", ax - 18.0f, ay - 22.0f, 64.0f, 16.0f, "Droid Sans Fallback", 11.0f, amber);
            dc.DrawText("定点 B", bx - 16.0f, by - 22.0f, 64.0f, 16.0f, "Droid Sans Fallback", 11.0f, teal);

            if (s.CounterExampleOn)
            {
                dc.DrawLine(ax, ay, bx, by, red, 2.4f);
                dc.DrawText("✘ 同侧直连未经过河岸 l！", (ax + bx) * 0.5f - 65.0f, ay - 24.0f, 160.0f, 18.0f, "Droid Sans Fallback", 11.2f, red);
            }
            else
            {
                dc.DrawLine(ax, ay, ax, aPrimeY, muted, 1.4f);
                dc.FillEllipse(ax, aPrimeY, 5.0f, 5.0f, cyan);
                dc.DrawText("对称像点 A'", ax + 8.0f, aPrimeY - 8.0f, 88.0f, 16.0f, "Droid Sans Fallback", 11.0f, cyan);
                dc.DrawLine(ax, aPrimeY, bx, by, teal, 2.4f);
                dc.DrawLine(ax, ay, px, riverY, amber, 2.4f);
                dc.FillEllipse(px, riverY, 5.0f, 5.0f, ink);
                dc.DrawText("最优饮水点 P", px - 24.0f, riverY + 6.0f, 96.0f, 16.0f, "Droid Sans Fallback", 10.8f, ink);
            }

            float rx = w * 0.60f;
            float rw = w * 0.36f;
            dc.FillRoundedRect(rx, topY + 8.0f, rw, panelH - 16.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(rx, topY + 8.0f, rw, panelH - 16.0f, 10.0f, 10.0f, royal, 1.2f);
            dc.DrawText("核心转化与物理跨科联动", rx + 12.0f, topY + 18.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.DrawText("• 中垂线：DA = DB（周长等量搬运）\n• 角平分线：垂线段 PD = PE（斜线段更长！）\n• 将军饮马：PA + PB = PA' + PB ≥ A'B\n• 物理光学：恰好满足入射角 = 反射角！", rx + 12.0f, topY + 48.0f, rw - 24.0f, 126.0f, "Droid Sans Fallback", 11.2f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "对定点作轴对称拉直路径 · 角平分线必验垂线", !s.CounterExampleOn, "几何+光学联动");
            return;
        }

        // SubMode 0 (1.1 Seg/Altitude) & SubMode 1 (1.2 Congruence Vertex Correspondence)
        bool isCong = (s.SubMode == 1);
        s.DrawBackdrop(dc, w, h, isCong
            ? "1.2 全等三角形 · 刚体旋转叠合与 ≌ 对应顶点严格对齐"
            : "1.1 三角形中的线段和角 · 锐角形内高 vs 钝角形外延长线高");
        float cy = topY + panelH - 36.0f;
        if (!isCong)
        {
            bool obtuse = (s.CaseIndex == 1) || s.CounterExampleOn || pose >= 0.5f;
            float bx = 110.0f;
            float cx = 290.0f;
            float ax = obtuse ? 62.0f : 196.0f;
            float ay = topY + 36.0f;
            dc.DrawLine(bx, cy, cx, cy, ice, 2.6f);
            dc.DrawLine(bx, cy, ax, ay, royal, 2.6f);
            dc.DrawLine(cx, cy, ax, ay, royal, 2.6f);
            if (obtuse)
            {
                dc.DrawLine(ax, cy, bx, cy, amber, 1.8f); // extended base
            }
            dc.DrawLine(ax, ay, ax, cy, obtuse ? red : teal, 2.4f);
            dc.FillEllipse(ax, cy, 4.5f, 4.5f, obtuse ? red : teal);
            dc.DrawText("A", ax - 6.0f, ay - 20.0f, 24.0f, 16.0f, "Consolas", 12.0f, ink);
            dc.DrawText("B", bx - 6.0f, cy + 6.0f, 24.0f, 16.0f, "Consolas", 12.0f, ice);
            dc.DrawText("C", cx - 4.0f, cy + 6.0f, 24.0f, 16.0f, "Consolas", 12.0f, ice);
            dc.DrawText(obtuse ? "垂足 D (形外延长线)" : "垂足 D (形内)", ax - 30.0f, cy + 6.0f, 136.0f, 16.0f, "Droid Sans Fallback", 10.8f, obtuse ? red : teal);

            float rx = w * 0.54f;
            float rw = w * 0.42f;
            dc.FillRoundedRect(rx, topY + 8.0f, rw, panelH - 16.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(rx, topY + 8.0f, rw, panelH - 16.0f, 10.0f, 10.0f, obtuse ? amber : teal, 1.2f);
            dc.DrawText(obtuse ? "姿态②：钝角三角形形外高" : "姿态①：锐角三角形形内高", rx + 12.0f, topY + 18.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, obtuse ? amber : teal);
            dc.DrawText("三边关系：7 - 3 < x < 7 + 3 ⇒ 奇数 x ∈ {5, 7, 9}\n高线夹角：形内相加 40°+20°=60°\n          形外相减 40°-20°=20°", rx + 12.0f, topY + 52.0f, rw - 24.0f, 96.0f, "Droid Sans Fallback", 11.4f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "|a-b|<c<a+b · 钝角高在形外", true, obtuse ? "形外高 20°" : "形内高 60°");
        }
        else
        {
            // 1.2 Rigid rotation congruence alignment
            float ox = 170.0f;
            float oy = topY + panelH * 0.52f;
            dc.DrawLine(ox, oy, ox + 110.0f, oy - 48.0f, cyan, 2.5f);
            dc.DrawLine(ox, oy, ox + 96.0f, oy + 42.0f, cyan, 2.5f);
            dc.DrawLine(ox + 110.0f, oy - 48.0f, ox + 96.0f, oy + 42.0f, cyan, 2.5f);
            float ang = 0.55f + pose * 0.65f;
            float dx1 = 110.0f * Math.Cosf(ang) + 48.0f * Math.Sinf(ang);
            float dy1 = -110.0f * Math.Sinf(ang) + 48.0f * Math.Cosf(ang);
            float dx2 = 96.0f * Math.Cosf(ang) - 42.0f * Math.Sinf(ang);
            float dy2 = -96.0f * Math.Sinf(ang) - 42.0f * Math.Cosf(ang);
            uint c2 = s.CounterExampleOn ? red : teal;
            dc.DrawLine(ox, oy, ox + dx1, oy - dy1, c2, 2.5f);
            dc.DrawLine(ox, oy, ox + dx2, oy - dy2, c2, 2.5f);
            dc.DrawLine(ox + dx1, oy - dy1, ox + dx2, oy - dy2, c2, 2.5f);
            dc.DrawText("A(旋转中心)", ox - 74.0f, oy - 10.0f, 76.0f, 16.0f, "Droid Sans Fallback", 10.5f, amber);
            dc.DrawText("B", ox + 114.0f, oy - 54.0f, 20.0f, 16.0f, "Consolas", 11.5f, cyan);
            dc.DrawText("C", ox + 100.0f, oy + 38.0f, 20.0f, 16.0f, "Consolas", 11.5f, cyan);
            dc.DrawText("D", ox + dx1 + 6.0f, oy - dy1 - 12.0f, 20.0f, 16.0f, "Consolas", 11.5f, c2);
            dc.DrawText("E", ox + dx2 + 6.0f, oy - dy2 - 6.0f, 20.0f, 16.0f, "Consolas", 11.5f, c2);

            float rx = w * 0.54f;
            float rw = w * 0.42f;
            dc.FillRoundedRect(rx, topY + 8.0f, rw, panelH - 16.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(rx, topY + 8.0f, rw, panelH - 16.0f, 10.0f, 10.0f, s.CounterExampleOn ? red : teal, 1.3f);
            dc.DrawText(s.CounterExampleOn ? "✘ 顶点错位：△ABC ≌ △AED 边长冲突！" : "✓ 严格一一对应：△ABC ≌ △ADE", rx + 12.0f, topY + 22.0f, rw - 24.0f, 24.0f, "Droid Sans Fallback", 12.2f, s.CounterExampleOn ? red : teal);
            dc.DrawText("顶点映射校验：\n• A ↔ A（公共旋转中心）\n• B ↔ D（对应短边 AB = AD）\n• C ↔ E（对应长边 AC = AE）", rx + 12.0f, topY + 56.0f, rw - 24.0f, 100.0f, "Droid Sans Fallback", 11.4f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "符号 ≌ 锁死对应顶点顺序", !s.CounterExampleOn, s.CounterExampleOn ? "字母错位红警" : "对应对齐 ✓");
        }
    }
}
