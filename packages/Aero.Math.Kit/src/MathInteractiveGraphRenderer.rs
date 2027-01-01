module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// 纯白网格笛卡尔坐标系发光函数渲染器（支持二次函数顶点式、一次函数、反比例函数双曲线）
public class MathInteractiveGraphRenderer
{
    public static float ComputeScale(float w, float h)
    {
        float sx = (w - 64.0f) / 8.8f;
        float sy = (h - 68.0f) / 9.4f;
        return sx < sy ? sx : sy;
    }

    public static float OriginX(float x, float w, float scale) { return x + w * 0.45f; }
    public static float OriginY(float y, float h, float scale) { return y + h * 0.625f; }

    public static void DrawGlowingDot(DrawingContext dc, float cx, float cy, float r, uint core, uint halo)
    {
        dc.FillEllipse(cx, cy, r * 2.1f, r * 2.1f, halo);
        dc.FillEllipse(cx, cy, r + 1.5f, r + 1.5f, ParseUtil.ParseColor("#AAFFFFFF"));
        dc.FillEllipse(cx, cy, r, r, core);
        dc.FillEllipse(cx - r * 0.25f, cy - r * 0.25f, r * 0.28f, r * 0.24f, ParseUtil.ParseColor("#BBFFFFFF"));
    }

    private static void DrawAxisArrow(DrawingContext dc, float x, float y, bool vertical, uint col)
    {
        if (vertical)
        {
            dc.DrawLine(x, y, x - 5.5f, y + 10.0f, col, 1.6f);
            dc.DrawLine(x, y, x + 5.5f, y + 10.0f, col, 1.6f);
        }
        else
        {
            dc.DrawLine(x, y, x - 10.0f, y - 5.5f, col, 1.6f);
            dc.DrawLine(x, y, x - 10.0f, y + 5.5f, col, 1.6f);
        }
    }

