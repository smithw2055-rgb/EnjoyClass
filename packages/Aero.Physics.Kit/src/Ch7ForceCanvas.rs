module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 7 (Force: Elasticity, Gravity Slope, Friction, Interaction Pair) lifelike animated vector renderer.
public class Ch7ForceRenderer
{
    private static void DrawDashed(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick)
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

    public static void Render(DrawingContext dc, SpringLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFD97706");
        uint teal = ParseUtil.ParseColor("#FF0F8B6C");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF5C6670");
        uint red = ParseUtil.ParseColor("#FFC84632");
        uint steel = ParseUtil.ParseColor("#FF6B7B8C");
        uint panel = ParseUtil.ParseColor("#FFF9F6F0");

        if (c.SubMode == 0)
        {
            // 7.1 Hooke's law spring: Vertical calibrated dynamometer vs Horizontal dual-end equal pull (ToggleA)
            float pull = Math.Clampf(c.ParamA, 0.0f, 15.0f);
            bool over = pull > 10.0f;
            float readN = Math.Clampf(pull, 0.0f, 10.0f);
            float micro = Math.Sinf(c.AnimClock * 3.0f) * 1.8f;

            if (c.ToggleA)
            {
                c.DrawBackdrop(dc, w, h, "7.1 弹簧测力计 · 双向等力拉等效张力 (示数仍为 F 而非 2F)");
                float cy = h * 0.48f;
                float cx = w * 0.50f;
                float stretchPx = readN * 8.0f + micro;
                // Horizontal dynamometer casing
                dc.FillRoundedRect(cx - 88.0f, cy - 26.0f, 176.0f, 52.0f, 10.0f, 10.0f, panel);
                dc.StrokeRoundedRect(cx - 88.0f, cy - 26.0f, 176.0f, 52.0f, 10.0f, 10.0f, over ? red : cyan, 1.8f);
                // Internal horizontal spring coils
                float spLeft = cx - 72.0f;
                float spRight = cx - 42.0f + stretchPx;
                int coils = 7;
                float px = spLeft;
                float step = (spRight - spLeft) / (float)coils;
                int ci = 0;
                while (ci < coils)
                {
                    float nx = px + step;
                    dc.DrawLine(px, cy - (ci % 2 == 0 ? 11.0f : -11.0f), nx, cy + (ci % 2 == 0 ? 11.0f : -11.0f), over ? red : cyan, 2.4f);
                    px = nx;
                    ci = ci + 1;
                }
                // Red pointer indicator inside scale window
                dc.DrawLine(spRight, cy - 20.0f, spRight, cy + 20.0f, amber, 3.0f);
                // Left hook & leftward pull arrow + Right hook & rightward pull arrow
                float arrLen = 36.0f + readN * 6.5f;
                c.DrawArrow(dc, cx - 88.0f, cy, cx - 88.0f - arrLen, cy, cyan, 3.6f);
                c.DrawArrow(dc, cx + 88.0f, cy, cx + 88.0f + arrLen, cy, amber, 3.6f);
                dc.DrawText("← 左端拉力 " + LabPresetsCatalog.Fmt1(pull) + " N", cx - 196.0f, cy - 48.0f, 130.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
                dc.DrawText("右端拉力 " + LabPresetsCatalog.Fmt1(pull) + " N →", cx + 76.0f, cy - 48.0f, 130.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);

                dc.FillRoundedRect(w * 0.16f, h * 0.68f, w * 0.68f, 64.0f, 8.0f, 8.0f, panel);
                dc.StrokeRoundedRect(w * 0.16f, h * 0.68f, w * 0.68f, 64.0f, 8.0f, 8.0f, over ? red : teal, 1.2f);
                dc.DrawText("弹簧内部张力 / 示数 = " + LabPresetsCatalog.Fmt1(readN) + " N" + (over ? "  (注意 超出 10 N 量程!)" : "  (不是 " + LabPresetsCatalog.Fmt1(pull * 2.0f) + " N)"),
                    w * 0.18f, h * 0.70f, w * 0.64f, 22.0f, "Droid Sans Fallback", 14.5f, over ? red : teal);
                dc.DrawText("解释：左端拉 " + LabPresetsCatalog.Fmt1(pull) + " N 等效于墙面拉住拉环保持平衡，挂钩受力仍为 " + LabPresetsCatalog.Fmt1(pull) + " N。",
                    w * 0.18f, h * 0.78f, w * 0.64f, 22.0f, "Droid Sans Fallback", 12.2f, muted);
                return;
            }

            c.DrawBackdrop(dc, w, h, "7.1 弹簧测力计 · 胡克定律线性区间 (k = 100 N/m)");
            float sx = w * 0.30f;
            dc.FillRoundedRect(sx - 44.0f, 60.0f, 88.0f, 12.0f, 3.0f, 3.0f, steel);
            // Scale housing alongside spring (0..10 N ticks)
            dc.FillRoundedRect(sx + 28.0f, 82.0f, 54.0f, 198.0f, 6.0f, 6.0f, panel);
            dc.StrokeRoundedRect(sx + 28.0f, 82.0f, 54.0f, 198.0f, 6.0f, 6.0f, over ? red : steel, 1.4f);
            int tk = 0;
            while (tk <= 10)
            {
                float ty = 94.0f + (float)tk * 17.0f;
                dc.DrawLine(sx + 30.0f, ty, sx + (tk % 2 == 0 ? 44.0f : 38.0f), ty, tk == 10 ? red : ink, tk % 2 == 0 ? 1.5f : 1.0f);
                if (tk % 2 == 0)
                {
                    dc.DrawText("" + tk, sx + 48.0f, ty - 7.0f, 26.0f, 15.0f, "Consolas", 10.5f, tk == 10 ? red : muted);
                }
                tk = tk + 1;
            }
            float endY = 94.0f + readN * 17.0f + micro;
            int coilsV = 8;
            float py = 72.0f;
            float stepV = (endY - 72.0f) / (float)coilsV;
            int vi = 0;
            while (vi < coilsV)
            {
                float ny = py + stepV;
                dc.DrawLine(sx - (vi % 2 == 0 ? 16.0f : -16.0f), py, sx + (vi % 2 == 0 ? 16.0f : -16.0f), ny, over ? red : cyan, 2.8f);
                py = ny;
                vi = vi + 1;
            }
            // Pointer arm crossing onto scale + hanging weight
            dc.DrawLine(sx, endY, sx + 40.0f, endY, over ? red : amber, 2.6f);
            dc.FillRoundedRect(sx - 22.0f, endY + 4.0f, 44.0f, 34.0f, 5.0f, 5.0f, amber);
            dc.DrawText(LabPresetsCatalog.Fmt1(pull) + "N", sx - 18.0f, endY + 13.0f, 36.0f, 16.0f, "Consolas", 11.5f, ParseUtil.ParseColor("#FFFFFFFF"), HorizontalAlignment.Center, VerticalAlignment.Top);

            float rx = w * 0.54f;
            float rw = w - rx - 24.0f;
            dc.FillRoundedRect(rx, 76.0f, rw, h - 126.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(rx, 76.0f, rw, h - 126.0f, 10.0f, 10.0f, over ? red : ParseUtil.ParseColor("#FFD8D1C4"), 1.2f);
            dc.DrawText("施加外力 F_外 = " + LabPresetsCatalog.Fmt1(pull) + " N", rx + 16.0f, 98.0f, rw - 32.0f, 22.0f, "Droid Sans Fallback", 15.0f, ink);
            dc.DrawText("测力计示数 = " + LabPresetsCatalog.Fmt1(readN) + " N" + (over ? " (满偏!)" : ""), rx + 16.0f, 134.0f, rw - 32.0f, 24.0f, "Droid Sans Fallback", 15.5f, over ? red : cyan);
            dc.DrawText("伸长量 Δx = " + LabPresetsCatalog.Fmt1(readN) + " cm", rx + 16.0f, 170.0f, rw - 32.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
            dc.DrawText(over ? "注意 外力 " + LabPresetsCatalog.Fmt1(pull) + " N 超出弹性限度 (10 N)，\n弹簧发生塑性变形，读数不再线性！" : "线性关系：F = k · Δx (k = 100 N/m)\n伸长量 Δx 与拉力成正比，非总长成正比。",
                rx + 16.0f, 212.0f, rw - 32.0f, 54.0f, "Droid Sans Fallback", 12.5f, over ? red : teal);
            return;
        }

        if (c.SubMode == 1)
        {
            // 7.2 Gravity slope vs plumb line (with dedicated 0-deg separation + brass plumb bob reference!)
            float deg = Math.Clampf(c.ParamA, 0.0f, 45.0f);
            float rad = deg * 0.01745329252f;
            float gVal = 2.0f * c.Gravity;
            float nVal = gVal * Math.Cosf(rad);
            c.DrawBackdrop(dc, w, h, "7.2 斜面倾角与铅垂线 · 重力方向恒竖直向下");

            float x0 = 78.0f;
            float y0 = h * 0.76f;
            float len = w * 0.44f;
            float x1 = x0 + len * Math.Cosf(rad);
            float y1 = y0 - len * Math.Sinf(rad);
            dc.DrawLine(x0 - 14.0f, y0, x0 + len + 24.0f, y0, muted, 2.0f);
            dc.DrawLine(x0, y0, x1, y1, steel, 5.5f);

            // Plumb-line stand reference on far left (always strictly vertical 90 deg to horizontal ground!)
            float px = x0 - 34.0f;
            dc.DrawLine(px - 10.0f, 84.0f, px + 18.0f, 84.0f, steel, 3.0f);
            DrawDashed(dc, px, 84.0f, px, y0 - 16.0f, ParseUtil.ParseColor("#AAFFB65E"), 1.5f);
            dc.DrawPath("M 20 0 L 80 0 L 50 100 Z", px - 7.0f, y0 - 18.0f, 14.0f, 16.0f, amber, ink, 1.0f);
            dc.DrawText("重锤线", px - 20.0f, 64.0f, 54.0f, 15.0f, "Droid Sans Fallback", 10.0f, amber);

            float bx = (x0 + x1) * 0.52f;
            float by = (y0 + y1) * 0.52f - 18.0f;
            dc.FillRoundedRect(bx - 22.0f, by - 14.0f, 44.0f, 28.0f, 5.0f, 5.0f, panel);
            dc.StrokeRoundedRect(bx - 22.0f, by - 14.0f, 44.0f, 28.0f, 5.0f, 5.0f, ink, 1.6f);
            dc.FillEllipse(bx, by, 4.0f, 4.0f, amber);

            // Gravity strictly vertical downward (90 deg to ground)
            c.DrawArrow(dc, bx, by, bx, by + 104.0f, amber, 3.6f);
            if (deg < 0.8f)
            {
                // At 0 deg horizontal: show upward support N cleanly without overlapping downward G!
                c.DrawArrow(dc, bx, by - 14.0f, bx, by - 88.0f, cyan, 2.8f);
                dc.DrawText("支持力 N (垂直桌面向上)", bx + 12.0f, by - 80.0f, 170.0f, 18.0f, "Droid Sans Fallback", 11.5f, cyan);
            }
            else
            {
                // Draw dashed slope-normal downward + right-angle marker to contrast against vertical G
                float nx = bx + 92.0f * Math.Sinf(rad);
                float ny = by + 92.0f * Math.Cosf(rad);
                DrawDashed(dc, bx, by, nx, ny, cyan, 2.2f);
                dc.FillEllipse(nx, ny, 3.5f, 3.5f, cyan);
                dc.DrawText("垂直斜面方向", nx + 6.0f, ny - 10.0f, 96.0f, 16.0f, "Droid Sans Fallback", 10.5f, cyan);
            }
            dc.DrawText("G = " + LabPresetsCatalog.Fmt1(gVal) + " N (竖直向下)", bx - 16.0f, by + 108.0f, 180.0f, 18.0f, "Droid Sans Fallback", 12.0f, amber);

            float rx = w * 0.62f;
            float rw = w - rx - 22.0f;
            dc.FillRoundedRect(rx, 76.0f, rw, h - 126.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(rx, 76.0f, rw, h - 126.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
            dc.DrawText("斜面倾角 θ = " + LabPresetsCatalog.Fmt1(deg) + "°", rx + 14.0f, 96.0f, rw - 28.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
            dc.DrawText("重力与法向夹角 = " + LabPresetsCatalog.Fmt1(deg) + "°", rx + 14.0f, 132.0f, rw - 28.0f, 22.0f, "Droid Sans Fallback", 14.5f, ink);
            dc.DrawText("垂直斜面压力 G cosθ = " + LabPresetsCatalog.Fmt1(nVal) + " N", rx + 14.0f, 168.0f, rw - 28.0f, 22.0f, "Droid Sans Fallback", 13.5f, teal);
            dc.DrawText("规律：无论斜面如何倾斜，重力 G 始终与重锤铅垂线平行、竖直向下！", rx + 14.0f, 212.0f, rw - 28.0f, 52.0f, "Droid Sans Fallback", 12.0f, amber);
            return;
        }

        if (c.SubMode == 2)
        {
            // 7.3 Friction bench: Standard Pull / Sneaker Walking Push-Off / Pulling-Board Improved Lab
            float mu = Math.Clampf(c.ParamB, 0.0f, 0.8f);
            float pull = Math.Clampf(c.ParamA, 0.0f, 15.0f);
            float nVal = 2.0f * c.Gravity;
            float fMax = mu * nVal;
            bool walk = c.ToggleA;
            bool pullBoard = !walk && c.ToggleB;
            bool sliding = !walk && (pullBoard || pull > fMax + 0.01f);
            float fActual = walk ? (mu > 0.001f ? Math.Clampf(4.0f, 0.0f, fMax) : 0.0f) : (pullBoard ? fMax : (sliding ? fMax : pull));
            float accel = walk ? (fActual / 2.0f) : (pullBoard ? 0.0f : (sliding ? (pull - fActual) / 2.0f : 0.0f));
            string title = walk ? "7.3 蹬地起步 · 静摩擦力向前作动力" : (pullBoard ? "7.3 拉木板改进台 · 固定测力计读数稳等于滑动摩擦" : "7.3 双表盘拉动台 · 静/动摩擦切换");
            c.DrawBackdrop(dc, w, h, title);

            float ty = h * 0.58f;
            if (walk)
            {
                // Lifelike sneaker sole pushing off textured road / smooth ice
                float sx = w * 0.34f;
                dc.DrawLine(46.0f, ty + 32.0f, w - 46.0f, ty + 32.0f, mu < 0.01f ? cyan : steel, 4.5f);
                if (mu < 0.01f)
                {
                    // Icy glint streaks + slipping sneaker wobble
                    float slip = Math.Sinf(c.AnimClock * 6.0f) * 14.0f;
                    dc.DrawPath("M 0 60 L 16 14 L 48 14 L 68 48 L 100 58 L 100 92 L 0 92 Z", sx + slip, ty - 28.0f, 118.0f, 58.0f, ParseUtil.ParseColor("#FFDCEEF3"), red, 1.8f);
                    dc.DrawText("光滑冰面 μ=0：鞋底打滑，无法获得向前静摩擦力！", 54.0f, 92.0f, w - 108.0f, 24.0f, "Droid Sans Fallback", 15.0f, red);
                }
                else
                {
                    dc.DrawPath("M 0 60 L 16 14 L 48 14 L 68 48 L 100 58 L 100 92 L 0 92 Z", sx, ty - 28.0f, 118.0f, 58.0f, ParseUtil.ParseColor("#FFDCEEF3"), cyan, 1.8f);
                    DrawDashed(dc, sx + 26.0f, ty + 24.0f, sx - 42.0f, ty + 24.0f, muted, 2.0f);
                    dc.DrawText("← 向后蹬趋势", sx - 68.0f, ty + 42.0f, 100.0f, 16.0f, "Droid Sans Fallback", 11.0f, muted);
                    float fwd = 96.0f + Math.Absf(Math.Sinf(c.AnimClock * 3.5f)) * 12.0f;
                    c.DrawArrow(dc, sx + 56.0f, ty + 28.0f, sx + 56.0f + fwd, ty + 28.0f, teal, 4.0f);
                    dc.DrawText("向前静摩擦 f = " + LabPresetsCatalog.Fmt1(fActual) + " N (动力!)", sx + 74.0f, ty + 42.0f, 210.0f, 18.0f, "Droid Sans Fallback", 12.5f, teal);
                    dc.DrawText("人向前走路：鞋底相对地面有向后滑的趋势 → 地面给鞋底向前的静摩擦力！", 54.0f, 92.0f, w - 108.0f, 24.0f, "Droid Sans Fallback", 14.0f, teal);
                }
                return;
            }

            if (pullBoard)
            {
                // Left fixed wall + stationary spring dynamometer + stationary block + sliding wooden board underneath!
                float wallX = 56.0f;
                float blockX = w * 0.40f;
                dc.FillRect(wallX - 14.0f, ty - 54.0f, 16.0f, 104.0f, steel);
                // Fixed horizontal spring scale between wall and block
                dc.FillRoundedRect(wallX + 18.0f, ty - 14.0f, blockX - wallX - 38.0f, 24.0f, 6.0f, 6.0f, panel);
                dc.StrokeRoundedRect(wallX + 18.0f, ty - 14.0f, blockX - wallX - 38.0f, 24.0f, 6.0f, 6.0f, cyan, 1.6f);
                dc.DrawLine(wallX + 2.0f, ty - 2.0f, wallX + 18.0f, ty - 2.0f, ink, 2.4f);
                dc.DrawLine(blockX - 20.0f, ty - 2.0f, blockX, ty - 2.0f, ink, 2.4f);
                dc.DrawText("固定测力计: " + LabPresetsCatalog.Fmt1(fActual) + " N", wallX + 24.0f, ty - 38.0f, 160.0f, 18.0f, "Droid Sans Fallback", 12.0f, cyan);

                // Thick moving wooden board underneath block (scrolling grain!)
                float boardY = ty + 30.0f;
                dc.FillRoundedRect(w * 0.24f, boardY, w * 0.56f, 22.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFDFC19E"));
                dc.StrokeRoundedRect(w * 0.24f, boardY, w * 0.56f, 22.0f, 4.0f, 4.0f, amber, 1.4f);
                float shift = (c.AnimClock * 64.0f) - (float)((int)(c.AnimClock * 64.0f / 34.0f)) * 34.0f;
                float gx = w * 0.25f + shift;
                while (gx < w * 0.78f)
                {
                    dc.DrawLine(gx, boardY + 3.0f, gx - 6.0f, boardY + 19.0f, ParseUtil.ParseColor("#AAFFB65E"), 1.4f);
                    gx = gx + 34.0f;
                }
                c.DrawArrow(dc, w * 0.80f, boardY + 11.0f, w * 0.92f, boardY + 11.0f, teal, 3.4f);
                dc.DrawText("任意变速抽木板 →", w * 0.74f, boardY + 28.0f, 130.0f, 18.0f, "Droid Sans Fallback", 11.5f, teal);

                // Stationary wooden block on top of sliding board
                dc.FillRoundedRect(blockX, ty - 28.0f, 112.0f, 58.0f, 6.0f, 6.0f, panel);
                dc.StrokeRoundedRect(blockX, ty - 28.0f, 112.0f, 58.0f, 6.0f, 6.0f, amber, 1.6f);
                dc.DrawText("2.0 kg 木块(静止)", blockX + 8.0f, ty - 8.0f, 100.0f, 18.0f, "Droid Sans Fallback", 11.5f, ink);
                c.DrawArrow(dc, blockX + 56.0f, ty + 24.0f, blockX + 56.0f + fActual * 11.0f, ty + 24.0f, amber, 3.0f);
                dc.DrawText("木块对地静止平衡 → 测力计示数恒等于滑动摩擦力 " + LabPresetsCatalog.Fmt1(fActual) + " N！", 54.0f, 84.0f, w - 108.0f, 22.0f, "Droid Sans Fallback", 13.5f, cyan);
                dc.DrawText("优势：无需严格匀速拉动长木板，指针不抖动，读数极稳！", 54.0f, 112.0f, w - 108.0f, 20.0f, "Droid Sans Fallback", 12.5f, teal);
                return;
            }

            // Standard pulling bench
            float tx = w * 0.30f;
            dc.DrawLine(56.0f, ty + 32.0f, w - 56.0f, ty + 32.0f, mu < 0.01f ? cyan : steel, 4.0f);
            if (sliding)
            {
                float speed = 24.0f + accel * 20.0f;
                float shift = (c.AnimClock * speed) - (float)((int)(c.AnimClock * speed / 36.0f)) * 36.0f;
                float gx = 72.0f + (36.0f - shift);
                while (gx < w - 72.0f)
                {
                    dc.DrawLine(gx, ty + 32.0f, gx - 6.0f, ty + 40.0f, teal, 1.4f);
                    gx = gx + 36.0f;
                }
            }
            dc.FillRoundedRect(tx, ty - 26.0f, 112.0f, 58.0f, 6.0f, 6.0f, panel);
            dc.StrokeRoundedRect(tx, ty - 26.0f, 112.0f, 58.0f, 6.0f, 6.0f, amber, 1.5f);
            dc.DrawText("2.0 kg 木块", tx + 18.0f, ty - 6.0f, 90.0f, 20.0f, "Droid Sans Fallback", 13.0f, ink);
            c.DrawArrow(dc, tx + 112.0f, ty, tx + 112.0f + pull * 13.0f, ty, cyan, 3.4f);
            c.DrawArrow(dc, tx + 20.0f, ty + 26.0f, tx + 20.0f - fActual * 13.0f, ty + 26.0f, amber, 3.4f);
            dc.DrawText("拉力 F = " + LabPresetsCatalog.Fmt1(pull) + " N", 64.0f, 84.0f, 220.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
            dc.DrawText("接触面实际摩擦 f = " + LabPresetsCatalog.Fmt1(fActual) + " N (μN = " + LabPresetsCatalog.Fmt1(fMax) + " N)", 64.0f, 116.0f, 380.0f, 22.0f, "Droid Sans Fallback", 14.5f, amber);
            dc.DrawText((sliding ? "状态：滑动加速 a = " : "状态：静止平衡 a = ") + LabPresetsCatalog.Fmt2(accel) + " m/s²" + (sliding ? " (多余拉力产生加速，f 锁死!)" : ""), 64.0f, 148.0f, 440.0f, 22.0f, "Droid Sans Fallback", 13.5f, sliding ? teal : muted);
            return;
        }

        // 7.4 Interaction pair: lifelike twin interlocked spring dynamometers!
        float fPair = Math.Clampf(c.ParamA, 1.0f, 15.0f);
        float stretch = Math.Clampf(fPair, 0.0f, 15.0f) * 3.2f + Math.Sinf(c.AnimClock * 3.0f) * 1.2f;
        c.DrawBackdrop(dc, w, h, "7.4 双测力计对拉 · 相互作用力等大、反向、共线、异体");
        float cy = h * 0.50f;
        float midX = w * 0.50f;

        // Left dynamometer casing + internal spring + pointer
        float lx0 = midX - 210.0f;
        dc.FillRoundedRect(lx0, cy - 26.0f, 144.0f, 52.0f, 10.0f, 10.0f, panel);
        dc.StrokeRoundedRect(lx0, cy - 26.0f, 144.0f, 52.0f, 10.0f, 10.0f, cyan, 1.8f);
        dc.DrawLine(lx0 + 18.0f, cy, lx0 + 54.0f + stretch, cy, cyan, 3.0f);
        dc.DrawLine(lx0 + 54.0f + stretch, cy - 18.0f, lx0 + 54.0f + stretch, cy + 18.0f, amber, 2.8f);

        // Right dynamometer casing + internal spring + pointer
        float rx0 = midX + 66.0f;
        dc.FillRoundedRect(rx0, cy - 26.0f, 144.0f, 52.0f, 10.0f, 10.0f, panel);
        dc.StrokeRoundedRect(rx0, cy - 26.0f, 144.0f, 52.0f, 10.0f, 10.0f, amber, 1.8f);
        dc.DrawLine(rx0 + 126.0f, cy, rx0 + 90.0f - stretch, cy, amber, 3.0f);
        dc.DrawLine(rx0 + 90.0f - stretch, cy - 18.0f, rx0 + 90.0f - stretch, cy + 18.0f, cyan, 2.8f);

        // Interlocked hooks at center + opposite force arrows on two distinct bodies
        dc.DrawLine(lx0 + 144.0f, cy, rx0, cy, ink, 3.2f);
        dc.StrokeEllipse(midX, cy, 10.0f, 10.0f, teal, 2.2f);
        c.DrawArrow(dc, lx0 + 144.0f, cy - 38.0f, lx0 + 144.0f + 42.0f + fPair * 3.5f, cy - 38.0f, cyan, 3.2f);
        c.DrawArrow(dc, rx0, cy + 38.0f, rx0 - 42.0f - fPair * 3.5f, cy + 38.0f, amber, 3.2f);

        dc.DrawText("左表读数：" + LabPresetsCatalog.Fmt1(fPair) + " N (受右表向右拉)", lx0 - 10.0f, cy - 70.0f, 220.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
        dc.DrawText("右表读数：" + LabPresetsCatalog.Fmt1(fPair) + " N (受左表向左拉)", rx0 - 50.0f, cy + 56.0f, 220.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
        dc.DrawText("核心规律：F_左对右 = F_右对左 = " + LabPresetsCatalog.Fmt1(fPair) + " N，同时产生、同时变化、作用在两个不同物体上不能抵消！",
            48.0f, h - 68.0f, w - 96.0f, 22.0f, "Droid Sans Fallback", 12.5f, teal);
    }
}
