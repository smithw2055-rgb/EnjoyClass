module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 4 (认识化学反应, Stage 3 — Balanced Equations & Conservation):
// 4.1 Combustion Conditions & Fixed Ignition Point, 4.2 Mass Conservation (Hard Gate + Balloon Buoyancy), 4.3 Equation Balancer.
public class ChemCh4ReactionRenderer
{
    private static int Gcd3(int a, int b, int c)
    {
        int x = a;
        int y = b;
        while (y > 0) { int t = x % y; x = y; y = t; }
        y = c;
        while (y > 0) { int t = x % y; x = y; y = t; }
        return x > 0 ? x : 1;
    }

    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");

        if (c.SubMode == 1)
        {
            // 4.2 Hard Gate: Animated Mass conservation open vs sealed rigid vs balloon buoyancy
            int mode = c.ModeTag % 3; // 0=open, 1=closed_rigid, 2=closed_balloon
            float initMass = 230.6f; // 120g vessel + 10.6g Na2CO3 + 100g HCl
            float curMass = mode == 0 ? 226.2f : (mode == 2 ? 227.7f : 230.6f);
            float tilt = (initMass - curMass) * 2.5f;
            c.DrawBackdrop(dc, w, h, mode == 0 ? "4.2 ★ 质量守恒 · 敞口烧杯气体逸出失衡" : (mode == 1 ? "4.2 ★ 质量守恒 · 密闭刚性瓶严格平衡" : "4.2 ★ 质量守恒 · 气球膨胀空气浮力误差"));

            float cx = w * 0.26f;
            float by = 244.0f;
            // Balance beam + fulcrum + pans
            dc.DrawLine(cx - 104.0f, by - tilt, cx + 104.0f, by + tilt, ink, 4.0f);
            dc.FillRoundedRect(cx - 12.0f, by, 24.0f, 64.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF607D94"));
            float lpX = cx - 104.0f;
            float lpY = by - tilt + 10.0f;
            dc.FillRoundedRect(lpX - 34.0f, lpY, 68.0f, 9.0f, 3.0f, 3.0f, mode == 1 ? teal : amber);
            dc.FillRoundedRect(cx + 70.0f, by + tilt + 10.0f, 68.0f, 9.0f, 3.0f, 3.0f, cyan);

            // Reaction vessel sitting on left pan with animated CO2 bubbles
            dc.StrokeRoundedRect(lpX - 24.0f, lpY - 48.0f, 48.0f, 46.0f, 6.0f, 6.0f, cyan, 1.8f);
            dc.FillRoundedRect(lpX - 21.0f, lpY - 22.0f, 42.0f, 19.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#5538E2FF"));
            int bub = 0;
            while (bub < 4)
            {
                float maxRise = mode == 0 ? 74.0f : 36.0f;
                float bubY = lpY - 8.0f - ChemCoreClient.Wrap(c.AnimClock * 32.0f + (float)bub * 16.0f, maxRise);
                dc.StrokeEllipse(lpX - 12.0f + (float)bub * 8.0f, bubY, 3.2f, 3.2f, mode == 0 ? red : teal, 1.2f);
                bub = bub + 1;
            }
            if (mode == 1)
            {
                // Rigid airtight stopper
                dc.FillRoundedRect(lpX - 16.0f, lpY - 56.0f, 32.0f, 10.0f, 3.0f, 3.0f, teal);
            }
            else if (mode == 2)
            {
                // Inflating balloon + upward buoyancy force arrow
                float pulse = Math.Sinf(c.AnimClock * 2.2f) * 3.0f;
                dc.FillEllipse(lpX, lpY - 76.0f, 24.0f + pulse * 0.4f, 28.0f + pulse * 0.4f, ParseUtil.ParseColor("#88FFB65E"));
                dc.StrokeEllipse(lpX, lpY - 76.0f, 24.0f + pulse * 0.4f, 28.0f + pulse * 0.4f, amber, 1.4f);
                dc.DrawLine(lpX, lpY - 108.0f, lpX, lpY - 128.0f, amber, 2.2f);
                dc.DrawText("↑ F_浮", lpX - 20.0f, lpY - 144.0f, 48.0f, 16.0f, "Droid Sans Fallback", 11.0f, amber);
            }

            dc.DrawText("理论总质量：" + ChemCoreClient.Fmt1(initMass) + " g", 24.0f, 92.0f, 220.0f, 20.0f, "Droid Sans Fallback", 12.0f, cyan);
            dc.DrawText("天平示数：" + ChemCoreClient.Fmt1(curMass) + " g", 24.0f, 118.0f, 220.0f, 20.0f, "Droid Sans Fallback", 12.5f, mode == 1 ? teal : red);

            MicroLensOverlay.Render(dc, w * 0.48f, 90.0f, w * 0.49f, 234.0f, 3, c.MicroLensOn, "mass_rearrange", c.AnimClock, "原子账本：Na:2 C:1 O:3 H:2 Cl:2（反应前后严格相等）");
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "碳酸钠 + 盐酸 → 氯化钠 + 水 + 二氧化碳", "Na2CO3 + 2HCl == 2NaCl + H2O + CO2↑", mode == 1, mode == 0 ? "逸出 4.4 g CO2" : (mode == 2 ? "空气浮力偏差" : "严格守恒平衡"));
            return;
        }

        if (c.SubMode == 2)
        {
            // 4.3 Equation balancer with live tipping atom-count balance beam + GCD check
            int c0 = (int)Math.Clampf(c.ParamA > 0.5f ? c.ParamA : 4.0f, 1.0f, 8.0f);
            int c1 = (int)Math.Clampf(c.ParamB > 0.5f ? c.ParamB : 5.0f, 1.0f, 8.0f);
            int c2 = 2;
            int lhsAtoms = c0 + c1 * 2;
            int rhsAtoms = c2 * 2 + c2 * 5;
            bool atomsEq = (c0 == c2 * 2) && (c1 * 2 == c2 * 5);
            bool reduced = Gcd3(c0, c1, c2) == 1;
            bool balanced = atomsEq && reduced && !c.ToggleB;

            c.DrawBackdrop(dc, w, h, "4.3 化学方程式配平天平与下标防篡改台");
            dc.FillRoundedRect(34.0f, 90.0f, w - 68.0f, 232.0f, 12.0f, 12.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(34.0f, 90.0f, w - 68.0f, 232.0f, 12.0f, 12.0f, balanced ? teal : red, 1.6f);
            string eq = c0 + "P + " + c1 + "O2 ==(点燃)== " + c2 + "P2O5";
            dc.DrawText(eq, 56.0f, 110.0f, w - 112.0f, 34.0f, "Consolas", 22.0f, balanced ? teal : amber);

            // Live tipping atom balance scale
            float bx = w * 0.50f;
            float by = 224.0f;
            float tilt = Math.Clampf((float)(rhsAtoms - lhsAtoms) * 2.2f, -18.0f, 18.0f);
            dc.DrawLine(bx - 130.0f, by - tilt, bx + 130.0f, by + tilt, balanced ? teal : ink, 3.6f);
            dc.FillRoundedRect(bx - 10.0f, by, 20.0f, 44.0f, 4.0f, 4.0f, muted);
            dc.FillRoundedRect(bx - 166.0f, by - tilt - 34.0f, 116.0f, 28.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF183048"));
            dc.DrawText("左：P=" + c0 + "  O=" + (c1 * 2), bx - 160.0f, by - tilt - 28.0f, 104.0f, 18.0f, "Consolas", 11.5f, cyan, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.FillRoundedRect(bx + 50.0f, by + tilt - 34.0f, 116.0f, 28.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF183048"));
            dc.DrawText("右：P=" + (c2 * 2) + "  O=" + (c2 * 5), bx + 56.0f, by + tilt - 28.0f, 104.0f, 18.0f, "Consolas", 11.5f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);

            string msg = c.ToggleB ? "警报！严禁修改右下角下标配平（改下标会改变物质种类）！"
                : (balanced ? "配平通过 ✓！反应物含气体 O2，产物无气体不标 ↑" : "天平未平：调整 P 与 O2 前系数使左右各原子数严格相等");
            dc.DrawText(msg, 56.0f, 284.0f, w - 112.0f, 24.0f, "Droid Sans Fallback", 12.0f, c.ToggleB ? red : (balanced ? teal : cyan));
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "红磷 + 氧气 —点燃→ 五氧化二磷", eq, balanced, balanced ? "配平与条件规范" : "请调整前系数");
            return;
        }

        // 4.1 Animated Combustion conditions (80C beaker + copper sheet + flickering flames) & fixed ignition redline
        bool waterApplied = c.ToggleA;
        bool o2Underwater = c.ToggleB;
        float woodT = waterApplied ? 80.0f : 320.0f;
        float flick = Math.Sinf(c.AnimClock * 8.5f) * 3.0f;
        c.DrawBackdrop(dc, w, h, "4.1 燃烧三元条件与“固有着火点红线”对照台");

        // Left: 80C hot water beaker + copper sheet + white P / red P / underwater white P
        float lx = 28.0f;
        float lw = w * 0.45f;
        dc.FillRoundedRect(lx, 88.0f, lw, 236.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
        dc.StrokeRoundedRect(lx, 88.0f, lw, 236.0f, 10.0f, 10.0f, cyan, 1.2f);
        float bkx = lx + lw * 0.50f;
        dc.StrokeRoundedRect(bkx - 76.0f, 184.0f, 152.0f, 96.0f, 8.0f, 8.0f, cyan, 1.8f);
        dc.FillRoundedRect(bkx - 72.0f, 200.0f, 144.0f, 76.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#5538E2FF"));
        // Copper plate on top
        dc.FillRoundedRect(bkx - 92.0f, 174.0f, 184.0f, 10.0f, 3.0f, 3.0f, amber);
        // White P burning on copper left
        dc.FillEllipse(bkx - 46.0f, 168.0f, 9.0f, 6.0f, ink);
        dc.FillEllipse(bkx - 46.0f, 152.0f, 10.0f, 15.0f + flick * 0.5f, amber);
        dc.DrawText("白磷(40℃)\n燃烧!", bkx - 82.0f, 108.0f, 74.0f, 32.0f, "Droid Sans Fallback", 10.2f, amber, HorizontalAlignment.Center, VerticalAlignment.Top);
        // Red P unlit on copper right
        dc.FillEllipse(bkx + 46.0f, 168.0f, 9.0f, 6.0f, red);
        dc.DrawText("红磷(240℃)\n未达着火点", bkx + 8.0f, 118.0f, 82.0f, 32.0f, "Droid Sans Fallback", 10.2f, muted, HorizontalAlignment.Center, VerticalAlignment.Top);
        // Underwater white P + optional O2 tube
        dc.FillEllipse(bkx, 266.0f, 9.0f, 6.0f, ink);
        if (o2Underwater)
        {
            dc.DrawLine(bkx + 18.0f, 184.0f, bkx + 8.0f, 264.0f, teal, 2.5f);
            dc.FillEllipse(bkx, 252.0f, 11.0f, 14.0f + flick * 0.4f, amber);
            dc.DrawText("通 O2 立刻水下燃烧！", lx + 14.0f, 292.0f, lw - 28.0f, 22.0f, "Droid Sans Fallback", 11.5f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);
        }
        else
        {
            dc.DrawText("80℃ 水下白磷：温度够但缺氧不燃", lx + 14.0f, 292.0f, lw - 28.0f, 22.0f, "Droid Sans Fallback", 11.2f, muted, HorizontalAlignment.Center, VerticalAlignment.Top);
        }

        // Right: Fixed ignition point redline (250C) vs wood temperature + animated water drops
        float rx = lx + lw + 14.0f;
        float rw = w - rx - 20.0f;
        dc.FillRoundedRect(rx, 88.0f, rw, 236.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
        dc.StrokeRoundedRect(rx, 88.0f, rw, 236.0f, 10.0f, 10.0f, waterApplied ? cyan : amber, 1.2f);
        float barBot = 300.0f;
        float barH = 166.0f;
        float ignY = barBot - barH * (250.0f / 400.0f);
        float curY = barBot - barH * (woodT / 400.0f);
        dc.FillRoundedRect(rx + 36.0f, curY, 44.0f, barBot - curY, 4.0f, 4.0f, waterApplied ? cyan : amber);
        if (waterApplied)
        {
            int dr = 0;
            while (dr < 4)
            {
                float dy = 104.0f + ChemCoreClient.Wrap(c.AnimClock * 70.0f + (float)dr * 36.0f, curY - 104.0f);
                dc.FillEllipse(rx + 42.0f + (float)dr * 10.0f, dy, 3.0f, 5.5f, cyan);
                dr = dr + 1;
            }
        }
        dc.DrawLine(rx + 18.0f, ignY, rx + rw - 16.0f, ignY, red, 2.2f);
        dc.DrawText("固有着火点红线 = 250 ℃（永不降低！）", rx + 92.0f, ignY - 20.0f, rw - 104.0f, 20.0f, "Droid Sans Fallback", 11.2f, red);
        dc.DrawText("当前木温：" + ChemCoreClient.Fmt1(woodT) + " ℃", rx + 92.0f, curY - 4.0f, rw - 104.0f, 22.0f, "Droid Sans Fallback", 12.5f, waterApplied ? cyan : amber);
        dc.DrawText(waterApplied ? "浇水吸热降温至红线以下 → 灭火！" : "温度高于着火点红线 → 持续燃烧", rx + 92.0f, barBot - 36.0f, rw - 104.0f, 32.0f, "Droid Sans Fallback", 11.2f, waterApplied ? teal : ink);
        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "白磷 + 氧气 —点燃→ 五氧化二磷", "4P + 5O2 ==(点燃)== 2P2O5", true, waterApplied ? "降温至着火点以下" : "三条件同时满足");
    }
}
