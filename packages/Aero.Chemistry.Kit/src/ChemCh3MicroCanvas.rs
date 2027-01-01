module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 3 (物质构成的奥秘, Stage 2 — MicroLens Unlocked):
// 3.1 All 4 Micro Modes (Evaporation / Electrolysis / NH3-Phenolphthalein Diffusion / 50+50 Mixing),
// 3.2 3D-Shaded Bohr Atom/Ion Builder (Z=1..18), 3.3 4-Compound Valence Block Builder (Al2O3/MgCl2/Ca(OH)2/Fe2O3).
public class ChemCh3MicroRenderer
{
    private static string ElemSymbol(int z)
    {
        if (z == 1) { return "H 氢"; }
        if (z == 2) { return "He 氦"; }
        if (z == 3) { return "Li 锂"; }
        if (z == 4) { return "Be 铍"; }
        if (z == 5) { return "B 硼"; }
        if (z == 6) { return "C 碳"; }
        if (z == 7) { return "N 氮"; }
        if (z == 8) { return "O 氧"; }
        if (z == 9) { return "F 氟"; }
        if (z == 10) { return "Ne 氖"; }
        if (z == 11) { return "Na 钠"; }
        if (z == 12) { return "Mg 镁"; }
        if (z == 13) { return "Al 铝"; }
        if (z == 14) { return "Si 硅"; }
        if (z == 15) { return "P 磷"; }
        if (z == 16) { return "S 硫"; }
        if (z == 17) { return "Cl 氯"; }
        return "Ar 氩";
    }

    private static int Gcd(int a, int b)
    {
        int x = a < 0 ? -a : a;
        int y = b < 0 ? -b : b;
        while (y > 0)
        {
            int t = x % y;
            x = y;
            y = t;
        }
        return x > 0 ? x : 1;
    }

    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFB86B14");
        uint violet = ParseUtil.ParseColor("#FF6847C4");
        uint teal = ParseUtil.ParseColor("#FF1A845C");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF68707A");
        uint panel = ParseUtil.ParseColor("#FFFEFDFB");

