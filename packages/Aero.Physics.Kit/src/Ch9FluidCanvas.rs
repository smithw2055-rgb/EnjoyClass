module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 9 (Pressure & Buoyancy) animated vector renderer with:
// - 9.2 U-tube air-leak self-check (ToggleA) + live liquid surface shimmer
// - 9.3 Bernoulli airfoil lift profile (ToggleB) + flowing streamlines
// - 9.4 Bidirectional F_buoy-h plot <-> winch scrubbing + Archimedes 4-step errors + buoyancy/gravity vectors
// - 9.5 ModeTag cycling: (0) Stone-in-boat (-6mm), (1) Floating ice melt (water vs brine), (2) PRJ-06 Hydrometer scale
public class Ch9FluidRenderer
{
    public static float TryMapPlotToDepthCm(float x, float y, float w, float h)
    {
        float ox = w * 0.44f;
        float oy = h * 0.76f;
        float aw = w * 0.48f;
        float ah = h * 0.48f;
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
        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF4CDCC9");
        uint ink = ParseUtil.ParseColor("#FFE8F4FC");
        uint muted = ParseUtil.ParseColor("#FF9DB1C6");
        uint red = ParseUtil.ParseColor("#FFFF6B6B");
        uint steel = ParseUtil.ParseColor("#FF7A95AC");
        uint panel = ParseUtil.ParseColor("#FF142434");

        if (c.SubMode == 0)
        {
            int pMode = c.ModeTag; // 0=horiz, 1=inclined, 2=pressed, 3=wall
            float gVal = 2.0f * c.Gravity;
            float extra = Math.Clampf(c.ParamA, 0.0f, 30.0f);
            float deg = Math.Clampf(c.ParamB, 0.0f, 45.0f);
            float fPress = pMode == 0 ? gVal : (pMode == 1 ? gVal * Math.Cosf(deg * 0.01745329252f) : (pMode == 2 ? gVal + extra : extra));
            float pa = fPress / 0.01f;
            string mName = pMode == 0 ? "水平自由放置" : (pMode == 1 ? "斜面放置 (" + LabPresetsCatalog.Fmt1(deg) + "°)" : (pMode == 2 ? "手向下按压" : "水平压竖直墙"));
            c.DrawBackdrop(dc, w, h, "9.1 固体压强 · 压力 F_压 与重力 G 分离对照");
            dc.DrawText("模式：" + mName, 56.0f, 82.0f, 300.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
            dc.DrawText("重力 G = " + LabPresetsCatalog.Fmt1(gVal) + " N", 56.0f, 124.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
            dc.DrawText("实际压力 F_压 = " + LabPresetsCatalog.Fmt1(fPress) + " N", 56.0f, 160.0f, 260.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
            dc.DrawText("压强 p = F/S = " + LabPresetsCatalog.Fmt1(pa) + " Pa (S=0.01 m^2)", 56.0f, 196.0f, 340.0f, 22.0f, "Droid Sans Fallback", 15.0f, ink);
            float barMax = 260.0f;
            dc.FillRoundedRect(56.0f, 244.0f, Math.Clampf(gVal / 50.0f, 0.04f, 1.0f) * barMax, 24.0f, 5.0f, 5.0f, amber);
            dc.FillRoundedRect(56.0f, 280.0f, Math.Clampf(fPress / 50.0f, 0.04f, 1.0f) * barMax, 24.0f, 5.0f, 5.0f, teal);
            return;
        }
        if (c.SubMode == 1)
        {
            float depthCm = Math.Clampf(c.ParamA, 0.0f, 50.0f);
            float rho = Math.Clampf(c.ParamB, 800.0f, 1400.0f);
            bool airLeak = c.ToggleA;
            float pa = rho * c.Gravity * (depthCm / 100.0f);
            float utubeCm = airLeak ? 0.0f : (pa / (1000.0f * c.Gravity) * 100.0f);
            c.DrawBackdrop(dc, w, h, airLeak ? "9.2 U形管气密性自检 · 软管漏气故障" : "9.2 异形连通器 · 等深处 p = ρgh 完全一致");
            int v = 0;
            while (v < 3)
            {
                float vx = 100.0f + (float)v * 185.0f;
                float fillH = depthCm * 2.5f;
                float baseY = h * 0.75f;
                float topW = v == 0 ? 120.0f : (v == 1 ? 80.0f : 34.0f);
                dc.FillRoundedRect(vx - topW * 0.5f, baseY - fillH, topW, fillH, 4.0f, 4.0f, ParseUtil.ParseColor("#6638BDF8"));
                // Subtle animated water surface ripple line
                float rip = Math.Sinf(c.AnimClock * 3.0f + (float)v * 1.4f) * 1.5f;
                if (fillH > 4.0f) { dc.DrawLine(vx - topW * 0.45f, baseY - fillH + rip, vx + topW * 0.45f, baseY - fillH - rip, cyan, 1.5f); }
                dc.StrokeRoundedRect(vx - topW * 0.5f, baseY - 144.0f, topW, 144.0f, 4.0f, 4.0f, steel, 2.0f);
                string lbl = v == 0 ? "上宽下窄" : (v == 1 ? "直筒" : "细管");
                dc.DrawText(lbl, vx - 28.0f, baseY + 8.0f, 64.0f, 18.0f, "Droid Sans Fallback", 12.5f, muted);
                dc.DrawText(LabPresetsCatalog.Fmt1(pa) + " Pa", vx - 40.0f, baseY + 28.0f, 88.0f, 18.0f, "Droid Sans Fallback", 12.5f, cyan);
                v = v + 1;
            }
            dc.DrawText("深度 h = " + LabPresetsCatalog.Fmt1(depthCm) + " cm | ρ = " + LabPresetsCatalog.Fmt1(rho) + " kg/m^3 | U形管 Δh = " + LabPresetsCatalog.Fmt1(utubeCm) + " cm", 48.0f, 58.0f, 560.0f, 20.0f, "Droid Sans Fallback", 13.5f, airLeak ? red : amber);
            if (airLeak)
            {
                dc.DrawText("⚠ 橡皮管漏气：液面差归零，须拆下软管重装后再测！", 48.0f, 84.0f, 460.0f, 20.0f, "Droid Sans Fallback", 13.0f, red);
            }
            float rx = 28.0f;
            float baseR = h * 0.75f;
            dc.DrawLine(rx, baseR - 125.0f, rx, baseR, steel, 1.5f);
            int di = 0;
            while (di <= 5)
            {
                float ry = baseR - (float)di * 25.0f;
                dc.DrawLine(rx - 4.0f, ry, rx + 5.0f, ry, ink, 1.2f);
                dc.DrawText("" + (di * 10), rx - 22.0f, ry - 7.0f, 20.0f, 14.0f, "Droid Sans Fallback", 9.5f, muted);
                di = di + 1;
            }
            float markerY = baseR - depthCm * 2.5f;
            dc.DrawLine(rx + 6.0f, markerY, 540.0f, markerY, amber, 1.2f);
            return;
        }
        if (c.SubMode == 2)
        {
            if (c.ToggleB)
            {
                float vBot = 12.0f;
                float vTop = Math.Clampf(14.0f + (101.3f - c.ParamA) * 0.25f, 14.0f, 34.0f);
                float liftPa = 0.5f * 1.29f * (vTop * vTop - vBot * vBot);
                c.DrawBackdrop(dc, w, h, "9.3 流体压强与流速 · 机翼伯努利升力剖面");
                float cx = w * 0.46f;
                float cy = h * 0.50f;
                dc.FillRoundedRect(cx - 120.0f, cy - 18.0f, 240.0f, 32.0f, 16.0f, 16.0f, steel);
                c.DrawArrow(dc, cx - 160.0f, cy - 42.0f, cx + 160.0f, cy - 42.0f, cyan, 3.2f);
                c.DrawArrow(dc, cx - 160.0f, cy + 44.0f, cx + 120.0f, cy + 44.0f, amber, 2.2f);
                // Animated airflow particles (faster on top surface than bottom)
                int pi = 0;
                while (pi < 3)
                {
                    float topPh = c.AnimClock * (0.45f + vTop * 0.03f) + (float)pi * 0.33f;
                    float botPh = c.AnimClock * 0.55f + (float)pi * 0.33f;
                    float tx = cx - 155.0f + (topPh - (float)((int)topPh)) * 310.0f;
                    float bx = cx - 155.0f + (botPh - (float)((int)botPh)) * 270.0f;
                    dc.FillEllipse(tx, cy - 42.0f, 4.0f, 4.0f, cyan);
                    dc.FillEllipse(bx, cy + 44.0f, 3.5f, 3.5f, amber);
                    pi = pi + 1;
                }
                c.DrawArrow(dc, cx, cy + 16.0f, cx, cy - 78.0f, teal, 4.0f);
                dc.DrawText("上表面：凸起流速快 v_上 = " + LabPresetsCatalog.Fmt1(vTop) + " m/s → 压强小", 56.0f, 78.0f, 440.0f, 22.0f, "Droid Sans Fallback", 14.0f, cyan);
                dc.DrawText("下表面：平坦流速慢 v_下 = " + LabPresetsCatalog.Fmt1(vBot) + " m/s → 压强大", 56.0f, 108.0f, 440.0f, 22.0f, "Droid Sans Fallback", 14.0f, amber);
                dc.DrawText("向上升力压强差 Δp = " + LabPresetsCatalog.Fmt1(liftPa) + " Pa", 56.0f, h - 82.0f, 380.0f, 24.0f, "Droid Sans Fallback", 15.5f, teal);
                return;
            }
            float pIn = Math.Clampf(c.ParamA, 20.0f, 101.3f);
            float pOut = 101.325f;
            bool cupSealed = c.ToggleA;
            float dp = cupSealed ? 0.0f : (pOut - pIn);
            float mmHg = (pOut * 1000.0f) / (13600.0f * c.Gravity) * 1000.0f;
            c.DrawBackdrop(dc, w, h, "9.3 大气压与压差 · 外部气压压入而非“吸力”");
            float cx = w * 0.34f;
            dc.FillRoundedRect(cx - 28.0f, 96.0f, 56.0f, 186.0f, 8.0f, 8.0f, panel);
            float colH = Math.Clampf(dp / 85.0f, 0.0f, 1.0f) * 166.0f;
            dc.FillRoundedRect(cx - 18.0f, 278.0f - colH, 36.0f, colH, 4.0f, 4.0f, cyan);
            dc.DrawText("p_外 = " + LabPresetsCatalog.Fmt1(pOut) + " kPa", w * 0.54f, 102.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
            dc.DrawText("p_内 = " + LabPresetsCatalog.Fmt1(pIn) + " kPa", w * 0.54f, 136.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
            dc.DrawText("净压差 Δp = " + LabPresetsCatalog.Fmt1(dp) + " kPa", w * 0.54f, 174.0f, 240.0f, 24.0f, "Droid Sans Fallback", 16.0f, cupSealed ? red : amber);
            dc.DrawText("托里拆利水银柱 ≈ " + LabPresetsCatalog.Fmt1(mmHg) + " mmHg", w * 0.54f, 214.0f, 280.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
            if (cupSealed) { dc.DrawText("⚠ 杯口已密封：外界大气压无法推入！", w * 0.54f, 250.0f, 290.0f, 22.0f, "Droid Sans Fallback", 13.5f, red); }
            return;
        }
        if (c.SubMode == 3)
        {
            // 9.4 Buoyancy depth piecewise F_buoy(h) + Archimedes 4-step error toggles + live vector arrows & water ripple
            float hCm = Math.Clampf(c.ParamA, 0.0f, 30.0f);
            float rho = Math.Clampf(c.ParamB, 800.0f, 1400.0f);
            bool cupUnfilled = c.ToggleA;
            bool wetBucketErr = c.ToggleB;
            float imm = Math.Clampf(hCm, 0.0f, 10.0f);
            float vDispL = imm * 0.1f;
            float fBuoy = rho * c.Gravity * (vDispL * 0.001f);
            float gDisp = cupUnfilled ? (fBuoy * 0.72f) : fBuoy;
            if (wetBucketErr) { gDisp = Math.Clampf(gDisp - 0.25f, 0.0f, 40.0f); }
            float gBlock = 2.0f * c.Gravity;
            float scaleN = Math.Clampf(gBlock - fBuoy, 0.0f, 40.0f);
            c.DrawBackdrop(dc, w, h, "9.4 绞车浮力实验 · 拖右侧曲线可反向回放绞车");
            float tx = 64.0f;
            float ty = 128.0f;
            float risePx = vDispL * 14.0f;
            float surfY = ty - risePx;
            dc.FillRoundedRect(tx, surfY, 140.0f, 172.0f + risePx, 6.0f, 6.0f, ParseUtil.ParseColor("#4A38BDF8"));
            float rip = Math.Sinf(c.AnimClock * 3.2f) * 1.4f;
            dc.DrawLine(tx + 4.0f, surfY + rip, tx + 136.0f, surfY - rip, cyan, 1.6f);
            dc.StrokeRoundedRect(tx, ty - 26.0f, 140.0f, 198.0f, 6.0f, 6.0f, steel, 2.0f);
            float blockBottom = ty + hCm * 5.0f;
            float blockTop = blockBottom - 50.0f;
            float blockCx = tx + 70.0f;
            float blockCy = blockTop + 25.0f;
            dc.DrawLine(blockCx, ty - 26.0f, blockCx, blockTop, muted, 1.8f);
            dc.FillRoundedRect(tx + 40.0f, blockTop, 60.0f, 50.0f, 4.0f, 4.0f, amber);
            // Live buoyancy (upward teal) & gravity (downward amber) vector arrows
            if (fBuoy > 0.2f) { c.DrawArrow(dc, blockCx - 10.0f, blockCy, blockCx - 10.0f, blockCy - Math.Clampf(fBuoy * 3.4f, 12.0f, 52.0f), teal, 3.0f); }
            c.DrawArrow(dc, blockCx + 10.0f, blockCy, blockCx + 10.0f, blockCy + 42.0f, amber, 2.8f);

            dc.DrawText("h = " + LabPresetsCatalog.Fmt1(hCm) + " cm | V排 = " + LabPresetsCatalog.Fmt2(vDispL) + " L", 48.0f, 314.0f, 250.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
            dc.DrawText("F浮 = " + LabPresetsCatalog.Fmt2(fBuoy) + " N | 测力计 = " + LabPresetsCatalog.Fmt2(scaleN) + " N", 48.0f, 336.0f, 260.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
            if (cupUnfilled || wetBucketErr)
            {
                dc.DrawText("⚠ 溢水测得 G排 = " + LabPresetsCatalog.Fmt2(gDisp) + " N < F浮 (" + (cupUnfilled ? "溢水杯未满" : "湿桶倒序") + ")", 48.0f, 358.0f, 320.0f, 20.0f, "Droid Sans Fallback", 12.5f, red);
            }
            float ox = w * 0.44f;
            float oy = h * 0.76f;
            float aw = w * 0.48f;
            float ah = h * 0.48f;
            c.DrawArrow(dc, ox, oy, ox + aw, oy, ink, 2.0f);
            c.DrawArrow(dc, ox, oy, ox, oy - ah, ink, 2.0f);
            dc.DrawText("h (cm)", ox + aw - 44.0f, oy + 20.0f, 50.0f, 16.0f, "Droid Sans Fallback", 11.5f, muted);
            dc.DrawText("F浮 (N)", ox - 48.0f, oy - ah - 6.0f, 52.0f, 16.0f, "Droid Sans Fallback", 11.5f, muted);
            float fMax = rho * c.Gravity * 0.001f;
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
            float glowR = 8.0f + Math.Absf(Math.Sinf(c.AnimClock * 3.8f)) * 2.5f;
            dc.FillEllipse(curX, curY, glowR, glowR, amber);
            dc.DrawText("h=10 cm 浸没拐点 (可拖拽)", platX - 50.0f, platY - 26.0f, 190.0f, 18.0f, "Droid Sans Fallback", 12.0f, teal);
            return;
        }
        int sub95 = c.ModeTag % 3;
        if (sub95 == 1)
        {
            float rho = Math.Clampf(c.ParamB, 1000.0f, 1400.0f);
            float vDispL = 1.0f / (rho / 1000.0f);
            float vMeltL = 1.0f;
            float deltaMm = ((vMeltL - vDispL) * 0.001f / 0.20f) * 1000.0f;
            bool melted = c.ToggleA;
            c.DrawBackdrop(dc, w, h, "9.5 冰块融化沙箱 · 纯水不变 vs 浓盐水上升");
            dc.DrawText("漂浮纯冰质量 m = 1.0 kg | 液体密度 ρ = " + LabPresetsCatalog.Fmt1(rho) + " kg/m^3", 56.0f, 82.0f, 520.0f, 22.0f, "Droid Sans Fallback", 14.5f, cyan);
            dc.DrawText("融化前排液 V_排 = " + LabPresetsCatalog.Fmt2(vDispL) + " L", 56.0f, 122.0f, 280.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
            dc.DrawText("化水后体积 V_水 = 1.00 L", 56.0f, 156.0f, 280.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
            dc.FillRoundedRect(56.0f, 198.0f, vDispL * 220.0f, 26.0f, 5.0f, 5.0f, amber);
            dc.FillRoundedRect(56.0f, 236.0f, vMeltL * 220.0f, 26.0f, 5.0f, 5.0f, teal);
            string resTxt = !melted ? "点击左侧「扔石/融冰」按钮触发冰块融化..." : (deltaMm < 0.05f ? "纯水中融化：V_水 = V_排，液面保持不变 (0.0 mm)！" : ("浓盐水中融化：V_水 > V_排，液面上升 +" + LabPresetsCatalog.Fmt2(deltaMm) + " mm！"));
            dc.DrawText(resTxt, 56.0f, 290.0f, 560.0f, 26.0f, "Droid Sans Fallback", 15.5f, deltaMm > 0.05f && melted ? amber : teal);
            return;
        }
        if (sub95 == 2)
        {
            float curRhoG = Math.Clampf(c.ParamB, 800.0f, 1400.0f) / 1000.0f;
            float curH = 10.0f / curRhoG;
            c.DrawBackdrop(dc, w, h, "PRJ-06 简易密度计 · 上小下大、上疏下密刻度标定");
            float sx = w * 0.30f;
            dc.FillRoundedRect(sx - 66.0f, 140.0f, 132.0f, 196.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#4538BDF8"));
            dc.StrokeRoundedRect(sx - 68.0f, 110.0f, 136.0f, 228.0f, 8.0f, 8.0f, steel, 2.0f);
            float bob = Math.Sinf(c.AnimClock * 2.4f) * 2.2f;
            float stemBot = 140.0f + curH * 14.0f + bob;
            dc.FillRoundedRect(sx - 10.0f, stemBot - 200.0f, 20.0f, 200.0f, 6.0f, 6.0f, ink);
            dc.FillEllipse(sx, stemBot, 14.0f, 14.0f, amber);
            float[] rhos = new float[4];
            rhos[0] = 0.8f; rhos[1] = 1.0f; rhos[2] = 1.2f; rhos[3] = 1.4f;
            int ri = 0;
            while (ri < 4)
            {
                float hMark = 10.0f / rhos[ri];
                float my = stemBot - hMark * 14.0f;
                dc.DrawLine(sx + 10.0f, my, sx + 30.0f, my, cyan, 1.8f);
                dc.DrawText(LabPresetsCatalog.Fmt1(rhos[ri]), sx + 34.0f, my - 7.0f, 36.0f, 16.0f, "Droid Sans Fallback", 11.0f, cyan);
                ri = ri + 1;
            }
            dc.DrawText("当前液体 ρ = " + LabPresetsCatalog.Fmt2(curRhoG) + " g/cm^3", w * 0.52f, 118.0f, 260.0f, 24.0f, "Droid Sans Fallback", 15.5f, cyan);
            dc.DrawText("浸入深度 h = m/(ρS) = " + LabPresetsCatalog.Fmt2(curH) + " cm", w * 0.52f, 156.0f, 280.0f, 24.0f, "Droid Sans Fallback", 15.5f, amber);
            dc.DrawText("Δh(0.8→1.0) = 2.50 cm  >  Δh(1.0→1.2) = 1.67 cm", w * 0.52f, 204.0f, 340.0f, 22.0f, "Droid Sans Fallback", 13.5f, teal);
            dc.DrawText("因漂浮 F_浮=G 恒定，h 与 ρ 成反比 → 刻度上小下大、上疏下密。", w * 0.52f, 244.0f, 340.0f, 44.0f, "Droid Sans Fallback", 13.0f, muted);
            return;
        }
        bool dropped = c.ToggleA;
        c.DrawBackdrop(dc, w, h, "9.5 浮沉排液比较 · 船载石块抛入水池");
        dc.DrawText("沉底铁块 V排 = 1.20 L (F浮 = " + LabPresetsCatalog.Fmt1(1.2f * c.Gravity) + " N)", 56.0f, 82.0f, 340.0f, 22.0f, "Droid Sans Fallback", 14.0f, cyan);
        dc.DrawText("漂浮木塞 V排 = 0.01 L (F浮 = " + LabPresetsCatalog.Fmt2(0.01f * c.Gravity) + " N)", 56.0f, 112.0f, 340.0f, 22.0f, "Droid Sans Fallback", 14.0f, muted);
        dc.DrawText("船载 2 kg 石块：V排1 = 2.00 L", 56.0f, 170.0f, 260.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
        dc.DrawText("沉底石块：V排2 = 0.80 L", 56.0f, 204.0f, 260.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
        dc.FillRoundedRect(56.0f, 244.0f, 280.0f, 26.0f, 6.0f, 6.0f, amber);
        dc.FillRoundedRect(56.0f, 282.0f, 112.0f, 26.0f, 6.0f, 6.0f, teal);
        dc.DrawText(dropped ? "已扔石沉底！液面变化 Δh = -6.0 mm (下降)" : "当前：石块在船上，Δh = 0.0 mm", w * 0.48f, 198.0f, 330.0f, 28.0f, "Droid Sans Fallback", 16.0f, dropped ? red : cyan);
        dc.DrawText("提示：1.2 L 体积差除以水池面积 0.20 m^2 = 6.0 mm。", w * 0.48f, 242.0f, 360.0f, 24.0f, "Droid Sans Fallback", 13.0f, muted);
    }
}
