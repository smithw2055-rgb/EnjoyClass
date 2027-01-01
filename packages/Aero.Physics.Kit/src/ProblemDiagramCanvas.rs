// @aero-asset guid=c9f31d20-7b4e-4d1a-8e62-1a5c9e0b42f1
module Aero.Physics.Kit;

import Aero.UI;
import RealScript.Math;

// Parametric MTSDF vector diagram canvas for Schema v2.0 `diagramSpec`.
// Supports all 18 Physics diagram kinds (G8A/G8B/Zhongkao) with high-contrast
// light (warm paper) and dark palettes, crisp axes/ticks/units/key points.
public class ProblemDiagramCanvas : CustomDrawElement
{
    public string Kind { get; set; } = "";
    public string ParamsJson { get; set; } = "";
    public string Caption { get; set; } = "";
    public bool DarkMode { get; set; } = false;

    public override string GetTypeName() { return "Aero.Physics.Kit.ProblemDiagramCanvas"; }

    public void SetSpec(string kind, string paramsJson, string caption)
    {
        Kind = kind != null ? kind : "";
        ParamsJson = paramsJson != null ? paramsJson : "";
        Caption = caption != null ? caption : "";
        this.InvalidateDraw();
    }

    public void Clear()
    {
        Kind = "";
        ParamsJson = "";
        Caption = "";
        this.InvalidateDraw();
    }

    // --- Minimal RealScript JSON helpers (no regex / LINQ) ---
    private static int IndexOfFrom(string s, string sub, int start)
    {
        if (s == null || sub == null || start < 0 || start >= s.Length) { return -1; }
        string tail = s.Substring(start, s.Length - start);
        int rel = tail.IndexOf(sub);
        return rel < 0 ? -1 : (start + rel);
    }

    private static string JsonRawVal(string json, string key)
    {
        if (json == null || json == "" || key == null || key == "") { return ""; }
        string pat = "\"" + key + "\"";
        int p = json.IndexOf(pat);
        if (p < 0) { return ""; }
        int colon = IndexOfFrom(json, ":", p + pat.Length);
        if (colon < 0) { return ""; }
        int i = colon + 1;
        while (i < json.Length && (json.Substring(i, 1) == " " || json.Substring(i, 1) == "\t")) { i = i + 1; }
        if (i >= json.Length) { return ""; }
        string ch = json.Substring(i, 1);
        if (ch == "\"")
        {
            int j = i + 1;
            while (j < json.Length)
            {
                string cj = json.Substring(j, 1);
                if (cj == "\\" && j + 1 < json.Length) { j = j + 2; continue; }
                if (cj == "\"") { return json.Substring(i + 1, j - i - 1); }
                j = j + 1;
            }
            return "";
        }
        int end = i;
        while (end < json.Length)
        {
            string ce = json.Substring(end, 1);
            if (ce == "," || ce == "}" || ce == "]" || ce == " " || ce == "\n" || ce == "\r") { break; }
            end = end + 1;
        }
        return json.Substring(i, end - i);
    }

    private static string JsonStr(string json, string key, string fallback)
    {
        string v = JsonRawVal(json, key);
        return v == "" ? fallback : v;
    }

    private static bool JsonBool(string json, string key, bool fallback)
    {
        string v = JsonRawVal(json, key);
        if (v == "true") { return true; }
        if (v == "false") { return false; }
        return fallback;
    }

    private static float ParseFloatSimple(string s, float fallback)
    {
        if (s == null || s == "") { return fallback; }
        bool neg = false;
        int i = 0;
        if (s.Substring(0, 1) == "-") { neg = true; i = 1; }
        else if (s.Substring(0, 1) == "+") { i = 1; }
        string digits = "0123456789";
        float intPart = 0.0f;
        float fracPart = 0.0f;
        float fracDiv = 1.0f;
        bool inFrac = false;
        bool any = false;
        while (i < s.Length)
        {
            string ch = s.Substring(i, 1);
            if (ch == "." && !inFrac) { inFrac = true; i = i + 1; continue; }
            int d = digits.IndexOf(ch);
            if (d < 0) { break; }
            any = true;
            if (!inFrac) { intPart = intPart * 10.0f + (float)d; }
            else { fracDiv = fracDiv * 10.0f; fracPart = fracPart + (float)d / fracDiv; }
            i = i + 1;
        }
        if (!any) { return fallback; }
        float val = intPart + fracPart;
        return neg ? -val : val;
    }

    private static float JsonNum(string json, string key, float fallback)
    {
        string v = JsonRawVal(json, key);
        return ParseFloatSimple(v, fallback);
    }

    // --- Palette helpers ---
    private uint BgCol() { return DarkMode ? ParseUtil.ParseColor("#FF141D28") : ParseUtil.ParseColor("#FFF9F5ED"); }
    private uint CardCol() { return DarkMode ? ParseUtil.ParseColor("#FF1B2736") : ParseUtil.ParseColor("#FFFEFDFB"); }
    private uint GridCol() { return DarkMode ? ParseUtil.ParseColor("#FF233245") : ParseUtil.ParseColor("#FFECE5D8"); }
    private uint BorderCol() { return DarkMode ? ParseUtil.ParseColor("#FF334A64") : ParseUtil.ParseColor("#FFD8D1C4"); }
    private uint InkCol() { return DarkMode ? ParseUtil.ParseColor("#FFE8EEF5") : ParseUtil.ParseColor("#FF1F252B"); }
    private uint MutedCol() { return DarkMode ? ParseUtil.ParseColor("#FF9FB0C3") : ParseUtil.ParseColor("#FF5C6670"); }
    private uint CyanCol() { return DarkMode ? ParseUtil.ParseColor("#FF4DD4EB") : ParseUtil.ParseColor("#FF157A8E"); }
    private uint AmberCol() { return DarkMode ? ParseUtil.ParseColor("#FFFFB84D") : ParseUtil.ParseColor("#FFB45F06"); }
    private uint TealCol() { return DarkMode ? ParseUtil.ParseColor("#FF3CD9A0") : ParseUtil.ParseColor("#FF147A5E"); }
    private uint RedCol() { return DarkMode ? ParseUtil.ParseColor("#FFFF6E6E") : ParseUtil.ParseColor("#FFB63B32"); }
    private uint WaterFill() { return DarkMode ? ParseUtil.ParseColor("#552BB6E8") : ParseUtil.ParseColor("#442698D8"); }
    private uint SoftPurple() { return DarkMode ? ParseUtil.ParseColor("#FFA78BFA") : ParseUtil.ParseColor("#FF6247AA"); }

