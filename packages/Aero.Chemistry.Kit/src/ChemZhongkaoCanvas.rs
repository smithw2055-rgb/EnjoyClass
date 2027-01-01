// @aero-asset guid=f6c94d22-7b31-4e8f-a245-9e3a7b012d02
module Aero.Chemistry.Kit;

import Aero.UI;
import RealScript.Math;

// Dedicated interactive MTSDF vector diagram stage for all 8 Jiangsu Zhongkao Chemistry Capstone Models (ZK-C01..ZK-C08).
public class ChemZhongkaoCanvas : CustomDrawElement
{
    public int ModelIndex { get; set; } = 0;       // 0..7 -> ZK-C01..ZK-C08
    public int CurrentStage { get; set; } = 0;     // 0=审题译码, 1=流程构造, 2=满分步骤, 3=避坑安检
    public bool AuxReveal { get; set; } = true;    // show ion tags / equations / curve markers
    public int CaseIndex { get; set; } = 0;        // 0 or 1: dual-state / scheme toggle
    public bool CounterExampleOn { get; set; } = false;

    private float _t = 0.0f;

    private float Phase()
    {
        float cycles = _t * 0.32f;
        return cycles - (float)(int)cycles;
    }
    private void Probe(DrawingContext dc, float x, float x1, float y1, float x2, float y2, uint color)
    {
        if (x >= x1 && x <= x2)
        {
            dc.FillEllipse(x, y1 + (y2 - y1) * (x - x1) / (x2 - x1), 5.0f, 5.0f, color);
        }
    }

    public override string GetTypeName() { return "Aero.Chemistry.Kit.ChemZhongkaoCanvas"; }

    public void StepAnim(float dt)
    {
        _t = _t + dt;
        if (_t > 600.0f) { _t = 0.0f; }
        this.InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 60.0f || h < 60.0f) { return; }

