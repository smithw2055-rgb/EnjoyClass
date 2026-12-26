module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 10 (Particles to the Universe: Scale Ladder & Electrostatic Ledger) modular vector renderer.
public class Ch10CosmicRenderer
{
    public static void Render(DrawingContext dc, SpringLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF4CDCC9");
        uint ink = ParseUtil.ParseColor("#FFE8F4FC");
        uint muted = ParseUtil.ParseColor("#FF9DB1C6");
        uint steel = ParseUtil.ParseColor("#FF7A95AC");

        if (c.SubMode == 1)
        {
            // 10.2 Electrostatics & conservation ledger + electroscope foil spread
            int rubs = (int)(Math.Clampf(c.ParamA, 0.0f, 20.0f) + 0.5f);
            float dist = Math.Clampf(c.ParamB, 1.0f, 20.0f);
            int xfer = rubs * 50;
            bool polar = rubs > 0 && dist <= 5.0f;
            c.DrawBackdrop(dc, w, h, "10.2 摩擦起电守恒账本 & 静电感应");
            dc.FillRoundedRect(64.0f, 110.0f, 180.0f, 32.0f, 14.0f, 14.0f, amber);
            dc.DrawText("玻璃棒 +" + xfer + "e", 94.0f, 116.0f, 120.0f, 20.0f, "Droid Sans Fallback", 14.0f, ParseUtil.ParseColor("#FF0C1826"));
            dc.FillRoundedRect(320.0f, 110.0f, 180.0f, 32.0f, 14.0f, 14.0f, cyan);
            dc.DrawText("丝绸 -" + xfer + "e", 360.0f, 116.0f, 120.0f, 20.0f, "Droid Sans Fallback", 14.0f, ParseUtil.ParseColor("#FF0C1826"));
            dc.DrawText("总质子数 = 10000（不变） | 总电子数 = 10000（守恒）", 64.0f, 174.0f, 480.0f, 24.0f, "Droid Sans Fallback", 15.0f, teal);
            dc.DrawText("棒与纸屑距离：" + LabPresetsCatalog.Fmt1(dist) + " cm", 64.0f, 214.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
            dc.DrawText(polar ? "感应极化：纸屑近端聚负电(-)，远端留正电(+) → 净相吸！" : "距离较远或未摩擦：纸屑保持电中性分布。", 64.0f, 250.0f, 520.0f, 24.0f, "Droid Sans Fallback", 15.0f, polar ? amber : muted);
            // Compact electroscope indicator on right
            float ex = w - 120.0f;
            float ey = 178.0f;
            float spread = Math.Clampf((float)xfer * 0.0012f, 0.04f, 0.75f);
            dc.StrokeEllipse(ex, ey + 28.0f, 44.0f, 44.0f, steel, 1.8f);
            dc.FillEllipse(ex, ey - 28.0f, 12.0f, 12.0f, amber);
            dc.DrawLine(ex, ey - 16.0f, ex, ey + 22.0f, steel, 3.0f);
            dc.DrawLine(ex, ey + 22.0f, ex - Math.Sinf(spread) * 32.0f, ey + 22.0f + Math.Cosf(spread) * 32.0f, amber, 3.0f);
            dc.DrawLine(ex, ey + 22.0f, ex + Math.Sinf(spread) * 32.0f, ey + 22.0f + Math.Cosf(spread) * 32.0f, amber, 3.0f);
            dc.DrawText("验电器张角", ex - 34.0f, ey + 80.0f, 80.0f, 18.0f, "Droid Sans Fallback", 11.5f, muted);
            return;
        }
        // 10.1 / 10.3 / 10.4 / 10.5 Log scale hierarchy
        float logS = Math.Clampf(c.ParamA, -15.0f, 26.0f);
        bool airOn = !c.ToggleA;
        string lbl = logS <= -14.0f ? "原子核 / 夸克 (~10^-15 m)" : (logS <= -9.0f ? "水分子 (~3×10^-10 m)" : (logS <= -7.0f ? "病毒 (~10^-7 m)" : (logS <= -4.0f ? "阳光灰尘 (~10^-5 m)" : (logS <= 12.0f ? "太阳系 (~10^11 m)" : "银河系 / 可观测宇宙 (~10^22+ m)"))));
        c.DrawBackdrop(dc, w, h, "10.1–10.5 尺度阶梯视窗 · 从微粒到宇宙");
        dc.DrawText("当前尺度数量级：10^" + LabPresetsCatalog.Fmt1(logS) + " m", 60.0f, 108.0f, 380.0f, 26.0f, "Droid Sans Fallback", 18.0f, cyan);
        dc.DrawText("代表对象：" + lbl, 60.0f, 152.0f, 440.0f, 24.0f, "Droid Sans Fallback", 16.0f, amber);
        dc.DrawLine(60.0f, 228.0f, w - 60.0f, 228.0f, steel, 4.0f);
        string[] marks = "-15|-10|-5|0|11|22|26".Split("|");
        string[] names = "核|分子|灰尘|宏观|太阳系|银河|宇宙".Split("|");
        float[] mVals = new float[7];
        mVals[0] = -15.0f; mVals[1] = -10.0f; mVals[2] = -5.0f; mVals[3] = 0.0f; mVals[4] = 11.0f; mVals[5] = 22.0f; mVals[6] = 26.0f;
        int mi = 0;
        while (mi < 7)
        {
            float mt = (mVals[mi] + 15.0f) / 41.0f;
            float mx = 60.0f + mt * (w - 120.0f);
            dc.DrawLine(mx, 220.0f, mx, 236.0f, ink, 1.4f);
            dc.DrawText("10^" + marks[mi], mx - 18.0f, 200.0f, 44.0f, 15.0f, "Droid Sans Fallback", 10.0f, muted);
            dc.DrawText(names[mi], mx - 16.0f, 240.0f, 40.0f, 15.0f, "Droid Sans Fallback", 10.5f, cyan);
            mi = mi + 1;
        }
        float t = (logS + 15.0f) / 41.0f;
        float px = 60.0f + t * (w - 120.0f);
        dc.FillEllipse(px, 228.0f, 12.0f, 12.0f, amber);
        if (logS >= -6.0f && logS <= -3.0f)
        {
            dc.DrawText(airOn ? "气流开启：灰尘随空气流动飞舞（机械运动）" : "气流关闭：灰尘在重力作用下慢慢沉降！", 60.0f, 276.0f, 480.0f, 24.0f, "Droid Sans Fallback", 15.0f, airOn ? amber : teal);
        }
        else if (logS <= -9.0f)
        {
            dc.DrawText("分子尺度：无规则热运动永不停息，比灰尘小约 10^5 倍。", 60.0f, 276.0f, 480.0f, 24.0f, "Droid Sans Fallback", 15.0f, teal);
        }
    }
}
