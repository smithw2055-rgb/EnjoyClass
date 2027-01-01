module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// 暖纸质手绘实验室主题与共享 UI 组件（100% 纯中文，仅左上保留 EnjoyClass 品牌名）
public class ChemPaperTheme
{
    public static uint BgCream()       { return ParseUtil.ParseColor("#FFF6F2E9"); }
    public static uint BgWall()        { return ParseUtil.ParseColor("#FFF8F4EC"); }
    public static uint BgBenchTop()    { return ParseUtil.ParseColor("#FFF2ECE0"); }
    public static uint BgBenchFront()  { return ParseUtil.ParseColor("#FFE8E0D1"); }
    public static uint HeaderBg()      { return ParseUtil.ParseColor("#FFFCFBF7"); }
    public static uint CardBg()        { return ParseUtil.ParseColor("#FFFEFDFB"); }
    public static uint CardInsetBg()   { return ParseUtil.ParseColor("#FFF9F6F0"); }
    public static uint CardBorder()    { return ParseUtil.ParseColor("#FFD8D1C4"); }
    public static uint LineDivider()   { return ParseUtil.ParseColor("#FFE4DDD0"); }
    public static uint Ink()           { return ParseUtil.ParseColor("#FF1F252B"); }
    public static uint InkSoft()       { return ParseUtil.ParseColor("#FF3C444D"); }
    public static uint Muted()         { return ParseUtil.ParseColor("#FF68707A"); }
    public static uint MutedLight()    { return ParseUtil.ParseColor("#FF90979F"); }
    public static uint BrandDark()     { return ParseUtil.ParseColor("#FF243546"); }
    public static uint NoteCream()     { return ParseUtil.ParseColor("#FFF7F2E3"); }
    public static uint NotePeel()      { return ParseUtil.ParseColor("#FFE6DEC8"); }
    public static uint NoteShadow()    { return ParseUtil.ParseColor("#2635322C"); }
    public static uint Teal()          { return ParseUtil.ParseColor("#FF1D9CB5"); }
    public static uint TealDark()      { return ParseUtil.ParseColor("#FF157A8E"); }
    public static uint TealSoft()      { return ParseUtil.ParseColor("#FFE2F4F7"); }
    public static uint Cyan()          { return ParseUtil.ParseColor("#FF29B1DB"); }
    public static uint CyanGlow()      { return ParseUtil.ParseColor("#4429B1DB"); }
    public static uint Violet()        { return ParseUtil.ParseColor("#FF8C6CE4"); }
    public static uint Copper()        { return ParseUtil.ParseColor("#FFD96F3C"); }
    public static uint CopperDark()    { return ParseUtil.ParseColor("#FFA84B24"); }
    public static uint Amber()         { return ParseUtil.ParseColor("#FFEFA038"); }
    public static uint Gold()          { return ParseUtil.ParseColor("#FFF5BC42"); }
    public static uint Crimson()       { return ParseUtil.ParseColor("#FFB63B32"); }
    public static uint CrimsonSoft()   { return ParseUtil.ParseColor("#FFFBE9E6"); }
    public static uint CheckBorder()   { return ParseUtil.ParseColor("#FF8E969E"); }
    public static uint Emerald()       { return ParseUtil.ParseColor("#FF24AD7A"); }
    public static uint EmeraldSoft()   { return ParseUtil.ParseColor("#FFE6F7EF"); }

    public static void DrawTextMid(DrawingContext dc, string text, float x, float y, float w, float h,
        string font, float size, uint col, HorizontalAlignment hAlign)
    {
        float ty = y + (h - size * 1.24f) * 0.5f;
        FormulaDraw.Text(dc, text, x, ty, w, h, font, size, col, hAlign, VerticalAlignment.Top);
    }

    public static void DrawPlainMid(DrawingContext dc, string text, float x, float y, float w, float h,
        string font, float size, uint col, HorizontalAlignment hAlign)
    {
        float ty = y + (h - size * 1.24f) * 0.5f;
        dc.DrawText(text, x, ty, w, h, font, size, col, hAlign, VerticalAlignment.Top);
    }

    public static void DrawShadowCard(DrawingContext dc, float x, float y, float w, float h, float r, uint bg, uint border)
    {
        dc.FillRoundedRect(x + 2.0f, y + 6.0f, w, h, r, r, ParseUtil.ParseColor("#0E2C261F"));
        dc.FillRoundedRect(x + 1.0f, y + 3.0f, w, h, r, r, ParseUtil.ParseColor("#182C261F"));
        dc.FillRoundedRect(x, y, w, h, r, r, bg);
        dc.StrokeRoundedRect(x, y, w, h, r, r, border, 1.15f);
    }

    public static void DrawDashedLine(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick, float dashLen)
    {
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 3.0f) { return; }
        float step = dashLen > 3.0f ? dashLen : 8.0f;
        int segs = (int)(len / step);
        if (segs < 2) { segs = 2; }
        if (segs > 80) { segs = 80; }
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