        if (c.SubMode == 1)
        {
            // 3.2 3D-shaded Bohr atomic/ion builder (Z=1..18)
            int p = (int)Math.Clampf(c.ParamA > 0.5f ? c.ParamA : 11.0f, 1.0f, 18.0f);
            int e = (int)Math.Clampf(c.ParamB, 0.0f, 18.0f);
            int charge = p - e;
            int s1 = e < 2 ? e : 2;
            int s2 = e > 2 ? (e - 2 < 8 ? e - 2 : 8) : 0;
            int s3 = e > 10 ? (e - 10) : 0;
            string shells = s3 > 0 ? (s1 + "-" + s2 + "-" + s3) : (s2 > 0 ? (s1 + "-" + s2) : ("" + s1));
            string elem = ElemSymbol(p);

            c.DrawBackdrop(dc, w, h, "3.2 原子与离子构建台 · 质子数锁元素种类");
            float cx = w * 0.30f;
            float cy = h * 0.49f;
            if (s3 > 0) { dc.StrokeEllipse(cx, cy, 86.0f, 86.0f, ParseUtil.ParseColor("#88B26BFF"), 1.8f); }
            if (s2 > 0) { dc.StrokeEllipse(cx, cy, 56.0f, 56.0f, ParseUtil.ParseColor("#AA38E2FF"), 1.7f); }
            if (s1 > 0) { dc.StrokeEllipse(cx, cy, 28.0f, 28.0f, cyan, 1.7f); }
            ChemApparatusGfx.DrawSphere3D(dc, cx, cy, 18.0f, amber, ParseUtil.ParseColor("#38FFB65E"));
            dc.DrawText("+" + p, cx - 16.0f, cy - 9.0f, 32.0f, 18.0f, "Consolas", 12.0f, ParseUtil.ParseColor("#FF1F252B"), HorizontalAlignment.Center, VerticalAlignment.Center);

            int k = 0;
            while (k < s1)
            {
                float ang = c.AnimClock * 2.0f + (float)k * 3.1416f;
                ChemApparatusGfx.DrawSphere3D(dc, cx + Math.Cosf(ang) * 28.0f, cy + Math.Sinf(ang) * 28.0f, 4.5f, cyan, ParseUtil.ParseColor("#3338E2FF"));
                k = k + 1;
            }
            int k2 = 0;
            while (k2 < s2)
            {
                float ang = -c.AnimClock * 1.3f + (float)k2 * (6.2832f / (float)(s2 > 0 ? s2 : 1));
                ChemApparatusGfx.DrawSphere3D(dc, cx + Math.Cosf(ang) * 56.0f, cy + Math.Sinf(ang) * 56.0f, 4.5f, cyan, ParseUtil.ParseColor("#3338E2FF"));
                k2 = k2 + 1;
            }
            int k3 = 0;
            while (k3 < s3)
            {
                float ang = c.AnimClock * 0.9f + (float)k3 * (6.2832f / (float)(s3 > 0 ? s3 : 1));
                ChemApparatusGfx.DrawSphere3D(dc, cx + Math.Cosf(ang) * 86.0f, cy + Math.Sinf(ang) * 86.0f, 4.8f, violet, ParseUtil.ParseColor("#44D4A8FF"));
                k3 = k3 + 1;
            }

            float rx = w * 0.54f;
            float rw = w * 0.42f;
            dc.FillRoundedRect(rx, 88.0f, rw, 224.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(rx, 88.0f, rw, 224.0f, 10.0f, 10.0f, violet, 1.3f);
            // Mini periodic cell tile locked to Z
            dc.FillRoundedRect(rx + rw - 72.0f, 100.0f, 58.0f, 58.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF1C1838"));
            dc.StrokeRoundedRect(rx + rw - 72.0f, 100.0f, 58.0f, 58.0f, 8.0f, 8.0f, amber, 1.5f);
            dc.DrawText("" + p, rx + rw - 66.0f, 104.0f, 30.0f, 14.0f, "Consolas", 10.0f, cyan);
            dc.DrawText(elem, rx + rw - 70.0f, 124.0f, 54.0f, 22.0f, "Droid Sans Fallback", 12.0f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);

            dc.DrawText("元素身份：" + elem, rx + 14.0f, 104.0f, rw - 92.0f, 22.0f, "Droid Sans Fallback", 14.0f, amber);
            dc.DrawText("核外电子排布：" + shells + "（e=" + e + "）", rx + 14.0f, 140.0f, rw - 92.0f, 22.0f, "Droid Sans Fallback", 12.0f, cyan);
            dc.DrawText("净电荷 = " + (charge > 0 ? "+" : "") + charge, rx + 14.0f, 174.0f, rw - 28.0f, 22.0f, "Droid Sans Fallback", 12.5f, ink);
            dc.DrawText(charge == 0 ? "当前状态：电中性原子（p = e）" : "当前状态：离子（质子数未变，仍属 " + elem + "！）", rx + 14.0f, 206.0f, rw - 28.0f, 44.0f, "Droid Sans Fallback", 12.0f, teal);
            dc.DrawText("规律：质子数决定元素种类 · 最外层电子数决定化学性质", rx + 14.0f, 260.0f, rw - 28.0f, 34.0f, "Droid Sans Fallback", 10.8f, violet);
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 2, "核电荷数 = 质子数", elem + "  |  Z=" + p + " / e=" + e + " (" + shells + ")", true, "Stage 2 微粒与符号解锁");
            return;
        }

        if (c.SubMode == 2)
        {
            // 3.3 Multi-compound Valence Block Builder (Al2O3, MgCl2, Ca(OH)2, Fe2O3) starting unbalanced!
            int pair = c.ModeTag % 4;
            string catSym = pair == 0 ? "Al" : (pair == 1 ? "Mg" : (pair == 2 ? "Ca" : "Fe"));
            string anSym = pair == 0 ? "O" : (pair == 1 ? "Cl" : (pair == 2 ? "(OH)" : "O"));
            int catVal = (pair == 0 || pair == 3) ? 3 : 2;
            int anVal = (pair == 0 || pair == 3) ? 2 : 1;
            int catAr = pair == 0 ? 27 : (pair == 1 ? 24 : (pair == 2 ? 40 : 56));
            float anAr = pair == 0 ? 16.0f : (pair == 1 ? 35.5f : (pair == 2 ? 17.0f : 16.0f));
            string nameZh = pair == 0 ? "氧化铝" : (pair == 1 ? "氯化镁" : (pair == 2 ? "氢氧化钙" : "氧化铁"));

            int subC = (int)Math.Clampf(c.ParamA > 0.5f ? c.ParamA : 1.0f, 1.0f, 4.0f);
            int subA = (int)Math.Clampf(c.ParamB > 0.5f ? c.ParamB : 1.0f, 1.0f, 6.0f);
            int posTot = catVal * subC;
            int negTot = anVal * subA;
            int sum = posTot - negTot;
            bool reduced = Gcd(subC, subA) == 1;
            bool ok = (sum == 0) && reduced;
            float mr = (float)(catAr * subC) + anAr * (float)subA;

            c.DrawBackdrop(dc, w, h, "3.3 化合价积木（" + nameZh + "）与数字位置拆解镜");
            dc.FillRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, panel);
            dc.StrokeRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, ok ? teal : red, 1.6f);

