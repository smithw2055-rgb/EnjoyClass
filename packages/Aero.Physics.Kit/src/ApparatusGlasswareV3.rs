module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Reusable 3D Wireframe Glassware, Alcohol Lamp & Spring Scale Library (v3.1)
// Strictly aligned with the light Warm-Paper Editorial Drafting palette.
// Auto-discovered by CMake GLOB_RECURSE into Aero.Physics.Kit; zero per-frame GC allocation.
public class ApparatusGlasswareV3
{
    private static void FillQuadLocal(DrawingContext dc, float x0, float y0, float x1, float y1,
        float x2, float y2, float x3, float y3, uint col)
    {
        if (col < 16777216u) { return; }
        int steps = 14;
        int i = 0;
        while (i <= steps)
        {
            float t = (float)i / (float)steps;
            float lx = x0 + (x3 - x0) * t;
            float ly = y0 + (y3 - y0) * t;
            float rx = x1 + (x2 - x1) * t;
            float ry = y1 + (y2 - y1) * t;
            dc.DrawLine(lx, ly, rx, ry, col, 2.2f);
            i = i + 1;
        }
    }

    // 1. Borosilicate Beaker v3.1 (double-wall thickness, thick base refraction,
    //    flared pouring lip, concentric meniscus highlight, unobstructed front-left mL scale)
    public static void DrawBeaker3DV3(DrawingContext dc, float x, float y, float w, float h,
        float fillFrac, uint liqCol, uint edgeCol, bool showTicks)
    {
        float cx = x + w * 0.5f;
        float rx = Math.Maxf(10.0f, (w - 4.0f) * 0.5f);
        float ry = Math.Clampf(rx * 0.22f, 4.0f, 11.0f);
        float bodyTop = y + ry * 0.5f;
        float bodyH = Math.Maxf(14.0f, h - ry);
        float wall = Math.Clampf(rx * 0.068f, 1.8f, 4.2f);
        float baseThick = Math.Clampf(bodyH * 0.065f, 3.0f, 7.0f);
        float botY = bodyTop + bodyH;

        dc.FillEllipse(cx + 2.0f, botY + 2.5f, rx * 1.12f, ry * 1.25f, Wireframe3DApparatus.SoftShadowCol());
        Wireframe3DApparatus.DrawWireCylinder3D(dc, cx, bodyTop, rx, ry, bodyH, fillFrac, liqCol,
            Wireframe3DApparatus.GlassWash(), edgeCol, Wireframe3DApparatus.HiddenInk());

        // Thick glass base refraction arc & inner double-wall contour lines
        Wireframe3DApparatus.DrawEllipseArc(dc, cx, botY - baseThick, rx - wall, ry * 0.90f, false, false, ParseUtil.ParseColor("#70157A8E"), 1.0f);
        dc.DrawLine(cx - rx + wall, bodyTop + ry * 0.2f, cx - rx + wall, botY - baseThick, ParseUtil.ParseColor("#58157A8E"), 0.85f);
        dc.DrawLine(cx + rx - wall, bodyTop + ry * 0.2f, cx + rx - wall, botY - baseThick, ParseUtil.ParseColor("#58157A8E"), 0.85f);

        // Concentric meniscus ripple + bright meniscus edge highlight
        if (fillFrac > 0.03f)
        {
            float liqY = botY - baseThick - (bodyH - baseThick - 4.0f) * Math.Clampf(fillFrac, 0.0f, 0.95f);
            dc.StrokeEllipse(cx, liqY, (rx - wall) * 0.72f, ry * 0.66f, ParseUtil.ParseColor("#66FFFFFF"), 0.85f);
            Wireframe3DApparatus.DrawEllipseArc(dc, cx, liqY + 1.4f, rx - wall - 1.0f, ry * 0.86f, false, false, ParseUtil.ParseColor("#AAFFFFFF"), 1.0f);
        }

        // Rolled double rim + smooth flared left pouring lip
        Wireframe3DApparatus.DrawEllipseArc(dc, cx, bodyTop, rx - wall, ry * 0.86f, false, false, ParseUtil.ParseColor("#88157A8E"), 0.95f);
        dc.DrawLine(cx - rx - 4.8f, bodyTop - 0.8f, cx - rx + 1.5f, bodyTop - 2.2f, Wireframe3DApparatus.GlassRim(), 1.5f);
        dc.DrawLine(cx - rx - 4.8f, bodyTop - 0.8f, cx - rx + 0.5f, bodyTop + 3.2f, Wireframe3DApparatus.GlassRim(), 1.5f);
        dc.DrawLine(cx - rx - 3.2f, bodyTop - 0.4f, cx - rx + 1.0f, bodyTop + 0.8f, Wireframe3DApparatus.GlassHi(), 1.0f);

        // Dual flank specular bands (placed clear of the front-left graduation spine)
        dc.DrawLine(cx - rx * 0.74f, bodyTop + ry + 3.0f, cx - rx * 0.74f, botY - baseThick - 3.0f, ParseUtil.ParseColor("#CCFFFFFF"), 2.4f);
        dc.DrawLine(cx - rx * 0.60f, bodyTop + ry + 5.0f, cx - rx * 0.60f, botY - baseThick - 5.0f, ParseUtil.ParseColor("#70FFFFFF"), 1.0f);

        // Unobstructed front-left borosilicate mL graduation scale spine
        if (showTicks && h > 42.0f)
        {
            float sx = cx - rx * 0.34f;
            float yLow = botY - baseThick - (bodyH - baseThick - 12.0f) * 0.16f;
            float yHigh = botY - baseThick - (bodyH - baseThick - 12.0f) * 0.86f;
            dc.DrawLine(sx, yLow, sx, yHigh, ParseUtil.ParseColor("#66242A30"), 0.8f);
            int ti = 1;
            while (ti <= 6)
            {
                float ty = botY - baseThick - (bodyH - baseThick - 12.0f) * ((float)ti * 0.142f);
                bool major = (ti % 2 == 0);
                float tickW = major ? 9.0f : 5.0f;
                dc.DrawLine(sx, ty, sx + tickW, ty, ParseUtil.ParseColor("#BB242A30"), major ? 1.15f : 0.8f);
                if (major && h > 72.0f)
                {
                    int mlVal = (ti / 2) * 100;
                    string lbl = ti == 6 ? (mlVal + " mL") : ("" + mlVal);
                    dc.DrawText(lbl, sx + tickW + 3.0f, ty - 5.5f, 38.0f, 12.0f, "Consolas", 8.5f, ParseUtil.ParseColor("#CC242A30"), HorizontalAlignment.Left, VerticalAlignment.Top);
                }
                ti = ti + 1;
            }
        }
    }

