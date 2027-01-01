module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// 暖纸质手绘数学工作室主题与共享 UI 组件（100% 纯中文，仅左上保留 EnjoyClass 品牌名）
public class MathPaperTheme
{
    public static uint BgCream()       { return ParseUtil.ParseColor("#FFF6F2E9"); }
    public static uint HeaderBg()      { return ParseUtil.ParseColor("#FFFCFBF7"); }
    public static uint CardBg()        { return ParseUtil.ParseColor("#FFFEFDFB"); }
    public static uint GraphBg()       { return ParseUtil.ParseColor("#FFFFFFFF"); }
    public static uint CardInsetBg()   { return ParseUtil.ParseColor("#FFF9F6F0"); }
    public static uint CardBorder()    { return ParseUtil.ParseColor("#FFDAD3C6"); }
    public static uint LineDivider()   { return ParseUtil.ParseColor("#FFE5DED1"); }
    public static uint GridLine()      { return ParseUtil.ParseColor("#FFEDE8DF"); }
    public static uint AxisInk()       { return ParseUtil.ParseColor("#FF394048"); }
    public static uint Ink()           { return ParseUtil.ParseColor("#FF1F252B"); }
    public static uint InkSoft()       { return ParseUtil.ParseColor("#FF3D454F"); }
    public static uint Muted()         { return ParseUtil.ParseColor("#FF6A717A"); }
    public static uint MutedLight()    { return ParseUtil.ParseColor("#FF9299A1"); }
    public static uint Teal()          { return ParseUtil.ParseColor("#FF1D9CB5"); }
    public static uint TealDark()      { return ParseUtil.ParseColor("#FF157A8E"); }
    public static uint TealSoft()      { return ParseUtil.ParseColor("#FFE2F4F7"); }
    public static uint Cyan()          { return ParseUtil.ParseColor("#FF24B5D8"); }
    public static uint CyanGlow()      { return ParseUtil.ParseColor("#3624B5D8"); }
    public static uint Violet()        { return ParseUtil.ParseColor("#FF9654E8"); }
    public static uint VioletGlow()    { return ParseUtil.ParseColor("#389654E8"); }
    public static uint Emerald()       { return ParseUtil.ParseColor("#FF2AC784"); }
    public static uint EmeraldGlow()   { return ParseUtil.ParseColor("#382AC784"); }
    public static uint Amber()         { return ParseUtil.ParseColor("#FFF2993A"); }
    public static uint AmberGlow()     { return ParseUtil.ParseColor("#3AF2993A"); }
    public static uint CoralBg()       { return ParseUtil.ParseColor("#FFFBEAE2"); }
    public static uint CoralBorder()   { return ParseUtil.ParseColor("#FFC8745B"); }
    public static uint CoralText()     { return ParseUtil.ParseColor("#FFB54D35"); }
    public static uint CheckBorder()   { return ParseUtil.ParseColor("#FF8D959E"); }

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
        dc.FillRoundedRect(x + 1.0f, y + 3.0f, w, h, r, r, ParseUtil.ParseColor("#162C261F"));
        dc.FillRoundedRect(x, y, w, h, r, r, bg);
        dc.StrokeRoundedRect(x, y, w, h, r, r, border, 1.15f);
    }

    public static void DrawDashedLine(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick, float dashLen)
    {
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 3.0f) { return; }
        float step = dashLen > 3.0f ? dashLen : 9.0f;
        int segs = (int)(len / step);
        if (segs < 2) { segs = 2; }
        if (segs > 90) { segs = 90; }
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

    public static void DrawCheckbox(DrawingContext dc, float x, float y, float size, bool isChecked)
    {
        uint bg = isChecked ? ParseUtil.ParseColor("#FFEEF7F9") : CardBg();
        uint border = isChecked ? ParseUtil.ParseColor("#FF587687") : CheckBorder();
        dc.FillRoundedRect(x, y, size, size, 4.0f, 4.0f, bg);
        dc.StrokeRoundedRect(x, y, size, size, 4.0f, 4.0f, border, isChecked ? 1.45f : 1.2f);
        if (isChecked)
        {
            dc.DrawPath("M 18 52 L 42 76 L 84 24", x + 1.5f, y + 1.5f, size - 3.0f, size - 3.0f,
                0u, ParseUtil.ParseColor("#FF304D5E"), 2.1f);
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
            DrawPlainMid(dc, "关", x + h - 2.0f, y, w - h - 4.0f, h, "Droid Sans Fallback", 9.8f, ParseUtil.ParseColor("#FFFFFFFF"), HorizontalAlignment.Center);
        }
    }

    public static void DrawStar(DrawingContext dc, float cx, float cy, float r, uint col)
    {
        dc.DrawPath("M 50 4 L 63 36 L 97 38 L 71 60 L 79 94 L 50 75 L 21 94 L 29 60 L 3 38 L 37 36 Z",
            cx - r, cy - r, r * 2.0f, r * 2.0f, col, 0u, 0.0f);
    }

    // 珊瑚色胶囊徽章「★ 挑战完成 ★」
    public static void DrawCompletedBadge(DrawingContext dc, float x, float y, float w, float h, bool completed)
    {
        float r = h * 0.5f;
        if (completed)
        {
            dc.FillRoundedRect(x, y, w, h, r, r, CoralBg());
            dc.StrokeRoundedRect(x, y, w, h, r, r, CoralBorder(), 1.5f);
            DrawStar(dc, x + 24.0f, y + h * 0.5f, 5.2f, CoralBorder());
            DrawStar(dc, x + w - 24.0f, y + h * 0.5f, 5.2f, CoralBorder());
            DrawPlainMid(dc, "挑战完成", x + 32.0f, y, w - 64.0f, h, "Droid Sans Fallback", 13.8f, CoralText(), HorizontalAlignment.Center);
        }
        else
        {
            dc.FillRoundedRect(x, y, w, h, r, r, ParseUtil.ParseColor("#FFF3EFE6"));
            dc.StrokeRoundedRect(x, y, w, h, r, r, CardBorder(), 1.25f);
            DrawPlainMid(dc, "完成猜想与探索后解锁", x + 10.0f, y, w - 20.0f, h, "Droid Sans Fallback", 11.2f, Muted(), HorizontalAlignment.Center);
        }
    }

    public static void DrawShiftDiagram(DrawingContext dc, float x, float y, float w, float h, float hVal, float kVal)
    {
        float ox = hVal >= 0.0f ? (x + 18.0f) : (x + w - 28.0f);
        float oy = kVal >= 0.0f ? (y + h - 18.0f) : (y + 18.0f);
        float tx = hVal >= 0.0f ? (x + w - 28.0f) : (x + 18.0f);
        float ty = kVal >= 0.0f ? (y + 18.0f) : (y + h - 18.0f);
        uint soft = ParseUtil.ParseColor("#FF68707A");

        DrawDashedLine(dc, ox, oy, tx, oy, soft, 1.35f, 6.0f);
        DrawDashedLine(dc, tx, oy, tx, ty, soft, 1.35f, 6.0f);
        dc.DrawLine(ox, oy, tx, ty, AxisInk(), 1.65f);
        dc.FillEllipse(ox, oy, 4.0f, 4.0f, CardBg());
        dc.StrokeEllipse(ox, oy, 4.0f, 4.0f, soft, 1.3f);
        dc.FillEllipse(tx, oy, 3.6f, 3.6f, CardBg());
        dc.StrokeEllipse(tx, oy, 3.6f, 3.6f, soft, 1.3f);
        dc.FillEllipse(tx, ty, 4.6f, 4.6f, Violet());
        dc.StrokeEllipse(tx, ty, 4.6f, 4.6f, ParseUtil.ParseColor("#FFFFFFFF"), 1.2f);

        string hLab = (hVal >= 0.0f ? "+" : "") + MathCoreClient.Fmt1(hVal);
        string kLab = (kVal >= 0.0f ? "+" : "") + MathCoreClient.Fmt1(kVal);
        dc.DrawText("右移" + hLab, (ox + tx) * 0.5f - 26.0f, oy + (kVal >= 0.0f ? 4.0f : -18.0f), 54.0f, 16.0f, "Droid Sans Fallback", 9.6f, soft, HorizontalAlignment.Center, VerticalAlignment.Top);
        dc.DrawText(kLab, tx + 6.0f, (oy + ty) * 0.5f - 8.0f, 34.0f, 16.0f, "Consolas", 10.2f, soft, HorizontalAlignment.Left, VerticalAlignment.Top);
    }

    public static void DrawParamSliderCard(DrawingContext dc, float x, float y, float w, float h,
        string label, string valueText, float normT, uint accent, uint glow, bool dragging)
    {
        DrawShadowCard(dc, x, y, w, h, 10.0f, CardBg(), CardBorder());
        DrawPlainMid(dc, label, x + 14.0f, y + 10.0f, w * 0.62f, 22.0f, "Droid Sans Fallback", 13.4f, Ink(), HorizontalAlignment.Left);
        DrawPlainMid(dc, valueText, x + w * 0.56f, y + 10.0f, w * 0.44f - 14.0f, 22.0f, "Consolas", 13.0f, Ink(), HorizontalAlignment.Right);

        float trkX = x + 14.0f;
        float trkW = w - 92.0f;
        float trkY = y + h - 24.0f;
        float t = Math.Clampf(normT, 0.0f, 1.0f);
        float kx = trkX + trkW * t;

        dc.FillRoundedRect(trkX, trkY - 2.5f, trkW, 5.0f, 2.5f, 2.5f, ParseUtil.ParseColor("#FFDCD5C9"));
        if (trkW * t > 3.0f) { dc.FillRoundedRect(trkX, trkY - 2.5f, trkW * t, 5.0f, 2.5f, 2.5f, accent); }
        dc.FillEllipse(kx, trkY, dragging ? 13.5f : 11.0f, dragging ? 13.5f : 11.0f, glow);
        dc.FillEllipse(kx, trkY, 7.6f, 7.6f, ParseUtil.ParseColor("#FFFFFFFF"));
        dc.StrokeEllipse(kx, trkY, 7.6f, 7.6f, accent, 1.8f);
        dc.FillEllipse(kx, trkY, 4.4f, 4.4f, accent);

        float btnS = 24.0f; float bx0 = x + w - 64.0f; float bx1 = x + w - 34.0f; float by = trkY - btnS * 0.5f;
        dc.FillRoundedRect(bx0, by, btnS, btnS, 5.0f, 5.0f, CardInsetBg());
        dc.StrokeRoundedRect(bx0, by, btnS, btnS, 5.0f, 5.0f, CardBorder(), 1.1f);
        dc.DrawLine(bx0 + 7.0f, by + btnS * 0.5f, bx0 + btnS - 7.0f, by + btnS * 0.5f, InkSoft(), 1.5f);

        dc.FillRoundedRect(bx1, by, btnS, btnS, 5.0f, 5.0f, CardInsetBg());
        dc.StrokeRoundedRect(bx1, by, btnS, btnS, 5.0f, 5.0f, CardBorder(), 1.1f);
        dc.DrawLine(bx1 + 7.0f, by + btnS * 0.5f, bx1 + btnS - 7.0f, by + btnS * 0.5f, InkSoft(), 1.5f);
        dc.DrawLine(bx1 + btnS * 0.5f, by + 7.0f, bx1 + btnS * 0.5f, by + btnS - 7.0f, InkSoft(), 1.5f);
    }

    public static void DrawGeomToggleCard(DrawingContext dc, float x, float y, float w, float h,
        string label, bool active, uint accent, uint softBg)
    {
        dc.FillRoundedRect(x, y, w, h, 9.0f, 9.0f, active ? softBg : CardInsetBg());
        dc.StrokeRoundedRect(x, y, w, h, 9.0f, 9.0f, active ? accent : CardBorder(), active ? 1.4f : 1.0f);
        DrawPlainMid(dc, label, x + 14.0f, y, w - 68.0f, h, "Droid Sans Fallback", 12.2f, active ? Ink() : InkSoft(), HorizontalAlignment.Left);
        DrawPillToggle(dc, x + w - 58.0f, y + (h - 22.0f) * 0.5f, 46.0f, 22.0f, active);
    }
}
