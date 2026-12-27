module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 9 (化学与社会发展, G9B): Animated Energy, Organic vs Inorganic Carbon Sort, Health & Acid Rain pH 5.6 Gauge.
public class ChemCh9SocietyRenderer
{
    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint violet = ParseUtil.ParseColor("#FFD4A8FF");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");

        int sub = c.SubMode % 4;
        if (sub == 0)
        {
            // 9.1 Energy: Animated fuel comparison bars + clean blue H2 flame condensing to water droplets
            c.DrawBackdrop(dc, w, h, "9.1 能源综合利用 · 化石能源转化与绿色氢能");
            dc.FillRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, teal, 1.4f);
            if (!c.ToggleA)
            {
                float bw = w - 260.0f;
                dc.DrawText("热值与碳排对比（氢能零碳最高热值）", 48.0f, 104.0f, w - 96.0f, 22.0f, "Droid Sans Fallback", 13.0f, amber);
                dc.FillRoundedRect(48.0f, 140.0f, bw * 0.34f, 22.0f, 5.0f, 5.0f, muted);
                dc.DrawText("煤：低热值 · 高 CO2/SO2 排放", 56.0f, 143.0f, bw, 18.0f, "Droid Sans Fallback", 11.0f, ink);
                dc.FillRoundedRect(48.0f, 176.0f, bw * 0.56f, 22.0f, 5.0f, 5.0f, amber);
                dc.DrawText("天然气 (CH4)：较清洁 · 仍排放 CO2", 56.0f, 179.0f, bw, 18.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF081420"));
                dc.FillRoundedRect(48.0f, 212.0f, bw * 0.96f, 22.0f, 5.0f, 5.0f, teal);
                dc.DrawText("氢能 (H2)：超高热值 · 产物只有水零碳排放 ✓", 56.0f, 215.0f, bw, 18.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF081420"));
                // Animated clean H2 flame -> water droplet on right
                float fx = w - 118.0f;
                float fl = Math.Sinf(c.AnimClock * 8.0f) * 3.0f;
                dc.FillEllipse(fx, 172.0f, 14.0f, 22.0f + fl * 0.5f, cyan);
                float dropY = 212.0f + ChemCoreClient.Wrap(c.AnimClock * 36.0f, 44.0f);
                dc.FillEllipse(fx, dropY, 5.0f, 7.0f, teal);
                dc.DrawText("H2O 水珠", fx - 32.0f, 268.0f, 68.0f, 18.0f, "Droid Sans Fallback", 10.8f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else
            {
                dc.DrawText("石油分馏 vs 煤干馏本质对照", 48.0f, 112.0f, w - 96.0f, 24.0f, "Droid Sans Fallback", 13.5f, cyan);
                dc.FillRoundedRect(48.0f, 152.0f, (w - 116.0f) * 0.48f, 136.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF162C42"));
                dc.DrawText("石油分馏（物理变化）\n利用各组分沸点不同分离\n得汽油、煤油、柴油等\n无新物质生成", 62.0f, 168.0f, (w - 140.0f) * 0.44f, 108.0f, "Droid Sans Fallback", 12.0f, cyan);
                dc.FillRoundedRect(68.0f + (w - 116.0f) * 0.48f, 152.0f, (w - 116.0f) * 0.48f, 136.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF251A42"));
                dc.DrawText("煤的干馏（化学变化）\n隔绝空气加强热分解\n生成焦炭、煤焦油、焦炉气\n有新物质生成", 82.0f + (w - 116.0f) * 0.48f, 168.0f, (w - 140.0f) * 0.44f, 108.0f, "Droid Sans Fallback", 12.0f, violet);
            }
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "氢能燃烧", "2H2 + O2 ==(点燃)== 2H2O  |  化学电池：化学能→电能", true, "绿色能源核心素养");
            return;
        }

        if (sub == 1)
        {
            // 9.2 Organic vs Inorganic carbon trays + fiber-burn visual
            c.DrawBackdrop(dc, w, h, "9.2 化学与材料 · 有机物与无机含碳例外分拣台");
            dc.FillRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, violet, 1.4f);
            float halfW = (w - 108.0f) * 0.50f;
            if (!c.ToggleA)
            {
                dc.FillRoundedRect(46.0f, 114.0f, halfW, 186.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF122C3C"));
                dc.StrokeRoundedRect(46.0f, 114.0f, halfW, 186.0f, 10.0f, 10.0f, teal, 1.5f);
                dc.DrawText("有机化合物 ✓", 60.0f, 128.0f, halfW - 28.0f, 22.0f, "Droid Sans Fallback", 13.5f, teal);
                dc.DrawText("• 甲烷 CH4（最简单有机物）\n• 乙醇 C2H5OH、葡萄糖\n• 三大有机合成材料：\n  塑料、合成纤维、合成橡胶", 60.0f, 162.0f, halfW - 28.0f, 120.0f, "Droid Sans Fallback", 12.0f, ink);

                dc.FillRoundedRect(62.0f + halfW, 114.0f, halfW, 186.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF2A1C34"));
                dc.StrokeRoundedRect(62.0f + halfW, 114.0f, halfW, 186.0f, 10.0f, 10.0f, amber, 1.5f);
                dc.DrawText("无机含碳例外清单 !", 76.0f + halfW, 128.0f, halfW - 28.0f, 22.0f, "Droid Sans Fallback", 13.5f, amber);
                dc.DrawText("虽含碳元素，但性质与无机物相同：\n• CO、CO2\n• H2CO3（碳酸）\n• CaCO3、Na2CO3 等碳酸盐", 76.0f + halfW, 162.0f, halfW - 28.0f, 120.0f, "Droid Sans Fallback", 12.0f, ink);
            }
            else
            {
                float fl = Math.Sinf(c.AnimClock * 8.0f) * 3.0f;
                dc.DrawText("天然纤维 vs 合成纤维灼烧鉴别台", 48.0f, 106.0f, w - 96.0f, 24.0f, "Droid Sans Fallback", 13.5f, amber);
                dc.FillEllipse(128.0f, 198.0f, 14.0f, 18.0f + fl * 0.4f, amber);
                dc.DrawText("羊毛线（蛋白质）\n灼烧有烧焦羽毛气味\n灰烬松脆一捏即碎", 174.0f, 162.0f, 180.0f, 80.0f, "Droid Sans Fallback", 12.0f, teal);
                dc.FillEllipse(w * 0.56f, 198.0f, 12.0f, 12.0f, muted);
                dc.DrawText("涤纶（合成纤维）\n灼烧卷曲熔成黑色硬球\n有特殊刺激气味", w * 0.56f + 38.0f, 162.0f, 190.0f, 80.0f, "Droid Sans Fallback", 12.0f, violet);
            }
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "有机与无机分类", "CH4/C2H5OH 属有机物  |  CO/CO2/H2CO3/CaCO3 属无机物", true, "三大合成材料与纤维鉴别");
            return;
        }

        if (sub == 2)
        {
            // 9.3 Health: 6 nutrients & interactive element deficiency switcher (Ca/Fe/I/Zn)
            c.DrawBackdrop(dc, w, h, "9.3 化学与人体健康 · 六大营养素与必需元素");
            dc.FillRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, cyan, 1.4f);
            int el = c.ModeTag % 4;
            string elInfo = el == 0 ? "钙元素 (Ca · 常量)：青少年缺钙患佝偻病，老年人患骨质疏松"
                : (el == 1 ? "铁元素 (Fe · 微量)：血红蛋白核心，缺铁易引发缺铁性贫血"
                : (el == 2 ? "碘元素 (I · 微量)：甲状腺激素组成，缺碘或过量均致甲状腺肿大"
                : "锌元素 (Zn · 微量)：促进生长发育，缺锌致食欲不振、生长迟缓"));
            dc.DrawText("六大营养素：糖类(主供能) · 油脂(备用能) · 蛋白质(构细胞) · 维生素 · 无机盐 · 水", 48.0f, 112.0f, w - 96.0f, 26.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.FillRoundedRect(48.0f, 156.0f, w - 96.0f, 76.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF1A2D44"));
            dc.StrokeRoundedRect(48.0f, 156.0f, w - 96.0f, 76.0f, 10.0f, 10.0f, amber, 1.4f);
            dc.DrawText("当前聚焦元素（点击左侧轮换）：\n" + elInfo, 64.0f, 170.0f, w - 128.0f, 52.0f, "Droid Sans Fallback", 12.8f, amber);
            dc.DrawText("食品安全红线：严禁甲醛浸泡海鲜、亚硝酸钠冒充食盐、食用霉变花生（含黄曲霉素）", 48.0f, 254.0f, w - 96.0f, 36.0f, "Droid Sans Fallback", 11.8f, red);
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "均衡膳食与元素健康", "补钙/补铁/加碘均指宏观“元素”而非单质", true, "远离有害化学物质");
            return;
        }

        // 9.4 Environment: Animated falling raindrops + pH 5.6 acid rain threshold gauge
        bool acidRain = !c.ToggleA;
        float rainPh = acidRain ? 4.4f : 5.6f;
        c.DrawBackdrop(dc, w, h, "9.4 化学与环境保护 · 酸雨 (pH < 5.6) 与白色污染治理");
        dc.FillRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, ParseUtil.ParseColor("#FF102234"));
        dc.StrokeRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, acidRain ? red : teal, 1.4f);

        // Animated cloud & raindrops on left
        dc.FillEllipse(112.0f, 126.0f, 44.0f, 20.0f, muted);
        dc.FillEllipse(142.0f, 130.0f, 32.0f, 16.0f, muted);
        int rd = 0;
        while (rd < 6)
        {
            float ry = 148.0f + ChemCoreClient.Wrap(c.AnimClock * 68.0f + (float)rd * 22.0f, 136.0f);
            dc.DrawLine(84.0f + (float)rd * 16.0f, ry, 81.0f + (float)rd * 16.0f, ry + 10.0f, acidRain ? red : cyan, 2.0f);
            rd = rd + 1;
        }
        // Right pH 5.6 gauge & explanation
        float gx = 216.0f;
        float gw = w - gx - 48.0f;
        dc.DrawText("当前降水 pH = " + ChemCoreClient.Fmt1(rainPh) + (acidRain ? "（酸雨！含 SO2/NO2）" : "（正常雨水，溶有 CO2）"), gx, 114.0f, gw, 26.0f, "Droid Sans Fallback", 13.5f, acidRain ? red : teal);
        dc.FillRoundedRect(gx, 158.0f, gw, 22.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF182C42"));
        float mark56 = gx + gw * (5.6f / 7.5f);
        float ptrRain = gx + gw * (rainPh / 7.5f);
        dc.FillRoundedRect(gx, 158.0f, mark56 - gx, 22.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#55EF4444"));
        dc.DrawLine(mark56, 148.0f, mark56, 190.0f, amber, 2.2f);
        dc.FillEllipse(ptrRain, 169.0f, 7.0f, 7.0f, ink);
        dc.DrawText("酸雨界限 pH = 5.6", mark56 - 48.0f, 194.0f, 112.0f, 16.0f, "Droid Sans Fallback", 10.5f, amber);
        dc.DrawText("• 正常雨水因溶解 CO2 显弱酸性（pH≈5.6），仅 pH < 5.6 才称酸雨\n• 治理：燃煤脱硫减排 SO2、工业废水达标中和、推广可降解塑料减“白色污染”", gx, 226.0f, gw, 76.0f, "Droid Sans Fallback", 11.8f, ink);
        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "绿色化学与环保", "pH < 5.6 称酸雨  |  源头减排 + 垃圾分类 + 可降解材料", !acidRain, acidRain ? "SO2/NO2 致酸雨" : "脱硫减排达标");
    }
}