    // 2. Overflow Beaker v3.1 (welded glass side-arm spout with internal flow & elliptical mouth)
    public static void DrawOverflowBeaker3DV3(DrawingContext dc, float x, float y, float w, float h,
        float fillFrac, uint liqCol, uint edgeCol, bool pouring, float streamEndX, float streamEndY)
    {
        DrawBeaker3DV3(dc, x, y, w, h, fillFrac, liqCol, edgeCol, true);
        float cx = x + w * 0.5f;
        float rx = Math.Maxf(10.0f, (w - 4.0f) * 0.5f);
        float ry = Math.Clampf(rx * 0.22f, 4.0f, 11.0f);
        float bodyTop = y + ry * 0.5f;
        float bodyH = Math.Maxf(14.0f, h - ry);
        float spY = bodyTop + bodyH * (1.0f - Math.Clampf(fillFrac, 0.2f, 0.86f));
        float spLen = Math.Clampf(rx * 0.58f, 18.0f, 36.0f);
        float x0 = cx + rx - 1.5f;
        float x1 = x0 + spLen;
        float y1 = spY + spLen * 0.36f;

        dc.StrokeEllipse(x0, spY + 1.0f, 2.2f, 4.5f, ParseUtil.ParseColor("#99157A8E"), 1.05f);
        FillQuadLocal(dc, x0, spY - 3.2f, x1, y1 - 3.0f, x1, y1 + 3.4f, x0, spY + 3.6f, Wireframe3DApparatus.GlassWash());
        if (pouring)
        {
            FillQuadLocal(dc, x0, spY, x1, y1 + 0.2f, x1, y1 + 3.2f, x0, spY + 3.4f, ParseUtil.ParseColor("#7732B2D8"));
            dc.DrawLine(x0, spY, x1, y1 + 0.2f, ParseUtil.ParseColor("#CCFFFFFF"), 0.85f);
        }
        dc.DrawLine(x0, spY - 3.2f, x1, y1 - 3.0f, Wireframe3DApparatus.Ink(), 1.35f);
        dc.DrawLine(x0, spY + 3.6f, x1, y1 + 3.4f, Wireframe3DApparatus.Ink(), 1.35f);
        dc.DrawLine(x0, spY - 1.5f, x1, y1 - 1.3f, Wireframe3DApparatus.GlassHi(), 1.0f);
        dc.FillEllipse(x1, y1 + 0.2f, 2.2f, 4.2f, ParseUtil.ParseColor("#668BD8EC"));
        dc.StrokeEllipse(x1, y1 + 0.2f, 2.2f, 4.2f, Wireframe3DApparatus.Ink(), 1.2f);

        if (pouring)
        {
            int si = 0;
            float prevX = x1;
            float prevY = y1 + 0.6f;
            while (si < 12)
            {
                si = si + 1;
                float t = (float)si / 12.0f;
                float nx = x1 + (streamEndX - x1) * t;
                float ny = y1 + 0.6f + (streamEndY - (y1 + 0.6f)) * (t * t);
                dc.DrawLine(prevX, prevY, nx, ny, ParseUtil.ParseColor("#7038BDF8"), 5.6f);
                dc.DrawLine(prevX, prevY, nx, ny, ParseUtil.ParseColor("#CCFFFFFF"), 1.3f);
                prevX = nx;
                prevY = ny;
            }
        }
    }

