module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// G8B Chapter 8 (中心对称图形——平行四边形, Stage 8) per-section MTSDF vector renderer.
// SubMode: 0=8.1 Rotation Angle, 1=8.2 Central Symmetry Matrix, 2=8.3 Parallelogram vs Trapezoid, 3=8.4★ Kite/Trapezoid Hard Gate, 4=8.5 Midline
public class MathCh8ParallelogramRenderer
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
            // 8.1 Rotation Angle = ∠BAD = 35° + 25° = 60° (NOT gap angle 25°!)
            s.DrawBackdrop(dc, w, h, "8.1 图形的旋转 · 旋转角 = 对应边夹角 ∠BAD=60°（绝非缝隙角 25°！）");
            float ox = 110.0f; float oy = topY + panelH - 30.0f;
            dc.DrawLine(ox, oy, ox + 170.0f, oy, cyan, 2.6f);          // AB
            dc.DrawLine(ox, oy, ox + 138.0f, oy - 96.0f, cyan, 2.6f);  // AC (35 deg)
            dc.DrawLine(ox + 170.0f, oy, ox + 138.0f, oy - 96.0f, cyan, 2.0f);
            // Rotated △ADE by 60°: AD at 60 deg (gap ∠CAD = 25 deg), AE at 95 deg
            float dx = ox + 85.0f; float dy = oy - 146.0f;
            float ex = ox - 14.0f; float ey = oy - 166.0f;
            dc.DrawLine(ox, oy, dx, dy, teal, 2.6f);
            dc.DrawLine(ox, oy, ex, ey, teal, 2.6f);
            dc.DrawLine(dx, dy, ex, ey, teal, 2.0f);
            dc.FillEllipse(ox, oy, 5.0f, 5.0f, amber);
            dc.DrawText("A(中心)", ox - 44.0f, oy + 6.0f, 60.0f, 16.0f, "Droid Sans Fallback", 10.4f, amber);
            dc.DrawText("B", ox + 174.0f, oy - 8.0f, 18.0f, 16.0f, "Consolas", 11.2f, cyan);
            dc.DrawText("C(35°)", ox + 142.0f, oy - 104.0f, 54.0f, 16.0f, "Consolas", 10.6f, cyan);
            dc.DrawText("D(旋转60°)", dx + 8.0f, dy - 12.0f, 82.0f, 16.0f, "Droid Sans Fallback", 10.6f, teal);
            dc.DrawText("缝隙25°", ox + 78.0f, oy - 90.0f, 58.0f, 16.0f, "Droid Sans Fallback", 10.2f, s.CounterExampleOn ? red : amber);

            float rx = w * 0.54f; float rw = w * 0.42f;
            dc.FillRoundedRect(rx, topY + 10.0f, rw, panelH - 20.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(rx, topY + 10.0f, rw, panelH - 20.0f, 10.0f, 10.0f, s.CounterExampleOn ? red : teal, 1.3f);
            dc.DrawText("旋转角真身识别", rx + 12.0f, topY + 20.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.DrawText("• AB 旋转后对应落到 AD\n• 旋转角 = ∠BAD = ∠BAC + ∠CAD\n         = 35° + 25° = 60° ✓\n• ✘ 切莫把两图缝隙 ∠CAD=25° 当旋转角！", rx + 12.0f, topY + 52.0f, rw - 24.0f, 118.0f, "Droid Sans Fallback", 11.4f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 8, s.CurrentStage, "旋转角 = 对应点连中心夹角 ∠BAD = 60°", !s.CounterExampleOn, "旋转角 60° ✓");
            return;
        }

        if (s.SubMode == 1)
        {
            // 8.2 Central Symmetry (180° rotation) vs Axis Symmetry Matrix
            s.DrawBackdrop(dc, w, h, "8.2 中心对称图形 · 180° 旋转重合与常见几何图形对称性辨析谱");
            float cw = (w - 84.0f) / 3.0f; float by = topY + 14.0f; float bh = panelH - 28.0f;
            dc.FillRoundedRect(26.0f, by, cw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102438"));
            dc.StrokeRoundedRect(26.0f, by, cw, bh, 10.0f, 10.0f, amber, 1.4f);
            dc.DrawText("仅轴对称（非中心对称）", 38.0f, by + 12.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, amber);
            dc.DrawText("• 等边三角形（转180°倒立）\n• 等腰梯形\n• 角、一般等腰三角形", 38.0f, by + 44.0f, cw - 24.0f, bh - 52.0f, "Droid Sans Fallback", 11.2f, ink);

            float x2 = 26.0f + cw + 16.0f;
            dc.FillRoundedRect(x2, by, cw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF10243C"));
            dc.StrokeRoundedRect(x2, by, cw, bh, 10.0f, 10.0f, cyan, 1.4f);
            dc.DrawText("仅中心对称（非轴对称）", x2 + 12.0f, by + 12.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, cyan);
            dc.DrawText("• 一般平行四边形\n  （绕对角线交点转 180° 重合）\n• 对称中心平分对称点连线", x2 + 12.0f, by + 44.0f, cw - 24.0f, bh - 52.0f, "Droid Sans Fallback", 11.2f, ink);

            float x3 = x2 + cw + 16.0f;
            dc.FillRoundedRect(x3, by, cw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F2638"));
            dc.StrokeRoundedRect(x3, by, cw, bh, 10.0f, 10.0f, teal, 1.6f);
            dc.DrawText("双料对称（轴 + 中心）", x3 + 12.0f, by + 12.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, teal);
            dc.DrawText("• 矩形、菱形、正方形\n• 线段、圆\n• 正偶数边形（正六边形等）", x3 + 12.0f, by + 44.0f, cw - 24.0f, bh - 52.0f, "Droid Sans Fallback", 11.2f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 8, s.CurrentStage, "中心对称 = 旋转 180° 重合 · 菱形/矩形/正方形双料皆是", true, "对称族谱 ✓");
            return;
        }

        if (s.SubMode == 2)
        {
            // 8.3 Parallelogram Criteria vs Isosceles Trapezoid Swing Counter-Example
            s.DrawBackdrop(dc, w, h, "8.3 平行四边形判定 · 等腰梯形摆臂反例（证伪“一组平行另一组相等”）");
            bool trap = s.CounterExampleOn || s.CaseIndex == 1 || pose >= 0.45f;
            float bx = 74.0f; float by = topY + panelH - 34.0f; float topL = topY + 34.0f;
            dc.DrawLine(bx, by, bx + 200.0f, by, cyan, 2.8f); // Bottom base CD
            float shiftTop = trap ? 34.0f : 44.0f;
            float topR = trap ? (bx + 200.0f - 34.0f) : (bx + 200.0f + 44.0f);
            dc.DrawLine(bx + shiftTop, topL, topR, topL, cyan, 2.8f); // Top AB ∥ CD
            dc.DrawLine(bx, by, bx + shiftTop, topL, amber, 2.6f);    // Left leg AD
            dc.DrawLine(bx + 200.0f, by, topR, topL, trap ? red : teal, 2.8f); // Right leg BC
            dc.DrawText(trap ? "✘ 斜腰内摆成等腰梯形（AB∥CD 且 AD=BC）" : "✓ 同一组对边平行且相等（AB∥CD 且 AB=CD）", bx - 20.0f, topL - 22.0f, 310.0f, 18.0f, "Droid Sans Fallback", 11.4f, trap ? red : teal);

            float rx = w * 0.54f; float rw = w * 0.42f;
            dc.FillRoundedRect(rx, topY + 10.0f, rw, panelH - 20.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(rx, topY + 10.0f, rw, panelH - 20.0f, 10.0f, 10.0f, trap ? red : royal, 1.3f);
            dc.DrawText("平行四边形五大合法判定", rx + 12.0f, topY + 18.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, cyan);
            dc.DrawText("1. 两组对边分别平行\n2. 两组对边分别相等\n3. 同一组对边平行且相等 ✓\n4. 两组对角分别相等\n5. 对角线互相平分", rx + 12.0f, topY + 46.0f, rw - 24.0f, 124.0f, "Droid Sans Fallback", 11.2f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 8, s.CurrentStage, "一组对边平行且相等须为同一组 · 严防等腰梯形反例", !trap, trap ? "梯形反例证伪" : "平行四边形 ✓");
            return;
        }

        if (s.SubMode == 3)
        {
            // 8.4 ★ Hard Gate: Kite (perp diags, NOT rhombus) & Isosceles Trapezoid (equal diags, NOT rectangle)
            s.DrawBackdrop(dc, w, h, "8.4 ★ 矩形、菱形、正方形 · 筝形与等腰梯形双反例（必先证平行四边形！）");
            bool showCounter = s.CounterExampleOn || pose >= 0.45f;
            float cw = (w - 64.0f) * 0.48f; float lx = 24.0f; float cy = topY + panelH * 0.54f;
            dc.FillRoundedRect(lx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF112036"));
            dc.StrokeRoundedRect(lx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, showCounter ? red : royal, 1.6f);
            dc.DrawText("反例①：普通筝形（对角线垂直 ≠ 菱形）", lx + 12.0f, topY + 14.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, red);
            float kx = lx + cw * 0.5f; float ky = cy - 16.0f;
            dc.DrawLine(kx, ky - 40.0f, kx + 58.0f, ky, red, 2.4f); dc.DrawLine(kx + 58.0f, ky, kx, ky + 78.0f, red, 2.4f);
            dc.DrawLine(kx, ky + 78.0f, kx - 58.0f, ky, red, 2.4f); dc.DrawLine(kx - 58.0f, ky, kx, ky - 40.0f, red, 2.4f);
            dc.DrawLine(kx, ky - 40.0f, kx, ky + 78.0f, amber, 1.8f); dc.DrawLine(kx - 58.0f, ky, kx + 58.0f, ky, amber, 1.8f);
            dc.DrawText("垂直但不互相平分！", kx - 60.0f, topY + panelH - 30.0f, 140.0f, 16.0f, "Droid Sans Fallback", 10.8f, amber);

            float rx = lx + cw + 16.0f;
            dc.FillRoundedRect(rx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102438"));
            dc.StrokeRoundedRect(rx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, showCounter ? amber : teal, 1.6f);
            dc.DrawText("反例②：等腰梯形（对角线相等 ≠ 矩形）", rx + 12.0f, topY + 14.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, amber);
            float tx = rx + cw * 0.5f; float tTop = cy - 42.0f; float tBot = cy + 46.0f;
            dc.DrawLine(tx - 44.0f, tTop, tx + 44.0f, tTop, cyan, 2.4f); dc.DrawLine(tx - 82.0f, tBot, tx + 82.0f, tBot, cyan, 2.4f);
            dc.DrawLine(tx - 44.0f, tTop, tx - 82.0f, tBot, cyan, 2.4f); dc.DrawLine(tx + 44.0f, tTop, tx + 82.0f, tBot, cyan, 2.4f);
            dc.DrawLine(tx - 44.0f, tTop, tx + 82.0f, tBot, teal, 1.8f); dc.DrawLine(tx + 44.0f, tTop, tx - 82.0f, tBot, teal, 1.8f);
            dc.DrawText("相等但不是平行四边形！", tx - 72.0f, topY + panelH - 30.0f, 156.0f, 16.0f, "Droid Sans Fallback", 10.8f, teal);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 8, s.CurrentStage, "先证平行四边形（对角线互相平分）再加垂直/相等", showCounter, showCounter ? "双反例已取证" : "硬门禁演练");
            return;
        }

        // 8.5 Triangle Midline & Midpoint Quad
        s.DrawBackdrop(dc, w, h, "8.5 三角形的中位线 · 双中点平行折半（DE ∥ BC, DE=½BC）与中点四边形");
        float ox5 = 90.0f; float by5 = topY + panelH - 34.0f; float ax5 = 180.0f; float ay5 = topY + 26.0f; float cx5 = 310.0f;
        dc.DrawLine(ox5, by5, cx5, by5, cyan, 2.6f); dc.DrawLine(ox5, by5, ax5, ay5, royal, 2.4f); dc.DrawLine(cx5, by5, ax5, ay5, royal, 2.4f);
        float dx5 = (ox5 + ax5) * 0.5f; float dy5 = (by5 + ay5) * 0.5f; float ex5 = (cx5 + ax5) * 0.5f; float ey5 = (by5 + ay5) * 0.5f;
        dc.DrawLine(dx5, dy5, ex5, ey5, teal, 3.0f);
        dc.FillEllipse(dx5, dy5, 4.5f, 4.5f, amber); dc.FillEllipse(ex5, ey5, 4.5f, 4.5f, amber);
        dc.DrawText("中位线 DE = ½ BC = 5", ex5 + 10.0f, dy5 - 8.0f, 150.0f, 18.0f, "Droid Sans Fallback", 11.4f, teal);
        dc.DrawText("底边 BC = 10", ox5 + 70.0f, by5 + 6.0f, 110.0f, 16.0f, "Droid Sans Fallback", 11.0f, cyan);

        float cardX = w * 0.56f; float cardW = w * 0.40f;
        dc.FillRoundedRect(cardX, topY + 12.0f, cardW, panelH - 24.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
        dc.StrokeRoundedRect(cardX, topY + 12.0f, cardW, panelH - 24.0f, 10.0f, 10.0f, royal, 1.3f);
        dc.DrawText("中点四边形速断口诀", cardX + 12.0f, topY + 22.0f, cardW - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
        dc.DrawText("• 任意四边形 → 平行四边形\n• 原对角线相等 → 菱形\n• 原对角线垂直 → 矩形\n• 垂直且相等 → 正方形\n• 周长恒等于 AC + BD", cardX + 12.0f, topY + 52.0f, cardW - 24.0f, 122.0f, "Droid Sans Fallback", 11.4f, ink);
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 8, s.CurrentStage, "中位线 DE ∥ BC 且 DE=½BC · 中点四边形看原对角线", !s.CounterExampleOn, "中位线 ✓");
    }
}
