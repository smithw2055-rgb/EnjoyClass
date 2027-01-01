module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 9 (化学与社会发展, G9B): Lifelike H2 Burner & Condensing Beaker, Petroleum vs Coal Distillation,
// Organic vs Inorganic Carbon Trays & Fiber-Burn Tweezers, 6 Nutrients/Elements, & Acid Rain pH 5.6 Gauge.
public class ChemCh9SocietyRenderer
{
    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFB86B14");
        uint teal = ParseUtil.ParseColor("#FF1A845C");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint violet = ParseUtil.ParseColor("#FF6847C4");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF68707A");
        uint panel = ParseUtil.ParseColor("#FFFEFDFB");

        int sub = c.SubMode % 4;
        if (sub == 0)
        {
            c.DrawBackdrop(dc, w, h, "9.1 能源综合利用 · 化石能源转化与绿色氢能");
            dc.FillRoundedRect(26.0f, 86.0f, w - 52.0f, 238.0f, 12.0f, 12.0f, panel);
            dc.StrokeRoundedRect(26.0f, 86.0f, w - 52.0f, 238.0f, 12.0f, 12.0f, teal, 1.4f);
            if (!c.ToggleA)
            {
                float bw = w - 260.0f;
                dc.DrawText("等质量燃料的热值与燃烧碳排放（示意）", 46.0f, 102.0f, w - 92.0f, 22.0f, "Droid Sans Fallback", 13.0f, amber);
                dc.FillRoundedRect(46.0f, 138.0f, bw * 0.34f, 22.0f, 5.0f, 5.0f, muted);
                dc.DrawText("煤：低热值 · 高 CO2/SO2 排放", 54.0f, 141.0f, bw, 18.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FFFFFFFF"));
                dc.FillRoundedRect(46.0f, 174.0f, bw * 0.56f, 22.0f, 5.0f, 5.0f, amber);
                dc.DrawText("天然气 (CH4)：较清洁 · 仍排放 CO2", 54.0f, 177.0f, bw, 18.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FFFFFFFF"));
                dc.FillRoundedRect(46.0f, 210.0f, bw * 0.96f, 22.0f, 5.0f, 5.0f, teal);
                dc.DrawText("氢能 (H2)：热值高 · 燃烧不产生 CO₂", 54.0f, 213.0f, bw, 18.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FFFFFFFF"));
                // Realistic H2 jet flame under cool inverted beaker condensing water droplets
                float fx = w - 116.0f;
                dc.StrokeRoundedRect(fx - 34.0f, 120.0f, 68.0f, 68.0f, 8.0f, 8.0f, cyan, 1.6f);
                ChemApparatusGfx.DrawFlame(dc, fx, 218.0f, 0.92f, cyan, ink, c.AnimClock);
                dc.FillRoundedRect(fx - 5.0f, 218.0f, 10.0f, 28.0f, 2.0f, 2.0f, muted);
                float dropY = 132.0f + ChemCoreClient.Wrap(c.AnimClock * 26.0f, 44.0f);
                dc.FillEllipse(fx - 26.0f, dropY, 3.0f, 4.5f, teal);
                dc.FillEllipse(fx + 26.0f, dropY + 8.0f, 3.0f, 4.5f, teal);
                dc.DrawText("干冷烧杯凝水珠", fx - 44.0f, 256.0f, 88.0f, 18.0f, "Droid Sans Fallback", 10.2f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else
            {
                dc.DrawText("石油分馏（物理） vs 煤干馏（化学）本质对照", 46.0f, 108.0f, w - 92.0f, 24.0f, "Droid Sans Fallback", 13.5f, cyan);
                dc.FillRoundedRect(46.0f, 148.0f, (w - 112.0f) * 0.48f, 142.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FFF4EFE5"));
                dc.StrokeRoundedRect(46.0f, 148.0f, (w - 112.0f) * 0.48f, 142.0f, 10.0f, 10.0f, cyan, 1.2f);
                dc.DrawText("石油分馏（物理变化）\n利用各组分沸点不同加热分离\n得石油气、汽油、煤油、柴油等\n无新物质生成", 60.0f, 164.0f, (w - 136.0f) * 0.44f, 114.0f, "Droid Sans Fallback", 13.0f, ink);
                dc.FillRoundedRect(64.0f + (w - 112.0f) * 0.48f, 148.0f, (w - 112.0f) * 0.48f, 142.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FFF3EFFB"));
                dc.StrokeRoundedRect(64.0f + (w - 112.0f) * 0.48f, 148.0f, (w - 112.0f) * 0.48f, 142.0f, 10.0f, 10.0f, violet, 1.2f);
                dc.DrawText("煤的干馏（化学变化）\n隔绝空气加强热发生分解转化\n生成焦炭、煤焦油、焦炉气\n有新物质生成", 78.0f + (w - 112.0f) * 0.48f, 164.0f, (w - 136.0f) * 0.44f, 114.0f, "Droid Sans Fallback", 13.0f, ink);
            }
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "氢能燃烧", "2H2 + O2 ==(点燃)== 2H2O  |  化学电池：化学能→电能", true, "绿色能源核心素养");
            return;
        }

        if (sub == 1)
        {
            c.DrawBackdrop(dc, w, h, "9.2 化学与材料 · 有机物与无机含碳例外分拣台");
            dc.FillRoundedRect(26.0f, 86.0f, w - 52.0f, 238.0f, 12.0f, 12.0f, panel);
            dc.StrokeRoundedRect(26.0f, 86.0f, w - 52.0f, 238.0f, 12.0f, 12.0f, violet, 1.4f);
            float halfW = (w - 104.0f) * 0.50f;
            if (!c.ToggleA)
            {
                dc.FillRoundedRect(44.0f, 112.0f, halfW, 190.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FFEBF7F2"));
                dc.StrokeRoundedRect(44.0f, 112.0f, halfW, 190.0f, 10.0f, 10.0f, teal, 1.5f);
                dc.DrawText("有机化合物 ✓", 58.0f, 126.0f, halfW - 28.0f, 22.0f, "Droid Sans Fallback", 13.5f, teal);
                dc.DrawText("• 甲烷 CH4（最简单有机物）\n• 乙醇 C2H5OH、葡萄糖\n• 三大有机合成材料：\n  塑料、合成纤维、合成橡胶", 58.0f, 160.0f, halfW - 28.0f, 122.0f, "Droid Sans Fallback", 11.8f, ink);

                dc.FillRoundedRect(60.0f + halfW, 112.0f, halfW, 190.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FFFBF3E4"));
                dc.StrokeRoundedRect(60.0f + halfW, 112.0f, halfW, 190.0f, 10.0f, 10.0f, amber, 1.5f);
                dc.DrawText("无机含碳例外清单 !", 74.0f + halfW, 126.0f, halfW - 28.0f, 22.0f, "Droid Sans Fallback", 13.5f, amber);
                dc.DrawText("虽含碳元素，但性质与无机物相同：\n• CO、CO2\n• H2CO3（碳酸）\n• CaCO3、Na2CO3 等碳酸盐", 74.0f + halfW, 160.0f, halfW - 28.0f, 122.0f, "Droid Sans Fallback", 11.8f, ink);
            }
            else
            {
                dc.DrawText("天然纤维 vs 合成纤维灼烧鉴别台", 46.0f, 104.0f, w - 92.0f, 24.0f, "Droid Sans Fallback", 13.5f, amber);
                ChemApparatusGfx.DrawAlcoholLamp(dc, 112.0f, 282.0f, 0.85f, true, false, c.AnimClock);
                dc.DrawLine(64.0f, 206.0f, 112.0f, 214.0f, muted, 2.4f);
                dc.DrawText("羊毛线（蛋白质）\n灼烧有烧焦羽毛气味\n灰烬松脆一捏即碎", 156.0f, 166.0f, 178.0f, 80.0f, "Droid Sans Fallback", 11.8f, teal);

                float px2 = w * 0.54f;
                ChemApparatusGfx.DrawAlcoholLamp(dc, px2, 282.0f, 0.85f, true, false, c.AnimClock);
                dc.FillEllipse(px2, 214.0f, 7.0f, 7.0f, ParseUtil.ParseColor("#FF2B3440"));
                dc.DrawText("涤纶（合成纤维）\n灼烧卷曲熔成黑色硬球\n有特殊刺激气味", px2 + 44.0f, 166.0f, 186.0f, 80.0f, "Droid Sans Fallback", 11.8f, violet);
            }
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "有机与无机分类", "CH4/C2H5OH 属有机物  |  CO/CO2/H2CO3/CaCO3 属无机物", true, "三大合成材料与纤维鉴别");
            return;
        }

        if (sub == 2)
        {
            c.DrawBackdrop(dc, w, h, "9.3 化学与人体健康 · 六大营养素与必需元素");
            dc.FillRoundedRect(26.0f, 86.0f, w - 52.0f, 238.0f, 12.0f, 12.0f, panel);
            dc.StrokeRoundedRect(26.0f, 86.0f, w - 52.0f, 238.0f, 12.0f, 12.0f, cyan, 1.4f);
            int el = c.ModeTag % 4;
            string elInfo = el == 0 ? "钙元素 (Ca · 常量)：青少年缺钙患佝偻病，老年人患骨质疏松"
                : (el == 1 ? "铁元素 (Fe · 微量)：血红蛋白核心，缺铁易引发缺铁性贫血"
                : (el == 2 ? "碘元素 (I · 微量)：甲状腺激素组成，缺碘或过量均致甲状腺肿大"
                : "锌元素 (Zn · 微量)：促进生长发育，缺锌致食欲不振、生长迟缓"));
            dc.DrawText("六大营养素：糖类(主供能) · 油脂(备用能) · 蛋白质(构细胞) · 维生素 · 无机盐 · 水", 46.0f, 110.0f, w - 92.0f, 26.0f, "Droid Sans Fallback", 12.0f, cyan);
            dc.FillRoundedRect(46.0f, 154.0f, w - 92.0f, 76.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FFF4EFE5"));
            dc.StrokeRoundedRect(46.0f, 154.0f, w - 92.0f, 76.0f, 10.0f, 10.0f, amber, 1.4f);
            dc.DrawText("当前聚焦元素（点击左侧轮换）：\n" + elInfo, 62.0f, 168.0f, w - 124.0f, 52.0f, "Droid Sans Fallback", 12.6f, amber);
            dc.DrawText("食品安全红线：严禁甲醛浸泡海鲜、亚硝酸钠冒充食盐、食用霉变花生（含黄曲霉素）", 46.0f, 252.0f, w - 92.0f, 36.0f, "Droid Sans Fallback", 11.6f, red);
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "均衡膳食与元素健康", "补钙/补铁/加碘均指宏观“元素”而非单质", true, "远离有害化学物质");
            return;
        }

        // 9.4 Environment: Animated falling raindrops + pH 5.6 acid rain threshold gauge
        bool acidRain = !c.ToggleA;
        float rainPh = acidRain ? 4.4f : 5.6f;
        c.DrawBackdrop(dc, w, h, "9.4 化学与环境保护 · 酸雨 (pH < 5.6) 与白色污染治理");
        dc.FillRoundedRect(26.0f, 86.0f, w - 52.0f, 238.0f, 12.0f, 12.0f, panel);
        dc.StrokeRoundedRect(26.0f, 86.0f, w - 52.0f, 238.0f, 12.0f, 12.0f, acidRain ? red : teal, 1.4f);

        dc.FillEllipse(112.0f, 126.0f, 44.0f, 20.0f, muted);
        dc.FillEllipse(142.0f, 130.0f, 32.0f, 16.0f, muted);
        int rd = 0;
        while (rd < 7)
        {
            float ry = 148.0f + ChemCoreClient.Wrap(c.AnimClock * 68.0f + (float)rd * 20.0f, 136.0f);
            dc.DrawLine(80.0f + (float)rd * 14.0f, ry, 77.0f + (float)rd * 14.0f, ry + 10.0f, acidRain ? red : cyan, 2.0f);
            rd = rd + 1;
        }
        float gx = 214.0f;
        float gw = w - gx - 46.0f;
        dc.DrawText("当前降水 pH = " + ChemCoreClient.Fmt1(rainPh) + (acidRain ? "（酸雨！含 SO2/NO2）" : "（正常雨水，溶有 CO2）"), gx, 112.0f, gw, 26.0f, "Droid Sans Fallback", 13.4f, acidRain ? red : teal);
        dc.FillRoundedRect(gx, 156.0f, gw, 22.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF182C42"));
        float mark56 = gx + gw * (5.6f / 7.5f);
        float ptrRain = gx + gw * (rainPh / 7.5f);
        dc.FillRoundedRect(gx, 156.0f, mark56 - gx, 22.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#55EF4444"));
        dc.DrawLine(mark56, 146.0f, mark56, 188.0f, amber, 2.2f);
        ChemApparatusGfx.DrawSphere3D(dc, ptrRain, 167.0f, 6.5f, ink, ParseUtil.ParseColor("#44FFFFFF"));
        dc.DrawText("酸雨界限 pH = 5.6", mark56 - 48.0f, 192.0f, 112.0f, 16.0f, "Droid Sans Fallback", 10.5f, amber);
        dc.DrawText("• 正常雨水因溶解 CO2 显弱酸性（pH≈5.6），仅 pH < 5.6 才称酸雨\n• 治理：燃煤脱硫减排 SO2、工业废水达标中和、推广可降解塑料减“白色污染”", gx, 224.0f, gw, 76.0f, "Droid Sans Fallback", 11.6f, ink);
        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "绿色化学与环保", "pH < 5.6 称酸雨  |  源头减排 + 垃圾分类 + 可降解材料", !acidRain, acidRain ? "SO2/NO2 致酸雨" : "脱硫减排达标");
    }
}