            // Visual interlocking valence bars on left
            float bx = 56.0f;
            float botY = 292.0f;
            float unitH = 14.0f;
            int ia = 0;
            while (ia < subC)
            {
                float bh = (float)catVal * unitH;
                dc.FillRoundedRect(bx, botY - (float)(ia + 1) * bh + 2.0f, 62.0f, bh - 4.0f, 4.0f, 4.0f, amber);
                dc.DrawText(catSym + " +" + catVal, bx + 4.0f, botY - (float)(ia + 1) * bh + bh * 0.30f, 54.0f, 16.0f, "Consolas", 10.5f, ParseUtil.ParseColor("#FF1F252B"), HorizontalAlignment.Center, VerticalAlignment.Center);
                ia = ia + 1;
            }
            int io = 0;
            while (io < subA)
            {
                float bh = (float)anVal * unitH;
                dc.FillRoundedRect(bx + 76.0f, botY - (float)(io + 1) * bh + 2.0f, 62.0f, bh - 4.0f, 4.0f, 4.0f, cyan);
                dc.DrawText(anSym + " -" + anVal, bx + 80.0f, botY - (float)(io + 1) * bh + bh * 0.22f, 54.0f, 14.0f, "Consolas", 9.6f, ParseUtil.ParseColor("#FF1F252B"), HorizontalAlignment.Center, VerticalAlignment.Center);
                io = io + 1;
            }
            if (ok)
            {
                float eqY = botY - (float)posTot * unitH;
                ChemApparatusGfx.DrawDashedLine(dc, bx - 10.0f, eqY, bx + 148.0f, eqY, teal, 1.6f);
            }

