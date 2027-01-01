module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// G8B Chapter 9 (分式, Stage 9) 坐标系空心间断洞 + 含参撞洞动画升级版（彻底消除空白卡）
public class MathCh9FractionRenderer
{
    public static void Render(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = MathPaperTheme.TealDark();
        uint teal = MathPaperTheme.Emerald();
        uint amber = MathPaperTheme.Amber();
        uint red = MathPaperTheme.CoralText();
        uint violet = MathPaperTheme.Violet();
        uint ink = MathPaperTheme.Ink();
        uint muted = MathPaperTheme.Muted();

        float pose = Math.Clampf(s.PoseParam, 0.0f, 1.0f);
        float topY = s.CounterExampleOn ? 78.0f : 52.0f;
        float panelH = h - topY - 56.0f;

        if (s.SubMode == 0)
        {
            // 9.1 Coordinate plot of y=(x²-4)/(x-2) showing line y=x+2 with prominent hollow hole at (2,4)!
            s.DrawBackdrop(dc, w, h, "9.1 分式 · (x²-4)/(x-2) 图像可去间断空心洞 (2, 4) 与零点 (-2, 0)");
            float gx = 20.0f; float gy = topY + 4.0f; float gw = w * 0.56f - 20.0f; float gh = panelH - 8.0f;
            MathGeomGfx.DrawCoordFrame(dc, gx, gy, gw, gh, -4.0f, 4.0f, -2.0f, 6.0f, 2.0f, 2.0f, "x", "y");
            float ix = MathGeomGfx.InnerX(gx); float iy = MathGeomGfx.InnerY(gy);
            float iw = MathGeomGfx.InnerW(gw); float ih = MathGeomGfx.InnerH(gh);

            // Line y = x + 2
            dc.DrawLine(MathGeomGfx.MapX(ix, iw, -4.0f, 4.0f, -4.0f), MathGeomGfx.MapY(iy, ih, -2.0f, 6.0f, -2.0f),
                        MathGeomGfx.MapX(ix, iw, -4.0f, 4.0f, 4.0f), MathGeomGfx.MapY(iy, ih, -2.0f, 6.0f, 6.0f), cyan, 2.5f);
            // Green zero (-2, 0) & red hollow hole (2, 4)
            MathGeomGfx.DrawEndpointDot(dc, MathGeomGfx.MapX(ix, iw, -4.0f, 4.0f, -2.0f), MathGeomGfx.MapY(iy, ih, -2.0f, 6.0f, 0.0f), 5.6f, teal, true);
            MathGeomGfx.DrawEndpointDot(dc, MathGeomGfx.MapX(ix, iw, -4.0f, 4.0f, 2.0f), MathGeomGfx.MapY(iy, ih, -2.0f, 6.0f, 4.0f), 6.2f, red, false);
            // Live scanner x in [-3.5, 3.5]
            float xNow = (s.HasCustomDrag && s.DragLocalX >= 0.0f)
                ? Math.Clampf(MathGeomGfx.UnmapX(ix, iw, -4.0f, 4.0f, s.DragLocalX), -3.8f, 3.8f)
                : (-3.5f + pose * 7.0f);
            bool hitHole = Math.Absf(xNow - 2.0f) < 0.22f;
            float sxN = MathGeomGfx.MapX(ix, iw, -4.0f, 4.0f, xNow);
            MathPaperTheme.DrawDashedLine(dc, sxN, iy, sxN, iy + ih, hitHole ? red : amber, 1.4f, 5.0f);
            MathGeomGfx.DrawEndpointDot(dc, sxN, MathGeomGfx.MapY(iy, ih, -2.0f, 6.0f, Math.Clampf(xNow + 2.0f, -2.0f, 6.0f)), 4.6f, hitHole ? red : amber, !hitHole);

            MathGeomGfx.DrawMiniCard(dc, w * 0.59f, topY + 6.0f, w * 0.37f, panelH - 12.0f, hitHole ? red : teal,
                hitHole ? "✘ 撞进分母归零禁区！" : "分式值为 0 双门禁",
                "• 分子归零：x²-4=0 ⇒ x = ±2\n• 分母非零：x-2≠0 ⇒ x ≠ 2 (空心红洞)\n• 当前 x = " + MathCoreClient.Fmt1(xNow) +
                (hitHole ? " → 无意义(÷0)！" : (" → y = " + MathCoreClient.Fmt1(xNow + 2.0f))) +
                "\n• 唯一合法零点：x = -2 ✓");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 9, s.CurrentStage, "分式为 0 = 分子为 0 ∩ 分母非 0 ⇒ 舍 x=2 得 x=-2", !hitHole && !s.CounterExampleOn, hitHole ? "x=2 禁区÷0!" : "唯一解 x=-2 ✓");
            return;
        }