    // 3. Classic Bell-Shaped Alcohol Lamp v3.1 (curved shoulder, thick base, braided cotton wick,
    //    frosted neck, porcelain collar with warm bounce, brass sleeve, 3-layer flame)
    public static void DrawAlcoholLamp3DV3(DrawingContext dc, float cx, float baseY, float scale,
        bool lit, bool dangerBlow, float animClock)
    {
        float rxBot = 28.0f * scale;
        float rxMid = 26.5f * scale;
        float rxShld = 13.5f * scale;
        float ry = 6.2f * scale;
        float hBase = 4.8f * scale;
        float hMid = 17.0f * scale;
        float hShld = 30.0f * scale;
        float midY = baseY - hMid;
        float shldY = baseY - hShld;

        dc.FillEllipse(cx + 2.2f, baseY + 2.6f, rxBot * 1.15f, ry * 1.28f, Wireframe3DApparatus.SoftShadowCol());
        dc.FillEllipse(cx + 1.0f, baseY + 1.2f, rxBot * 1.02f, ry * 1.05f, Wireframe3DApparatus.ShadowCol());
        Wireframe3DApparatus.DrawEllipseArc(dc, cx, baseY, rxBot, ry, true, true, Wireframe3DApparatus.HiddenInk(), 0.95f);

        FillQuadLocal(dc, cx - rxBot + 1.8f, baseY - hBase, cx + rxBot - 1.8f, baseY - hBase, cx + rxBot, baseY, cx - rxBot, baseY, ParseUtil.ParseColor("#3C7BAEC7"));
        Wireframe3DApparatus.DrawEllipseArc(dc, cx, baseY - hBase, rxBot - 2.0f * scale, ry * 0.90f, false, false, ParseUtil.ParseColor("#70157A8E"), 0.9f);

        float liqY = midY - 1.2f * scale;
        float liqRx = rxMid - 2.6f * scale;
        FillQuadLocal(dc, cx - liqRx, liqY, cx + liqRx, liqY, cx + rxBot - 2.0f * scale, baseY - hBase, cx - rxBot + 2.0f * scale, baseY - hBase, ParseUtil.ParseColor("#4828A2C6"));
        dc.FillEllipse(cx, liqY, liqRx, ry * 0.85f, ParseUtil.ParseColor("#5696DCEE"));
        Wireframe3DApparatus.DrawEllipseArc(dc, cx, liqY, liqRx, ry * 0.85f, true, true, Wireframe3DApparatus.TealHidden(), 0.85f);
        Wireframe3DApparatus.DrawEllipseArc(dc, cx, liqY, liqRx, ry * 0.85f, false, false, Wireframe3DApparatus.Teal(), 1.2f);

        // Braided cotton wick with meniscus refraction offset
        dc.DrawLine(cx, shldY - 8.0f * scale, cx - 1.2f * scale, liqY, ParseUtil.ParseColor("#EEF2ECE0"), 3.2f * scale);
        dc.DrawLine(cx - 2.2f * scale, liqY + 1.0f * scale, cx - 5.5f * scale, baseY - 10.0f * scale, ParseUtil.ParseColor("#CCF2ECE0"), 3.0f * scale);
        dc.DrawLine(cx - 5.5f * scale, baseY - 10.0f * scale, cx + 5.2f * scale, baseY - 6.0f * scale, ParseUtil.ParseColor("#CCF2ECE0"), 2.8f * scale);
        dc.DrawLine(cx, shldY - 8.0f * scale, cx - 1.2f * scale, liqY, ParseUtil.ParseColor("#889E927E"), 0.9f);

        FillQuadLocal(dc, cx - rxMid, midY, cx + rxMid, midY, cx + rxBot, baseY, cx - rxBot, baseY, Wireframe3DApparatus.GlassWash());
        FillQuadLocal(dc, cx - rxShld, shldY, cx + rxShld, shldY, cx + rxMid, midY, cx - rxMid, midY, Wireframe3DApparatus.GlassWash());
        dc.DrawLine(cx - rxBot, baseY, cx - rxMid, midY, Wireframe3DApparatus.Ink(), 1.5f);
        dc.DrawLine(cx + rxBot, baseY, cx + rxMid, midY, Wireframe3DApparatus.Ink(), 1.5f);
        dc.DrawLine(cx - rxMid, midY, cx - rxShld, shldY, Wireframe3DApparatus.Ink(), 1.5f);
        dc.DrawLine(cx + rxMid, midY, cx + rxShld, shldY, Wireframe3DApparatus.Ink(), 1.5f);
        Wireframe3DApparatus.DrawEllipseArc(dc, cx, baseY, rxBot, ry, false, false, Wireframe3DApparatus.Ink(), 1.55f);

        dc.DrawLine(cx - rxBot * 0.58f, baseY - 5.5f * scale, cx - rxMid * 0.58f, midY, ParseUtil.ParseColor("#CCFFFFFF"), 2.6f);
        dc.DrawLine(cx - rxMid * 0.58f, midY, cx - rxShld * 0.62f, shldY + 2.0f * scale, ParseUtil.ParseColor("#CCFFFFFF"), 2.4f);
        dc.DrawLine(cx + rxMid * 0.56f, midY + 1.0f * scale, cx + rxShld * 0.58f, shldY + 2.5f * scale, ParseUtil.ParseColor("#66FFFFFF"), 1.3f);

        dc.FillEllipse(cx, shldY, rxShld * 1.04f, ry * 0.72f, ParseUtil.ParseColor("#222C261F"));
        Wireframe3DApparatus.DrawWireCylinder3D(dc, cx, shldY - 5.0f * scale, 9.6f * scale, 2.8f * scale, 5.2f * scale,
            0.0f, 0u, ParseUtil.ParseColor("#775CA8D4"), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        Wireframe3DApparatus.DrawWireCylinder3D(dc, cx, shldY - 9.0f * scale, 11.4f * scale, 3.2f * scale, 4.2f * scale,
            0.0f, 0u, Wireframe3DApparatus.CardBg(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        if (lit)
        {
            dc.FillEllipse(cx, shldY - 9.0f * scale, 9.8f * scale, 2.7f * scale, ParseUtil.ParseColor("#30F59E0B"));
        }
        Wireframe3DApparatus.DrawWireCylinder3D(dc, cx, shldY - 15.0f * scale, 4.6f * scale, 1.6f * scale, 6.0f * scale,
            0.0f, 0u, ParseUtil.ParseColor("#FFD9A44E"), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
        dc.DrawLine(cx, shldY - 18.0f * scale, cx, shldY - 14.8f * scale, Wireframe3DApparatus.Ink(), 2.2f);

        if (dangerBlow)
        {
            Wireframe3DApparatus.DrawFlame3D(dc, cx, shldY - 16.5f * scale, scale * 1.2f, Wireframe3DApparatus.Crimson(), Wireframe3DApparatus.Amber(), animClock * 1.5f);
            dc.FillEllipse(cx, shldY + 4.0f * scale, 9.0f * scale, 6.0f * scale, ParseUtil.ParseColor("#88EF6D6D"));
        }
        else if (lit)
        {
            Wireframe3DApparatus.DrawFlame3D(dc, cx, shldY - 17.0f * scale, scale * 0.92f, ParseUtil.ParseColor("#FFEFA038"), ParseUtil.ParseColor("#FFFFF3B0"), animClock);
        }
    }

    // 4. Double-Walled Test Tube v3.1 (flared rolled lip + thick hemispherical bottom refraction)
    public static void DrawTestTube3DV3(DrawingContext dc, float x, float y, float w, float h,
        float fillFrac, uint fillCol, uint edgeCol)
    {
        float cx = x + w * 0.5f;
        float rx = Math.Maxf(6.0f, w * 0.46f);
        float ry = Math.Clampf(rx * 0.30f, 2.5f, 6.0f);
        float wall = Math.Clampf(rx * 0.12f, 1.4f, 3.0f);
        float bodyH = Math.Maxf(14.0f, h - rx);
        Wireframe3DApparatus.DrawWireCylinder3D(dc, cx, y, rx, ry, bodyH, fillFrac, fillCol,
            Wireframe3DApparatus.GlassWash(), edgeCol, Wireframe3DApparatus.HiddenInk());
        Wireframe3DApparatus.DrawEllipseArc(dc, cx, y, rx + 1.5f, ry * 1.08f, false, false, Wireframe3DApparatus.GlassRim(), 1.5f);
        Wireframe3DApparatus.DrawEllipseArc(dc, cx, y, rx - wall, ry * 0.85f, false, false, ParseUtil.ParseColor("#88157A8E"), 0.85f);
        dc.DrawLine(cx - rx + wall, y + ry * 0.3f, cx - rx + wall, y + bodyH, ParseUtil.ParseColor("#58157A8E"), 0.8f);
        dc.DrawLine(cx + rx - wall, y + ry * 0.3f, cx + rx - wall, y + bodyH, ParseUtil.ParseColor("#58157A8E"), 0.8f);
        if (fillFrac > 0.02f)
        {
            dc.FillEllipse(cx, y + bodyH, rx - wall, rx * 0.70f, fillCol);
        }
        Wireframe3DApparatus.DrawEllipseArc(dc, cx, y + bodyH, rx - wall, rx * 0.72f, false, false, ParseUtil.ParseColor("#66157A8E"), 0.9f);
        Wireframe3DApparatus.DrawEllipseArc(dc, cx, y + bodyH, rx, rx * 0.88f, false, false, edgeCol, 1.6f);
    }

    // 5. Spring Dynamometer v3.1 (top metallic lifting ring hooked onto crossbar + bottom J-hook)
    public static void DrawSpringScale3DV3(DrawingContext dc, float cx, float hookBarY, float bodyW, float bodyH,
        float readingFrac, string readoutText)
    {
        float topY = hookBarY + 12.0f;
        dc.StrokeEllipse(cx, hookBarY + 4.5f, 5.2f, 6.8f, Wireframe3DApparatus.Ink(), 2.1f);
        dc.StrokeEllipse(cx, hookBarY + 4.5f, 5.2f, 6.8f, Wireframe3DApparatus.MetalTop(), 0.8f);
        dc.FillEllipse(cx, hookBarY, 3.6f, 3.6f, Wireframe3DApparatus.MetalFront());
        dc.StrokeEllipse(cx, hookBarY, 3.6f, 3.6f, Wireframe3DApparatus.Ink(), 1.15f);
        dc.DrawLine(cx, hookBarY + 10.5f, cx, topY + 1.0f, Wireframe3DApparatus.Ink(), 2.2f);

        Wireframe3DApparatus.DrawWireBox3D(dc, cx - bodyW * 0.5f, topY, bodyW, bodyH, 10.0f,
            Wireframe3DApparatus.CardBg(), ParseUtil.ParseColor("#FFF7F4EC"), Wireframe3DApparatus.MetalFront(),
            Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());

        float slotW = bodyW * 0.44f;
        dc.FillRect(cx - slotW * 0.5f, topY + 8.0f, slotW, bodyH - 16.0f, ParseUtil.ParseColor("#FFEFECE4"));
        dc.StrokeRect(cx - slotW * 0.5f, topY + 8.0f, slotW, bodyH - 16.0f, Wireframe3DApparatus.CardBorder(), 0.9f);
        float spTop = topY + 10.0f;
        float spPtr = spTop + (bodyH - 22.0f) * Math.Clampf(readingFrac, 0.08f, 0.92f);
        int ci = 0;
        float prevX = cx;
        float prevY = spTop;
        while (ci < 10)
        {
            ci = ci + 1;
            float ny = spTop + (spPtr - spTop) * ((float)ci / 10.0f);
            float nx = ci == 10 ? cx : (cx + (ci % 2 == 0 ? 4.2f : -4.2f));
            dc.DrawLine(prevX, prevY, nx, ny, Wireframe3DApparatus.Muted(), 1.2f);
            prevX = nx;
            prevY = ny;
        }
        dc.DrawLine(cx - slotW * 0.62f, spPtr, cx + slotW * 0.62f, spPtr, Wireframe3DApparatus.Crimson(), 2.0f);

        float botY = topY + bodyH;
        dc.DrawLine(cx, botY, cx, botY + 10.0f, Wireframe3DApparatus.Ink(), 1.8f);
        Wireframe3DApparatus.DrawEllipseArc(dc, cx - 2.2f, botY + 12.5f, 4.0f, 4.0f, false, false, Wireframe3DApparatus.Ink(), 1.8f);

        if (readoutText.Length > 0)
        {
            dc.FillRoundedRect(cx + bodyW * 0.5f + 12.0f, topY + 12.0f, 118.0f, 24.0f, 8.0f, 8.0f, Wireframe3DApparatus.CardBg());
            dc.StrokeRoundedRect(cx + bodyW * 0.5f + 12.0f, topY + 12.0f, 118.0f, 24.0f, 8.0f, 8.0f, Wireframe3DApparatus.CardBorder(), 1.0f);
            Wireframe3DApparatus.DrawPlainCentered(dc, readoutText, cx + bodyW * 0.5f + 12.0f, topY + 12.0f, 118.0f, 24.0f, "Droid Sans Fallback", 10.5f, Wireframe3DApparatus.Emerald());
        }
    }
}