    public static void RenderGraph(DrawingContext dc, MathDiagramStage c, float x, float y, float w, float h)
    {
        MathPaperTheme.DrawShadowCard(dc, x, y, w, h, 14.0f, MathPaperTheme.GraphBg(), MathPaperTheme.CardBorder());
        float scale = ComputeScale(w, h);
        float ox = OriginX(x, w, scale);
        float oy = OriginY(y, h, scale);
        uint gridCol = MathPaperTheme.GridLine();
        uint axisCol = MathPaperTheme.AxisInk();
        uint muted = MathPaperTheme.Muted();
        uint ink = MathPaperTheme.Ink();

        dc.PushClip(x + 2.0f, y + 2.0f, w - 4.0f, h - 4.0f);

        int gx = -6;
        while (gx <= 6)
        {
            float px = ox + (float)gx * scale;
            if (px > x + 10.0f && px < x + w - 10.0f) { dc.DrawLine(px, y + 14.0f, px, y + h - 14.0f, gridCol, 1.0f); }
            gx = gx + 1;
        }
        int gy = -5;
        while (gy <= 7)
        {
            float py = oy - (float)gy * scale;
            if (py > y + 14.0f && py < y + h - 14.0f) { dc.DrawLine(x + 14.0f, py, x + w - 14.0f, py, gridCol, 1.0f); }
            gy = gy + 1;
        }

        float xAxisL = ox - 4.0f * scale; if (xAxisL < x + 18.0f) { xAxisL = x + 18.0f; }
        float xAxisR = ox + 5.15f * scale; if (xAxisR > x + w - 18.0f) { xAxisR = x + w - 18.0f; }
        float yAxisT = oy - 5.55f * scale; if (yAxisT < y + 22.0f) { yAxisT = y + 22.0f; }
        float yAxisB = oy + 3.85f * scale; if (yAxisB > y + h - 18.0f) { yAxisB = y + h - 18.0f; }

        dc.DrawLine(xAxisL, oy, xAxisR, oy, axisCol, 1.55f);
        DrawAxisArrow(dc, xAxisR, oy, false, axisCol);
        dc.DrawLine(ox, yAxisB, ox, yAxisT, axisCol, 1.55f);
        DrawAxisArrow(dc, ox, yAxisT, true, axisCol);
        dc.DrawText("x", xAxisR - 14.0f, oy - 24.0f, 18.0f, 18.0f, "Consolas", 14.5f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
        dc.DrawText("y", ox + 11.0f, yAxisT - 4.0f, 18.0f, 18.0f, "Consolas", 14.5f, ink, HorizontalAlignment.Left, VerticalAlignment.Top);

        int tx = -3;
        while (tx <= 4)
        {
            float px = ox + (float)tx * scale;
            if (tx != 0 && px > xAxisL + 8.0f && px < xAxisR - 14.0f)
            {
                dc.DrawLine(px, oy - 4.0f, px, oy + 4.0f, axisCol, 1.2f);
                dc.DrawText("" + tx, px - 14.0f, oy + 9.0f, 28.0f, 16.0f, "Consolas", 11.4f, muted, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            tx = tx + 1;
        }
        int ty = -3;
        while (ty <= 5)
        {
            float py = oy - (float)ty * scale;
            if (ty != 0 && py > yAxisT + 14.0f && py < yAxisB - 8.0f)
            {
                dc.DrawLine(ox - 4.0f, py, ox + 4.0f, py, axisCol, 1.2f);
                dc.DrawText("" + ty, ox - 30.0f, py - 8.0f, 22.0f, 16.0f, "Consolas", 11.4f, muted, HorizontalAlignment.Right, VerticalAlignment.Top);
            }
            ty = ty + 1;
        }
        dc.DrawText("0", ox - 18.0f, oy + 7.0f, 14.0f, 16.0f, "Consolas", 11.0f, muted, HorizontalAlignment.Right, VerticalAlignment.Top);

        uint curveCol = MathPaperTheme.Cyan();
        uint curveGlow1 = ParseUtil.ParseColor("#2024B5D8");
        uint curveGlow2 = ParseUtil.ParseColor("#4224B5D8");
        int fn = c.FuncKind(); // 0=Quadratic, 1=Linear, 2=Inverse
        float a = c.ParamA; float hv = c.ParamH; float kv = c.ParamK; float x0 = c.TangentX;

        if (fn == 2)
        {
            if (Math.Absf(a) < 0.05f)
            {
                // k = 0 非法态：禁止静默替换成 0.5/x
                dc.FillRoundedRect(x + w * 0.16f, y + h * 0.36f, w * 0.68f, 68.0f, 12.0f, 12.0f, MathPaperTheme.CoralBg());
                dc.StrokeRoundedRect(x + w * 0.16f, y + h * 0.36f, w * 0.68f, 68.0f, 12.0f, 12.0f, MathPaperTheme.CoralBorder(), 1.6f);
                dc.DrawText("⚠  k = 0 不是反比例函数！", x + w * 0.18f, y + h * 0.36f + 12.0f, w * 0.64f, 22.0f, "Droid Sans Fallback", 14.0f, MathPaperTheme.CoralText(), HorizontalAlignment.Center, VerticalAlignment.Top);
                dc.DrawText("定义要求比例系数 k ≠ 0（请拖动右侧 k 滑块离开 0）", x + w * 0.18f, y + h * 0.36f + 38.0f, w * 0.64f, 18.0f, "Droid Sans Fallback", 11.4f, MathPaperTheme.InkSoft(), HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else
            {
                float safeK = a;
                int branch = 0;
                while (branch < 2)
                {
                    float xs = branch == 0 ? -4.4f : 0.16f;
                    float xe = branch == 0 ? -0.16f : 5.1f;
                    int segs = 48; int i = 0;
                    while (i < segs)
                    {
                        float wx0 = xs + (xe - xs) * ((float)i / (float)segs);
                        float wx1 = xs + (xe - xs) * ((float)(i + 1) / (float)segs);
                        float wy0 = safeK / wx0; float wy1 = safeK / wx1;
                        if (Math.Absf(wy0) < 7.5f && Math.Absf(wy1) < 7.5f)
                        {
                            float sx0 = ox + wx0 * scale; float sy0 = oy - wy0 * scale;
                            float sx1 = ox + wx1 * scale; float sy1 = oy - wy1 * scale;
                            dc.DrawLine(sx0, sy0, sx1, sy1, curveGlow1, 9.0f);
                            dc.DrawLine(sx0, sy0, sx1, sy1, curveGlow2, 4.8f);
                            dc.DrawLine(sx0, sy0, sx1, sy1, curveCol, 2.7f);
                        }
                        i = i + 1;
                    }
                    branch = branch + 1;
                }
                float pxW = Math.Absf(x0) < 0.25f ? 0.5f : x0;
                float pyW = safeK / pxW;
                float rx = pxW >= 0.0f ? ox : (ox + pxW * scale);
                float ry = pyW >= 0.0f ? (oy - pyW * scale) : oy;
                dc.FillRect(rx, ry, Math.Absf(pxW * scale), Math.Absf(pyW * scale), ParseUtil.ParseColor("#1E2AC784"));
                dc.StrokeRect(rx, ry, Math.Absf(pxW * scale), Math.Absf(pyW * scale), ParseUtil.ParseColor("#882AC784"), 1.25f);
                dc.DrawText("面积 |k|=" + MathCoreClient.Fmt1(Math.Absf(safeK)), rx + 6.0f, ry + 6.0f, 92.0f, 18.0f, "Droid Sans Fallback", 10.8f, ParseUtil.ParseColor("#FF146444"), HorizontalAlignment.Left, VerticalAlignment.Top);
            }
        }
        else
        {
            float xs = -4.2f; float xe = 5.0f;
            int segs = 104; int i = 0;
            while (i < segs)
            {
                float wx0 = xs + (xe - xs) * ((float)i / (float)segs);
                float wx1 = xs + (xe - xs) * ((float)(i + 1) / (float)segs);
                float wy0 = c.EvalF(wx0); float wy1 = c.EvalF(wx1);
                if (wy0 > -5.5f && wy0 < 7.2f && wy1 > -5.5f && wy1 < 7.2f)
                {
                    float sx0 = ox + wx0 * scale; float sy0 = oy - wy0 * scale;
                    float sx1 = ox + wx1 * scale; float sy1 = oy - wy1 * scale;
                    dc.DrawLine(sx0, sy0, sx1, sy1, curveGlow1, 9.0f);
                    dc.DrawLine(sx0, sy0, sx1, sy1, curveGlow2, 4.8f);
                    dc.DrawLine(sx0, sy0, sx1, sy1, curveCol, 2.8f);
                }
                i = i + 1;
            }
            if (fn == 1 && c.CounterExampleOn)
            {
                dc.DrawLine(xAxisL, oy - hv * scale, xAxisR, oy - hv * scale, ParseUtil.ParseColor("#FFB63B32"), 2.4f);
                dc.DrawText("反例：k=0 退化为常值水平线", ox + 12.0f, oy - hv * scale - 24.0f, 180.0f, 18.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FFB63B32"));
            }
        }

        if (fn == 0 && (c.IsDraggingVertex() || c.AuxLineReveal))
        {
            float axPx = ox + hv * scale;
            MathPaperTheme.DrawDashedLine(dc, axPx, yAxisT + 14.0f, axPx, yAxisB - 12.0f, ParseUtil.ParseColor("#779654E8"), 1.3f, 8.0f);
        }

        float pxWorld = fn == 2 && Math.Absf(x0) < 0.25f ? 0.5f : x0;
        float pyWorld = c.EvalF(pxWorld);
        float slope = c.EvalSlope(pxWorld);
        float pScreenX = ox + pxWorld * scale;
        float pScreenY = oy - pyWorld * scale;
        uint amber = MathPaperTheme.Amber();
        uint amberGlow = ParseUtil.ParseColor("#3BF2993A");

        if (c.TangentOn && !(fn == 2 && Math.Absf(a) < 0.05f))
        {
            if (fn == 1)
            {
                float x2 = pxWorld + 1.0f; float y2 = pyWorld + slope;
                MathPaperTheme.DrawDashedLine(dc, pScreenX, pScreenY, ox + x2 * scale, pScreenY, amber, 2.0f, 7.0f);
                MathPaperTheme.DrawDashedLine(dc, ox + x2 * scale, pScreenY, ox + x2 * scale, oy - y2 * scale, amber, 2.0f, 7.0f);
                dc.DrawText("Δx=1", (pScreenX + ox + x2 * scale) * 0.5f - 18.0f, pScreenY + 4.0f, 38.0f, 16.0f, "Consolas", 10.6f, ParseUtil.ParseColor("#FFC87020"), HorizontalAlignment.Center, VerticalAlignment.Top);
                dc.DrawText("Δy=" + MathCoreClient.Fmt1(slope), ox + x2 * scale + 5.0f, (pScreenY + oy - y2 * scale) * 0.5f - 8.0f, 64.0f, 16.0f, "Consolas", 10.4f, ParseUtil.ParseColor("#FFC87020"), HorizontalAlignment.Left, VerticalAlignment.Top);
            }
            else if (fn == 2)
            {
                // 八年级反比例函数严禁超纲微积分切线：改画垂足与三角形面积 |k|/2 参考线
                MathPaperTheme.DrawDashedLine(dc, pScreenX, pScreenY, pScreenX, oy, amber, 1.8f, 6.0f);
                MathPaperTheme.DrawDashedLine(dc, pScreenX, pScreenY, ox, pScreenY, amber, 1.8f, 6.0f);
                MathPaperTheme.DrawDashedLine(dc, ox, oy, pScreenX, pScreenY, MathPaperTheme.Violet(), 1.6f, 5.0f);
                dc.DrawText("S△=" + MathCoreClient.Fmt1(Math.Absf(a) * 0.5f), (ox + pScreenX) * 0.5f - 28.0f, (oy + pScreenY) * 0.5f - 18.0f, 76.0f, 16.0f, "Droid Sans Fallback", 10.4f, MathPaperTheme.Violet(), HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else
            {
                float span = 1.35f;
                float tx0 = pxWorld - span; float ty0 = pyWorld + slope * (tx0 - pxWorld);
                float tx1 = pxWorld + span; float ty1 = pyWorld + slope * (tx1 - pxWorld);
                MathPaperTheme.DrawDashedLine(dc, ox + tx0 * scale, oy - ty0 * scale, ox + tx1 * scale, oy - ty1 * scale, amber, 2.3f, 9.0f);
            }
            DrawGlowingDot(dc, pScreenX, pScreenY, 6.2f, amber, amberGlow);
            float plx = (fn == 2 && pyWorld > 0.0f) ? (pScreenX + 12.0f) : (pScreenX + 12.0f);
            float ply = (fn == 2 && pyWorld > 0.0f) ? (pScreenY - 22.0f) : (pScreenY + 8.0f);
            dc.DrawText("P(" + MathCoreClient.Fmt1(pxWorld) + ", " + MathCoreClient.Fmt1(pyWorld) + ")", plx, ply, 112.0f, 18.0f, "Consolas", 12.0f, ParseUtil.ParseColor("#FFC7711E"), HorizontalAlignment.Left, VerticalAlignment.Top);
        }

        uint em = MathPaperTheme.Emerald();
        uint emGlow = ParseUtil.ParseColor("#382AC784");
        if (fn == 0 && Math.Absf(a) > 0.01f)
        {
            float disc = -kv / a;
            if (disc > 0.002f)
            {
                float r = Math.Sqrtf(disc);
                DrawGlowingDot(dc, ox + (hv - r) * scale, oy, 5.8f, em, emGlow);
                DrawGlowingDot(dc, ox + (hv + r) * scale, oy, 5.8f, em, emGlow);
            }
            else if (Math.Absf(kv) < 0.04f) { DrawGlowingDot(dc, ox + hv * scale, oy, 5.8f, em, emGlow); }
        }
        else if (fn == 1 && Math.Absf(a) > 0.02f)
        {
            DrawGlowingDot(dc, ox + (-hv / a) * scale, oy, 5.8f, em, emGlow);
        }

        if (fn != 2)
        {
            float vxWorld = fn == 1 ? 0.0f : hv;
            float vyWorld = fn == 1 ? hv : kv;
            float vx = ox + vxWorld * scale;
            float vy = oy - vyWorld * scale;
            DrawGlowingDot(dc, vx, vy, 6.8f, MathPaperTheme.Violet(), MathPaperTheme.VioletGlow());
            float vLblX = (fn == 0 && a < 0.0f) ? (vx - 44.0f) : (vx + 10.0f);
            float vLblY = (fn == 0 && a < 0.0f) ? (vy - 28.0f) : (vy + 10.0f);
            dc.DrawText("(" + MathCoreClient.Fmt1(vxWorld) + ", " + MathCoreClient.Fmt1(vyWorld) + ")", vLblX, vLblY, 108.0f, 18.0f, "Consolas", 12.0f, MathPaperTheme.Violet(), HorizontalAlignment.Left, VerticalAlignment.Top);
        }

        dc.PopClip();
    }
}
