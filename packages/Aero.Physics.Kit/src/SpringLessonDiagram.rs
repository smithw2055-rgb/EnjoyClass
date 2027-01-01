module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Lifelike, physically accurate animated lesson diagrams for all 21 Grade-8 Spring sections (Ch6-Ch10).
// Clean two-zone layout: spacious left blueprint illustration + calm right condition summary.
public class SpringLessonDiagram : CustomDrawElement
{
    private int _section = 0;
    private int _caseIdx = 0;
    public float AnimClock { get; private set; } = 0.0f;

    public override string GetTypeName() { return "SpringLessonDiagram"; }

    public void ShowCase(int section, int caseIdx)
    {
        _section = section;
        _caseIdx = caseIdx;
        InvalidateDraw();
    }

    public void StepAnim(float dt)
    {
        if (this.Visibility != Visibility.Visible) { return; }
        AnimClock = AnimClock + dt;
        if (AnimClock > 628.3185f) { AnimClock = AnimClock - 628.3185f; }
        InvalidateDraw();
    }

    private float Frac01(float v)
    {
        float f = v - (float)((int)v);
        return f < 0.0f ? (f + 1.0f) : f;
    }

    private void Arrow(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick)
    {
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 3.0f) { return; }
        float ux = dx / len;
        float uy = dy / len;
        dc.DrawLine(x0, y0, x1, y1, col, thick);
        dc.DrawLine(x1, y1, x1 - ux * 8.0f + uy * 4.0f, y1 - uy * 8.0f - ux * 4.0f, col, thick);
        dc.DrawLine(x1, y1, x1 - ux * 8.0f - uy * 4.0f, y1 - uy * 8.0f + ux * 4.0f, col, thick);
    }

    private void Dashed(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick)
    {
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 3.0f) { return; }
        int segs = (int)(len / 8.0f);
        if (segs < 2) { segs = 2; }
        if (segs > 28) { segs = 28; }
        int i = 0;
        while (i < segs)
        {
            float t0 = (float)i / (float)segs;
            float t1 = ((float)i + 0.55f) / (float)segs;
            if (t1 > 1.0f) { t1 = 1.0f; }
            dc.DrawLine(x0 + dx * t0, y0 + dy * t0, x0 + dx * t1, y0 + dy * t1, col, thick);
            i = i + 1;
        }
    }

    private void RenderScene(DrawingContext dc, float x, float y, float sw, float sh, uint cyan, uint amber, uint teal, uint ink, uint muted, uint red, uint steel)
    {
        float cx = x + sw * 0.5f;
        float cy = y + sh * 0.54f;
        int k = _caseIdx;

        // 6.1 质量及其测量 (Unified 3D Wireframe Balance shared with Chemistry!)
        if (_section == 0)
        {
            float baseY = y + sh - 18.0f;
            float sway = Math.Sinf(AnimClock * 1.6f) * 0.8f;
            Wireframe3DApparatus.DrawBalance3D(dc, cx, baseY, 0.86f, sway,
                k == 0 ? "橡皮泥" : (k == 1 ? "冰/水" : "月球石块"), "178.0 g", true, 0.36f);
            float rad = sway * 0.01745329252f;
            float lx = cx - Math.Cosf(rad) * 104.0f * 0.86f;
            float lPanY = (baseY - 22.0f * 0.86f - 98.0f * 0.86f - Math.Sinf(rad) * 104.0f * 0.86f) - 22.0f * 0.86f;
            float rx = cx + Math.Cosf(rad) * 104.0f * 0.86f;
            float rPanY = (baseY - 22.0f * 0.86f - 98.0f * 0.86f + Math.Sinf(rad) * 104.0f * 0.86f) - 22.0f * 0.86f;
            if (k == 0)
            {
                Wireframe3DApparatus.DrawWireBox3D(dc, lx - 16.0f, lPanY - 14.0f, 32.0f, 12.0f, 12.0f,
                    ParseUtil.ParseColor("#66D98A2B"), ParseUtil.ParseColor("#44D98A2B"), ParseUtil.ParseColor("#88A9641B"), amber, Wireframe3DApparatus.HiddenInk());
            }
            else if (k == 1)
            {
                Wireframe3DApparatus.DrawBeaker3D(dc, lx - 18.0f, lPanY - 34.0f, 36.0f, 34.0f, 0.58f,
                    ParseUtil.ParseColor("#5538BDF8"), cyan, false);
            }
            else
            {
                Wireframe3DApparatus.DrawWireSphere3D(dc, lx, lPanY - 12.0f, 11.0f,
                    ParseUtil.ParseColor("#66D98A2B"), amber, Wireframe3DApparatus.HiddenInk());
                // Moon crescent badge on warm paper
                dc.FillEllipse(x + sw - 34.0f, y + 32.0f, 13.0f, 13.0f, amber);
                dc.FillEllipse(x + sw - 28.0f, y + 29.0f, 11.0f, 11.0f, ParseUtil.ParseColor("#FFFDFBF6"));
            }
            Wireframe3DApparatus.DrawWeight3D(dc, rx - 8.0f, rPanY - 1.0f, 18.0f, 18.0f, "100g", ink);
            Wireframe3DApparatus.DrawWeight3D(dc, rx + 14.0f, rPanY - 1.0f, 14.0f, 14.0f, "50g", ink);
            dc.DrawText(k == 2 ? "月球 g≈1/6：天平仍平，重力减 5/6" : (k == 0 ? "捏扁改形：天平读数 178.0 g 不变" : "冰化成水：质量 180.0 g 不变，体积变小"),
                x + 12.0f, y + 8.0f, sw - 54.0f, 18.0f, "Droid Sans Fallback", 11.0f, k == 2 ? amber : teal);
            return;
        }

        // 6.2 密度
        if (_section == 1)
        {
            float bw = k == 0 ? 74.0f : (k == 1 ? 52.0f : 36.0f);
            float bh = k == 0 ? 52.0f : (k == 1 ? 38.0f : 28.0f);
            // 3D wireframe copper block
            Wireframe3DApparatus.DrawWireBox3D(dc, x + 26.0f, cy - bh * 0.5f, bw, bh, 18.0f,
                ParseUtil.ParseColor("#99C07A3B"), ParseUtil.ParseColor("#66E8A66A"), ParseUtil.ParseColor("#AA9B5D28"), amber, Wireframe3DApparatus.HiddenInk());
            if (k > 0) { Dashed(dc, x + 26.0f + bw + 8.0f, cy - 36.0f, x + 26.0f + bw + 8.0f, cy + 36.0f, red, 1.6f); }
            dc.DrawText(k == 0 ? "整块 178g" : (k == 1 ? "切半 89g" : "1/4块 44.5g"), x + 20.0f, cy + 36.0f, 96.0f, 16.0f, "Droid Sans Fallback", 10.5f, amber);

            // m-V slope graph on right
            float ox = x + sw * 0.44f;
            float oy = y + sh - 26.0f;
            float gw = sw * 0.48f;
            float gh = sh - 56.0f;
            Arrow(dc, ox, oy, ox + gw, oy, muted, 1.5f);
            Arrow(dc, ox, oy, ox, oy - gh, muted, 1.5f);
            dc.DrawLine(ox, oy, ox + gw * 0.88f, oy - gh * 0.88f, cyan, 2.4f);
            float frac = k == 0 ? 0.88f : (k == 1 ? 0.44f : 0.22f);
            dc.FillEllipse(ox + gw * frac, oy - gh * frac, 6.5f, 6.5f, amber);
            dc.DrawText("m-V 斜率恒为 8.90 g/cm³", ox + 8.0f, y + 10.0f, gw, 18.0f, "Droid Sans Fallback", 11.0f, teal);
            return;
        }

        // 6.3 密度知识的应用
        if (_section == 2)
        {
            float sx = x + sw * 0.30f;
            dc.FillRoundedRect(sx - 44.0f, cy - 32.0f, 88.0f, 64.0f, 18.0f, 18.0f, steel);
            if (k == 1)
            {
                dc.StrokeRoundedRect(sx - 51.0f, cy - 39.0f, 102.0f, 78.0f, 22.0f, 22.0f, cyan, 4.0f);
                dc.DrawText("表面挂水膜 +1.8 g → m偏大 → ρ偏大", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, red);
            }
            else if (k == 2)
            {
                float br = 9.0f + Math.Sinf(AnimClock * 4.0f) * 2.0f;
                dc.StrokeEllipse(sx + 38.0f, cy - 22.0f, br, br, amber, 2.0f);
                dc.StrokeEllipse(sx + 48.0f, cy + 4.0f, br * 0.7f, br * 0.7f, amber, 1.6f);
                dc.DrawText("表面粘气泡 +2.0 cm³ → V偏大 → ρ偏小", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber);
            }
            else
            {
                dc.DrawText("标准顺序：先称干石块，再排水测 V", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, teal);
            }
            // Right 3D graduated cylinder visual
            float gx = x + sw * 0.74f;
            float gy = y + sh - 22.0f;
            Wireframe3DApparatus.DrawGraduatedCylinder3D(dc, gx, y + 40.0f, 40.0f, gy - y - 40.0f,
                k == 2 ? 0.62f : 0.50f, ParseUtil.ParseColor("#6638BDF8"), cyan);
            dc.DrawText(k == 0 ? "ρ = 2.70" : (k == 1 ? "ρ = 2.79 ↑" : "ρ = 2.45 ↓"), gx - 32.0f, gy + 4.0f, 76.0f, 16.0f, "Droid Sans Fallback", 11.0f, k == 0 ? teal : (k == 1 ? red : amber));
            return;
        }

        // 6.4 物质的物理属性 (Dedicated lifelike engineering materials scenes!)
        if (_section == 3)
        {
            if (k == 0)
            {
                // Insulated copper wire (copper core + plastic jacket)
                dc.FillRoundedRect(x + 26.0f, cy - 16.0f, sw * 0.56f, 32.0f, 14.0f, 14.0f, ParseUtil.ParseColor("#FF2563EB"));
                dc.FillRoundedRect(x + 26.0f + sw * 0.54f, cy - 8.0f, sw * 0.24f, 16.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFD9823B"));
                dc.DrawText("塑料绝缘外皮", x + 46.0f, cy - 7.0f, 100.0f, 16.0f, "Droid Sans Fallback", 11.0f, ink);
                dc.DrawText("铜芯导电", x + 26.0f + sw * 0.55f, cy + 16.0f, 80.0f, 16.0f, "Droid Sans Fallback", 10.5f, amber);
                dc.DrawText("导电与导热：铜芯导电导热，塑料绝缘隔热", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, cyan);
            }
            else if (k == 1)
            {
                // Steel spring + diamond cutter scoring glass
                float sx = x + sw * 0.26f;
                int c = 0;
                float py = y + 48.0f;
                while (c < 6)
                {
                    float ny = py + 15.0f + Math.Sinf(AnimClock * 3.5f) * 2.0f;
                    dc.DrawLine(sx - (c % 2 == 0 ? 14.0f : -14.0f), py, sx + (c % 2 == 0 ? 14.0f : -14.0f), ny, cyan, 2.4f);
                    py = ny;
                    c = c + 1;
                }
                dc.DrawText("弹簧钢(弹性)", sx - 36.0f, y + sh - 26.0f, 88.0f, 16.0f, "Droid Sans Fallback", 10.5f, cyan);
                // Diamond tip on glass sheet
                float gx = x + sw * 0.68f;
                dc.FillRoundedRect(gx - 56.0f, cy + 14.0f, 112.0f, 18.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#559BE7FA"));
                dc.DrawPath("M 50 100 L 15 35 L 35 0 L 65 0 L 85 35 Z", gx - 16.0f, cy - 26.0f, 32.0f, 40.0f, ParseUtil.ParseColor("#AAE8FBFF"), cyan, 1.5f);
                dc.DrawText("金刚石(高硬度)", gx - 42.0f, y + sh - 26.0f, 94.0f, 16.0f, "Droid Sans Fallback", 10.5f, amber);
                dc.DrawText("弹性蓄能 vs 硬度刻划", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber);
            }
            else
            {
                // U-magnet attracting iron nails + clear glass pane
                float mx = x + sw * 0.28f;
                dc.StrokeRoundedRect(mx - 24.0f, cy - 30.0f, 48.0f, 54.0f, 20.0f, 20.0f, red, 6.0f);
                dc.FillRect(mx - 28.0f, cy + 10.0f, 56.0f, 24.0f, ParseUtil.ParseColor("#FFFDFBF6"));
                dc.FillRect(mx - 28.0f, cy + 4.0f, 10.0f, 12.0f, cyan);
                dc.FillRect(mx + 18.0f, cy + 4.0f, 10.0f, 12.0f, amber);
                dc.DrawLine(mx - 23.0f, cy + 18.0f, mx - 23.0f, cy + 36.0f, steel, 3.0f);
                dc.DrawLine(mx + 23.0f, cy + 18.0f, mx + 23.0f, cy + 36.0f, steel, 3.0f);
                dc.DrawText("铁钴镍(磁性)", mx - 38.0f, y + sh - 26.0f, 88.0f, 16.0f, "Droid Sans Fallback", 10.5f, red);
                float gx = x + sw * 0.72f;
                dc.FillRoundedRect(gx - 46.0f, cy - 34.0f, 92.0f, 64.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#339BE7FA"));
                dc.StrokeRoundedRect(gx - 46.0f, cy - 34.0f, 92.0f, 64.0f, 6.0f, 6.0f, cyan, 1.6f);
                dc.DrawLine(gx - 30.0f, cy - 22.0f, gx - 10.0f, cy + 16.0f, ParseUtil.ParseColor("#88FFFFFF"), 2.0f);
                dc.DrawText("玻璃(透光性)", gx - 38.0f, y + sh - 26.0f, 88.0f, 16.0f, "Droid Sans Fallback", 10.5f, cyan);
                dc.DrawText("磁性筛选与透光性应用", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, teal);
            }
            return;
        }

        // 7.1 力 弹力
        if (_section == 4)
        {
            float sx = x + sw * 0.34f;
            float ext = k == 0 ? 30.0f : (k == 1 ? 66.0f : 96.0f);
            float bounce = Math.Sinf(AnimClock * 3.0f) * 2.0f;
            dc.FillRoundedRect(sx - 34.0f, y + 22.0f, 68.0f, 8.0f, 3.0f, 3.0f, steel);
            float py = y + 30.0f;
            float step = (ext + bounce) / 8.0f;
            int ci = 0;
            while (ci < 8)
            {
                float ny = py + step;
                dc.DrawLine(sx - (ci % 2 == 0 ? 14.0f : -14.0f), py, sx + (ci % 2 == 0 ? 14.0f : -14.0f), ny, k == 2 ? red : cyan, 2.4f);
                py = ny;
                ci = ci + 1;
            }
            dc.FillRoundedRect(sx - 18.0f, py, 36.0f, 24.0f, 4.0f, 4.0f, amber);
            dc.DrawText(k == 0 ? "F = 2 N\nΔx = 2.0 cm" : (k == 1 ? "F = 6 N\nΔx = 6.0 cm" : "F > 10 N\n超出弹性限度!"),
                x + sw * 0.56f, y + 54.0f, sw * 0.40f, 46.0f, "Droid Sans Fallback", 12.5f, k == 2 ? red : cyan);
            dc.DrawText(k == 1 ? "两端各拉 5 N → 示数仍为 5 N" : "弹性限度内 Δx 与 F 成正比",
                x + sw * 0.56f, y + 114.0f, sw * 0.42f, 24.0f, "Droid Sans Fallback", 10.5f, teal);
            return;
        }

        // 7.2 重力 力的示意图 (FIXED exact angles: 0 deg, 30 deg, 45 deg!)
        if (_section == 5)
        {
            float deg = k == 0 ? 0.0f : (k == 1 ? 30.0f : 45.0f);
            float rad = deg * 0.0174532925f;
            float x0 = x + 36.0f;
            float y0 = y + sh - 24.0f;
            float rLen = sw * 0.62f;
            float x1 = x0 + rLen * Math.Cosf(rad);
            float y1 = y0 - rLen * Math.Sinf(rad);
            dc.DrawLine(x0, y0, x0 + rLen + 20.0f, y0, ParseUtil.ParseColor("#558DA6BC"), 1.6f);
            dc.DrawLine(x0, y0, x1, y1, steel, 5.0f);
            float bx = (x0 + x1) * 0.52f;
            float by = (y0 + y1) * 0.52f - 14.0f;
            dc.FillRoundedRect(bx - 16.0f, by - 11.0f, 32.0f, 22.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFDCEEF3"));
            dc.StrokeRoundedRect(bx - 16.0f, by - 11.0f, 32.0f, 22.0f, 4.0f, 4.0f, ink, 1.4f);
            // Plumb line / Gravity strictly vertical downward!
            Arrow(dc, bx, by, bx, by + 64.0f, amber, 3.2f);
            // Dashed slope normal (rotated by deg from vertical)
            if (deg > 1.0f)
            {
                Dashed(dc, bx, by, bx + 56.0f * Math.Sinf(rad), by + 56.0f * Math.Cosf(rad), cyan, 1.8f);
            }
            dc.DrawText("G 竖直向下", bx + 8.0f, by + 48.0f, 90.0f, 16.0f, "Droid Sans Fallback", 10.5f, amber);
            dc.DrawText("倾角 " + (int)deg + "° · 铅垂线与法向夹角 = " + (int)deg + "°", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, cyan);
            return;
        }

        // 7.3 摩擦力
        if (_section == 6)
        {
            float ty = y + sh - 44.0f;
            dc.DrawLine(x + 18.0f, ty, x + sw - 18.0f, ty, steel, 3.5f);
            if (k < 2)
            {
                float bx = cx - 44.0f;
                dc.FillRoundedRect(bx, ty - 42.0f, 76.0f, 42.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFF5EFE4"));
                dc.StrokeRoundedRect(bx, ty - 42.0f, 76.0f, 42.0f, 5.0f, 5.0f, amber, 1.4f);
                float pullLen = k == 0 ? 44.0f : 96.0f;
                float fricLen = k == 0 ? 44.0f : 64.0f;
                Arrow(dc, bx + 76.0f, ty - 22.0f, bx + 76.0f + pullLen, ty - 22.0f, cyan, 2.8f);
                Arrow(dc, bx + 12.0f, ty - 4.0f, bx + 12.0f - fricLen, ty - 4.0f, amber, 2.8f);
                dc.DrawText(k == 0 ? "拉 3N 静止 → 静摩擦 f = 3N" : "拉 8N 加速 → 滑动摩擦仍锁 5N!", x + 14.0f, y + 12.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, k == 0 ? cyan : amber);
            }
            else
            {
                // Sneaker sole pushing off ground -> forward static friction!
                float sx = cx - 48.0f;
                dc.DrawPath("M 0 60 L 16 15 L 48 15 L 68 48 L 100 58 L 100 92 L 0 92 Z", sx, ty - 52.0f, 94.0f, 52.0f, ParseUtil.ParseColor("#FFDCEEF3"), cyan, 1.5f);
                Arrow(dc, sx + 22.0f, ty - 4.0f, sx + 128.0f, ty - 4.0f, teal, 3.2f);
                dc.DrawText("鞋底向后蹬 → 静摩擦力向前作动力!", x + 14.0f, y + 12.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, teal);
            }
            return;
        }

        // 7.4 力的作用是相互的
        if (_section == 7)
        {
            float lx = x + 28.0f;
            float rx = x + sw - 102.0f;
            float fLen = k == 1 ? 66.0f : 44.0f;
            dc.FillRoundedRect(lx, cy - 22.0f, 74.0f, 44.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFE6F3F8"));
            dc.StrokeRoundedRect(lx, cy - 22.0f, 74.0f, 44.0f, 6.0f, 6.0f, cyan, 1.5f);
            dc.FillRoundedRect(rx, cy - 22.0f, 74.0f, 44.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFFBF1E3"));
            dc.StrokeRoundedRect(rx, cy - 22.0f, 74.0f, 44.0f, 6.0f, 6.0f, amber, 1.5f);
            Arrow(dc, lx + 74.0f, cy, lx + 74.0f + fLen, cy, cyan, 3.0f);
            Arrow(dc, rx, cy, rx - fLen, cy, amber, 3.0f);
            dc.DrawText(k == 1 ? "12.0 N" : "6.0 N", lx + 16.0f, cy - 8.0f, 50.0f, 18.0f, "Consolas", 12.0f, cyan);
            dc.DrawText(k == 1 ? "12.0 N" : "6.0 N", rx + 16.0f, cy - 8.0f, 50.0f, 18.0f, "Consolas", 12.0f, amber);
            dc.DrawText("作用在两个不同物体上：等大、反向、共线、同步增减", x + 14.0f, y + 12.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, teal);
            return;
        }

        // 8.1 二力平衡
        if (_section == 8)
        {
            float by = cy + 6.0f;
            if (k < 2)
            {
                dc.FillRoundedRect(cx - 88.0f, by + 22.0f, 176.0f, 12.0f, 3.0f, 3.0f, steel);
                dc.FillRoundedRect(cx - 38.0f, by - 16.0f, 76.0f, 38.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFE6F3F8"));
                dc.StrokeRoundedRect(cx - 38.0f, by - 16.0f, 76.0f, 38.0f, 5.0f, 5.0f, k == 0 ? cyan : amber, 1.6f);
                dc.DrawText("书本", cx - 16.0f, by - 5.0f, 36.0f, 16.0f, "Droid Sans Fallback", 11.0f, ink);
                Arrow(dc, cx, by - 16.0f, cx, by - 62.0f, cyan, 2.8f);
                if (k == 0) { Arrow(dc, cx, by + 6.0f, cx, by + 56.0f, amber, 2.8f); }
                else { Arrow(dc, cx + 50.0f, by + 22.0f, cx + 50.0f, by + 66.0f, teal, 2.8f); }
                dc.DrawText(k == 0 ? "同体平衡力：支持力与重力都扎在书上" : "异体相互作用：支持力扎书，压力扎桌", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, k == 0 ? cyan : teal);
            }
            else
            {
                float drop = Frac01(AnimClock * 0.45f) * 26.0f;
                dc.FillRoundedRect(cx - 38.0f, by - 16.0f + drop, 76.0f, 38.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFE6F3F8"));
                Arrow(dc, cx, by + 6.0f + drop, cx, by + 54.0f + drop, amber, 3.0f);
                dc.DrawText("撤桌瞬间：支持力消失，重力 G 仍在！", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, red);
            }
            return;
        }

        // 8.2 牛顿第一定律
        if (_section == 9)
        {
            float ty = y + sh - 44.0f;
            uint trackCol = k == 0 ? ParseUtil.ParseColor("#FFB87333") : (k == 1 ? steel : teal);
            dc.DrawLine(x + 22.0f, ty, x + sw - 22.0f, ty, trackCol, 4.5f);
            float glide = k == 0 ? 0.25f : (k == 1 ? 0.56f : Frac01(AnimClock * 0.45f));
            float cartX = x + 36.0f + glide * (sw - 108.0f);
            dc.FillRoundedRect(cartX, ty - 26.0f, 44.0f, 20.0f, 4.0f, 4.0f, cyan);
            dc.FillEllipse(cartX + 10.0f, ty - 4.0f, 5.0f, 5.0f, ink);
            dc.FillEllipse(cartX + 34.0f, ty - 4.0f, 5.0f, 5.0f, ink);
            if (k == 2) { Arrow(dc, cartX + 46.0f, ty - 16.0f, cartX + 86.0f, ty - 16.0f, teal, 2.5f); }
            dc.DrawText(k == 0 ? "毛巾 μ=0.40：阻力大，仅滑 2.0 m 停下" : (k == 1 ? "棉布 μ=0.10：阻力小，滑行 8.0 m" : "理想 μ=0.00：阻力归零，恒速直线无限滑行"), x + 14.0f, y + 12.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, k == 2 ? teal : amber);
            return;
        }

        // 8.3 力与运动的关系 (惯性)
        if (_section == 10)
        {
            float bx = x + 28.0f;
            float maxW = sw - 120.0f;
            if (k < 2)
            {
                float w1 = maxW * 0.85f;
                float w2 = k == 0 ? (maxW * 0.85f) : (maxW * 0.42f);
                dc.FillRoundedRect(bx, y + 60.0f, w1, 24.0f, 5.0f, 5.0f, teal);
                dc.FillRoundedRect(bx, y + 102.0f, w2, 24.0f, 5.0f, 5.0f, amber);
                dc.DrawText(k == 0 ? "1kg(4m/s) |a|=10" : "1kg(4m/s) |a|=10", bx + 8.0f, y + 64.0f, 150.0f, 16.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FFFEFDFB"));
                dc.DrawText(k == 0 ? "1kg(8m/s) |a|=10" : "2kg(4m/s) |a|=5", bx + 8.0f, y + 106.0f, 150.0f, 16.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FFFEFDFB"));
                dc.DrawText(k == 0 ? "同质量改速度：减速度相等 → 惯性与速度无关" : "同速度改质量：质量翻倍减速度减半 → 惯性只看质量", x + 14.0f, y + 14.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, cyan);
            }
            else
            {
                // Car sudden brake silhouette showing seatbelt + headrest
                dc.FillRoundedRect(cx - 72.0f, cy - 20.0f, 144.0f, 44.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FFE6F3F8"));
                dc.StrokeRoundedRect(cx - 72.0f, cy - 20.0f, 144.0f, 44.0f, 10.0f, 10.0f, cyan, 1.5f);
                dc.FillEllipse(cx - 38.0f, cy + 26.0f, 11.0f, 11.0f, steel);
                dc.FillEllipse(cx + 38.0f, cy + 26.0f, 11.0f, 11.0f, steel);
                float lean = Math.Sinf(AnimClock * 2.5f) * 6.0f;
                dc.DrawLine(cx - 10.0f, cy + 12.0f, cx - 2.0f + lean, cy - 10.0f, amber, 4.0f);
                dc.FillEllipse(cx + lean, cy - 18.0f, 7.0f, 7.0f, amber);
                dc.DrawText("找不到施力物体 → 惯性不是力！(急刹靠安全带)", x + 14.0f, y + 12.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber);
            }
            return;
        }

        // 9.1 压强 (Lifelike brick indenting soft sponge!)
        if (_section == 11)
        {
            float spY = y + sh - 52.0f;
            float dent = k == 0 ? 14.0f : (k == 1 ? 10.0f : 20.0f);
            if (k < 2)
            {
                // Soft blue sponge with curved indentation under brick
                dc.FillRoundedRect(x + 34.0f, spY, sw - 68.0f, 28.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#5538BDF8"));
                dc.StrokeRoundedRect(x + 34.0f, spY, sw - 68.0f, 28.0f, 6.0f, 6.0f, cyan, 1.4f);
                dc.FillRoundedRect(cx - 42.0f, spY - 36.0f + dent, 84.0f, 36.0f, 4.0f, 4.0f, amber);
                Arrow(dc, cx, spY - 36.0f + dent, cx, spY + dent + 6.0f, teal, 2.8f);
                dc.DrawText(k == 0 ? "水平自由放置：F压 = G = 20 N" : "斜面 30°：F压 = G cos30° ≈ 17.3 N < G", x + 14.0f, y + 12.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, k == 0 ? cyan : teal);
            }
            else
            {
                // Horizontal thumbtack pressed against vertical wall
                float wx = x + sw - 54.0f;
                dc.FillRect(wx, y + 36.0f, 18.0f, sh - 60.0f, steel);
                dc.FillRoundedRect(wx - 44.0f, cy - 16.0f, 16.0f, 32.0f, 4.0f, 4.0f, amber);
                dc.DrawPath("M 0 38 L 100 50 L 0 62 Z", wx - 28.0f, cy - 8.0f, 28.0f, 16.0f, ink, 0u, 0.0f);
                Arrow(dc, wx - 110.0f, cy, wx - 46.0f, cy, cyan, 3.2f);
                dc.DrawText("水平压墙：F压 = F手 (与竖直重力无关)", x + 14.0f, y + 12.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber);
            }
            return;
        }

        // 9.2 液体的压强 (True trapezoid + cylinder + narrow tube filled to identical h!)
        if (_section == 12)
        {
            float baseY = y + sh - 34.0f;
            float fillH = 68.0f;
            float vx0 = x + sw * 0.20f;
            float vx1 = x + sw * 0.50f;
            float vx2 = x + sw * 0.80f;
            // 1. Wide-top trapezoid
            dc.DrawPath("M 0 0 L 100 0 L 76 100 L 24 100 Z", vx0 - 44.0f, baseY - fillH, 88.0f, fillH, ParseUtil.ParseColor("#6638BDF8"), k == 0 ? amber : cyan, k == 0 ? 2.2f : 1.4f);
            // 2. Straight cylinder
            dc.FillRoundedRect(vx1 - 24.0f, baseY - fillH, 48.0f, fillH, 3.0f, 3.0f, ParseUtil.ParseColor("#6638BDF8"));
            dc.StrokeRoundedRect(vx1 - 24.0f, baseY - fillH - 12.0f, 48.0f, fillH + 12.0f, 3.0f, 3.0f, k == 1 ? amber : cyan, k == 1 ? 2.2f : 1.4f);
            // 3. Narrow tube
            dc.FillRoundedRect(vx2 - 10.0f, baseY - fillH, 20.0f, fillH, 2.0f, 2.0f, ParseUtil.ParseColor("#6638BDF8"));
            dc.StrokeRoundedRect(vx2 - 10.0f, baseY - fillH - 12.0f, 20.0f, fillH + 12.0f, 2.0f, 2.0f, k == 2 ? amber : cyan, k == 2 ? 2.2f : 1.4f);
            Dashed(dc, x + 22.0f, baseY - fillH, x + sw - 22.0f, baseY - fillH, teal, 1.4f);
            dc.DrawText("等深 h=20cm → 三容器底部 p = ρgh = 2000 Pa 完全相等", x + 12.0f, y + 10.0f, sw - 24.0f, 18.0f, "Droid Sans Fallback", 10.8f, cyan);
            return;
        }

        // 9.3 气体的压强 (FIXED k==2: True cambered airplane wing airfoil with Bernoulli lift!)
        if (_section == 13)
        {
            if (k < 2)
            {
                float cupX = cx;
                float cupB = y + sh - 26.0f;
                dc.FillRoundedRect(cupX - 42.0f, cupB - 58.0f, 84.0f, 58.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#5538BDF8"));
                dc.StrokeRoundedRect(cupX - 42.0f, cupB - 86.0f, 84.0f, 86.0f, 5.0f, 5.0f, cyan, 1.6f);
                // Straw inside cup
                dc.StrokeRoundedRect(cupX - 6.0f, y + 34.0f, 12.0f, cupB - y - 46.0f, 2.0f, 2.0f, ink, 1.4f);
                float rise = k == 0 ? 58.0f : 108.0f;
                dc.FillRect(cupX - 4.0f, cupB - rise, 8.0f, rise - 12.0f, cyan);
                if (k == 1)
                {
                    Arrow(dc, cupX - 28.0f, cupB - 96.0f, cupX - 28.0f, cupB - 62.0f, amber, 2.4f);
                    Arrow(dc, cupX + 28.0f, cupB - 96.0f, cupX + 28.0f, cupB - 62.0f, amber, 2.4f);
                }
                dc.DrawText(k == 0 ? "内外等压 Δp=0：液面平齐不动" : "p外 > p内：外部大气压把饮料压入吸管!", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, k == 1 ? amber : cyan);
            }
            else
            {
                // True cambered airplane airfoil + fast upper streamlines / slow lower streamlines + upward lift!
                dc.DrawPath("M 0 62 C 18 8 60 6 100 58 C 72 72 28 74 0 62 Z",
                    cx - 76.0f, cy - 16.0f, 152.0f, 44.0f, ParseUtil.ParseColor("#FFDCEEF3"), cyan, 1.8f);
                float fFast = Frac01(AnimClock * 1.3f);
                float fSlow = Frac01(AnimClock * 0.65f);
                dc.DrawLine(x + 22.0f, cy - 26.0f, x + sw - 22.0f, cy - 26.0f, cyan, 1.5f);
                dc.DrawLine(x + 22.0f, cy + 34.0f, x + sw - 22.0f, cy + 34.0f, amber, 1.5f);
                dc.FillEllipse(x + 26.0f + fFast * (sw - 52.0f), cy - 26.0f, 4.0f, 4.0f, cyan);
                dc.FillEllipse(x + 26.0f + fSlow * (sw - 52.0f), cy + 34.0f, 4.0f, 4.0f, amber);
                Arrow(dc, cx, cy - 14.0f, cx, cy - 56.0f, teal, 3.2f);
                dc.DrawText("上表面流速快压强小 → 向上升力!", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, teal);
            }
            return;
        }

        // 9.4 浮力 (Winch tank + synced F_buoy-h piecewise graph!)
        if (_section == 14)
        {
            float tx = x + 22.0f;
            float tTop = y + 58.0f;
            float tH = sh - 80.0f;
            dc.FillRoundedRect(tx, tTop, 92.0f, tH, 5.0f, 5.0f, ParseUtil.ParseColor("#4438BDF8"));
            dc.StrokeRoundedRect(tx, tTop - 12.0f, 92.0f, tH + 12.0f, 5.0f, 5.0f, cyan, 1.5f);
            float hPx = k == 0 ? 0.0f : (k == 1 ? 18.0f : 62.0f);
            dc.FillRoundedRect(tx + 28.0f, tTop - 30.0f + hPx, 36.0f, 30.0f, 4.0f, 4.0f, amber);
            // Piecewise F_buoy-h plot on right
            float ox = x + sw * 0.44f;
            float oy = y + sh - 26.0f;
            float gw = sw * 0.48f;
            float gh = sh - 60.0f;
            Arrow(dc, ox, oy, ox + gw, oy, muted, 1.4f);
            Arrow(dc, ox, oy, ox, oy - gh, muted, 1.4f);
            float pX = ox + gw * 0.36f;
            float pY = oy - gh * 0.72f;
            dc.DrawLine(ox, oy, pX, pY, cyan, 2.5f);
            dc.DrawLine(pX, pY, ox + gw * 0.90f, pY, teal, 2.8f);
            float dotX = k == 0 ? ox : (k == 1 ? (ox + gw * 0.18f) : (ox + gw * 0.76f));
            float dotY = k == 0 ? oy : (k == 1 ? (oy - gh * 0.36f) : pY);
            dc.FillEllipse(dotX, dotY, 6.0f, 6.0f, amber);
            dc.DrawText(k == 2 ? "浸没后 V排 锁定：F浮 呈水平平台 10 N" : (k == 1 ? "半浸入：F浮 = G排 = 5.0 N" : "未入水：V排 = 0，F浮 = 0 N"), x + 12.0f, y + 10.0f, sw - 24.0f, 18.0f, "Droid Sans Fallback", 11.0f, k == 2 ? teal : cyan);
            return;
        }

        // 9.5 物体的浮与沉 (FIXED: distinct scenes for k=0 iron vs cork, k=1 stone-boat, k=2 ice melt / hydrometer!)
        if (_section == 15)
        {
            float baseY = y + sh - 24.0f;
            float wlY = k == 1 ? (baseY - 62.0f) : (baseY - 70.0f);
            dc.FillRoundedRect(x + 22.0f, wlY, sw - 44.0f, baseY - wlY, 5.0f, 5.0f, ParseUtil.ParseColor("#4438BDF8"));
            dc.StrokeRoundedRect(x + 22.0f, y + 40.0f, sw - 44.0f, baseY - y - 40.0f, 5.0f, 5.0f, cyan, 1.5f);
            if (k == 0)
            {
                // Big sunken iron block vs tiny floating cork
                dc.FillRoundedRect(x + 48.0f, baseY - 38.0f, 58.0f, 36.0f, 4.0f, 4.0f, steel);
                dc.FillRoundedRect(x + sw - 92.0f, wlY - 6.0f, 24.0f, 14.0f, 3.0f, 3.0f, amber);
                dc.DrawText("沉底大铁块 V排=1.2L (12N) > 漂浮木塞 (0.1N)", x + 12.0f, y + 10.0f, sw - 24.0f, 18.0f, "Droid Sans Fallback", 10.8f, cyan);
            }
            else if (k == 1)
            {
                // Boat in pool + stone sunk to bottom -> water level dropped!
                Dashed(dc, x + 22.0f, baseY - 72.0f, x + sw - 22.0f, baseY - 72.0f, amber, 1.3f);
                dc.DrawPath("M 0 0 L 100 0 L 82 100 L 18 100 Z", cx - 44.0f, wlY - 14.0f, 88.0f, 24.0f, ParseUtil.ParseColor("#FF9E6B3A"), amber, 1.4f);
                dc.FillEllipse(cx + 38.0f, baseY - 12.0f, 14.0f, 10.0f, steel);
                dc.DrawText("石块扔入沉底：V排 2.0L → 0.8L，液面下降 6mm", x + 12.0f, y + 10.0f, sw - 24.0f, 18.0f, "Droid Sans Fallback", 10.8f, amber);
            }
            else
            {
                // Floating ice cube melting & hydrometer scale
                dc.FillRoundedRect(cx - 56.0f, wlY - 10.0f, 36.0f, 28.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#AAE8FBFF"));
                // Hydrometer straw with weighted bulb
                dc.FillRoundedRect(cx + 34.0f, wlY - 30.0f, 10.0f, 58.0f, 4.0f, 4.0f, ink);
                dc.FillEllipse(cx + 39.0f, wlY + 32.0f, 9.0f, 9.0f, amber);
                dc.DrawText("纯水化冰 Δh=0 · 盐水化冰上升 · 密度计上疏下密", x + 12.0f, y + 10.0f, sw - 24.0f, 18.0f, "Droid Sans Fallback", 10.5f, teal);
            }
            return;
        }

        // 10.1 走进分子世界 (Dedicated: dust settling / hot-cold diffusion / water molecules!)
        if (_section == 16)
        {
            if (k == 0)
            {
                int i = 0;
                while (i < 9)
                {
                    float px = x + 36.0f + (float)i * ((sw - 72.0f) / 8.0f);
                    float py = y + 48.0f + Frac01(AnimClock * 0.25f + (float)i * 0.17f) * (sh - 78.0f);
                    dc.FillEllipse(px, py, 4.5f, 4.5f, amber);
                    i = i + 1;
                }
                dc.DrawText("宏观灰尘 (~10⁻⁵ m)：关气流即沉降，非分子运动", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber);
            }
            else if (k == 1)
            {
                // Twin 3D wireframe beakers: 20 C slow diffusion vs 80 C rapid diffusion
                float b1 = x + sw * 0.28f;
                float b2 = x + sw * 0.72f;
                float bB = y + sh - 24.0f;
                Wireframe3DApparatus.DrawBeaker3D(dc, b1 - 40.0f, y + 40.0f, 80.0f, bB - y - 40.0f, 0.72f, ParseUtil.ParseColor("#3338BDF8"), cyan, false);
                Wireframe3DApparatus.DrawBeaker3D(dc, b2 - 40.0f, y + 40.0f, 80.0f, bB - y - 40.0f, 0.72f, ParseUtil.ParseColor("#33D98A2B"), amber, false);
                dc.FillEllipse(b1, cy + 8.0f, 16.0f, 14.0f, ParseUtil.ParseColor("#66FF5E5E"));
                dc.FillEllipse(b2, cy + 4.0f, 32.0f, 34.0f, ParseUtil.ParseColor("#88FF5E5E"));
                dc.DrawText("20°C 慢扩散", b1 - 34.0f, bB + 3.0f, 74.0f, 15.0f, "Droid Sans Fallback", 10.0f, cyan);
                dc.DrawText("80°C 快扩散", b2 - 34.0f, bB + 3.0f, 74.0f, 15.0f, "Droid Sans Fallback", 10.0f, amber);
                dc.DrawText("扩散现象证明分子热运动，温度越高越剧烈", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, teal);
            }
            else
            {
                // Jittering water molecules (~10^-10 m)
                int mi = 0;
                while (mi < 12)
                {
                    float ang = (float)mi * 0.52f;
                    float mx = cx + Math.Cosf(ang) * 58.0f + Math.Sinf(AnimClock * 6.0f + (float)mi) * 7.0f;
                    float my = cy + Math.Sinf(ang) * 34.0f + Math.Cosf(AnimClock * 5.0f + (float)mi) * 6.0f;
                    dc.FillEllipse(mx, my, 4.5f, 4.5f, cyan);
                    mi = mi + 1;
                }
                dc.DrawText("水分子 (~10⁻¹⁰ m)：比灰尘小 10⁵ 倍，引力斥力共存", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 10.8f, cyan);
            }
            return;
        }

        // 10.2 静电现象
        if (_section == 17)
        {
            if (k < 2)
            {
                dc.FillRoundedRect(x + 28.0f, cy - 12.0f, 96.0f, 24.0f, 10.0f, 10.0f, amber);
                dc.DrawText("玻璃棒 +500e", x + 36.0f, cy - 7.0f, 82.0f, 16.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FFFEFDFB"));
                dc.FillRoundedRect(x + sw - 124.0f, cy - 12.0f, 96.0f, 24.0f, 10.0f, 10.0f, cyan);
                dc.DrawText("丝绸 -500e", x + sw - 114.0f, cy - 7.0f, 82.0f, 16.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FFFEFDFB"));
                float ep = Frac01(AnimClock * 0.8f);
                dc.FillEllipse(x + 128.0f + ep * (sw - 256.0f), cy, 4.5f, 4.5f, teal);
                dc.DrawText(k == 0 ? "摩擦转移电子：总质子 = 总电子 = 10000 守恒" : "同种电荷相斥 · 异种电荷相吸", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, teal);
            }
            else
            {
                // Positive rod inducing negative near-end on neutral paper scrap
                dc.FillRoundedRect(x + 28.0f, cy - 12.0f, 108.0f, 24.0f, 10.0f, 10.0f, amber);
                dc.DrawText("+ + + 玻璃棒", x + 40.0f, cy - 7.0f, 88.0f, 16.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FFFEFDFB"));
                float px = x + sw * 0.62f;
                dc.FillRoundedRect(px, cy - 18.0f, 68.0f, 36.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFF2ECE0"));
                dc.StrokeRoundedRect(px, cy - 18.0f, 68.0f, 36.0f, 6.0f, 6.0f, ink, 1.3f);
                dc.DrawText("- -", px + 8.0f, cy - 8.0f, 26.0f, 16.0f, "Consolas", 13.0f, cyan);
                dc.DrawText("+ +", px + 38.0f, cy - 8.0f, 26.0f, 16.0f, "Consolas", 13.0f, red);
                Arrow(dc, px - 4.0f, cy, px - 36.0f, cy, teal, 2.6f);
                dc.DrawText("静电感应：中性纸屑近端聚负电而被吸引", x + 14.0f, y + 10.0f, sw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, cyan);
            }
            return;
        }

        // 10.3 探索更小的微粒 (Dedicated Rutherford planetary atom model!)
        if (_section == 18)
        {
            dc.StrokeEllipse(cx, cy, 86.0f, 28.0f, ParseUtil.ParseColor("#7738D9F5"), 1.5f);
            dc.StrokeEllipse(cx, cy, 28.0f, 54.0f, ParseUtil.ParseColor("#774CDCC9"), 1.5f);
            // Central nucleus (protons + neutrons)
            dc.FillEllipse(cx - 4.0f, cy - 3.0f, 7.0f, 7.0f, red);
            dc.FillEllipse(cx + 5.0f, cy + 2.0f, 7.0f, 7.0f, steel);
            dc.FillEllipse(cx + 3.0f, cy - 5.0f, 6.5f, 6.5f, amber);
            // Orbiting animated electrons
            float e1x = cx + Math.Cosf(AnimClock * 2.2f) * 86.0f;
            float e1y = cy + Math.Sinf(AnimClock * 2.2f) * 28.0f;
            float e2x = cx + Math.Cosf(AnimClock * 1.8f + 1.5f) * 28.0f;
            float e2y = cy + Math.Sinf(AnimClock * 1.8f + 1.5f) * 54.0f;
            dc.FillEllipse(e1x, e1y, 5.0f, 5.0f, cyan);
            dc.FillEllipse(e2x, e2y, 5.0f, 5.0f, teal);
            dc.DrawText(k == 0 ? "原子 ~10⁻¹⁰ m：中心极小空间集中几乎全部质量" : (k == 1 ? "原子核 ~10⁻¹⁵ m：质子(+) + 中子(中性)" : "质子/中子由更小的夸克构成，核外电子(-)绕转"), x + 12.0f, y + 10.0f, sw - 24.0f, 18.0f, "Droid Sans Fallback", 10.8f, cyan);
            return;
        }

        // 10.4 日心说与太阳系 (Dedicated animated solar system!)
        if (_section == 19)
        {
            // Glowing Sun at center + 3 planetary orbits
            dc.FillEllipse(cx, cy, 18.0f, 18.0f, ParseUtil.ParseColor("#44FFB65E"));
            dc.FillEllipse(cx, cy, 12.0f, 12.0f, amber);
            dc.StrokeEllipse(cx, cy, 42.0f, 20.0f, ParseUtil.ParseColor("#558DA6BC"), 1.2f);
            dc.StrokeEllipse(cx, cy, 74.0f, 34.0f, ParseUtil.ParseColor("#7738D9F5"), 1.3f);
            dc.StrokeEllipse(cx, cy, 108.0f, 48.0f, ParseUtil.ParseColor("#554CDCC9"), 1.2f);
            dc.FillEllipse(cx + Math.Cosf(AnimClock * 2.0f) * 42.0f, cy + Math.Sinf(AnimClock * 2.0f) * 20.0f, 4.0f, 4.0f, steel);
            dc.FillEllipse(cx + Math.Cosf(AnimClock * 1.2f) * 74.0f, cy + Math.Sinf(AnimClock * 1.2f) * 34.0f, 6.0f, 6.0f, cyan);
            dc.FillEllipse(cx + Math.Cosf(AnimClock * 0.7f + 1.0f) * 108.0f, cy + Math.Sinf(AnimClock * 0.7f + 1.0f) * 48.0f, 8.0f, 8.0f, amber);
            dc.DrawText(k == 0 ? "地心说无法简洁解释行星逆行" : (k == 1 ? "哥白尼日心说：行星绕太阳公转" : "八大行星：水金地火木土天海 · 日地 1.5×10¹¹ m"), x + 12.0f, y + 10.0f, sw - 24.0f, 18.0f, "Droid Sans Fallback", 10.8f, amber);
            return;
        }

        // 10.5 宇宙探秘 (Dedicated light-year / Milky Way / redshift expansion!)
        dc.StrokeEllipse(cx, cy, 88.0f, 36.0f, ParseUtil.ParseColor("#6638D9F5"), 1.6f);
        dc.StrokeEllipse(cx, cy, 56.0f, 22.0f, ParseUtil.ParseColor("#884CDCC9"), 1.5f);
        dc.FillEllipse(cx, cy, 10.0f, 7.0f, ink);
        int st = 0;
        while (st < 8)
        {
            float a = (float)st * 0.785f + AnimClock * 0.35f;
            float dist = 34.0f + (k == 2 ? (Frac01(AnimClock * 0.3f) * 46.0f) : 26.0f);
            dc.FillEllipse(cx + Math.Cosf(a) * dist * 1.4f, cy + Math.Sinf(a) * dist * 0.55f, 3.0f, 3.0f, k == 2 ? red : cyan);
            st = st + 1;
        }
        dc.DrawText(k == 0 ? "1 光年 ≈ 9.46×10¹⁵ m（长度单位，非时间）" : (k == 1 ? "银河系直径约 10 万光年，含千亿恒星" : "星系谱线红移 → 支持宇宙正在膨胀"), x + 12.0f, y + 10.0f, sw - 24.0f, 18.0f, "Droid Sans Fallback", 10.8f, k == 2 ? red : cyan);
    }

    public override void OnRender(DrawingContext dc)
    {
        float aw = this.ActualWidth > 160.0f ? this.ActualWidth : 640.0f;
        float ah = this.ActualHeight > 120.0f ? this.ActualHeight : 210.0f;

        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FF9A5A12");
        uint teal = ParseUtil.ParseColor("#FF1A845C");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF5C6670");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint steel = ParseUtil.ParseColor("#FF6B7C8C");

        // Warm-paper drafting background + subtle 36 px grid
        dc.FillRoundedRect(0.0f, 0.0f, aw, ah, 10.0f, 10.0f, ParseUtil.ParseColor("#FFFDFBF6"));
        uint g = ParseUtil.ParseColor("#FFECE5D7");
        float gx = 36.0f;
        while (gx < aw - 8.0f) { dc.DrawLine(gx, 6.0f, gx, ah - 6.0f, g, 0.8f); gx = gx + 36.0f; }
        float gy = 36.0f;
        while (gy < ah - 8.0f) { dc.DrawLine(6.0f, gy, aw - 6.0f, gy, g, 0.8f); gy = gy + 36.0f; }
        dc.StrokeRoundedRect(0.5f, 0.5f, aw - 1.0f, ah - 1.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.2f);

        SpringLesson lesson = SpringLesson.At(_section);
        if (lesson == null) { return; }

        float refW = 680.0f;
        float refH = 215.0f;
        float sx = (aw - 24.0f) / refW;
        float sy = (ah - 18.0f) / refH;
        float s = sx < sy ? sx : sy;
        if (s < 0.5f) { s = 0.5f; }
        float tx = (aw - refW * s) * 0.5f;
        float ty = (ah - refH * s) * 0.5f;
        dc.PushTransform(tx, ty, s, s, 0.0f);
        RenderSpringBody(dc, refW, refH, lesson, cyan, amber, teal, ink, muted, red, steel);
        dc.PopTransform();
    }

    private void RenderSpringBody(DrawingContext dc, float w, float h, SpringLesson lesson, uint cyan, uint amber, uint teal, uint ink, uint muted, uint red, uint steel)
    {
        // Left 66%: Spacious animated physics illustration
        float sceneW = w * 0.65f;
        RenderScene(dc, 10.0f, 8.0f, sceneW - 14.0f, h - 16.0f, cyan, amber, teal, ink, muted, red, steel);

        // Right 32%: Clean, calm active-condition summary card (zero redundant 3-card clutter)
        float rx = sceneW + 6.0f;
        float rw = w - rx - 12.0f;
        dc.FillRoundedRect(rx, 12.0f, rw, h - 24.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFF9F6F0"));
        dc.StrokeRoundedRect(rx, 12.0f, rw, h - 24.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.1f);

        string condTitle = "条件 " + (_caseIdx + 1) + " · " + lesson.Cases[_caseIdx * 2];
        dc.FillRoundedRect(rx + 10.0f, 22.0f, rw - 20.0f, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFFBF1E3"));
        dc.DrawText(condTitle, rx + 16.0f, 26.0f, rw - 32.0f, 17.0f, "Droid Sans Fallback", 11.5f, amber);

        string ev = lesson.Cases[_caseIdx * 2 + 1];
        // Wrap the complete observation, including text after the fourth comma.
        int pos = 0;
        int row = 0;
        while (pos < ev.Length)
        {
            int count = ev.Length - pos;
            if (count > 17) { count = 17; }
            dc.DrawText(ev.Substring(pos, count), rx + 12.0f, 54.0f + (float)row * 18.0f, rw - 24.0f, 18.0f, "Droid Sans Fallback", 11.0f, ink);
            pos = pos + count;
            row = row + 1;
        }

        // Subtle 3-dot condition progress indicator at bottom of card
        int di = 0;
        while (di < 3)
        {
            float dx = rx + rw * 0.5f + ((float)di - 1.0f) * 18.0f;
            dc.FillEllipse(dx, h - 24.0f, di == _caseIdx ? 4.5f : 3.0f, di == _caseIdx ? 4.5f : 3.0f, di == _caseIdx ? cyan : ParseUtil.ParseColor("#FFD8D1C4"));
            di = di + 1;
        }
    }
}
