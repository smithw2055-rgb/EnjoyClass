module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 6 (金属资源综合利用, G9B): 6.1 Alloy & CO Smelting, 6.2 Metal Priority Displacement (Hard Gate), 6.3 Rust Control Tubes.
public class ChemCh6MetalRenderer
{
    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");
        uint silver = ParseUtil.ParseColor("#FFD8E6F2");

        if (c.SubMode == 1)
        {
            // 6.2 Hard Gate: Animated reaction beaker + stepwise priority displacement (0.2 AgNO3 + 0.2 Cu(NO3)2 + Fe)
            float feMol = Math.Clampf(c.ParamA * 0.05f, 0.0f, 0.40f);
            float feForAg = feMol < 0.10f ? feMol : 0.10f;
            float agSolid = feForAg * 2.0f;
            float feAfterAg = feMol > 0.10f ? (feMol - 0.10f) : 0.0f;
            float cuSolid = feAfterAg < 0.20f ? feAfterAg : 0.20f;
            float feExcess = feAfterAg > 0.20f ? (feAfterAg - 0.20f) : 0.0f;

            c.DrawBackdrop(dc, w, h, "6.2 ★ 金属优先置换台 · 0.20 mol AgNO3 + 0.20 mol Cu(NO3)2 + Fe");
            float lx = 26.0f;
            float lw = w * 0.48f;
            dc.FillRoundedRect(lx, 88.0f, lw, 236.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(lx, 88.0f, lw, 236.0f, 10.0f, 10.0f, teal, 1.3f);

            // Animated reaction beaker whose color transitions: Deep Blue (Cu2+) -> Blue-Green -> Pale Green (Fe2+)
            float bkx = lx + 18.0f;
            float bky = 128.0f;
            uint solCol = feMol < 0.11f ? ParseUtil.ParseColor("#882288EE")
                : (feMol < 0.29f ? ParseUtil.ParseColor("#882BB8C8") : ParseUtil.ParseColor("#883FE09A"));
            dc.StrokeRoundedRect(bkx, bky, 86.0f, 128.0f, 8.0f, 8.0f, cyan, 1.8f);
            dc.FillRoundedRect(bkx + 3.0f, bky + 32.0f, 80.0f, 92.0f, 4.0f, 4.0f, solCol);
            // Layered precipitate deposits at bottom (Ag silver, Cu amber, excess Fe dark)
            float depY = bky + 122.0f;
            if (agSolid > 0.005f) { float ah = 6.0f + agSolid * 60.0f; dc.FillRoundedRect(bkx + 5.0f, depY - ah, 76.0f, ah, 2.0f, 2.0f, silver); depY = depY - ah; }
            if (cuSolid > 0.005f) { float ch = 6.0f + cuSolid * 60.0f; dc.FillRoundedRect(bkx + 5.0f, depY - ch, 76.0f, ch, 2.0f, 2.0f, amber); depY = depY - ch; }
            if (feExcess > 0.005f) { float fh = 6.0f + feExcess * 60.0f; dc.FillRoundedRect(bkx + 5.0f, depY - fh, 76.0f, fh, 2.0f, 2.0f, muted); }

            // Right quantitative bars inside left card
            float bx = bkx + 102.0f;
            float bwBar = lw - 134.0f;
            dc.DrawText("投入铁粉 n(Fe) = " + ChemCoreClient.Fmt2(feMol) + " mol", lx + 16.0f, 98.0f, lw - 32.0f, 20.0f, "Droid Sans Fallback", 12.5f, cyan);
            dc.FillRoundedRect(bx, 134.0f, 10.0f + agSolid * (bwBar * 2.2f), 22.0f, 4.0f, 4.0f, silver);
            dc.DrawText("滤渣 Ag: " + ChemCoreClient.Fmt2(agSolid) + " mol", bx + 6.0f, 137.0f, bwBar, 18.0f, "Droid Sans Fallback", 10.8f, ParseUtil.ParseColor("#FF081420"));
            dc.FillRoundedRect(bx, 168.0f, 10.0f + cuSolid * (bwBar * 2.2f), 22.0f, 4.0f, 4.0f, amber);
            dc.DrawText("滤渣 Cu: " + ChemCoreClient.Fmt2(cuSolid) + " mol", bx + 6.0f, 171.0f, bwBar, 18.0f, "Droid Sans Fallback", 10.8f, ParseUtil.ParseColor("#FF081420"));
            dc.FillRoundedRect(bx, 202.0f, 10.0f + feExcess * (bwBar * 2.2f), 22.0f, 4.0f, 4.0f, teal);
            dc.DrawText("过量 Fe: " + ChemCoreClient.Fmt2(feExcess) + " mol", bx + 6.0f, 205.0f, bwBar, 18.0f, "Droid Sans Fallback", 10.8f, ParseUtil.ParseColor("#FF081420"));

            string filtMsg = feMol <= 0.005f ? "滤液：蓝色的 Cu(NO3)2 + AgNO3（尚未投入铁粉）"
                : (feMol < 0.10f ? "滤液：蓝绿色（Ag+ 未尽、Cu2+ 未动、已生 Fe2+）"
                : (feMol < 0.30f ? "滤液：蓝渐褪浅绿（Ag+ 耗尽，正在置换 Cu2+）"
                : "滤液：纯浅绿色 Fe(NO3)2（绝非黄色 Fe3+！）"));
            dc.DrawText(filtMsg, lx + 16.0f, 272.0f, lw - 32.0f, 36.0f, "Droid Sans Fallback", 11.2f, teal);

            MicroLensOverlay.Render(dc, lx + lw + 12.0f, 88.0f, w - lx - lw - 32.0f, 236.0f, 3, c.MicroLensOn, "metal_displace", c.AnimClock, "优先顺序：Fe 先换 Ag+ (0–0.10)，再换 Cu2+ (0.10–0.30)");
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "铁置换银与铜", feMol <= 0.10f ? "Fe + 2AgNO3 == Fe(NO3)2 + 2Ag" : "Fe + Cu(NO3)2 == Fe(NO3)2 + Cu", true, "铁置换一律生成 +2 价亚铁盐");
            return;
        }

