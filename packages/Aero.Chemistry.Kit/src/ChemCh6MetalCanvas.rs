module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 6 (金属资源综合利用, G9B):
// 6.1 True Different-Radius Alloy Lattice Slip + CO Reduction Tube with Limewater & Tail Flame,
// 6.2 Metal Priority Displacement with LIVE parameter-driven MicroLens (fixes C-01!) + Fe+HCl Fe2+ Pale Green Contrast,
// 6.3 Realistic 3-Tube Rust Control Rack + Dense Al2O3 Film Cutaway.
public class ChemCh6MetalRenderer
{
    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFB86B14");
        uint teal = ParseUtil.ParseColor("#FF1A845C");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF68707A");
        uint silver = ParseUtil.ParseColor("#FF4D565F");
        uint panel = ParseUtil.ParseColor("#FFFEFDFB");

        if (c.SubMode == 1)
        {
            // 6.2 Hard Gate: Stepwise priority displacement + LIVE parameter-driven MicroLens (fixes C-01!) + Fe+HCl contrast
            bool feHclMode = c.ToggleA;
            float feMol = Math.Clampf(c.ParamA * 0.05f, 0.0f, 0.40f);
            float feForAg = feMol < 0.10f ? feMol : 0.10f;
            float agSolid = feForAg * 2.0f;
            float feAfterAg = feMol > 0.10f ? (feMol - 0.10f) : 0.0f;
            float cuSolid = feAfterAg < 0.20f ? feAfterAg : 0.20f;
            float feExcess = feAfterAg > 0.20f ? (feAfterAg - 0.20f) : 0.0f;

            c.DrawBackdrop(dc, w, h, feHclMode ? "6.2 ★ 铁 + 稀盐酸置换反证 · 一律生成浅绿色 Fe2+ (非黄色 Fe3+)" : "6.2 ★ 金属优先置换台 · 0.20 mol AgNO3 + 0.20 mol Cu(NO3)2 + Fe");
            float lx = 24.0f;
            float lw = w * 0.49f;
            dc.FillRoundedRect(lx, 86.0f, lw, 238.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(lx, 86.0f, lw, 238.0f, 10.0f, 10.0f, teal, 1.3f);

            if (feHclMode)
            {
                // Side-by-side Fe + HCl (pale green FeCl2 + H2 bubbles) vs Fe2O3 + HCl (yellow FeCl3) color contrast!
                ChemApparatusGfx.DrawBeaker(dc, lx + 28.0f, 128.0f, 84.0f, 114.0f, 0.66f, ParseUtil.ParseColor("#883FE09A"), teal);
                dc.FillRoundedRect(lx + 58.0f, 178.0f, 12.0f, 56.0f, 3.0f, 3.0f, muted);
                int hb = 0;
                while (hb < 4)
                {
                    float by = 228.0f - ChemCoreClient.Wrap(c.AnimClock * 38.0f + (float)hb * 18.0f, 64.0f);
                    dc.StrokeEllipse(lx + 52.0f + (float)hb * 9.0f, by, 3.2f, 3.2f, ink, 1.2f);
                    hb = hb + 1;
                }
                dc.DrawText("Fe + 2HCl\n浅绿 FeCl2 + H2↑", lx + 16.0f, 250.0f, 112.0f, 36.0f, "Droid Sans Fallback", 10.6f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);

                ChemApparatusGfx.DrawBeaker(dc, lx + 150.0f, 128.0f, 84.0f, 114.0f, 0.66f, ParseUtil.ParseColor("#99EAB308"), amber);
                dc.DrawText("对照：Fe2O3 + 6HCl\n复分解呈黄色 FeCl3", lx + 132.0f, 250.0f, 122.0f, 36.0f, "Droid Sans Fallback", 10.6f, amber, HorizontalAlignment.Center, VerticalAlignment.Top);
                dc.DrawText("核心辨析：铁单质参与置换一律生成 +2 价浅绿色亚铁盐；铁锈(Fe2O3)溶酸才得黄色 +3 价！", lx + 16.0f, 290.0f, lw - 32.0f, 30.0f, "Droid Sans Fallback", 10.6f, ink);
            }
            else
            {
                // Realistic reaction beaker transitioning smooth blue -> blue-green -> pale green (Fe2+)
                float bkx = lx + 16.0f;
                float bky = 128.0f;
                uint solCol = feMol < 0.11f ? ParseUtil.ParseColor("#882288EE")
                    : (feMol < 0.29f ? ParseUtil.ParseColor("#882BB8C8") : ParseUtil.ParseColor("#883FE09A"));
                ChemApparatusGfx.DrawBeaker(dc, bkx, bky, 86.0f, 126.0f, 0.72f, solCol, cyan);
                // Layered metallic precipitate deposits at bottom
                float depY = bky + 120.0f;
                if (agSolid > 0.005f) { float ah = 6.0f + agSolid * 58.0f; dc.FillRoundedRect(bkx + 6.0f, depY - ah, 74.0f, ah, 2.0f, 2.0f, silver); depY = depY - ah; }
                if (cuSolid > 0.005f) { float ch = 6.0f + cuSolid * 58.0f; dc.FillRoundedRect(bkx + 6.0f, depY - ch, 74.0f, ch, 2.0f, 2.0f, amber); depY = depY - ch; }
                if (feExcess > 0.005f) { float fh = 6.0f + feExcess * 58.0f; dc.FillRoundedRect(bkx + 6.0f, depY - fh, 74.0f, fh, 2.0f, 2.0f, muted); }

                float bx = bkx + 100.0f;
                float bwBar = lw - 130.0f;
                dc.DrawText("投入铁粉 n(Fe) = " + ChemCoreClient.Fmt2(feMol) + " mol", lx + 14.0f, 96.0f, lw - 28.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
                dc.FillRoundedRect(bx, 134.0f, 10.0f + agSolid * (bwBar * 2.1f), 22.0f, 4.0f, 4.0f, silver);
                dc.DrawText("滤渣 Ag: " + ChemCoreClient.Fmt2(agSolid) + " mol", bx + 6.0f, 137.0f, bwBar, 18.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF1F252B"));
                dc.FillRoundedRect(bx, 168.0f, 10.0f + cuSolid * (bwBar * 2.1f), 22.0f, 4.0f, 4.0f, amber);
                dc.DrawText("滤渣 Cu: " + ChemCoreClient.Fmt2(cuSolid) + " mol", bx + 6.0f, 171.0f, bwBar, 18.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF1F252B"));
                dc.FillRoundedRect(bx, 202.0f, 10.0f + feExcess * (bwBar * 2.1f), 22.0f, 4.0f, 4.0f, teal);
                dc.DrawText("过量 Fe: " + ChemCoreClient.Fmt2(feExcess) + " mol", bx + 6.0f, 205.0f, bwBar, 18.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF1F252B"));

                string filtMsg = feMol <= 0.005f ? "滤液：蓝色的 Cu(NO3)2 + AgNO3（尚未投铁粉）"
                    : (feMol <= 0.105f ? "阶段一(≤0.10)：只析 Ag！Cu2+ 未动，滤液呈蓝绿"
                    : (feMol <= 0.305f ? "阶段二(0.10–0.30)：Ag+ 已尽，正在析出 Cu"
                    : "阶段三(>0.30)：滤渣 Ag+Cu+Fe，滤液仅剩浅绿 Fe(NO3)2！"));
                dc.DrawText(filtMsg, lx + 14.0f, 272.0f, lw - 28.0f, 42.0f, "Droid Sans Fallback", 11.0f, teal);
            }

            // LIVE parameter-driven MicroLensOverlay passing actual feMol! (Fixes C-01!)
            MicroLensOverlay.RenderStateful(dc, lx + lw + 12.0f, 86.0f, w - lx - lw - 30.0f, 238.0f, 3, c.MicroLensOn, "metal_displace", c.AnimClock,
                feMol <= 0.105f ? "当前仅 Ag+ 还原为银，Cu2+ 保持蓝色未动 ✓" : "Ag+ 已耗尽，开始置换 Cu2+ → 紫红色 Cu", feMol, 0.0f);
            string eq6 = feHclMode ? "Fe + 2HCl == FeCl2(浅绿) + H2↑" : (feMol <= 0.105f ? "Fe + 2AgNO3 == Fe(NO3)2 + 2Ag" : "Fe + Cu(NO3)2 == Fe(NO3)2 + Cu");
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "金属置换规律", eq6, true, "距越远越先置换 · 铁呈 +2 价");
            return;
        }

        if (c.SubMode == 2)
        {
            // 6.3 Realistic 3-Tube Rust Control Rack + Al2O3 dense film badge
            int tube = c.ModeTag % 3;
            c.DrawBackdrop(dc, w, h, "6.3 铁生锈三管控制变量与铝致密氧化膜对照台");
            float cardW = (w - 88.0f) * 0.333f;
            int k = 0;
            while (k < 3)
            {
                float tx = 26.0f + (float)k * (cardW + 18.0f);
                bool rusted = (k == 2);
                dc.FillRoundedRect(tx, 88.0f, cardW, 236.0f, 10.0f, 10.0f, panel);
                dc.StrokeRoundedRect(tx, 88.0f, cardW, 236.0f, 10.0f, 10.0f, k == tube ? cyan : ParseUtil.ParseColor("#FFD0C8BA"), k == tube ? 2.2f : 1.2f);
                float tcx = tx + cardW * 0.50f;
                // Glass test tube with specular reflection & wooden rack bar
                dc.FillRoundedRect(tcx - 24.0f, 106.0f, 48.0f, 148.0f, 18.0f, 18.0f, ParseUtil.ParseColor("#1E64BEEB"));
                if (k == 0)
                {
                    dc.FillRoundedRect(tcx - 21.0f, 152.0f, 42.0f, 99.0f, 14.0f, 14.0f, ParseUtil.ParseColor("#5538E2FF"));
                    dc.FillRoundedRect(tcx - 21.0f, 140.0f, 42.0f, 12.0f, 2.0f, 2.0f, amber);
                    dc.DrawText("植物油封", tcx + 26.0f, 138.0f, 52.0f, 14.0f, "Droid Sans Fallback", 8.8f, amber);
                }
                else if (k == 1)
                {
                    dc.FillRoundedRect(tcx - 19.0f, 232.0f, 38.0f, 18.0f, 8.0f, 8.0f, ink);
                    dc.FillEllipse(tcx, 224.0f, 18.0f, 6.0f, ParseUtil.ParseColor("#AAFFFFFF"));
                    dc.DrawText("CaCl2", tcx + 26.0f, 232.0f, 44.0f, 14.0f, "Consolas", 8.8f, ink);
                }
                else
                {
                    dc.FillRoundedRect(tcx - 21.0f, 186.0f, 42.0f, 65.0f, 14.0f, 14.0f, ParseUtil.ParseColor("#6638E2FF"));
                }
                // Metallic nail + rust flaking halo right at water-air interface!
                dc.FillRoundedRect(tcx - 5.5f, 156.0f, 11.0f, 86.0f, 3.0f, 3.0f, rusted ? ParseUtil.ParseColor("#FF9E3B2B") : silver);
                if (rusted)
                {
                    float pulse = 2.0f + Math.Sinf(c.AnimClock * 3.0f) * 2.0f;
                    dc.FillEllipse(tcx, 186.0f, 14.0f + pulse * 0.4f, 9.0f, ParseUtil.ParseColor("#CCCD4A32"));
                    dc.FillEllipse(tcx + 5.0f, 178.0f, 6.0f, 5.0f, red);
                }
                dc.StrokeRoundedRect(tcx - 24.0f, 106.0f, 48.0f, 148.0f, 18.0f, 18.0f, cyan, 1.7f);
                dc.DrawLine(tcx - 17.0f, 118.0f, tcx - 17.0f, 236.0f, ParseUtil.ParseColor("#55FFFFFF"), 2.0f);

                string cap = k == 0 ? "1.仅水无氧(煮沸油封)\n铁钉光亮不生锈" : (k == 1 ? "2.仅干氧(CaCl2 干燥)\n铁钉光亮不生锈" : "3.水 + 空气共存\n水面交界疏松生锈!");
                dc.DrawText(cap, tx + 8.0f, 266.0f, cardW - 16.0f, 44.0f, "Droid Sans Fallback", 10.8f, rusted ? red : ink, HorizontalAlignment.Center, VerticalAlignment.Top);
                k = k + 1;
            }
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "铁生锈条件与铝防锈", "4Al + 3O2 == 2Al2O3(致密保护膜)  |  铁锈疏松须隔绝水氧", true, "防锈核心：隔绝水氧或制合金");
            return;
        }

        // 6.1 True Different-Radius Alloy Lattice + CO Reduction Combustion Tube + Bubbling Limewater + Blue Tail Flame!
        bool noPurge = c.ToggleB;
        c.DrawBackdrop(dc, w, h, "6.1 合金异径原子晶格阻滞滑移与 CO 还原赤铁矿台");
        dc.FillRoundedRect(26.0f, 86.0f, w - 52.0f, 102.0f, 10.0f, 10.0f, panel);
        dc.StrokeRoundedRect(26.0f, 86.0f, w - 52.0f, 102.0f, 10.0f, 10.0f, cyan, 1.2f);
        float slip = c.ToggleA ? (Math.Sinf(c.AnimClock * 2.5f) * 16.0f) : (Math.Sinf(c.AnimClock * 2.5f) * 1.6f);
        int ai = 0;
        while (ai < 7)
        {
            float ax = 56.0f + (float)ai * 25.0f;
            ChemApparatusGfx.DrawSphere3D(dc, ax + slip, 118.0f, 9.0f, cyan, ParseUtil.ParseColor("#2838E2FF"));
            ChemApparatusGfx.DrawSphere3D(dc, ax, 146.0f, 9.0f, cyan, ParseUtil.ParseColor("#2838E2FF"));
            if (!c.ToggleA && (ai == 1 || ai == 3 || ai == 5))
            {
                // Smaller amber carbon interstitial atoms visibly wedged between Fe rows blocking slip!
                ChemApparatusGfx.DrawSphere3D(dc, ax + 12.5f, 132.0f, 5.2f, amber, ParseUtil.ParseColor("#44FFB65E"));
            }
            ai = ai + 1;
        }
        dc.DrawText(c.ToggleA ? "纯铁：同径原子晶层整齐易滑移 → 硬度 45，熔点 1538 ℃" : "生铁/钢合金：小半径碳原子嵌入间隙阻滞晶层滑移 → 硬度 82(更硬！)，熔点 1200 ℃(更低！)", 246.0f, 112.0f, w - 294.0f, 54.0f, "Droid Sans Fallback", 12.0f, c.ToggleA ? ink : teal);

        // Bottom half: Retort stand + glass reduction tube + burner + cloudy limewater + blue CO tail flame
        dc.FillRoundedRect(26.0f, 198.0f, w - 52.0f, 126.0f, 10.0f, 10.0f, panel);
        dc.StrokeRoundedRect(26.0f, 198.0f, w - 52.0f, 126.0f, 10.0f, 10.0f, noPurge ? red : amber, 1.5f);
        ChemApparatusGfx.DrawArrow(dc, 36.0f, 236.0f, 80.0f, 236.0f, cyan, 2.2f);
        dc.DrawText("CO 进气", 34.0f, 214.0f, 52.0f, 15.0f, "Droid Sans Fallback", 9.5f, cyan);
        dc.FillRoundedRect(84.0f, 222.0f, 166.0f, 28.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#2268C2EE"));
        dc.StrokeRoundedRect(84.0f, 222.0f, 166.0f, 28.0f, 8.0f, 8.0f, ink, 1.7f);
        // Red-brown Fe2O3 reducing to black Fe powder
        float rProg = Math.Clampf(c.AnimClock * 0.16f, 0.0f, 1.0f);
        dc.FillRoundedRect(136.0f, 236.0f, 64.0f, 11.0f, 3.0f, 3.0f, noPurge ? red : (rProg > 0.5f ? ParseUtil.ParseColor("#FF3C444D") : ParseUtil.ParseColor("#FFB4432C")));
        ChemApparatusGfx.DrawFlame(dc, 168.0f, 294.0f, 0.92f, noPurge ? red : amber, ParseUtil.ParseColor("#FFFFF3B0"), c.AnimClock);
        // Delivery tube into bubbling milky limewater + blue tail-gas burning flame!
        dc.DrawLine(250.0f, 236.0f, 286.0f, 236.0f, cyan, 3.0f);
        dc.DrawLine(286.0f, 236.0f, 286.0f, 284.0f, cyan, 3.0f);
        dc.FillRoundedRect(272.0f, 260.0f, 30.0f, 44.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#AAEAF6FF"));
        dc.StrokeRoundedRect(270.0f, 248.0f, 34.0f, 58.0f, 8.0f, 8.0f, cyan, 1.4f);
        dc.DrawLine(298.0f, 254.0f, 332.0f, 254.0f, cyan, 2.8f);
        ChemApparatusGfx.DrawFlame(dc, 336.0f, 254.0f, 0.56f, cyan, ink, c.AnimClock);
        dc.DrawText("尾气点燃", 316.0f, 260.0f, 52.0f, 14.0f, "Droid Sans Fallback", 8.8f, cyan);
        dc.DrawText(noPurge ? "危险红警！未先通 CO 排尽空气直接加热引发混合气爆炸！" : "先通 CO 排空 → 高温红棕变黑、石灰水变浑浊 → 先停热冷透再停 CO，尾气点燃防毒 ✓", 374.0f, 214.0f, w - 416.0f, 90.0f, "Droid Sans Fallback", 11.6f, noPurge ? red : teal);

        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "氧化铁 + 一氧化碳 —高温→ 铁 + 二氧化碳", "Fe2O3 + 3CO ==(高温)== 2Fe + 3CO2", !noPurge, noPurge ? "防爆安全红警" : "CO 早出晚归");
    }
}
