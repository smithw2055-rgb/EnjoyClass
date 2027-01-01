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

    // 3D wireframe translucent particle sphere with equator & meridian ribs
    public static void DrawSphere3D(DrawingContext dc, float cx, float cy, float r, uint mainCol, uint haloCol)
    {
        Wireframe3DApparatus.DrawWireSphere3D(dc, cx, cy, r, mainCol, Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
    }

    // Multi-layered flickering burner flame anchored at (cx, baseY)
    public static void DrawFlame(DrawingContext dc, float cx, float baseY, float scale, uint outerCol, uint innerCol, float animClock)
    {
        Wireframe3DApparatus.DrawFlame3D(dc, cx, baseY, scale, outerCol, innerCol, animClock);
    }

    // Unified 3D wireframe alcohol lamp (shared with Physics)
    public static void DrawAlcoholLamp(DrawingContext dc, float cx, float baseY, float scale, bool lit, bool dangerBlow, float animClock)
    {
        Wireframe3DApparatus.DrawAlcoholLamp3D(dc, cx, baseY, scale, lit, dangerBlow, animClock);
    }

    // Unified 3D wireframe retort stand with bosshead & clamp arm (shared with Physics)
    public static void DrawRetortStand(DrawingContext dc, float poleX, float baseY, float topY, float clampY, float clampTargetX)
    {
        Wireframe3DApparatus.DrawRetortStand3D(dc, poleX, baseY, topY, clampY, clampTargetX);
    }

    // Unified 3D wireframe borosilicate beaker (shared with Physics)
    public static void DrawBeaker(DrawingContext dc, float x, float y, float w, float h, float fillFrac, uint liqCol, uint edgeCol)
    {
        Wireframe3DApparatus.DrawBeaker3D(dc, x, y, w, h, fillFrac, liqCol, edgeCol, true);
    }

    // Unified 3D wireframe Erlenmeyer conical flask (shared with Physics)
    public static void DrawConicalFlask(DrawingContext dc, float cx, float topY, float w, float h, float fillFrac, uint liqCol, uint edgeCol)
    {
        Wireframe3DApparatus.DrawConicalFlask3D(dc, cx, topY, w, h, fillFrac, liqCol, edgeCol);
    }

    // Unified 3D wireframe gas collection jar (shared with Physics)
    public static void DrawGasJar(DrawingContext dc, float x, float y, float w, float h, float fillFrac, uint liqCol, uint edgeCol, bool hasStopper, bool showFifths)
    {
        Wireframe3DApparatus.DrawGlassJar3D(dc, x, y, w, h, fillFrac, liqCol, edgeCol, hasStopper, showFifths, false);
    }

    // Unified 3D wireframe inclined test tube (shared with Physics)
    public static void DrawTiltedTestTube(DrawingContext dc, float x, float y, float w, float h, uint powderCol, bool hasCotton, uint edgeCol)
    {
        Wireframe3DApparatus.DrawTestTube3D(dc, x, y, w, h, 0.45f, powderCol, edgeCol, true, hasCotton);
    }

    // Graduated burette with cyan stopcock valve and falling droplet animation
    public static void DrawBurette(DrawingContext dc, float cx, float topY, float h, float fillFrac, bool dripping, float animClock)
    {
        uint glassFill = ParseUtil.ParseColor("#2268C2EE");
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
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
