module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// G8B Chapter 11 (二次根式, Stage 11) per-section MTSDF vector renderer.
// SubMode: 0=11.1★ Hidden Sign Probe, 1=11.2 Mul/Div & Conjugate Rationalization, 2=11.3 Add/Sub Length Counter-Example
public class MathCh11RadicalRenderer
{
    public static void Render(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");

        float topY = s.CounterExampleOn ? 78.0f : 52.0f;
        float panelH = h - topY - 56.0f;

        if (s.SubMode == 0)
        {
            // 11.1 ★ Hard Gate: Hidden Domain Sign Detector a*sqrt(-1/a) = -sqrt(-a)
            s.DrawBackdrop(dc, w, h, "11.1 ★ 二次根式 · 隐含符号探测器（a·√(-1/a) = -√(-a)）");
            float bx = 28.0f; float by = topY + 22.0f; float stepW = (w - 104.0f) / 3.0f; float bh = 104.0f;
            dc.FillRoundedRect(bx, by, stepW, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF122B4A"));
            dc.StrokeRoundedRect(bx, by, stepW, bh, 10.0f, 10.0f, amber, 1.5f);
            dc.DrawText("步骤①：探测隐含符号", bx + 12.0f, by + 12.0f, stepW - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, amber);
            dc.DrawText("根号内 -1/a > 0\n⇒ 必然锁定 a < 0！\n原式整体是负数！", bx + 12.0f, by + 38.0f, stepW - 24.0f, 58.0f, "Droid Sans Fallback", 11.4f, ink);

            float bx2 = bx + stepW + 24.0f;
            dc.DrawLine(bx + stepW + 4.0f, by + bh * 0.5f, bx2 - 4.0f, by + bh * 0.5f, cyan, 2.0f);
            dc.FillRoundedRect(bx2, by, stepW, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102840"));
            dc.StrokeRoundedRect(bx2, by, stepW, bh, 10.0f, 10.0f, cyan, 1.5f);
            dc.DrawText("步骤②：留负号移根号", bx2 + 12.0f, by + 12.0f, stepW - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, cyan);
            dc.DrawText("将负号留在根号外：\na = -(-a) = -√((-a)²)\n（保证 (-a) > 0 合法）", bx2 + 12.0f, by + 38.0f, stepW - 24.0f, 58.0f, "Droid Sans Fallback", 11.4f, ink);

            float bx3 = bx2 + stepW + 24.0f;
            dc.DrawLine(bx2 + stepW + 4.0f, by + bh * 0.5f, bx3 - 4.0f, by + bh * 0.5f, teal, 2.0f);
            dc.FillRoundedRect(bx3, by, stepW, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F2638"));
            dc.StrokeRoundedRect(bx3, by, stepW, bh, 10.0f, 10.0f, s.CounterExampleOn ? red : teal, 1.6f);
            dc.DrawText("步骤③：数值代验恒等", bx3 + 12.0f, by + 12.0f, stepW - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, s.CounterExampleOn ? red : teal);
            dc.DrawText(s.CounterExampleOn ? "✘ 漏负号写成 √(-a)\n代 a=-4：左=-2, 右=+2 矛盾！" : "✓ 最终结果 = -√(-a)\n代 a=-4：左=-2, 右=-2 相等！", bx3 + 12.0f, by + 38.0f, stepW - 24.0f, 58.0f, "Droid Sans Fallback", 11.4f, s.CounterExampleOn ? red : teal);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 11, s.CurrentStage, "先定被开方数隐含符号 · 负因式入根号留负号在外", !s.CounterExampleOn, "-√(-a) ✓");
            return;
        }

        if (s.SubMode == 1)
        {
            // 11.2 Mul/Div & Denominator Rationalization (Single & Conjugate)
            s.DrawBackdrop(dc, w, h, "11.2 二次根式的乘除 · 最简根式双检与共轭分母有理化");
            float cw = (w - 64.0f) * 0.48f; float by = topY + 14.0f; float bh = panelH - 28.0f;
            dc.FillRoundedRect(24.0f, by, cw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(24.0f, by, cw, bh, 10.0f, 10.0f, cyan, 1.4f);
            dc.DrawText("① 单项有理化与非负前提", 36.0f, by + 12.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.DrawText("• 1 / √2 = √2 / (√2·√2) = √2 / 2 ✓\n• √12 = √(4×3) = 2√3 ✓\n• ✘ 严禁写 √(-2)·√(-3) = √6！\n  法则 √a·√b = √(ab) 要求 a≥0, b≥0", 36.0f, by + 44.0f, cw - 24.0f, bh - 54.0f, "Droid Sans Fallback", 11.4f, ink);

            float rx = 24.0f + cw + 16.0f;
            dc.FillRoundedRect(rx, by, cw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F2638"));
            dc.StrokeRoundedRect(rx, by, cw, bh, 10.0f, 10.0f, teal, 1.6f);
            dc.DrawText("② 共轭分母有理化（平方差消根）", rx + 12.0f, by + 12.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, teal);
            dc.DrawText("      1              √3 + √2\n────────── = ─────────────────────\n  √3 - √2    (√3 - √2)(√3 + √2)\n\n分母 = 3 - 2 = 1 ⇒ 最终结果 = √3 + √2 ✓", rx + 12.0f, by + 44.0f, cw - 24.0f, bh - 54.0f, "Droid Sans Fallback", 11.4f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 11, s.CurrentStage, "去分母根号 + 提尽平方因子 · 共轭平方差有理化", !s.CounterExampleOn, "√3 + √2 ✓");
            return;
        }

        // 11.3: Segment Length Counter-Example √2 + √3 ≈ 3.146 vs √5 ≈ 2.236
        s.DrawBackdrop(dc, w, h, "11.3 二次根式加减 · 线段拼接反证 √2+√3 ≠ √5 与同类根式合并");
        float sx = 46.0f; float sy = topY + 36.0f; float scale = 88.0f;
        float l2 = 1.414f * scale; float l3 = 1.732f * scale; float l5 = 2.236f * scale;
        dc.FillRoundedRect(sx, sy, l2, 26.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#6638E2FF"));
        dc.StrokeRoundedRect(sx, sy, l2, 26.0f, 4.0f, 4.0f, cyan, 1.4f);
        dc.DrawText("√2 ≈ 1.414", sx + 14.0f, sy + 5.0f, 100.0f, 16.0f, "Consolas", 11.0f, ink);
        dc.FillRoundedRect(sx + l2 + 2.0f, sy, l3, 26.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#663FE0C0"));
        dc.StrokeRoundedRect(sx + l2 + 2.0f, sy, l3, 26.0f, 4.0f, 4.0f, teal, 1.4f);
        dc.DrawText("√3 ≈ 1.732", sx + l2 + 18.0f, sy + 5.0f, 100.0f, 16.0f, "Consolas", 11.0f, ink);
        dc.DrawText("总长 ≈ 3.146", sx + l2 + l3 + 12.0f, sy + 5.0f, 110.0f, 16.0f, "Droid Sans Fallback", 11.5f, teal);

        float sy2 = sy + 48.0f;
        dc.FillRoundedRect(sx, sy2, l5, 26.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#55EF6D6D"));
        dc.StrokeRoundedRect(sx, sy2, l5, 26.0f, 4.0f, 4.0f, red, 1.5f);
        dc.DrawText("√5 ≈ 2.236  (明显短了一大截！)", sx + 14.0f, sy2 + 5.0f, 220.0f, 16.0f, "Droid Sans Fallback", 11.0f, red);
        dc.DrawText("正确同类合并示例：√8 + √18 = 2√2 + 3√2 = 5√2   |   分母有理化：1/√2 = √2/2", sx, sy2 + 52.0f, w - 92.0f, 22.0f, "Droid Sans Fallback", 12.0f, amber);
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 11, s.CurrentStage, "一化最简二找同类三合系数 · 禁将被开方数相加", !s.CounterExampleOn, "5√2 ✓");
    }
}
