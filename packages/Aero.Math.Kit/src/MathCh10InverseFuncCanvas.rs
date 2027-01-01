module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// G8B Chapter 10 (反比例函数, Stage 10) 高精坐标系升级版（零微积分符号！）
// 10.1 xy=k 与 k=0 红警 · 10.2★ 跨象限鸿沟 + 矩形|k|/△|k|/2 + 四区间空心解集射线 · 10.3 第一象限压强曲线 + 2D 接触块联动
public class MathCh10InverseFuncRenderer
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
            s.DrawBackdrop(dc, w, h, "10.1 反比例函数 · 三种等价形态与 k ≠ 0 门禁");
            MathGeomGfx.DrawMiniCard(dc, 24.0f, topY + 12.0f, (w - 64.0f) * 0.48f, panelH - 24.0f, cyan,
                "乘积恒定表（p · S = 600）",
                "S(m²):  0.2   |   0.4   |   0.5   |   1.0\np(Pa): 3000   |  1500   |  1200   |   600\np · S:  600   |   600   |   600   |   600 ✓\n\n定义域禁区：x ≠ 0 且 y ≠ 0");
            MathGeomGfx.DrawMiniCard(dc, 24.0f + (w - 64.0f) * 0.48f + 16.0f, topY + 12.0f, (w - 64.0f) * 0.48f, panelH - 24.0f, s.CounterExampleOn ? red : teal,
                "含参双门槛（防 k = 0 退化）",
                "y = (m-2)x^(|m|-3) 为反比例函数：\n1. 指数门槛：|m| - 3 = -1 ⇒ m = ±2\n2. 系数门槛：m - 2 ≠ 0 ⇒ m ≠ 2\n3. 唯一解：m = -2 ✓");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 10, s.CurrentStage, "xy=k(k≠0) · 指数=-1 且系数非零 ⇒ m=-2", !s.CounterExampleOn, "反比例定义 ✓");
            return;
        }

        if (s.SubMode == 2)
        {
            // 10.3 First-Quadrant p = 600/S coupled to live 2D contact-area block & pressure column!
            s.DrawBackdrop(dc, w, h, "10.3 用反比例函数解决问题 · 第一象限 p=600/S 与压强指示器");
            float gx = 20.0f; float gy = topY + 4.0f; float gw = w * 0.50f - 20.0f; float gh = panelH - 8.0f;
            MathGeomGfx.DrawCoordFrame(dc, gx, gy, gw, gh, 0.0f, 1.2f, 0.0f, 3000.0f, 0.4f, 1000.0f, "S", "p");
            float ix = MathGeomGfx.InnerX(gx); float iy = MathGeomGfx.InnerY(gy);
            float iw = MathGeomGfx.InnerW(gw); float ih = MathGeomGfx.InnerH(gh);

            int st = 24; int idx = 0;
            while (idx < st)
            {
                float s0 = 0.22f + 0.96f * ((float)idx / (float)st);
                float s1 = 0.22f + 0.96f * ((float)(idx + 1) / (float)st);
                dc.DrawLine(MathGeomGfx.MapX(ix, iw, 0.0f, 1.2f, s0), MathGeomGfx.MapY(iy, ih, 0.0f, 3000.0f, 600.0f / s0),
                            MathGeomGfx.MapX(ix, iw, 0.0f, 1.2f, s1), MathGeomGfx.MapY(iy, ih, 0.0f, 3000.0f, 600.0f / s1), cyan, 2.5f);
                idx = idx + 1;
            }
            // Threshold p = 1500 Pa at S = 0.4 m²
            float ySafe = MathGeomGfx.MapY(iy, ih, 0.0f, 3000.0f, 1500.0f);
            float xSafe = MathGeomGfx.MapX(ix, iw, 0.0f, 1.2f, 0.4f);
            MathPaperTheme.DrawDashedLine(dc, ix, ySafe, ix + iw, ySafe, red, 1.5f, 5.0f);
            dc.DrawLine(xSafe, MathGeomGfx.MapY(iy, ih, 0.0f, 3000.0f, 0.0f), ix + iw, MathGeomGfx.MapY(iy, ih, 0.0f, 3000.0f, 0.0f), teal, 4.0f);

            float sNow = (s.HasCustomDrag && s.DragLocalX >= 0.0f)
                ? Math.Clampf(MathGeomGfx.UnmapX(ix, iw, 0.0f, 1.2f, s.DragLocalX), 0.15f, 1.15f)
                : (0.22f + pose * 0.94f);
            float pNow = 600.0f / sNow;
            bool safe = pNow <= 1500.5f;
            float sxN = MathGeomGfx.MapX(ix, iw, 0.0f, 1.2f, sNow);
            float syN = MathGeomGfx.MapY(iy, ih, 0.0f, 3000.0f, Math.Clampf(pNow, 0.0f, 3000.0f));
            MathGeomGfx.DrawEndpointDot(dc, sxN, syN, 5.2f, safe ? teal : red, true);

            // Right side: Interactive 2D contact-area block + pressure gauge column!
            float rx = w * 0.52f; float rw = w * 0.44f;
            MathGeomGfx.DrawMiniCard(dc, rx, topY + 6.0f, rw, panelH - 12.0f, safe ? teal : red,
                safe ? "✓ 安全区：p ≤ 1500 Pa" : "✘ 超压红警：面积过小！",
                "S = " + MathCoreClient.Fmt2(sNow) + " m²   |   p = " + (int)(pNow + 0.5f) + " Pa\n压力恒定 F = 600 N");
            // Block on ground
            float gY = topY + panelH - 30.0f;
            float blkW = 24.0f + sNow * 100.0f;
            float blkCx = rx + rw * 0.34f;
            dc.DrawLine(rx + 18.0f, gY, rx + rw * 0.68f, gY, ink, 2.0f);
            dc.FillRoundedRect(blkCx - blkW * 0.5f, gY - 40.0f, blkW, 40.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#301D9CB5"));
            dc.StrokeRoundedRect(blkCx - blkW * 0.5f, gY - 40.0f, blkW, 40.0f, 4.0f, 4.0f, safe ? teal : red, 1.8f);
            dc.DrawText("接触面 S", blkCx - 28.0f, gY + 5.0f, 60.0f, 14.0f, "Droid Sans Fallback", 9.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
            // Pressure gauge vertical bar
            float colX = rx + rw - 54.0f; float colH = panelH - 96.0f; float fillH = colH * Math.Clampf(pNow / 3000.0f, 0.05f, 1.0f);
            dc.StrokeRect(colX, gY - colH, 24.0f, colH, muted, 1.2f);
            dc.FillRect(colX + 2.0f, gY - fillH, 20.0f, fillH, safe ? teal : red);
            dc.DrawLine(colX - 4.0f, gY - colH * 0.5f, colX + 28.0f, gY - colH * 0.5f, red, 1.4f);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 10, s.CurrentStage, "第一象限 S>0 单调递减 · 压强安全界 S ≥ 0.4 m²", safe, safe ? "安全 S≥0.4 ✓" : "超压警报!");
            return;
        }

        // 10.2 ★ Hard Gate: y=-6/x & y=-x+1 four-interval bands, hollow endpoints at -2, 0, 3, and |k| vs |k|/2 area!
        s.DrawBackdrop(dc, w, h, "10.2 ★ 反比例函数 · 跨象限鸿沟、|k|/2 面积与含 y 轴四区间不等式");
        float gx2 = 20.0f; float gy2 = topY + 4.0f; float gw2 = w * 0.57f - 20.0f; float gh2 = panelH - 8.0f;
        MathGeomGfx.DrawCoordFrame(dc, gx2, gy2, gw2, gh2, -5.0f, 5.0f, -5.0f, 5.0f, 1.0f, 2.0f, "x", "y");
        float ix2 = MathGeomGfx.InnerX(gx2); float iy2 = MathGeomGfx.InnerY(gy2);
        float iw2 = MathGeomGfx.InnerW(gw2); float ih2 = MathGeomGfx.InnerH(gh2);

        float xN2 = MathGeomGfx.MapX(ix2, iw2, -5.0f, 5.0f, -2.0f);
        float x0 = MathGeomGfx.MapX(ix2, iw2, -5.0f, 5.0f, 0.0f);
        float xP3 = MathGeomGfx.MapX(ix2, iw2, -5.0f, 5.0f, 3.0f);
        float oy2 = MathGeomGfx.MapY(iy2, ih2, -5.0f, 5.0f, 0.0f);

        // Four-interval shaded bands (winning: x<-2 and 0<x<3 where -6/x > -x+1)
        dc.FillRect(ix2, iy2, xN2 - ix2, ih2, ParseUtil.ParseColor("#182AC784"));
        dc.FillRect(x0, iy2, xP3 - x0, ih2, ParseUtil.ParseColor("#182AC784"));
        MathPaperTheme.DrawDashedLine(dc, xN2, iy2, xN2, iy2 + ih2, muted, 1.2f, 4.0f);
        dc.DrawLine(x0, iy2, x0, iy2 + ih2, red, 1.8f); // x=0 asymptote split!
        MathPaperTheme.DrawDashedLine(dc, xP3, iy2, xP3, iy2 + ih2, muted, 1.2f, 4.0f);

        // Hyperbola y = -6/x
        int br = 0;
        while (br < 2)
        {
            float xs = br == 0 ? -5.0f : 1.2f; float xe = br == 0 ? -1.2f : 5.0f;
            int sg = 18; int ii = 0;
            while (ii < sg)
            {
                float a0 = xs + (xe - xs) * ((float)ii / (float)sg);
                float a1 = xs + (xe - xs) * ((float)(ii + 1) / (float)sg);
                dc.DrawLine(MathGeomGfx.MapX(ix2, iw2, -5.0f, 5.0f, a0), MathGeomGfx.MapY(iy2, ih2, -5.0f, 5.0f, -6.0f / a0),
                            MathGeomGfx.MapX(ix2, iw2, -5.0f, 5.0f, a1), MathGeomGfx.MapY(iy2, ih2, -5.0f, 5.0f, -6.0f / a1), cyan, 2.4f);
                ii = ii + 1;
            }
            br = br + 1;
        }
        // Line y = -x + 1
        dc.DrawLine(MathGeomGfx.MapX(ix2, iw2, -5.0f, 5.0f, -4.0f), MathGeomGfx.MapY(iy2, ih2, -5.0f, 5.0f, 5.0f),
                    MathGeomGfx.MapX(ix2, iw2, -5.0f, 5.0f, 5.0f), MathGeomGfx.MapY(iy2, ih2, -5.0f, 5.0f, -4.0f), amber, 2.1f);

        // Area toggle: Case 0 = Rectangle |k|=6, Case 1 = Triangle |k|/2=3
        float pAx = MathGeomGfx.MapX(ix2, iw2, -5.0f, 5.0f, -2.0f);
        float pAy = MathGeomGfx.MapY(iy2, ih2, -5.0f, 5.0f, 3.0f);
        if (s.CaseIndex == 0)
        {
            dc.FillRect(pAx, pAy, x0 - pAx, oy2 - pAy, ParseUtil.ParseColor("#269654E8"));
            dc.StrokeRect(pAx, pAy, x0 - pAx, oy2 - pAy, violet, 1.5f);
        }
        else
        {
            MathGeomGfx.DrawTri(dc, x0, oy2, pAx, oy2, pAx, pAy, ParseUtil.ParseColor("#2C2AC784"), teal, 1.8f);
        }
        // Solution rays on x-axis with HOLLOW open circles at x = -2, 0, 3!
        dc.DrawLine(ix2, oy2, xN2, oy2, teal, 3.8f);
        dc.DrawLine(x0, oy2, xP3, oy2, teal, 3.8f);
        MathGeomGfx.DrawEndpointDot(dc, xN2, oy2, 4.6f, teal, false);
        MathGeomGfx.DrawEndpointDot(dc, x0, oy2, 4.6f, red, false);
        MathGeomGfx.DrawEndpointDot(dc, xP3, oy2, 4.6f, teal, false);

        // Scan line x = c
        float scanW = (s.HasCustomDrag && s.DragLocalX >= 0.0f)
            ? Math.Clampf(MathGeomGfx.UnmapX(ix2, iw2, -5.0f, 5.0f, s.DragLocalX), -4.8f, 4.8f)
            : (-4.5f + pose * 9.0f);
        if (Math.Absf(scanW) > 0.25f)
        {
            float sX = MathGeomGfx.MapX(ix2, iw2, -5.0f, 5.0f, scanW);
            MathPaperTheme.DrawDashedLine(dc, sX, iy2, sX, iy2 + ih2, violet, 1.4f, 4.0f);
        }
        MathGeomGfx.DrawMiniCard(dc, w * 0.59f, topY + 6.0f, w * 0.37f, panelH - 12.0f, cyan,
            "反比例三大防坑",
            "1. 跨象限禁混谈单调：\n   A(-2,3) > B(3,-2)\n2. 面积守恒（切构型对照）：\n   " + (s.CaseIndex == 0 ? "矩形 = |k| = 6" : "S△OAx = |k|/2 = 3") +
            "\n3. 四区间不等式(必含红线 x=0)：\n   x < -2 或 0 < x < 3\n   （x=-2, 0, 3 均为空心圈！）");
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 10, s.CurrentStage, "每个象限内单调 · S△=|k|/2 · 四区间必含 x=0 空心断界", !s.CounterExampleOn, "四区间解集 ✓");
    }
}