        if (c.SubMode == 2)
        {
            // 6.3 Animated 3-tube rust control rack with meniscus, oil seal, CaCl2 granules, and growing rust ring
            int tube = c.ModeTag % 3;
            c.DrawBackdrop(dc, w, h, "6.3 铁生锈三管控制变量与铝致密氧化膜对照台");
            float cardW = (w - 92.0f) * 0.333f;
            int k = 0;
            while (k < 3)
            {
                float tx = 28.0f + (float)k * (cardW + 18.0f);
                bool rusted = (k == 2);
                dc.FillRoundedRect(tx, 90.0f, cardW, 234.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
                dc.StrokeRoundedRect(tx, 90.0f, cardW, 234.0f, 10.0f, 10.0f, k == tube ? cyan : ParseUtil.ParseColor("#FF355470"), k == tube ? 2.2f : 1.2f);
                float tcx = tx + cardW * 0.50f;
                // Glass test tube
                dc.StrokeRoundedRect(tcx - 24.0f, 108.0f, 48.0f, 146.0f, 12.0f, 12.0f, cyan, 1.6f);
                if (k == 0)
                {
                    // Boiled water + amber oil seal layer
                    dc.FillRoundedRect(tcx - 21.0f, 152.0f, 42.0f, 98.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#5538E2FF"));
                    dc.FillRoundedRect(tcx - 21.0f, 142.0f, 42.0f, 10.0f, 2.0f, 2.0f, amber);
                }
                else if (k == 1)
                {
                    // White CaCl2 drying agent granules at bottom
                    dc.FillRoundedRect(tcx - 20.0f, 232.0f, 40.0f, 18.0f, 4.0f, 4.0f, ink);
                }
                else
                {
                    // Half water + air interface
                    dc.FillRoundedRect(tcx - 21.0f, 186.0f, 42.0f, 64.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#6638E2FF"));
                }
                // Iron nail
                dc.FillRoundedRect(tcx - 6.0f, 156.0f, 12.0f, 88.0f, 3.0f, 3.0f, rusted ? red : muted);
                if (rusted)
                {
                    float pulse = 2.0f + Math.Sinf(c.AnimClock * 3.0f) * 2.0f;
                    dc.FillEllipse(tcx, 186.0f, 12.0f + pulse * 0.4f, 8.0f, red);
                }
                string cap = k == 0 ? "1.仅水无氧(油封)\n铁钉光亮不生锈" : (k == 1 ? "2.仅干氧(CaCl2)\n铁钉光亮不生锈" : "3.水+空气共存\n水面交界严重生锈!");
                dc.DrawText(cap, tx + 8.0f, 266.0f, cardW - 16.0f, 44.0f, "Droid Sans Fallback", 11.0f, rusted ? red : ink, HorizontalAlignment.Center, VerticalAlignment.Top);
                k = k + 1;
            }
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "铁生锈条件与铝防锈", "4Al + 3O2 == 2Al2O3(致密保护膜)  |  铁生锈须水+O2 共存", true, "防锈核心：隔绝水氧或制合金");
            return;
        }

        // 6.1 Animated Alloy lattice slip comparison + CO reduction glass tube & tail-gas burner
        bool noPurge = c.ToggleB;
        c.DrawBackdrop(dc, w, h, "6.1 合金性能对比与 CO 还原赤铁矿（先通后停）台");
        // Top half: Pure metal vs Alloy lattice visual
        dc.FillRoundedRect(28.0f, 88.0f, w - 56.0f, 102.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
        dc.StrokeRoundedRect(28.0f, 88.0f, w - 56.0f, 102.0f, 10.0f, 10.0f, cyan, 1.2f);
        float slip = c.ToggleA ? (Math.Sinf(c.AnimClock * 2.5f) * 14.0f) : (Math.Sinf(c.AnimClock * 2.5f) * 2.0f);
        int ai = 0;
        while (ai < 7)
        {
            float ax = 58.0f + (float)ai * 24.0f;
            dc.FillEllipse(ax + slip, 118.0f, 8.0f, 8.0f, cyan);
            dc.FillEllipse(ax, 142.0f, 8.0f, 8.0f, (!c.ToggleA && (ai == 2 || ai == 5)) ? amber : cyan);
            ai = ai + 1;
        }
        dc.DrawText(c.ToggleA ? "纯铁：同径原子晶层整齐易滑移 → 硬度 45，熔点 1538 ℃" : "生铁/钢合金：异径碳原子阻滞滑移 → 硬度 82(更硬！)，熔点 1200 ℃(更低！)", 246.0f, 112.0f, w - 294.0f, 52.0f, "Droid Sans Fallback", 12.2f, c.ToggleA ? ink : teal);

        // Bottom half: CO reduction tube + flame + bubbling limewater + tail flame
        dc.FillRoundedRect(28.0f, 200.0f, w - 56.0f, 124.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
        dc.StrokeRoundedRect(28.0f, 200.0f, w - 56.0f, 124.0f, 10.0f, 10.0f, noPurge ? red : amber, 1.5f);
        float fl = Math.Sinf(c.AnimClock * 9.0f) * 3.0f;
        dc.StrokeRoundedRect(90.0f, 224.0f, 170.0f, 30.0f, 8.0f, 8.0f, ink, 1.8f);
        dc.FillRoundedRect(142.0f, 238.0f, 64.0f, 12.0f, 3.0f, 3.0f, noPurge ? red : ParseUtil.ParseColor("#FF323A44"));
        dc.FillEllipse(174.0f, 268.0f, 14.0f, 12.0f + fl * 0.4f, noPurge ? red : amber);
        // Tail gas blue burning flame on right
        dc.DrawLine(260.0f, 238.0f, 314.0f, 238.0f, cyan, 3.0f);
        dc.FillEllipse(322.0f, 228.0f, 7.0f, 12.0f + fl * 0.4f, cyan);
        dc.DrawText(noPurge ? "危险红警！未先通 CO 排尽空气直接加热引发混合气爆炸！" : "先通 CO 排空 → 高温红棕变黑 → 先停热冷透再停 CO，尾气点燃防毒 ✓", 346.0f, 218.0f, w - 390.0f, 82.0f, "Droid Sans Fallback", 12.0f, noPurge ? red : teal);

        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "氧化铁 + 一氧化碳 —高温→ 铁 + 二氧化碳", "Fe2O3 + 3CO ==(高温)== 2Fe + 3CO2", !noPurge, noPurge ? "防爆安全红警" : "CO 早出晚归");
    }
}