        uint bg = ParseUtil.ParseColor("#FF0B1324");
        uint grid = ParseUtil.ParseColor("#FF16213A");
        uint border = ParseUtil.ParseColor("#FF4A3478");
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, bg);

        float gx = 28.0f;
        while (gx < w) { dc.DrawLine(gx, 0.0f, gx, h, grid, 0.7f); gx = gx + 28.0f; }
        float gy = 28.0f;
        while (gy < h) { dc.DrawLine(0.0f, gy, w, gy, grid, 0.7f); gy = gy + 28.0f; }
        dc.StrokeRoundedRect(0.5f, 0.5f, w - 1.0f, h - 1.0f, 10.0f, 10.0f, border, 1.2f);

        if (ModelIndex == 0) { DrawC01ProcessFlow(dc, w, h); }
        else if (ModelIndex == 1) { DrawC02GasApparatus(dc, w, h); }
        else if (ModelIndex == 2) { DrawC03InferenceNet(dc, w, h); }
        else if (ModelIndex == 3) { DrawC04MetalZones(dc, w, h); }
        else if (ModelIndex == 4) { DrawC05SolubilityCurve(dc, w, h); }
        else if (ModelIndex == 5) { DrawC06NaOHSpoilTest(dc, w, h); }
        else if (ModelIndex == 6) { DrawC07SensorCurves(dc, w, h); }
        else { DrawC08StoichDiff(dc, w, h); }

        if (CounterExampleOn) { DrawPitfallBanner(dc, w, h); }
    }

    private void DrawArrow(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick)
    {
        dc.DrawLine(x0, y0, x1, y1, col, thick);
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 1.0f) { return; }
        float ux = dx / len;
        float uy = dy / len;
        dc.DrawLine(x1, y1, x1 - ux * 7.5f - uy * 4.0f, y1 - uy * 7.5f + ux * 4.0f, col, thick);
        dc.DrawLine(x1, y1, x1 - ux * 7.5f + uy * 4.0f, y1 - uy * 7.5f - ux * 4.0f, col, thick);
    }

    private void DrawPitfallBanner(DrawingContext dc, float w, float h)
    {
        string msg = "注意 易错陷阱：";
        if (ModelIndex == 0) { msg = "注意 反例陷阱：Na₂CO₃ 绝不能加在 BaCl₂ 之前；且必须先过滤 4 种沉淀后再加稀盐酸！"; }
        else if (ModelIndex == 1) { msg = "注意 反例陷阱：必须「先除杂(NaHCO₃)后干燥(浓H₂SO₄)」；排水法集气一律「短进长出」！"; }
        else if (ModelIndex == 2) { msg = "注意 反例陷阱：3CO + Fe₂O₃ =高温= 2Fe + 3CO₂ 中反应物已有气体，CO₂ 绝不标 ↑ 且条件写高温！"; }
        else if (ModelIndex == 3) { msg = "注意 反例陷阱：滤液呈蓝色时仍可能不含 AgNO₃；Fe 换 Ag 和 Cu 均使溶液质量减小！"; }
        else if (ModelIndex == 4) { msg = "注意 反例陷阱：60g 甲入 50g 水仅溶 55g，溶液质量 105g（不是 110g）；熟石灰升温才析晶！"; }
        else if (ModelIndex == 5) { msg = "注意 反例陷阱：检验部分变质严禁用 Ca(OH)₂（新生成 NaOH 干扰），且 CaCl₂ 必须注明「过量」！"; }
        else if (ModelIndex == 6) { msg = "注意 反例陷阱：横坐标是「加酸质量」时起始段重合；HCl+CuCl₂ 加 NaOH 起点必须有一段 0 沉淀平台！"; }
        else { msg = "注意 反例陷阱：算滤液质量分数时分母必须扣掉 2.5g 不溶杂质（105.6g 而非 108.1g）！"; }

        dc.FillRoundedRect(12.0f, h - 36.0f, w - 24.0f, 28.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#E84A1424"));
        dc.StrokeRoundedRect(12.0f, h - 36.0f, w - 24.0f, 28.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFB63B32"), 1.3f);
        FormulaDraw.Text(dc, msg, 20.0f, h - 32.0f, w - 40.0f, 22.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FF8C2F24"), HorizontalAlignment.Left, VerticalAlignment.Center);
    }

    // ZK-C01: Crude salt purification industrial flow
    private void DrawC01ProcessFlow(DrawingContext dc, float w, float h)
    {
        uint purp = ParseUtil.ParseColor("#FF6847C4");
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");

        float y = 66.0f;
        float bw = (w - 96.0f) / 4.0f;
        float x0 = 20.0f;
        float x1 = x0 + bw + 18.0f;
        float x2 = x1 + bw + 18.0f;
        float x3 = x2 + bw + 18.0f;

        FormulaDraw.Text(dc, CaseIndex == 0 ? "方案①（正确）：BaCl₂ → NaOH → Na₂CO₃ → 过滤 → 稀盐酸" : "方案②（错误演示）：先加稀盐酸未过滤 → 3种沉淀重溶失败！", 20.0f, 18.0f, w - 40.0f, 24.0f, "Droid Sans Fallback", 12.2f, CaseIndex == 0 ? teal : red, HorizontalAlignment.Left, VerticalAlignment.Center);

        // Node 1
        dc.FillRoundedRect(x0, y, bw, 56.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF192442"));
        dc.StrokeRoundedRect(x0, y, bw, 56.0f, 8.0f, 8.0f, purp, 1.5f);
        if (AuxReveal) { FormulaDraw.Text(dc, "粗盐溶解\nMg²⁺ Ca²⁺ SO₄²⁻", x0 + 4.0f, y + 8.0f, bw - 8.0f, 40.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Center); }

        DrawArrow(dc, x0 + bw + 2.0f, y + 28.0f, x1 - 3.0f, y + 28.0f, cyan, 1.8f);

        // Node 2
        dc.FillRoundedRect(x1, y, bw, 56.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF241B44"));
        dc.StrokeRoundedRect(x1, y, bw, 56.0f, 8.0f, 8.0f, amber, 1.5f);
        if (AuxReveal) { FormulaDraw.Text(dc, "过量 BaCl₂ → NaOH\n再加过量 Na₂CO₃", x1 + 4.0f, y + 8.0f, bw - 8.0f, 40.0f, "Droid Sans Fallback", 10.6f, amber, HorizontalAlignment.Center, VerticalAlignment.Center); }

        DrawArrow(dc, x1 + bw + 2.0f, y + 28.0f, x2 - 3.0f, y + 28.0f, cyan, 1.8f);

        // Node 3
        dc.FillRoundedRect(x2, y, bw, 56.0f, 8.0f, 8.0f, CaseIndex == 0 ? ParseUtil.ParseColor("#FF143642") : ParseUtil.ParseColor("#FF421822"));
        dc.StrokeRoundedRect(x2, y, bw, 56.0f, 8.0f, 8.0f, CaseIndex == 0 ? teal : red, 1.6f);
        FormulaDraw.Text(dc, CaseIndex == 0 ? "过滤（4种沉淀）\nBaSO₄/CaCO₃..." : "跳过过滤加 HCl\nCaCO₃/Mg(OH)₂溶!", x2 + 4.0f, y + 8.0f, bw - 8.0f, 40.0f, "Droid Sans Fallback", 10.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        DrawArrow(dc, x2 + bw + 2.0f, y + 28.0f, x3 - 3.0f, y + 28.0f, cyan, 1.8f);

        // Node 4
        dc.FillRoundedRect(x3, y, bw, 56.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF153448"));
        dc.StrokeRoundedRect(x3, y, bw, 56.0f, 8.0f, 8.0f, cyan, 1.5f);
        FormulaDraw.Text(dc, CaseIndex == 0 ? "适量稀盐酸\n蒸发得精盐NaCl" : "杂质离子重现\n提纯失败", x3 + 4.0f, y + 8.0f, bw - 8.0f, 40.0f, "Droid Sans Fallback", 10.5f, cyan, HorizontalAlignment.Center, VerticalAlignment.Center);
        float progress = Phase() * 4.0f;
        int step = (int)progress;
        float left = x0 + (bw + 18.0f) * (float)step;
        uint active = CaseIndex == 1 && step >= 2 ? red : amber;
        dc.StrokeRoundedRect(left, y, bw, 56.0f, 8.0f, 8.0f, active, 3.0f);
        dc.FillRect(left, y + 60.0f, bw * (progress - (float)step), 3.0f, active);

        // Bottom summary box
        dc.FillRoundedRect(20.0f, y + 72.0f, w - 40.0f, h - y - 118.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA131C33"));
        dc.StrokeRoundedRect(20.0f, y + 72.0f, w - 40.0f, h - y - 118.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF384C72"), 1.0f);
        if (AuxReveal) { FormulaDraw.Text(dc, "四沉淀清点：① BaSO₄↓  ② Mg(OH)₂↓  ③ CaCO₃↓  ④ BaCO₃↓ （后三者溶于稀盐酸）", 30.0f, y + 80.0f, w - 60.0f, 20.0f, "Droid Sans Fallback", 11.2f, purp, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "铁律口诀：Na₂CO₃ 必在 BaCl₂ 之后（除 Ca²⁺ 与过量 Ba²⁺）；过滤后再加稀盐酸除 OH⁻、CO₃²⁻。", 30.0f, y + 104.0f, w - 60.0f, 20.0f, "Droid Sans Fallback", 11.0f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
    }

    // ZK-C02: Gas prep + scrub + dry + universal bottle
    private void DrawC02GasApparatus(DrawingContext dc, float w, float h)
    {
        uint purp = ParseUtil.ParseColor("#FF6847C4");
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint ink = ParseUtil.ParseColor("#FF1F252B");

        FormulaDraw.Text(dc, CaseIndex == 0 ? "模式①：CO₂ 纯净干燥收集（空万能瓶：长管 a 进、短管 b 出）" : "模式②：对比排水法（以 O₂ 为例，不能用于收集干燥 CO₂）", 18.0f, 16.0f, w - 36.0f, 22.0f, "Droid Sans Fallback", 11.8f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);

        float by = 60.0f;
        float bh = h - 112.0f;
        float bw = (w - 92.0f) / 3.0f;
        float x0 = 20.0f;
        float x1 = x0 + bw + 26.0f;
        float x2 = x1 + bw + 26.0f;

        if (CaseIndex == 0)
        {
        // Bottle 1: NaHCO3
        dc.FillRoundedRect(x0, by, bw, bh, 8.0f, 8.0f, ParseUtil.ParseColor("#FF142238"));
        dc.FillRect(x0 + 3.0f, by + bh * 0.48f, bw - 6.0f, bh * 0.50f, ParseUtil.ParseColor("#4438E2FF"));
        dc.StrokeRoundedRect(x0, by, bw, bh, 8.0f, 8.0f, cyan, 1.5f);
        dc.DrawLine(x0 + bw * 0.30f, by - 14.0f, x0 + bw * 0.30f, by + bh * 0.82f, ink, 2.0f);
        dc.DrawLine(x0 + bw * 0.72f, by - 14.0f, x0 + bw * 0.72f, by + bh * 0.22f, ink, 2.0f);
        if (AuxReveal) { FormulaDraw.Text(dc, "① 饱和NaHCO₃\n除 HCl (长进短出)", x0 + 4.0f, by + bh * 0.52f, bw - 8.0f, 36.0f, "Droid Sans Fallback", 10.4f, ink, HorizontalAlignment.Center, VerticalAlignment.Center); }

        DrawArrow(dc, x0 + bw + 2.0f, by + 20.0f, x1 - 3.0f, by + 20.0f, amber, 1.8f);

        // Bottle 2: Conc H2SO4
        dc.FillRoundedRect(x1, by, bw, bh, 8.0f, 8.0f, ParseUtil.ParseColor("#FF221E38"));
        dc.FillRect(x1 + 3.0f, by + bh * 0.48f, bw - 6.0f, bh * 0.50f, ParseUtil.ParseColor("#44FFB84D"));
        dc.StrokeRoundedRect(x1, by, bw, bh, 8.0f, 8.0f, amber, 1.5f);
        dc.DrawLine(x1 + bw * 0.30f, by - 14.0f, x1 + bw * 0.30f, by + bh * 0.82f, ink, 2.0f);
        dc.DrawLine(x1 + bw * 0.72f, by - 14.0f, x1 + bw * 0.72f, by + bh * 0.22f, ink, 2.0f);
        if (AuxReveal) { FormulaDraw.Text(dc, "② 浓硫酸\n干燥吸水 (放最后)", x1 + 4.0f, by + bh * 0.52f, bw - 8.0f, 36.0f, "Droid Sans Fallback", 10.4f, amber, HorizontalAlignment.Center, VerticalAlignment.Center); }

        DrawArrow(dc, x1 + bw + 2.0f, by + 20.0f, x2 - 3.0f, by + 20.0f, teal, 1.8f);

        }
        else
        {
            FormulaDraw.Text(dc, "另一个实验：排水法收集氧气", x0, by + 12.0f, bw * 2.0f, 22.0f, "Droid Sans Fallback", 13.0f, cyan);
            if (AuxReveal) { FormulaDraw.Text(dc, "瓶内预先装满水，氧气由短管 b 进入。\n水从长管 a 排出，水面逐渐降低。\n收集到的气体含有水蒸气。", x0, by + 52.0f, bw * 2.0f, 84.0f, "Droid Sans Fallback", 12.0f, ink); }
        }
        // Bottle 3: Universal bottle a/b
        dc.FillRoundedRect(x2, by, bw, bh, 8.0f, 8.0f, ParseUtil.ParseColor("#FF142838"));
        if (CaseIndex == 1)
        {
            float level = 0.02f + 0.77f * Phase();
            dc.FillRect(x2 + 3.0f, by + bh * level, bw - 6.0f, bh * (0.98f - level), ParseUtil.ParseColor("#5526A8E0"));
        }
        dc.StrokeRoundedRect(x2, by, bw, bh, 8.0f, 8.0f, teal, 1.6f);
        dc.DrawLine(x2 + bw * 0.30f, by - 14.0f, x2 + bw * 0.30f, by + bh * 0.82f, CaseIndex == 0 ? teal : ink, 2.2f);
        dc.DrawLine(x2 + bw * 0.72f, by - 14.0f, x2 + bw * 0.72f, by + bh * 0.22f, CaseIndex == 1 ? teal : ink, 2.2f);
        if (AuxReveal) { FormulaDraw.Text(dc, "a长", x2 + bw * 0.14f, by - 26.0f, 34.0f, 16.0f, "Droid Sans Fallback", 10.5f, teal, HorizontalAlignment.Center, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "b短", x2 + bw * 0.58f, by - 26.0f, 34.0f, 16.0f, "Droid Sans Fallback", 10.5f, purp, HorizontalAlignment.Center, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, CaseIndex == 0 ? "③ 空瓶集 CO₂\na 进 b 出" : "③ 装满水集气\nb 进 a 出水", x2 + 4.0f, by + bh * 0.52f, bw - 8.0f, 36.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Center); }

        // Bubble animation
        if (CaseIndex == 1) { return; }
        float bubbleY = by + bh * 0.78f - ((_t * 28.0f) - (float)((int)(_t * 28.0f) / 36) * 36.0f);
        dc.StrokeEllipse(x0 + bw * 0.30f, bubbleY, 3.5f, 3.5f, cyan, 1.2f);
        dc.StrokeEllipse(x1 + bw * 0.30f, bubbleY, 3.5f, 3.5f, amber, 1.2f);
    }

    // ZK-C03: Calcium-Carbon-Iron inference network
    private void DrawC03InferenceNet(DrawingContext dc, float w, float h)
    {
        uint purp = ParseUtil.ParseColor("#FF6847C4");
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint red = ParseUtil.ParseColor("#FFFF7A6B");
        uint ink = ParseUtil.ParseColor("#FF1F252B");

        float cxL = w * 0.22f;
        float cxM = w * 0.50f;
        float cxR = w * 0.80f;
        float yTop = 52.0f;
        float yBot = h - 76.0f;

        // Nodes
        DrawNodeBox(dc, cxL - 44.0f, yTop - 18.0f, 88.0f, 36.0f, (CaseIndex == 0 ? "A: ?\n大理石主成分" : "A: CaCO₃\n大理石主成分"), purp, ink);
        DrawNodeBox(dc, cxL - 44.0f, yBot - 18.0f, 88.0f, 36.0f, (CaseIndex == 0 ? "D: ?\n熟石灰" : "D: Ca(OH)₂\n熟石灰"), teal, ink);
        DrawNodeBox(dc, cxM - 42.0f, yTop - 18.0f, 84.0f, 36.0f, (CaseIndex == 0 ? "B: ?\n无色气体" : "B: CO₂\n无色气体"), cyan, ink);
        DrawNodeBox(dc, cxM - 42.0f, yBot - 18.0f, 84.0f, 36.0f, (CaseIndex == 0 ? "F: ?\n有毒还原气" : "F: CO\n有毒还原气"), amber, ink);
        DrawNodeBox(dc, cxR - 46.0f, yTop - 18.0f, 92.0f, 36.0f, (CaseIndex == 0 ? "G: ?\n红棕色粉末" : "G: Fe₂O₃\n红棕色粉末"), red, ink);
        DrawNodeBox(dc, cxR - 46.0f, yBot - 18.0f, 92.0f, 36.0f, (CaseIndex == 0 ? "H: ?\n黑色金属" : "H: Fe\n黑色金属"), ink, ink);

        // Arrows
        DrawArrow(dc, cxL + 44.0f, yTop, cxM - 44.0f, yTop, cyan, 1.8f);
        if (AuxReveal) { FormulaDraw.Text(dc, "高温", cxL + 46.0f, yTop - 20.0f, cxM - cxL - 90.0f, 18.0f, "Droid Sans Fallback", 10.4f, amber, HorizontalAlignment.Center, VerticalAlignment.Center); }

        float centerY = (yTop + yBot) * 0.5f;
        DrawArrow(dc, cxL, yTop + 18.0f, cxL, centerY - 18.0f, teal, 1.6f);
        DrawNodeBox(dc, cxL - 44.0f, centerY - 18.0f, 88.0f, 36.0f, CaseIndex == 0 ? "C: ?\n白色固体" : "C: CaO\n生石灰", teal, ink);
        DrawArrow(dc, cxL, centerY + 18.0f, cxL, yBot - 18.0f, teal, 1.6f);
        if (AuxReveal) { FormulaDraw.Text(dc, "+H₂O", cxL - 62.0f, centerY + 32.0f, 58.0f, 18.0f, "Droid Sans Fallback", 9.8f, teal, HorizontalAlignment.Right, VerticalAlignment.Center); }

        DrawArrow(dc, cxM, yTop + 18.0f, cxM, yBot - 18.0f, amber, 1.8f);
        if (AuxReveal) { FormulaDraw.Text(dc, CaseIndex == 0 ? "+E(黑)高温" : "+E(C)高温", cxM + 4.0f, (yTop + yBot) * 0.5f - 9.0f, 70.0f, 18.0f, "Droid Sans Fallback", 10.0f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        dc.FillEllipse(cxM, yTop + 18.0f + Phase() * (yBot - yTop - 36.0f), 5.0f, 5.0f, amber);

        DrawArrow(dc, cxM + 42.0f, yBot, cxR - 48.0f, yBot, red, 1.8f);
        if (AuxReveal) { FormulaDraw.Text(dc, CaseIndex == 0 ? "+G 高温" : "+Fe₂O₃高温", cxM + 40.0f, yBot - 20.0f, cxR - cxM - 84.0f, 18.0f, "Droid Sans Fallback", 10.0f, red, HorizontalAlignment.Center, VerticalAlignment.Center); }

        DrawArrow(dc, cxR, yTop + 18.0f, cxR, yBot - 18.0f, red, 1.6f);
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "3CO + Fe₂O₃ ==(高温)== 2Fe + 3CO₂（工业高炉炼铁核心）", 20.0f, h - 54.0f, w - 40.0f, 18.0f, "Droid Sans Fallback", 11.0f, cyan, HorizontalAlignment.Center, VerticalAlignment.Center); }
    }

    private void DrawNodeBox(DrawingContext dc, float x, float y, float bw, float bh, string label, uint stroke, uint ink)
    {
        dc.FillRoundedRect(x, y, bw, bh, 7.0f, 7.0f, ParseUtil.ParseColor("#FF14223B"));
        dc.StrokeRoundedRect(x, y, bw, bh, 7.0f, 7.0f, stroke, 1.6f);
        FormulaDraw.Text(dc, label, x + 2.0f, y + 2.0f, bw - 4.0f, bh - 4.0f, "Droid Sans Fallback", 10.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);
    }

    // ZK-C04: 5-zone axis for Zn + AgNO3 + Cu(NO3)2
    private void DrawC04MetalZones(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint purp = ParseUtil.ParseColor("#FF6847C4");
        uint ink = ParseUtil.ParseColor("#FF1F252B");

        FormulaDraw.Text(dc, "金属分步置换五区间数轴（Zn 投入 AgNO₃ + Cu(NO₃)₂ 混合液）", 18.0f, 16.0f, w - 36.0f, 22.0f, "Droid Sans Fallback", 12.0f, purp, HorizontalAlignment.Left, VerticalAlignment.Center);

        float ax0 = 28.0f;
        float ax1 = w - 28.0f;
        float ay = 78.0f;
        float span = ax1 - ax0;
        float p1 = ax0 + span * 0.36f;
        float p2 = ax0 + span * 0.72f;

        dc.DrawLine(ax0, ay, p1, ay, ParseUtil.ParseColor("#FF438BFF"), 4.0f);
        dc.DrawLine(p1, ay, p2, ay, cyan, 4.0f);
        dc.DrawLine(p2, ay, ax1, ay, teal, 4.0f);
        dc.FillEllipse(p1, ay, 6.0f, 6.0f, amber);
        dc.FillEllipse(p2, ay, 6.0f, 6.0f, teal);
        float zinc = p2 + (ax1 - p2) * (CaseIndex == 0 ? Phase() : 0.15f + 0.85f * Phase());
        DrawArrow(dc, zinc, ay + 20.0f, zinc, ay + 3.0f, ink, 2.0f);

        if (AuxReveal) { FormulaDraw.Text(dc, "段① 先换 Ag\n(溶液质量↓)", ax0, ay - 34.0f, p1 - ax0, 28.0f, "Droid Sans Fallback", 10.4f, ink, HorizontalAlignment.Center, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "段② 再换 Cu\n(溶液质量↑)", p1, ay - 34.0f, p2 - p1, 28.0f, "Droid Sans Fallback", 10.4f, cyan, HorizontalAlignment.Center, VerticalAlignment.Center); }
        FormulaDraw.Text(dc, "段③ Zn 过量\n(加HCl冒泡!)", p2, ay - 34.0f, ax1 - p2, 28.0f, "Droid Sans Fallback", 10.4f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);

        FormulaDraw.Text(dc, "Ag⁺耗尽", p1 - 30.0f, ay + 10.0f, 60.0f, 18.0f, "Droid Sans Fallback", 10.2f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);
        FormulaDraw.Text(dc, "Cu²⁺耗尽(无色)", p2 - 46.0f, ay + 10.0f, 92.0f, 18.0f, "Droid Sans Fallback", 10.2f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Highlight selected case
        float boxY = ay + 36.0f;
        dc.FillRoundedRect(24.0f, boxY, w - 48.0f, h - boxY - 44.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA131C33"));
        dc.StrokeRoundedRect(24.0f, boxY, w - 48.0f, h - boxY - 44.0f, 8.0f, 8.0f, CaseIndex == 0 ? cyan : teal, 1.2f);
        if (CaseIndex == 0)
        {
            FormulaDraw.Text(dc, "情形①：滤液呈无色（位于临界点②或段③）", 34.0f, boxY + 8.0f, w - 68.0f, 20.0f, "Droid Sans Fallback", 11.6f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "· 滤液一定只有：Zn(NO₃)₂（Cu²⁺、Ag⁺ 全耗尽）", 34.0f, boxY + 32.0f, w - 68.0f, 18.0f, "Droid Sans Fallback", 11.0f, ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "· 滤渣一定有：Ag、Cu；可能有：Zn", 34.0f, boxY + 54.0f, w - 68.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        }
        else
        {
            FormulaDraw.Text(dc, "情形②：滤渣滴加稀盐酸有气泡（锁定段③ Zn 过量）", 34.0f, boxY + 8.0f, w - 68.0f, 20.0f, "Droid Sans Fallback", 11.6f, teal, HorizontalAlignment.Left, VerticalAlignment.Center);
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "· 滤渣确定含 3 种金属：Ag、Cu、Zn", 34.0f, boxY + 32.0f, w - 68.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "· 滤液确定只有：Zn(NO₃)₂（无色）", 34.0f, boxY + 54.0f, w - 68.0f, 18.0f, "Droid Sans Fallback", 11.0f, ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        }
    }

    // ZK-C05: Solubility curve
    private void DrawC05SolubilityCurve(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint ink = ParseUtil.ParseColor("#FF1F252B");

        float ox = 56.0f;
        float oy = h - 52.0f;
        float cw = w * 0.48f;
        float ch = h - 84.0f;

        // Axes
        DrawArrow(dc, ox, oy, ox, oy - ch, ink, 1.6f);
        DrawArrow(dc, ox, oy, ox + cw, oy, ink, 1.6f);
        FormulaDraw.Text(dc, "S/g", ox - 36.0f, oy - ch - 4.0f, 34.0f, 18.0f, "Consolas", 10.5f, ink, HorizontalAlignment.Right, VerticalAlignment.Center);
        FormulaDraw.Text(dc, "t/°C", ox + cw - 12.0f, oy + 4.0f, 36.0f, 18.0f, "Droid Sans Fallback", 10.5f, ink, HorizontalAlignment.Left, VerticalAlignment.Center);

        float x20 = ox + cw * (0.82f / 3.0f);
        float x60 = ox + cw * 0.82f;
        float yA20 = oy - ch * 0.24f;
        float yA60 = oy - ch * 0.88f;
        float yB20 = oy - ch * 0.288f;
        float yB60 = oy - ch * 0.304f;

        // Curve A (steep) & Curve B (flat)
        dc.DrawLine(ox + 6.0f, oy - ch * 0.14f, x20, yA20, amber, 2.4f);
        dc.DrawLine(x20, yA20, x60, yA60, amber, 2.4f);
        dc.DrawLine(ox + 6.0f, oy - ch * 0.28f, x20, yB20, cyan, 2.2f);
        dc.DrawLine(x20, yB20, x60, yB60, cyan, 2.2f);

        dc.DrawLine(CaseIndex == 0 ? x60 : x20, oy, CaseIndex == 0 ? x60 : x20, CaseIndex == 0 ? yA60 : yA20, amber, 1.3f);
        dc.FillEllipse(x20, yA20, 4.5f, 4.5f, amber);
        dc.FillEllipse(x60, yA60, 4.5f, 4.5f, amber);
        dc.FillEllipse(x20, yB20, 4.5f, 4.5f, cyan);
        dc.FillEllipse(x60, yB60, 4.5f, 4.5f, cyan);
        float tempX = x20 + (x60 - x20) * (CaseIndex == 0 ? Phase() : 1.0f - Phase());
        dc.DrawLine(tempX, oy, tempX, oy - ch, ParseUtil.ParseColor("#8899BBCC"), 1.0f);
        Probe(dc, tempX, x20, yA20, x60, yA60, amber);
        Probe(dc, tempX, x20, yB20, x60, yB60, cyan);
        if (AuxReveal) { FormulaDraw.Text(dc, "甲(110g)", x60 - 16.0f, yA60 - 20.0f, 68.0f, 18.0f, "Droid Sans Fallback", 10.2f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "乙(38g)", x60 - 8.0f, yB60 - 20.0f, 56.0f, 18.0f, "Droid Sans Fallback", 10.2f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center); }
        FormulaDraw.Text(dc, "20°C", x20 - 18.0f, oy + 4.0f, 36.0f, 16.0f, "Droid Sans Fallback", 10.0f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);
        FormulaDraw.Text(dc, "60°C", x60 - 18.0f, oy + 4.0f, 36.0f, 16.0f, "Droid Sans Fallback", 10.0f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        float rx = ox + cw + 24.0f;
        float rw = w - rx - 18.0f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA131C33"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF384C72"), 1.0f);
        FormulaDraw.Text(dc, "溶解度定量速算卡", rx + 10.0f, 32.0f, rw - 20.0f, 20.0f, "Droid Sans Fallback", 12.0f, amber, HorizontalAlignment.Left, VerticalAlignment.Center);
        if (AuxReveal) { FormulaDraw.Text(dc, "60°C 50g水最多溶甲：55g", rx + 10.0f, 60.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "加60g甲 → 溶液=105g (剩5g)", rx + 10.0f, 84.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "60→20°C 降温：析晶 甲 > 乙", rx + 10.0f, 112.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "20°C 饱和 ω：乙(36) > 甲(30)", rx + 10.0f, 136.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "提纯甲(含少乙)：降温结晶", rx + 10.0f, 162.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
    }

    // ZK-C06: NaOH spoilage two-step test
    private void DrawC06NaOHSpoilTest(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");

        if (AuxReveal) { FormulaDraw.Text(dc, CaseIndex == 0 ? "方案①（满分方案）：过量 CaCl₂ 除尽 CO₃²⁻ → 上层清液滴酚酞" : "方案②（反例避坑）：误用 Ca(OH)₂ 会凭空生成 NaOH，结论失效！", 18.0f, 16.0f, w - 36.0f, 22.0f, "Droid Sans Fallback", 11.8f, CaseIndex == 0 ? teal : red, HorizontalAlignment.Left, VerticalAlignment.Center); }

        float t1x = w * 0.14f;
        float t2x = w * 0.44f;
        float ty = 56.0f;
        float th = h - 104.0f;

        // Tube 1
        dc.FillRoundedRect(t1x, ty, 54.0f, th, 16.0f, 16.0f, ParseUtil.ParseColor("#FF14243A"));
        dc.FillRoundedRect(t1x + 3.0f, ty + th * 0.45f, 48.0f, th * 0.52f, 12.0f, 12.0f, ParseUtil.ParseColor("#66DCEBFF"));
        dc.FillRoundedRect(t1x + 5.0f, ty + th * 0.80f, 44.0f, th * 0.16f, 8.0f, 8.0f, ParseUtil.ParseColor("#DDFFFFFF"));
        dc.StrokeRoundedRect(t1x, ty, 54.0f, th, 16.0f, 16.0f, cyan, 1.6f);
        if (AuxReveal) { FormulaDraw.Text(dc, "① 加过量\n" + (CaseIndex == 0 ? "CaCl₂" : "Ca(OH)₂"), t1x - 16.0f, ty - 2.0f, 86.0f, 36.0f, "Droid Sans Fallback", 10.5f, CaseIndex == 0 ? amber : red, HorizontalAlignment.Center, VerticalAlignment.Center); }
        FormulaDraw.Text(dc, "白沉淀\nCaCO₃↓", t1x - 8.0f, ty + th * 0.52f, 70.0f, 34.0f, "Droid Sans Fallback", 10.0f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        DrawArrow(dc, t1x + 64.0f, ty + th * 0.48f, t2x - 10.0f, ty + th * 0.48f, teal, 2.0f);
        FormulaDraw.Text(dc, "取清液", t1x + 62.0f, ty + th * 0.28f, t2x - t1x - 74.0f, 18.0f, "Droid Sans Fallback", 10.4f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Tube 2
        dc.FillRoundedRect(t2x, ty, 54.0f, th, 16.0f, 16.0f, ParseUtil.ParseColor("#FF14243A"));
        dc.FillRoundedRect(t2x + 3.0f, ty + th * 0.45f, 48.0f, th * 0.52f, 12.0f, 12.0f, ParseUtil.ParseColor("#AAFF4A85"));
        dc.StrokeRoundedRect(t2x, ty, 54.0f, th, 16.0f, 16.0f, red, 1.6f);
        dc.FillEllipse(t1x + 11.0f, ty + th * (0.46f + 0.35f * Phase()), 3.5f, 3.5f, ink);
        dc.FillEllipse(t2x + 27.0f, ty + th * 0.45f * Phase(), 4.0f, 5.0f, red);
        if (AuxReveal) { FormulaDraw.Text(dc, "② 滴酚酞\n变红!", t2x - 12.0f, ty + th * 0.50f, 78.0f, 34.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Center); }

        float rx = w * 0.62f;
        float rw = w * 0.35f;
        dc.FillRoundedRect(rx, 52.0f, rw, h - 98.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA131C33"));
        dc.StrokeRoundedRect(rx, 52.0f, rw, h - 98.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF384C72"), 1.0f);
        if (AuxReveal) { FormulaDraw.Text(dc, "三类变质判定表", rx + 10.0f, 60.0f, rw - 20.0f, 20.0f, "Droid Sans Fallback", 11.6f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "· 未变质：无沉淀 + 酚酞变红", rx + 10.0f, 88.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "· 部分变质：白沉淀 + 酚酞变红", rx + 10.0f, 114.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, "· 完全变质：白沉淀 + 酚酞不变红", rx + 10.0f, 140.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
    }

    // ZK-C07: Digital sensor curves (Case 0: pH+Temp titration, Case 1: Mg vs Fe H2 curve)
    private void DrawC07SensorCurves(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint red = ParseUtil.ParseColor("#FFFF6B6B");
        uint ink = ParseUtil.ParseColor("#FF1F252B");

        float ox = 48.0f;
        float oy = h - 52.0f;
        float cw = w * 0.50f;
        float ch = h - 86.0f;
        DrawArrow(dc, ox, oy, ox, oy - ch, ink, 1.6f);
        DrawArrow(dc, ox, oy, ox + cw, oy, ink, 1.6f);

        FormulaDraw.Text(dc, CaseIndex == 0 ? "pH / 温度 (℃)" : "氢气质量 (g)", ox - 26.0f, 8.0f, 126.0f, 20.0f, "Droid Sans Fallback", 10.8f, ink);
        FormulaDraw.Text(dc, CaseIndex == 0 ? "加入碱液质量 (g)" : "时间 (s)", ox + cw - 104.0f, oy + 2.0f, 114.0f, 17.0f, "Droid Sans Fallback", 10.6f, ink);
        float scan = ox + 4.0f + (cw - 12.0f) * Phase();
        dc.DrawLine(scan, oy, scan, oy - ch, ParseUtil.ParseColor("#88CDDDEE"), 1.0f);
        if (CaseIndex == 0)
        {
            // pH S-curve & Temp peak at midX
            float midX = ox + cw * 0.50f;
            float midY = oy - ch * 0.50f;
            dc.DrawLine(ox, midY, ox + cw, midY, ParseUtil.ParseColor("#5588AACC"), 1.0f);
            FormulaDraw.Text(dc, "pH=7", ox - 40.0f, midY - 9.0f, 36.0f, 18.0f, "Consolas", 10.0f, teal, HorizontalAlignment.Right, VerticalAlignment.Center);
            // pH curve
            dc.DrawLine(ox + 4.0f, oy - ch * 0.10f, midX - 16.0f, oy - ch * 0.16f, cyan, 2.4f);
            dc.DrawLine(midX - 16.0f, oy - ch * 0.16f, midX + 16.0f, oy - ch * 0.84f, cyan, 2.4f);
            dc.DrawLine(midX + 16.0f, oy - ch * 0.84f, ox + cw - 8.0f, oy - ch * 0.90f, cyan, 2.4f);
            // Temp curve peaking at midX
            dc.DrawLine(ox + 4.0f, oy - ch * 0.25f, midX, oy - ch * 0.86f, amber, 2.0f);
            dc.DrawLine(midX, oy - ch * 0.86f, ox + cw - 8.0f, oy - ch * 0.52f, amber, 2.0f);
            dc.FillEllipse(midX, midY, 5.0f, 5.0f, teal);
            dc.FillEllipse(midX, oy - ch * 0.86f, 5.0f, 5.0f, red);
            dc.DrawLine(midX, oy, midX, oy - ch * 0.86f, ParseUtil.ParseColor("#66FFB84D"), 1.2f);
            Probe(dc, scan, ox + 4.0f, oy - ch * 0.10f, midX - 16.0f, oy - ch * 0.16f, cyan);
            Probe(dc, scan, midX - 16.0f, oy - ch * 0.16f, midX + 16.0f, oy - ch * 0.84f, cyan);
            Probe(dc, scan, midX + 16.0f, oy - ch * 0.84f, ox + cw - 8.0f, oy - ch * 0.90f, cyan);
            Probe(dc, scan, ox + 4.0f, oy - ch * 0.25f, midX, oy - ch * 0.86f, amber);
            Probe(dc, scan, midX, oy - ch * 0.86f, ox + cw - 8.0f, oy - ch * 0.52f, amber);
        if (AuxReveal) { FormulaDraw.Text(dc, "温度最高峰=恰好中和", midX - 54.0f, oy - ch * 0.98f, 130.0f, 18.0f, "Droid Sans Fallback", 10.0f, amber, HorizontalAlignment.Center, VerticalAlignment.Center); }
        }
        else
        {
            // Mg vs Fe H2 production (sufficient acid)
            float xMg = ox + cw * 0.34f;
            float xFe = ox + cw * 0.62f;
            float yMg = oy - ch * 0.84f;
            float yFe = oy - ch * 0.36f;
            dc.DrawLine(ox, oy, xMg, yMg, teal, 2.4f);
            dc.DrawLine(xMg, yMg, ox + cw - 8.0f, yMg, teal, 2.4f);
            dc.DrawLine(ox, oy, xFe, yFe, amber, 2.2f);
            dc.DrawLine(xFe, yFe, ox + cw - 8.0f, yFe, amber, 2.2f);
            Probe(dc, scan, ox, oy, xMg, yMg, teal);
            Probe(dc, scan, xMg, yMg, ox + cw - 8.0f, yMg, teal);
            Probe(dc, scan, ox, oy, xFe, yFe, amber);
            Probe(dc, scan, xFe, yFe, ox + cw - 8.0f, yFe, amber);
        if (AuxReveal) { FormulaDraw.Text(dc, "Mg (更陡、更高)", xMg + 6.0f, yMg - 18.0f, 100.0f, 18.0f, "Droid Sans Fallback", 10.4f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, "Fe (更缓、更低)", xFe + 6.0f, yFe - 18.0f, 100.0f, 18.0f, "Droid Sans Fallback", 10.4f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        }

        float rx = ox + cw + 22.0f;
        float rw = w - rx - 16.0f;
        dc.FillRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA131C33"));
        dc.StrokeRoundedRect(rx, 24.0f, rw, h - 72.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF384C72"), 1.0f);
        FormulaDraw.Text(dc, CaseIndex == 0 ? "中和传感双曲线规律" : "足量酸产 H₂ 曲线规律", rx + 10.0f, 32.0f, rw - 20.0f, 20.0f, "Droid Sans Fallback", 11.6f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);
        if (AuxReveal) { FormulaDraw.Text(dc, CaseIndex == 0 ? "· 起点 pH<7：碱滴入酸中" : "· 斜率看活动性：Mg > Fe", rx + 10.0f, 62.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (AuxReveal) { FormulaDraw.Text(dc, CaseIndex == 0 ? "· 图示理想情况：温峰对应 pH=7" : "· 平台看 2m/Ar：Mg > Fe", rx + 10.0f, 90.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, amber, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2) { FormulaDraw.Text(dc, CaseIndex == 0 ? "· 过量段：溶质 NaCl+NaOH" : "· 若酸少量等量：平台等高", rx + 10.0f, 118.0f, rw - 20.0f, 18.0f, "Droid Sans Fallback", 10.6f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
    }

    // ZK-C08: Mass conservation diff & filtrate denominator breakdown
    private void DrawC08StoichDiff(DrawingContext dc, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint teal = ParseUtil.ParseColor("#FF2BE0B8");
        uint red = ParseUtil.ParseColor("#FFFF6B6B");
        uint ink = ParseUtil.ParseColor("#FF1F252B");

        FormulaDraw.Text(dc, "质量守恒差量法 & 滤液质量分母拆解图（12.5g 石灰石 + 100g 稀盐酸）", 18.0f, 16.0f, w - 36.0f, 22.0f, "Droid Sans Fallback", 11.8f, cyan, HorizontalAlignment.Left, VerticalAlignment.Center);

        float bx = 24.0f;
        float bw = w - 48.0f;
        float y1 = 50.0f;
        // Total before = 112.5g
        dc.FillRoundedRect(bx, y1, bw, 28.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF1B3452"));
        dc.StrokeRoundedRect(bx, y1, bw, 28.0f, 6.0f, 6.0f, cyan, 1.3f);
        FormulaDraw.Text(dc, "反应前总质量：12.5 g 样品 + 100.0 g 稀盐酸 = 112.5 g", bx + 10.0f, y1 + 4.0f, bw - 20.0f, 20.0f, "Droid Sans Fallback", 11.0f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

        // Split after = 105.6g filtrate + 2.5g impurity + 4.4g CO2
        float y2 = 94.0f;
        float wFilt = bw * (105.6f / 112.5f);
        float wImp = bw * (2.5f / 112.5f);
        float wGas = bw - wFilt - wImp;
        dc.FillRoundedRect(bx, y2, wFilt, 32.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#AA1D7A68"));
        dc.FillRoundedRect(bx + wFilt, y2, wImp, 32.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#AA7A5A20"));
        dc.FillRoundedRect(bx + wFilt + wImp, y2, wGas, 32.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#AA993344"));
        dc.StrokeRoundedRect(bx, y2, bw, 32.0f, 5.0f, 5.0f, ink, 1.0f);

        FormulaDraw.Text(dc, "反应后滤液 105.6g (含CaCl₂ 11.1g)", bx + 6.0f, y2 + 6.0f, wFilt - 12.0f, 20.0f, "Droid Sans Fallback", 10.8f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);
        FormulaDraw.Text(dc, "杂质 2.5g", bx + wFilt - 156.0f, y2 + 6.0f, 88.0f, 20.0f, "Droid Sans Fallback", 9.8f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);
        FormulaDraw.Text(dc, "CO₂ 4.4g↑", bx + wFilt - 75.0f, y2 + 6.0f, 74.0f, 20.0f, "Droid Sans Fallback", 9.8f, ParseUtil.ParseColor("#FF8C2F24"), HorizontalAlignment.Center, VerticalAlignment.Center);

        dc.FillRoundedRect(bx, 138.0f, bw, h - 180.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AA131C33"));
        dc.StrokeRoundedRect(bx, 138.0f, bw, h - 180.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF384C72"), 1.0f);
        if (CaseIndex == 0) { dc.FillEllipse(bx + bw - wGas * 0.5f, y2 - Phase() * 52.0f, 5.0f, 5.0f, ink); }
        else { dc.FillRect(bx, y2 + 34.0f, wFilt * Phase(), 4.0f, teal); }
        if (AuxReveal) { FormulaDraw.Text(dc, CaseIndex == 0 ? "比较反应前后总质量，找出逸出的气体。" : "从反应后总质量中扣除未溶杂质。", bx + 10.0f, 144.0f, bw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, ink); }
        if (CurrentStage >= 2 && CaseIndex == 0) { FormulaDraw.Text(dc, "① 差量求气体：m(CO₂) = 112.5 - 108.1 = 4.4 g → m(CaCO₃)=10g，纯度 = 80%", bx + 10.0f, 170.0f, bw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, teal, HorizontalAlignment.Left, VerticalAlignment.Center); }
        if (CurrentStage >= 2 && CaseIndex == 1) { FormulaDraw.Text(dc, "② 滤液分母扣杂质：108.1 - 2.5 = 105.6 g → ω(CaCl₂) = 11.1 / 105.6 ≈ 10.5%", bx + 10.0f, 170.0f, bw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, red, HorizontalAlignment.Left, VerticalAlignment.Center); }
    }
}
