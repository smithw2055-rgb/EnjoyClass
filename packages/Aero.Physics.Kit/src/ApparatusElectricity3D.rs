module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Reusable 3D Wireframe Electricity & Electromagnetism Apparatus Library (v3.1)
// Strictly aligned with the light Warm-Paper Editorial Drafting palette (no dark charcoal housings).
// Auto-discovered by CMake GLOB_RECURSE into Aero.Physics.Kit; zero per-frame GC allocation.
public class ApparatusElectricity3D
{
    public static uint WarmTop()     { return ParseUtil.ParseColor("#FFF7F4EC"); }
    public static uint WarmFront()   { return ParseUtil.ParseColor("#FFEAE4D8"); }
    public static uint WarmSide()    { return ParseUtil.ParseColor("#FFD2CBBF"); }
    public static uint SilverTop()   { return ParseUtil.ParseColor("#FFF2F4F7"); }
    public static uint SilverFront() { return ParseUtil.ParseColor("#FFDEE3E8"); }
    public static uint SilverSide()  { return ParseUtil.ParseColor("#FFC5CDD5"); }
    public static uint BrassBody()   { return ParseUtil.ParseColor("#FFD9A44E"); }
    public static uint LeadSlate()   { return ParseUtil.ParseColor("#FF5A6570"); }