    private void Arrow(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick)
    {
        dc.DrawLine(x0, y0, x1, y1, col, thick);
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 2.0f) { return; }
        float ux = dx / len;
        float uy = dy / len;
        dc.DrawLine(x1, y1, x1 - ux * 7.5f - uy * 4.0f, y1 - uy * 7.5f + ux * 4.0f, col, thick);
        dc.DrawLine(x1, y1, x1 - ux * 7.5f + uy * 4.0f, y1 - uy * 7.5f - ux * 4.0f, col, thick);
    }

    private void Dashed(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick, float seg)
    {
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 2.0f) { return; }
        float step = seg < 3.0f ? 6.0f : seg;
        int n = (int)(len / step);
        if (n < 2) { n = 2; }
        if (n > 40) { n = 40; }
        int i = 0;
        while (i < n)
        {
            float t0 = (float)i / (float)n;
            float t1 = ((float)i + 0.55f) / (float)n;
            if (t1 > 1.0f) { t1 = 1.0f; }
            dc.DrawLine(x0 + dx * t0, y0 + dy * t0, x0 + dx * t1, y0 + dy * t1, col, thick);
            i = i + 1;
        }
    }

    private void Txt(DrawingContext dc, string s, float x, float y, float w, float h, float sz, uint col, HorizontalAlignment ha)
    {
        FormulaDraw.Text(dc, s, x, y, w, h, "Droid Sans Fallback", sz, col, ha, VerticalAlignment.Center);
    }

    private string Fmt1(float v)
    {
        return LabPresetsCatalog.Fmt1(v);
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 60.0f || h < 50.0f) { return; }

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, BgCol());
        float gx = 24.0f;
        while (gx < w) { dc.DrawLine(gx, 0.0f, gx, h, GridCol(), 0.65f); gx = gx + 24.0f; }
        float gy = 24.0f;
        while (gy < h) { dc.DrawLine(0.0f, gy, w, gy, GridCol(), 0.65f); gy = gy + 24.0f; }
        dc.StrokeRoundedRect(0.5f, 0.5f, w - 1.0f, h - 1.0f, 8.0f, 8.0f, BorderCol(), 1.1f);

        float plotH = Caption != "" ? (h - 24.0f) : h;

        if (Kind == "wave_dual") { DrawWaveDual(dc, w, plotH); }
        else if (Kind == "reflection_ray") { DrawReflectionRay(dc, w, plotH); }
        else if (Kind == "plane_mirror") { DrawPlaneMirror(dc, w, plotH); }
        else if (Kind == "pinhole_shadow") { DrawPinholeShadow(dc, w, plotH); }
        else if (Kind == "refraction_ray") { DrawRefractionRay(dc, w, plotH); }
        else if (Kind == "convex_lens") { DrawConvexLens(dc, w, plotH); }
        else if (Kind == "tt_curve") { DrawTtCurve(dc, w, plotH); }
        else if (Kind == "st_vt_graph") { DrawStVtGraph(dc, w, plotH); }
        else if (Kind == "mv_plot") { DrawMvPlot(dc, w, plotH); }
        else if (Kind == "force_body") { DrawForceBody(dc, w, plotH); }
        else if (Kind == "force_slope") { DrawForceSlope(dc, w, plotH); }
        else if (Kind == "liquid_vessel") { DrawLiquidVessel(dc, w, plotH); }
        else if (Kind == "buoyancy_fh") { DrawBuoyancyFh(dc, w, plotH); }
        else if (Kind == "boat_stone") { DrawBoatStone(dc, w, plotH); }
        else if (Kind == "pulley_system") { DrawPulleySystem(dc, w, plotH); }
        else if (Kind == "circuit_basic") { DrawCircuitBasic(dc, w, plotH); }
        else if (Kind == "sensor_curve") { DrawSensorCurve(dc, w, plotH); }
        else if (Kind == "energy_flow") { DrawEnergyFlow(dc, w, plotH); }
        else
        {
            string msg = Kind == "" ? "本题无需配图" : ("示意图 [" + Kind + "]");
            Txt(dc, msg, 16.0f, 16.0f, w - 32.0f, plotH - 32.0f, 11.5f, MutedCol(), HorizontalAlignment.Center);
        }

        if (Caption != "")
        {
            dc.FillRoundedRect(8.0f, h - 22.0f, w - 16.0f, 19.0f, 4.0f, 4.0f, CardCol());
            Txt(dc, Caption, 14.0f, h - 22.0f, w - 28.0f, 19.0f, 10.2f, MutedCol(), HorizontalAlignment.Center);
        }
    }

    // 1. wave_dual: dual oscilloscope waveforms
    private void DrawWaveDual(DrawingContext dc, float w, float h)
    {
        float fA = Math.Clampf(JsonNum(ParamsJson, "freqA", 2.0f), 0.5f, 8.0f);
        float aA = Math.Clampf(JsonNum(ParamsJson, "ampA", 0.75f), 0.15f, 1.0f);
        float fB = Math.Clampf(JsonNum(ParamsJson, "freqB", 4.0f), 0.5f, 8.0f);
        float aB = Math.Clampf(JsonNum(ParamsJson, "ampB", 0.45f), 0.15f, 1.0f);
        string lA = JsonStr(ParamsJson, "labelA", "甲波");
        string lB = JsonStr(ParamsJson, "labelB", "乙波");
        float winMs = JsonNum(ParamsJson, "windowMs", 10.0f);

        float padL = 38.0f;
        float padR = 18.0f;
        float x0 = padL;
        float x1 = w - padR;
        float midA = h * 0.30f;
        float midB = h * 0.72f;
        float maxAmp = Math.Clampf(h * 0.17f, 14.0f, 34.0f);

        // Axes A & B
        Arrow(dc, x0, midA, x1, midA, MutedCol(), 1.1f);
        Arrow(dc, x0, midA + maxAmp + 4.0f, x0, midA - maxAmp - 6.0f, MutedCol(), 1.1f);
        Arrow(dc, x0, midB, x1, midB, MutedCol(), 1.1f);
        Arrow(dc, x0, midB + maxAmp + 4.0f, x0, midB - maxAmp - 6.0f, MutedCol(), 1.1f);

        int steps = 64;
        float pw = x1 - x0 - 8.0f;
        int i = 0;
        while (i < steps)
        {
            float t0 = (float)i / (float)steps;
            float t1 = (float)(i + 1) / (float)steps;
            float px0 = x0 + t0 * pw;
            float px1 = x0 + t1 * pw;
            float ya0 = midA - Math.Sinf(t0 * fA * 6.283185f) * aA * maxAmp;
            float ya1 = midA - Math.Sinf(t1 * fA * 6.283185f) * aA * maxAmp;
            dc.DrawLine(px0, ya0, px1, ya1, CyanCol(), 2.0f);
            float yb0 = midB - Math.Sinf(t0 * fB * 6.283185f) * aB * maxAmp;
            float yb1 = midB - Math.Sinf(t1 * fB * 6.283185f) * aB * maxAmp;
            dc.DrawLine(px0, yb0, px1, yb1, AmberCol(), 2.0f);
            i = i + 1;
        }
        Txt(dc, lA + " (y/振幅)", 6.0f, midA - maxAmp - 8.0f, 120.0f, 16.0f, 10.2f, CyanCol(), HorizontalAlignment.Left);
        Txt(dc, lB + " (y/振幅)", 6.0f, midB - maxAmp - 8.0f, 120.0f, 16.0f, 10.2f, AmberCol(), HorizontalAlignment.Left);
        Txt(dc, "0", x0 - 12.0f, midB + 2.0f, 14.0f, 14.0f, 9.5f, MutedCol(), HorizontalAlignment.Right);
        Txt(dc, "t / ms (满窗 " + Fmt1(winMs) + " ms)", x1 - 140.0f, midB + maxAmp - 10.0f, 140.0f, 16.0f, 9.6f, MutedCol(), HorizontalAlignment.Right);
    }

    // 2. reflection_ray
    private void DrawReflectionRay(DrawingContext dc, float w, float h)
    {
        float inc = Math.Clampf(JsonNum(ParamsJson, "incidentDeg", 40.0f), 10.0f, 80.0f);
        float tilt = Math.Clampf(JsonNum(ParamsJson, "mirrorTiltDeg", 0.0f), -25.0f, 25.0f);
        bool showNormal = JsonBool(ParamsJson, "showNormal", true);
        float cx = w * 0.50f;
        float cy = h * 0.72f;
        float mLen = Math.Clampf(w * 0.34f, 65.0f, 150.0f);
        float tr = tilt * 0.01745329f;
        float mx = Math.Cosf(tr) * mLen;
        float my = Math.Sinf(tr) * mLen;
        dc.DrawLine(cx - mx, cy - my, cx + mx, cy + my, InkCol(), 2.6f);
        // Hatch under mirror
        int k = -4;
        while (k <= 4)
        {
            float hx = cx + (float)k * (mx * 0.22f);
            float hy = cy + (float)k * (my * 0.22f);
            dc.DrawLine(hx, hy, hx - 7.0f, hy + 8.0f, MutedCol(), 1.1f);
            k = k + 1;
        }
        float rLen = Math.Clampf(h * 0.56f, 55.0f, 120.0f);
        float nr = tr - 1.570796f;
        if (showNormal)
        {
            Dashed(dc, cx, cy, cx + Math.Cosf(nr) * rLen, cy + Math.Sinf(nr) * rLen, MutedCol(), 1.3f, 6.0f);
            Txt(dc, "法线", cx + Math.Cosf(nr) * (rLen + 4.0f) - 18.0f, cy + Math.Sinf(nr) * (rLen + 4.0f) - 14.0f, 38.0f, 16.0f, 9.8f, MutedCol(), HorizontalAlignment.Center);
        }
        float incRad = inc * 0.01745329f;
        float ia = nr - incRad;
        float ra = nr + incRad;
        Arrow(dc, cx + Math.Cosf(ia) * rLen, cy + Math.Sinf(ia) * rLen, cx, cy, CyanCol(), 2.1f);
        Arrow(dc, cx, cy, cx + Math.Cosf(ra) * rLen, cy + Math.Sinf(ra) * rLen, AmberCol(), 2.1f);
        Txt(dc, "i=" + Fmt1(inc) + "°", cx - 72.0f, cy - 58.0f, 56.0f, 16.0f, 10.0f, CyanCol(), HorizontalAlignment.Right);
        Txt(dc, "r=" + Fmt1(inc) + "°", cx + 16.0f, cy - 58.0f, 56.0f, 16.0f, 10.0f, AmberCol(), HorizontalAlignment.Left);
        if (Math.Absf(tilt) > 0.1f)
        {
            Txt(dc, "镜面偏转 " + Fmt1(tilt) + "°", 12.0f, 10.0f, 140.0f, 18.0f, 10.2f, RedCol(), HorizontalAlignment.Left);
        }
        Txt(dc, "入射角=反射角 (相对法线)", cx - 90.0f, h - 22.0f, 180.0f, 18.0f, 10.0f, MutedCol(), HorizontalAlignment.Center);
    }

    // 3. plane_mirror
    private void DrawPlaneMirror(DrawingContext dc, float w, float h)
    {
        float u = Math.Clampf(JsonNum(ParamsJson, "uCm", 40.0f), 10.0f, 200.0f);
        float objH = JsonNum(ParamsJson, "objHeightCm", 12.0f);
        float mx = w * 0.50f;
        float topY = 22.0f;
        float botY = h - 28.0f;
        float baseY = botY - 8.0f;
        float dist = Math.Clampf(w * 0.22f, 44.0f, 110.0f);
        float arrowH = Math.Clampf(h * 0.40f, 34.0f, 70.0f);

        dc.DrawLine(mx, topY, mx, botY, CyanCol(), 2.8f);
        float hy = topY + 6.0f;
        while (hy < botY) { dc.DrawLine(mx, hy, mx + 6.0f, hy - 5.0f, MutedCol(), 1.0f); hy = hy + 12.0f; }

        // Real object (left) and symmetric virtual image (right)
        Arrow(dc, mx - dist, baseY, mx - dist, baseY - arrowH, AmberCol(), 2.4f);
        Dashed(dc, mx + dist, baseY, mx + dist, baseY - arrowH, SoftPurple(), 2.0f, 6.0f);
        Dashed(dc, mx - dist, baseY - arrowH, mx + dist, baseY - arrowH, MutedCol(), 1.0f, 5.0f);
        Dashed(dc, mx - dist, baseY, mx + dist, baseY, MutedCol(), 1.0f, 5.0f);
        Txt(dc, "物 A (h=" + Fmt1(objH) + "cm)", mx - dist - 42.0f, baseY + 2.0f, 84.0f, 16.0f, 9.8f, AmberCol(), HorizontalAlignment.Center);
        Txt(dc, "虚像 A' (等大)", mx + dist - 42.0f, baseY + 2.0f, 84.0f, 16.0f, 9.8f, SoftPurple(), HorizontalAlignment.Center);
        Txt(dc, "u=" + Fmt1(u) + "cm", mx - dist * 0.5f - 30.0f, baseY - arrowH - 16.0f, 60.0f, 15.0f, 9.6f, CyanCol(), HorizontalAlignment.Center);
        Txt(dc, "v=" + Fmt1(u) + "cm", mx + dist * 0.5f - 30.0f, baseY - arrowH - 16.0f, 60.0f, 15.0f, 9.6f, SoftPurple(), HorizontalAlignment.Center);
        Txt(dc, "平面镜", mx - 24.0f, 4.0f, 48.0f, 16.0f, 10.0f, CyanCol(), HorizontalAlignment.Center);
    }

    // 4. pinhole_shadow
    private void DrawPinholeShadow(DrawingContext dc, float w, float h)
    {
        float u = JsonNum(ParamsJson, "uCm", 20.0f);
        float v = JsonNum(ParamsJson, "vCm", 30.0f);
        string shape = JsonStr(ParamsJson, "apertureShape", "三角孔");
        float cy = h * 0.50f;
        float ox = w * 0.16f;
        float bx = w * 0.46f;
        float sx = w * 0.82f;
        float oH = Math.Clampf(h * 0.24f, 20.0f, 42.0f);
        float ratio = v > 1.0f && u > 1.0f ? Math.Clampf(v / u, 0.5f, 1.5f) : 1.0f;
        float iH = oH * ratio;

        Arrow(dc, ox, cy + oH * 0.4f, ox, cy - oH, AmberCol(), 2.4f);
        dc.DrawLine(bx, 18.0f, bx, cy - 4.0f, InkCol(), 3.2f);
        dc.DrawLine(bx, cy + 4.0f, bx, h - 20.0f, InkCol(), 3.2f);
        dc.DrawLine(sx, 16.0f, sx, h - 18.0f, CyanCol(), 2.6f);
        dc.DrawLine(ox, cy - oH, sx, cy + iH * 0.7f, RedCol(), 1.3f);
        dc.DrawLine(ox, cy + oH * 0.4f, sx, cy - iH * 0.4f, TealCol(), 1.3f);
        Arrow(dc, sx - 6.0f, cy - iH * 0.4f, sx - 6.0f, cy + iH * 0.7f, RedCol(), 2.4f);
        Txt(dc, "物 u=" + Fmt1(u) + "cm", ox - 30.0f, h - 20.0f, 80.0f, 16.0f, 9.8f, AmberCol(), HorizontalAlignment.Center);
        Txt(dc, "小孔(" + shape + ")", bx - 44.0f, 2.0f, 88.0f, 16.0f, 9.8f, InkCol(), HorizontalAlignment.Center);
        Txt(dc, "倒立实像 v=" + Fmt1(v) + "cm", sx - 68.0f, h - 20.0f, 108.0f, 16.0f, 9.8f, RedCol(), HorizontalAlignment.Center);
    }

    // 5. refraction_ray
    private void DrawRefractionRay(DrawingContext dc, float w, float h)
    {
        float inc = Math.Clampf(JsonNum(ParamsJson, "incidentDeg", 45.0f), 10.0f, 80.0f);
        float refd = Math.Clampf(JsonNum(ParamsJson, "refractDeg", 28.0f), 8.0f, 80.0f);
        string from = JsonStr(ParamsJson, "mediumFrom", "空气");
        string to = JsonStr(ParamsJson, "mediumTo", "水/玻璃");
        float cx = w * 0.50f;
        float cy = h * 0.50f;
        dc.FillRect(10.0f, cy, w - 20.0f, h - cy - 8.0f, WaterFill());
        dc.DrawLine(10.0f, cy, w - 10.0f, cy, CyanCol(), 2.0f);
        Dashed(dc, cx, 14.0f, cx, h - 14.0f, MutedCol(), 1.2f, 6.0f);

        float rLen = Math.Clampf(h * 0.42f, 44.0f, 86.0f);
        float ia = inc * 0.01745329f;
        float ra = refd * 0.01745329f;
        Arrow(dc, cx - Math.Sinf(ia) * rLen, cy - Math.Cosf(ia) * rLen, cx, cy, AmberCol(), 2.2f);
        Arrow(dc, cx, cy, cx + Math.Sinf(ra) * rLen, cy + Math.Cosf(ra) * rLen, CyanCol(), 2.2f);
        Txt(dc, from, 18.0f, 12.0f, 90.0f, 18.0f, 10.5f, InkCol(), HorizontalAlignment.Left);
        Txt(dc, to, 18.0f, cy + 8.0f, 90.0f, 18.0f, 10.5f, CyanCol(), HorizontalAlignment.Left);
        Txt(dc, "i=" + Fmt1(inc) + "°", cx - 56.0f, cy - 30.0f, 52.0f, 16.0f, 10.0f, AmberCol(), HorizontalAlignment.Center);
        Txt(dc, "γ=" + Fmt1(refd) + "°", cx + 6.0f, cy + 14.0f, 52.0f, 16.0f, 10.0f, CyanCol(), HorizontalAlignment.Center);
    }

    // 6. convex_lens
    private void DrawConvexLens(DrawingContext dc, float w, float h)
    {
        float fCm = Math.Clampf(JsonNum(ParamsJson, "fCm", 10.0f), 5.0f, 30.0f);
        float uCm = Math.Clampf(JsonNum(ParamsJson, "uCm", 25.0f), 3.0f, 60.0f);
        bool blocked = JsonBool(ParamsJson, "halfBlocked", false);
        float cx = w * 0.50f;
        float cy = h * 0.52f;
        float pxPerCm = Math.Clampf((w * 0.16f) / fCm, 2.5f, 8.0f);
        float fPx = fCm * pxPerCm;

        // Principal axis + ticks
        dc.DrawLine(14.0f, cy, w - 14.0f, cy, MutedCol(), 1.2f);
        dc.FillEllipse(cx - fPx, cy, 3.0f, 3.0f, CyanCol());
        dc.FillEllipse(cx + fPx, cy, 3.0f, 3.0f, CyanCol());
        dc.FillEllipse(cx - 2.0f * fPx, cy, 3.0f, 3.0f, MutedCol());
        dc.FillEllipse(cx + 2.0f * fPx, cy, 3.0f, 3.0f, MutedCol());
        Txt(dc, "2F", cx - 2.0f * fPx - 12.0f, cy + 4.0f, 24.0f, 14.0f, 9.2f, MutedCol(), HorizontalAlignment.Center);
        Txt(dc, "F", cx - fPx - 10.0f, cy + 4.0f, 20.0f, 14.0f, 9.2f, CyanCol(), HorizontalAlignment.Center);
        Txt(dc, "F", cx + fPx - 10.0f, cy + 4.0f, 20.0f, 14.0f, 9.2f, CyanCol(), HorizontalAlignment.Center);
        Txt(dc, "2F", cx + 2.0f * fPx - 12.0f, cy + 4.0f, 24.0f, 14.0f, 9.2f, MutedCol(), HorizontalAlignment.Center);

        // Lens ellipse
        float lr = Math.Clampf(h * 0.34f, 30.0f, 54.0f);
        dc.FillEllipse(cx, cy, 9.0f, lr, WaterFill());
        dc.StrokeEllipse(cx, cy, 9.0f, lr, CyanCol(), 2.0f);
        if (blocked)
        {
            dc.FillRect(cx - 12.0f, cy - lr - 2.0f, 24.0f, lr, InkCol());
            Txt(dc, "遮上半镜", cx - 34.0f, 4.0f, 68.0f, 15.0f, 9.6f, RedCol(), HorizontalAlignment.Center);
        }

        float objX = Math.Clampf(cx - uCm * pxPerCm, 22.0f, cx - 18.0f);
        float oH = Math.Clampf(h * 0.24f, 18.0f, 32.0f);
        Arrow(dc, objX, cy, objX, cy - oH, AmberCol(), 2.4f);

        float denom = uCm - fCm;
        if (denom > 0.5f)
        {
            float vCm = (uCm * fCm) / denom;
            float imgX = Math.Clampf(cx + vCm * pxPerCm, cx + 18.0f, w - 22.0f);
            float iH = Math.Clampf(oH * (vCm / uCm), 10.0f, h * 0.36f);
            dc.DrawLine(objX, cy - oH, cx, cy - oH, RedCol(), 1.3f);
            Arrow(dc, cx, cy - oH, imgX, cy + iH, RedCol(), 1.3f);
            dc.DrawLine(objX, cy - oH, imgX, cy + iH, TealCol(), 1.3f);
            Arrow(dc, imgX, cy, imgX, cy + iH, RedCol(), 2.4f);
            Txt(dc, "实像(v≈" + Fmt1(vCm) + ")", imgX - 42.0f, cy - 18.0f, 84.0f, 16.0f, 9.5f, RedCol(), HorizontalAlignment.Center);
        }
        else
        {
            // Virtual diverging rays
            Arrow(dc, objX, cy - oH, cx + 52.0f, cy - oH - 22.0f, RedCol(), 1.3f);
            Dashed(dc, objX, cy - oH, cx - 120.0f, cy - oH - 28.0f, SoftPurple(), 1.2f, 5.0f);
            Txt(dc, "u≤f 发散虚像", cx + 18.0f, 14.0f, 110.0f, 16.0f, 10.0f, SoftPurple(), HorizontalAlignment.Left);
        }
        Txt(dc, "f=" + Fmt1(fCm) + " u=" + Fmt1(uCm) + "cm", 12.0f, 4.0f, 150.0f, 16.0f, 9.8f, CyanCol(), HorizontalAlignment.Left);
    }

    // 7. tt_curve (temperature-time phase change curve)
    private void DrawTtCurve(DrawingContext dc, float w, float h)
    {
        string ptype = JsonStr(ParamsJson, "phaseType", "melt");
        float plateau = JsonNum(ParamsJson, "plateauC", ptype == "boil" ? 100.0f : 0.0f);
        float x0 = 42.0f;
        float x1 = w - 22.0f;
        float yTop = 18.0f;
        float yBot = h - 24.0f;
        float pw = x1 - x0;
        float ph = yBot - yTop;

        Arrow(dc, x0, yBot, x1, yBot, InkCol(), 1.5f);
        Arrow(dc, x0, yBot, x0, yTop, InkCol(), 1.5f);
        Txt(dc, "T/°C", 4.0f, yTop - 4.0f, 38.0f, 16.0f, 9.8f, InkCol(), HorizontalAlignment.Right);
        Txt(dc, "t/min", x1 - 42.0f, yBot + 2.0f, 42.0f, 16.0f, 9.8f, InkCol(), HorizontalAlignment.Right);

        float pY = yBot - ph * 0.56f;
        Dashed(dc, x0, pY, x1 - 10.0f, pY, AmberCol(), 1.1f, 5.0f);
        Txt(dc, Fmt1(plateau) + "°C", 4.0f, pY - 8.0f, 36.0f, 16.0f, 9.5f, AmberCol(), HorizontalAlignment.Right);

        if (ptype == "boil")
        {
            dc.DrawLine(x0, yBot - ph * 0.14f, x0 + pw * 0.45f, pY, CyanCol(), 2.4f);
            dc.DrawLine(x0 + pw * 0.45f, pY, x0 + pw * 0.90f, pY, RedCol(), 2.8f);
            Txt(dc, "沸腾恒温吸热段", x0 + pw * 0.46f, pY - 20.0f, 120.0f, 16.0f, 10.0f, RedCol(), HorizontalAlignment.Center);
        }
        else if (ptype == "freeze")
        {
            dc.DrawLine(x0, yTop + ph * 0.12f, x0 + pw * 0.28f, pY, CyanCol(), 2.4f);
            dc.DrawLine(x0 + pw * 0.28f, pY, x0 + pw * 0.66f, pY, AmberCol(), 2.8f);
            dc.DrawLine(x0 + pw * 0.66f, pY, x0 + pw * 0.92f, yBot - ph * 0.10f, CyanCol(), 2.4f);
            Txt(dc, "凝固平台(放热)", x0 + pw * 0.28f, pY - 20.0f, 110.0f, 16.0f, 10.0f, AmberCol(), HorizontalAlignment.Center);
        }
        else
        {
            dc.DrawLine(x0, yBot - ph * 0.10f, x0 + pw * 0.28f, pY, CyanCol(), 2.4f);
            dc.DrawLine(x0 + pw * 0.28f, pY, x0 + pw * 0.66f, pY, RedCol(), 2.8f);
            dc.DrawLine(x0 + pw * 0.66f, pY, x0 + pw * 0.92f, yTop + ph * 0.12f, CyanCol(), 2.4f);
            Txt(dc, "熔化平台(固液共存)", x0 + pw * 0.24f, pY - 20.0f, 130.0f, 16.0f, 10.0f, RedCol(), HorizontalAlignment.Center);
        }
    }

    // 8. st_vt_graph (single or dual s-t / v-t axes)
    private void DrawStVtGraph(DrawingContext dc, float w, float h)
    {
        string mode = JsonStr(ParamsJson, "axes", "dual");
        float tMax = JsonNum(ParamsJson, "tMax", 10.0f);
        if (mode == "dual")
        {
            float halfW = (w - 36.0f) * 0.5f;
            DrawSingleMotionAxis(dc, 30.0f, 18.0f, halfW - 18.0f, h - 42.0f, "s / m", "s-t 静止段", true, tMax);
            DrawSingleMotionAxis(dc, 30.0f + halfW + 16.0f, 18.0f, halfW - 18.0f, h - 42.0f, "v / (m/s)", "v-t 匀速段", false, tMax);
        }
        else
        {
            bool isSt = (mode == "s-t");
            DrawSingleMotionAxis(dc, 42.0f, 18.0f, w - 64.0f, h - 42.0f, isSt ? "s / m" : "v / (m/s)", isSt ? "s-t 图像" : "v-t 图像", isSt, tMax);
        }
    }

    private void DrawSingleMotionAxis(DrawingContext dc, float x0, float y0, float pw, float ph, string yLbl, string tag, bool isSt, float tMax)
    {
        float yBot = y0 + ph;
        Arrow(dc, x0, yBot, x0 + pw, yBot, InkCol(), 1.4f);
        Arrow(dc, x0, yBot, x0, y0, InkCol(), 1.4f);
        Txt(dc, yLbl, x0 + 4.0f, y0 - 2.0f, 70.0f, 15.0f, 9.4f, isSt ? CyanCol() : AmberCol(), HorizontalAlignment.Left);
        Txt(dc, "t/" + Fmt1(tMax) + "s", x0 + pw - 52.0f, yBot + 2.0f, 52.0f, 15.0f, 9.2f, MutedCol(), HorizontalAlignment.Right);

        uint col = isSt ? CyanCol() : AmberCol();
        dc.DrawLine(x0, yBot, x0 + pw * 0.30f, yBot - ph * 0.56f, col, 2.3f);
        dc.DrawLine(x0 + pw * 0.30f, yBot - ph * 0.56f, x0 + pw * 0.65f, yBot - ph * 0.56f, RedCol(), 2.6f);
        dc.DrawLine(x0 + pw * 0.65f, yBot - ph * 0.56f, x0 + pw * 0.94f, isSt ? (yBot - ph * 0.86f) : yBot, col, 2.3f);
        Txt(dc, tag, x0 + pw * 0.25f, yBot - ph * 0.78f, pw * 0.6f, 16.0f, 9.4f, RedCol(), HorizontalAlignment.Center);
    }

    // 9. mv_plot (mass-volume density comparison plot)
    private void DrawMvPlot(DrawingContext dc, float w, float h)
    {
        float x0 = 44.0f;
        float x1 = w - 22.0f;
        float yTop = 18.0f;
        float yBot = h - 24.0f;
        float pw = x1 - x0;
        float ph = yBot - yTop;
        float vMax = JsonNum(ParamsJson, "vMax", 40.0f);
        float mMax = JsonNum(ParamsJson, "mMax", 80.0f);

        Arrow(dc, x0, yBot, x1, yBot, InkCol(), 1.5f);
        Arrow(dc, x0, yBot, x0, yTop, InkCol(), 1.5f);
        Txt(dc, "m / g (最大 " + Fmt1(mMax) + ")", x0 + 6.0f, yTop - 2.0f, 120.0f, 16.0f, 9.8f, InkCol(), HorizontalAlignment.Left);
        Txt(dc, "V / cm³ (" + Fmt1(vMax) + ")", x1 - 108.0f, yBot + 2.0f, 108.0f, 16.0f, 9.6f, MutedCol(), HorizontalAlignment.Right);

        // Two comparison slope lines (甲 steep, 乙 shallow)
        dc.DrawLine(x0, yBot, x0 + pw * 0.48f, yTop + ph * 0.08f, CyanCol(), 2.4f);
        dc.DrawLine(x0, yBot, x0 + pw * 0.88f, yTop + ph * 0.34f, AmberCol(), 2.4f);
        Txt(dc, "甲(斜率ρ大)", x0 + pw * 0.48f + 4.0f, yTop + ph * 0.06f, 88.0f, 16.0f, 10.0f, CyanCol(), HorizontalAlignment.Left);
        Txt(dc, "乙(斜率ρ小)", x0 + pw * 0.72f, yTop + ph * 0.46f, 88.0f, 16.0f, 10.0f, AmberCol(), HorizontalAlignment.Left);
        Dashed(dc, x0 + pw * 0.40f, yBot, x0 + pw * 0.40f, yTop + ph * 0.23f, MutedCol(), 1.0f, 4.0f);
        Dashed(dc, x0, yTop + ph * 0.23f, x0 + pw * 0.40f, yTop + ph * 0.23f, MutedCol(), 1.0f, 4.0f);
        dc.FillEllipse(x0 + pw * 0.40f, yTop + ph * 0.23f, 3.5f, 3.5f, RedCol());
    }

    // 10. force_body (horizontal block free-body diagram)
    private void DrawForceBody(DrawingContext dc, float w, float h)
    {
        float cx = w * 0.50f;
        float baseY = h * 0.68f;
        float bw = 66.0f;
        float bh = 40.0f;
        string surf = JsonStr(ParamsJson, "surface", "水平桌面");
        dc.DrawLine(22.0f, baseY, w - 22.0f, baseY, InkCol(), 2.2f);
        dc.FillRoundedRect(cx - bw * 0.5f, baseY - bh, bw, bh, 5.0f, 5.0f, CardCol());
        dc.StrokeRoundedRect(cx - bw * 0.5f, baseY - bh, bw, bh, 5.0f, 5.0f, CyanCol(), 2.0f);
        Txt(dc, "物块", cx - 28.0f, baseY - bh + 10.0f, 56.0f, 20.0f, 11.0f, InkCol(), HorizontalAlignment.Center);

        float cy = baseY - bh * 0.5f;
        Arrow(dc, cx, cy, cx, cy + 44.0f, RedCol(), 2.2f);
        Arrow(dc, cx, cy, cx, cy - 44.0f, TealCol(), 2.2f);
        Arrow(dc, cx + bw * 0.5f, cy, cx + bw * 0.5f + 56.0f, cy, AmberCol(), 2.2f);
        Arrow(dc, cx - bw * 0.5f, cy, cx - bw * 0.5f - 50.0f, cy, CyanCol(), 2.2f);
        Txt(dc, "G (竖直向下)", cx + 6.0f, cy + 28.0f, 88.0f, 16.0f, 9.8f, RedCol(), HorizontalAlignment.Left);
        Txt(dc, "N (支持力)", cx + 6.0f, cy - 48.0f, 76.0f, 16.0f, 9.8f, TealCol(), HorizontalAlignment.Left);
        Txt(dc, "F (拉/推)", cx + bw * 0.5f + 6.0f, cy - 20.0f, 68.0f, 16.0f, 9.8f, AmberCol(), HorizontalAlignment.Left);
        Txt(dc, "f (摩擦)", cx - bw * 0.5f - 68.0f, cy - 20.0f, 64.0f, 16.0f, 9.8f, CyanCol(), HorizontalAlignment.Right);
        Txt(dc, surf, 22.0f, baseY + 6.0f, 120.0f, 16.0f, 9.6f, MutedCol(), HorizontalAlignment.Left);
    }

    // 11. force_slope (inclined plane with vertical plumb gravity vs normal)
    private void DrawForceSlope(DrawingContext dc, float w, float h)
    {
        float deg = Math.Clampf(JsonNum(ParamsJson, "slopeDeg", 30.0f), 15.0f, 50.0f);
        float x0 = 40.0f;
        float x1 = w - 46.0f;
        float baseY = h - 22.0f;
        float rad = deg * 0.01745329f;
        float span = Math.Clampf(x1 - x0, 120.0f, 260.0f);
        float topH = Math.Clampf(span * Math.Sinf(rad) / Math.Cosf(rad), 45.0f, h - 42.0f);
        dc.DrawLine(x0, baseY, x1, baseY, InkCol(), 2.2f);
        dc.DrawLine(x0, baseY, x1, baseY - topH, CyanCol(), 2.2f);
        dc.DrawLine(x1, baseY, x1, baseY - topH, InkCol(), 1.8f);

        float bx = (x0 + x1) * 0.52f;
        float frac = (bx - x0) / (x1 - x0);
        float by = baseY - topH * frac - 12.0f;
        dc.FillEllipse(bx, by, 14.0f, 11.0f, CardCol());
        dc.StrokeEllipse(bx, by, 14.0f, 11.0f, InkCol(), 1.8f);
        Arrow(dc, bx, by, bx, Math.Clampf(by + 56.0f, by + 25.0f, baseY + 4.0f), RedCol(), 2.3f);
        float nx = -Math.Sinf(rad);
        float ny = -Math.Cosf(rad);
        Arrow(dc, bx, by, bx + nx * 38.0f, by + ny * 38.0f, TealCol(), 2.0f);
        Arrow(dc, bx, by, bx + Math.Cosf(rad) * 34.0f, by - Math.Sinf(rad) * 34.0f, AmberCol(), 1.8f);
        Dashed(dc, bx, by, bx - nx * 38.0f, by - ny * 38.0f, MutedCol(), 1.0f, 4.0f);
        Txt(dc, "G 竖直向下", bx + 6.0f, by + 36.0f, 78.0f, 16.0f, 9.8f, RedCol(), HorizontalAlignment.Left);
        Txt(dc, "N 垂直斜面", bx + nx * 38.0f - 62.0f, by + ny * 38.0f - 10.0f, 66.0f, 16.0f, 9.6f, TealCol(), HorizontalAlignment.Right);
        Txt(dc, "f", bx + Math.Cosf(rad) * 38.0f, by - Math.Sinf(rad) * 38.0f - 10.0f, 20.0f, 16.0f, 9.6f, AmberCol(), HorizontalAlignment.Left);
        Txt(dc, "θ=" + Fmt1(deg) + "°", x0 + 18.0f, baseY - 18.0f, 52.0f, 16.0f, 9.6f, CyanCol(), HorizontalAlignment.Left);
    }

    // 12. liquid_vessel (three vessel shapes with equal depth h)
    private void DrawLiquidVessel(DrawingContext dc, float w, float h)
    {
        float depth = JsonNum(ParamsJson, "depthCm", 20.0f);
        float baseY = h - 22.0f;
        float topY = 26.0f;
        float waterY = baseY - (baseY - topY) * 0.72f;
        float seg = w / 3.0f;
        // Vessel 1: wide top
        float c1 = seg * 0.5f;
        dc.FillRect(c1 - 22.0f, waterY, 44.0f, baseY - waterY, WaterFill());
        dc.DrawLine(c1 - 36.0f, topY, c1 - 22.0f, baseY, InkCol(), 2.0f);
        dc.DrawLine(c1 + 36.0f, topY, c1 + 22.0f, baseY, InkCol(), 2.0f);
        dc.DrawLine(c1 - 22.0f, baseY, c1 + 22.0f, baseY, InkCol(), 2.0f);
        Txt(dc, "上宽下窄", c1 - 36.0f, baseY + 2.0f, 72.0f, 15.0f, 9.5f, MutedCol(), HorizontalAlignment.Center);

        // Vessel 2: cylinder
        float c2 = seg * 1.5f;
        dc.FillRect(c2 - 22.0f, waterY, 44.0f, baseY - waterY, WaterFill());
        dc.DrawLine(c2 - 22.0f, topY, c2 - 22.0f, baseY, InkCol(), 2.0f);
        dc.DrawLine(c2 + 22.0f, topY, c2 + 22.0f, baseY, InkCol(), 2.0f);
        dc.DrawLine(c2 - 22.0f, baseY, c2 + 22.0f, baseY, InkCol(), 2.0f);
        Txt(dc, "柱形", c2 - 28.0f, baseY + 2.0f, 56.0f, 15.0f, 9.5f, MutedCol(), HorizontalAlignment.Center);

        // Vessel 3: narrow top
        float c3 = seg * 2.5f;
        dc.FillRect(c3 - 18.0f, waterY, 36.0f, baseY - waterY, WaterFill());
        dc.DrawLine(c3 - 12.0f, topY, c3 - 22.0f, baseY, InkCol(), 2.0f);
        dc.DrawLine(c3 + 12.0f, topY, c3 + 22.0f, baseY, InkCol(), 2.0f);
        dc.DrawLine(c3 - 22.0f, baseY, c3 + 22.0f, baseY, InkCol(), 2.0f);
        Txt(dc, "上窄下宽", c3 - 36.0f, baseY + 2.0f, 72.0f, 15.0f, 9.5f, MutedCol(), HorizontalAlignment.Center);

        Dashed(dc, 18.0f, waterY, w - 18.0f, waterY, CyanCol(), 1.3f, 6.0f);
        Arrow(dc, w - 28.0f, waterY, w - 28.0f, baseY, AmberCol(), 1.8f);
        Txt(dc, "h=" + Fmt1(depth) + "cm", w - 92.0f, (waterY + baseY) * 0.5f - 8.0f, 62.0f, 16.0f, 9.8f, AmberCol(), HorizontalAlignment.Right);
    }

    // 13. buoyancy_fh (F_buoy - h piecewise curve)
    private void DrawBuoyancyFh(DrawingContext dc, float w, float h)
    {
        float hFull = JsonNum(ParamsJson, "hFullCm", 10.0f);
        float fMax = JsonNum(ParamsJson, "fMaxN", 10.0f);
        float hMax = JsonNum(ParamsJson, "hMaxCm", 20.0f);
        float x0 = 44.0f;
        float x1 = w - 22.0f;
        float yTop = 18.0f;
        float yBot = h - 24.0f;
        float pw = x1 - x0;
        float ph = yBot - yTop;
        float split = hMax > 0.1f ? Math.Clampf(hFull / hMax, 0.25f, 0.72f) : 0.50f;
        float kx = x0 + pw * split;
        float ky = yTop + ph * 0.22f;

        Arrow(dc, x0, yBot, x1, yBot, InkCol(), 1.5f);
        Arrow(dc, x0, yBot, x0, yTop, InkCol(), 1.5f);
        dc.DrawLine(x0, yBot, kx, ky, CyanCol(), 2.5f);
        dc.DrawLine(kx, ky, x1 - 10.0f, ky, TealCol(), 2.8f);
        Dashed(dc, kx, ky, kx, yBot, AmberCol(), 1.1f, 4.0f);
        dc.FillEllipse(kx, ky, 3.8f, 3.8f, RedCol());
        Txt(dc, "F_浮/N", 4.0f, yTop - 2.0f, 38.0f, 15.0f, 9.6f, InkCol(), HorizontalAlignment.Right);
        Txt(dc, Fmt1(fMax) + "N", 4.0f, ky - 8.0f, 36.0f, 15.0f, 9.4f, TealCol(), HorizontalAlignment.Right);
        Txt(dc, "h_浸没=" + Fmt1(hFull) + "cm", kx - 42.0f, yBot + 2.0f, 84.0f, 15.0f, 9.4f, AmberCol(), HorizontalAlignment.Center);
        Txt(dc, "完全浸没后 F_浮 恒定", kx + 8.0f, ky - 18.0f, 128.0f, 16.0f, 9.8f, TealCol(), HorizontalAlignment.Left);
    }

    // 14. boat_stone (before/after displacement comparison)
    private void DrawBoatStone(DrawingContext dc, float w, float h)
    {
        string beforeLbl = JsonStr(ParamsJson, "beforeLabel", "状态① 漂浮");
        string afterLbl = JsonStr(ParamsJson, "afterLabel", "状态② 沉底");
        string dir = JsonStr(ParamsJson, "deltaHDir", "down");
        float seg = w * 0.5f;
        float topY = 26.0f;
        float botY = h - 22.0f;
        float tw = Math.Clampf(seg - 36.0f, 68.0f, 140.0f);
        float w1 = topY + (botY - topY) * 0.28f;
        float w2 = dir == "up" ? (w1 - 12.0f) : (dir == "same" ? w1 : (w1 + 18.0f));

        float xL = (seg - tw) * 0.5f;
        dc.FillRect(xL, w1, tw, botY - w1, WaterFill());
        dc.DrawLine(xL, topY, xL, botY, InkCol(), 1.8f);
        dc.DrawLine(xL + tw, topY, xL + tw, botY, InkCol(), 1.8f);
        dc.DrawLine(xL, botY, xL + tw, botY, InkCol(), 1.8f);
        dc.FillRoundedRect(xL + tw * 0.22f, w1 - 8.0f, tw * 0.56f, 18.0f, 4.0f, 4.0f, CardCol());
        dc.StrokeRoundedRect(xL + tw * 0.22f, w1 - 8.0f, tw * 0.56f, 18.0f, 4.0f, 4.0f, InkCol(), 1.3f);
        dc.FillEllipse(xL + tw * 0.50f, w1 - 14.0f, 10.0f, 7.0f, AmberCol());
        Txt(dc, beforeLbl, xL - 8.0f, 4.0f, tw + 16.0f, 18.0f, 9.8f, CyanCol(), HorizontalAlignment.Center);

        float xR = seg + (seg - tw) * 0.5f;
        dc.FillRect(xR, w2, tw, botY - w2, WaterFill());
        Dashed(dc, xR, w1, xR + tw, w1, AmberCol(), 1.1f, 5.0f);
        dc.DrawLine(xR, topY, xR, botY, InkCol(), 1.8f);
        dc.DrawLine(xR + tw, topY, xR + tw, botY, InkCol(), 1.8f);
        dc.DrawLine(xR, botY, xR + tw, botY, InkCol(), 1.8f);
        dc.FillRoundedRect(xR + tw * 0.22f, w2 - 12.0f, tw * 0.56f, 16.0f, 4.0f, 4.0f, CardCol());
        dc.StrokeRoundedRect(xR + tw * 0.22f, w2 - 12.0f, tw * 0.56f, 16.0f, 4.0f, 4.0f, InkCol(), 1.3f);
        dc.FillEllipse(xR + tw * 0.50f, botY - 10.0f, 10.0f, 7.0f, AmberCol());
        string arrowLbl = dir == "up" ? "Δh↑" : (dir == "same" ? "Δh=0" : "Δh↓");
        Txt(dc, afterLbl + " " + arrowLbl, xR - 12.0f, 4.0f, tw + 24.0f, 18.0f, 9.8f, dir == "down" ? RedCol() : TealCol(), HorizontalAlignment.Center);
    }

    // 15. pulley_system
    private void DrawPulleySystem(DrawingContext dc, float w, float h)
    {
        float n = JsonNum(ParamsJson, "ropesN", 3.0f);
        bool sub = JsonBool(ParamsJson, "submerged", false);
        float gLoad = JsonNum(ParamsJson, "gLoadN", 600.0f);
        float gMove = JsonNum(ParamsJson, "gMoveN", 120.0f);
        float cx = w * 0.36f;
        float topY = 14.0f;
        float fixedY = topY + 24.0f;
        float movY = h - 72.0f;

        dc.DrawLine(cx - 46.0f, topY, cx + 46.0f, topY, InkCol(), 2.4f);
        dc.DrawLine(cx - 12.0f, topY, cx - 12.0f, fixedY, InkCol(), 1.8f);
        dc.StrokeEllipse(cx - 12.0f, fixedY, 12.0f, 12.0f, CyanCol(), 2.0f);
        dc.StrokeEllipse(cx + 12.0f, movY, 12.0f, 12.0f, AmberCol(), 2.0f);
        dc.DrawLine(cx - 24.0f, fixedY, cx - 24.0f, movY + 12.0f, InkCol(), 1.4f);
        dc.DrawLine(cx, fixedY, cx, movY, InkCol(), 1.4f);
        dc.DrawLine(cx + 24.0f, movY, cx + 24.0f, topY + 18.0f, TealCol(), 1.6f);
        Arrow(dc, cx + 24.0f, topY + 34.0f, cx + 24.0f, topY + 8.0f, TealCol(), 2.0f);

        if (sub) { dc.FillRect(cx - 44.0f, movY + 20.0f, 88.0f, h - movY - 28.0f, WaterFill()); }
        dc.FillRoundedRect(cx - 18.0f, movY + 24.0f, 36.0f, 22.0f, 3.0f, 3.0f, CardCol());
        dc.StrokeRoundedRect(cx - 18.0f, movY + 24.0f, 36.0f, 22.0f, 3.0f, 3.0f, InkCol(), 1.5f);
        Txt(dc, Fmt1(gLoad) + "N", cx - 22.0f, movY + 26.0f, 44.0f, 18.0f, 9.2f, InkCol(), HorizontalAlignment.Center);

        float rx = w * 0.56f;
        Txt(dc, "绳段 n = " + Fmt1(n), rx, 24.0f, w - rx - 12.0f, 18.0f, 10.6f, CyanCol(), HorizontalAlignment.Left);
        Txt(dc, "G_物 = " + Fmt1(gLoad) + " N", rx, 48.0f, w - rx - 12.0f, 18.0f, 10.2f, InkCol(), HorizontalAlignment.Left);
        Txt(dc, "G_动 = " + Fmt1(gMove) + " N", rx, 72.0f, w - rx - 12.0f, 18.0f, 10.2f, AmberCol(), HorizontalAlignment.Left);
        Txt(dc, sub ? "工况：水中打捞" : "工况：空气提升", rx, 96.0f, w - rx - 12.0f, 18.0f, 10.0f, sub ? TealCol() : MutedCol(), HorizontalAlignment.Left);
    }

    // 16. circuit_basic (series / parallel / multi_switch)
    private void DrawCircuitBasic(DrawingContext dc, float w, float h)
    {
        string topo = JsonStr(ParamsJson, "topology", "series");
        float uV = JsonNum(ParamsJson, "uVolt", 6.0f);
        float r1 = JsonNum(ParamsJson, "r1", 10.0f);
        float r2 = JsonNum(ParamsJson, "r2", 20.0f);
        float x0 = 36.0f;
        float x1 = w - 36.0f;
        float yTop = 32.0f;
        float yBot = h - 28.0f;
        float pm = (x0 + x1) * 0.5f;

        dc.DrawLine(x0, yTop, x0, yBot, InkCol(), 1.8f);
        dc.DrawLine(x1, yTop, x1, yBot, InkCol(), 1.8f);
        dc.DrawLine(x0, yBot, x1, yBot, InkCol(), 1.8f);
        // Battery symbol
        dc.FillRect(pm - 14.0f, yBot - 10.0f, 28.0f, 20.0f, BgCol());
        dc.DrawLine(pm - 5.0f, yBot - 11.0f, pm - 5.0f, yBot + 11.0f, AmberCol(), 2.2f);
        dc.DrawLine(pm + 5.0f, yBot - 6.0f, pm + 5.0f, yBot + 6.0f, AmberCol(), 3.0f);
        Txt(dc, "U=" + Fmt1(uV) + "V", pm - 32.0f, yBot - 26.0f, 64.0f, 16.0f, 9.8f, AmberCol(), HorizontalAlignment.Center);

        if (topo == "parallel" || topo == "multi_switch")
        {
            float yMid = (yTop + yBot) * 0.44f;
            dc.DrawLine(x0, yTop, x1, yTop, CyanCol(), 1.8f);
            dc.DrawLine(x0, yMid, x1, yMid, TealCol(), 1.8f);
            dc.FillRoundedRect(pm - 30.0f, yTop - 10.0f, 60.0f, 20.0f, 3.0f, 3.0f, CardCol());
            dc.StrokeRoundedRect(pm - 30.0f, yTop - 10.0f, 60.0f, 20.0f, 3.0f, 3.0f, CyanCol(), 1.5f);
            Txt(dc, "R1 " + Fmt1(r1) + "Ω", pm - 30.0f, yTop - 10.0f, 60.0f, 20.0f, 9.4f, InkCol(), HorizontalAlignment.Center);

            dc.FillRoundedRect(pm - 30.0f, yMid - 10.0f, 60.0f, 20.0f, 3.0f, 3.0f, CardCol());
            dc.StrokeRoundedRect(pm - 30.0f, yMid - 10.0f, 60.0f, 20.0f, 3.0f, 3.0f, TealCol(), 1.5f);
            Txt(dc, "R2 " + Fmt1(r2) + "Ω", pm - 30.0f, yMid - 10.0f, 60.0f, 20.0f, 9.4f, InkCol(), HorizontalAlignment.Center);

            if (topo == "multi_switch")
            {
                dc.FillEllipse(x0 + 28.0f, yTop, 3.0f, 3.0f, RedCol());
                dc.DrawLine(x0 + 28.0f, yTop, x0 + 42.0f, yTop - 8.0f, RedCol(), 1.8f);
                Txt(dc, "S1", x0 + 24.0f, yTop - 24.0f, 28.0f, 15.0f, 9.4f, RedCol(), HorizontalAlignment.Center);
                dc.FillEllipse(x0 + 28.0f, yMid, 3.0f, 3.0f, RedCol());
                dc.DrawLine(x0 + 28.0f, yMid, x0 + 42.0f, yMid - 8.0f, RedCol(), 1.8f);
                Txt(dc, "S2", x0 + 24.0f, yMid - 24.0f, 28.0f, 15.0f, 9.4f, RedCol(), HorizontalAlignment.Center);
            }
        }
        else
        {
            dc.DrawLine(x0, yTop, x1, yTop, InkCol(), 1.8f);
            float rw = 58.0f;
            float r1x = x0 + (x1 - x0) * 0.25f - rw * 0.5f;
            float r2x = x0 + (x1 - x0) * 0.72f - rw * 0.5f;
            dc.FillRoundedRect(r1x, yTop - 11.0f, rw, 22.0f, 3.0f, 3.0f, CardCol());
            dc.StrokeRoundedRect(r1x, yTop - 11.0f, rw, 22.0f, 3.0f, 3.0f, CyanCol(), 1.6f);
            Txt(dc, "R1 " + Fmt1(r1) + "Ω", r1x, yTop - 11.0f, rw, 22.0f, 9.4f, InkCol(), HorizontalAlignment.Center);
            dc.FillRoundedRect(r2x, yTop - 11.0f, rw, 22.0f, 3.0f, 3.0f, CardCol());
            dc.StrokeRoundedRect(r2x, yTop - 11.0f, rw, 22.0f, 3.0f, 3.0f, AmberCol(), 1.6f);
            Txt(dc, "R2 " + Fmt1(r2) + "Ω", r2x, yTop - 11.0f, rw, 22.0f, 9.4f, InkCol(), HorizontalAlignment.Center);
            // Ammeter on left wire
            float amY = (yTop + yBot) * 0.5f;
            dc.FillEllipse(x0, amY, 11.0f, 11.0f, CardCol());
            dc.StrokeEllipse(x0, amY, 11.0f, 11.0f, TealCol(), 1.8f);
            Txt(dc, "A", x0 - 8.0f, amY - 8.0f, 16.0f, 16.0f, 10.2f, TealCol(), HorizontalAlignment.Center);
        }
    }

    // 17. sensor_curve (R-F / R-h / I-U)
    private void DrawSensorCurve(DrawingContext dc, float w, float h)
    {
        string xl = JsonStr(ParamsJson, "xLabel", "F / N");
        string yl = JsonStr(ParamsJson, "yLabel", "R / Ω");
        float x0 = 44.0f;
        float x1 = w - 22.0f;
        float yTop = 18.0f;
        float yBot = h - 24.0f;
        float pw = x1 - x0;
        float ph = yBot - yTop;
        Arrow(dc, x0, yBot, x1, yBot, InkCol(), 1.5f);
        Arrow(dc, x0, yBot, x0, yTop, InkCol(), 1.5f);
        dc.DrawLine(x0, yTop + ph * 0.14f, x0 + pw * 0.88f, yBot - ph * 0.14f, CyanCol(), 2.5f);
        float tx = x0 + pw * 0.56f;
        float ty = yTop + ph * 0.46f;
        Dashed(dc, tx, ty, tx, yBot, RedCol(), 1.2f, 4.0f);
        Dashed(dc, x0, ty, tx, ty, RedCol(), 1.2f, 4.0f);
        dc.FillEllipse(tx, ty, 3.8f, 3.8f, RedCol());
        Txt(dc, yl, 4.0f, yTop - 2.0f, 38.0f, 15.0f, 9.5f, InkCol(), HorizontalAlignment.Right);
        Txt(dc, xl, x1 - 56.0f, yBot + 2.0f, 56.0f, 15.0f, 9.5f, MutedCol(), HorizontalAlignment.Right);
        Txt(dc, "报警阈值点", tx + 6.0f, ty - 16.0f, 76.0f, 16.0f, 9.6f, RedCol(), HorizontalAlignment.Left);
    }

    // 18. energy_flow (Sankey-style efficiency bar)
    private void DrawEnergyFlow(DrawingContext dc, float w, float h)
    {
        float eff = Math.Clampf(JsonNum(ParamsJson, "efficiencyPct", 40.0f), 5.0f, 95.0f) / 100.0f;
        string inLbl = JsonStr(ParamsJson, "inputLabel", "总能量");
        string useLbl = JsonStr(ParamsJson, "usefulLabel", "有用能");
        string lossLbl = JsonStr(ParamsJson, "lossLabel", "损耗");
        float bx = 22.0f;
        float bw = w - 44.0f;
        float barY = h * 0.44f - 14.0f;
        float barH = 28.0f;

        Txt(dc, "输入：" + inLbl + " (100%)", bx, barY - 22.0f, bw, 18.0f, 10.6f, InkCol(), HorizontalAlignment.Left);
        dc.FillRoundedRect(bx, barY, bw, barH, 6.0f, 6.0f, CardCol());
        dc.FillRoundedRect(bx, barY, bw * eff, barH, 6.0f, 6.0f, ParseUtil.ParseColor("#66147A5E"));
        dc.FillRoundedRect(bx + bw * eff, barY, bw * (1.0f - eff), barH, 6.0f, 6.0f, ParseUtil.ParseColor("#55B63B32"));
        dc.StrokeRoundedRect(bx, barY, bw, barH, 6.0f, 6.0f, CyanCol(), 1.3f);
        Txt(dc, useLbl + " " + Fmt1(eff * 100.0f) + "%", bx + 6.0f, barY + 4.0f, Math.Clampf(bw * eff - 8.0f, 40.0f, bw), 20.0f, 10.0f, InkCol(), HorizontalAlignment.Left);
        Txt(dc, lossLbl + " " + Fmt1((1.0f - eff) * 100.0f) + "%", bx + bw * eff + 6.0f, barY + 4.0f, Math.Clampf(bw * (1.0f - eff) - 8.0f, 40.0f, bw), 20.0f, 9.8f, RedCol(), HorizontalAlignment.Left);
        Txt(dc, "η = 有用能 / 总输入能量 × 100%", bx, barY + barH + 8.0f, bw, 18.0f, 10.0f, MutedCol(), HorizontalAlignment.Center);
    }
}
