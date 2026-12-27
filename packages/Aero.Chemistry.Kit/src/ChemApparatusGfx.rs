module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Shared 2.5D borosilicate glassware, burners, retort stands, flames, and vector helper primitives
// for EnjoyClass Chemistry (Ch1-Ch9) matching the deep navy (#091522) + cyan/amber/violet studio palette.
public class ChemApparatusGfx
{
    public static void DrawDashedLine(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick)
    {
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 3.0f) { return; }
        int segs = (int)(len / 9.0f);
        if (segs < 2) { segs = 2; }
        if (segs > 32) { segs = 32; }
        int i = 0;
        while (i < segs)
        {
            float t0 = (float)i / (float)segs;
            float t1 = ((float)i + 0.56f) / (float)segs;
            if (t1 > 1.0f) { t1 = 1.0f; }
            dc.DrawLine(x0 + dx * t0, y0 + dy * t0, x0 + dx * t1, y0 + dy * t1, col, thick);
            i = i + 1;
        }
    }

    public static void DrawArrow(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick)
    {
        dc.DrawLine(x0, y0, x1, y1, col, thick);
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 4.0f) { return; }
        float ux = dx / len;
        float uy = dy / len;
        float head = 8.0f + thick * 0.8f;
        float px = -uy;
        float py = ux;
        dc.DrawLine(x1, y1, x1 - ux * head + px * (head * 0.48f), y1 - uy * head + py * (head * 0.48f), col, thick);
        dc.DrawLine(x1, y1, x1 - ux * head - px * (head * 0.48f), y1 - uy * head - py * (head * 0.48f), col, thick);
    }

    // 3D-shaded translucent particle sphere with soft outer halo & top-left specular dot
    public static void DrawSphere3D(DrawingContext dc, float cx, float cy, float r, uint mainCol, uint haloCol)
    {
        dc.FillEllipse(cx, cy, r + 3.2f, r + 3.2f, haloCol);
        dc.FillEllipse(cx, cy, r, r, mainCol);
        dc.FillEllipse(cx - r * 0.30f, cy - r * 0.30f, r * 0.28f, r * 0.24f, ParseUtil.ParseColor("#99FFFFFF"));
    }

    // Multi-layered realistic flickering burner flame anchored at (cx, baseY)
    public static void DrawFlame(DrawingContext dc, float cx, float baseY, float scale, uint outerCol, uint innerCol, float animClock)
    {
        float wob = Math.Sinf(animClock * 9.5f) * 2.4f * scale;
        float fw = 20.0f * scale;
        float fh = 32.0f * scale + Math.Cosf(animClock * 7.2f) * 2.5f * scale;
        dc.FillEllipse(cx, baseY - fh * 0.42f, fw * 0.72f, fh * 0.56f, ParseUtil.ParseColor("#26FFB65E"));
        dc.DrawPath("M 50 0 L 82 48 L 96 78 L 76 100 L 24 100 L 4 78 L 18 48 Z",
            cx - fw * 0.5f + wob * 0.35f, baseY - fh, fw, fh, outerCol, ParseUtil.ParseColor("#00000000"), 0.0f);
        float iw = fw * 0.52f;
        float ih = fh * 0.58f;
        dc.DrawPath("M 50 0 L 85 58 L 74 100 L 26 100 L 15 58 Z",
            cx - iw * 0.5f + wob * 0.20f, baseY - ih, iw, ih, innerCol, ParseUtil.ParseColor("#00000000"), 0.0f);
        dc.FillEllipse(cx, baseY - ih * 0.22f, iw * 0.24f, ih * 0.22f, ParseUtil.ParseColor("#BB38E2FF"));
    }

    // Realistic alcohol lamp (glass body + liquid + wick collar + optional 3-zone flame or blow-out flashback)
    public static void DrawAlcoholLamp(DrawingContext dc, float cx, float baseY, float scale, bool lit, bool dangerBlow, float animClock)
    {
        float w = 54.0f * scale;
        float h = 42.0f * scale;
        uint glassFill = ParseUtil.ParseColor("#2A7CC9E8");
        uint glassEdge = ParseUtil.ParseColor("#CC7ADDF7");
        uint liqCol = ParseUtil.ParseColor("#5538E2FF");
        uint steel = ParseUtil.ParseColor("#FF6C879B");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");

        // Lamp base shadow & glass trapezoidal body
        dc.FillEllipse(cx, baseY + 2.0f, w * 0.54f, 4.5f * scale, ParseUtil.ParseColor("#66040A12"));
        dc.DrawPath("M 26 0 L 74 0 L 96 86 L 88 100 L 12 100 L 4 86 Z",
            cx - w * 0.5f, baseY - h, w, h, glassFill, glassEdge, 1.5f);
        // Alcohol liquid inside lower 58%
        dc.DrawPath("M 18 42 L 82 42 L 94 86 L 86 98 L 14 98 L 6 86 Z",
            cx - w * 0.5f, baseY - h, w, h, liqCol, ParseUtil.ParseColor("#00000000"), 0.0f);
        // Glass specular highlight streak
        dc.DrawLine(cx - w * 0.28f, baseY - h * 0.82f, cx - w * 0.36f, baseY - h * 0.18f, ParseUtil.ParseColor("#77FFFFFF"), 1.8f);
        // Ceramic collar & cotton wick
        dc.FillRoundedRect(cx - 8.0f * scale, baseY - h - 7.0f * scale, 16.0f * scale, 8.0f * scale, 2.5f, 2.5f, steel);
        dc.DrawLine(cx, baseY - h - 13.0f * scale, cx, baseY - h * 0.18f, ParseUtil.ParseColor("#FFD8E6F2"), 2.2f);

        if (dangerBlow)
        {
            DrawFlame(dc, cx, baseY - h - 10.0f * scale, scale * 1.25f, red, amber, animClock * 1.5f);
            // Flashback glow inside lamp neck
            dc.FillEllipse(cx, baseY - h + 6.0f * scale, 10.0f * scale, 7.0f * scale, ParseUtil.ParseColor("#88EF6D6D"));
        }
        else if (lit)
        {
            DrawFlame(dc, cx, baseY - h - 11.0f * scale, scale * 0.88f, amber, ParseUtil.ParseColor("#FFFFF3B0"), animClock);
        }
    }

    // Dark-metal laboratory retort stand with horizontal clamp arm
    public static void DrawRetortStand(DrawingContext dc, float poleX, float baseY, float topY, float clampY, float clampTargetX)
    {
        uint steelDark = ParseUtil.ParseColor("#FF2A3E52");
        uint steelMid = ParseUtil.ParseColor("#FF5C778E");
        uint steelHi = ParseUtil.ParseColor("#FF95AFC6");
        float dir = clampTargetX >= poleX ? 1.0f : -1.0f;
        // Heavy stand base plate
        dc.FillRoundedRect(poleX - (dir > 0.0f ? 18.0f : 72.0f), baseY - 8.0f, 90.0f, 10.0f, 3.0f, 3.0f, steelDark);
        dc.StrokeRoundedRect(poleX - (dir > 0.0f ? 18.0f : 72.0f), baseY - 8.0f, 90.0f, 10.0f, 3.0f, 3.0f, steelMid, 1.2f);
        // Vertical iron rod with highlight
        dc.FillRoundedRect(poleX - 3.0f, topY, 6.0f, baseY - topY - 6.0f, 2.0f, 2.0f, steelMid);
        dc.DrawLine(poleX - 1.2f, topY + 2.0f, poleX - 1.2f, baseY - 8.0f, steelHi, 1.0f);
        // Bosshead + horizontal clamp arm + jaws
        dc.FillRoundedRect(poleX - 6.5f, clampY - 5.5f, 13.0f, 11.0f, 2.5f, 2.5f, steelDark);
        dc.StrokeRoundedRect(poleX - 6.5f, clampY - 5.5f, 13.0f, 11.0f, 2.5f, 2.5f, steelHi, 1.0f);
        dc.DrawLine(poleX, clampY, clampTargetX, clampY, steelHi, 3.2f);
        dc.FillEllipse(clampTargetX, clampY, 4.5f, 4.5f, steelHi);
    }

    // Borosilicate glass beaker with spout, meniscus, ticks, and specular glass streaks
    public static void DrawBeaker(DrawingContext dc, float x, float y, float w, float h, float fillFrac, uint liqCol, uint edgeCol)
    {
        uint glassFill = ParseUtil.ParseColor("#1E60B8E8");
        float clamped = Math.Clampf(fillFrac, 0.0f, 0.90f);
        // Base shadow
        dc.FillEllipse(x + w * 0.5f, y + h + 2.0f, w * 0.48f, 4.5f, ParseUtil.ParseColor("#55040A12"));
        // Glass silhouette with subtle left pouring lip
        dc.DrawPath("M 0 3 L 8 0 L 96 0 L 96 92 L 88 100 L 12 100 L 4 92 L 4 10 Z",
            x, y, w, h, glassFill, edgeCol, 1.8f);
        if (clamped > 0.02f)
        {
            float liqH = (h - 8.0f) * clamped;
            float ly = y + h - 4.0f - liqH;
            dc.FillRoundedRect(x + 5.0f, ly, w - 10.0f, liqH, 4.0f, 4.0f, liqCol);
            dc.FillEllipse(x + w * 0.5f, ly, (w - 10.0f) * 0.5f, 4.5f, ParseUtil.ParseColor("#44FFFFFF"));
            dc.StrokeEllipse(x + w * 0.5f, ly, (w - 10.0f) * 0.5f, 4.5f, edgeCol, 1.0f);
        }
        // Graduated volume ticks on right inner wall
        int ti = 1;
        while (ti <= 4)
        {
            float ty = y + h - 10.0f - (h - 24.0f) * ((float)ti * 0.22f);
            dc.DrawLine(x + w - (ti % 2 == 0 ? 18.0f : 13.0f), ty, x + w - 6.0f, ty, ParseUtil.ParseColor("#88EAF6FF"), 1.0f);
            ti = ti + 1;
        }
        // Left vertical borosilicate specular reflection
        dc.DrawLine(x + 11.0f, y + 10.0f, x + 11.0f, y + h - 12.0f, ParseUtil.ParseColor("#55FFFFFF"), 2.4f);
    }

    // Authentic trapezoidal Erlenmeyer conical flask with flared rim, liquid clipped to taper & specular sheen
    public static void DrawConicalFlask(DrawingContext dc, float cx, float topY, float w, float h, float fillFrac, uint liqCol, uint edgeCol)
    {
        float x = cx - w * 0.5f;
        uint glassFill = ParseUtil.ParseColor("#2068C2EE");
        float clamped = Math.Clampf(fillFrac, 0.0f, 0.68f);

        dc.FillEllipse(cx, topY + h + 2.0f, w * 0.48f, 4.5f, ParseUtil.ParseColor("#55040A12"));
        // Liquid fills trapezoidal lower chamber cleanly (from y=34% neck base down to 98%)
        if (clamped > 0.02f)
        {
            float topPct = 96.0f - clamped * 86.0f; // 96 down to ~37
            float neckRatio = (topPct - 30.0f) / 66.0f;
            if (neckRatio < 0.0f) { neckRatio = 0.0f; }
            float halfW = 16.0f + neckRatio * 31.0f; // 16 at neck -> 47 at bottom
            float lx0 = 50.0f - halfW;
            float lx1 = 50.0f + halfW;
            string liqPath = "M " + (int)lx0 + " " + (int)topPct + " L " + (int)lx1 + " " + (int)topPct + " L 95 92 L 88 98 L 12 98 L 5 92 Z";
            dc.DrawPath(liqPath, x, topY, w, h, liqCol, ParseUtil.ParseColor("#00000000"), 0.0f);
            float menY = topY + h * (topPct / 100.0f);
            float menRx = w * (halfW / 100.0f);
            dc.FillEllipse(cx, menY, menRx, 3.8f, ParseUtil.ParseColor("#44FFFFFF"));
            dc.StrokeEllipse(cx, menY, menRx, 3.8f, edgeCol, 0.9f);
        }
        // Conical flask glass outline
        dc.DrawPath("M 32 0 L 68 0 L 65 7 L 65 30 L 96 90 L 89 100 L 11 100 L 4 90 L 35 30 L 35 7 Z",
            x, topY, w, h, glassFill, edgeCol, 1.8f);
        // Rim ellipse + left wall highlight
        dc.StrokeEllipse(cx, topY + 2.0f, w * 0.17f, 2.8f, edgeCol, 1.2f);
        dc.DrawLine(x + w * 0.36f, topY + h * 0.34f, x + w * 0.15f, topY + h * 0.88f, ParseUtil.ParseColor("#55FFFFFF"), 2.2f);
    }

    // Wide-mouth borosilicate gas collection jar with optional rubber stopper and 5 equal volume ticks
    public static void DrawGasJar(DrawingContext dc, float x, float y, float w, float h, float fillFrac, uint liqCol, uint edgeCol, bool hasStopper, bool showFifths)
    {
        uint glassFill = ParseUtil.ParseColor("#1E64BEEB");
        float clamped = Math.Clampf(fillFrac, 0.0f, 0.92f);
        float bodyTop = y + h * 0.13f;
        float bodyH = h * 0.87f;

        dc.FillEllipse(x + w * 0.5f, y + h + 2.0f, w * 0.46f, 4.5f, ParseUtil.ParseColor("#55040A12"));
        // Liquid inside jar body
        if (clamped > 0.01f)
        {
            float liqH = (bodyH - 6.0f) * clamped;
            float ly = y + h - 3.0f - liqH;
            dc.FillRoundedRect(x + 6.0f, ly, w - 12.0f, liqH, 4.0f, 4.0f, liqCol);
            dc.FillEllipse(x + w * 0.5f, ly, (w - 12.0f) * 0.5f, 4.2f, ParseUtil.ParseColor("#55FFFFFF"));
            dc.StrokeEllipse(x + w * 0.5f, ly, (w - 12.0f) * 0.5f, 4.2f, ParseUtil.ParseColor("#CC3FE0C0"), 1.2f);
        }
        // Wide-mouth bottle silhouette (neck + shoulders + body)
        dc.DrawPath("M 22 0 L 78 0 L 74 12 L 95 22 L 96 93 L 88 100 L 12 100 L 4 93 L 5 22 L 26 12 Z",
            x, y, w, h, glassFill, edgeCol, 1.9f);
        // Optional rubber stopper plugged into neck
        if (hasStopper)
        {
            dc.DrawPath("M 22 0 L 78 0 L 72 100 L 28 100 Z",
                x + w * 0.18f, y - 9.0f, w * 0.64f, 19.0f, ParseUtil.ParseColor("#FF2D3C4E"), ParseUtil.ParseColor("#FF7A95AC"), 1.3f);
            dc.FillEllipse(x + w * 0.5f, y - 9.0f, w * 0.18f, 3.0f, ParseUtil.ParseColor("#FF475C72"));
        }
        // Specular vertical highlight on left shoulder & wall
        dc.DrawLine(x + 12.0f, bodyTop + 14.0f, x + 12.0f, y + h - 12.0f, ParseUtil.ParseColor("#55FFFFFF"), 2.4f);

        if (showFifths)
        {
            uint teal = ParseUtil.ParseColor("#FF3FE0C0");
            uint muted = ParseUtil.ParseColor("#AA95AFC6");
            int d = 1;
            while (d <= 5)
            {
                float dy = y + h - 4.0f - (bodyH - 12.0f) * ((float)d * 0.20f);
                dc.DrawLine(x + w - (d == 1 ? 24.0f : 18.0f), dy, x + w - 6.0f, dy, d == 1 ? teal : muted, d == 1 ? 2.0f : 1.1f);
                dc.DrawText(d + "/5", x + w - 42.0f, dy - 6.5f, 24.0f, 13.0f, "Consolas", 8.8f, d == 1 ? teal : muted);
                d = d + 1;
            }
        }
    }

    // Properly inclined test tube (mouth slightly tilted downward for safe solid heating!)
    public static void DrawTiltedTestTube(DrawingContext dc, float x, float y, float w, float h, uint powderCol, bool hasCotton, uint edgeCol)
    {
        uint glassFill = ParseUtil.ParseColor("#2268C2EE");
        // Tube slopes downward from closed left end (y+6%) toward right open mouth (y+28%), ~8 deg safe tilt
        dc.DrawPath("M 6 6 L 96 24 L 94 74 L 6 56 L 0 42 L 0 18 Z",
            x, y, w, h, glassFill, edgeCol, 1.8f);
        // Solid reagent powder settled in closed bottom-left end
        dc.DrawPath("M 7 32 L 42 40 L 40 60 L 8 54 L 3 44 Z",
            x, y, w, h, powderCol, ParseUtil.ParseColor("#00000000"), 0.0f);
        // Optional white cotton plug near mouth to stop KMnO4 dust
        if (hasCotton)
        {
            dc.FillEllipse(x + w * 0.84f, y + h * 0.46f, 6.5f, 10.5f, ParseUtil.ParseColor("#DDEAF6FF"));
            dc.StrokeEllipse(x + w * 0.84f, y + h * 0.46f, 6.5f, 10.5f, ParseUtil.ParseColor("#FF95AFC6"), 1.0f);
        }
        // Rubber stopper on mouth
        dc.DrawPath("M 0 0 L 100 10 L 100 90 L 0 100 Z",
            x + w * 0.92f, y + h * 0.24f, 12.0f, h * 0.50f, ParseUtil.ParseColor("#FF2E3E50"), ParseUtil.ParseColor("#FF7A95AC"), 1.2f);
        // Specular highlight along top edge
        dc.DrawLine(x + w * 0.10f, y + h * 0.14f, x + w * 0.78f, y + h * 0.28f, ParseUtil.ParseColor("#66FFFFFF"), 1.8f);
    }

    // Graduated burette with cyan stopcock valve and falling droplet animation
    public static void DrawBurette(DrawingContext dc, float cx, float topY, float h, float fillFrac, bool dripping, float animClock)
    {
        uint glassFill = ParseUtil.ParseColor("#2268C2EE");
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        float bw = 18.0f;
        float bodyH = h * 0.74f;
        float clamped = Math.Clampf(fillFrac, 0.08f, 0.94f);

        // Glass graduated tube
        dc.FillRoundedRect(cx - bw * 0.5f, topY, bw, bodyH, 3.0f, 3.0f, glassFill);
        float liqH = bodyH * clamped;
        dc.FillRoundedRect(cx - bw * 0.5f + 2.0f, topY + bodyH - liqH, bw - 4.0f, liqH, 2.0f, 2.0f, ParseUtil.ParseColor("#6638E2FF"));
        dc.StrokeRoundedRect(cx - bw * 0.5f, topY, bw, bodyH, 3.0f, 3.0f, cyan, 1.5f);
        // Fine graduation ticks
        int ti = 1;
        while (ti <= 7)
        {
            float ty = topY + (float)ti * (bodyH / 8.0f);
            dc.DrawLine(cx + 1.0f, ty, cx + bw * 0.5f - 1.0f, ty, ParseUtil.ParseColor("#AAEAF6FF"), ti % 2 == 0 ? 1.3f : 0.8f);
            ti = ti + 1;
        }
        // Tapered lower tip & luminous cyan stopcock valve
        float valveY = topY + bodyH + 8.0f;
        dc.DrawLine(cx, topY + bodyH, cx, topY + h, cyan, 3.2f);
        dc.FillRoundedRect(cx - 11.0f, valveY - 4.0f, 22.0f, 8.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF184A64"));
        dc.StrokeRoundedRect(cx - 11.0f, valveY - 4.0f, 22.0f, 8.0f, 3.0f, 3.0f, cyan, 1.4f);
        dc.FillEllipse(cx + 12.0f, valveY, 4.5f, 4.5f, cyan);
        // Specular streak
        dc.DrawLine(cx - bw * 0.28f, topY + 4.0f, cx - bw * 0.28f, topY + bodyH - 4.0f, ParseUtil.ParseColor("#66FFFFFF"), 1.6f);

        if (dripping)
        {
            float dy = topY + h + 4.0f + ChemCoreClient.Wrap(animClock * 56.0f, 34.0f);
            dc.FillEllipse(cx, dy, 2.8f, 4.2f, cyan);
            dc.FillEllipse(cx - 0.8f, dy - 1.0f, 1.0f, 1.2f, ink);
        }
    }
}
