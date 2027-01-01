module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// G8B Chapters 6-7 (统计与概率, Stage 6-7) 动态可视化升级版
// 6.1 200点总体抽样舱 · 6.2 截断纵轴欺骗开关 · 6.3 频数/频率联动 · 6.4 严格零缝隙 5 组直方图
// 7.1 事件概率尺 · 7.2 着色扇形转盘+白底深边球 · 7.3 确定性 PRNG 蒙特卡洛收敛模拟
public class MathCh6StatsProbRenderer
{
    public static void Render(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = MathPaperTheme.TealDark();
        uint teal = MathPaperTheme.Emerald();
        uint amber = MathPaperTheme.Amber();
        uint red = MathPaperTheme.CoralText();
        uint violet = MathPaperTheme.Violet();
        uint ink = MathPaperTheme.Ink();
        uint muted = MathPaperTheme.Muted();

        float pose = Math.Clampf(s.PoseParam, 0.0f, 1.0f);
        float topY = s.CounterExampleOn ? 78.0f : 52.0f;
        float panelH = h - topY - 56.0f;

        if (s.Chapter == 7)
        {
            if (s.SubMode == 0)
            {
                // 7.1 Event chambers + [0, 1] Probability ruler pointer
                s.DrawBackdrop(dc, w, h, "7.1 确定事件与随机事件 · 必然(P=1) / 不可能(P=0) / 随机(0<P<1) 与概率尺");
                float bw = (w - 84.0f) / 3.0f; float by = topY + 10.0f; float bh = panelH - 58.0f;
                // Probability ruler [0, 1]
                float ry = topY + panelH - 22.0f; float rx0 = 54.0f; float rw0 = w - 108.0f;
                float pRuler = MathGeomGfx.DragT(s, rx0, rx0 + rw0, pose);
                int sel = pRuler < 0.33f ? 0 : (pRuler < 0.66f ? 1 : 2);
                MathGeomGfx.DrawMiniCard(dc, 26.0f, by, bw, bh, sel == 0 ? red : muted, "不可能事件 (P = 0)", "绝对不会发生：\n• 骰子掷出 7 点\n• 边长 3,3,7 成三角形");
                MathGeomGfx.DrawMiniCard(dc, 26.0f + bw + 16.0f, by, bw, bh, sel == 1 ? amber : muted, "随机事件 (0 < P < 1)", "可能发生也可能不发生：\n• 明天南京会下雨\n• 抛硬币正面朝上");
                MathGeomGfx.DrawMiniCard(dc, 26.0f + (bw + 16.0f) * 2.0f, by, bw, bh, sel == 2 ? teal : muted, "必然事件 (P = 1)", "一定会发生：\n• 标准气压水 100℃ 沸腾\n• 三角形内角和 180°");

                dc.DrawLine(rx0, ry, rx0 + rw0, ry, ink, 2.2f);
                MathGeomGfx.DrawEndpointDot(dc, rx0, ry, 5.5f, red, true);
                MathGeomGfx.DrawEndpointDot(dc, rx0 + rw0, ry, 5.5f, teal, true);
                float px = rx0 + rw0 * pRuler;
                dc.DrawLine(px, ry - 14.0f, px, ry + 4.0f, violet, 2.5f);
                MathGeomGfx.DrawEndpointDot(dc, px, ry, 4.8f, violet, true);
                dc.DrawText("0 (不可能)", rx0 - 20.0f, ry + 7.0f, 70.0f, 14.0f, "Droid Sans Fallback", 9.6f, red);
                dc.DrawText("0.5 (等可能)", rx0 + rw0 * 0.5f - 36.0f, ry + 7.0f, 80.0f, 14.0f, "Droid Sans Fallback", 9.6f, amber, HorizontalAlignment.Center, VerticalAlignment.Top);
                dc.DrawText("1 (必然)", rx0 + rw0 - 44.0f, ry + 7.0f, 68.0f, 14.0f, "Droid Sans Fallback", 9.6f, teal);
                StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 7, s.CurrentStage, "确定事件 = 必然(P=1) ∪ 不可能(P=0) · 拖动滑块移动概率指针", true, "概率 P=" + MathCoreClient.Fmt2(pRuler));
                return;
            }
            if (s.SubMode == 1)
            {
                // 7.2 Colored Spinner (filled radial sectors!) + White-filled dark-stroked balls
                s.DrawBackdrop(dc, w, h, "7.2 可能性的大小 · 着色转盘面积比与白底深边摸球罐");
                int redBalls = 3;
                float ballT = MathGeomGfx.DragT(s, 38.0f, 38.0f + 9.0f * 28.0f, pose);
                if (s.HasCustomDrag || pose > 0.02f) { redBalls = 1 + (int)(ballT * 7.9f); }
                if (redBalls > 9) { redBalls = 9; }
                int whiteBalls = 10 - redBalls;
                float cx = w * 0.24f; float cy = topY + panelH * 0.44f; float r = Math.Minf(58.0f, panelH * 0.34f);

                // Filled pie sectors (24 wedges around 360°)
                int wdg = 24; int wi = 0;
                float redSpan = ((float)redBalls / 10.0f) * 6.283185f;
                while (wi < wdg)
                {
                    float a0 = -1.570796f + 6.283185f * ((float)wi / (float)wdg);
                    float a1 = -1.570796f + 6.283185f * ((float)(wi + 1) / (float)wdg);
                    bool isRed = (a0 + 1.570796f) < redSpan;
                    MathGeomGfx.DrawTri(dc, cx, cy, cx + Math.Cosf(a0) * r, cy + Math.Sinf(a0) * r,
                        cx + Math.Cosf(a1) * r, cy + Math.Sinf(a1) * r,
                        isRed ? ParseUtil.ParseColor("#99C8745B") : ParseUtil.ParseColor("#FFFFFFFF"), 0u, 0.0f);
                    wi = wi + 1;
                }
                dc.StrokeEllipse(cx, cy, r, r, ink, 1.8f);
                dc.DrawLine(cx, cy, cx, cy - r, ink, 1.4f);
                dc.DrawLine(cx, cy, cx + Math.Cosf(-1.570796f + redSpan) * r, cy + Math.Sinf(-1.570796f + redSpan) * r, ink, 1.4f);
                dc.DrawText("红 " + (redBalls * 10) + "%", cx + 6.0f, cy - 22.0f, 52.0f, 14.0f, "Droid Sans Fallback", 9.8f, red);
                dc.DrawText("白 " + (whiteBalls * 10) + "%", cx - 50.0f, cy + 12.0f, 52.0f, 14.0f, "Droid Sans Fallback", 9.8f, ink);

                // Balls row: red solid, WHITE filled with DARK INK stroke!
                float bx = 38.0f; float by = topY + panelH - 20.0f;
                int bi = 0;
                while (bi < 10)
                {
                    float px = bx + (float)bi * 28.0f;
                    if (bi < redBalls)
                    {
                        dc.FillEllipse(px, by, 8.5f, 8.5f, red);
                        dc.StrokeEllipse(px, by, 8.5f, 8.5f, ParseUtil.ParseColor("#FFFFFFFF"), 1.0f);
                    }
                    else
                    {
                        dc.FillEllipse(px, by, 8.5f, 8.5f, MathPaperTheme.GraphBg());
                        dc.StrokeEllipse(px, by, 8.5f, 8.5f, ink, 1.8f);
                    }
                    bi = bi + 1;
                }
                MathGeomGfx.DrawMiniCard(dc, w * 0.50f, topY + 10.0f, w * 0.46f, panelH - 20.0f, s.CounterExampleOn ? red : teal,
                    "等可能概率公式",
                    "• 当前：" + redBalls + " 红 + " + whiteBalls + " 白 = 总共 10 个球\n• P(红) = " + redBalls + "/10 = 0." + redBalls +
                    "\n• ✘ 严防错写成 红:白 = " + redBalls + "/" + whiteBalls + "！\n• 拖动滑块动态调节红球数量与转盘扇区！");
                StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 7, s.CurrentStage, "P = 有利结果数 / 总等可能结果数（白球白底黑边）", !s.CounterExampleOn, "P(红) = " + redBalls + "/10 ✓");
                return;
            }
            // 7.3 Real Seeded PRNG Monte Carlo Convergence Simulator!
            s.DrawBackdrop(dc, w, h, "7.3 频率与概率 · 实时蒙特卡洛抛硬币收敛模拟（N = 10 → 2000）");
            int nTrials = 20 + (int)(pose * 1980.0f);
            float gx0 = 20.0f; float gy0 = topY + 4.0f; float gw0 = w * 0.58f - 20.0f; float gh0 = panelH - 8.0f;
            MathGeomGfx.DrawCoordFrame(dc, gx0, gy0, gw0, gh0, 0.0f, 100.0f, 0.0f, 1.0f, 25.0f, 0.25f, "%N", "频率");
            float ix0 = MathGeomGfx.InnerX(gx0); float iy0 = MathGeomGfx.InnerY(gy0);
            float iw0 = MathGeomGfx.InnerW(gw0); float ih0 = MathGeomGfx.InnerH(gh0);
            float yHalf = MathGeomGfx.MapY(iy0, ih0, 0.0f, 1.0f, 0.5f);
            MathPaperTheme.DrawDashedLine(dc, ix0, yHalf, ix0 + iw0, yHalf, amber, 1.6f, 6.0f);

