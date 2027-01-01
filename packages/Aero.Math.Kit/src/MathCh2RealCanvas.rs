module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 2 (实数的初步认识, Stage 2) 数形结合升级版渲染器
// SubMode: 0=2.1★(面积正方形+y=x²探针), 1=2.2(3D正方体体积 + y=x²/y=x³双曲线对比), 2=2.3(自适应圆规数轴), 3=2.4(左闭右开误差带缩放)
public class MathCh2RealRenderer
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
            // 2.1 ★ Hard Gate: 2D Area Square (S in [-4, 16]) + Dual-layer √16 -> 4 -> ±2 unboxer
            s.DrawBackdrop(dc, w, h, "2.1 ★ 平方根 · 面积正方形(S≥0) 与双层拆盒器（√16 的平方根 = ±2）");
            float sVal = -4.0f + pose * 20.0f;
            sVal = (float)((int)(sVal * 10.0f + (sVal < 0.0f ? -0.5f : 0.5f))) / 10.0f;
            bool neg = sVal < 0.0f;
            float side = neg ? 0.0f : Math.Sqrtf(Math.Maxf(0.0f, sVal));

            // Left: Square area visual
            float sqCx = 128.0f; float sqCy = topY + panelH * 0.50f;
            float pxSide = 22.0f * side;
            if (neg)
            {
                dc.FillRoundedRect(sqCx - 58.0f, sqCy - 52.0f, 116.0f, 104.0f, 10.0f, 10.0f, MathPaperTheme.CoralBg());
                dc.StrokeRoundedRect(sqCx - 58.0f, sqCy - 52.0f, 116.0f, 104.0f, 10.0f, 10.0f, red, 1.8f);
                dc.DrawText("S = " + MathCoreClient.Fmt1(sVal) + " < 0\n负数无实数\n平方根！", sqCx - 50.0f, sqCy - 28.0f, 100.0f, 60.0f, "Droid Sans Fallback", 11.2f, red, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else
            {
                float sx0 = sqCx - pxSide * 0.5f; float sy0 = sqCy - pxSide * 0.5f;
                if (pxSide > 2.0f)
                {
                    dc.FillRect(sx0, sy0, pxSide, pxSide, ParseUtil.ParseColor("#262AC784"));
                    dc.StrokeRect(sx0, sy0, pxSide, pxSide, teal, 2.2f);
                }
                else { MathGeomGfx.DrawEndpointDot(dc, sqCx, sqCy, 4.5f, amber, true); }
                dc.DrawText("面积 S = " + MathCoreClient.Fmt1(sVal), sqCx - 56.0f, sqCy + pxSide * 0.5f + 6.0f, 112.0f, 16.0f, "Droid Sans Fallback", 10.5f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);
                dc.DrawText("算术根 √S = " + MathCoreClient.Fmt2(side), sqCx - 64.0f, sqCy - pxSide * 0.5f - 20.0f, 128.0f, 16.0f, "Droid Sans Fallback", 10.2f, cyan, HorizontalAlignment.Center, VerticalAlignment.Top);
            }

            // Right: Mini y = x² horizontal probe & double-layer unboxer card
            float rx = 250.0f; float rw = w - rx - 22.0f;
            float gh = panelH - 80.0f;
            bool unboxed = pose >= 0.45f || s.AuxLineReveal;
            dc.FillRoundedRect(rx, topY + 6.0f, rw, 66.0f, 9.0f, 9.0f, MathPaperTheme.CardInsetBg());
            dc.StrokeRoundedRect(rx, topY + 6.0f, rw, 66.0f, 9.0f, 9.0f, s.CounterExampleOn ? red : (unboxed ? teal : amber), 1.4f);
            FormulaDraw.Text(dc, "双层拆盒：求 √16 的平方根", rx + 12.0f, topY + 14.0f, rw - 24.0f, 16.0f, "Droid Sans Fallback", 10.8f, cyan);
            FormulaDraw.Text(dc, s.CounterExampleOn
                ? "✘ 误答 ±4 或 4（漏掉了第 1 层先拆 √16 = 4！）"
                : (unboxed ? "第 1 层 √16 = 4  →  第 2 层 ±√4 = ±2 ✓" : "左右拖动画面，观察面积与平方根的变化"),
                rx + 12.0f, topY + 38.0f, rw - 24.0f, 22.0f, "Droid Sans Fallback", 11.4f, s.CounterExampleOn ? red : teal);

            dc.FillRoundedRect(rx, topY + 80.0f, rw, gh - 2.0f, 9.0f, 9.0f, MathPaperTheme.CardBg());
            dc.StrokeRoundedRect(rx, topY + 80.0f, rw, gh - 2.0f, 9.0f, 9.0f, MathPaperTheme.CardBorder(), 1.1f);
            FormulaDraw.Text(dc, "非负安检门：√(a²) = |a| ≥ 0  (a=-5 ⇒ √25 = 5)", rx + 12.0f, topY + 88.0f, rw - 24.0f, 18.0f, "Droid Sans Fallback", 11.0f, ink);
            // Draw V-shaped y = |a| graph
            float vx0 = rx + rw * 0.5f; float vy0 = topY + 80.0f + gh - 36.0f;
            dc.DrawLine(rx + 28.0f, vy0, rx + rw - 28.0f, vy0, muted, 1.2f);
            dc.DrawLine(vx0, vy0 - 60.0f, vx0, vy0 + 6.0f, muted, 1.2f);
            dc.DrawLine(vx0 - 70.0f, vy0 - 52.0f, vx0, vy0, violet, 2.2f);
            dc.DrawLine(vx0, vy0, vx0 + 70.0f, vy0 - 52.0f, violet, 2.2f);
            dc.DrawText("相反两平方根求原正数：(2a-1)+(-a+2)=0 ⇒ 原数 m = 9", rx + 12.0f, vy0 + 10.0f, rw - 24.0f, 16.0f, "Droid Sans Fallback", 9.8f, amber);

            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 2, s.CurrentStage, "先化简 √16=4 再求平方根 · √(a²)=|a| · 负数无平方根", unboxed && !s.CounterExampleOn, neg ? "S<0 无解" : "拆盒 ±2 ✓");
            return;
        }

        if (s.SubMode == 2)
        {
            // 2.3 Adaptive Number Line with PoseParam-driven compass arc dropping √5 onto A±√5
            s.DrawBackdrop(dc, w, h, "2.3 实数 · 圆规落弧定位（A ± √5）与 [3, 4] 局部夹逼放大镜");
            float axisY = topY + panelH * 0.62f;
            float leftX = 36.0f; float rightX = w - 36.0f;
            float xMin = -2.8f; float xMax = 4.2f;
            float unit = (rightX - leftX) / (xMax - xMin);
            float originX = leftX + (-xMin) * unit;
            MathGeomGfx.DrawArrow(dc, leftX - 4.0f, axisY, rightX + 8.0f, axisY, ink, 1.9f, 8.0f);
            int k = -2;
            while (k <= 4)
            {
                float tx = originX + (float)k * unit;
                dc.DrawLine(tx, axisY - 5.0f, tx, axisY + 5.0f, cyan, 1.4f);
                dc.DrawText("" + k, tx - 8.0f, axisY + 7.0f, 16.0f, 14.0f, "Consolas", 10.0f, muted, HorizontalAlignment.Center, VerticalAlignment.Top);
                k = k + 1;
            }
            // Right triangle 2x1 starting at A(0) or A(1)
            float centerVal = s.CaseIndex == 0 ? 1.0f : 0.0f;
            float ax = originX + centerVal * unit;
            float bx = ax + 2.0f * unit;
            float by = axisY - Math.Minf(unit, 58.0f);
            float triH = axisY - by;
            float hypPx = Math.Sqrtf((bx - ax) * (bx - ax) + triH * triH);
            float radWorld = Math.Sqrtf(5.0f);
            float radPx = radWorld * unit;

            MathGeomGfx.DrawTri(dc, ax, axisY, bx, axisY, bx, by, ParseUtil.ParseColor("#181D9CB5"), amber, 2.0f);
            MathGeomGfx.DrawRightAngleMark(dc, bx, axisY, -1.0f, 0.0f, 0.0f, -1.0f, 8.0f, amber);
            // Compass arc sweeping down from hypotenuse tip to axis at A+√5 (pose 0->1)
            float startAng = -0.4636f; // -atan(1/2)
            float arcT = MathGeomGfx.DragT(s, leftX, rightX, pose);
            float curAng = startAng + (0.0f - startAng) * arcT;
            MathGeomGfx.DrawAngleArc(dc, ax, axisY, radPx, startAng, curAng, teal, 2.2f, "");
            if (pose > 0.35f)
            {
                MathGeomGfx.DrawAngleArc(dc, ax, axisY, radPx, -3.14159f, -3.14159f + 0.45f, amber, 1.8f, "");
            }
            float tipX = ax + Math.Cosf(curAng) * radPx;
            float tipY = axisY + Math.Sinf(curAng) * radPx;
            dc.DrawLine(ax, axisY, tipX, tipY, teal, 2.4f);
            MathGeomGfx.DrawEndpointDot(dc, tipX, tipY, 4.8f, teal, true);
            MathGeomGfx.DrawEndpointDot(dc, ax - radPx, axisY, 4.6f, amber, true);
            string pre = centerVal > 0.5f ? "1" : "0";
            dc.DrawText(pre + "+√5", ax + radPx - 18.0f, axisY - 22.0f, 52.0f, 15.0f, "Droid Sans Fallback", 10.0f, teal);
            dc.DrawText(pre + "-√5", ax - radPx - 18.0f, axisY - 22.0f, 52.0f, 15.0f, "Droid Sans Fallback", 10.0f, amber);
            dc.DrawText("斜边 √5（点 A=" + pre + "，切构型切换原点）", ax + 8.0f, topY + 6.0f, 240.0f, 16.0f, "Droid Sans Fallback", 10.2f, cyan);

            // Zoom strip for √13 in [3, 4]
            float zy = topY + panelH - 16.0f;
            dc.FillRoundedRect(36.0f, zy - 12.0f, w - 72.0f, 22.0f, 6.0f, 6.0f, MathPaperTheme.CardInsetBg());
            dc.DrawText("√13 夹逼放大：3 = √9  <  √13 ≈ 3.606  <  √16 = 4   ⇒   小数部分 = √13 - 3", 48.0f, zy - 8.0f, w - 96.0f, 15.0f, "Droid Sans Fallback", 10.2f, amber, HorizontalAlignment.Center, VerticalAlignment.Top);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 2, s.CurrentStage, "π/3 为无理数 · 圆规落弧定无理点 · 拖动滑块控制圆规落点", !s.CounterExampleOn, "实数数轴 ✓");
            return;
        }

        if (s.SubMode == 3)
        {
            // 2.4 Approximation: Case 0 = zoomable error-band comparator [2.35, 2.45) vs [2.395, 2.405); Case 1 = 3.20×10⁴ place ruler
            s.DrawBackdrop(dc, w, h, "2.4 近似值 · 左闭右开误差带对比（2.4 vs 2.40）与科学记数法数位对齐");
            if (s.CaseIndex == 0)
            {
                float lx = 48.0f; float lw = w - 96.0f;
                float y1 = topY + 46.0f; float y2 = topY + 114.0f;
                float zoom = 1.0f + pose * 1.4f;
                // Track 1: 2.4 -> [2.35, 2.45)
                dc.DrawLine(lx, y1, lx + lw, y1, muted, 1.5f);
                float mid = lx + lw * 0.5f;
                float half1 = Math.Minf(lw * 0.36f, 110.0f * zoom * 0.7f);
                dc.DrawLine(mid - half1, y1, mid + half1, y1, amber, 6.0f);
                MathGeomGfx.DrawEndpointDot(dc, mid - half1, y1, 5.5f, amber, true);  // [ closed
                MathGeomGfx.DrawEndpointDot(dc, mid + half1, y1, 5.5f, amber, false); // ) open
                dc.DrawText("近似值 2.4（精确到十分位）：宽带 [2.35, 2.45)", lx, y1 - 24.0f, lw, 16.0f, "Droid Sans Fallback", 11.2f, amber);
                dc.DrawText("2.35(含)", mid - half1 - 24.0f, y1 + 10.0f, 56.0f, 14.0f, "Consolas", 9.4f, amber);
                dc.DrawText("2.45(不含)", mid + half1 - 28.0f, y1 + 10.0f, 68.0f, 14.0f, "Consolas", 9.4f, amber);

                // Track 2: 2.40 -> [2.395, 2.405) (1/10 width!)
                dc.DrawLine(lx, y2, lx + lw, y2, muted, 1.5f);
                float half2 = half1 * 0.1f;
                dc.DrawLine(mid - half2, y2, mid + half2, y2, teal, 7.0f);
                MathGeomGfx.DrawEndpointDot(dc, mid - half2, y2, 5.5f, teal, true);
                MathGeomGfx.DrawEndpointDot(dc, mid + half2, y2, 5.5f, teal, false);
                dc.DrawText("近似值 2.40（精确到百分位）：窄带 [2.395, 2.405)（仅 1/10 宽！）", lx, y2 - 24.0f, lw, 16.0f, "Droid Sans Fallback", 11.2f, teal);
                dc.DrawText("2.395 ≤ m < 2.405", mid - 58.0f, y2 + 12.0f, 120.0f, 14.0f, "Consolas", 9.6f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);
                StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 2, s.CurrentStage, "实心 [ 含左端点 · 空心 ) 不含右端点 · 末尾 0 定精确度", true, "切构型②看科学记数");
                return;
            }
            float gx = 36.0f; float gy = topY + 26.0f; float cellW = (w - 110.0f) / 5.0f;
            string[] places = "万位|千位|百位|十位|个位".Split("|");
            string[] digits = "3|2|0|0|0".Split("|");
            int i = 0;
            while (i < 5)
            {
                float cx = gx + (float)i * (cellW + 8.0f);
                bool hit = (i == 2);
                dc.FillRoundedRect(cx, gy, cellW, 74.0f, 8.0f, 8.0f, hit ? ParseUtil.ParseColor("#282AC784") : MathPaperTheme.CardInsetBg());
                dc.StrokeRoundedRect(cx, gy, cellW, 74.0f, 8.0f, 8.0f, hit ? teal : cyan, hit ? 2.0f : 1.1f);
                dc.DrawText(places[i], cx, gy + 10.0f, cellW, 16.0f, "Droid Sans Fallback", 10.8f, hit ? teal : muted, HorizontalAlignment.Center, VerticalAlignment.Top);
                dc.DrawText(digits[i], cx, gy + 36.0f, cellW, 24.0f, "Consolas", 18.0f, hit ? amber : ink, HorizontalAlignment.Center, VerticalAlignment.Top);
                i = i + 1;
            }
            dc.DrawText("3.20 × 10⁴ = 32000 → 末位有效数字 0 精确落于【百位】格！", gx, gy + 90.0f, w - 72.0f, 20.0f, "Droid Sans Fallback", 11.8f, teal);
            dc.DrawText("52.4 kg 真实范围：[52.35, 52.45) —— 左闭实心含等号，右开空心不含等号！", gx, gy + 118.0f, w - 72.0f, 20.0f, "Droid Sans Fallback", 11.4f, amber);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 2, s.CurrentStage, "先还原原数定数位 · 2.40 与 2.4 精确度不同", !s.CounterExampleOn, "百位精确度 ✓");
            return;
        }

        // SubMode 1: 2.2 FLAGSHIP 3D Cube (V=a³) + Side-by-Side 2D Coordinate Curves (y=x² vs y=x³)!
        s.DrawBackdrop(dc, w, h, "2.2 立方根 · 3D 框线正方体体积（V=a³）+ y=x² 与 y=x³ 扫线对比");
        float cVal = -4.0f + pose * 8.0f; // Horizontal probe line y = c
        float aCbrt = (cVal >= 0.0f ? 1.0f : -1.0f) * Math.Sqrtf(Math.Sqrtf(Math.Absf(cVal) + 0.01f)) * 0.72f;
        // Left: Rotatable 3D wireframe cube
        float cubeCx = w * 0.21f; float cubeCy = topY + panelH * 0.50f;
        float cubeSide = 0.52f + Math.Minf(0.68f, Math.Absf(cVal) * 0.09f);
        Math3DWireframe.DrawCube3D(dc, cubeCx, cubeCy, 76.0f, s.OrbitYaw, s.OrbitPitch, cubeSide,
            cVal < -0.05f ? red : teal, cVal < -0.05f,
            cVal < -0.05f ? ("负数 V=" + MathCoreClient.Fmt1(cVal) + " → 唯一负立方根!") : ("体积 V = " + MathCoreClient.Fmt1(cVal) + " (保号唯一)"));
        Math3DWireframe.DrawOrbitHint(dc, 16.0f, topY + panelH - 12.0f, w * 0.40f);

        // Right: Side-by-side y=x² vs y=x³ coordinate plots with shared probe line y = c!
        float g1x = w * 0.44f; float gw = w * 0.255f; float gh = panelH - 20.0f; float gy0 = topY + 6.0f;
        float g2x = g1x + gw + 12.0f;
        MathGeomGfx.DrawCoordFrame(dc, g1x, gy0, gw, gh, -2.5f, 2.5f, -5.0f, 5.0f, 1.0f, 2.0f, "x", "x²");
        MathGeomGfx.DrawCoordFrame(dc, g2x, gy0, gw, gh, -2.2f, 2.2f, -5.0f, 5.0f, 1.0f, 2.0f, "x", "x³");
        float ix1 = MathGeomGfx.InnerX(g1x); float iy1 = MathGeomGfx.InnerY(gy0); float iw1 = MathGeomGfx.InnerW(gw); float ih1 = MathGeomGfx.InnerH(gh);
        float ix2 = MathGeomGfx.InnerX(g2x); float iy2 = MathGeomGfx.InnerY(gy0); float iw2 = MathGeomGfx.InnerW(gw); float ih2 = MathGeomGfx.InnerH(gh);

        int seg = 24; int idx = 0;
        while (idx < seg)
        {
            float wx0 = -2.2f + 4.4f * ((float)idx / (float)seg);
            float wx1 = -2.2f + 4.4f * ((float)(idx + 1) / (float)seg);
            float yq0 = wx0 * wx0; float yq1 = wx1 * wx1;
            if (yq0 <= 5.0f && yq1 <= 5.0f)
            {
                dc.DrawLine(MathGeomGfx.MapX(ix1, iw1, -2.5f, 2.5f, wx0), MathGeomGfx.MapY(iy1, ih1, -5.0f, 5.0f, yq0),
                            MathGeomGfx.MapX(ix1, iw1, -2.5f, 2.5f, wx1), MathGeomGfx.MapY(iy1, ih1, -5.0f, 5.0f, yq1), amber, 2.2f);
            }
            float yc0 = wx0 * wx0 * wx0; float yc1 = wx1 * wx1 * wx1;
            if (yc0 >= -5.0f && yc0 <= 5.0f && yc1 >= -5.0f && yc1 <= 5.0f)
            {
                dc.DrawLine(MathGeomGfx.MapX(ix2, iw2, -2.2f, 2.2f, wx0), MathGeomGfx.MapY(iy2, ih2, -5.0f, 5.0f, yc0),
                            MathGeomGfx.MapX(ix2, iw2, -2.2f, 2.2f, wx1), MathGeomGfx.MapY(iy2, ih2, -5.0f, 5.0f, yc1), teal, 2.2f);
            }
            idx = idx + 1;
        }
        // Horizontal probe y = cVal across both plots
        float py1 = MathGeomGfx.MapY(iy1, ih1, -5.0f, 5.0f, cVal);
        float py2 = MathGeomGfx.MapY(iy2, ih2, -5.0f, 5.0f, cVal);
        uint probeCol = cVal < -0.05f ? red : violet;
        MathPaperTheme.DrawDashedLine(dc, ix1, py1, ix1 + iw1, py1, probeCol, 1.5f, 5.0f);
        MathPaperTheme.DrawDashedLine(dc, ix2, py2, ix2 + iw2, py2, teal, 1.5f, 5.0f);
        if (cVal > 0.05f)
        {
            float rx0 = Math.Sqrtf(cVal);
            MathGeomGfx.DrawEndpointDot(dc, MathGeomGfx.MapX(ix1, iw1, -2.5f, 2.5f, -rx0), py1, 4.0f, amber, true);
            MathGeomGfx.DrawEndpointDot(dc, MathGeomGfx.MapX(ix1, iw1, -2.5f, 2.5f, rx0), py1, 4.0f, amber, true);
        }
        // Cube root unique intersection (exact via simple Newton steps)
        float cr = cVal >= 0.0f ? 1.0f : -1.0f;
        int it = 0;
        while (it < 6) { cr = cr - (cr * cr * cr - cVal) / (3.0f * cr * cr + 0.001f); it = it + 1; }
        MathGeomGfx.DrawEndpointDot(dc, MathGeomGfx.MapX(ix2, iw2, -2.2f, 2.2f, Math.Clampf(cr, -2.1f, 2.1f)), py2, 4.5f, teal, true);
        dc.DrawText(cVal < -0.05f ? "y=x²：0交点(无根)" : (cVal > 0.05f ? "y=x²：2交点(±根)" : "y=x²：1交点(0)"), g1x + 4.0f, gy0 + 4.0f, gw - 8.0f, 14.0f, "Droid Sans Fallback", 9.0f, cVal < -0.05f ? red : amber, HorizontalAlignment.Center, VerticalAlignment.Top);
        dc.DrawText("y=x³：恒有 1 交点", g2x + 4.0f, gy0 + 4.0f, gw - 8.0f, 14.0f, "Droid Sans Fallback", 9.0f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);

        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 2, s.CurrentStage, "扫线 y=" + MathCoreClient.Fmt1(cVal) + " · 立方根恒唯一保号（绝不加 ± 号）", !s.CounterExampleOn, "3D体积+曲线对比 ✓");
    }
}