        if (s.SubMode == 1)
        {
            // 9.2 Non-blank 3-step factor & cancel visualizer
            s.DrawBackdrop(dc, w, h, "9.2 分式的基本性质 · 先因式分解再约分与三处变号律");
            int st = pose < 0.33f ? 0 : (pose < 0.66f ? 1 : 2);
            float bw = (w - 96.0f) / 3.0f; float by = topY + 14.0f; float bh = panelH - 28.0f;
            MathGeomGfx.DrawMiniCard(dc, 24.0f, by, bw, bh, st == 0 ? cyan : muted, "① 原多项式分式", "分子：x² - 1\n分母：x² - 2x + 1\n\n✘ 严禁跨加减号\n直接约掉 x²！");
            MathGeomGfx.DrawMiniCard(dc, 24.0f + bw + 24.0f, by, bw, bh, st == 1 ? amber : muted, "② 先因式分解", "分子：(x+1)(x-1)\n分母：(x-1)²\n\n锁定公因式 (x-1)\n前提：x - 1 ≠ 0！");
            MathGeomGfx.DrawMiniCard(dc, 24.0f + (bw + 24.0f) * 2.0f, by, bw, bh, st == 2 ? teal : muted, "③ 最简分式 ✓", "结果：(x+1) / (x-1)\n\n三处符号变号律：\n分子/分母/分式前\n同变两处值不变！");
            MathGeomGfx.DrawArrow(dc, 24.0f + bw + 3.0f, by + bh * 0.5f, 24.0f + bw + 21.0f, by + bh * 0.5f, amber, 2.0f, 7.0f);
            MathGeomGfx.DrawArrow(dc, 24.0f + bw * 2.0f + 27.0f, by + bh * 0.5f, 24.0f + bw * 2.0f + 45.0f, by + bh * 0.5f, teal, 2.0f, 7.0f);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 9, s.CurrentStage, "先因式分解再约分 · 分子分母同乘除的整式 c ≠ 0", true, "最简分式 ✓");
            return;
        }

        if (s.SubMode == 3)
        {
            // 9.4 Non-blank Mul/Div reciprocal flip & forbidden checklist
            s.DrawBackdrop(dc, w, h, "9.4 分式的乘除 · 化除为乘倒数翻转与全链路分母禁区");
            float cw = (w - 64.0f) * 0.48f; float by = topY + 12.0f; float bh = panelH - 24.0f;
            MathGeomGfx.DrawMiniCard(dc, 24.0f, by, cw, bh, teal, "① 倒数翻转 + 交叉约分",
                "原式：(a² - 1)/a ÷ (a - 1)/a\n翻转：(a+1)(a-1)/a × a/(a-1)\n约分：消去 a 与 (a-1)\n结果：a + 1 ✓");
            MathGeomGfx.DrawMiniCard(dc, 24.0f + cw + 16.0f, by, cw, bh, red, "② 自选代值红线（禁区清单）",
                "✘ a = 0（原分母为 0！）\n✘ a = 1（原除式分子为 0！）\n✓ 合法选值：a = 2 ⇒ 代入得 3\n（务必在约分前检查所有禁点！）");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 9, s.CurrentStage, "化除为乘先分解 · 选值必避原分母及除式分子零点", !s.CounterExampleOn, "a≠0 且 a≠1 ✓");
            return;
        }

        if (s.SubMode == 4)
        {
            // 9.5 ★ KILLER PARAMETRIC VISUALIZER: (m-1)x = 2 vs forbidden hole x = 1!
            // Slider m in [0, 4]: m=1 at pose=0.25 (parallel!), m=3 at pose=0.75 (hits hole x=1!)
            float mVal = (s.HasCustomDrag && s.DragLocalX >= 0.0f)
                ? (MathGeomGfx.DragT(s, 20.0f, w * 0.56f, pose) * 4.0f)
                : (pose * 4.0f);
            if (!s.HasCustomDrag && Math.Absf(pose) < 0.01f) { mVal = 3.0f; } // initial iconic demo at m=3 or drag!
            bool isParallel = Math.Absf(mVal - 1.0f) < 0.14f;
            float rootX = isParallel ? 999.0f : (2.0f / (mVal - 1.0f));
            bool isExtra = !isParallel && Math.Absf(rootX - 1.0f) < 0.12f;

            s.DrawBackdrop(dc, w, h, "9.5 ★ 分式方程 · 含参无解双分支动画（m=1 平行 · m=3 撞洞 x=1）");
            float gx = 20.0f; float gy = topY + 4.0f; float gw = w * 0.56f - 20.0f; float gh = panelH - 42.0f;
            MathGeomGfx.DrawCoordFrame(dc, gx, gy, gw, gh, -2.0f, 4.0f, -2.0f, 5.0f, 1.0f, 2.0f, "x", "y");
            float ix = MathGeomGfx.InnerX(gx); float iy = MathGeomGfx.InnerY(gy);
            float iw = MathGeomGfx.InnerW(gw); float ih = MathGeomGfx.InnerH(gh);

            // Constant line y = 2
            dc.DrawLine(ix, MathGeomGfx.MapY(iy, ih, -2.0f, 5.0f, 2.0f), ix + iw, MathGeomGfx.MapY(iy, ih, -2.0f, 5.0f, 2.0f), cyan, 2.2f);
            // Line y = (m-1)x
            float k = mVal - 1.0f;
            dc.DrawLine(MathGeomGfx.MapX(ix, iw, -2.0f, 4.0f, -2.0f), MathGeomGfx.MapY(iy, ih, -2.0f, 5.0f, Math.Clampf(k * -2.0f, -2.0f, 5.0f)),
                        MathGeomGfx.MapX(ix, iw, -2.0f, 4.0f, 4.0f), MathGeomGfx.MapY(iy, ih, -2.0f, 5.0f, Math.Clampf(k * 4.0f, -2.0f, 5.0f)),
                        isParallel ? amber : (isExtra ? red : teal), 2.5f);
            if (!isParallel && rootX >= -2.0f && rootX <= 4.0f)
            {
                MathGeomGfx.DrawEndpointDot(dc, MathGeomGfx.MapX(ix, iw, -2.0f, 4.0f, rootX), MathGeomGfx.MapY(iy, ih, -2.0f, 5.0f, 2.0f), 5.6f, isExtra ? red : teal, !isExtra);
            }

            // Bottom synced root number line with red forbidden hole x = 1!
            float nlY = gy + gh + 20.0f;
            dc.DrawLine(ix, nlY, ix + iw, nlY, ink, 1.8f);
            float holeX = MathGeomGfx.MapX(ix, iw, -2.0f, 4.0f, 1.0f);
            MathGeomGfx.DrawEndpointDot(dc, holeX, nlY, 6.2f, red, false);
            dc.DrawText("禁区 x=1", holeX - 24.0f, nlY + 7.0f, 52.0f, 13.0f, "Droid Sans Fallback", 8.8f, red, HorizontalAlignment.Center, VerticalAlignment.Top);
            if (!isParallel && rootX >= -2.0f && rootX <= 4.0f)
            {
                float rSx = MathGeomGfx.MapX(ix, iw, -2.0f, 4.0f, rootX);
                MathGeomGfx.DrawEndpointDot(dc, rSx, nlY, 5.0f, isExtra ? red : teal, true);
            }

            MathGeomGfx.DrawMiniCard(dc, w * 0.59f, topY + 6.0f, w * 0.37f, panelH - 12.0f, isParallel ? amber : (isExtra ? red : teal),
                isParallel ? "分支 A：m=1 平行无解!" : (isExtra ? "分支 B：m=3 撞洞增根!" : "有唯一合法解"),
                "• 方程化整：(m - 1)x = 2\n• 当前参数 m = " + MathCoreClient.Fmt2(mVal) +
                "\n• 根 x = " + (isParallel ? "不存在（0·x = 2）" : MathCoreClient.Fmt2(rootX)) +
                "\n• 拖动滑块分别吸附至：\n  - m = 1（整式无解 · 易漏！）\n  - m = 3（根 x=1 撞入红洞增根！）");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 9, s.CurrentStage, "含参无解 = 整式无解(m=1) ∪ 产生增根(m=3)", !isParallel && !isExtra, isParallel ? "m=1 平行无解" : (isExtra ? "m=3 撞洞增根" : "x=" + MathCoreClient.Fmt2(rootX)));
            return;
        }

        // 9.3 Simplify vs Dropped Denominator Plot (y = 1/(x-1) vs wrong y = 1)!
        s.DrawBackdrop(dc, w, h, "9.3 分式的加减 · 化简曲线 y=1/(x-1) vs 错丢分母 y=1 隔离对照");
        float gx3 = 20.0f; float gy3 = topY + 4.0f; float gw3 = w * 0.56f - 20.0f; float gh3 = panelH - 8.0f;
        MathGeomGfx.DrawCoordFrame(dc, gx3, gy3, gw3, gh3, -3.0f, 4.0f, -4.0f, 4.0f, 1.0f, 2.0f, "x", "y");
        float ix3 = MathGeomGfx.InnerX(gx3); float iy3 = MathGeomGfx.InnerY(gy3);
        float iw3 = MathGeomGfx.InnerW(gw3); float ih3 = MathGeomGfx.InnerH(gh3);
        // Asymptote x = 1
        float aX = MathGeomGfx.MapX(ix3, iw3, -3.0f, 4.0f, 1.0f);
        MathPaperTheme.DrawDashedLine(dc, aX, iy3, aX, iy3 + ih3, red, 1.4f, 5.0f);
        // True y = 1/(x-1)
        int bi = 0;
        while (bi < 2)
        {
            float xs = bi == 0 ? -3.0f : 1.25f; float xe = bi == 0 ? 0.75f : 4.0f;
            int seg = 20; int ii = 0;
            while (ii < seg)
            {
                float x0 = xs + (xe - xs) * ((float)ii / (float)seg);
                float x1 = xs + (xe - xs) * ((float)(ii + 1) / (float)seg);
                float y0 = 1.0f / (x0 - 1.0f); float y1 = 1.0f / (x1 - 1.0f);
                if (Math.Absf(y0) <= 4.0f && Math.Absf(y1) <= 4.0f)
                {
                    dc.DrawLine(MathGeomGfx.MapX(ix3, iw3, -3.0f, 4.0f, x0), MathGeomGfx.MapY(iy3, ih3, -4.0f, 4.0f, y0),
                                MathGeomGfx.MapX(ix3, iw3, -3.0f, 4.0f, x1), MathGeomGfx.MapY(iy3, ih3, -4.0f, 4.0f, y1), teal, 2.4f);
                }
                ii = ii + 1;
            }
            bi = bi + 1;
        }
        // Wrong dropped-denominator line y = 1
        MathPaperTheme.DrawDashedLine(dc, ix3, MathGeomGfx.MapY(iy3, ih3, -4.0f, 4.0f, 1.0f), ix3 + iw3, MathGeomGfx.MapY(iy3, ih3, -4.0f, 4.0f, 1.0f), red, 1.8f, 6.0f);
        float testX = (s.HasCustomDrag && s.DragLocalX >= 0.0f)
            ? Math.Clampf(MathGeomGfx.UnmapX(ix3, iw3, -3.0f, 4.0f, s.DragLocalX), -2.9f, 3.9f)
            : (-2.5f + pose * 6.0f);
        if (Math.Absf(testX - 1.0f) > 0.25f)
        {
            float yTrue = 1.0f / (testX - 1.0f);
            if (Math.Absf(yTrue) <= 4.0f)
            {
                MathGeomGfx.DrawEndpointDot(dc, MathGeomGfx.MapX(ix3, iw3, -3.0f, 4.0f, testX), MathGeomGfx.MapY(iy3, ih3, -4.0f, 4.0f, yTrue), 4.6f, teal, true);
            }
        }
        MathGeomGfx.DrawMiniCard(dc, w * 0.59f, topY + 6.0f, w * 0.37f, panelH - 12.0f, s.CounterExampleOn ? red : teal,
            "化简通分保分母（红墙隔离）",
            "• 绿实线：真值 1/(x-1)\n• 红虚线：错丢分母变成常数 1！\n• 测试 x = " + MathCoreClient.Fmt2(testX) +
            (Math.Absf(testX - 1.0f) <= 0.2f ? "（接近禁点 x=1 无意义）" : (" ⇒ 1/(x-1) = " + MathCoreClient.Fmt2(1.0f / (testX - 1.0f)))) +
            "\n• 仅【有等号方程】才可去分母！");
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 9, s.CurrentStage, "化简通分保分母 · 方程两边同乘公分母并验增根", !s.CounterExampleOn, "红墙隔离 ✓");
    }
}
