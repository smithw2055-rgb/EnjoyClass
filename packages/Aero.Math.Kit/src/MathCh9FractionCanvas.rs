module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// G8B Chapter 9 (分式, Stage 9) per-section MTSDF vector renderer.
// SubMode: 0=9.1 Zero-Value Hole, 1=9.2 Factor & Reduce, 2=9.3 Red Wall (Simplify vs Eq), 3=9.4 Mul/Div Hidden Holes, 4=9.5★ Parametric 2-Branch Tree
public class MathCh9FractionRenderer
{
    public static void Render(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint royal = ParseUtil.ParseColor("#FF438BFF");
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");

        float pose = Math.Clampf(s.PoseParam, 0.0f, 1.0f);
        float topY = s.CounterExampleOn ? 78.0f : 52.0f;
        float panelH = h - topY - 56.0f;

        if (s.SubMode == 0)
        {
            // 9.1 Fraction Zero-Value Number Line: numerator zeros {-2, 2}, dig out denominator hole x=2 -> x=-2
            s.DrawBackdrop(dc, w, h, "9.1 分式 · 分式值为 0 双检门（(x²-4)/(x-2)=0 ⇒ 挖除分母红点 x=2 得 x=-2）");
            float axisY = topY + panelH * 0.56f;
            float ox = w * 0.30f; float u = 48.0f;
            dc.DrawLine(34.0f, axisY, w * 0.56f, axisY, ink, 2.0f);
            float xNeg2 = ox - 2.0f * u; float xPos2 = ox + 2.0f * u;
            dc.FillEllipse(xNeg2, axisY, 6.5f, 6.5f, teal);
            dc.FillEllipse(xPos2, axisY, 7.0f, 7.0f, ParseUtil.ParseColor("#FF081424"));
            dc.StrokeEllipse(xPos2, axisY, 7.0f, 7.0f, red, 2.4f);
            dc.DrawText("x = -2 ✓ (合法解)", xNeg2 - 42.0f, axisY - 28.0f, 118.0f, 18.0f, "Droid Sans Fallback", 11.2f, teal);
            dc.DrawText("x = 2 ✘ (分母为0禁区!)", xPos2 - 58.0f, axisY + 14.0f, 146.0f, 18.0f, "Droid Sans Fallback", 11.2f, red);
            float rx = w * 0.60f; float rw = w * 0.36f;
            dc.FillRoundedRect(rx, topY + 12.0f, rw, panelH - 24.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(rx, topY + 12.0f, rw, panelH - 24.0f, 10.0f, 10.0f, s.CounterExampleOn ? red : teal, 1.3f);
            dc.DrawText("分式值为 0 双门禁", rx + 12.0f, topY + 22.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.DrawText("1. 分子归零：x² - 4 = 0 ⇒ x = ±2\n2. 分母非零：x - 2 ≠ 0 ⇒ x ≠ 2\n3. 取交集：唯一解 x = -2 ✓\n• 跨科：化学 w = S/(100+S)", rx + 12.0f, topY + 52.0f, rw - 24.0f, 118.0f, "Droid Sans Fallback", 11.4f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 9, s.CurrentStage, "分式为0 = 分子为0 ∩ 分母非0 ⇒ 舍 x=2 得 x=-2", !s.CounterExampleOn, "唯一解 x=-2 ✓");
            return;
        }

        if (s.SubMode == 1)
        {
            // 9.2 Basic Property: Factor First, Then Cancel + Sign Rule
            s.DrawBackdrop(dc, w, h, "9.2 分式的基本性质 · 先因式分解再约分与三处符号变号法则");
            float bx = 28.0f; float bw = (w - 104.0f) / 3.0f; float by = topY + 20.0f; float bh = panelH - 40.0f;
            dc.FillRoundedRect(bx, by, bw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF10243C"));
            dc.StrokeRoundedRect(bx, by, bw, bh, 10.0f, 10.0f, cyan, 1.4f);
            dc.DrawText("① 原多项式分式", bx + 12.0f, by + 12.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, cyan);
            dc.DrawText("(x² - 1)\n─────────\n(x² - 2x + 1)\n\n✘ 严禁跨加减号直接划 x²！", bx + 12.0f, by + 44.0f, bw - 24.0f, bh - 54.0f, "Droid Sans Fallback", 11.2f, ink);

            float bx2 = bx + bw + 24.0f;
            dc.DrawLine(bx + bw + 4.0f, by + bh * 0.5f, bx2 - 4.0f, by + bh * 0.5f, amber, 2.0f);
            dc.FillRoundedRect(bx2, by, bw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF10243C"));
            dc.StrokeRoundedRect(bx2, by, bw, bh, 10.0f, 10.0f, amber, 1.4f);
            dc.DrawText("② 先因式分解找公因式", bx2 + 12.0f, by + 12.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, amber);
            dc.DrawText("(x + 1)(x - 1)\n──────────────\n(x - 1)²\n\n锁定公因式：(x - 1)", bx2 + 12.0f, by + 44.0f, bw - 24.0f, bh - 54.0f, "Droid Sans Fallback", 11.2f, ink);

            float bx3 = bx2 + bw + 24.0f;
            dc.DrawLine(bx2 + bw + 4.0f, by + bh * 0.5f, bx3 - 4.0f, by + bh * 0.5f, teal, 2.0f);
            dc.FillRoundedRect(bx3, by, bw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F2638"));
            dc.StrokeRoundedRect(bx3, by, bw, bh, 10.0f, 10.0f, teal, 1.6f);
            dc.DrawText("③ 约分为最简分式", bx3 + 12.0f, by + 12.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, teal);
            dc.DrawText("(x + 1) / (x - 1) ✓\n\n三处变号律：\n分子、分母、分式本身\n同变两处符号值不变！", bx3 + 12.0f, by + 44.0f, bw - 24.0f, bh - 54.0f, "Droid Sans Fallback", 11.2f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 9, s.CurrentStage, "先因式分解再约分 · 分子分母同乘除的整式必非零", true, "最简分式 ✓");
            return;
        }

        if (s.SubMode == 3)
        {
            // 9.4 Mul/Div: Invert & Factor + Hidden Forbidden Values (a!=0 AND a!=1)
            s.DrawBackdrop(dc, w, h, "9.4 分式的乘除 · 化除为乘交叉约分与除式分子隐含禁区（a ≠ 0 且 a ≠ 1）");
            float cw = (w - 64.0f) * 0.48f; float by = topY + 14.0f; float bh = panelH - 28.0f;
            dc.FillRoundedRect(24.0f, by, cw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F2638"));
            dc.StrokeRoundedRect(24.0f, by, cw, bh, 10.0f, 10.0f, teal, 1.5f);
            dc.DrawText("先分解再交叉约分", 36.0f, by + 12.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, teal);
            dc.DrawText("(a²-1)/a ÷ (a-1)/a\n= (a+1)(a-1)/a · a/(a-1)\n= a + 1 ✓\n（严禁硬乘展开再化简！）", 36.0f, by + 44.0f, cw - 24.0f, bh - 54.0f, "Droid Sans Fallback", 11.5f, ink);

            float rx = 24.0f + cw + 16.0f;
            dc.FillRoundedRect(rx, by, cw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF161C30"));
            dc.StrokeRoundedRect(rx, by, cw, bh, 10.0f, 10.0f, red, 1.6f);
            dc.DrawText("自选代值求值红线（最易踩坑！）", rx + 12.0f, by + 12.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, red);
            dc.DrawText("• 原分母 a ≠ 0 ⇒ 禁选 a = 0\n• 原除式分子 a - 1 ≠ 0 ⇒ 禁选 a = 1！\n  （因为除数不能为 0！）\n• 正确可选 a = 2 代入得 3 ✓", rx + 12.0f, by + 44.0f, cw - 24.0f, bh - 54.0f, "Droid Sans Fallback", 11.4f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 9, s.CurrentStage, "化除为乘先分解 · 选值必避原分母及除式分子零点", !s.CounterExampleOn, "隐含禁区 ✓");
            return;
        }

        if (s.SubMode == 4)
        {
            // 9.5 ★ Hard Gate: Parametric Fraction Equation No-Solution Two-Branch Tree
            s.DrawBackdrop(dc, w, h, "9.5 ★ 分式方程 · 增根 ÷0 警报与含参无解双分叉决策树（(m-1)x = 2）");
            float rootX = w * 0.5f - 115.0f; float rootY = topY + 10.0f;
            dc.FillRoundedRect(rootX, rootY, 230.0f, 44.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF142D4C"));
            dc.StrokeRoundedRect(rootX, rootY, 230.0f, 44.0f, 8.0f, 8.0f, cyan, 1.5f);
            dc.DrawText("去分母化为整式方程：(m-1)x = 2", rootX + 10.0f, rootY + 13.0f, 212.0f, 20.0f, "Droid Sans Fallback", 11.8f, ink);

            float cw = (w - 64.0f) * 0.47f; float lx = 24.0f; float rx = lx + cw + 16.0f;
            float by = rootY + 64.0f; float bh = panelH - 78.0f;
            dc.DrawLine(w * 0.5f, rootY + 44.0f, lx + cw * 0.5f, by, amber, 1.8f);
            dc.DrawLine(w * 0.5f, rootY + 44.0f, rx + cw * 0.5f, by, red, 1.8f);

            dc.FillRoundedRect(lx, by, cw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102438"));
            dc.StrokeRoundedRect(lx, by, cw, bh, 10.0f, 10.0f, amber, 1.6f);
            dc.DrawText("分支 A：整式方程本身无解（最易漏！）", lx + 12.0f, by + 12.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, amber);
            dc.DrawText("当一次项系数 m - 1 = 0 时：\n方程变为 0·x = 2，无实数解！\n⇒ 解得 m = 1 ✓", lx + 12.0f, by + 42.0f, cw - 24.0f, 76.0f, "Droid Sans Fallback", 11.4f, ink);

            dc.FillRoundedRect(rx, by, cw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF151C30"));
            dc.StrokeRoundedRect(rx, by, cw, bh, 10.0f, 10.0f, red, 1.6f);
            dc.DrawText("分支 B：整式有解但命中分母增根（÷0 红警）", rx + 12.0f, by + 12.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, red);
            dc.DrawText("当 m - 1 ≠ 0 时，整式根 x = 2/(m-1)\n令其等于增根 x = 1 ⇒ m - 1 = 2\n⇒ 解得 m = 3 ✓（综合：m = 1 或 3）", rx + 12.0f, by + 42.0f, cw - 24.0f, 76.0f, "Droid Sans Fallback", 11.4f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 9, s.CurrentStage, "去分母不漏乘 · 无解 = 整式无解(m=1) ∪ 增根(m=3)", pose >= 0.5f && !s.CounterExampleOn, "双分支核验 ✓");
            return;
        }

        // 9.3 Simplify vs Equation Red Wall
        s.DrawBackdrop(dc, w, h, "9.3 分式的加减 · 通分保值 vs 解方程去分母红色隔离墙");
        float cw2 = (w - 72.0f) * 0.48f; float lx2 = 24.0f; float rx2 = lx2 + cw2 + 24.0f;
        dc.FillRoundedRect(lx2, topY + 14.0f, cw2, panelH - 28.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F2638"));
        dc.StrokeRoundedRect(lx2, topY + 14.0f, cw2, panelH - 28.0f, 10.0f, 10.0f, teal, 1.6f);
        dc.DrawText("分式化简加减（无等号）", lx2 + 12.0f, topY + 24.0f, cw2 - 24.0f, 20.0f, "Droid Sans Fallback", 12.4f, teal);
        dc.DrawText("• 只能通分保值，严禁丢掉分母！\n• 整式 -(x+1) 先化 -(x+1)/1 再通分\n• x²/(x-1) - (x+1) = 1/(x-1) ✓", lx2 + 12.0f, topY + 56.0f, cw2 - 24.0f, 112.0f, "Droid Sans Fallback", 11.4f, ink);
        dc.DrawLine(lx2 + cw2 + 12.0f, topY + 14.0f, lx2 + cw2 + 12.0f, topY + panelH - 14.0f, red, 3.0f);
        dc.FillRoundedRect(rx2, topY + 14.0f, cw2, panelH - 28.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102236"));
        dc.StrokeRoundedRect(rx2, topY + 14.0f, cw2, panelH - 28.0f, 10.0f, 10.0f, amber, 1.6f);
        dc.DrawText("解分式方程（有等号天平）", rx2 + 12.0f, topY + 24.0f, cw2 - 24.0f, 20.0f, "Droid Sans Fallback", 12.4f, amber);
        dc.DrawText("• 等式两边每一项同乘最简公分母\n• 常数项 / 整式项绝不能漏乘！\n• 解出整式根后必代入公分母验增根", rx2 + 12.0f, topY + 56.0f, cw2 - 24.0f, 112.0f, "Droid Sans Fallback", 11.4f, ink);
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 9, s.CurrentStage, "化简通分保分母 · 方程去分母验增根", !s.CounterExampleOn, "隔离墙清晰 ✓");
    }
}
