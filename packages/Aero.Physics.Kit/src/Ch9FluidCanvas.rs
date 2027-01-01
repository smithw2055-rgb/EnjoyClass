module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 9 (Pressure & Buoyancy) lifelike animated vector renderer + F_buoy(h) direct plot drag mapper.
// Supports:
// - 9.1 Solid pressure (horizontal / inclined / pressed / vertical wall + ToggleA flat/upright area + sponge dent)
// - 9.2 Liquid pressure (trapezoid / cylinder / narrow tube + U-tube manometer + ToggleA hose leak self-check)
// - 9.3 Atmospheric pressure cup+straw (ToggleA sealed lid) + Bernoulli cambered airfoil lift (ToggleB)
// - 9.4 Winch buoyancy + F_buoy-h bidirectional curve scrubbing + Archimedes 4-step errors (ToggleA unfilled / ToggleB wet bucket)
// - 9.5 3-Mode Cycle (ModeTag % 3): (0) Stone in boat (-6mm), (1) Dynamic floating ice melt (water vs brine), (2) PRJ-06 Hydrometer scale
public class Ch9FluidRenderer
{
    public static float TryMapPlotToDepthCm(float x, float y, float w, float h)
    {
        float ox = w * 0.44f;
        float oy = h * 0.78f;
        float aw = w * 0.48f;
        float ah = h * 0.50f;
        float plotW = aw * 0.92f;
        if (plotW < 20.0f) { return -1.0f; }
        if (x < ox - 12.0f || x > ox + plotW + 14.0f) { return -1.0f; }
        if (y < oy - ah - 24.0f || y > oy + 24.0f) { return -1.0f; }
        float t = Math.Clampf((x - ox) / plotW, 0.0f, 1.0f);
        int halfSteps = (int)(t * 60.0f + 0.5f);
        return (float)halfSteps * 0.5f;
    }