            string anPart = (anSym == "(OH)" && subA == 1) ? "OH" : (anSym + (subA > 1 ? ("" + subA) : ""));
            string formula = catSym + (subC > 1 ? ("" + subC) : "") + anPart;
            float rx2 = 224.0f;
            dc.DrawText("当前拼装化学式：" + formula, rx2, 108.0f, w - rx2 - 44.0f, 32.0f, "Droid Sans Fallback", 22.0f, ok ? teal : red);
            string diag = ok ? "化合价代数和 = 0 且为最简整数比 ✓"
                : (sum == 0 ? "代数和为 0，但下标需化为最简整数比！" : ("代数和 = +" + posTot + " − " + negTot + " = " + (sum > 0 ? "+" : "") + sum + "（积木未齐平，请调下标）"));
            dc.DrawText(diag, rx2, 156.0f, w - rx2 - 44.0f, 26.0f, "Droid Sans Fallback", 12.2f, ok ? teal : red);
            dc.DrawText("相对分子质量 Mr = " + ChemCoreClient.Fmt1(mr), rx2, 192.0f, w - rx2 - 44.0f, 22.0f, "Droid Sans Fallback", 12.2f, amber);
            dc.DrawText("数字位置语义镜（例 2H2O / Mg²⁺）：\n• 前系数表微粒个数  • 右下角下标表单微粒内原子数\n• 右上角表离子电荷  • 正上方表元素化合价", rx2, 224.0f, w - rx2 - 44.0f, 68.0f, "Droid Sans Fallback", 11.2f, ink);
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 2, nameZh, formula + " (Mr=" + ChemCoreClient.Fmt1(mr) + ")", ok, ok ? "化合价=0 且最简比" : "请调下标使积木齐平");
            return;
        }

        // 3.1 Particle Zoom: All 4 modes via ModeTag % 4 (0=Evap, 1=Elec, 2=NH3 Diffusion, 3=50+50 Alcohol+Water)
        int pm = c.ModeTag % 4;
        if (c.ToggleA && pm == 0) { pm = 1; }
        string microMode = pm == 0 ? "evaporation" : (pm == 1 ? "electrolysis" : (pm == 2 ? "diffusion" : "mixing"));
        string header = pm == 0 ? "3.1 微观透视镜 · 水蒸发（单分子不变，间隔增大）"
            : (pm == 1 ? "3.1 微观透视镜 · 水电解（分子裂解为原子再重组）"
            : (pm == 2 ? "3.1 微观透视镜 · 浓氨水扩散使无色酚酞变红"
            : "3.1 微观透视镜 · 50 mL 酒精 + 50 mL 水 = 96.4 mL"));
        c.DrawBackdrop(dc, w, h, header);

        float lx = 24.0f;
        float lw = w * 0.40f;
        dc.FillRoundedRect(lx, 88.0f, lw, 236.0f, 10.0f, 10.0f, panel);
        dc.StrokeRoundedRect(lx, 88.0f, lw, 236.0f, 10.0f, 10.0f, cyan, 1.2f);
        float bx0 = lx + lw * 0.50f;

        if (pm == 2)
        {
            // Inverted large beaker enclosing ammonia beaker (left) & phenolphthalein beaker turning pink (right)
            dc.StrokeRoundedRect(bx0 - 74.0f, 104.0f, 148.0f, 86.0f, 10.0f, 10.0f, cyan, 1.6f);
            ChemApparatusGfx.DrawBeaker(dc, bx0 - 58.0f, 142.0f, 44.0f, 44.0f, 0.55f, ParseUtil.ParseColor("#5538E2FF"), cyan);
            float pink = 0.3f + 0.7f * Math.Clampf(c.AnimClock * 0.25f, 0.0f, 1.0f);
            ChemApparatusGfx.DrawBeaker(dc, bx0 + 14.0f, 142.0f, 44.0f, 44.0f, 0.55f, pink > 0.6f ? ParseUtil.ParseColor("#AAEC4899") : ParseUtil.ParseColor("#44EAF6FF"), cyan);
            dc.DrawText("浓氨水", bx0 - 58.0f, 126.0f, 44.0f, 14.0f, "Droid Sans Fallback", 9.4f, cyan, HorizontalAlignment.Center, VerticalAlignment.Top);
            dc.DrawText("酚酞变红", bx0 + 10.0f, 126.0f, 52.0f, 14.0f, "Droid Sans Fallback", 9.4f, ParseUtil.ParseColor("#FFF472B6"), HorizontalAlignment.Center, VerticalAlignment.Top);
        }
        else if (pm == 3)
        {
            // Graduated cylinder showing 50 mL + 50 mL = 96.4 mL (< 100 mL)
            dc.StrokeRoundedRect(bx0 - 24.0f, 102.0f, 48.0f, 92.0f, 6.0f, 6.0f, cyan, 1.8f);
            dc.FillRoundedRect(bx0 - 21.0f, 118.0f, 42.0f, 73.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#663FE0C0"));
            ChemApparatusGfx.DrawDashedLine(dc, bx0 - 34.0f, 110.0f, bx0 + 34.0f, 110.0f, red, 1.4f);
            dc.DrawText("100 mL 线", bx0 + 34.0f, 104.0f, 62.0f, 14.0f, "Droid Sans Fallback", 9.2f, red);
            dc.DrawText("96.4 mL", bx0 + 34.0f, 122.0f, 58.0f, 14.0f, "Consolas", 9.8f, teal);
        }
        else
        {
            ChemApparatusGfx.DrawBeaker(dc, bx0 - 44.0f, 108.0f, 88.0f, 78.0f, 0.55f, ParseUtil.ParseColor("#6638E2FF"), cyan);
            int m = 0;
            while (m < 4)
            {
                float my = 174.0f - ChemCoreClient.Wrap(c.AnimClock * (pm == 1 ? 44.0f : 26.0f) + (float)m * 16.0f, 62.0f);
                dc.StrokeEllipse(bx0 - 22.0f + (float)m * 15.0f, my, 3.6f, 3.6f, pm == 1 ? amber : ink, 1.2f);
                m = m + 1;
            }
        }
        string macroNote = pm == 0 ? "宏观：100℃ 沸腾蒸发，单分子大小不变仅间隔增大"
            : (pm == 1 ? "宏观：直流电电解水两极冒泡，V(H2):V(O2) = 2:1"
            : (pm == 2 ? "宏观：两烧杯未接触，酚酞却迅速变红（分子扩散）"
            : "宏观：50 mL 酒精 + 50 mL 水混合后总体积 = 96.4 mL"));
        dc.DrawText(macroNote, lx + 12.0f, 200.0f, lw - 24.0f, 38.0f, "Droid Sans Fallback", 11.4f, ink);
        dc.DrawText("宏微语法锁：\n• 宏观：水由氢元素和氧元素组成（只讲种类）\n• 微观：1 个水分子由 2 个 H 原子和 1 个 O 原子构成", lx + 12.0f, 246.0f, lw - 24.0f, 68.0f, "Droid Sans Fallback", 10.6f, violet);

        MicroLensOverlay.Render(dc, lx + lw + 12.0f, 88.0f, w - lx - lw - 32.0f, 236.0f, 2, c.MicroLensOn, microMode, c.AnimClock,
            pm == 2 ? "分子基本性质：体积小、在不断运动、有间隔" : (pm == 3 ? "体积缩小实证：分子之间存在间隔" : "原子账本：前 O:4 H:8  |  后 O:4 H:8 (严格守恒)"));
        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 2, pm == 1 ? "水 —通电→ 氢气 + 氧气" : "物理变化（分子本身不变）",
            pm == 1 ? "2H2O → 2H2 + O2 (分子裂解·原子不裂)" : (pm == 2 ? "NH3 分子运动扩散" : (pm == 3 ? "C2H5OH + H2O 分子互入间隙" : "H2O(液) → H2O(气) (间隔增大)")),
            true, "Stage 2 微粒透视已解锁");
    }
}