    public static void DrawCheckbox(DrawingContext dc, float x, float y, float size, bool isChecked, bool wrongHint)
    {
        uint bg = isChecked ? (wrongHint ? ParseUtil.ParseColor("#FFFFF3DF") : ParseUtil.ParseColor("#FFEEF7F9")) : CardBg();
        uint border = isChecked ? (wrongHint ? Amber() : ParseUtil.ParseColor("#FF587687")) : CheckBorder();
        dc.FillRoundedRect(x, y, size, size, 4.0f, 4.0f, bg);
        dc.StrokeRoundedRect(x, y, size, size, 4.0f, 4.0f, border, isChecked ? 1.5f : 1.25f);
        if (isChecked)
        {
            if (wrongHint)
            {
                dc.DrawLine(x + 4.5f, y + 4.5f, x + size - 4.5f, y + size - 4.5f, Amber(), 1.9f);
                dc.DrawLine(x + size - 4.5f, y + 4.5f, x + 4.5f, y + size - 4.5f, Amber(), 1.9f);
            }
            else
            {
                dc.DrawPath("M 18 52 L 42 76 L 84 24", x + 1.5f, y + 1.5f, size - 3.0f, size - 3.0f,
                    0u, ParseUtil.ParseColor("#FF304D5E"), 2.1f);
            }
        }
    }

    public static void DrawPillToggle(DrawingContext dc, float x, float y, float w, float h, bool isOn)
    {
        float r = h * 0.5f;
        uint trackCol = isOn ? Teal() : ParseUtil.ParseColor("#FFB7B2A8");
        dc.FillRoundedRect(x, y, w, h, r, r, trackCol);
        float knobR = h * 0.36f;
        float knobCx = isOn ? (x + w - r) : (x + r);
        float knobCy = y + r;
        dc.FillEllipse(knobCx, knobCy + 1.0f, knobR + 0.5f, knobR + 0.5f, ParseUtil.ParseColor("#28000000"));
        dc.FillEllipse(knobCx, knobCy, knobR, knobR, ParseUtil.ParseColor("#FFFFFFFF"));
        if (isOn)
        {
            DrawPlainMid(dc, "开", x + 5.0f, y, w - h - 2.0f, h, "Droid Sans Fallback", 10.6f, ParseUtil.ParseColor("#FFFFFFFF"), HorizontalAlignment.Center);
        }
        else
        {
            DrawPlainMid(dc, "关", x + h - 2.0f, y, w - h - 4.0f, h, "Droid Sans Fallback", 10.6f, ParseUtil.ParseColor("#FFFFFFFF"), HorizontalAlignment.Center);
        }
    }

    public static void DrawStar(DrawingContext dc, float cx, float cy, float r, uint col)
    {
        dc.DrawPath("M 50 4 L 63 36 L 97 38 L 71 60 L 79 94 L 50 75 L 21 94 L 29 60 L 3 38 L 37 36 Z",
            cx - r, cy - r, r * 2.0f, r * 2.0f, col, 0u, 0.0f);
    }

    // 复古朱红圆形印章「挑战完成」（带上下三星）
    public static void DrawCompletedStamp(DrawingContext dc, float cx, float cy, float scale, bool completed, string hintText)
    {
        if (!completed)
        {
            dc.StrokeEllipse(cx, cy, 42.0f * scale, 42.0f * scale, ParseUtil.ParseColor("#FFD0C8BA"), 1.5f);
            DrawPlainMid(dc, "待盖章", cx - 36.0f, cy - 18.0f, 72.0f, 18.0f, "Droid Sans Fallback", 11.8f, MutedLight(), HorizontalAlignment.Center);
            DrawPlainMid(dc, hintText, cx - 84.0f, cy + 4.0f, 168.0f, 18.0f, "Droid Sans Fallback", 9.8f, MutedLight(), HorizontalAlignment.Center);
            return;
        }

        uint red = Crimson();
        uint redSoft = ParseUtil.ParseColor("#22B63B32");
        dc.PushTransform(cx, cy, scale, scale, -14.0f);
        dc.FillEllipse(0.0f, 0.0f, 44.0f, 44.0f, redSoft);
        dc.StrokeEllipse(0.0f, 0.0f, 44.0f, 44.0f, red, 2.2f);
        dc.StrokeEllipse(0.0f, 0.0f, 38.5f, 38.5f, red, 1.0f);
        dc.FillRoundedRect(-47.0f, -13.0f, 94.0f, 26.0f, 4.0f, 4.0f, CardBg());
        dc.StrokeRoundedRect(-47.0f, -13.0f, 94.0f, 26.0f, 4.0f, 4.0f, red, 1.8f);
        DrawPlainMid(dc, "挑战完成", -44.0f, -11.0f, 88.0f, 22.0f, "Droid Sans Fallback", 13.0f, red, HorizontalAlignment.Center);
        DrawStar(dc, -14.0f, -24.0f, 4.6f, red);
        DrawStar(dc, 0.0f, -27.5f, 5.6f, red);
        DrawStar(dc, 14.0f, -24.0f, 4.6f, red);
        DrawStar(dc, -14.0f, 24.0f, 4.6f, red);
        DrawStar(dc, 0.0f, 27.5f, 5.6f, red);
        DrawStar(dc, 14.0f, 24.0f, 4.6f, red);
        dc.PopTransform();
    }