    // Knurled 3D lab binding post: polarity > 0 (+ crimson), < 0 (- cool slate), 0 (brass)
    public static void DrawBindingPost3D(DrawingContext dc, float cx, float baseY, int polarity)
    {
        uint bodyCol = polarity > 0 ? ParseUtil.ParseColor("#FFD95A52")
            : (polarity < 0 ? ParseUtil.ParseColor("#FF8A95A0") : BrassBody());
        Wireframe3DApparatus.DrawWireCylinder3D(dc, cx, baseY - 8.5f, 4.6f, 2.0f, 8.5f,
            0.0f, 0u, bodyCol, Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        dc.FillEllipse(cx, baseY - 8.5f, 3.0f, 1.3f, Wireframe3DApparatus.GlassHi());
    }

    // Draped 3D cubic-Bezier lab wire connecting two binding-post coordinates
    public static void DrawWireLead3D(DrawingContext dc, float x0, float y0, float x1, float y1,
        float sagPx, uint wireCol, float widthPx, bool showCurrentArrow)
    {
        float mx = (x0 + x1) * 0.5f;
        float my = (y0 > y1 ? y0 : y1) + sagPx;
        float cx0 = x0 + (mx - x0) * 0.45f;
        float cx1 = x1 - (x1 - mx) * 0.45f;
        int steps = 16;
        int i = 0;
        float px = x0;
        float py = y0;
        while (i < steps)
        {
            i = i + 1;
            float t = (float)i / (float)steps;
            float u = 1.0f - t;
            float nx = u * u * u * x0 + 3.0f * u * u * t * cx0 + 3.0f * u * t * t * cx1 + t * t * t * x1;
            float ny = u * u * u * y0 + 3.0f * u * u * t * my + 3.0f * u * t * t * my + t * t * t * y1;
            dc.DrawLine(px, py + 1.8f, nx, ny + 1.8f, Wireframe3DApparatus.SoftShadowCol(), widthPx + 2.0f);
            dc.DrawLine(px, py, nx, ny, wireCol, widthPx);
            dc.DrawLine(px, py - 0.6f, nx, ny - 0.6f, ParseUtil.ParseColor("#55FFFFFF"), 0.8f);
            px = nx;
            py = ny;
        }
        if (showCurrentArrow)
        {
            float midX = 0.125f * x0 + 0.375f * cx0 + 0.375f * cx1 + 0.125f * x1;
            float midY = 0.125f * y0 + 0.75f * my + 0.125f * y1;
            float dx = x1 - x0;
            float dy = y1 - y0;
            float len = Math.Sqrtf(dx * dx + dy * dy);
            if (len > 1.0f)
            {
                float ux = dx / len;
                float uy = dy / len;
                dc.DrawLine(midX, midY, midX - ux * 6.5f - uy * 3.5f, midY - uy * 6.5f + ux * 3.5f, Wireframe3DApparatus.Amber(), 1.9f);
                dc.DrawLine(midX, midY, midX - ux * 6.5f + uy * 3.5f, midY - uy * 6.5f - ux * 3.5f, Wireframe3DApparatus.Amber(), 1.9f);
            }
        }
    }

    // 01 Student DC Power Supply (学生直流电源)
    public static void DrawPowerSupply3D(DrawingContext dc, float x, float y, float w, float h, string voltageText)
    {
        Wireframe3DApparatus.DrawWireBox3D(dc, x, y, w, h, 20.0f,
            WarmFront(), WarmTop(), WarmSide(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        dc.FillRoundedRect(x + 7.0f, y + 8.0f, w - 14.0f, h - 16.0f, 4.0f, 4.0f, Wireframe3DApparatus.CardBg());
        dc.StrokeRoundedRect(x + 7.0f, y + 8.0f, w - 14.0f, h - 16.0f, 4.0f, 4.0f, Wireframe3DApparatus.CardBorder(), 1.0f);
        dc.FillRoundedRect(x + 12.0f, y + 14.0f, w * 0.44f, 20.0f, 3.0f, 3.0f, Wireframe3DApparatus.TealWash());
        dc.StrokeRoundedRect(x + 12.0f, y + 14.0f, w * 0.44f, 20.0f, 3.0f, 3.0f, Wireframe3DApparatus.Teal(), 1.0f);
        Wireframe3DApparatus.DrawPlainCentered(dc, voltageText, x + 12.0f, y + 14.0f, w * 0.44f, 20.0f, "Consolas", 10.5f, Wireframe3DApparatus.Teal());
        float kx = x + w * 0.78f;
        float ky = y + 24.0f;
        dc.FillEllipse(kx, ky, 7.5f, 7.5f, SilverFront());
        dc.StrokeEllipse(kx, ky, 7.5f, 7.5f, Wireframe3DApparatus.Ink(), 1.2f);
        dc.DrawLine(kx, ky, kx + 4.5f, ky - 4.0f, Wireframe3DApparatus.Teal(), 1.8f);
        DrawBindingPost3D(dc, x + w * 0.28f, y - 2.0f, 1);
        DrawBindingPost3D(dc, x + w * 0.72f, y - 2.0f, -1);
    }

    // 02 Single-Pole Knife Switch (单刀开关 S1 / S2)
    public static void DrawKnifeSwitch3D(DrawingContext dc, float x, float y, float w, float h, bool closed)
    {
        Wireframe3DApparatus.DrawWireBox3D(dc, x, y, w, h, 16.0f,
            WarmFront(), WarmTop(), WarmSide(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        Wireframe3DApparatus.DrawWireBox3D(dc, x + w * 0.24f, y - 10.0f, 9.0f, 10.0f, 6.0f,
            BrassBody(), ParseUtil.ParseColor("#FFF7E4AC"), ParseUtil.ParseColor("#FFB07C28"), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        Wireframe3DApparatus.DrawWireBox3D(dc, x + w * 0.68f, y - 10.0f, 9.0f, 10.0f, 6.0f,
            BrassBody(), ParseUtil.ParseColor("#FFF7E4AC"), ParseUtil.ParseColor("#FFB07C28"), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        float hx = x + w * 0.28f;
        float hy = y - 8.0f;
        float tx = closed ? (x + w * 0.76f) : (x + w * 0.62f);
        float ty = closed ? (y - 8.0f) : (y - 34.0f);
        dc.DrawLine(hx, hy, tx, ty, Wireframe3DApparatus.Ink(), 4.2f);
        dc.DrawLine(hx, hy, tx, ty, ParseUtil.ParseColor("#FFE5B35A"), 2.1f);
        dc.FillEllipse(tx, ty, 5.2f, 4.4f, Wireframe3DApparatus.Crimson());
        dc.StrokeEllipse(tx, ty, 5.2f, 4.4f, Wireframe3DApparatus.Ink(), 1.2f);
        DrawBindingPost3D(dc, x + 10.0f, y - 1.0f, 0);
        DrawBindingPost3D(dc, x + w - 10.0f, y - 1.0f, 0);
    }

    // 03 Sliding Rheostat (滑动变阻器 — 浅拉丝银支架 + 绕线瓷筒 + 浅青滑片 P)
    public static void DrawSlidingRheostat3D(DrawingContext dc, float x, float y, float w, float h, float wiperFrac)
    {
        float legW = 12.0f;
        Wireframe3DApparatus.DrawWireBox3D(dc, x, y, legW, h, 16.0f,
            SilverFront(), SilverTop(), SilverSide(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        Wireframe3DApparatus.DrawWireBox3D(dc, x + w - legW, y, legW, h, 16.0f,
            SilverFront(), SilverTop(), SilverSide(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        float coilY = y + h * 0.34f;
        float coilH = h * 0.38f;
        dc.FillRect(x + legW, coilY, w - legW * 2.0f, coilH, WarmFront());
        int wi = 1;
        while (wi <= 20)
        {
            float wx = x + legW + (w - legW * 2.0f) * ((float)wi / 21.0f);
            dc.DrawLine(wx, coilY, wx, coilY + coilH, ParseUtil.ParseColor("#773A4048"), 0.85f);
            wi = wi + 1;
        }
        dc.StrokeRect(x + legW, coilY, w - legW * 2.0f, coilH, Wireframe3DApparatus.Ink(), 1.3f);
        float railY = y + 6.0f;
        dc.DrawLine(x + 6.0f, railY, x + w - 6.0f, railY, Wireframe3DApparatus.Ink(), 3.8f);
        dc.DrawLine(x + 6.0f, railY, x + w - 6.0f, railY, SilverTop(), 1.6f);
        float px = x + legW + 10.0f + (w - legW * 2.0f - 20.0f) * Math.Clampf(wiperFrac, 0.0f, 1.0f);
        Wireframe3DApparatus.DrawWireBox3D(dc, px - 9.0f, railY - 6.0f, 18.0f, 13.0f, 10.0f,
            ParseUtil.ParseColor("#FF7BC9DA"), ParseUtil.ParseColor("#FFE2F4F7"), ParseUtil.ParseColor("#FF3493A8"),
            Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        dc.DrawLine(px, railY + 7.0f, px, coilY + 2.0f, Wireframe3DApparatus.Amber(), 2.2f);
        DrawBindingPost3D(dc, x + 6.0f, y + h - 4.0f, -1);
        DrawBindingPost3D(dc, x + w - 6.0f, y + h - 4.0f, -1);
        DrawBindingPost3D(dc, x + 6.0f, y - 2.0f, 1);
        DrawBindingPost3D(dc, x + w - 6.0f, y - 2.0f, 1);
    }

    // 04 Incandescent Bulb & Holder (小灯泡与灯座)
    public static void DrawBulbHolder3D(DrawingContext dc, float cx, float baseY, float w, bool lit)
    {
        Wireframe3DApparatus.DrawWireBox3D(dc, cx - w * 0.5f, baseY - 11.0f, w, 11.0f, 16.0f,
            WarmFront(), WarmTop(), WarmSide(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        Wireframe3DApparatus.DrawWireCylinder3D(dc, cx, baseY - 25.0f, 11.0f, 3.6f, 14.0f,
            0.0f, 0u, BrassBody(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        float gy = baseY - 39.0f;
        if (lit)
        {
            dc.FillEllipse(cx, gy, 30.0f, 30.0f, ParseUtil.ParseColor("#36F5B73B"));
            dc.FillEllipse(cx, gy, 18.0f, 18.0f, ParseUtil.ParseColor("#66FFF3B0"));
        }
        dc.FillEllipse(cx, gy, 16.0f, 16.0f, lit ? ParseUtil.ParseColor("#44FFF4CC") : Wireframe3DApparatus.GlassWash());
        dc.DrawLine(cx - 4.0f, baseY - 25.0f, cx - 4.5f, gy - 2.0f, Wireframe3DApparatus.Muted(), 1.1f);
        dc.DrawLine(cx + 4.0f, baseY - 25.0f, cx + 4.5f, gy - 2.0f, Wireframe3DApparatus.Muted(), 1.1f);
        dc.DrawLine(cx - 4.5f, gy - 2.0f, cx, gy - 6.0f, lit ? Wireframe3DApparatus.Amber() : Wireframe3DApparatus.Muted(), 1.7f);
        dc.DrawLine(cx, gy - 6.0f, cx + 4.5f, gy - 2.0f, lit ? Wireframe3DApparatus.Amber() : Wireframe3DApparatus.Muted(), 1.7f);
        dc.StrokeEllipse(cx, gy, 16.0f, 16.0f, Wireframe3DApparatus.GlassRim(), 1.55f);
        DrawBindingPost3D(dc, cx - w * 0.36f, baseY - 12.0f, 0);
        DrawBindingPost3D(dc, cx + w * 0.36f, baseY - 12.0f, 0);
    }

    // 05/06 Dual-Range Lab Ammeter / Voltmeter (电流表 A / 电压表 V — 浅暖纸表壳)
    public static void DrawLabMeter3D(DrawingContext dc, float x, float y, float w, float h,
        bool isVoltmeter, float needleFrac)
    {
        Wireframe3DApparatus.DrawWireBox3D(dc, x, y + h - 14.0f, w, 14.0f, 20.0f,
            WarmFront(), WarmTop(), WarmSide(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        Wireframe3DApparatus.DrawWireBox3D(dc, x + 2.0f, y, w - 4.0f, h - 14.0f, 12.0f,
            WarmFront(), WarmTop(), WarmSide(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        dc.FillRect(x + 8.0f, y + 7.0f, w - 16.0f, h - 26.0f, Wireframe3DApparatus.CardBg());
        dc.StrokeRect(x + 8.0f, y + 7.0f, w - 16.0f, h - 26.0f, Wireframe3DApparatus.Ink(), 1.1f);
        float cx = x + w * 0.5f;
        float cy = y + h - 24.0f;
        float rArc = Math.Minf(w * 0.34f, h * 0.36f);
        Wireframe3DApparatus.DrawEllipseArc(dc, cx, cy, rArc, rArc, true, false, Wireframe3DApparatus.Ink(), 1.2f);
        float ang = -2.45f + Math.Clampf(needleFrac, 0.0f, 1.0f) * 1.76f;
        uint nCol = isVoltmeter ? Wireframe3DApparatus.Teal() : Wireframe3DApparatus.Crimson();
        dc.DrawLine(cx, cy, cx + Math.Cosf(ang) * (rArc - 2.0f), cy + Math.Sinf(ang) * (rArc - 2.0f), nCol, 2.0f);
        dc.FillEllipse(cx, cy, 3.0f, 3.0f, Wireframe3DApparatus.Ink());
        Wireframe3DApparatus.DrawPlainCentered(dc, isVoltmeter ? "V" : "A", cx - 10.0f, cy - 2.0f, 20.0f, 14.0f, "Consolas", 10.5f, nCol);
        DrawBindingPost3D(dc, x + w * 0.22f, y + h - 13.0f, -1);
        DrawBindingPost3D(dc, x + w * 0.50f, y + h - 13.0f, 1);
        DrawBindingPost3D(dc, x + w * 0.78f, y + h - 13.0f, 1);
    }

    // 07 Fixed Resistor Module (定值电阻模块)
    public static void DrawResistorModule3D(DrawingContext dc, float x, float y, float w, float h, string label)
    {
        Wireframe3DApparatus.DrawWireBox3D(dc, x, y, w, h, 16.0f,
            WarmFront(), WarmTop(), WarmSide(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        float rx = x + w * 0.26f;
        float rw = w * 0.48f;
        dc.DrawLine(x + 12.0f, y - 10.0f, x + w - 12.0f, y - 10.0f, Wireframe3DApparatus.Ink(), 2.0f);
        Wireframe3DApparatus.DrawWireBox3D(dc, rx, y - 18.0f, rw, 14.0f, 8.0f,
            ParseUtil.ParseColor("#FFE5C89C"), ParseUtil.ParseColor("#FFF4DFBE"), ParseUtil.ParseColor("#FFC09A68"),
            Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        dc.DrawLine(rx + rw * 0.22f, y - 17.5f, rx + rw * 0.22f, y - 4.5f, ParseUtil.ParseColor("#FF7A3E1D"), 2.4f);
        dc.DrawLine(rx + rw * 0.42f, y - 17.5f, rx + rw * 0.42f, y - 4.5f, Wireframe3DApparatus.Ink(), 2.4f);
        dc.DrawLine(rx + rw * 0.62f, y - 17.5f, rx + rw * 0.62f, y - 4.5f, Wireframe3DApparatus.Ink(), 2.4f);
        dc.DrawLine(rx + rw * 0.80f, y - 17.5f, rx + rw * 0.80f, y - 4.5f, Wireframe3DApparatus.Amber(), 2.4f);
        Wireframe3DApparatus.DrawPlainCentered(dc, label, x, y + 1.0f, w, h - 2.0f, "Consolas", 9.5f, Wireframe3DApparatus.Ink());
        DrawBindingPost3D(dc, x + 12.0f, y - 1.0f, 0);
        DrawBindingPost3D(dc, x + w - 12.0f, y - 1.0f, 0);
    }

    // 08 Electromagnetic Relay (电磁继电器 — 控制回路 + 工作回路)
    public static void DrawElectromagnetRelay3D(DrawingContext dc, float x, float y, float w, float h, bool energized)
    {
        Wireframe3DApparatus.DrawWireBox3D(dc, x, y, w, h, 18.0f,
            WarmFront(), WarmTop(), WarmSide(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        float coilX = x + w * 0.30f;
        Wireframe3DApparatus.DrawWireCylinder3D(dc, coilX, y - 34.0f, 11.0f, 3.8f, 34.0f,
            0.0f, 0u, ParseUtil.ParseColor("#FFD98A2B"), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        float pivX = x + w * 0.62f;
        float pivY = y - 32.0f;
        dc.DrawLine(pivX, y, pivX, pivY, Wireframe3DApparatus.Ink(), 2.4f);
        float armLY = energized ? (y - 36.0f) : (y - 44.0f);
        float armRY = energized ? (y - 28.0f) : (y - 22.0f);
        dc.DrawLine(coilX - 10.0f, armLY, x + w * 0.84f, armRY, Wireframe3DApparatus.Ink(), 3.4f);
        dc.DrawLine(coilX - 10.0f, armLY, x + w * 0.84f, armRY, SilverTop(), 1.3f);
        dc.DrawLine(x + w * 0.84f, y, x + w * 0.84f, y - 26.0f, Wireframe3DApparatus.Teal(), 2.0f);
        dc.FillEllipse(x + w * 0.84f, y - 26.0f, 3.2f, 3.2f, Wireframe3DApparatus.Teal());
        dc.FillEllipse(x + w * 0.84f, armRY, 3.0f, 3.0f, Wireframe3DApparatus.Amber());
        DrawBindingPost3D(dc, x + w * 0.14f, y - 1.0f, 1);
        DrawBindingPost3D(dc, x + w * 0.34f, y - 1.0f, -1);
        DrawBindingPost3D(dc, x + w * 0.66f, y - 1.0f, 0);
        DrawBindingPost3D(dc, x + w * 0.86f, y - 1.0f, 0);
    }
}