    public static void Render(DrawingContext dc, SpringLabCanvas c, float w, float h)
    {
        int subMode = c.SubMode;
        float gravity = c.Gravity;
        float paramA = c.ParamA;
        float paramB = c.ParamB;
        bool toggleA = c.ToggleA;
        bool toggleB = c.ToggleB;
        int modeTag = c.ModeTag;
        float animClock = c.AnimClock;

        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFD97706");
        uint teal = ParseUtil.ParseColor("#FF0F8B6C");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF5C6670");
        uint red = ParseUtil.ParseColor("#FFC84632");
        uint steel = ParseUtil.ParseColor("#FF6B7B8C");
        uint panel = ParseUtil.ParseColor("#FFF9F6F0");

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
            c.DrawBackdrop(dc, w, h, "9.1 固体压强 · 压力 F_压 与重力 G 分离对照");

            dc.DrawText("模式：" + mName, 44.0f, 74.0f, 300.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
            dc.DrawText("重力 G = " + LabPresetsCatalog.Fmt1(gVal) + " N", 44.0f, 110.0f, 240.0f, 22.0f, "Droid Sans Fallback", 14.5f, amber);
            dc.DrawText("实际压力 F_压 = " + LabPresetsCatalog.Fmt1(fPress) + " N", 44.0f, 144.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.5f, teal);
            dc.DrawText("受力面积 S = " + LabPresetsCatalog.Fmt2(area * 10000.0f) + " cm² (" + (toggleA ? "竖放减半" : "平放") + ")", 44.0f, 178.0f, 300.0f, 22.0f, "Droid Sans Fallback", 13.5f, muted);
            dc.DrawText("压强 p = F/S = " + LabPresetsCatalog.Fmt1(pa) + " Pa", 44.0f, 210.0f, 320.0f, 24.0f, "Droid Sans Fallback", 15.5f, ink);

            float barMax = 240.0f;
            dc.FillRoundedRect(44.0f, 252.0f, Math.Clampf(gVal / 50.0f, 0.04f, 1.0f) * barMax, 22.0f, 5.0f, 5.0f, amber);
            dc.DrawText("G", 24.0f, 255.0f, 18.0f, 18.0f, "Consolas", 12.0f, amber);
            dc.FillRoundedRect(44.0f, 284.0f, Math.Clampf(fPress / 50.0f, 0.04f, 1.0f) * barMax, 22.0f, 5.0f, 5.0f, teal);
            dc.DrawText("F", 24.0f, 287.0f, 18.0f, 18.0f, "Consolas", 12.0f, teal);

            float vx = w * 0.56f;
            float vw = w - vx - 24.0f;
            dc.FillRoundedRect(vx, 72.0f, vw, h - 118.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(vx, 72.0f, vw, h - 118.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
            float vcx = vx + vw * 0.5f;
            float spY = h - 106.0f;
            if (pMode == 3)
            {
                float wallX = vx + vw - 44.0f;
                dc.FillRect(wallX, 98.0f, 22.0f, h - 166.0f, steel);
                dc.FillRoundedRect(wallX - 54.0f, h * 0.46f - 28.0f, 52.0f, 56.0f, 5.0f, 5.0f, amber);
                c.DrawArrow(dc, wallX - 134.0f, h * 0.46f, wallX - 56.0f, h * 0.46f, cyan, 3.2f);
                c.DrawArrow(dc, wallX - 28.0f, h * 0.46f, wallX - 28.0f, h * 0.46f + 56.0f, amber, 2.4f);
                dc.DrawText("墙面压力仅由水平推力决定", vx + 16.0f, h - 72.0f, vw - 32.0f, 20.0f, "Droid Sans Fallback", 12.0f, teal);
            }
            else
            {
                float dent = Math.Clampf(pa / 4000.0f * 24.0f, 4.0f, 26.0f);
                dc.FillRoundedRect(vx + 22.0f, spY, vw - 44.0f, 40.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#5538BDF8"));
                dc.StrokeRoundedRect(vx + 22.0f, spY, vw - 44.0f, 40.0f, 6.0f, 6.0f, cyan, 1.5f);
                float brickW = toggleA ? 46.0f : 96.0f;
                float brickH = toggleA ? 78.0f : 42.0f;
                dc.FillRoundedRect(vcx - brickW * 0.5f, spY - brickH + dent, brickW, brickH, 5.0f, 5.0f, amber);
                c.DrawArrow(dc, vcx, spY - brickH + dent - 32.0f, vcx, spY - brickH + dent - 2.0f, cyan, 2.8f);
                dc.DrawText("海绵凹陷深度随压强 p 增大而加深", vx + 16.0f, h - 62.0f, vw - 32.0f, 18.0f, "Droid Sans Fallback", 11.5f, cyan);
            }
            return;
        }

        if (subMode == 1)
        {
            // 9.2 Liquid pressure: true trapezoid, cylinder, narrow tube + U-tube manometer + ripple shimmer
            float depthCm = Math.Clampf(paramA, 0.0f, 50.0f);
            float rho = Math.Clampf(paramB, 800.0f, 1400.0f);
            bool leakFault = toggleA;
            float pa = rho * gravity * (depthCm / 100.0f);
            c.DrawBackdrop(dc, w, h, leakFault ? "9.2 微压计漏气排查 · 橡皮膜漏气则 U 形管液面差 Δh=0!" : "9.2 异形连通器 · 等深处 p = ρgh 完全一致");
            float baseY = h * 0.76f;
            float fillH = depthCm * 2.4f;
            float vx0 = w * 0.17f;
            float vx1 = w * 0.37f;
            float vx2 = w * 0.54f;
            float rip = Math.Sinf(animClock * 3.0f) * 1.4f;

            // 1. Wide-top trapezoid vessel
            dc.DrawPath("M 0 0 L 100 0 L 76 100 L 24 100 Z", vx0 - 60.0f, baseY - fillH, 120.0f, fillH, ParseUtil.ParseColor("#6638BDF8"), 0u, 0.0f);
            if (fillH > 4.0f) { dc.DrawLine(vx0 - 54.0f, baseY - fillH + rip, vx0 + 54.0f, baseY - fillH - rip, cyan, 1.5f); }
            dc.DrawPath("M 0 0 L 100 0 L 76 100 L 24 100 Z", vx0 - 66.0f, baseY - 142.0f, 132.0f, 142.0f, 0u, steel, 2.0f);
            dc.DrawText("上宽下窄", vx0 - 28.0f, baseY + 8.0f, 64.0f, 18.0f, "Droid Sans Fallback", 12.0f, muted);
            dc.DrawText(LabPresetsCatalog.Fmt1(pa) + " Pa", vx0 - 38.0f, baseY + 26.0f, 84.0f, 18.0f, "Droid Sans Fallback", 12.0f, cyan);

            // 2. Straight cylinder vessel
            dc.FillRoundedRect(vx1 - 36.0f, baseY - fillH, 72.0f, fillH, 3.0f, 3.0f, ParseUtil.ParseColor("#6638BDF8"));
            if (fillH > 4.0f) { dc.DrawLine(vx1 - 33.0f, baseY - fillH - rip, vx1 + 33.0f, baseY - fillH + rip, cyan, 1.5f); }
            dc.StrokeRoundedRect(vx1 - 36.0f, baseY - 142.0f, 72.0f, 142.0f, 4.0f, 4.0f, steel, 2.0f);
            dc.DrawText("直筒", vx1 - 16.0f, baseY + 8.0f, 44.0f, 18.0f, "Droid Sans Fallback", 12.0f, muted);
            dc.DrawText(LabPresetsCatalog.Fmt1(pa) + " Pa", vx1 - 36.0f, baseY + 26.0f, 84.0f, 18.0f, "Droid Sans Fallback", 12.0f, cyan);

            // 3. Narrow tube vessel
            dc.FillRoundedRect(vx2 - 14.0f, baseY - fillH, 28.0f, fillH, 2.0f, 2.0f, ParseUtil.ParseColor("#6638BDF8"));
            dc.StrokeRoundedRect(vx2 - 14.0f, baseY - 142.0f, 28.0f, 142.0f, 3.0f, 3.0f, steel, 2.0f);
            dc.DrawText("细管", vx2 - 16.0f, baseY + 8.0f, 44.0f, 18.0f, "Droid Sans Fallback", 12.0f, muted);
            dc.DrawText(LabPresetsCatalog.Fmt1(pa) + " Pa", vx2 - 34.0f, baseY + 26.0f, 84.0f, 18.0f, "Droid Sans Fallback", 12.0f, cyan);

            float rx = 28.0f;
            dc.DrawLine(rx, baseY - 120.0f, rx, baseY, steel, 1.5f);
            int di = 0;
            while (di <= 5)
            {
                float ry = baseY - (float)di * 24.0f;
                dc.DrawLine(rx - 4.0f, ry, rx + 5.0f, ry, ink, 1.2f);
                dc.DrawText("" + (di * 10), rx - 22.0f, ry - 7.0f, 20.0f, 14.0f, "Droid Sans Fallback", 9.5f, muted);
                di = di + 1;
            }
            float markerY = baseY - fillH;
            dc.DrawLine(rx + 6.0f, markerY, vx2 + 22.0f, markerY, amber, 1.4f);

            float ux = w * 0.68f;
            float uw = w - ux - 22.0f;
            dc.FillRoundedRect(ux, 72.0f, uw, h - 118.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(ux, 72.0f, uw, h - 118.0f, 10.0f, 10.0f, leakFault ? red : cyan, 1.3f);
            float utCx = ux + uw * 0.5f;
            float utBot = h - 108.0f;
            float dhPx = leakFault ? 0.0f : Math.Clampf(pa / 6000.0f * 42.0f, 0.0f, 42.0f);
            dc.DrawLine(utCx - 24.0f, 114.0f, utCx - 24.0f, utBot, steel, 8.0f);
            dc.DrawLine(utCx + 24.0f, 114.0f, utCx + 24.0f, utBot, steel, 8.0f);
            dc.DrawLine(utCx - 24.0f, utBot, utCx + 24.0f, utBot, steel, 8.0f);
            dc.DrawLine(utCx - 24.0f, utBot - 52.0f + dhPx, utCx - 24.0f, utBot, cyan, 4.5f);
            dc.DrawLine(utCx + 24.0f, utBot - 52.0f - dhPx, utCx + 24.0f, utBot, cyan, 4.5f);
            dc.DrawLine(utCx - 24.0f, utBot, utCx + 24.0f, utBot, cyan, 4.5f);
            dc.DrawText("U 形管液面差 Δh", ux + 14.0f, 84.0f, uw - 28.0f, 18.0f, "Droid Sans Fallback", 12.5f, ink);
            dc.DrawText(leakFault ? "注意 漏气：Δh = 0 cm!" : ("Δh = " + LabPresetsCatalog.Fmt1(pa / (1000.0f * gravity) * 100.0f) + " cm"), ux + 14.0f, utBot + 14.0f, uw - 28.0f, 20.0f, "Droid Sans Fallback", 13.0f, leakFault ? red : teal);
            dc.DrawText("h = " + LabPresetsCatalog.Fmt1(depthCm) + " cm | ρ = " + LabPresetsCatalog.Fmt1(rho) + " kg/m³", 52.0f, 56.0f, 400.0f, 20.0f, "Droid Sans Fallback", 13.5f, amber);
            return;
        }

        if (subMode == 2)
        {
            // 9.3 Atmospheric pressure & suction + Bernoulli cambered wing lift
            bool bernoulli = toggleB;
            if (bernoulli)
            {
                float vBot = 12.0f;
                float vTop = Math.Clampf(14.0f + (101.3f - paramA) * 0.25f, 14.0f, 34.0f);
                float liftPa = 0.5f * 1.29f * (vTop * vTop - vBot * vBot);
                c.DrawBackdrop(dc, w, h, "9.3 流体压强与流速关系 · 机翼升力与高铁安全线");
                float wx = w * 0.48f;
                float wy = h * 0.50f;
                dc.DrawPath("M 0 64 C 20 6 62 4 100 58 C 72 74 26 76 0 64 Z",
                    wx - 110.0f, wy - 24.0f, 220.0f, 56.0f, ParseUtil.ParseColor("#FFDCEEF3"), cyan, 2.0f);
                dc.DrawLine(64.0f, wy - 42.0f, w - 64.0f, wy - 42.0f, cyan, 2.0f);
                dc.DrawLine(64.0f, wy + 52.0f, w - 64.0f, wy + 52.0f, amber, 2.0f);
                int pi = 0;
                while (pi < 3)
                {
                    float topPh = animClock * (0.45f + vTop * 0.03f) + (float)pi * 0.33f;
                    float botPh = animClock * 0.55f + (float)pi * 0.33f;
                    float tx = 64.0f + (topPh - (float)((int)topPh)) * (w - 128.0f);
                    float bx = 64.0f + (botPh - (float)((int)botPh)) * (w - 128.0f);
                    dc.FillEllipse(tx, wy - 42.0f, 4.5f, 4.5f, cyan);
                    dc.FillEllipse(bx, wy + 52.0f, 4.0f, 4.0f, amber);
                    pi = pi + 1;
                }
                c.DrawArrow(dc, wx, wy - 14.0f, wx, wy - 86.0f, teal, 3.6f);
                dc.DrawText("上表面凸起：流速快 v_上 = " + LabPresetsCatalog.Fmt1(vTop) + " m/s → 压强小", 56.0f, 74.0f, 420.0f, 20.0f, "Droid Sans Fallback", 13.5f, cyan);
                dc.DrawText("下表面平缓：流速慢 v_下 = " + LabPresetsCatalog.Fmt1(vBot) + " m/s → 压强大", 56.0f, wy + 62.0f, 420.0f, 20.0f, "Droid Sans Fallback", 13.5f, amber);
                dc.DrawText("向上升力压强差 Δp = " + LabPresetsCatalog.Fmt1(liftPa) + " Pa（高铁安全线同理）", 56.0f, h - 66.0f, w - 112.0f, 22.0f, "Droid Sans Fallback", 14.0f, teal);
                return;
            }
            float pIn = Math.Clampf(paramA, 20.0f, 101.3f);
            float pOut = 101.325f;
            bool cupSealed = toggleA;
            float dp = cupSealed ? 0.0f : (pOut - pIn);
            float mmHg = (pOut * 1000.0f) / (13600.0f * gravity) * 1000.0f;
            c.DrawBackdrop(dc, w, h, "9.3 大气压与压差 · 外部气压压入而非“吸力”");

            float cx = w * 0.28f;
            float cupB = h - 74.0f;
            dc.FillRoundedRect(cx - 58.0f, cupB - 80.0f, 116.0f, 80.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#5538BDF8"));
            dc.StrokeRoundedRect(cx - 58.0f, cupB - 118.0f, 116.0f, 118.0f, 6.0f, 6.0f, steel, 2.0f);
            if (cupSealed)
            {
                dc.FillRoundedRect(cx - 64.0f, cupB - 126.0f, 128.0f, 12.0f, 3.0f, 3.0f, red);
            }
            else
            {
                c.DrawArrow(dc, cx - 36.0f, cupB - 156.0f, cx - 36.0f, cupB - 90.0f, amber, 2.6f);
                c.DrawArrow(dc, cx + 36.0f, cupB - 156.0f, cx + 36.0f, cupB - 90.0f, amber, 2.6f);
            }
            dc.StrokeRoundedRect(cx - 10.0f, 76.0f, 20.0f, cupB - 94.0f, 3.0f, 3.0f, ink, 1.8f);
            float colH = 66.0f + Math.Clampf(dp / 85.0f, 0.0f, 1.0f) * 110.0f;
            dc.FillRoundedRect(cx - 7.0f, cupB - 18.0f - colH, 14.0f, colH, 2.0f, 2.0f, cyan);

            dc.DrawText("p_外 = " + LabPresetsCatalog.Fmt1(pOut) + " kPa", w * 0.52f, 92.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
            dc.DrawText("p_内 = " + LabPresetsCatalog.Fmt1(pIn) + " kPa", w * 0.52f, 126.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
            dc.DrawText("净压差 Δp = " + LabPresetsCatalog.Fmt1(dp) + " kPa", w * 0.52f, 164.0f, 240.0f, 24.0f, "Droid Sans Fallback", 16.0f, cupSealed ? red : amber);
            dc.DrawText("托里拆利水银柱 ≈ " + LabPresetsCatalog.Fmt1(mmHg) + " mmHg", w * 0.52f, 204.0f, 280.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
            dc.DrawText("提示：水银管倾斜、变粗均不改变竖直高度。", w * 0.52f, 238.0f, 300.0f, 20.0f, "Droid Sans Fallback", 12.5f, muted);
            if (cupSealed) { dc.DrawText("注意 杯口已密封：外界大气压无法压入，吸不上水！", w * 0.52f, 270.0f, 310.0f, 22.0f, "Droid Sans Fallback", 13.5f, red); }
            return;
        }

        if (subMode == 3)
        {
            // 9.4 Buoyancy depth piecewise F_buoy(h) + suspended spring scale + overflow beaker v3.1 + Archimedes 4-step errors
            float hCm = Math.Clampf(paramA, 0.0f, 30.0f);
            float rho = Math.Clampf(paramB, 800.0f, 1400.0f);
            bool cupUnfilled = toggleA;
            bool wetBucketErr = toggleB;
            float imm = Math.Clampf(hCm, 0.0f, 10.0f);
            float vDispL = imm * 0.1f;
            float fBuoy = rho * gravity * (vDispL * 0.001f);
            float gDisp = cupUnfilled ? (fBuoy * 0.72f) : fBuoy;
            if (wetBucketErr) { gDisp = Math.Clampf(gDisp - 0.25f, 0.0f, 40.0f); }
            float gBlock = 2.0f * gravity;
            float scaleN = Math.Clampf(gBlock - fBuoy, 0.0f, 40.0f);
            c.DrawBackdrop(dc, w, h, (cupUnfilled || wetBucketErr) ? "9.4 阿基米德误差排查 · 溢水杯未满/湿桶倒序导致 G排 < F浮" : "9.4 绞车浮力实验 · 拖动右侧曲线点反向回放绞车");

            float tx = 60.0f;
            float ty = 132.0f;
            float risePx = vDispL * 14.0f;
            float blockBottom = ty + hCm * 4.9f;
            float blockTop = blockBottom - 50.0f;
            float blockCx = tx + 70.0f;
            float blockCy = blockTop + 25.0f;

            // Retort stand vertical pole & horizontal crossbar suspending the spring scale
            float barY = ty - 92.0f;
            Wireframe3DApparatus.DrawRetortStand3D(dc, tx - 26.0f, ty + 168.0f, barY - 12.0f, barY, blockCx + 18.0f);
            ApparatusGlasswareV3.DrawSpringScale3DV3(dc, blockCx, barY, 22.0f, 46.0f,
                Math.Clampf(scaleN / Math.Maxf(gBlock, 1.0f), 0.10f, 0.90f),
                LabPresetsCatalog.Fmt2(scaleN) + " N");

            // v3.1 Overflow Beaker + Catch Beaker for displaced water
            bool pouring = !cupUnfilled && imm > 0.2f;
            ApparatusGlasswareV3.DrawBeaker3DV3(dc, tx + 166.0f, ty + 106.0f, 52.0f, 62.0f,
                Math.Clampf(vDispL * 0.65f, 0.06f, 0.82f),
                ParseUtil.ParseColor("#4A38BDF8"), steel, false);
            ApparatusGlasswareV3.DrawOverflowBeaker3DV3(dc, tx, ty - 26.0f, 140.0f, 194.0f,
                Math.Clampf((168.0f + risePx) / 194.0f, 0.2f, 0.90f),
                ParseUtil.ParseColor("#4A38BDF8"), steel, pouring, tx + 190.0f, ty + 144.0f);

            // Suspension string from spring scale J-hook down to 3D wireframe submerged block + F_buoy/G vectors
            dc.DrawLine(blockCx, barY + 72.0f, blockCx, blockTop, ink, 1.5f);
            Wireframe3DApparatus.DrawWireBox3D(dc, tx + 40.0f, blockTop, 60.0f, 50.0f, 18.0f,
                ParseUtil.ParseColor("#99D98A2B"), ParseUtil.ParseColor("#66E8A66A"), ParseUtil.ParseColor("#AA9B5D28"),
                amber, Wireframe3DApparatus.HiddenInk());
            if (fBuoy > 0.2f) { c.DrawArrow(dc, blockCx - 10.0f, blockCy, blockCx - 10.0f, blockCy - Math.Clampf(fBuoy * 3.4f, 12.0f, 52.0f), teal, 3.0f); }
            c.DrawArrow(dc, blockCx + 10.0f, blockCy, blockCx + 10.0f, blockCy + 42.0f, amber, 2.8f);

            dc.DrawText("h = " + LabPresetsCatalog.Fmt1(hCm) + " cm | V排 = " + LabPresetsCatalog.Fmt2(vDispL) + " L", 44.0f, 308.0f, 260.0f, 20.0f, "Droid Sans Fallback", 12.8f, cyan);
            dc.DrawText("F浮 = " + LabPresetsCatalog.Fmt2(fBuoy) + " N | 测力计 = " + LabPresetsCatalog.Fmt2(scaleN) + " N", 44.0f, 330.0f, 270.0f, 20.0f, "Droid Sans Fallback", 12.8f, amber);
            dc.DrawText("溢水杯 G排 = " + LabPresetsCatalog.Fmt2(gDisp) + " N" + (cupUnfilled ? " (注意 未装满偏小!)" : (wetBucketErr ? " (注意 湿桶倒序偏小!)" : " (= F浮)")),
                44.0f, 352.0f, 310.0f, 20.0f, "Droid Sans Fallback", 12.2f, (cupUnfilled || wetBucketErr) ? red : teal);

            float ox = w * 0.44f;
            float oy = h * 0.78f;
            float aw = w * 0.48f;
            float ah = h * 0.50f;
            c.DrawArrow(dc, ox, oy, ox + aw, oy, ink, 2.0f);
            c.DrawArrow(dc, ox, oy, ox, oy - ah, ink, 2.0f);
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
            dc.DrawLine(curX, oy, curX, curY, amber, 1.4f);
            float glowR = 8.0f + Math.Absf(Math.Sinf(animClock * 3.8f)) * 2.5f;
            dc.FillEllipse(curX, curY, glowR, glowR, amber);
            dc.DrawText("h=10 cm 完全浸没拐点 (可左右拖拽)", platX - 52.0f, platY - 26.0f, 220.0f, 18.0f, "Droid Sans Fallback", 12.0f, teal);
            return;
        }

        // 9.5 Float/Sink 3-Mode Cycle (ModeTag % 3):
        //   0 = Stone in Boat (-6mm), 1 = Dynamic Floating Ice Melt (water vs brine), 2 = PRJ-06 Hydrometer Non-Uniform Scale
        int sub95 = modeTag % 3;
        if (sub95 == 1)
        {
            float rho = Math.Clampf(paramB, 1000.0f, 1400.0f);
            float vDispL = 1.0f / (rho / 1000.0f);
            float vMeltL = 1.0f;
            float deltaMm = ((vMeltL - vDispL) * 0.001f / 0.20f) * 1000.0f;
            bool melted = toggleA;
            c.DrawBackdrop(dc, w, h, "9.5 冰块融化沙箱 · 纯水不变 (Δh=0) vs 浓盐水上升");

            dc.DrawText("漂浮纯冰质量 m = 1.0 kg | 液体密度 ρ = " + LabPresetsCatalog.Fmt1(rho) + " kg/m³", 44.0f, 74.0f, 440.0f, 22.0f, "Droid Sans Fallback", 14.0f, cyan);
            dc.DrawText("融化前排液 V_排 = " + LabPresetsCatalog.Fmt2(vDispL) + " L", 44.0f, 110.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.5f, amber);
            dc.DrawText("化水后体积 V_水 = 1.00 L", 44.0f, 142.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.5f, teal);
            dc.FillRoundedRect(44.0f, 180.0f, vDispL * 200.0f, 24.0f, 5.0f, 5.0f, amber);
            dc.FillRoundedRect(44.0f, 214.0f, vMeltL * 200.0f, 24.0f, 5.0f, 5.0f, teal);
            string resTxt = !melted ? "点击左侧「扔石/融冰」触发冰块融化..." : (deltaMm < 0.05f ? "纯水中融化：V_水 = V_排，液面保持不变 (0.0 mm)！" : ("浓盐水中融化：V_水 > V_排，液面上升 +" + LabPresetsCatalog.Fmt2(deltaMm) + " mm！"));
            dc.DrawText(resTxt, 44.0f, 268.0f, w * 0.54f, 44.0f, "Droid Sans Fallback", 13.8f, deltaMm > 0.05f && melted ? amber : teal);

            // Live beaker on right showing pre-melt waterline vs post-melt waterline (v3.1 double-walled beaker)
            float bx = w * 0.74f;
            float bBot = h - 78.0f;
            float baseLevel = 112.0f;
            float rise = (melted && deltaMm > 0.05f) ? Math.Clampf(deltaMm * 14.0f, 6.0f, 26.0f) : 0.0f;
            ApparatusGlasswareV3.DrawBeaker3DV3(dc, bx - 68.0f, bBot - 156.0f, 136.0f, 156.0f,
                Math.Clampf((baseLevel + rise) / 156.0f, 0.2f, 0.90f),
                rho > 1050.0f ? ParseUtil.ParseColor("#554CDCC9") : ParseUtil.ParseColor("#4A38BDF8"), steel, true);
            dc.DrawLine(bx - 68.0f, bBot - baseLevel, bx + 68.0f, bBot - baseLevel, amber, 1.5f);
            if (!melted)
            {
                float bob = Math.Sinf(animClock * 2.5f) * 2.0f;
                Wireframe3DApparatus.DrawWireBox3D(dc, bx - 28.0f, bBot - baseLevel - 16.0f + bob, 56.0f, 40.0f, 14.0f,
                    ParseUtil.ParseColor("#BBE8FBFF"), ParseUtil.ParseColor("#DDFFFFFF"), ParseUtil.ParseColor("#99BFE6F7"),
                    ink, Wireframe3DApparatus.HiddenInk());
            }
            dc.DrawText(melted ? ("液面变化 +" + LabPresetsCatalog.Fmt2(deltaMm) + " mm") : "冰块漂浮中 (黄线为原液面)", bx - 76.0f, bBot + 10.0f, 160.0f, 20.0f, "Droid Sans Fallback", 12.0f, rise > 0.5f ? amber : cyan);
            return;
        }

        if (sub95 == 2)
        {
            // PRJ-06 Hydrometer non-uniform scale: h = 10 / rho (for m=20g, S=2cm²)
            float curRhoG = Math.Clampf(paramB, 800.0f, 1400.0f) / 1000.0f;
            float curH = 10.0f / curRhoG;
            c.DrawBackdrop(dc, w, h, "PRJ-06 简易密度计 · 上小下大、上疏下密刻度标定");
            float sx = w * 0.28f;
            float bTop = 136.0f;
            ApparatusGlasswareV3.DrawBeaker3DV3(dc, sx - 68.0f, bTop - 28.0f, 136.0f, 218.0f, 0.84f,
                ParseUtil.ParseColor("#4538BDF8"), steel, true);
            float bob = Math.Sinf(animClock * 2.4f) * 2.0f;
            float stemBot = bTop + curH * 13.5f + bob;
            dc.FillRoundedRect(sx - 10.0f, stemBot - 196.0f, 20.0f, 196.0f, 6.0f, 6.0f, ink);
            dc.FillEllipse(sx, stemBot, 14.0f, 14.0f, amber);

            // Non-uniform calibration marks: 0.8, 1.0, 1.2, 1.4 g/cm³
            float[] rhos = new float[4];
            rhos[0] = 0.8f; rhos[1] = 1.0f; rhos[2] = 1.2f; rhos[3] = 1.4f;
            int ri = 0;
            while (ri < 4)
            {
                float hMark = 10.0f / rhos[ri];
                float my = stemBot - hMark * 13.5f;
                dc.DrawLine(sx + 10.0f, my, sx + 30.0f, my, cyan, 1.8f);
                dc.DrawText(LabPresetsCatalog.Fmt1(rhos[ri]), sx + 34.0f, my - 7.0f, 36.0f, 16.0f, "Droid Sans Fallback", 11.0f, cyan);
                ri = ri + 1;
            }
            dc.DrawLine(sx - 66.0f, bTop, sx + 66.0f, bTop, amber, 1.4f);

            float rx = w * 0.50f;
            float rw = w - rx - 22.0f;
            dc.FillRoundedRect(rx, 80.0f, rw, h - 130.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(rx, 80.0f, rw, h - 130.0f, 10.0f, 10.0f, cyan, 1.2f);
            dc.DrawText("当前液体 ρ = " + LabPresetsCatalog.Fmt2(curRhoG) + " g/cm³", rx + 16.0f, 104.0f, rw - 32.0f, 24.0f, "Droid Sans Fallback", 15.5f, cyan);
            dc.DrawText("浸入深度 h = m/(ρS) = " + LabPresetsCatalog.Fmt2(curH) + " cm", rx + 16.0f, 142.0f, rw - 32.0f, 24.0f, "Droid Sans Fallback", 15.5f, amber);
            dc.DrawText("Δh(0.8→1.0) = 2.50 cm  >  Δh(1.0→1.2) = 1.67 cm", rx + 16.0f, 188.0f, rw - 32.0f, 22.0f, "Droid Sans Fallback", 13.2f, teal);
            dc.DrawText("漂浮时 F_浮 = G 恒定，浸深 h 与液体密度 ρ 成反比 → 刻度上小下大、上疏下密。", rx + 16.0f, 226.0f, rw - 32.0f, 48.0f, "Droid Sans Fallback", 12.5f, muted);
            return;
        }

        // sub95 == 0: Stone in Boat + Iron vs Cork comparison
        bool dropped = toggleA;
        c.DrawBackdrop(dc, w, h, "9.5 浮沉排液比较 · 船载石块抛入水池 (-6.0 mm)");
        dc.DrawText("沉底铁块 V排 = 1.20 L (F浮 = " + LabPresetsCatalog.Fmt1(1.2f * gravity) + " N)", 46.0f, 74.0f, 340.0f, 22.0f, "Droid Sans Fallback", 13.5f, cyan);
        dc.DrawText("漂浮木塞 V排 = 0.01 L (F浮 = " + LabPresetsCatalog.Fmt2(0.01f * gravity) + " N)", 46.0f, 102.0f, 340.0f, 22.0f, "Droid Sans Fallback", 13.5f, muted);
        dc.DrawText("船载 2 kg 石块：V排1 = 2.00 L", 46.0f, 146.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.5f, amber);
        dc.DrawText("沉底石块：V排2 = 0.80 L", 46.0f, 178.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.5f, teal);
        dc.FillRoundedRect(46.0f, 214.0f, 240.0f, 24.0f, 5.0f, 5.0f, amber);
        dc.FillRoundedRect(46.0f, 248.0f, 96.0f, 24.0f, 5.0f, 5.0f, teal);
        dc.DrawText("轮船河入海：F浮=G 不变，吃水变浅；点「切换档位」体验融冰与密度计。", 46.0f, h - 62.0f, w - 92.0f, 22.0f, "Droid Sans Fallback", 12.2f, teal);

        float px = w * 0.52f;
        float pw = w - px - 24.0f;
        float pBot = h - 82.0f;
        float wlY = dropped ? (pBot - 100.0f) : (pBot - 118.0f);
        dc.FillRoundedRect(px, wlY, pw, pBot - wlY, 6.0f, 6.0f, ParseUtil.ParseColor("#4A38BDF8"));
        dc.StrokeRoundedRect(px, 84.0f, pw, pBot - 84.0f, 6.0f, 6.0f, steel, 2.0f);
        dc.DrawLine(px, pBot - 118.0f, px + pw, pBot - 118.0f, amber, 1.3f);
        float bCx = px + pw * 0.48f;
        float bob0 = Math.Sinf(animClock * 2.4f) * 2.0f;
        dc.DrawPath("M 0 0 L 100 0 L 82 100 L 18 100 Z", bCx - 54.0f, wlY - 14.0f + bob0, 108.0f, 32.0f, ParseUtil.ParseColor("#FF9E6B3A"), amber, 1.5f);
        if (dropped)
        {
            dc.FillEllipse(bCx + 42.0f, pBot - 14.0f, 16.0f, 11.0f, steel);
            dc.DrawText("已扔石沉底！液面下降 Δh = -6.0 mm", px + 10.0f, 94.0f, pw - 20.0f, 22.0f, "Droid Sans Fallback", 13.0f, red);
        }
        else
        {
            dc.FillEllipse(bCx, wlY - 18.0f + bob0, 16.0f, 11.0f, steel);
            dc.DrawText("当前：石块在船上 (Δh = 0.0 mm)", px + 10.0f, 94.0f, pw - 20.0f, 22.0f, "Droid Sans Fallback", 13.0f, cyan);
        }
    }
}