    // 真实卷角掀开折页卡片「掀开解析」
    public static void DrawLiftTheFlap(DrawingContext dc, float x, float y, float w, float h,
        float openFrac, string frontLine1, string frontLine2, string revealTitle, string revealBody)
    {
        float f = Math.Clampf(openFrac, 0.0f, 1.0f);
        dc.FillRoundedRect(x + 2.0f, y + 2.0f, w - 4.0f, h - 4.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFEDE7D8"));
        dc.StrokeRoundedRect(x + 2.0f, y + 2.0f, w - 4.0f, h - 4.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFCFC5B0"), 1.0f);

        if (f > 0.05f)
        {
            dc.DrawText(revealTitle, x + 14.0f, y + 12.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 11.8f, TealDark());
            DrawTextMid(dc, revealBody, x + 14.0f, y + 36.0f, w - 28.0f, h - 46.0f, "Droid Sans Fallback", 11.0f, InkSoft(), HorizontalAlignment.Left);
        }

        if (f < 0.96f)
        {
            float visH = h * (1.0f - f * 0.78f);
            float curl = 24.0f + f * 14.0f;
            if (curl > visH * 0.65f) { curl = visH * 0.65f; }

            dc.FillRoundedRect(x + 3.0f, y + 6.0f, w - 3.0f, visH - 2.0f, 7.0f, 7.0f, NoteShadow());
            dc.FillRoundedRect(x, y, w, visH, 7.0f, 7.0f, NoteCream());
            float hdrH = visH > 34.0f ? 28.0f : visH;
            dc.FillRoundedRect(x, y, w, hdrH, 7.0f, 7.0f, ParseUtil.ParseColor("#FFEFEAD9"));
            dc.FillRect(x, y + hdrH - 7.0f, w, 7.0f, ParseUtil.ParseColor("#FFEFEAD9"));
            dc.DrawLine(x, y + hdrH, x + w, y + hdrH, ParseUtil.ParseColor("#FFD9D1C0"), 1.0f);
            dc.StrokeRoundedRect(x, y, w, visH, 7.0f, 7.0f, ParseUtil.ParseColor("#FFD4CBB8"), 1.1f);
            DrawPlainMid(dc, f < 0.2f ? "掀开解析" : "点击收起解析", x + 14.0f, y + 1.0f, w - 28.0f, hdrH, "Droid Sans Fallback", 11.8f, Ink(), HorizontalAlignment.Left);

            if (visH > 62.0f)
            {
                DrawTextMid(dc, frontLine1, x + 14.0f, y + 34.0f, w - 28.0f, 24.0f, "Droid Sans Fallback", 12.6f, Ink(), HorizontalAlignment.Left);
                DrawTextMid(dc, frontLine2, x + 14.0f, y + 58.0f, w - 58.0f, 24.0f, "Droid Sans Fallback", 12.6f, Ink(), HorizontalAlignment.Left);

                float ax0 = x + w - 88.0f;
                float ay0 = y + visH - 38.0f;
                float ax1 = x + w - curl - 8.0f;
                float ay1 = y + visH - 16.0f;
                DrawDashedLine(dc, ax0, ay0, ax1, ay1, Muted(), 1.25f, 6.0f);
                dc.DrawLine(ax1, ay1, ax1 - 7.0f, ay1 - 5.0f, Muted(), 1.25f);
                dc.DrawLine(ax1, ay1, ax1 - 6.0f, ay1 + 4.0f, Muted(), 1.25f);
            }

            float cx0 = x + w - curl;
            float cy1 = y + visH - curl;
            dc.DrawPath("M 0 100 L 100 100 L 100 0 Z", cx0, cy1, curl, curl, ParseUtil.ParseColor("#FFEDE7D8"), 0u, 0.0f);
            dc.DrawPath("M 0 100 L 100 0 L 100 32 L 32 100 Z", cx0 - 3.0f, cy1 - 2.0f, curl + 3.0f, curl + 2.0f, ParseUtil.ParseColor("#22000000"), 0u, 0.0f);
            dc.DrawPath("M 0 100 L 0 28 L 100 0 Z", cx0, cy1, curl, curl, NotePeel(), ParseUtil.ParseColor("#FFC7BCA5"), 1.0f);
            dc.DrawLine(cx0, cy1 + curl * 0.28f, x + w - curl * 0.05f, cy1, ParseUtil.ParseColor("#AAFFFFFF"), 1.2f);
        }
    }
}
