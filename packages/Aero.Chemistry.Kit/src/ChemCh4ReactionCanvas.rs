module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 4 (认识化学反应, Stage 3 — Balanced Equations & Conservation):
// 4.1 80C Copper-Sheet Combustion & Fixed 250C Ignition Redline,
// 4.2 Beam Balance Mass Conservation (3 scenarios: Na2CO3+HCl / Fe+CuSO4 / Mg burn × 3 vessels + Balloon Buoyancy),
// 4.3 4-Reaction Per-Element Balance Bars & Subscript Guard (fixes C-04 total-atom bug!).
public class ChemCh4ReactionRenderer
{
    private static int Gcd2(int a, int b)
    {
        int x = a < 0 ? -a : a;
        int y = b < 0 ? -b : b;
        while (y > 0) { int t = x % y; x = y; y = t; }
        return x > 0 ? x : 1;
    }

    private static void DrawElementCompareBar(DrawingContext dc, float x, float y, float w, string elem, int lhs, int rhs)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFB86B14");
        uint teal = ParseUtil.ParseColor("#FF1A845C");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        bool eq = (lhs == rhs);
        dc.FillRoundedRect(x, y, w, 28.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF14283D"));
        dc.StrokeRoundedRect(x, y, w, 28.0f, 6.0f, 6.0f, eq ? teal : red, 1.3f);
        dc.DrawText(elem + " 原子", x + 10.0f, y + 6.0f, 64.0f, 16.0f, "Droid Sans Fallback", 11.2f, eq ? teal : amber);
        float maxBar = (w - 196.0f) * 0.50f;
        float lw = Math.Clampf((float)lhs / 12.0f * maxBar, 8.0f, maxBar);
        float rw = Math.Clampf((float)rhs / 12.0f * maxBar, 8.0f, maxBar);
        float midX = x + 80.0f + maxBar + 26.0f;
        dc.FillRoundedRect(midX - 18.0f - lw, y + 7.0f, lw, 14.0f, 3.0f, 3.0f, cyan);
        dc.FillRoundedRect(midX + 18.0f, y + 7.0f, rw, 14.0f, 3.0f, 3.0f, amber);
        dc.DrawText("" + lhs, midX - 18.0f, y + 6.0f, 18.0f, 16.0f, "Consolas", 11.0f, cyan, HorizontalAlignment.Center, VerticalAlignment.Center);
        dc.DrawText(eq ? "=" : "≠", midX - 4.0f, y + 6.0f, 8.0f, 16.0f, "Droid Sans Fallback", 12.0f, eq ? teal : red, HorizontalAlignment.Center, VerticalAlignment.Center);
        dc.DrawText("" + rhs, midX + 2.0f, y + 6.0f, 18.0f, 16.0f, "Consolas", 11.0f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);
        dc.DrawText(eq ? "已平 ✓" : "未平 ✗", x + w - 58.0f, y + 6.0f, 50.0f, 16.0f, "Droid Sans Fallback", 10.5f, eq ? teal : red, HorizontalAlignment.Right, VerticalAlignment.Center);
    }

    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFB86B14");
        uint teal = ParseUtil.ParseColor("#FF1A845C");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF68707A");
        uint panel = ParseUtil.ParseColor("#FFFEFDFB");

