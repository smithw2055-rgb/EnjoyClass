module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 9 (Pressure & Buoyancy) modular renderer + F_buoy(h) direct plot drag mapper.
public class Ch9FluidCanvas
{
    public static bool TryMapPlotToDepthCm(float w, float h, float localX, out float depthCm)
    {
        float ox = w * 0.44f;
        float aw = w * 0.48f;
        if (localX >= ox - 12.0f && localX <= ox + aw + 12.0f)
        {
            float norm = Math.Clampf((localX - ox) / (aw * 0.92f), 0.0f, 1.0f);
            depthCm = Math.Clampf(norm * 30.0f, 0.0f, 30.0f);
            return true;
        }
        depthCm = 0.0f;
        return false;
    }

    public static void Render(DrawingContext dc, float w, float h, int subMode, float gravity, float paramA, float paramB, bool toggleA, bool toggleB, int modeTag, float animClock)
    {
        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF4CDCC9");
        uint ink = ParseUtil.ParseColor("#FFE8F4FC");
        uint muted = ParseUtil.ParseColor("#FF9DB1C6");
        uint red = ParseUtil.ParseColor("#FFFF6B6B");
        uint steel = ParseUtil.ParseColor("#FF7A95AC");
        uint panel = ParseUtil.ParseColor("#FF142434");

        if (subMode == 0)
        {
            // 9.1 Solid pressure F vs G + sponge indentation / wall-press visual
            int pMode = modeTag;
            float gVal = 2.0f * gravity;
            float extra = Math.Clampf(paramA, 0.0f, 30.0f);
            float deg = Math.Clampf(paramB, 0.0f, 45.0f);
            float area = toggleA ? 0.005f : 0.01f;
            float fPress = pMode == 0 ? gVal : (pMode == 1 ? gVal * Math.Cosf(deg * 0.01745329252f) : (pMode == 2 ? gVal + extra : extra));
            float pa = fPress / area;
            string mName = pMode == 0 ? "水平自由放置" : (pMode == 1 ? "斜面放置 (" + LabPresetsCatalog.Fmt1(deg) + "°)" : (pMode == 2 ? "手向下按压" : "水平压竖直墙"));
            SpringCanvasHelper.DrawBackdrop(dc, w, h, gravity, "9.1 固体压强 · 压力 F_压 与重力 G 分离对照");

            dc.DrawText("模式：" + mName, 44.0f, 76.0f, 300.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
            dc.DrawText("重力 G = " + LabPresetsCatalog.Fmt1(gVal) + " N", 44.0f, 114.0f, 240.0f, 22.0f, "Droid Sans Fallback", 14.5f, amber);
            dc.DrawText("实际压力 F_压 = " + LabPresetsCatalog.Fmt1(fPress) + " N", 44.0f, 148.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.5f, teal);
            dc.DrawText("受力面积 S = " + LabPresetsCatalog.Fmt2(area * 10000.0f) + " cm^2 (" + (toggleA ? "竖放减半" : "平放") + ")", 44.0f, 182.0f, 300.0f, 22.0f, "Droid Sans Fallback", 13.5f, muted);
            dc.DrawText("压强 p = F/S = " + LabPresetsCatalog.Fmt1(pa) + " Pa", 44.0f, 214.0f, 320.0f, 24.0f, "Droid Sans Fallback", 15.5f, ink);

            float barMax = 240.0f;
            dc.FillRoundedRect(44.0f, 258.0f, Math.Clampf(gVal / 50.0f, 0.04f, 1.0f) * barMax, 22.0f, 5.0f, 5.0f, amber);
            dc.DrawText("G", 24.0f, 261.0f, 18.0f, 18.0f, "Consolas", 12.0f, amber);
            dc.FillRoundedRect(44.0f, 290.0f, Math.Clampf(fPress / 50.0f, 0.04f, 1.0f) * barMax, 22.0f, 5.0f, 5.0f, teal);
            dc.DrawText("F", 24.0f, 293.0f, 18.0f, 18.0f, "Consolas", 12.0f, teal);

            // Right lifelike brick-on-sponge / wall-press graphic
            float vx = w * 0.56f;
            float vw = w - vx - 24.0f;
            dc.FillRoundedRect(vx, 74.0f, vw, h - 108.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(vx, 74.0f, vw, h - 108.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF29435C"), 1.0f);
            float vcx = vx + vw * 0.5f;
            float spY = h - 98.0f;
            if (pMode == 3)
            {
                // Pressed against vertical wall
                float wallX = vx + vw - 44.0f;
                dc.FillRect(wallX, 102.0f, 22.0f, h - 156.0f, steel);
                dc.FillRoundedRect(wallX - 54.0f, h * 0.48f - 28.0f, 52.0f, 56.0f, 5.0f, 5.0f, amber);
                SpringCanvasHelper.DrawArrow(dc, wallX - 134.0f, h * 0.48f, wallX - 56.0f, h * 0.48f, cyan, 3.2f);
                SpringCanvasHelper.DrawArrow(dc, wallX - 28.0f, h * 0.48f, wallX - 28.0f, h * 0.48f + 56.0f, amber, 2.4f);
                dc.DrawText("墙面压力仅由水平推力决定", vx + 16.0f, h - 62.0f, vw - 32.0f, 20.0f, "Droid Sans Fallback", 12.0f, teal);
            }
            else
            {
                float dent = Math.Clampf(pa / 4000.0f * 24.0f, 4.0f, 26.0f);
                dc.FillRoundedRect(vx + 22.0f, spY, vw - 44.0f, 40.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#5538BDF8"));
                dc.StrokeRoundedRect(vx + 22.0f, spY, vw - 44.0f, 40.0f, 6.0f, 6.0f, cyan, 1.5f);
                float brickW = toggleA ? 46.0f : 96.0f;
                float brickH = toggleA ? 78.0f : 42.0f;
                dc.FillRoundedRect(vcx - brickW * 0.5f, spY - brickH + dent, brickW, brickH, 5.0f, 5.0f, amber);
                SpringCanvasHelper.DrawArrow(dc, vcx, spY - brickH + dent - 32.0f, vcx, spY - brickH + dent - 2.0f, cyan, 2.8f);
                dc.DrawText("海绵凹陷深度随压强 p 增大而加深", vx + 16.0f, h - 50.0f, vw - 32.0f, 18.0f, "Droid Sans Fallback", 11.5f, cyan);
            }
            return;
        }

        if (subMode == 1)
        {
            // 9.2 Liquid pressure: true trapezoid, cylinder, narrow tube + U-tube manometer
            float depthCm = Math.Clampf(paramA, 0.0f, 50.0f);
            float rho = Math.Clampf(paramB, 800.0f, 1400.0f);
            bool leakFault = toggleA;
            float pa = rho * gravity * (depthCm / 100.0f);
            SpringCanvasHelper.DrawBackdrop(dc, w, h, gravity, leakFault ? "9.2 微压计漏气排查 · 橡皮膜漏气则 U 形管液面差 Δh=0!" : "9.2 异形连通器 · 等深处 p = ρgh 完全一致");
            float baseY = h * 0.78f;
            float fillH = depthCm * 2.5f;
            float vx0 = w * 0.17f;
            float vx1 = w * 0.37f;
            float vx2 = w * 0.54f;

            // 1. Wide-top trapezoid vessel (true slanted walls via DrawPath!)
            dc.DrawPath("M 0 0 L 100 0 L 76 100 L 24 100 Z", vx0 - 60.0f, baseY - fillH, 120.0f, fillH, ParseUtil.ParseColor("#6638BDF8"), 0u, 0.0f);
            dc.DrawPath("M 0 0 L 100 0 L 76 100 L 24 100 Z", vx0 - 66.0f, baseY - 146.0f, 132.0f, 146.0f, 0u, steel, 2.0f);
            dc.DrawText("上宽下窄", vx0 - 28.0f, baseY + 8.0f, 64.0f, 18.0f, "Droid Sans Fallback", 12.0f, muted);
            dc.DrawText(LabPresetsCatalog.Fmt1(pa) + " Pa", vx0 - 38.0f, baseY + 28.0f, 84.0f, 18.0f, "Droid Sans Fallback", 12.0f, cyan);

            // 2. Straight cylinder vessel
            dc.FillRoundedRect(vx1 - 36.0f, baseY - fillH, 72.0f, fillH, 3.0f, 3.0f, ParseUtil.ParseColor("#6638BDF8"));
            dc.StrokeRoundedRect(vx1 - 36.0f, baseY - 146.0f, 72.0f, 146.0f, 4.0f, 4.0f, steel, 2.0f);
            dc.DrawText("直筒", vx1 - 16.0f, baseY + 8.0f, 44.0f, 18.0f, "Droid Sans Fallback", 12.0f, muted);
            dc.DrawText(LabPresetsCatalog.Fmt1(pa) + " Pa", vx1 - 36.0f, baseY + 28.0f, 84.0f, 18.0f, "Droid Sans Fallback", 12.0f, cyan);

            // 3. Narrow tube vessel
            dc.FillRoundedRect(vx2 - 14.0f, baseY - fillH, 28.0f, fillH, 2.0f, 2.0f, ParseUtil.ParseColor("#6638BDF8"));
            dc.StrokeRoundedRect(vx2 - 14.0f, baseY - 146.0f, 28.0f, 146.0f, 3.0f, 3.0f, steel, 2.0f);
            dc.DrawText("细管", vx2 - 16.0f, baseY + 8.0f, 44.0f, 18.0f, "Droid Sans Fallback", 12.0f, muted);
            dc.DrawText(LabPresetsCatalog.Fmt1(pa) + " Pa", vx2 - 34.0f, baseY + 28.0f, 84.0f, 18.0f, "Droid Sans Fallback", 12.0f, cyan);

            // Depth ruler + horizontal equal-depth marker
            float rx = 28.0f;
            dc.DrawLine(rx, baseY - 125.0f, rx, baseY, steel, 1.5f);
            int di = 0;
            while (di <= 5)
            {
                float ry = baseY - (float)di * 25.0f;
                dc.DrawLine(rx - 4.0f, ry, rx + 5.0f, ry, ink, 1.2f);
                dc.DrawText("" + (di * 10), rx - 22.0f, ry - 7.0f, 20.0f, 14.0f, "Droid Sans Fallback", 9.5f, muted);
                di = di + 1;
            }
            float markerY = baseY - fillH;
            dc.DrawLine(rx + 6.0f, markerY, vx2 + 22.0f, markerY, amber, 1.4f);

            // Right: U-tube manometer readout card
            float ux = w * 0.68f;
            float uw = w - ux - 22.0f;
            dc.FillRoundedRect(ux, 74.0f, uw, h - 108.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(ux, 74.0f, uw, h - 108.0f, 10.0f, 10.0f, leakFault ? red : cyan, 1.3f);
            float utCx = ux + uw * 0.5f;
            float utBot = h - 104.0f;
            float dhPx = leakFault ? 0.0f : Math.Clampf(pa / 6000.0f * 42.0f, 0.0f, 42.0f);
            dc.DrawLine(utCx - 24.0f, 118.0f, utCx - 24.0f, utBot, steel, 8.0f);
            dc.DrawLine(utCx + 24.0f, 118.0f, utCx + 24.0f, utBot, steel, 8.0f);
            dc.DrawLine(utCx - 24.0f, utBot, utCx + 24.0f, utBot, steel, 8.0f);
            dc.DrawLine(utCx - 24.0f, utBot - 52.0f + dhPx, utCx - 24.0f, utBot, cyan, 4.5f);
            dc.DrawLine(utCx + 24.0f, utBot - 52.0f - dhPx, utCx + 24.0f, utBot, cyan, 4.5f);
            dc.DrawLine(utCx - 24.0f, utBot, utCx + 24.0f, utBot, cyan, 4.5f);
            dc.DrawText("U 形管液面差 Δh", ux + 14.0f, 88.0f, uw - 28.0f, 18.0f, "Droid Sans Fallback", 12.5f, ink);
            dc.DrawText(leakFault ? "⚠ 漏气：Δh = 0 cm!" : ("Δh = " + LabPresetsCatalog.Fmt1(pa / (1000.0f * gravity) * 100.0f) + " cm"), ux + 14.0f, utBot + 14.0f, uw - 28.0f, 20.0f, "Droid Sans Fallback", 13.0f, leakFault ? red : teal);
            dc.DrawText("h = " + LabPresetsCatalog.Fmt1(depthCm) + " cm | ρ = " + LabPresetsCatalog.Fmt1(rho) + " kg/m^3", 52.0f, 58.0f, 400.0f, 20.0f, "Droid Sans Fallback", 13.5f, amber);
            return;
        }

        if (subMode == 2)
        {
            // 9.3 Atmospheric pressure & suction + Bernoulli wing lift
            bool bernoulli = toggleB;
            if (bernoulli)
            {
                SpringCanvasHelper.DrawBackdrop(dc, w, h, gravity, "9.3 流体压强与流速关系 · 机翼升力与高铁安全线");
                float wx = w * 0.44f;
                float wy = h * 0.50f;
                // True cambered airfoil via DrawPath
                dc.DrawPath("M 0 64 C 20 6 62 4 100 58 C 72 74 26 76 0 64 Z",
                    wx - 110.0f, wy - 24.0f, 220.0f, 56.0f, ParseUtil.ParseColor("#FF244664"), cyan, 2.0f);
                float fFast = animClock * 1.3f - (float)((int)(animClock * 1.3f));
                float fSlow = animClock * 0.65f - (float)((int)(animClock * 0.65f));
                dc.DrawLine(64.0f, wy - 42.0f, w - 64.0f, wy - 42.0f, cyan, 2.0f);
                dc.DrawLine(64.0f, wy + 52.0f, w - 64.0f, wy + 52.0f, amber, 2.0f);
                dc.FillEllipse(64.0f + fFast * (w - 128.0f), wy - 42.0f, 5.0f, 5.0f, cyan);
                dc.FillEllipse(64.0f + fSlow * (w - 128.0f), wy + 52.0f, 5.0f, 5.0f, amber);
                SpringCanvasHelper.DrawArrow(dc, wx, wy - 14.0f, wx, wy - 88.0f, teal, 3.6f);
                dc.DrawText("上表面凸起：流速快 → 压强小", 64.0f, wy - 76.0f, 240.0f, 20.0f, "Droid Sans Fallback", 13.5f, cyan);
                dc.DrawText("下表面平缓：流速慢 → 压强大", 64.0f, wy + 62.0f, 240.0f, 20.0f, "Droid Sans Fallback", 13.5f, amber);
                dc.DrawText("上下压强差产生向上升力！高铁站台安全线同理防压向列车。", 64.0f, h - 56.0f, w - 128.0f, 22.0f, "Droid Sans Fallback", 13.5f, teal);
                return;
            }
            float pIn = Math.Clampf(paramA, 20.0f, 101.3f);
            float pOut = 101.325f;
            bool cupSealed = toggleA;
            float dp = cupSealed ? 0.0f : (pOut - pIn);
            float mmHg = (pOut * 1000.0f) / (13600.0f * gravity) * 1000.0f;
            SpringCanvasHelper.DrawBackdrop(dc, w, h, gravity, "9.3 大气压与压差 · 外部气压压入而非“吸力”");

            // Lifelike cup + straw + ambient atmosphere push arrows
            float cx = w * 0.28f;
            float cupB = h - 68.0f;
            dc.FillRoundedRect(cx - 58.0f, cupB - 80.0f, 116.0f, 80.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#5538BDF8"));
            dc.StrokeRoundedRect(cx - 58.0f, cupB - 118.0f, 116.0f, 118.0f, 6.0f, 6.0f, steel, 2.0f);
            if (cupSealed)
            {
                dc.FillRoundedRect(cx - 64.0f, cupB - 126.0f, 128.0f, 12.0f, 3.0f, 3.0f, red);
            }
            else
            {
                SpringCanvasHelper.DrawArrow(dc, cx - 36.0f, cupB - 156.0f, cx - 36.0f, cupB - 90.0f, amber, 2.6f);
                SpringCanvasHelper.DrawArrow(dc, cx + 36.0f, cupB - 156.0f, cx + 36.0f, cupB - 90.0f, amber, 2.6f);
            }
            // Straw + rising liquid column driven by dp
            dc.StrokeRoundedRect(cx - 10.0f, 78.0f, 20.0f, cupB - 96.0f, 3.0f, 3.0f, ink, 1.8f);
            float colH = 66.0f + Math.Clampf(dp / 85.0f, 0.0f, 1.0f) * 114.0f;
            dc.FillRoundedRect(cx - 7.0f, cupB - 18.0f - colH, 14.0f, colH, 2.0f, 2.0f, cyan);

            dc.DrawText("p_外 = " + LabPresetsCatalog.Fmt1(pOut) + " kPa", w * 0.52f, 96.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
            dc.DrawText("p_内 = " + LabPresetsCatalog.Fmt1(pIn) + " kPa", w * 0.52f, 130.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
            dc.DrawText("净压差 Δp = " + LabPresetsCatalog.Fmt1(dp) + " kPa", w * 0.52f, 168.0f, 240.0f, 24.0f, "Droid Sans Fallback", 16.0f, cupSealed ? red : amber);
            dc.DrawText("托里拆利水银柱 ≈ " + LabPresetsCatalog.Fmt1(mmHg) + " mmHg", w * 0.52f, 208.0f, 280.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
            dc.DrawText("提示：水银管倾斜、变粗均不改变竖直高度。", w * 0.52f, 242.0f, 300.0f, 20.0f, "Droid Sans Fallback", 12.5f, muted);
            if (cupSealed) { dc.DrawText("⚠ 杯口已密封：外界大气压无法压入，吸不上水！", w * 0.52f, 274.0f, 310.0f, 22.0f, "Droid Sans Fallback", 13.5f, red); }
            return;
        }

        if (subMode == 3)
        {
            // 9.4 Buoyancy depth piecewise F_buoy(h) (preserve exact clamp & drag geometry!)
            float hCm = Math.Clampf(paramA, 0.0f, 30.0f);
            float rho = Math.Clampf(paramB, 800.0f, 1400.0f);
            bool cupNotFull = toggleA;
            float imm = Math.Clampf(hCm, 0.0f, 10.0f);
            float vDispL = imm * 0.1f;
            float fBuoy = rho * gravity * (vDispL * 0.001f);
            float gOverflow = cupNotFull ? Math.Clampf(fBuoy - 2.0f, 0.0f, 40.0f) : fBuoy;
            float gBlock = 2.0f * gravity;
            float scaleN = Math.Clampf(gBlock - fBuoy, 0.0f, 40.0f);
            SpringCanvasHelper.DrawBackdrop(dc, w, h, gravity, cupNotFull ? "9.4 溢水杯未装满故障 · G排 偏小导致误判!" : "9.4 绞车浮力实验 · 拖动右侧曲线点观察浸没平台");

            float tx = 64.0f;
            float ty = 136.0f;
            dc.FillRoundedRect(tx, ty, 140.0f, 180.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#4A38BDF8"));
            dc.StrokeRoundedRect(tx, ty - 28.0f, 140.0f, 208.0f, 6.0f, 6.0f, steel, 2.0f);
            float blockBottom = ty + hCm * 5.2f;
            dc.FillRoundedRect(tx + 40.0f, blockBottom - 52.0f, 60.0f, 52.0f, 4.0f, 4.0f, amber);
            dc.DrawText("h = " + LabPresetsCatalog.Fmt1(hCm) + " cm | V排 = " + LabPresetsCatalog.Fmt2(vDispL) + " L", 52.0f, 330.0f, 260.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
            dc.DrawText("F浮 = " + LabPresetsCatalog.Fmt2(fBuoy) + " N | 测力计 = " + LabPresetsCatalog.Fmt2(scaleN) + " N", 52.0f, 354.0f, 270.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
            dc.DrawText("溢水杯 G排 = " + LabPresetsCatalog.Fmt2(gOverflow) + " N" + (cupNotFull ? " (未装满偏小!)" : " (= F浮)"), 52.0f, 378.0f, 290.0f, 20.0f, "Droid Sans Fallback", 12.5f, cupNotFull ? red : teal);

            float ox = w * 0.44f;
            float oy = h * 0.78f;
            float aw = w * 0.48f;
            float ah = h * 0.50f;
            SpringCanvasHelper.DrawArrow(dc, ox, oy, ox + aw, oy, ink, 2.0f);
            SpringCanvasHelper.DrawArrow(dc, ox, oy, ox, oy - ah, ink, 2.0f);
            dc.DrawText("h (cm)", ox + aw - 44.0f, oy + 20.0f, 50.0f, 16.0f, "Droid Sans Fallback", 11.5f, muted);
            dc.DrawText("F浮 (N)", ox - 48.0f, oy - ah - 6.0f, 52.0f, 16.0f, "Droid Sans Fallback", 11.5f, muted);
            float fMax = rho * gravity * 0.001f;
            float platX = ox + (10.0f / 30.0f) * aw * 0.92f;
            float platY = oy - ah * 0.75f;
            int hi = 0;
            while (hi <= 3)
            {
                float hx = ox + ((float)hi / 3.0f) * aw * 0.92f;
                dc.DrawLine(hx, oy - 3.0f, hx, oy + 4.0f, ink, 1.2f);
                dc.DrawText("" + (hi * 10), hx - 8.0f, oy + 6.0f, 26.0f, 15.0f, "Droid Sans Fallback", 10.5f, muted);
                hi = hi + 1;
            }
            int fi = 0;
            while (fi <= 2)
            {
                float fy = oy - ((float)fi * 0.5f) * ah * 0.75f;
                dc.DrawLine(ox - 4.0f, fy, ox + 3.0f, fy, ink, 1.2f);
                dc.DrawText(LabPresetsCatalog.Fmt1(fMax * (float)fi * 0.5f), ox - 40.0f, fy - 7.0f, 34.0f, 15.0f, "Droid Sans Fallback", 10.5f, muted);
                fi = fi + 1;
            }
            float dyG = oy;
            while (dyG > platY + 6.0f)
            {
                dc.DrawLine(platX, dyG, platX, dyG - 5.0f, teal, 1.2f);
                dyG = dyG - 10.0f;
            }
            dc.DrawLine(ox, oy, platX, platY, cyan, 3.0f);
            dc.DrawLine(platX, platY, ox + aw * 0.92f, platY, teal, 3.0f);
            float curX = ox + (hCm / 30.0f) * aw * 0.92f;
            float curY = oy - (fBuoy / fMax) * ah * 0.75f;
            dc.FillEllipse(curX, curY, 11.0f, 11.0f, ParseUtil.ParseColor("#44FFB65E"));
            dc.FillEllipse(curX, curY, 7.0f, 7.0f, amber);
            dc.DrawText("h=10 cm 完全浸没拐点 (可左右拖动曲线)", platX - 52.0f, platY - 26.0f, 220.0f, 18.0f, "Droid Sans Fallback", 12.0f, teal);
            return;
        }

        // 9.5 Float/sink & stone in boat + ice-melting water-level contrast
        bool dropped = toggleA;
        bool iceMode = toggleB;
        if (iceMode)
        {
            SpringCanvasHelper.DrawBackdrop(dc, w, h, gravity, "9.5 冰块熔化液面变化对照 · 纯水不变 vs 盐水上升");
            float lx = w * 0.24f;
            float rx = w * 0.70f;
            float bBot = h - 76.0f;
            // Pure water beaker
            dc.FillRoundedRect(lx - 66.0f, bBot - 110.0f, 132.0f, 110.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#4A38BDF8"));
            dc.StrokeRoundedRect(lx - 66.0f, bBot - 150.0f, 132.0f, 150.0f, 6.0f, 6.0f, cyan, 1.8f);
            dc.FillRoundedRect(lx - 26.0f, bBot - 122.0f, 52.0f, 38.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#AAE8FBFF"));
            dc.DrawText("纯水化冰：Δh = 0.0 mm", lx - 72.0f, bBot + 14.0f, 160.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
            dc.DrawText("V排 = m/ρ水 = V化水", lx - 66.0f, bBot + 36.0f, 160.0f, 18.0f, "Droid Sans Fallback", 11.5f, muted);
            // Brine beaker (water level rises!)
            dc.FillRoundedRect(rx - 66.0f, bBot - 122.0f, 132.0f, 122.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#554CDCC9"));
            dc.StrokeRoundedRect(rx - 66.0f, bBot - 150.0f, 132.0f, 150.0f, 6.0f, 6.0f, amber, 1.8f);
            dc.DrawLine(rx - 66.0f, bBot - 110.0f, rx + 66.0f, bBot - 110.0f, amber, 1.4f);
            dc.FillRoundedRect(rx - 26.0f, bBot - 132.0f, 52.0f, 36.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#AAE8FBFF"));
            dc.DrawText("盐水化冰：液面上升 ↑", rx - 72.0f, bBot + 14.0f, 160.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
            dc.DrawText("V排 = m/ρ盐 < V化水", rx - 66.0f, bBot + 36.0f, 160.0f, 18.0f, "Droid Sans Fallback", 11.5f, teal);
            return;
        }
        SpringCanvasHelper.DrawBackdrop(dc, w, h, gravity, "9.5 浮沉排液比较 · 船载石块抛入水池与密度计");
        dc.DrawText("沉底铁块 V排 = 1.20 L (F浮 = " + LabPresetsCatalog.Fmt1(1.2f * gravity) + " N)", 46.0f, 76.0f, 340.0f, 22.0f, "Droid Sans Fallback", 13.5f, cyan);
        dc.DrawText("漂浮木塞 V排 = 0.01 L (F浮 = " + LabPresetsCatalog.Fmt2(0.01f * gravity) + " N)", 46.0f, 104.0f, 340.0f, 22.0f, "Droid Sans Fallback", 13.5f, muted);
        dc.DrawText("船载 2 kg 石块：V排1 = 2.00 L", 46.0f, 150.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.5f, amber);
        dc.DrawText("沉底石块：V排2 = 0.80 L", 46.0f, 182.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.5f, teal);
        dc.FillRoundedRect(46.0f, 218.0f, 250.0f, 24.0f, 5.0f, 5.0f, amber);
        dc.FillRoundedRect(46.0f, 252.0f, 100.0f, 24.0f, 5.0f, 5.0f, teal);
        dc.DrawText("轮船河入海：F浮=G 不变，吃水变浅；密度计刻度上小下大、上疏下密。", 46.0f, h - 54.0f, w - 92.0f, 22.0f, "Droid Sans Fallback", 12.5f, teal);

        // Lifelike pool + boat + stone graphic on right
        float px = w * 0.52f;
        float pw = w - px - 24.0f;
        float pBot = h - 78.0f;
        float wlY = dropped ? (pBot - 102.0f) : (pBot - 120.0f);
        dc.FillRoundedRect(px, wlY, pw, pBot - wlY, 6.0f, 6.0f, ParseUtil.ParseColor("#4A38BDF8"));
        dc.StrokeRoundedRect(px, 86.0f, pw, pBot - 86.0f, 6.0f, 6.0f, steel, 2.0f);
        dc.DrawLine(px, pBot - 120.0f, px + pw, pBot - 120.0f, amber, 1.3f);
        // Floating boat hull
        float bCx = px + pw * 0.48f;
        float bob = Math.Sinf(animClock * 2.4f) * 2.0f;
        dc.DrawPath("M 0 0 L 100 0 L 82 100 L 18 100 Z", bCx - 54.0f, wlY - 14.0f + bob, 108.0f, 32.0f, ParseUtil.ParseColor("#FF9E6B3A"), amber, 1.5f);
        if (dropped)
        {
            dc.FillEllipse(bCx + 42.0f, pBot - 14.0f, 16.0f, 11.0f, steel);
            dc.DrawText("已扔石沉底！液面下降 Δh = -6.0 mm", px + 10.0f, 96.0f, pw - 20.0f, 22.0f, "Droid Sans Fallback", 13.0f, red);
        }
        else
        {
            dc.FillEllipse(bCx, wlY - 18.0f + bob, 16.0f, 11.0f, steel);
            dc.DrawText("当前：石块在船上 (Δh = 0.0 mm)", px + 10.0f, 96.0f, pw - 20.0f, 22.0f, "Droid Sans Fallback", 13.0f, cyan);
        }
    }
}
