module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 10 (Particles to the Universe: Scale Ladder, Coexisting Molecular Force Curves & Electrostatic Ledger).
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
            dc.FillRoundedRect(64.0f, 106.0f, 180.0f, 32.0f, 14.0f, 14.0f, amber);
            dc.DrawText("玻璃棒 +" + xfer + "e", 94.0f, 112.0f, 120.0f, 20.0f, "Droid Sans Fallback", 14.0f, ParseUtil.ParseColor("#FF0C1826"));
            dc.FillRoundedRect(320.0f, 106.0f, 180.0f, 32.0f, 14.0f, 14.0f, cyan);
            dc.DrawText("丝绸 -" + xfer + "e", 360.0f, 112.0f, 120.0f, 20.0f, "Droid Sans Fallback", 14.0f, ParseUtil.ParseColor("#FF0C1826"));
            dc.DrawText("总质子数 = 10000（不变） | 总电子数 = 10000（守恒）", 64.0f, 168.0f, 480.0f, 24.0f, "Droid Sans Fallback", 15.0f, teal);
            dc.DrawText("棒与纸屑距离：" + LabPresetsCatalog.Fmt1(dist) + " cm", 64.0f, 208.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
            dc.DrawText(polar ? "感应极化：纸屑近端聚负电(-)，远端留正电(+) → 净相吸！" : "距离较远或未摩擦：纸屑保持电中性分布。", 64.0f, 244.0f, 520.0f, 24.0f, "Droid Sans Fallback", 15.0f, polar ? amber : muted);
            float ex = w - 120.0f;
            float ey = 172.0f;
            float spread = Math.Clampf((float)xfer * 0.0012f, 0.04f, 0.75f);
            dc.StrokeEllipse(ex, ey + 28.0f, 44.0f, 44.0f, steel, 1.8f);
            dc.FillEllipse(ex, ey - 28.0f, 12.0f, 12.0f, amber);
            dc.DrawLine(ex, ey - 16.0f, ex, ey + 22.0f, steel, 3.0f);
            dc.DrawLine(ex, ey + 22.0f, ex - Math.Sinf(spread) * 32.0f, ey + 22.0f + Math.Cosf(spread) * 32.0f, amber, 3.0f);
            dc.DrawLine(ex, ey + 22.0f, ex + Math.Sinf(spread) * 32.0f, ey + 22.0f + Math.Cosf(spread) * 32.0f, amber, 3.0f);
            dc.DrawText("验电器张角", ex - 34.0f, ey + 80.0f, 80.0f, 18.0f, "Droid Sans Fallback", 11.5f, muted);
            return;
        }
        if (c.SubMode == 0 && c.ToggleB)
        {
            // v2.1: Coexisting intermolecular attraction & repulsion curves (r/r0 from 0.75 to 2.0)
            float rOverR0 = Math.Clampf(0.75f + ((c.ParamA + 15.0f) / 41.0f) * 1.25f, 0.75f, 2.0f);
            float r2 = rOverR0 * rOverR0;
            float r4 = r2 * r2;
            float fAttr = 1.0f / (r4 * r2 * rOverR0);
            float fRep = 1.0f / (r4 * r4 * r4 * rOverR0);
            c.DrawBackdrop(dc, w, h, "10.1 分子间作用力 · 引力与斥力始终同时存在");
            float ox = 72.0f;
            float oy = h * 0.56f;
            float aw = w - 144.0f;
            float ah = h * 0.34f;
            c.DrawArrow(dc, ox, oy, ox + aw, oy, ink, 1.8f);
            c.DrawArrow(dc, ox, oy + ah * 0.65f, ox, oy - ah, ink, 1.8f);
            dc.DrawText("r / r0", ox + aw - 44.0f, oy + 8.0f, 52.0f, 16.0f, "Droid Sans Fallback", 11.5f, muted);
            dc.DrawText("斥力 (+)", ox + 8.0f, oy - ah, 72.0f, 16.0f, "Droid Sans Fallback", 11.5f, amber);
            dc.DrawText("引力 (-)", ox + 8.0f, oy + ah * 0.52f, 72.0f, 16.0f, "Droid Sans Fallback", 11.5f, cyan);
            // Plot smooth repulsion (+), attraction (-), and net force curves
            int si = 0;
            float prevX = 0.0f;
            float prevRepY = 0.0f;
            float prevAttY = 0.0f;
            while (si <= 25)
            {
                float rr = 0.75f + (float)si * 0.05f;
                float rr2 = rr * rr;
                float rr4 = rr2 * rr2;
                float fa = Math.Clampf(1.0f / (rr4 * rr2 * rr), 0.0f, 3.0f);
                float fr = Math.Clampf(1.0f / (rr4 * rr4 * rr4 * rr), 0.0f, 3.0f);
                float px = ox + ((rr - 0.75f) / 1.25f) * aw;
                float ry = oy - (fr / 3.0f) * ah;
                float ay = oy + (fa / 3.0f) * (ah * 0.65f);
                if (si > 0)
                {
                    dc.DrawLine(prevX, prevRepY, px, ry, amber, 2.2f);
                    dc.DrawLine(prevX, prevAttY, px, ay, cyan, 2.2f);
                }
                prevX = px;
                prevRepY = ry;
                prevAttY = ay;
                si = si + 1;
            }
            float r0X = ox + ((1.0f - 0.75f) / 1.25f) * aw;
            dc.DrawLine(r0X, oy - ah, r0X, oy + ah * 0.65f, teal, 1.4f);
            dc.DrawText("平衡距 r0 (F引=F斥)", r0X + 6.0f, oy - ah + 14.0f, 150.0f, 18.0f, "Droid Sans Fallback", 11.5f, teal);
            float curX = ox + ((rOverR0 - 0.75f) / 1.25f) * aw;
            dc.DrawLine(curX, oy - ah * 0.85f, curX, oy + ah * 0.55f, ink, 1.4f);
            string dom = Math.Absf(rOverR0 - 1.0f) < 0.04f ? "平衡位置：引力与斥力大小相等" : (rOverR0 < 1.0f ? "压缩 (r < r0)：斥力占主导，但引力仍存在" : "拉伸 (r > r0)：引力占主导，但斥力仍存在");
            dc.DrawText("当前 r/r0 = " + LabPresetsCatalog.Fmt2(rOverR0) + " | " + dom, 72.0f, 66.0f, 540.0f, 22.0f, "Droid Sans Fallback", 13.5f, teal);
            return;
        }
        // 10.1 / 10.3 / 10.4 / 10.5 Log scale hierarchy
        float logS = Math.Clampf(c.ParamA, -15.0f, 26.0f);
        bool airOn = !c.ToggleA;
        string lbl = logS <= -14.0f ? "原子核 / 夸克 (~10^-15 m)" : (logS <= -9.0f ? "水分子 (~3×10^-10 m)" : (logS <= -7.0f ? "病毒 (~10^-7 m)" : (logS <= -4.0f ? "阳光灰尘 (~10^-5 m)" : (logS <= 12.0f ? "太阳系 (~10^11 m)" : "银河系 / 可观测宇宙 (~10^22+ m)"))));
        c.DrawBackdrop(dc, w, h, "10.1–10.5 尺度阶梯视窗 · 从微粒到宇宙");
        dc.DrawText("当前尺度数量级：10^" + LabPresetsCatalog.Fmt1(logS) + " m", 60.0f, 100.0f, 380.0f, 26.0f, "Droid Sans Fallback", 18.0f, cyan);
        dc.DrawText("代表对象：" + lbl, 60.0f, 144.0f, 440.0f, 24.0f, "Droid Sans Fallback", 16.0f, amber);
        dc.DrawLine(60.0f, 218.0f, w - 60.0f, 218.0f, steel, 4.0f);
        string[] marks = "-15|-10|-5|0|11|22|26".Split("|");
        string[] names = "核|分子|灰尘|宏观|太阳系|银河|宇宙".Split("|");
        float[] mVals = new float[7];
        mVals[0] = -15.0f; mVals[1] = -10.0f; mVals[2] = -5.0f; mVals[3] = 0.0f; mVals[4] = 11.0f; mVals[5] = 22.0f; mVals[6] = 26.0f;
        int mi = 0;
        while (mi < 7)
        {
            float mt = (mVals[mi] + 15.0f) / 41.0f;
            float mx = 60.0f + mt * (w - 120.0f);
            dc.DrawLine(mx, 210.0f, mx, 226.0f, ink, 1.4f);
            dc.DrawText("10^" + marks[mi], mx - 18.0f, 190.0f, 44.0f, 15.0f, "Droid Sans Fallback", 10.0f, muted);
            dc.DrawText(names[mi], mx - 16.0f, 230.0f, 40.0f, 15.0f, "Droid Sans Fallback", 10.5f, cyan);
            mi = mi + 1;
        }
        float t = (logS + 15.0f) / 41.0f;
        float px = 60.0f + t * (w - 120.0f);
        dc.FillEllipse(px, 218.0f, 12.0f, 12.0f, amber);
        if (logS >= -6.0f && logS <= -3.0f)
        {
            dc.DrawText(airOn ? "气流开启：灰尘随空气流动飞舞（机械运动）" : "气流关闭：灰尘在重力作用下慢慢沉降！", 60.0f, 268.0f, 480.0f, 24.0f, "Droid Sans Fallback", 15.0f, airOn ? amber : teal);
        }
        else if (logS <= -9.0f)
        {
            float waterTemp = c.ModeTag == 0 ? 20.0f : (c.ModeTag == 1 ? 50.0f : 80.0f);
            dc.DrawText("分子尺度 (水温 " + LabPresetsCatalog.Fmt1(waterTemp) + "°C)：温度越高扩散越快，比灰尘小约 10^5 倍。", 60.0f, 268.0f, 520.0f, 24.0f, "Droid Sans Fallback", 14.5f, teal);
        }
    }
}
