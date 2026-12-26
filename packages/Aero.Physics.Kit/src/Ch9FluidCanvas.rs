module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 9 (Pressure & Buoyancy) modular vector renderer with F_buoy-h plot <-> winch scrub geometry.
public class Ch9FluidRenderer
{
    // Shared plot hit-test for bidirectional F_buoy-h curve dragging (SubMode 3).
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
            // 9.1 Solid pressure F vs G
            int pMode = c.ModeTag; // 0=horiz, 1=inclined, 2=pressed, 3=wall
            float gVal = 2.0f * c.Gravity;
            float extra = Math.Clampf(c.ParamA, 0.0f, 30.0f);
            float deg = Math.Clampf(c.ParamB, 0.0f, 45.0f);
            float fPress = pMode == 0 ? gVal : (pMode == 1 ? gVal * Math.Cosf(deg * 0.01745329252f) : (pMode == 2 ? gVal + extra : extra));
            float pa = fPress / 0.01f;
            string mName = pMode == 0 ? "水平自由放置" : (pMode == 1 ? "斜面放置 (" + LabPresetsCatalog.Fmt1(deg) + "°)" : (pMode == 2 ? "手向下按压" : "水平压竖直墙"));
            c.DrawBackdrop(dc, w, h, "9.1 固体压强 · 压力 F_压 与重力 G 分离对照");
            dc.DrawText("模式：" + mName, 56.0f, 86.0f, 300.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
            dc.DrawText("重力 G = " + LabPresetsCatalog.Fmt1(gVal) + " N", 56.0f, 130.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
            dc.DrawText("实际压力 F_压 = " + LabPresetsCatalog.Fmt1(fPress) + " N", 56.0f, 166.0f, 260.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
            dc.DrawText("压强 p = F/S = " + LabPresetsCatalog.Fmt1(pa) + " Pa (S=0.01 m^2)", 56.0f, 202.0f, 340.0f, 22.0f, "Droid Sans Fallback", 15.0f, ink);
            float barMax = 260.0f;
            dc.FillRoundedRect(56.0f, 252.0f, Math.Clampf(gVal / 50.0f, 0.04f, 1.0f) * barMax, 24.0f, 5.0f, 5.0f, amber);
            dc.FillRoundedRect(56.0f, 288.0f, Math.Clampf(fPress / 50.0f, 0.04f, 1.0f) * barMax, 24.0f, 5.0f, 5.0f, teal);
            return;
        }
        if (c.SubMode == 1)
        {
            // 9.2 Liquid pressure vessels
            float depthCm = Math.Clampf(c.ParamA, 0.0f, 50.0f);
            float rho = Math.Clampf(c.ParamB, 800.0f, 1400.0f);
            float pa = rho * c.Gravity * (depthCm / 100.0f);
            c.DrawBackdrop(dc, w, h, "9.2 异形连通器 · 等深处 p = ρgh 完全一致");
            int v = 0;
            while (v < 3)
            {
                float vx = 100.0f + (float)v * 185.0f;
                float fillH = depthCm * 2.6f;
                float baseY = h * 0.78f;
                float topW = v == 0 ? 120.0f : (v == 1 ? 80.0f : 34.0f);
                dc.FillRoundedRect(vx - topW * 0.5f, baseY - fillH, topW, fillH, 4.0f, 4.0f, ParseUtil.ParseColor("#6638BDF8"));
                dc.StrokeRoundedRect(vx - topW * 0.5f, baseY - 150.0f, topW, 150.0f, 4.0f, 4.0f, steel, 2.0f);
                string lbl = v == 0 ? "上宽下窄" : (v == 1 ? "直筒" : "细管");
                dc.DrawText(lbl, vx - 28.0f, baseY + 8.0f, 64.0f, 18.0f, "Droid Sans Fallback", 12.5f, muted);
                dc.DrawText(LabPresetsCatalog.Fmt1(pa) + " Pa", vx - 40.0f, baseY + 28.0f, 88.0f, 18.0f, "Droid Sans Fallback", 12.5f, cyan);
                v = v + 1;
            }
            dc.DrawText("竖直深度 h = " + LabPresetsCatalog.Fmt1(depthCm) + " cm | 液体密度 ρ = " + LabPresetsCatalog.Fmt1(rho) + " kg/m^3", 56.0f, 62.0f, 520.0f, 20.0f, "Droid Sans Fallback", 14.0f, amber);
            float rx = 28.0f;
            float baseR = h * 0.78f;
            dc.DrawLine(rx, baseR - 130.0f, rx, baseR, steel, 1.5f);
            int di = 0;
            while (di <= 5)
            {
                float ry = baseR - (float)di * 26.0f;
                dc.DrawLine(rx - 4.0f, ry, rx + 5.0f, ry, ink, 1.2f);
                dc.DrawText("" + (di * 10), rx - 22.0f, ry - 7.0f, 20.0f, 14.0f, "Droid Sans Fallback", 9.5f, muted);
                di = di + 1;
            }
            float markerY = baseR - depthCm * 2.6f;
            dc.DrawLine(rx + 6.0f, markerY, 540.0f, markerY, amber, 1.2f);
            return;
        }
        if (c.SubMode == 2)
        {
            // 9.3 Atmospheric pressure & suction
            float pIn = Math.Clampf(c.ParamA, 20.0f, 101.3f);
            float pOut = 101.325f;
            bool cupSealed = c.ToggleA;
            float dp = cupSealed ? 0.0f : (pOut - pIn);
            float mmHg = (pOut * 1000.0f) / (13600.0f * c.Gravity) * 1000.0f;
            c.DrawBackdrop(dc, w, h, "9.3 大气压与压差 · 外部气压压入而非“吸力”");
            float cx = w * 0.34f;
            dc.FillRoundedRect(cx - 28.0f, 100.0f, 56.0f, 190.0f, 8.0f, 8.0f, panel);
            float colH = Math.Clampf(dp / 85.0f, 0.0f, 1.0f) * 170.0f;
            dc.FillRoundedRect(cx - 18.0f, 286.0f - colH, 36.0f, colH, 4.0f, 4.0f, cyan);
            dc.DrawText("p_外 = " + LabPresetsCatalog.Fmt1(pOut) + " kPa", w * 0.54f, 106.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
            dc.DrawText("p_内 = " + LabPresetsCatalog.Fmt1(pIn) + " kPa", w * 0.54f, 140.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
            dc.DrawText("净压差 Δp = " + LabPresetsCatalog.Fmt1(dp) + " kPa", w * 0.54f, 178.0f, 240.0f, 24.0f, "Droid Sans Fallback", 16.0f, cupSealed ? red : amber);
            dc.DrawText("托里拆利水银柱 ≈ " + LabPresetsCatalog.Fmt1(mmHg) + " mmHg", w * 0.54f, 218.0f, 280.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
            if (cupSealed) { dc.DrawText("⚠ 杯口已密封：外界大气压无法推入！", w * 0.54f, 256.0f, 290.0f, 22.0f, "Droid Sans Fallback", 13.5f, red); }
            return;
        }
        if (c.SubMode == 3)
        {
            // 9.4 Buoyancy depth piecewise F_buoy(h) with bidirectional drag hint
            float hCm = Math.Clampf(c.ParamA, 0.0f, 30.0f);
            float rho = Math.Clampf(c.ParamB, 800.0f, 1400.0f);
            float imm = Math.Clampf(hCm, 0.0f, 10.0f);
            float vDispL = imm * 0.1f; // area=100cm2 -> 0.1L per cm
            float fBuoy = rho * c.Gravity * (vDispL * 0.001f);
            float gBlock = 2.0f * c.Gravity;
            float scaleN = Math.Clampf(gBlock - fBuoy, 0.0f, 40.0f);
            c.DrawBackdrop(dc, w, h, "9.4 绞车浮力实验 · 拖右侧曲线可反向回放绞车");
            float tx = 64.0f;
            float ty = 136.0f;
            dc.FillRoundedRect(tx, ty, 140.0f, 180.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#4A38BDF8"));
            dc.StrokeRoundedRect(tx, ty - 28.0f, 140.0f, 208.0f, 6.0f, 6.0f, steel, 2.0f);
            float blockBottom = ty + hCm * 5.2f;
            dc.DrawLine(tx + 70.0f, ty - 28.0f, tx + 70.0f, blockBottom - 52.0f, muted, 1.8f);
            dc.FillRoundedRect(tx + 40.0f, blockBottom - 52.0f, 60.0f, 52.0f, 4.0f, 4.0f, amber);
            dc.DrawText("h = " + LabPresetsCatalog.Fmt1(hCm) + " cm | V排 = " + LabPresetsCatalog.Fmt2(vDispL) + " L", 56.0f, 336.0f, 240.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
            dc.DrawText("F浮 = " + LabPresetsCatalog.Fmt2(fBuoy) + " N | 测力计 = " + LabPresetsCatalog.Fmt2(scaleN) + " N", 56.0f, 360.0f, 260.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
            float ox = w * 0.44f;
            float oy = h * 0.78f;
            float aw = w * 0.48f;
            float ah = h * 0.50f;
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
            dc.FillEllipse(curX, curY, 8.5f, 8.5f, amber);
            dc.DrawText("h=10 cm 浸没拐点 (可拖拽)", platX - 50.0f, platY - 26.0f, 190.0f, 18.0f, "Droid Sans Fallback", 12.0f, teal);
            return;
        }
        // 9.5 Float/sink & stone in boat
        bool dropped = c.ToggleA;
        c.DrawBackdrop(dc, w, h, "9.5 浮沉排液比较 · 船载石块抛入水池");
        dc.DrawText("沉底铁块 V排 = 1.20 L (F浮 = " + LabPresetsCatalog.Fmt1(1.2f * c.Gravity) + " N)", 56.0f, 84.0f, 340.0f, 22.0f, "Droid Sans Fallback", 14.0f, cyan);
        dc.DrawText("漂浮木塞 V排 = 0.01 L (F浮 = " + LabPresetsCatalog.Fmt2(0.01f * c.Gravity) + " N)", 56.0f, 114.0f, 340.0f, 22.0f, "Droid Sans Fallback", 14.0f, muted);
        dc.DrawText("船载 2 kg 石块：V排1 = 2.00 L", 56.0f, 174.0f, 260.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
        dc.DrawText("沉底石块：V排2 = 0.80 L", 56.0f, 208.0f, 260.0f, 22.0f, "Droid Sans Fallback", 15.0f, teal);
        dc.FillRoundedRect(56.0f, 250.0f, 280.0f, 28.0f, 6.0f, 6.0f, amber);
        dc.FillRoundedRect(56.0f, 290.0f, 112.0f, 28.0f, 6.0f, 6.0f, teal);
        dc.DrawText(dropped ? "已扔石沉底！液面变化 Δh = -6.0 mm (下降)" : "当前：石块在船上，Δh = 0.0 mm", w * 0.48f, 204.0f, 330.0f, 28.0f, "Droid Sans Fallback", 16.0f, dropped ? red : cyan);
        dc.DrawText("提示：1.2 L 体积差除以水池面积 0.20 m^2 = 6.0 mm。", w * 0.48f, 248.0f, 360.0f, 24.0f, "Droid Sans Fallback", 13.0f, muted);
    }
}
