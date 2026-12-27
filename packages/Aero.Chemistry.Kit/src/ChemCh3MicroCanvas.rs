module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 3 (物质构成的奥秘, Stage 2 — MicroLens Unlocked):
// 3.1 Particle Zoom (Evap vs Elec), 3.2 Element Builder (Z=1..18 with live symbols & shells), 3.3 Valence Block Builder (sum=0 & gcd=1).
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
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint violet = ParseUtil.ParseColor("#FFD4A8FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");

        if (c.SubMode == 1)
        {
            // 3.2 Element proton/electron builder with real Z=1..18 symbols & 2-8-8 Bohr shells
            int p = (int)Math.Clampf(c.ParamA > 0.5f ? c.ParamA : 11.0f, 1.0f, 18.0f);
            int e = (int)Math.Clampf(c.ParamB, 0.0f, 18.0f);
            int charge = p - e;
            int s1 = e < 2 ? e : 2;
            int s2 = e > 2 ? (e - 2 < 8 ? e - 2 : 8) : 0;
            int s3 = e > 10 ? (e - 10) : 0;
            string shells = s3 > 0 ? (s1 + "-" + s2 + "-" + s3) : (s2 > 0 ? (s1 + "-" + s2) : ("" + s1));
            string elem = ElemSymbol(p);

            c.DrawBackdrop(dc, w, h, "3.2 原子与离子构建台 · 质子数锁元素种类");
            float cx = w * 0.32f;
            float cy = h * 0.49f;
            if (s3 > 0) { dc.StrokeEllipse(cx, cy, 86.0f, 86.0f, ParseUtil.ParseColor("#77B26BFF"), 1.6f); }
            if (s2 > 0) { dc.StrokeEllipse(cx, cy, 56.0f, 56.0f, ParseUtil.ParseColor("#9938E2FF"), 1.6f); }
            if (s1 > 0) { dc.StrokeEllipse(cx, cy, 28.0f, 28.0f, cyan, 1.6f); }
            dc.FillEllipse(cx, cy, 18.0f, 18.0f, amber);
            dc.DrawText("+" + p, cx - 16.0f, cy - 9.0f, 32.0f, 18.0f, "Consolas", 12.0f, ParseUtil.ParseColor("#FF081420"), HorizontalAlignment.Center, VerticalAlignment.Center);

            // Place electrons evenly on each shell
            int k = 0;
            while (k < s1)
            {
                float ang = c.AnimClock * 2.0f + (float)k * 3.1416f;
                dc.FillEllipse(cx + Math.Cosf(ang) * 28.0f, cy + Math.Sinf(ang) * 28.0f, 4.5f, 4.5f, cyan);
                k = k + 1;
            }
            int k2 = 0;
            while (k2 < s2)
            {
                float ang = -c.AnimClock * 1.3f + (float)k2 * (6.2832f / (float)(s2 > 0 ? s2 : 1));
                dc.FillEllipse(cx + Math.Cosf(ang) * 56.0f, cy + Math.Sinf(ang) * 56.0f, 4.5f, 4.5f, cyan);
                k2 = k2 + 1;
            }
            int k3 = 0;
            while (k3 < s3)
            {
                float ang = c.AnimClock * 0.9f + (float)k3 * (6.2832f / (float)(s3 > 0 ? s3 : 1));
                dc.FillEllipse(cx + Math.Cosf(ang) * 86.0f, cy + Math.Sinf(ang) * 86.0f, 4.5f, 4.5f, violet);
                k3 = k3 + 1;
            }

            float rx = w * 0.56f;
            float rw = w * 0.40f;
            dc.FillRoundedRect(rx, 92.0f, rw, 214.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(rx, 92.0f, rw, 214.0f, 10.0f, 10.0f, violet, 1.3f);
            dc.DrawText("元素身份：" + elem + "（Z = " + p + "）", rx + 14.0f, 108.0f, rw - 28.0f, 24.0f, "Droid Sans Fallback", 14.0f, amber);
            dc.DrawText("核外电子排布：" + shells + "（共 " + e + " 个电子）", rx + 14.0f, 144.0f, rw - 28.0f, 22.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.DrawText("净电荷 = " + (charge > 0 ? "+" : "") + charge, rx + 14.0f, 176.0f, rw - 28.0f, 22.0f, "Droid Sans Fallback", 12.5f, ink);
            dc.DrawText(charge == 0 ? "当前状态：电中性原子" : "当前状态：离子（质子数未变，仍属 " + elem + "！）", rx + 14.0f, 212.0f, rw - 28.0f, 44.0f, "Droid Sans Fallback", 12.0f, teal);
            dc.DrawText("质子数决定元素种类 · 最外层电子数决定化学性质", rx + 14.0f, 266.0f, rw - 28.0f, 28.0f, "Droid Sans Fallback", 10.8f, violet);
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 2, "核电荷数 = 质子数", elem + "  |  Z=" + p + " / e=" + e + " (" + shells + ")", true, "Stage 2 微粒与符号解锁");
            return;
        }

        if (c.SubMode == 2)
        {
            // 3.3 Valence builder: Al (+3) & O (-2) with visual height blocks + GCD reduction check
            int subAl = (int)Math.Clampf(c.ParamA > 0.5f ? c.ParamA : 2.0f, 1.0f, 4.0f);
            int subO = (int)Math.Clampf(c.ParamB > 0.5f ? c.ParamB : 3.0f, 1.0f, 6.0f);
            int posTot = 3 * subAl;
            int negTot = 2 * subO;
            int sum = posTot - negTot;
            bool reduced = Gcd(subAl, subO) == 1;
            bool ok = (sum == 0) && reduced;
            int mr = 27 * subAl + 16 * subO;

            c.DrawBackdrop(dc, w, h, "3.3 化合价积木（最小公倍数配平）与数字位置拆解镜");
            dc.FillRoundedRect(34.0f, 90.0f, w - 68.0f, 232.0f, 12.0f, 12.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(34.0f, 90.0f, w - 68.0f, 232.0f, 12.0f, 12.0f, ok ? teal : red, 1.6f);

            // Visual interlocking valence bars on left
            float bx = 62.0f;
            float botY = 286.0f;
            float unitH = 12.0f;
            int ia = 0;
            while (ia < subAl)
            {
                dc.FillRoundedRect(bx, botY - (float)(ia + 1) * (3.0f * unitH) + 2.0f, 58.0f, 3.0f * unitH - 4.0f, 4.0f, 4.0f, amber);
                dc.DrawText("Al +3", bx + 6.0f, botY - (float)(ia + 1) * (3.0f * unitH) + 10.0f, 46.0f, 16.0f, "Consolas", 10.5f, ParseUtil.ParseColor("#FF081420"), HorizontalAlignment.Center, VerticalAlignment.Center);
                ia = ia + 1;
            }
            int io = 0;
            while (io < subO)
            {
                dc.FillRoundedRect(bx + 72.0f, botY - (float)(io + 1) * (2.0f * unitH) + 2.0f, 58.0f, 2.0f * unitH - 4.0f, 4.0f, 4.0f, cyan);
                dc.DrawText("O -2", bx + 78.0f, botY - (float)(io + 1) * (2.0f * unitH) + 5.0f, 46.0f, 14.0f, "Consolas", 10.0f, ParseUtil.ParseColor("#FF081420"), HorizontalAlignment.Center, VerticalAlignment.Center);
                io = io + 1;
            }

            // Right formula readout & digit-position breakdown
            float rx2 = 224.0f;
            string formula = "Al" + (subAl > 1 ? ("" + subAl) : "") + "O" + (subO > 1 ? ("" + subO) : "");
            dc.DrawText("当前拼装化学式：2 " + formula, rx2, 114.0f, w - rx2 - 48.0f, 32.0f, "Consolas", 22.0f, ok ? teal : red);
            string diag = ok ? "化合价代数和 = 0 且为最简整数比 ✓"
                : (sum == 0 ? "代数和为 0，但下标需化为最简整数比（如 Al2O3）！" : ("代数和 = +" + posTot + " − " + negTot + " = " + sum + "（积木未齐平，请调下标）"));
            dc.DrawText(diag, rx2, 162.0f, w - rx2 - 48.0f, 26.0f, "Droid Sans Fallback", 12.5f, ok ? teal : red);
            dc.DrawText("相对分子质量 Mr = 27×" + subAl + " + 16×" + subO + " = " + mr, rx2, 198.0f, w - rx2 - 48.0f, 22.0f, "Droid Sans Fallback", 12.2f, amber);
            dc.DrawText("数字位置镜：前系数 2 表 2 个微粒，右下角下标表单微粒内原子个数", rx2, 232.0f, w - rx2 - 48.0f, 36.0f, "Droid Sans Fallback", 11.5f, ink);
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 2, "氧化铝", "2" + formula + " (Mr=" + mr + ")", ok, ok ? "化合价=0 且最简比" : "请调整下标");
            return;
        }

        // 3.1 Particle Zoom: Animated Evaporation vs Electrolysis beaker + accurate MicroLensOverlay
        bool elec = c.ToggleA;
        c.DrawBackdrop(dc, w, h, elec ? "3.1 微观透视镜 · 水电解（分子裂解为原子再重组）" : "3.1 微观透视镜 · 水蒸发（单分子不变，间隔增大）");
        dc.FillRoundedRect(26.0f, 88.0f, w * 0.40f, 238.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
        dc.StrokeRoundedRect(26.0f, 88.0f, w * 0.40f, 238.0f, 10.0f, 10.0f, cyan, 1.2f);
        // Mini animated beaker on left
        float bx0 = 26.0f + w * 0.20f;
        dc.StrokeRoundedRect(bx0 - 44.0f, 110.0f, 88.0f, 76.0f, 6.0f, 6.0f, cyan, 1.8f);
        dc.FillRoundedRect(bx0 - 40.0f, 138.0f, 80.0f, 44.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#6638E2FF"));
        int m = 0;
        while (m < 4)
        {
            float my = 172.0f - ChemCoreClient.Wrap(c.AnimClock * (elec ? 42.0f : 26.0f) + (float)m * 16.0f, 62.0f);
            dc.StrokeEllipse(bx0 - 24.0f + (float)m * 16.0f, my, 3.8f, 3.8f, elec ? amber : ink, 1.2f);
            m = m + 1;
        }
        dc.DrawText(elec ? "宏观：通电两极冒泡，V(H2):V(O2)=2:1" : "宏观：100℃ 沸腾蒸发，50+50 酒精水=96.4 mL", 38.0f, 198.0f, w * 0.36f, 40.0f, "Droid Sans Fallback", 11.8f, ink);
        dc.DrawText("宏微语法锁：\n• 宏观：水由氢元素和氧元素组成\n• 微观：1 个水分子由 2 个 H 原子和 1 个 O 原子构成", 38.0f, 246.0f, w * 0.36f, 68.0f, "Droid Sans Fallback", 11.0f, violet);

        MicroLensOverlay.Render(dc, w * 0.45f, 88.0f, w * 0.52f, 238.0f, 2, c.MicroLensOn, elec ? "electrolysis" : "evaporation", c.AnimClock, "原子账本：前 O:4 H:8  |  后 O:4 H:8 (严格守恒)");
        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 2, elec ? "水 —通电→ 氢气 + 氧气" : "水(液) —加热→ 水蒸气(气)", elec ? "4H2O → 4H2 + 2O2 (分子裂解·原子守恒)" : "H2O(液) → H2O(气) (单分子不变·间隔增大)", true, "Stage 2 微粒透视已解锁");
    }
}