            // Pure arithmetic LCG PRNG (RealScript has no bitwise & / >>)
            int seed = s.CounterExampleOn ? 7717 : 1337;
            int heads = 0; int k = 1;
            int stepDraw = nTrials > 60 ? (nTrials / 60) : 1;
            float prevX = ix0; float prevY = yHalf;
            bool firstPt = true;
            float lastFreq = 0.5f;
            while (k <= nTrials)
            {
                seed = (seed * 25173 + 13849) % 65536;
                if (seed < 0) { seed = -seed; }
                if (seed >= 32768) { heads = heads + 1; }
                if (k == 1 || k % stepDraw == 0 || k == nTrials)
                {
                    float freq = (float)heads / (float)k;
                    lastFreq = freq;
                    float sx = MathGeomGfx.MapX(ix0, iw0, 0.0f, 100.0f, ((float)k / (float)nTrials) * 100.0f);
                    float sy = MathGeomGfx.MapY(iy0, ih0, 0.0f, 1.0f, freq);
                    if (!firstPt) { dc.DrawLine(prevX, prevY, sx, sy, teal, 2.0f); }
                    prevX = sx; prevY = sy; firstPt = false;
                }
                k = k + 1;
            }
            MathGeomGfx.DrawEndpointDot(dc, prevX, prevY, 4.2f, teal, true);
            MathGeomGfx.DrawMiniCard(dc, w * 0.60f, topY + 6.0f, w * 0.36f, panelH - 12.0f, s.CounterExampleOn ? red : teal,
                "蒙特卡洛试验读数",
                "• 试验次数 N = " + nTrials + "（正面 " + heads + "）\n• 实测频率 = " + MathCoreClient.Fmt2(lastFreq) +
                "\n• 理论概率 P = 0.50\n• 偏差 |f - P| = " + MathCoreClient.Fmt2(Math.Absf(lastFreq - 0.5f)) +
                "\n" + (s.CounterExampleOn ? "✘ 赌徒谬误：连出4正后第5次仍=0.5！" : "• 拖动滑块增大 N，亲眼看折线收敛！"));
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 7, s.CurrentStage, "硬币无记忆 · 大量重复试验下频率稳定于概率 0.5", !s.CounterExampleOn, "N=" + nTrials + " f=" + MathCoreClient.Fmt2(lastFreq));
            return;
        }

        // Ch6 SubMode 0 (6.1 200-dot Population Grid), 1 (6.2 Truncated Y-Axis), 2 (6.3 Linked Freq/Pie), 3 (6.4 Zero-Gap 5-Bar Histogram)
        if (s.SubMode == 0)
        {
            s.DrawBackdrop(dc, w, h, "6.1 普查与抽样调查 · 200 点总体抽样舱（样本容量为纯数字无单位！）");
            int nSample = 20 + (int)(pose * 80.0f);
            bool biased = s.CaseIndex == 1;
            bool destruct = s.CounterExampleOn;
            float gx = 32.0f; float gy = topY + 14.0f; float gapX = 16.0f; float gapY = 14.0f;
            int idx = 0; int row = 0;
            while (row < 10)
            {
                int col = 0;
                while (col < 20)
                {
                    bool picked = biased ? (row < 3 && col < (nSample / 3)) : ((idx * 37) % 200 < nSample);
                    uint cDot = destruct ? red : (picked ? teal : ParseUtil.ParseColor("#FFDAD3C6"));
                    dc.FillEllipse(gx + (float)col * gapX, gy + (float)row * gapY, picked || destruct ? 4.8f : 3.2f, picked || destruct ? 4.8f : 3.2f, cDot);
                    idx = idx + 1;
                    col = col + 1;
                }
                row = row + 1;
            }
            MathGeomGfx.DrawMiniCard(dc, w * 0.52f, topY + 8.0f, w * 0.44f, panelH - 16.0f, destruct ? red : (biased ? amber : teal),
                destruct ? "✘ 破坏性检验禁普查（全毁！）" : (biased ? "⚠ 偏倚抽样（只圈左上角）" : "✓ 随机代表性抽样"),
                "• 总体：全部 200 个对象指标\n• 当前样本容量 n = " + nSample + "（纯数字无单位！）\n• 严禁写成 \"" + nSample + "个/名/户\"\n• 切「构型②」看偏倚抽样，开反例看破坏性普查");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 6, s.CurrentStage, "样本容量为纯数字无单位 · 破坏性检验必用随机抽样", !destruct && !biased, "n = " + nSample);
            return;
        }
        if (s.SubMode == 1)
        {
            // 6.2 Linked charts with Truncated Y-Axis distortion toggle!
            bool trunc = s.CounterExampleOn || pose >= 0.5f;
            s.DrawBackdrop(dc, w, h, trunc
                ? "6.2 统计图的选用 · ⚠ 截断纵轴误导演示（纵轴从 80 起步放大差异！）"
                : "6.2 统计图的选用 · 真实纵轴(从 0 起步)与三图选型");
            float gx = 48.0f; float gy = topY + 24.0f; float gw = w * 0.42f; float gh = panelH - 52.0f;
            float baseV = trunc ? 80.0f : 0.0f;
            float topV = 100.0f;
            dc.DrawLine(gx, gy, gx, gy + gh, trunc ? red : ink, 1.8f);
            dc.DrawLine(gx, gy + gh, gx + gw, gy + gh, ink, 1.8f);
            dc.DrawText("" + (int)baseV, gx - 26.0f, gy + gh - 8.0f, 24.0f, 14.0f, "Consolas", 9.6f, trunc ? red : muted, HorizontalAlignment.Right, VerticalAlignment.Top);
            dc.DrawText("100", gx - 28.0f, gy - 4.0f, 26.0f, 14.0f, "Consolas", 9.6f, muted, HorizontalAlignment.Right, VerticalAlignment.Top);
            float[] vals = new float[3]; vals[0] = 84.0f; vals[1] = 88.0f; vals[2] = 94.0f;
            string[] names = "A班|B班|C班".Split("|");
            int bi = 0;
            while (bi < 3)
            {
                float bw = 42.0f; float bx = gx + 28.0f + (float)bi * (gw * 0.30f);
                float hFrac = (vals[bi] - baseV) / (topV - baseV);
                float bh = gh * hFrac;
                dc.FillRect(bx, gy + gh - bh, bw, bh, bi == 2 ? (trunc ? red : teal) : cyan);
                dc.DrawText(names[bi] + "(" + (int)vals[bi] + ")", bx - 8.0f, gy + gh + 5.0f, bw + 16.0f, 14.0f, "Droid Sans Fallback", 9.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
                bi = bi + 1;
            }
            MathGeomGfx.DrawMiniCard(dc, w * 0.54f, topY + 10.0f, w * 0.42f, panelH - 20.0f, trunc ? red : teal,
                trunc ? "✘ 视觉欺骗警报：纵轴截断！" : "✓ 真实比例 · 三图分工",
                "• 真实成绩仅差 10 分（84 / 88 / 94）\n• " + (trunc ? "截断纵轴从 80 起步后，C 班看起来高了 3.5 倍！" : "拖动滑块或开「反例」切换截断纵轴，秒识陷阱！") +
                "\n• 条形比数量 · 折线看趋势 · 扇形显占比(360°×p)");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 6, s.CurrentStage, "读条形图先查纵轴是否从 0 起步 · 扇形角=360°×占比", !trunc, trunc ? "截断纵轴误导!" : "真实纵轴=0 ✓");
            return;
        }
        if (s.SubMode == 2)
        {
            s.DrawBackdrop(dc, w, h, "6.3 频数和频率 · 动态联动条形与频率守恒（Σ 频率 = 1）");
            float p1 = 0.15f + pose * 0.30f; // adjusts A group dynamically
            float p2 = 0.35f; float p3 = 0.30f; float p4 = 1.0f - p1 - p2 - p3;
            int totalN = 90;
            float bx = 32.0f; float barY = topY + 42.0f; float totalW = w - 64.0f;
            float[] ps = new float[4]; ps[0] = p1; ps[1] = p2; ps[2] = p3; ps[3] = p4;
            uint[] cols = new uint[4]; cols[0] = cyan; cols[1] = MathPaperTheme.Violet(); cols[2] = amber; cols[3] = teal;
            float curX = bx; int k = 0;
            while (k < 4)
            {
                float sw = totalW * ps[k];
                dc.FillRect(curX, barY, sw, 46.0f, cols[k]);
                dc.StrokeRect(curX, barY, sw, 46.0f, MathPaperTheme.GraphBg(), 1.5f);
                dc.DrawText(MathCoreClient.Fmt2(ps[k]), curX, barY + 14.0f, sw, 18.0f, "Consolas", 10.6f, ParseUtil.ParseColor("#FFFFFFFF"), HorizontalAlignment.Center, VerticalAlignment.Top);
                dc.DrawText((int)(ps[k] * 360.0f + 0.5f) + "°", curX, barY + 52.0f, sw, 16.0f, "Consolas", 9.6f, muted, HorizontalAlignment.Center, VerticalAlignment.Top);
                curX = curX + sw;
                k = k + 1;
            }
            dc.DrawText("总样本 n = 90 · 频数和 = 90 · 频率和 = 1.00（严格守恒）", bx, barY + 86.0f, totalW, 20.0f, "Droid Sans Fallback", 12.0f, teal);
            dc.DrawText("已知某组频数 = 18、频率 = 0.20 ⇒ 反推总数 n = 18 ÷ 0.20 = 90（圆心角 = 72°）", bx, barY + 114.0f, totalW, 20.0f, "Droid Sans Fallback", 11.4f, amber);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 6, s.CurrentStage, "频率 = 频数 ÷ 总数 · 各组频率和恒等于 1 · 圆心角=360°×频率", true, "Σ频率 = 1.00 ✓");
            return;
        }

        // 6.4 STRICT ZERO-GAP 5-BAR SQUARE-CORNER HISTOGRAM with draggable score line crossing x = 80!
        s.DrawBackdrop(dc, w, h, "6.4 频数分布直方图 · 严格无缝 5 组矩形与“上限不在内”边界 [a, b)");
        float bx0 = 42.0f; float by0 = topY + panelH - 36.0f; float barW = 54.0f;
        float[] heights = new float[5]; heights[0] = 36.0f; heights[1] = 68.0f; heights[2] = 98.0f; heights[3] = 118.0f; heights[4] = 62.0f;
        string[] labels = "50~60|60~70|70~80|80~90|90~100".Split("|");
        float testScore = (s.HasCustomDrag && s.DragLocalX >= 0.0f)
            ? Math.Clampf(MathGeomGfx.UnmapX(bx0, 5.0f * barW, 50.0f, 100.0f, s.DragLocalX), 50.0f, 99.9f)
            : (55.0f + pose * 43.0f); // default ~80 check
        if (!s.HasCustomDrag && Math.Absf(pose) < 0.01f) { testScore = 80.0f; }
        int hitGrp = testScore < 60.0f ? 0 : (testScore < 70.0f ? 1 : (testScore < 80.0f ? 2 : (testScore < 90.0f ? 3 : 4)));
        dc.DrawLine(bx0 - 10.0f, by0, bx0 + 5.0f * barW + 18.0f, by0, ink, 1.8f);
        int kb = 0;
        while (kb < 5)
        {
            float x = bx0 + (float)kb * barW;
            bool hit = (kb == hitGrp);
            // Zero gap, square corners (FillRect + StrokeRect)
            dc.FillRect(x, by0 - heights[kb], barW, heights[kb], hit ? ParseUtil.ParseColor("#552AC784") : ParseUtil.ParseColor("#301D9CB5"));
            dc.StrokeRect(x, by0 - heights[kb], barW, heights[kb], hit ? teal : cyan, 1.35f);
            dc.DrawText(labels[kb], x - 2.0f, by0 + 7.0f, barW + 4.0f, 14.0f, "Consolas", 8.8f, hit ? teal : muted, HorizontalAlignment.Center, VerticalAlignment.Top);
            kb = kb + 1;
        }
        // Boundary marker line for testScore
        float sxScore = bx0 + ((testScore - 50.0f) / 50.0f) * (5.0f * barW);
        dc.DrawLine(sxScore, topY + 22.0f, sxScore, by0, amber, 2.0f);
        // Explicitly show hollow ) on 80 left and solid [ on 80 right!
        float x80 = bx0 + 3.0f * barW;
        MathGeomGfx.DrawEndpointDot(dc, x80 - 2.0f, by0 - heights[2], 4.2f, red, false);
        MathGeomGfx.DrawEndpointDot(dc, x80 + 2.0f, by0 - heights[3], 4.2f, teal, true);
        dc.DrawText("x=" + MathCoreClient.Fmt1(testScore) + " → 归 [" + (50 + hitGrp * 10) + "," + (60 + hitGrp * 10) + ")", bx0, topY + 4.0f, 240.0f, 16.0f, "Droid Sans Fallback", 10.6f, amber);
        MathGeomGfx.DrawMiniCard(dc, bx0 + 5.0f * barW + 24.0f, topY + 8.0f, w - (bx0 + 5.0f * barW + 44.0f), panelH - 16.0f, s.CounterExampleOn ? red : teal,
            "直方图无缝三铁律",
            "• 5 组矩形紧密无缝、直角贴合\n• 含左不含右 [a, b)：\n  80 分归入 [80, 90) 实心端！\n• 极差 47 组距 10 ⇒ 进一取 5 组");
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 6, s.CurrentStage, "无缝 5 组直方图 · 80 分归入 [80,90)（上限不在内）", !s.CounterExampleOn, "组[" + (50 + hitGrp * 10) + "," + (60 + hitGrp * 10) + ") ✓");
    }
}
