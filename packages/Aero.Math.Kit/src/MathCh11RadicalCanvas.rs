module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// G8B Chapter 11 (二次根式, Stage 11) 数形结合升级版（彻底消除空白卡与静态横条）
// 11.1★ 隐含符号探测器+双曲线对比 · 11.2 平方拼块+共轭面积差 · 11.3 直角三角形展开证 √2+√3>√5
public class MathCh11RadicalRenderer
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
            // 11.1 ★ Hard Gate: Number-line hidden-sign detector (a<0) + dual 2D curve y=-√(-a) vs wrong +√(-a)!
            s.DrawBackdrop(dc, w, h, "11.1 ★ 二次根式 · 隐含符号探测器（a·√(-1/a) = -√(-a)）");
            float gx = 20.0f; float gy = topY + 4.0f; float gw = w * 0.56f - 20.0f; float gh = panelH - 8.0f;
            MathGeomGfx.DrawCoordFrame(dc, gx, gy, gw, gh, -9.0f, 4.0f, -4.0f, 4.0f, 3.0f, 2.0f, "a", "y");
            float ix = MathGeomGfx.InnerX(gx); float iy = MathGeomGfx.InnerY(gy);
            float iw = MathGeomGfx.InnerW(gw); float ih = MathGeomGfx.InnerH(gh);

            // Red forbidden wall a >= 0
            float xZero = MathGeomGfx.MapX(ix, iw, -9.0f, 4.0f, 0.0f);
            dc.FillRect(xZero, iy, (ix + iw) - xZero, ih, ParseUtil.ParseColor("#20C8745B"));
            dc.DrawLine(xZero, iy, xZero, iy + ih, red, 1.8f);
            dc.DrawText("禁区 a≥0", xZero + 8.0f, iy + 8.0f, 64.0f, 15.0f, "Droid Sans Fallback", 9.6f, red);

            // True curve y = -sqrt(-a) (Q3 green) & wrong y = +sqrt(-a) (Q2 red dashed)
            int st = 24; int ii = 0;
            while (ii < st)
            {
                float a0 = -9.0f + 8.9f * ((float)ii / (float)st);
                float a1 = -9.0f + 8.9f * ((float)(ii + 1) / (float)st);
                float r0 = Math.Sqrtf(-a0); float r1 = Math.Sqrtf(-a1);
                dc.DrawLine(MathGeomGfx.MapX(ix, iw, -9.0f, 4.0f, a0), MathGeomGfx.MapY(iy, ih, -4.0f, 4.0f, -r0),
                            MathGeomGfx.MapX(ix, iw, -9.0f, 4.0f, a1), MathGeomGfx.MapY(iy, ih, -4.0f, 4.0f, -r1), teal, 2.5f);
                if (ii % 2 == 0)
                {
                    dc.DrawLine(MathGeomGfx.MapX(ix, iw, -9.0f, 4.0f, a0), MathGeomGfx.MapY(iy, ih, -4.0f, 4.0f, r0),
                                MathGeomGfx.MapX(ix, iw, -9.0f, 4.0f, a1), MathGeomGfx.MapY(iy, ih, -4.0f, 4.0f, r1), red, 1.8f);
                }
                ii = ii + 1;
            }
            // Live probe a
            float aNow = (s.HasCustomDrag && s.DragLocalX >= 0.0f)
                ? Math.Clampf(MathGeomGfx.UnmapX(ix, iw, -9.0f, 4.0f, s.DragLocalX), -8.5f, 3.5f)
                : (-9.0f + pose * 12.0f);
            if (!s.HasCustomDrag && Math.Absf(pose) < 0.01f) { aNow = -4.0f; }
            bool valid = aNow < -0.05f;
            float sxA = MathGeomGfx.MapX(ix, iw, -9.0f, 4.0f, aNow);
            MathPaperTheme.DrawDashedLine(dc, sxA, iy, sxA, iy + ih, valid ? amber : red, 1.4f, 4.0f);
            if (valid)
            {
                float val = -Math.Sqrtf(-aNow);
                MathGeomGfx.DrawEndpointDot(dc, sxA, MathGeomGfx.MapY(iy, ih, -4.0f, 4.0f, val), 5.0f, teal, true);
                MathGeomGfx.DrawEndpointDot(dc, sxA, MathGeomGfx.MapY(iy, ih, -4.0f, 4.0f, -val), 4.6f, red, false);
            }
            MathGeomGfx.DrawMiniCard(dc, w * 0.59f, topY + 6.0f, w * 0.37f, panelH - 12.0f, valid ? (s.CounterExampleOn ? red : teal) : red,
                valid ? "隐含符号探测器 (a < 0)" : "✘ 闯入禁区 a ≥ 0 无意义！",
                "• 当前 a = " + MathCoreClient.Fmt1(aNow) +
                (valid ? ("\n• 绿实线 -√(-a) = " + MathCoreClient.Fmt2(-Math.Sqrtf(-aNow)) + " ✓\n• 红虚线 +√(-a) = +" + MathCoreClient.Fmt2(Math.Sqrtf(-aNow)) + " ✘")
                       : "\n• -1/a 需 > 0 ⇒ 必然锁定 a < 0！") +
                "\n• 负因式入根号，负号必留外！");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 11, s.CurrentStage, "先定被开方数隐含符号 a<0 · 负因式入根留负号 -√(-a)", valid && !s.CounterExampleOn, valid ? "-√(-a) ✓" : "a≥0 禁区!");
            return;
        }

        if (s.SubMode == 1)
        {
            // 11.2 Non-blank! Case 0 = Perfect-square tile extractor (√12 -> 2√3); Case 1 = Conjugate area difference!
            s.DrawBackdrop(dc, w, h, s.CaseIndex == 1
                ? "11.2 二次根式乘除 · 共轭有理化面积差图 (√3+√2)(√3-√2)=3-2=1"
                : "11.2 二次根式乘除 · 完全平方提取拼块（√12 = 2√3）与非负门禁");
            if (s.CaseIndex == 0)
            {
                // 12 tiles arranged 2x2 x 3 -> visually pull out 2x2 square as factor 2!
                float shift = pose * 38.0f;
                float tx = 48.0f; float ty = topY + 34.0f; float ts = 28.0f;
                int g = 0;
                while (g < 3)
                {
                    float ox = tx + (float)g * (ts * 2.0f + 18.0f);
                    int r = 0;
                    while (r < 2)
                    {
                        int c = 0;
                        while (c < 2)
                        {
                            float bx = ox + (float)c * (ts + 2.0f);
                            float by = ty + (float)r * (ts + 2.0f) - (g == 0 ? shift * 0.25f : 0.0f);
                            dc.FillRoundedRect(bx, by, ts, ts, 4.0f, 4.0f, ParseUtil.ParseColor("#361D9CB5"));
                            dc.StrokeRoundedRect(bx, by, ts, ts, 4.0f, 4.0f, cyan, 1.3f);
                            c = c + 1;
                        }
                        r = r + 1;
                    }
                    g = g + 1;
                }
                dc.DrawText("3 组 2×2 平方块 → √(4 × 3) = 2√3 ✓", tx, ty + 84.0f, 260.0f, 18.0f, "Droid Sans Fallback", 11.4f, teal);
                MathGeomGfx.DrawMiniCard(dc, w * 0.54f, topY + 8.0f, w * 0.42f, panelH - 16.0f, s.CounterExampleOn ? red : teal,
                    "单项化简与非负前提",
                    "• √12 = √(2² × 3) = 2√3 ✓\n• 1/√2 = √2 / 2 ✓\n• ✘ 严禁 √(-2)·√(-3) = √6！\n  法则 √a·√b=√(ab) 必先 a≥0, b≥0\n（切「构型②」看共轭有理化面积图！）");
            }
            else
            {
                // Conjugate area difference: Big square (√3)²=3 minus inner (√2)²=2 = 1!
                float s3 = 112.0f; // represents √3
                float s2 = s3 * (1.4142f / 1.732f); // represents √2 (~91.4)
                float ox = 64.0f; float oy = topY + 26.0f;
                dc.FillRect(ox, oy, s3, s3, ParseUtil.ParseColor("#2E2AC784"));
                dc.StrokeRect(ox, oy, s3, s3, teal, 2.0f);
                dc.FillRect(ox, oy + (s3 - s2), s2, s2, MathPaperTheme.CardInsetBg());
                dc.StrokeRect(ox, oy + (s3 - s2), s2, s2, red, 1.8f);
                dc.DrawText("3", ox + s3 * 0.72f, oy + 6.0f, 20.0f, 16.0f, "Consolas", 11.0f, teal);
                dc.DrawText("(√2)²=2", ox + 16.0f, oy + s3 - s2 * 0.6f, 64.0f, 16.0f, "Droid Sans Fallback", 10.2f, red);
                dc.DrawText("剩余绿 L 形面积 = 3 - 2 = 1", ox, oy + s3 + 8.0f, 180.0f, 16.0f, "Droid Sans Fallback", 10.2f, teal);
                MathGeomGfx.DrawMiniCard(dc, w * 0.50f, topY + 8.0f, w * 0.46f, panelH - 16.0f, teal,
                    "共轭分母有理化（平方差消根）",
                    "• 面积差：(√3+√2)(√3-√2) = (√3)²-(√2)² = 1\n• 因此 1 / (√3 - √2)\n  = (√3 + √2) / [(√3-√2)(√3+√2)]\n  = √3 + √2 ✓");
            }
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 11, s.CurrentStage, "提尽平方因子 · 共轭平方差消根 ⇒ √3+√2", !s.CounterExampleOn, "√3 + √2 ✓");
            return;
        }

        // 11.3 Geometric right-triangle unfolding proof: √2 + √3 > √5!
        s.DrawBackdrop(dc, w, h, s.CaseIndex == 1
            ? "11.3 二次根式加减 · 同类二次根式色块合并（√8+√18 = 5√2）"
            : "11.3 二次根式加减 · 直角三角形展开证 √2 + √3 > √5");
        if (s.CaseIndex == 1)
        {
            float sx = 44.0f; float sy = topY + 26.0f; float unit = 36.0f;
            int i = 0;
            while (i < 5)
            {
                bool from18 = i >= 2;
                float bx = sx + (float)i * (unit + 4.0f);
                dc.FillRoundedRect(bx, sy, unit, 32.0f, 5.0f, 5.0f, from18 ? ParseUtil.ParseColor("#442AC784") : ParseUtil.ParseColor("#441D9CB5"));
                dc.StrokeRoundedRect(bx, sy, unit, 32.0f, 5.0f, 5.0f, from18 ? teal : cyan, 1.5f);
                dc.DrawText("√2", bx, sy + 7.0f, unit, 16.0f, "Droid Sans Fallback", 10.5f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
                i = i + 1;
            }
            dc.DrawText("√8 = 2个√2  +  √18 = 3个√2   ⇒   合并系数得 5√2 ✓", sx, sy + 48.0f, w - 88.0f, 20.0f, "Droid Sans Fallback", 12.0f, teal);
            dc.DrawText("✘ √2 与 √3 不是同类二次根式，不能再合并！", sx, sy + 82.0f, w - 88.0f, 20.0f, "Droid Sans Fallback", 11.4f, red);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 11, s.CurrentStage, "一化最简二找同类三合系数 · 禁将被开方数直接相加", true, "5√2 ✓");
            return;
        }

        // Right-triangle unfolding: C at origin, leg CA = √2 (left), leg CB = √3 (swings from 90° to 180° collinear!)
        float scale = 72.0f;
        float len2 = 1.4142f * scale;
        float len3 = 1.732f * scale;
        float len5 = 2.236f * scale;
        float cx0 = 166.0f; float cy0 = topY + panelH - 36.0f;
        float ax0 = cx0 - len2; float ay0 = cy0;
        // Swing angle from pi/2 (90° right angle) to 0 (180° collinear flat!)
        float ang = 1.570796f * (1.0f - pose);
        float bx0 = cx0 + Math.Cosf(ang) * len3;
        float by0 = cy0 - Math.Sinf(ang) * len3;

        // Reference hypotenuse √5 drawn along bottom starting at A(ax0, cy0)
        MathPaperTheme.DrawDashedLine(dc, ax0, cy0 + 18.0f, ax0 + len5, cy0 + 18.0f, red, 3.2f, 6.0f);
        dc.DrawText("斜边 √5 ≈ 2.236", ax0 + len5 * 0.25f, cy0 + 22.0f, 110.0f, 14.0f, "Droid Sans Fallback", 9.6f, red);

        // Unfolding legs √2 and √3
        dc.DrawLine(ax0, ay0, cx0, cy0, cyan, 3.5f);
        dc.DrawLine(cx0, cy0, bx0, by0, teal, 3.5f);
        if (pose < 0.08f) { MathGeomGfx.DrawRightAngleMark(dc, cx0, cy0, -1.0f, 0.0f, 0.0f, -1.0f, 10.0f, amber); }
        if (pose < 0.85f) { MathPaperTheme.DrawDashedLine(dc, ax0, ay0, bx0, by0, red, 1.8f, 5.0f); }
        MathGeomGfx.DrawEndpointDot(dc, cx0, cy0, 4.5f, amber, true);
        dc.DrawText("√2", (ax0 + cx0) * 0.5f - 10.0f, cy0 - 16.0f, 24.0f, 14.0f, "Droid Sans Fallback", 10.2f, cyan);
        dc.DrawText("√3", (cx0 + bx0) * 0.5f + 6.0f, (cy0 + by0) * 0.5f - 14.0f, 24.0f, 14.0f, "Droid Sans Fallback", 10.2f, teal);
        if (pose > 0.85f)
        {
            dc.DrawText("多出 0.91!", ax0 + len5 + 4.0f, cy0 + 14.0f, 76.0f, 14.0f, "Droid Sans Fallback", 9.6f, teal);
        }
        MathGeomGfx.DrawMiniCard(dc, w * 0.56f, topY + 8.0f, w * 0.40f, panelH - 16.0f, teal,
            "三角形不等式几何铁证",
            "• 构造直角边 √2 与 √3 ⇒ 斜边恰好 √(2+3)=√5\n• 拖动滑块把两条直角边展开拉直(90°→180°)\n• 肉眼秒证：√2 + √3 ≈ 3.146 > √5 ≈ 2.236\n• 彻底破除「√a + √b = √(a+b)」误区！");
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 11, s.CurrentStage, "直角边展开拉直证 √2 + √3 > √5（切构型②练同类合并）", pose > 0.85f, pose > 0.85f ? "拉直超长 ✓" : "拖动展开 90°→180°");
    }
}
