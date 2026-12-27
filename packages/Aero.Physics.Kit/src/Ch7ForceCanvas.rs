module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 7 (Force: Elasticity, Gravity Slope, Friction, Interaction Pair) animated vector renderer.
public class Ch7ForceRenderer
{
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
            float pull = Math.Clampf(c.ParamA, 0.0f, 15.0f);
            bool over = pull > 10.0f;
            float extCm = Math.Clampf(pull, 0.0f, 10.0f);
            c.DrawBackdrop(dc, w, h, c.ToggleA ? "7.1 弹簧测力计 · 双向等力拉等效张力" : "7.1 弹簧测力计 · 胡克定律线性区间");
            float sx = w * 0.36f;
            dc.FillRoundedRect(sx - 40.0f, 66.0f, 80.0f, 12.0f, 3.0f, 3.0f, steel);
            float micro = Math.Sinf(c.AnimClock * 3.0f) * 2.0f;
            float endY = 120.0f + extCm * 18.0f + micro;
            int coils = 8;
            float py = 78.0f;
            float step = (endY - 78.0f) / (float)coils;
            int ci = 0;
            while (ci < coils)
            {
                float ny = py + step;
                dc.DrawLine(sx - (ci % 2 == 0 ? 18.0f : -18.0f), py, sx + (ci % 2 == 0 ? 18.0f : -18.0f), ny, over ? red : cyan, 3.0f);
                py = ny;
                ci = ci + 1;
            }
            dc.FillRoundedRect(sx - 24.0f, endY, 48.0f, 36.0f, 5.0f, 5.0f, amber);
            dc.DrawText("示数 F = " + LabPresetsCatalog.Fmt1(extCm) + " N", w * 0.56f, 130.0f, 220.0f, 24.0f, "Droid Sans Fallback", 16.0f, cyan);
            dc.DrawText("伸长量 Δx = " + LabPresetsCatalog.Fmt1(extCm) + " cm", w * 0.56f, 168.0f, 220.0f, 24.0f, "Droid Sans Fallback", 16.0f, amber);
            if (c.ToggleA)
            {
                dc.DrawText("两端各拉 " + LabPresetsCatalog.Fmt1(extCm) + " N，弹簧内部张力仍为 " + LabPresetsCatalog.Fmt1(extCm) + " N", w * 0.56f, 212.0f, 310.0f, 40.0f, "Droid Sans Fallback", 13.5f, teal);
            }
            else
            {
                dc.DrawText(over ? "⚠ 超出弹性限度 (10 N)！" : "线性关系：F = k · Δx (k = 100 N/m)", w * 0.56f, 212.0f, 290.0f, 24.0f, "Droid Sans Fallback", 14.0f, over ? red : teal);
            }
            return;
        }
        if (c.SubMode == 1)
        {
            float deg = Math.Clampf(c.ParamA, 0.0f, 45.0f);
            float rad = deg * 0.01745329252f;
            float gVal = 2.0f * c.Gravity;
            float nVal = gVal * Math.Cosf(rad);
            c.DrawBackdrop(dc, w, h, "7.2 斜面倾角与铅垂线 · 重力方向恒竖直向下");
            float x0 = 90.0f;
            float y0 = h * 0.78f;
            float len = 320.0f;
            float x1 = x0 + len * Math.Cosf(rad);
            float y1 = y0 - len * Math.Sinf(rad);
            dc.DrawLine(x0, y0, x0 + len + 20.0f, y0, muted, 2.0f);
            dc.DrawLine(x0, y0, x1, y1, steel, 5.0f);
            float bx = (x0 + x1) * 0.52f;
            float by = (y0 + y1) * 0.52f - 18.0f;
            dc.FillEllipse(bx, by, 14.0f, 14.0f, ink);
            c.DrawArrow(dc, bx, by, bx, by + 110.0f, amber, 3.6f); // Gravity always vertical!
            c.DrawArrow(dc, bx, by, bx + 95.0f * Math.Sinf(rad), by + 95.0f * Math.Cosf(rad), cyan, 2.2f);
            dc.DrawText("G = " + LabPresetsCatalog.Fmt1(gVal) + " N (竖直向下)", bx + 12.0f, by + 96.0f, 210.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
            dc.DrawText("斜面倾角 θ = " + LabPresetsCatalog.Fmt1(deg) + "°", w * 0.62f, 110.0f, 220.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
            dc.DrawText("法向夹角 = " + LabPresetsCatalog.Fmt1(deg) + "°", w * 0.62f, 144.0f, 220.0f, 22.0f, "Droid Sans Fallback", 15.0f, ink);
            dc.DrawText("垂直压力 G cosθ = " + LabPresetsCatalog.Fmt1(nVal) + " N", w * 0.62f, 178.0f, 250.0f, 22.0f, "Droid Sans Fallback", 14.0f, teal);
            return;
        }
        if (c.SubMode == 2)
        {
            float mu = Math.Clampf(c.ParamB, 0.0f, 0.8f);
            float pull = Math.Clampf(c.ParamA, 0.0f, 15.0f);
            float nVal = 2.0f * c.Gravity;
            float fMax = mu * nVal;
            bool walk = c.ToggleA;
            bool pullBoard = !walk && c.ToggleB;
            bool sliding = !walk && (pullBoard || pull > fMax + 0.01f);
            float fActual = walk ? (mu > 0.001f ? Math.Clampf(4.0f, 0.0f, fMax) : 0.0f) : (pullBoard ? fMax : (sliding ? fMax : pull));
            float accel = walk ? (fActual / 2.0f) : (pullBoard ? 0.0f : (sliding ? (pull - fActual) / 2.0f : 0.0f));
            string title = walk ? "7.3 蹬地起步 · 静摩擦力向前作动力" : (pullBoard ? "7.3 拉木板改进台 · 示数稳等于滑动摩擦" : "7.3 双表盘拉动台 · 静/动摩擦切换");
            c.DrawBackdrop(dc, w, h, title);
            float tx = w * 0.28f;
            float ty = h * 0.56f;
            dc.DrawLine(60.0f, ty + 32.0f, w - 60.0f, ty + 32.0f, mu < 0.01f ? cyan : steel, 4.0f);
            // Animated moving surface ticks when pulling board or sliding
            if (pullBoard || sliding)
            {
                float speed = pullBoard ? 58.0f : (24.0f + accel * 20.0f);
                float shift = (c.AnimClock * speed) - (float)((int)(c.AnimClock * speed / 36.0f)) * 36.0f;
                float gx = 72.0f + (pullBoard ? shift : (36.0f - shift));
                while (gx < w - 72.0f)
                {
                    dc.DrawLine(gx, ty + 32.0f, gx - 6.0f, ty + 40.0f, teal, 1.4f);
                    gx = gx + 36.0f;
                }
            }
            dc.FillRoundedRect(tx, ty - 26.0f, 112.0f, 58.0f, 6.0f, 6.0f, panel);
            dc.StrokeRoundedRect(tx, ty - 26.0f, 112.0f, 58.0f, 6.0f, 6.0f, amber, 1.5f);
            dc.DrawText(walk ? "鞋底蹬地" : "2.0 kg 木块", tx + 18.0f, ty - 6.0f, 90.0f, 20.0f, "Droid Sans Fallback", 13.0f, ink);
            if (walk)
            {
                if (fActual > 0.01f) { c.DrawArrow(dc, tx + 60.0f, ty + 28.0f, tx + 158.0f + Math.Absf(Math.Sinf(c.AnimClock * 3.5f)) * 12.0f, ty + 28.0f, teal, 3.8f); }
                dc.DrawText(mu < 0.01f ? "光滑冰面：f = 0，原地打滑！" : "静摩擦力向前推人：f = " + LabPresetsCatalog.Fmt1(fActual) + " N", 80.0f, 96.0f, 380.0f, 24.0f, "Droid Sans Fallback", 15.0f, mu < 0.01f ? red : teal);
            }
            else if (pullBoard)
            {
                c.DrawArrow(dc, tx, ty, tx - fActual * 14.0f, ty, cyan, 3.4f);
                c.DrawArrow(dc, tx + 60.0f, ty + 34.0f, tx + 180.0f, ty + 34.0f, teal, 3.4f);
                dc.DrawText("固定测力计读数 = " + LabPresetsCatalog.Fmt1(fActual) + " N (木块静止平衡)", 80.0f, 96.0f, 380.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
                dc.DrawText("下方长木板任意变速抽出，无需匀速拉动！", 80.0f, 130.0f, 380.0f, 22.0f, "Droid Sans Fallback", 14.0f, teal);
            }
            else
            {
                c.DrawArrow(dc, tx + 112.0f, ty, tx + 112.0f + pull * 14.0f, ty, cyan, 3.4f);
                c.DrawArrow(dc, tx + 20.0f, ty + 26.0f, tx + 20.0f - fActual * 14.0f, ty + 26.0f, amber, 3.4f);
                dc.DrawText("拉力 F = " + LabPresetsCatalog.Fmt1(pull) + " N", 80.0f, 96.0f, 220.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
                dc.DrawText("接触面实际摩擦 f = " + LabPresetsCatalog.Fmt1(fActual) + " N", 80.0f, 128.0f, 280.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
                dc.DrawText((sliding ? "状态：滑动加速 a = " : "状态：静止平衡 a = ") + LabPresetsCatalog.Fmt2(accel) + " m/s^2", 80.0f, 160.0f, 320.0f, 22.0f, "Droid Sans Fallback", 14.0f, sliding ? teal : muted);
            }
            return;
        }
        float fPair = Math.Clampf(c.ParamA, 1.0f, 15.0f);
        c.DrawBackdrop(dc, w, h, "7.4 双测力计对拉 · 相互作用力等大反向异体");
        float cy = h * 0.50f;
        dc.FillRoundedRect(w * 0.16f, cy - 28.0f, 110.0f, 56.0f, 8.0f, 8.0f, panel);
        dc.FillRoundedRect(w * 0.68f, cy - 28.0f, 110.0f, 56.0f, 8.0f, 8.0f, panel);
        c.DrawArrow(dc, w * 0.16f + 110.0f, cy, w * 0.16f + 110.0f + fPair * 9.0f, cy, cyan, 3.6f);
        c.DrawArrow(dc, w * 0.68f, cy, w * 0.68f - fPair * 9.0f, cy, amber, 3.6f);
        dc.DrawText("左表受：" + LabPresetsCatalog.Fmt1(fPair) + " N →", w * 0.16f + 10.0f, cy - 52.0f, 180.0f, 20.0f, "Droid Sans Fallback", 14.0f, cyan);
        dc.DrawText("← 右表受：" + LabPresetsCatalog.Fmt1(fPair) + " N", w * 0.68f - 10.0f, cy - 52.0f, 180.0f, 20.0f, "Droid Sans Fallback", 14.0f, amber);
    }
}
