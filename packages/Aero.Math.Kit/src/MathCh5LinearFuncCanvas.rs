module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 5 (一次函数, Stage 5) 统一高精平面坐标系升级版（零微积分符号！）
// SubMode: 0=5.1(可拖扫线 y²=x), 1=5.2(连续 m 参数精确绘 y=(m-3)x+(m+1)), 2=5.3(平移对照+不过第四象限), 3=5.4(分段计费), 4=5.5★(双直线交点+解集阴影)
public class MathCh5LinearFuncRenderer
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

        if (s.SubMode == 4)
        {
            // 5.5 ★ Hard Gate: Unified 2-line Coordinate Plane, P(-1,2), x=-1 exact at pose=0.50!
            s.DrawBackdrop(dc, w, h, "5.5 ★ 一次函数与二元一次方程 · 双直线交点、扫线与解集射线");
            float gx = 20.0f; float gy = topY + 4.0f; float gw = w * 0.57f - 20.0f; float gh = panelH - 8.0f;
            MathGeomGfx.DrawCoordFrame(dc, gx, gy, gw, gh, -4.0f, 3.0f, -2.0f, 6.0f, 1.0f, 1.0f, "x", "y");
            float ix = MathGeomGfx.InnerX(gx); float iy = MathGeomGfx.InnerY(gy);
            float iw = MathGeomGfx.InnerW(gw); float ih = MathGeomGfx.InnerH(gh);

            float pSx = MathGeomGfx.MapX(ix, iw, -4.0f, 3.0f, -1.0f);
            float pSy = MathGeomGfx.MapY(iy, ih, -2.0f, 6.0f, 2.0f);
            float oy = MathGeomGfx.MapY(iy, ih, -2.0f, 6.0f, 0.0f);

            // Shaded region x < -1 where l1 > l2
            dc.FillRect(ix, iy, pSx - ix, ih, ParseUtil.ParseColor("#1A2AC784"));
            // Vertical divider x = -1
            MathPaperTheme.DrawDashedLine(dc, pSx, iy, pSx, iy + ih, amber, 1.8f, 6.0f);
            // l1: y1 = -x + 1
            dc.DrawLine(MathGeomGfx.MapX(ix, iw, -4.0f, 3.0f, -4.0f), MathGeomGfx.MapY(iy, ih, -2.0f, 6.0f, 5.0f),
                        MathGeomGfx.MapX(ix, iw, -4.0f, 3.0f, 3.0f), MathGeomGfx.MapY(iy, ih, -2.0f, 6.0f, -2.0f), teal, 2.5f);
            // l2: y2 = x + 3
            dc.DrawLine(MathGeomGfx.MapX(ix, iw, -4.0f, 3.0f, -4.0f), MathGeomGfx.MapY(iy, ih, -2.0f, 6.0f, -1.0f),
                        MathGeomGfx.MapX(ix, iw, -4.0f, 3.0f, 3.0f), MathGeomGfx.MapY(iy, ih, -2.0f, 6.0f, 6.0f), cyan, 2.5f);

            // Scan ruler exact at x = -1 when pose = 0.50, or pixel-locked when dragging plot
            float scanW = (s.HasCustomDrag && s.DragLocalX >= 0.0f)
                ? Math.Clampf(MathGeomGfx.UnmapX(ix, iw, -4.0f, 3.0f, s.DragLocalX), -4.0f, 3.0f)
                : (-3.5f + pose * 5.0f);
            float scanSx = MathGeomGfx.MapX(ix, iw, -4.0f, 3.0f, scanW);
            float y1 = -scanW + 1.0f; float y2 = scanW + 3.0f;
            bool leftSide = scanW < -1.02f;
            bool atCross = Math.Absf(scanW + 1.0f) <= 0.08f;
            dc.DrawLine(scanSx, iy, scanSx, iy + ih, atCross ? amber : (leftSide ? teal : red), 1.8f);
            MathGeomGfx.DrawEndpointDot(dc, scanSx, MathGeomGfx.MapY(iy, ih, -2.0f, 6.0f, Math.Clampf(y1, -2.0f, 6.0f)), 4.2f, teal, true);
            MathGeomGfx.DrawEndpointDot(dc, scanSx, MathGeomGfx.MapY(iy, ih, -2.0f, 6.0f, Math.Clampf(y2, -2.0f, 6.0f)), 4.2f, cyan, true);

            // Solution ray x < -1 on x-axis with hollow dot at (-1, 0)
            dc.DrawLine(ix, oy, pSx, oy, teal, 4.0f);
            MathGeomGfx.DrawEndpointDot(dc, pSx, oy, 4.8f, teal, false);
            MathGeomGfx.DrawEndpointDot(dc, pSx, pSy, 5.5f, amber, true);
            dc.DrawText("P(-1,2)", pSx + 6.0f, pSy - 16.0f, 56.0f, 14.0f, "Consolas", 9.8f, amber);
            dc.DrawText("解集 x < -1", ix + 6.0f, oy + 14.0f, 76.0f, 14.0f, "Droid Sans Fallback", 9.8f, teal);

            string rel = atCross ? "恰好交点 (y1 = y2 = 2 ✓)" : (leftSide ? "左侧 (y1 > y2 ✓)" : "右侧 (y1 < y2)");
            MathGeomGfx.DrawMiniCard(dc, w * 0.59f, topY + 6.0f, w * 0.37f, panelH - 12.0f, atCross ? amber : (leftSide ? teal : red),
                "数形结合判读仪表",
                "• l1: y = -x+1 (绿)  l2: y = x+3 (青)\n• 扫描尺 x = " + MathCoreClient.Fmt2(scanW) + "\n• 当前：" + rel +
                "\n• y1=" + MathCoreClient.Fmt2(y1) + "  y2=" + MathCoreClient.Fmt2(y2) +
                "\n• y1 > y2 投影至 x 轴 ⇒ x < -1\n（严禁错写纵坐标 y > 2！）");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 5, s.CurrentStage, "交点竖直分界 x=-1 · 上方直线投影 x 轴得 x < -1", leftSide && !s.CounterExampleOn, atCross ? "停在交点 (-1,2)!" : (leftSide ? "x < -1 ✓" : "向右扫过交点"));
            return;
        }

        if (s.SubMode == 1)
        {
            // 5.2 EXACT plotting of y = (m-3)x + (m+1) for continuous m in [-4, 4]!
            s.DrawBackdrop(dc, w, h, "5.2 一次函数的概念 · y = (m-3)x + (m+1) 连续参数与 k=0 退化警报");
            float gx = 20.0f; float gy = topY + 4.0f; float gw = w * 0.56f - 20.0f; float gh = panelH - 8.0f;
            MathGeomGfx.DrawCoordFrame(dc, gx, gy, gw, gh, -3.0f, 3.0f, -8.0f, 8.0f, 1.0f, 2.0f, "x", "y");
            float ix = MathGeomGfx.InnerX(gx); float iy = MathGeomGfx.InnerY(gy);
            float iw = MathGeomGfx.InnerW(gw); float ih = MathGeomGfx.InnerH(gh);

            float mT = MathGeomGfx.DragT(s, ix, ix + iw, pose);
            float mVal = s.CounterExampleOn ? 3.0f : (-4.0f + mT * 8.0f);
            if (!s.HasCustomDrag && !s.CounterExampleOn && Math.Absf(pose) < 0.01f) { mVal = -3.0f; } // default showcase m=-3 -> y=-6x-2
            float k = mVal - 3.0f;
            float b = mVal + 1.0f;
            bool degen = Math.Absf(k) < 0.12f;

            // Sample exact points inside viewport
            bool started = false; float prevX = 0.0f; float prevY = 0.0f;
            int st = 40; int i = 0;
            while (i <= st)
            {
                float wx = -3.0f + 6.0f * ((float)i / (float)st);
                float wy = k * wx + b;
                if (wy >= -8.0f && wy <= 8.0f)
                {
                    float sx = MathGeomGfx.MapX(ix, iw, -3.0f, 3.0f, wx);
                    float sy = MathGeomGfx.MapY(iy, ih, -8.0f, 8.0f, wy);
                    if (started) { dc.DrawLine(prevX, prevY, sx, sy, degen ? red : teal, 2.8f); }
                    prevX = sx; prevY = sy; started = true;
                }
                else { started = false; }
                i = i + 1;
            }
            if (b >= -8.0f && b <= 8.0f)
            {
                float bx0 = MathGeomGfx.MapX(ix, iw, -3.0f, 3.0f, 0.0f);
                float by0 = MathGeomGfx.MapY(iy, ih, -8.0f, 8.0f, b);
                MathGeomGfx.DrawEndpointDot(dc, bx0, by0, 5.0f, violet, true);
                dc.DrawText("(0," + MathCoreClient.Fmt1(b) + ")", bx0 + 8.0f, by0 - 6.0f, 56.0f, 14.0f, "Consolas", 9.6f, violet);
            }
            MathGeomGfx.DrawMiniCard(dc, w * 0.59f, topY + 6.0f, w * 0.37f, panelH - 12.0f, degen ? red : teal,
                degen ? "✘ 退化警报：k = 0 常值水平线" : "✓ 合法一次函数（不过原点）",
                "• 当前参数 m = " + MathCoreClient.Fmt1(mVal) +
                "\n• 斜率 k = m - 3 = " + MathCoreClient.Fmt1(k) +
                "\n• 截距 b = m + 1 = " + MathCoreClient.Fmt1(b) +
                "\n• m = -3 ⇒ y = -6x - 2（截距 -2！）" +
                "\n• m = +3 ⇒ y = 4（水平线，舍去！）");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 5, s.CurrentStage, "m²-8=1 且 m-3≠0 ⇒ 唯一解 m=-3（y=-6x-2 不过原点）", !degen, degen ? "k=0 水平线警报" : "m=" + MathCoreClient.Fmt1(mVal));
            return;
        }

        if (s.SubMode == 3)
        {
            // 5.4 Piecewise billing scaled coordinate plane with draggable usage x
            s.DrawBackdrop(dc, w, h, "5.4 用一次函数解决问题 · 分段计费拐点与反向延长截距 (0, -15)");
            float gx = 20.0f; float gy = topY + 4.0f; float gw = w * 0.57f - 20.0f; float gh = panelH - 8.0f;
            MathGeomGfx.DrawCoordFrame(dc, gx, gy, gw, gh, 0.0f, 24.0f, -20.0f, 80.0f, 5.0f, 20.0f, "x", "y");
            float ix = MathGeomGfx.InnerX(gx); float iy = MathGeomGfx.InnerY(gy);
            float iw = MathGeomGfx.InnerW(gw); float ih = MathGeomGfx.InnerH(gh);

            // Seg 1: (0,0)->(15,45)
            dc.DrawLine(MathGeomGfx.MapX(ix, iw, 0.0f, 24.0f, 0.0f), MathGeomGfx.MapY(iy, ih, -20.0f, 80.0f, 0.0f),
                        MathGeomGfx.MapX(ix, iw, 0.0f, 24.0f, 15.0f), MathGeomGfx.MapY(iy, ih, -20.0f, 80.0f, 45.0f), cyan, 2.5f);
            // Seg 2: (15,45)->(23,77) y=4x-15
            dc.DrawLine(MathGeomGfx.MapX(ix, iw, 0.0f, 24.0f, 15.0f), MathGeomGfx.MapY(iy, ih, -20.0f, 80.0f, 45.0f),
                        MathGeomGfx.MapX(ix, iw, 0.0f, 24.0f, 23.0f), MathGeomGfx.MapY(iy, ih, -20.0f, 80.0f, 77.0f), teal, 2.6f);
            // Dashed reverse extension to (0,-15)
            MathPaperTheme.DrawDashedLine(dc, MathGeomGfx.MapX(ix, iw, 0.0f, 24.0f, 0.0f), MathGeomGfx.MapY(iy, ih, -20.0f, 80.0f, -15.0f),
                                              MathGeomGfx.MapX(ix, iw, 0.0f, 24.0f, 15.0f), MathGeomGfx.MapY(iy, ih, -20.0f, 80.0f, 45.0f), amber, 1.5f, 5.0f);
            // Wrong proportional line y=4x (shows sudden cliff jump!)
            if (s.CounterExampleOn || s.AuxLineReveal)
            {
                MathPaperTheme.DrawDashedLine(dc, MathGeomGfx.MapX(ix, iw, 0.0f, 24.0f, 0.0f), MathGeomGfx.MapY(iy, ih, -20.0f, 80.0f, 0.0f),
                                                  MathGeomGfx.MapX(ix, iw, 0.0f, 24.0f, 20.0f), MathGeomGfx.MapY(iy, ih, -20.0f, 80.0f, 80.0f), red, 1.6f, 5.0f);
            }
            float xUse = (s.HasCustomDrag && s.DragLocalX >= 0.0f)
                ? Math.Clampf(MathGeomGfx.UnmapX(ix, iw, 0.0f, 24.0f, s.DragLocalX), 0.0f, 23.0f)
                : (2.0f + pose * 20.0f);
            float yUse = xUse <= 15.0f ? (3.0f * xUse) : (4.0f * xUse - 15.0f);
            float sxU = MathGeomGfx.MapX(ix, iw, 0.0f, 24.0f, xUse);
            float syU = MathGeomGfx.MapY(iy, ih, -20.0f, 80.0f, yUse);
            MathGeomGfx.DrawEndpointDot(dc, MathGeomGfx.MapX(ix, iw, 0.0f, 24.0f, 15.0f), MathGeomGfx.MapY(iy, ih, -20.0f, 80.0f, 45.0f), 4.5f, amber, true);
            MathGeomGfx.DrawEndpointDot(dc, sxU, syU, 5.2f, teal, true);
            MathGeomGfx.DrawMiniCard(dc, w * 0.59f, topY + 6.0f, w * 0.37f, panelH - 12.0f, teal,
                "阶梯水费实时比对",
                "• 当前用水量 x = " + MathCoreClient.Fmt1(xUse) + " m³\n• 正确费用 y = " + MathCoreClient.Fmt1(yUse) + " 元\n• 第 1 段(0≤x≤15)：y = 3x\n• 第 2 段(x>15)：y = 4x - 15\n• 误用 y=4x 会虚高 15 元（红虚线）！");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 5, s.CurrentStage, "第二段反向延长交 (0,-15) 不过原点 · y=4x-15", !s.CounterExampleOn, "分段建模 ✓");
            return;
        }

        if (s.SubMode == 2)
        {
            // 5.3 Preview (Workbench uses MathInteractiveGraphRenderer with live drag)
            s.DrawBackdrop(dc, w, h, "5.3 一次函数图象与性质 · 左右平移与不过第四象限(b ≥ 0)");
            float gx = 20.0f; float gy = topY + 4.0f; float gw = w * 0.56f - 20.0f; float gh = panelH - 8.0f;
            MathGeomGfx.DrawCoordFrame(dc, gx, gy, gw, gh, -3.0f, 4.0f, -3.0f, 6.0f, 1.0f, 2.0f, "x", "y");
            float ix = MathGeomGfx.InnerX(gx); float iy = MathGeomGfx.InnerY(gy);
            float iw = MathGeomGfx.InnerW(gw); float ih = MathGeomGfx.InnerH(gh);
            float hShift = pose * 2.0f; float vShift = pose * 1.0f;
            // Ghost original y=-2x+3
            MathPaperTheme.DrawDashedLine(dc, MathGeomGfx.MapX(ix, iw, -3.0f, 4.0f, -1.5f), MathGeomGfx.MapY(iy, ih, -3.0f, 6.0f, 6.0f),
                                              MathGeomGfx.MapX(ix, iw, -3.0f, 4.0f, 3.0f), MathGeomGfx.MapY(iy, ih, -3.0f, 6.0f, -3.0f), muted, 1.8f, 5.0f);
            // Shifted y=-2(x-hShift)+3-vShift -> at pose=1 gives y=-2x+6!
            float bNow = 3.0f + 2.0f * hShift - vShift;
            dc.DrawLine(MathGeomGfx.MapX(ix, iw, -3.0f, 4.0f, (bNow - 6.0f) * 0.5f), MathGeomGfx.MapY(iy, ih, -3.0f, 6.0f, 6.0f),
                        MathGeomGfx.MapX(ix, iw, -3.0f, 4.0f, Math.Minf(4.0f, (bNow + 3.0f) * 0.5f)), MathGeomGfx.MapY(iy, ih, -3.0f, 6.0f, -2.0f * Math.Minf(4.0f, (bNow + 3.0f) * 0.5f) + bNow), teal, 2.6f);
            MathGeomGfx.DrawMiniCard(dc, w * 0.59f, topY + 6.0f, w * 0.37f, panelH - 12.0f, teal,
                "平移与象限法则",
                "• 原直线：y = -2x + 3（虚线）\n• 右移 " + MathCoreClient.Fmt1(hShift) + "、下移 " + MathCoreClient.Fmt1(vShift) +
                "\n• 新直线：y = -2x + " + MathCoreClient.Fmt1(bNow) +
                "\n• 不过第四象限要求 k>0 且 b ≥ 0（含 b=0！）");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 5, s.CurrentStage, "括号内左加右减 · b = 0 过原点仍不过第四象限", !s.CounterExampleOn, "y=-2x+" + MathCoreClient.Fmt1(bNow));
            return;
        }

        // SubMode 0: 5.1 Draggable vertical scan line on y²=x (or y=x²) + domain intersection ray
        s.DrawBackdrop(dc, w, h, "5.1 变量与函数 · 可拖竖直扫线单值检验与定义域数轴挖空");
        float gxL = 20.0f; float gyL = topY + 4.0f; float gwL = w * 0.48f - 20.0f; float ghL = panelH - 8.0f;
        bool testFunc = s.CaseIndex == 1;
        MathGeomGfx.DrawCoordFrame(dc, gxL, gyL, gwL, ghL, -2.0f, 5.0f, -3.0f, 3.0f, 1.0f, 1.0f, "x", "y");
        float ixL = MathGeomGfx.InnerX(gxL); float iyL = MathGeomGfx.InnerY(gyL);
        float iwL = MathGeomGfx.InnerW(gwL); float ihL = MathGeomGfx.InnerH(ghL);
        int st0 = 28; int ii = 0;
        if (!testFunc)
        {
            while (ii < st0)
            {
                float t0 = -2.2f + 4.4f * ((float)ii / (float)st0);
                float t1 = -2.2f + 4.4f * ((float)(ii + 1) / (float)st0);
                dc.DrawLine(MathGeomGfx.MapX(ixL, iwL, -2.0f, 5.0f, t0 * t0), MathGeomGfx.MapY(iyL, ihL, -3.0f, 3.0f, t0),
                            MathGeomGfx.MapX(ixL, iwL, -2.0f, 5.0f, t1 * t1), MathGeomGfx.MapY(iyL, ihL, -3.0f, 3.0f, t1), violet, 2.2f);
                ii = ii + 1;
            }
        }
        else
        {
            while (ii < st0)
            {
                float x0 = -1.7f + 3.4f * ((float)ii / (float)st0);
                float x1 = -1.7f + 3.4f * ((float)(ii + 1) / (float)st0);
                dc.DrawLine(MathGeomGfx.MapX(ixL, iwL, -2.0f, 5.0f, x0), MathGeomGfx.MapY(iyL, ihL, -3.0f, 3.0f, x0 * x0),
                            MathGeomGfx.MapX(ixL, iwL, -2.0f, 5.0f, x1), MathGeomGfx.MapY(iyL, ihL, -3.0f, 3.0f, x1 * x1), teal, 2.2f);
                ii = ii + 1;
            }
        }
        float scanX5 = (s.HasCustomDrag && s.DragLocalX >= 0.0f)
            ? Math.Clampf(MathGeomGfx.UnmapX(ixL, iwL, -2.0f, 5.0f, s.DragLocalX), -2.0f, 5.0f)
            : (-1.0f + pose * 5.2f);
        scanX5 = (float)((int)(scanX5 * 100.0f + (scanX5 < 0.0f ? -0.5f : 0.5f))) / 100.0f;
        float scSx = MathGeomGfx.MapX(ixL, iwL, -2.0f, 5.0f, scanX5);
        int hits = testFunc ? 1 : (scanX5 > 0.0f ? 2 : (scanX5 == 0.0f ? 1 : 0));
        bool outside = testFunc && scanX5 * scanX5 > 3.0f;
        uint hCol = hits == 2 ? red : teal;
        dc.DrawLine(scSx, iyL, scSx, iyL + ihL, hCol, 1.8f);
        if (!testFunc && scanX5 > 0.0f)
        {
            float hy = Math.Sqrtf(scanX5);
            if (hy <= 2.95f)
            {
                MathGeomGfx.DrawEndpointDot(dc, scSx, MathGeomGfx.MapY(iyL, ihL, -3.0f, 3.0f, hy), 4.5f, red, true);
                MathGeomGfx.DrawEndpointDot(dc, scSx, MathGeomGfx.MapY(iyL, ihL, -3.0f, 3.0f, -hy), 4.5f, red, true);
            }
        }
        else if (hits == 1 && !outside)
        {
            MathGeomGfx.DrawEndpointDot(dc, scSx, MathGeomGfx.MapY(iyL, ihL, -3.0f, 3.0f, scanX5 * scanX5), 4.5f, teal, true);
        }

        // Right zone: Domain number line [-2, +inf) \ {1}
        float rxR = w * 0.50f; float rwR = w - rxR - 20.0f;
        MathGeomGfx.DrawMiniCard(dc, rxR, topY + 4.0f, rwR, panelH - 8.0f, hits == 2 ? red : teal,
            (testFunc ? "y = x² (是函数)" : "y² = x (非函数)") + " · 交点数=" + hits,
            "• 扫线 x = " + MathCoreClient.Fmt2(scanX5) + (outside ? "（交点在图窗上方）" : "（左右拖动扫线）") + "\n• 复合定义域：√(x+2) / (x-1)\n  x ≥ -2（实心）且 x ≠ 1（空心洞）");
        float ryN = topY + panelH - 42.0f; float nl = rxR + 22.0f; float nr = rxR + rwR - 22.0f;
        float nu = (nr - nl) / 6.0f; float z0 = nl + 2.5f * nu;
        dc.DrawLine(nl, ryN, nr, ryN, ink, 1.5f);
        dc.DrawLine(z0 - 2.0f * nu, ryN, nr - 4.0f, ryN, teal, 4.0f);
        MathGeomGfx.DrawEndpointDot(dc, z0 - 2.0f * nu, ryN, 5.0f, teal, true);
        MathGeomGfx.DrawEndpointDot(dc, z0 + 1.0f * nu, ryN, 5.5f, red, false);
        dc.DrawText("-2(含)", z0 - 2.0f * nu - 18.0f, ryN + 9.0f, 44.0f, 14.0f, "Droid Sans Fallback", 9.6f, teal);
        dc.DrawText("1(挖空)", z0 + 1.0f * nu - 16.0f, ryN - 22.0f, 52.0f, 14.0f, "Droid Sans Fallback", 9.6f, red);
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 5, s.CurrentStage, "竖直扫线至多 1 交点才是函数 · 定义域 x ≥ -2 且 x ≠ 1", !s.CounterExampleOn, hits == 2 ? "2交点→非函数" : "单值检验 ✓");
    }
}
