module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// G8B Chapters 6-7 (统计与概率, Stage 6-7) per-section MTSDF vector renderer.
// Ch6: SubMode 0=6.1 Survey/SampleCapacity, 1=6.2 Charts/SectorAngle, 2=6.3 FreqSum=1, 3=6.4 Histogram [a,b)
// Ch7: SubMode 0=7.1 Certain/Impossible/Random, 1=7.2 Chance/AreaRatio, 2=7.3 Large-N Convergence
public class MathCh6StatsProbRenderer
{
    public static void Render(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint royal = ParseUtil.ParseColor("#FF438BFF");
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF8DA8C4");

        float pose = Math.Clampf(s.PoseParam, 0.0f, 1.0f);
        float topY = s.CounterExampleOn ? 78.0f : 52.0f;
        float panelH = h - topY - 56.0f;

        if (s.Chapter == 7)
        {
            if (s.SubMode == 0)
            {
                // 7.1 Certain (P=1) / Impossible (P=0) / Random (0<P<1)
                s.DrawBackdrop(dc, w, h, "7.1 确定事件与随机事件 · 必然(P=1) / 不可能(P=0) / 随机(0<P<1) 三分拣箱");
                float bw = (w - 84.0f) / 3.0f;
                float by = topY + 14.0f;
                float bh = panelH - 28.0f;
                dc.FillRoundedRect(26.0f, by, bw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F2638"));
                dc.StrokeRoundedRect(26.0f, by, bw, bh, 10.0f, 10.0f, teal, 1.6f);
                dc.DrawText("必然事件（确定事件）", 38.0f, by + 12.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, teal);
                dc.DrawText("P = 1（一定发生）\n• 标准大气压水 100℃ 沸腾\n• 三角形内角和 = 180°", 38.0f, by + 42.0f, bw - 24.0f, bh - 50.0f, "Droid Sans Fallback", 11.2f, ink);

                float x2 = 26.0f + bw + 16.0f;
                dc.FillRoundedRect(x2, by, bw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF161C30"));
                dc.StrokeRoundedRect(x2, by, bw, bh, 10.0f, 10.0f, red, 1.6f);
                dc.DrawText("不可能事件（确定事件）", x2 + 12.0f, by + 12.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, red);
                dc.DrawText("P = 0（一定不发生）\n• 三角形内角和 = 360°\n• 边长 3,3,7 围成三角形", x2 + 12.0f, by + 42.0f, bw - 24.0f, bh - 50.0f, "Droid Sans Fallback", 11.2f, ink);

                float x3 = x2 + bw + 16.0f;
                dc.FillRoundedRect(x3, by, bw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF10243C"));
                dc.StrokeRoundedRect(x3, by, bw, bh, 10.0f, 10.0f, amber, 1.6f);
                dc.DrawText("随机事件（不确定）", x3 + 12.0f, by + 12.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, amber);
                dc.DrawText("0 < P < 1（可能发生）\n• 明天南京会下雨\n• 抛骰子点数为 6", x3 + 12.0f, by + 42.0f, bw - 24.0f, bh - 50.0f, "Droid Sans Fallback", 11.2f, ink);
                StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 7, s.CurrentStage, "确定事件 = 必然事件(P=1) ∪ 不可能事件(P=0)", true, "事件分类 ✓");
                return;
            }
            if (s.SubMode == 1)
            {
                // 7.2 Equal-Chance Balls (3 red, 7 white -> 3/10) & Spinner Area Ratio
                s.DrawBackdrop(dc, w, h, "7.2 可能性的大小 · 等可能摸球（3红7白 ⇒ 3/10）与转盘面积比");
                float cx = w * 0.25f; float cy = topY + panelH * 0.50f; float r = 64.0f;
                dc.StrokeEllipse(cx, cy, r, r, cyan, 2.2f);
                dc.DrawLine(cx, cy, cx + r, cy, amber, 2.0f);
                dc.DrawLine(cx, cy, cx - r * 0.31f, cy - r * 0.95f, red, 2.0f); // ~108 deg = 30%
                dc.DrawText("红区 30%", cx + 10.0f, cy - 36.0f, 64.0f, 16.0f, "Droid Sans Fallback", 10.8f, red);
                dc.DrawText("白区 70%", cx - 48.0f, cy + 16.0f, 68.0f, 16.0f, "Droid Sans Fallback", 10.8f, teal);
                // Balls bar
                float bx = 36.0f; float by = topY + panelH - 28.0f;
                int bi = 0;
                while (bi < 10)
                {
                    dc.FillEllipse(bx + (float)bi * 24.0f, by, 7.0f, 7.0f, bi < 3 ? red : ink);
                    bi = bi + 1;
                }
                float rx = w * 0.50f; float rw = w * 0.46f;
                dc.FillRoundedRect(rx, topY + 12.0f, rw, panelH - 24.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
                dc.StrokeRoundedRect(rx, topY + 12.0f, rw, panelH - 24.0f, 10.0f, 10.0f, s.CounterExampleOn ? red : teal, 1.3f);
                dc.DrawText("等可能计算铁律", rx + 12.0f, topY + 22.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
                dc.DrawText("• 3 红 + 7 白 = 总共 10 个等可能球\n• P(红) = 3 / 10 = 0.3（严防错写 3/7！）\n• 掷骰子点数 > 4：有利 {5,6} 共 2/6 = 1/3\n• 公平性：双方获胜概率严格相等", rx + 12.0f, topY + 52.0f, rw - 24.0f, 118.0f, "Droid Sans Fallback", 11.4f, ink);
                StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 7, s.CurrentStage, "P = 有利结果数 / 总等可能结果数 = 3/10", !s.CounterExampleOn, "可能性 = 3/10 ✓");
                return;
            }
            // 7.3 Probability: 10-trial oscillation vs 5000-trial convergence to 0.5
            s.DrawBackdrop(dc, w, h, "7.3 频率与概率 · 10 次波动 vs 5000 次大数收敛曲线（破除赌徒谬误）");
            float gx0 = 54.0f; float gy0 = topY + panelH - 36.0f; float gw = w * 0.52f; float gh = panelH - 56.0f;
            dc.DrawLine(gx0, gy0, gx0 + gw, gy0, ink, 1.8f);
            dc.DrawLine(gx0, gy0 - gh, gx0, gy0, ink, 1.8f);
            float yHalf = gy0 - gh * 0.5f;
            dc.DrawLine(gx0, yHalf, gx0 + gw, yHalf, amber, 1.6f);
            dc.DrawText("理论概率 P = 0.5", gx0 + gw - 110.0f, yHalf - 20.0f, 112.0f, 16.0f, "Droid Sans Fallback", 10.8f, amber);
            int segs = 20; int i = 0;
            while (i < segs)
            {
                float t0 = (float)i / (float)segs; float t1 = (float)(i + 1) / (float)segs;
                float amp0 = 0.42f / (1.0f + t0 * 12.0f); float amp1 = 0.42f / (1.0f + t1 * 12.0f);
                dc.DrawLine(gx0 + t0 * gw, yHalf - gh * amp0 * Math.Sinf(t0 * 18.0f + 0.6f), gx0 + t1 * gw, yHalf - gh * amp1 * Math.Sinf(t1 * 18.0f + 0.6f), teal, 2.4f);
                i = i + 1;
            }
            dc.DrawText("10 次(剧烈震荡)", gx0 + 4.0f, gy0 + 8.0f, 112.0f, 16.0f, "Droid Sans Fallback", 10.2f, red);
            dc.DrawText("5000 次(稳定趋近 0.5)", gx0 + gw - 134.0f, gy0 + 8.0f, 140.0f, 16.0f, "Droid Sans Fallback", 10.2f, teal);
            float rx7 = gx0 + gw + 26.0f; float rw7 = w - rx7 - 24.0f;
            dc.FillRoundedRect(rx7, topY + 10.0f, rw7, panelH - 20.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(rx7, topY + 10.0f, rw7, panelH - 20.0f, 10.0f, 10.0f, royal, 1.3f);
            dc.DrawText("独立试验与大数定律", rx7 + 12.0f, topY + 20.0f, rw7 - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.DrawText("• 连出 4 次正面后第 5 次\n  正面概率仍严格 = 0.5！\n• 试验次数 n 越大，频率越\n  稳定在概率 P 附近\n• 20 球白球频率 0.30 ⇒ 约 6 球", rx7 + 12.0f, topY + 52.0f, rw7 - 24.0f, 120.0f, "Droid Sans Fallback", 11.4f, ink);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 7, s.CurrentStage, "硬币无记忆 · 大量重复试验频率稳定值估概率", !s.CounterExampleOn, pose >= 0.5f ? "5000次收敛 ✓" : "概率演练");
            return;
        }

        // Ch6 SubMode 0 (6.1), 1 (6.2), 2 (6.3), 3 (6.4)
        if (s.SubMode == 0)
        {
            s.DrawBackdrop(dc, w, h, "6.1 普查与抽样调查 · 总体/个体/样本/样本容量（纯数字无单位！）");
            float cw = (w - 92.0f) * 0.25f; float by = topY + 18.0f; float bh = panelH - 36.0f;
            string[] heads = "总体|个体|样本|样本容量 ★".Split("|");
            string[] desc = "全校 1200 名\n学生的数学成绩\n（全部指标集合）|每 1 名学生的\n数学成绩\n（单个考察对象）|抽取的 200 名\n学生的数学成绩\n（部分指标集合）|200（纯数字！）\n✘ 禁写 200名学生\n无任何单位！".Split("|");
            int ci = 0;
            while (ci < 4)
            {
                float cx = 24.0f + (float)ci * (cw + 14.0f);
                uint bcol = ci == 3 ? (s.CounterExampleOn ? red : teal) : cyan;
                dc.FillRoundedRect(cx, by, cw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
                dc.StrokeRoundedRect(cx, by, cw, bh, 10.0f, 10.0f, bcol, ci == 3 ? 1.8f : 1.2f);
                dc.DrawText(heads[ci], cx + 10.0f, by + 12.0f, cw - 20.0f, 20.0f, "Droid Sans Fallback", 12.0f, bcol);
                dc.DrawText(desc[ci], cx + 10.0f, by + 44.0f, cw - 20.0f, bh - 54.0f, "Droid Sans Fallback", 11.0f, ink);
                ci = ci + 1;
            }
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 6, s.CurrentStage, "样本容量 = 200（纯数字无单位）· 破坏性检验用抽样", !s.CounterExampleOn, "样本容量 ✓");
            return;
        }
        if (s.SubMode == 1)
        {
            s.DrawBackdrop(dc, w, h, "6.2 统计图的选用 · 条形(数量) / 扇形(占比 360°×25%=90°) / 折线(趋势)");
            float bw = (w - 84.0f) / 3.0f; float by = topY + 14.0f; float bh = panelH - 28.0f;
            // Bar chart card
            dc.FillRoundedRect(26.0f, by, bw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(26.0f, by, bw, bh, 10.0f, 10.0f, cyan, 1.3f);
            dc.DrawText("条形统计图：比具体数量", 38.0f, by + 10.0f, bw - 24.0f, 18.0f, "Droid Sans Fallback", 11.8f, cyan);
            dc.FillRoundedRect(46.0f, by + bh - 56.0f, 28.0f, 40.0f, 2.0f, 2.0f, royal);
            dc.FillRoundedRect(86.0f, by + bh - 86.0f, 28.0f, 70.0f, 2.0f, 2.0f, teal);
            dc.FillRoundedRect(126.0f, by + bh - 68.0f, 28.0f, 52.0f, 2.0f, 2.0f, amber);
            // Pie chart card
            float x2 = 26.0f + bw + 16.0f;
            dc.FillRoundedRect(x2, by, bw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F2638"));
            dc.StrokeRoundedRect(x2, by, bw, bh, 10.0f, 10.0f, teal, 1.5f);
            dc.DrawText("扇形统计图：显占比百分比", x2 + 12.0f, by + 10.0f, bw - 24.0f, 18.0f, "Droid Sans Fallback", 11.8f, teal);
            float pcx = x2 + bw * 0.5f; float pcy = by + bh * 0.58f;
            dc.StrokeEllipse(pcx, pcy, 44.0f, 44.0f, teal, 2.0f);
            dc.DrawLine(pcx, pcy, pcx + 44.0f, pcy, amber, 2.0f);
            dc.DrawLine(pcx, pcy, pcx, pcy - 44.0f, amber, 2.0f);
            dc.DrawText("25% → 90°", pcx + 6.0f, pcy - 28.0f, 70.0f, 16.0f, "Consolas", 10.5f, amber);
            // Line chart card
            float x3 = x2 + bw + 16.0f;
            dc.FillRoundedRect(x3, by, bw, bh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(x3, by, bw, bh, 10.0f, 10.0f, amber, 1.3f);
            dc.DrawText("折线统计图：看增减趋势", x3 + 12.0f, by + 10.0f, bw - 24.0f, 18.0f, "Droid Sans Fallback", 11.8f, amber);
            dc.DrawLine(x3 + 22.0f, by + bh - 26.0f, x3 + 66.0f, by + bh - 62.0f, amber, 2.4f);
            dc.DrawLine(x3 + 66.0f, by + bh - 62.0f, x3 + 114.0f, by + bh - 44.0f, amber, 2.4f);
            dc.DrawLine(x3 + 114.0f, by + bh - 44.0f, x3 + bw - 24.0f, by + bh - 88.0f, teal, 2.4f);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 6, s.CurrentStage, "扇形圆心角 = 360° × 百分比 · 谨防纵轴不从0起步误导", true, "三图选型 ✓");
            return;
        }
        if (s.SubMode == 2)
        {
            s.DrawBackdrop(dc, w, h, "6.3 频数和频率 · 总数 n = 频数÷频率（18÷0.20=90）与频率守恒 Σ=1");
            float bx = 34.0f; float barY = topY + 46.0f; float totalW = w - 68.0f;
            float w1 = totalW * 0.15f; float w2 = totalW * 0.35f; float w3 = totalW * 0.30f; float w4 = totalW * 0.20f;
            dc.FillRoundedRect(bx, barY, w1 - 3.0f, 44.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#55438BFF"));
            dc.FillRoundedRect(bx + w1, barY, w2 - 3.0f, 44.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#5538E2FF"));
            dc.FillRoundedRect(bx + w1 + w2, barY, w3 - 3.0f, 44.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#55FFB65E"));
            dc.FillRoundedRect(bx + w1 + w2 + w3, barY, w4, 44.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#663FE0C0"));
            dc.DrawText("0.15", bx + 14.0f, barY + 13.0f, 48.0f, 18.0f, "Consolas", 12.0f, ink);
            dc.DrawText("0.35", bx + w1 + w2 * 0.4f, barY + 13.0f, 48.0f, 18.0f, "Consolas", 12.0f, ink);
            dc.DrawText("0.30", bx + w1 + w2 + w3 * 0.4f, barY + 13.0f, 48.0f, 18.0f, "Consolas", 12.0f, ink);
            dc.DrawText("0.20 (补全)", bx + w1 + w2 + w3 + 10.0f, barY + 13.0f, 92.0f, 18.0f, "Droid Sans Fallback", 11.2f, teal);
            dc.DrawText("各组频率之和 = 0.15 + 0.35 + 0.30 + 0.20 = 1.00（100% 严格守恒）", bx, barY + 62.0f, totalW, 22.0f, "Droid Sans Fallback", 12.5f, teal);
            dc.DrawText("反推样本总数：若某组频数 = 18、频率 = 0.20 ⇒ 总数 n = 18 ÷ 0.20 = 90！", bx, barY + 94.0f, totalW, 22.0f, "Droid Sans Fallback", 12.5f, amber);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 6, s.CurrentStage, "频率 = 频数 / 总数 · 各组频率和恒等于 1", true, "n = 90 ✓");
            return;
        }

        // 6.4 Histogram with [a, b) left-closed boundary
        s.DrawBackdrop(dc, w, h, "6.4 频数分布直方图 · 连续无缝分组与“上限不在内”边界（80 分归 [80,90)）");
        float bx0 = 48.0f; float by0 = topY + panelH - 36.0f; float barW = 68.0f;
        float[] heights = new float[4]; heights[0] = 48.0f; heights[1] = 84.0f; heights[2] = 112.0f; heights[3] = 66.0f;
        string[] labels = "60~70|70~80|80~90|90~100".Split("|");
        dc.DrawLine(bx0 - 10.0f, by0, bx0 + 4.0f * barW + 24.0f, by0, ink, 1.8f);
        int k = 0;
        while (k < 4)
        {
            float x = bx0 + (float)k * barW;
            bool hit = (k == 2);
            dc.FillRoundedRect(x, by0 - heights[k], barW - 2.0f, heights[k], 2.0f, 2.0f, hit ? ParseUtil.ParseColor("#663FE0C0") : ParseUtil.ParseColor("#44438BFF"));
            dc.StrokeRoundedRect(x, by0 - heights[k], barW - 2.0f, heights[k], 2.0f, 2.0f, hit ? teal : cyan, 1.5f);
            dc.DrawText(labels[k], x + 8.0f, by0 + 8.0f, barW - 6.0f, 16.0f, "Consolas", 10.5f, hit ? teal : muted);
            k = k + 1;
        }
        float b80 = bx0 + 2.0f * barW;
        dc.DrawLine(b80, topY + 24.0f, b80, by0, amber, 2.0f);
        dc.DrawText("80分 → 归 [80,90) ✓", b80 - 12.0f, topY + 6.0f, 136.0f, 16.0f, "Droid Sans Fallback", 10.8f, amber);
        float rx2 = bx0 + 4.0f * barW + 38.0f; float rw2 = w - rx2 - 24.0f;
        dc.FillRoundedRect(rx2, topY + 10.0f, rw2, panelH - 20.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
        dc.StrokeRoundedRect(rx2, topY + 10.0f, rw2, panelH - 20.0f, 10.0f, 10.0f, s.CounterExampleOn ? red : royal, 1.3f);
        dc.DrawText("直方图三铁律", rx2 + 12.0f, topY + 20.0f, rw2 - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
        dc.DrawText("• 横轴连续等距分组、柱体紧密无缝\n• 分组边界：含左不含右 [a, b)\n• 80 分严格归入 80~90 组\n• 极差 47 组距 10 ⇒ 进一取 5 组", rx2 + 12.0f, topY + 52.0f, rw2 - 24.0f, 122.0f, "Droid Sans Fallback", 11.4f, ink);
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 6, s.CurrentStage, "直方图上限不在内 [80,90) · 进一法定组数", !s.CounterExampleOn, "直方图边界 ✓");
    }
}