        if (c.SubMode == 1)
        {
            // 4.2 Hard Gate: Realistic Beam Balance × 3 Scenarios (Na2CO3+HCl / Fe+CuSO4 / Mg) × 3 Vessels (open/rigid/balloon)
            int mode = c.ModeTag % 3; // 0=open, 1=closed_rigid, 2=closed_balloon
            bool altScenario = c.ToggleA;
            float initMass = altScenario ? (mode == 2 ? 2.4f : 185.0f) : 230.6f;
            float curMass = altScenario ? (mode == 2 ? 4.0f : 185.0f) : (mode == 0 ? 226.2f : (mode == 2 ? 227.7f : 230.6f));
            float tilt = Math.Clampf((initMass - curMass) * 2.4f, -14.0f, 14.0f);

            string title = altScenario ? (mode == 2 ? "4.2 ★ 质量守恒 · 镁条燃烧结合氧气示数增大" : "4.2 ★ 质量守恒 · 铁钉 + CuSO4 (无气体直接平衡)")
                : (mode == 0 ? "4.2 ★ 质量守恒 · 敞口烧杯气体逸出失衡" : (mode == 1 ? "4.2 ★ 质量守恒 · 密闭刚性瓶严格平衡" : "4.2 ★ 质量守恒 · 气球膨胀空气浮力误差"));
            c.DrawBackdrop(dc, w, h, title);

            // Realistic beam balance with pointer needle, hanging pan chains & conical flask / beaker
            float cx = w * 0.25f;
            float by = 248.0f;
            dc.FillRoundedRect(cx - 56.0f, by + 58.0f, 112.0f, 12.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF253A4E"));
            dc.FillRoundedRect(cx - 9.0f, by, 18.0f, 60.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF607D94"));
            dc.DrawLine(cx - 102.0f, by - tilt, cx + 102.0f, by + tilt, ink, 4.2f);
            // Central balance pointer needle
            dc.DrawLine(cx, by + 4.0f, cx - tilt * 1.4f, by + 36.0f, Math.Absf(tilt) < 0.2f ? teal : red, 2.2f);

            float lpX = cx - 102.0f;
            float lpY = by - tilt + 20.0f;
            float rpX = cx + 102.0f;
            float rpY = by + tilt + 20.0f;
            dc.DrawLine(lpX, by - tilt, lpX - 28.0f, lpY, muted, 1.2f);
            dc.DrawLine(lpX, by - tilt, lpX + 28.0f, lpY, muted, 1.2f);
            dc.FillRoundedRect(lpX - 36.0f, lpY, 72.0f, 8.0f, 3.0f, 3.0f, Math.Absf(tilt) < 0.2f ? teal : amber);
            dc.DrawLine(rpX, by + tilt, rpX - 28.0f, rpY, muted, 1.2f);
            dc.DrawLine(rpX, by + tilt, rpX + 28.0f, rpY, muted, 1.2f);
            dc.FillRoundedRect(rpX - 36.0f, rpY, 72.0f, 8.0f, 3.0f, 3.0f, cyan);
            // Brass counterweights on right pan
            dc.FillRoundedRect(rpX - 18.0f, rpY - 24.0f, 20.0f, 24.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFD4A046"));
            dc.FillRoundedRect(rpX + 5.0f, rpY - 16.0f, 14.0f, 16.0f, 2.0f, 2.0f, ParseUtil.ParseColor("#FFB88432"));

            // Reaction vessel on left pan
            if (altScenario && mode != 2)
            {
                // Fe + CuSO4 blue->pale green beaker with iron nail
                ChemApparatusGfx.DrawBeaker(dc, lpX - 25.0f, lpY - 56.0f, 50.0f, 54.0f, 0.62f, ParseUtil.ParseColor("#773FE09A"), cyan);
                dc.DrawLine(lpX - 10.0f, lpY - 42.0f, lpX + 10.0f, lpY - 8.0f, ParseUtil.ParseColor("#FFD97746"), 4.0f);
            }
            else if (altScenario && mode == 2)
            {
                // Burning Mg ribbon gaining O2 mass on asbestos mat
                dc.FillRoundedRect(lpX - 26.0f, lpY - 10.0f, 52.0f, 10.0f, 2.0f, 2.0f, muted);
                dc.FillEllipse(lpX, lpY - 20.0f, 14.0f + Math.Sinf(c.AnimClock * 8.0f) * 3.0f, 14.0f, ink);
                dc.DrawText("+ 1.6g O2", lpX - 28.0f, lpY - 52.0f, 64.0f, 15.0f, "Consolas", 10.0f, amber);
            }
            else
            {
                // Na2CO3 + HCl conical flask
                ChemApparatusGfx.DrawConicalFlask(dc, lpX, lpY - 62.0f, 54.0f, 60.0f, 0.44f, ParseUtil.ParseColor("#6638E2FF"), cyan);
                int bub = 0;
                while (bub < 4)
                {
                    float maxRise = mode == 0 ? 74.0f : 38.0f;
                    float bubY = lpY - 12.0f - ChemCoreClient.Wrap(c.AnimClock * 32.0f + (float)bub * 16.0f, maxRise);
                    dc.StrokeEllipse(lpX - 10.0f + (float)bub * 7.0f, bubY, 3.0f, 3.0f, mode == 0 ? red : teal, 1.2f);
                    bub = bub + 1;
                }
                if (mode == 1)
                {
                    dc.FillRoundedRect(lpX - 10.0f, lpY - 68.0f, 20.0f, 10.0f, 2.0f, 2.0f, teal);
                }
                else if (mode == 2)
                {
                    float pulse = Math.Sinf(c.AnimClock * 2.2f) * 3.0f;
                    dc.FillEllipse(lpX, lpY - 88.0f, 24.0f + pulse * 0.4f, 28.0f + pulse * 0.4f, ParseUtil.ParseColor("#77FFB65E"));
                    dc.StrokeEllipse(lpX, lpY - 88.0f, 24.0f + pulse * 0.4f, 28.0f + pulse * 0.4f, amber, 1.5f);
                    ChemApparatusGfx.DrawArrow(dc, lpX, lpY - 118.0f, lpX, lpY - 144.0f, amber, 2.4f);
                    dc.DrawText("F_浮 (空气浮力)", lpX - 42.0f, lpY - 160.0f, 92.0f, 15.0f, "Droid Sans Fallback", 9.8f, amber, HorizontalAlignment.Center, VerticalAlignment.Top);
                }
            }

            dc.DrawText("反应前总质量：" + ChemCoreClient.Fmt1(initMass) + " g", 24.0f, 88.0f, 220.0f, 20.0f, "Droid Sans Fallback", 11.8f, cyan);
            dc.DrawText("天平当前示数：" + ChemCoreClient.Fmt1(curMass) + " g", 24.0f, 112.0f, 220.0f, 20.0f, "Droid Sans Fallback", 12.2f, Math.Absf(tilt) < 0.2f ? teal : red);

            MicroLensOverlay.Render(dc, w * 0.48f, 88.0f, w * 0.49f, 236.0f, 3, c.MicroLensOn, "mass_rearrange", c.AnimClock,
                altScenario ? "质量守恒定律仅适用于化学变化（冰化水不适用）" : "原子账本：Na:2 C:1 O:3 H:2 Cl:2（反应前后严格相等）");
            string symEq = altScenario ? (mode == 2 ? "2Mg + O2 ==(点燃)== 2MgO" : "Fe + CuSO4 == FeSO4 + Cu") : "Na2CO3 + 2HCl == 2NaCl + H2O + CO2↑";
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "化学反应质量守恒", symEq, Math.Absf(tilt) < 0.2f,
                altScenario ? (mode == 2 ? "结合空气中 1.6g O2" : "无气体严格平衡") : (mode == 0 ? "逸出 4.4 g CO2" : (mode == 2 ? "空气浮力偏差" : "严格守恒平衡")));
            return;
        }

        if (c.SubMode == 2)
        {
            // 4.3 4-Reaction Per-Element Balance Bars & Subscript Guard (fixes C-04 total-atom bug!)
            int eqIdx = c.ModeTag % 4; // 0: P+O2->2P2O5, 1: H2O->H2+O2, 2: Fe+O2->Fe3O4, 3: CaCO3+HCl->CaCl2+H2O+CO2
            int c0 = (int)Math.Clampf(c.ParamA > 0.5f ? c.ParamA : 1.0f, 1.0f, 8.0f);
            int c1 = (int)Math.Clampf(c.ParamB > 0.5f ? c.ParamB : 1.0f, 1.0f, 8.0f);

            string eqStr = "";
            string e1Name = ""; int e1L = 0; int e1R = 0;
            string e2Name = ""; int e2L = 0; int e2R = 0;
            string arrowTip = "";
            bool reduced = true;

            if (eqIdx == 0)
            {
                eqStr = c0 + "P + " + c1 + "O2 ==(点燃)== 2P2O5";
                e1Name = "P"; e1L = c0; e1R = 4;
                e2Name = "O"; e2L = c1 * 2; e2R = 10;
                reduced = Gcd2(Gcd2(c0, c1), 2) == 1;
                arrowTip = "反应物已有气体 O2，产物无气体不标 ↑";
            }
            else if (eqIdx == 1)
            {
                eqStr = c0 + "H2O ==(通电)== " + c1 + "H2↑ + 1O2↑";
                e1Name = "H"; e1L = c0 * 2; e1R = c1 * 2;
                e2Name = "O"; e2L = c0; e2R = 2;
                reduced = Gcd2(Gcd2(c0, c1), 1) == 1;
                arrowTip = "反应物无气体而生成气体，H2 与 O2 均标 ↑";
            }
            else if (eqIdx == 2)
            {
                eqStr = c0 + "Fe + " + c1 + "O2 ==(点燃)== 1Fe3O4";
                e1Name = "Fe"; e1L = c0; e1R = 3;
                e2Name = "O"; e2L = c1 * 2; e2R = 4;
                reduced = Gcd2(Gcd2(c0, c1), 1) == 1;
                arrowTip = "客观事实：铁在纯氧燃烧生成 Fe3O4（非 FeO）";
            }
            else
            {
                eqStr = c0 + "CaCO3 + " + c1 + "HCl == 1CaCl2 + 1H2O + 1CO2↑";
                e1Name = "Ca/C"; e1L = c0; e1R = 1;
                e2Name = "H/Cl"; e2L = c1; e2R = 2;
                reduced = Gcd2(Gcd2(c0, c1), 1) == 1;
                arrowTip = "反应物无气体而生成 CO2 气体，须标 ↑";
            }
            bool atomsEq = (e1L == e1R) && (e2L == e2R);
            bool balanced = atomsEq && reduced && !c.ToggleB;

            c.DrawBackdrop(dc, w, h, "4.3 化学方程式分元素配平天平与下标防篡改台");
            dc.FillRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, panel);
            dc.StrokeRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, balanced ? teal : red, 1.6f);
            dc.DrawText(eqStr, 48.0f, 108.0f, w - 96.0f, 34.0f, "Consolas", 20.0f, balanced ? teal : amber);

            // Per-element balance bars (guarantees students must balance EACH element independently!)
            DrawElementCompareBar(dc, 48.0f, 160.0f, w - 96.0f, e1Name, e1L, e1R);
            DrawElementCompareBar(dc, 48.0f, 200.0f, w - 96.0f, e2Name, e2L, e2R);

            string msg = c.ToggleB ? "红警！严禁修改化学式右下角下标配平（改下标会改变物质身份）！"
                : (balanced ? "配平通过 ✓！" + arrowTip : "逐元素核对：请调左侧化学式前系数，使每一种元素左右原子数分别相等！");
            dc.DrawText(msg, 48.0f, 250.0f, w - 96.0f, 44.0f, "Droid Sans Fallback", 12.0f, c.ToggleB ? red : (balanced ? teal : cyan));
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "化学方程式配平", eqStr, balanced, balanced ? "每类原子均守恒 ✓" : "请调前系数配平");
            return;
        }

        // 4.1 80C Hot-Water Beaker + Copper Sheet + White/Red P + Underwater O2 Tube + Glass Thermometer & Fixed 250C Redline
        bool waterApplied = c.ToggleA;
        bool o2Underwater = c.ToggleB;
        float woodT = waterApplied ? 80.0f : 320.0f;
        c.DrawBackdrop(dc, w, h, "4.1 燃烧三元条件与“固有着火点红线”对照台");

        float lx = 26.0f;
        float lw = w * 0.47f;
        dc.FillRoundedRect(lx, 88.0f, lw, 236.0f, 10.0f, 10.0f, panel);
        dc.StrokeRoundedRect(lx, 88.0f, lw, 236.0f, 10.0f, 10.0f, cyan, 1.2f);
        float bkx = lx + lw * 0.50f;
        // 80C hot water beaker
        ChemApparatusGfx.DrawBeaker(dc, bkx - 74.0f, 184.0f, 148.0f, 96.0f, 0.78f, ParseUtil.ParseColor("#6638E2FF"), cyan);
        // Copper plate bridging top rim
        dc.FillRoundedRect(bkx - 90.0f, 174.0f, 180.0f, 9.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFD97746"));
        dc.StrokeRoundedRect(bkx - 90.0f, 174.0f, 180.0f, 9.0f, 3.0f, 3.0f, amber, 1.0f);
        // White P burning on copper left with rising white smoke
        dc.FillEllipse(bkx - 46.0f, 169.0f, 9.0f, 5.5f, ink);
        ChemApparatusGfx.DrawFlame(dc, bkx - 46.0f, 169.0f, 0.72f, amber, ParseUtil.ParseColor("#FFFFF3B0"), c.AnimClock);
        int wp = 0;
        while (wp < 3)
        {
            float sy = 144.0f - ChemCoreClient.Wrap(c.AnimClock * 18.0f + (float)wp * 14.0f, 34.0f);
            dc.FillEllipse(bkx - 46.0f + Math.Sinf(c.AnimClock * 2.5f + (float)wp) * 10.0f, sy, 9.0f, 6.0f, ParseUtil.ParseColor("#55EAF6FF"));
            wp = wp + 1;
        }
        dc.DrawText("白磷(40℃)\n燃烧!", bkx - 84.0f, 98.0f, 76.0f, 30.0f, "Droid Sans Fallback", 10.0f, amber, HorizontalAlignment.Center, VerticalAlignment.Top);
        // Red P unlit on copper right
        dc.FillEllipse(bkx + 46.0f, 169.0f, 9.0f, 5.5f, red);
        dc.DrawText("红磷(240℃)\n未达着火点", bkx + 6.0f, 114.0f, 84.0f, 30.0f, "Droid Sans Fallback", 10.0f, muted, HorizontalAlignment.Center, VerticalAlignment.Top);
        // Underwater white P + optional O2 tube with bubbles
        dc.FillEllipse(bkx, 268.0f, 9.0f, 5.5f, ink);
        if (o2Underwater)
        {
            dc.DrawLine(bkx + 22.0f, 174.0f, bkx + 8.0f, 266.0f, teal, 2.8f);
            ChemApparatusGfx.DrawFlame(dc, bkx, 266.0f, 0.70f, amber, cyan, c.AnimClock);
            float obY = 258.0f - ChemCoreClient.Wrap(c.AnimClock * 36.0f, 52.0f);
            dc.StrokeEllipse(bkx + 12.0f, obY, 3.2f, 3.2f, teal, 1.2f);
            dc.DrawText("通入 O2 立刻水下燃烧！验证氧气条件 ✓", lx + 10.0f, 294.0f, lw - 20.0f, 20.0f, "Droid Sans Fallback", 11.2f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);
        }
        else
        {
            dc.DrawText("80℃ 水下白磷：温度达标但隔绝氧气不燃", lx + 10.0f, 294.0f, lw - 20.0f, 20.0f, "Droid Sans Fallback", 11.0f, muted, HorizontalAlignment.Center, VerticalAlignment.Top);
        }

        // Right: Glass thermometer & locked crimson 250C ignition redline + water drops
        float rx = lx + lw + 12.0f;
        float rw = w - rx - 20.0f;
        dc.FillRoundedRect(rx, 88.0f, rw, 236.0f, 10.0f, 10.0f, panel);
        dc.StrokeRoundedRect(rx, 88.0f, rw, 236.0f, 10.0f, 10.0f, waterApplied ? cyan : amber, 1.2f);
        float barBot = 296.0f;
        float barH = 166.0f;
        float ignY = barBot - barH * (250.0f / 400.0f);
        float curY = barBot - barH * (woodT / 400.0f);
        // Thermometer tube + bulb
        dc.StrokeRoundedRect(rx + 42.0f, 118.0f, 24.0f, 178.0f, 12.0f, 12.0f, ink, 1.5f);
        dc.FillRoundedRect(rx + 47.0f, curY, 14.0f, barBot - curY, 6.0f, 6.0f, waterApplied ? cyan : amber);
        dc.FillEllipse(rx + 54.0f, barBot + 2.0f, 14.0f, 14.0f, waterApplied ? cyan : amber);
        if (waterApplied)
        {
            int dr = 0;
            while (dr < 5)
            {
                float dy = 100.0f + ChemCoreClient.Wrap(c.AnimClock * 74.0f + (float)dr * 34.0f, curY - 100.0f);
                dc.FillEllipse(rx + 26.0f + (float)dr * 13.0f, dy, 2.8f, 5.2f, cyan);
                dr = dr + 1;
            }
        }
        ChemApparatusGfx.DrawDashedLine(dc, rx + 16.0f, ignY, rx + rw - 14.0f, ignY, red, 2.2f);
        dc.DrawText("固有着火点红线 = 250 ℃ (锁死不动!)", rx + 82.0f, ignY - 20.0f, rw - 94.0f, 20.0f, "Droid Sans Fallback", 10.8f, red);
        dc.DrawText("当前木温：" + ChemCoreClient.Fmt1(woodT) + " ℃", rx + 82.0f, curY - 6.0f, rw - 94.0f, 22.0f, "Droid Sans Fallback", 12.5f, waterApplied ? cyan : amber);
        dc.DrawText(waterApplied ? "浇水吸热降温至红线以下 → 灭火！\n（绝不能说“降低了着火点”）" : "温度高于着火点红线 → 持续燃烧", rx + 82.0f, barBot - 44.0f, rw - 94.0f, 44.0f, "Droid Sans Fallback", 11.0f, waterApplied ? teal : ink);
        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "白磷 + 氧气 —点燃→ 五氧化二磷", "4P + 5O2 ==(点燃)== 2P2O5", true, waterApplied ? "降温至着火点以下" : "三条件同时满足");
    }
}
