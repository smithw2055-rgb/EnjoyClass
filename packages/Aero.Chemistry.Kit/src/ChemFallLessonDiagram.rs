module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Dedicated 29-section animated 2.5D vector chemistry diagram renderer for synchronized G9A (16 sections) & G9B (13 sections) lesson reader.
public class ChemFallLessonDiagram : CustomDrawElement
{
    public int TermMode { get; set; } = 0; // 0=G9A (0..15), 1=G9B (0..12)
    public int Section { get; set; } = 0;
    public int ActiveCase { get; set; } = 0; // 0..2
    public bool MinimalChrome { get; set; } = false;
    private float _clock = 0.0f;

    private float _scale = 1.0f;
    private float _left = 0.0f;
    private float _top = 0.0f;
    private float _tip = 90.0f;
    private float _grab = 0.0f;
    private bool _moving = false;

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        if (TermMode != 0 || Section != 14 || ActiveCase != 1) { return; }
        float x = (e.X - this.LayoutX - _left) / _scale;
        float y = (e.Y - this.LayoutY - _top) / _scale;
        if (Math.Absf(x - 143.0f) > 24.0f || y < _tip - 95.0f || y > _tip + 10.0f) { return; }
        _grab = _tip - y;
        _moving = true;
        this.CaptureMouse();
        e.Handled = true;
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        if (!_moving) { return; }
        _tip = Math.Clampf((e.Y - this.LayoutY - _top) / _scale + _grab, 90.0f, 124.0f);
        InvalidateDraw();
        e.Handled = true;
    }

    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        if (!_moving) { return; }
        _moving = false;
        this.ReleaseMouseCapture();
        e.Handled = true;
    }

    public override string GetTypeName() { return "ChemFallLessonDiagram"; }

    public void StepAnim(float dt)
    {
        _clock = _clock + dt;
        if (_clock > 628.3185f) { _clock = _clock - 628.3185f; }
        InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float aw = this.ActualWidth;
        float ah = this.ActualHeight;
        if (aw < 100.0f || ah < 80.0f) { return; }

        uint bg = ParseUtil.ParseColor("#FFFDFBF6");
        uint border = ParseUtil.ParseColor("#FFD8D1C4");
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFB86B14");
        uint violet = ParseUtil.ParseColor("#FF6847C4");
        uint teal = ParseUtil.ParseColor("#FF1A845C");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF68707A");
        uint red = ParseUtil.ParseColor("#FFB63B32");

        dc.FillRoundedRect(0.0f, 0.0f, aw, ah, 10.0f, 10.0f, bg);
        dc.StrokeRoundedRect(0.0f, 0.0f, aw, ah, 10.0f, 10.0f, border, 1.0f);

        float refW = 540.0f;
        float refH = 180.0f;
        float sx = (aw - 24.0f) / refW;
        float sy = (ah - 18.0f) / refH;
        float s = sx < sy ? sx : sy;
        if (s < 0.5f) { s = 0.5f; }
        float tx = (aw - refW * s) * 0.5f;
        float ty = (ah - refH * s) * 0.5f;
        _scale = s; _left = tx; _top = ty;
        dc.PushTransform(tx, ty, s, s, 0.0f);
        RenderChemBody(dc, refW, refH, cyan, amber, violet, teal, ink, muted, red, border);
        dc.PopTransform();
    }

    private void RenderChemBody(DrawingContext dc, float w, float h, uint cyan, uint amber, uint violet, uint teal, uint ink, uint muted, uint red, uint border)
    {
        float cx = w * 0.50f;
        float cy = h * 0.52f;
        float pulse = Math.Sinf(_clock * 2.5f) * 3.5f;

        if (TermMode == 1)
        {
            RenderSpringSection(dc, w, h, cx, cy, pulse, cyan, amber, violet, teal, ink, muted, red, border);
            return;
        }

        ChemFallLesson lesson = ChemFallLesson.At(Section);
        if (!MinimalChrome)
        {
            dc.DrawText("九上化学图解 · " + lesson.Title, 14.0f, 8.0f, w - 28.0f, 18.0f, "Droid Sans Fallback", 12.0f, violet);
        }

        if (Section == 0)
        {
            // 1.1 认识化学科学: 4 glowing chemistry pillars
            string[] names = "新材料|新能源|新医药|绿色环保".Split("|");
            int i = 0;
            while (i < 4)
            {
                float bx = cx - 156.0f + (float)i * 84.0f;
                uint col = i == 0 ? cyan : (i == 1 ? amber : (i == 2 ? violet : teal));
                dc.FillRoundedRect(bx, cy - 28.0f, 72.0f, 54.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFF4EFE5"));
                dc.StrokeRoundedRect(bx, cy - 28.0f, 72.0f, 54.0f, 8.0f, 8.0f, col, i == ActiveCase ? 2.0f : 1.1f);
                ChemApparatusGfx.DrawSphere3D(dc, bx + 36.0f, cy - 8.0f + (i == ActiveCase ? pulse * 0.4f : 0.0f), 8.0f, col, ParseUtil.ParseColor("#28157A8E"));
                dc.DrawText(names[i], bx + 4.0f, cy + 6.0f, 64.0f, 16.0f, "Droid Sans Fallback", 10.0f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
                i = i + 1;
            }
            dc.DrawText("化学在原子、分子水平创造自然界原本没有的新物质", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, ink);
        }
        else if (Section == 1)
        {
            // 1.2 化学研究什么: boiling beaker (physical) vs tilted-downward copper carbonate test tube (chemical)
            ChemApparatusGfx.DrawBeaker(dc, cx - 124.0f, cy - 32.0f, 56.0f, 62.0f, 0.55f, ParseUtil.ParseColor("#55157A8E"), cyan);
            float by = cy + 18.0f - ChemCoreClient.Wrap(_clock * 28.0f, 40.0f);
            dc.StrokeEllipse(cx - 96.0f, by, 3.0f, 3.0f, ink, 1.1f);
            dc.DrawText("物理:水沸腾", cx - 134.0f, cy + 32.0f, 78.0f, 14.0f, "Droid Sans Fallback", 9.6f, cyan, HorizontalAlignment.Center, VerticalAlignment.Top);
            ChemApparatusGfx.DrawTiltedTestTube(dc, cx + 14.0f, cy - 28.0f, 92.0f, 36.0f, ActiveCase == 1 ? ParseUtil.ParseColor("#FF555D66") : teal, false, amber);
            ChemApparatusGfx.DrawFlame(dc, cx + 36.0f, cy + 36.0f, 0.62f, amber, ink, _clock);
            dc.DrawText("化学:碱式碳酸铜分解", cx + 4.0f, cy + 32.0f, 128.0f, 14.0f, "Droid Sans Fallback", 9.6f, amber, HorizontalAlignment.Center, VerticalAlignment.Top);
            dc.DrawText("唯一本质判据：有无新物质生成（性质=本领，变化=过程）", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, ink);
        }
        else if (Section == 2)
        {
            // 1.3 怎样学习化学: graduated cylinder concave meniscus parallax
            dc.StrokeRoundedRect(cx - 28.0f, cy - 48.0f, 56.0f, 92.0f, 5.0f, 5.0f, cyan, 1.7f);
            dc.FillRoundedRect(cx - 25.0f, cy - 4.0f, 50.0f, 45.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#55157A8E"));
            float eyeY = ActiveCase == 1 ? (cy - 34.0f) : (ActiveCase == 2 ? (cy + 20.0f) : (cy - 4.0f));
            dc.FillEllipse(cx - 94.0f, eyeY, 9.0f, 6.0f, amber);
            ChemApparatusGfx.DrawDashedLine(dc, cx - 84.0f, eyeY, cx + 28.0f, cy - 4.0f + (ActiveCase == 1 ? 12.0f : (ActiveCase == 2 ? -12.0f : 0.0f)), ActiveCase == 0 ? teal : red, 1.6f);
            ChemApparatusGfx.DrawAlcoholLamp(dc, cx + 96.0f, cy + 40.0f, 0.76f, true, false, _clock);
            dc.DrawText(ActiveCase == 1 ? "俯视：读数偏大 / 定体积量取偏小" : (ActiveCase == 2 ? "仰视：读数偏小 / 定体积量取偏大" : "平视凹液面最低处：读数准确，酒精灯须灯帽盖灭"), 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, ink);
        }
        else if (Section == 3)
        {
            // 2.1 空气的组成: borosilicate gas jar + p-t curve
            float fillF = ActiveCase == 0 ? 0.21f : (ActiveCase == 1 ? 0.11f : 0.02f);
            ChemApparatusGfx.DrawGasJar(dc, cx - 122.0f, cy - 44.0f, 76.0f, 88.0f, fillF, ParseUtil.ParseColor("#66157A8E"), cyan, true, false);
            dc.FillRoundedRect(cx - 10.0f, cy - 40.0f, 136.0f, 80.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFF4EFE5"));
            dc.DrawLine(cx + 2.0f, cy + 2.0f, cx + 34.0f, cy - 26.0f, amber, 2.0f);
            dc.DrawLine(cx + 34.0f, cy - 26.0f, cx + 96.0f, ActiveCase == 2 ? (cy + 2.0f) : (cy + 24.0f), ActiveCase == 2 ? red : teal, 2.0f);
            dc.DrawLine(cx + 96.0f, ActiveCase == 2 ? (cy + 2.0f) : (cy + 24.0f), cx + 118.0f, cy + 2.0f, cyan, 2.0f);
            dc.DrawText("红磷测氧：约占空气体积的 1/5 (21%)，木炭产二氧化碳补压无效", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, ink);
        }
        else if (Section == 4)
        {
            // 2.2 性质活泼的氧气: pure O2 sparkling iron vs blue-violet sulfur
            ChemApparatusGfx.DrawGasJar(dc, cx - 98.0f, cy - 44.0f, 74.0f, 88.0f, 0.15f, ParseUtil.ParseColor("#66157A8E"), cyan, false, false);
            dc.FillEllipse(cx - 61.0f, cy - 6.0f, 8.0f, 8.0f, amber);
            int sp = 0;
            while (sp < 6)
            {
                float a = (float)sp * 1.047f + _clock * 2.5f;
                dc.DrawLine(cx - 61.0f, cy - 6.0f, cx - 61.0f + Math.Cosf(a) * 18.0f, cy - 6.0f + Math.Sinf(a) * 18.0f, amber, 1.5f);
                sp = sp + 1;
            }
            ChemApparatusGfx.DrawGasJar(dc, cx + 22.0f, cy - 44.0f, 74.0f, 88.0f, 0.15f, ParseUtil.ParseColor("#66157A8E"), violet, false, false);
            ChemApparatusGfx.DrawFlame(dc, cx + 59.0f, cy + 12.0f, 0.78f, violet, cyan, _clock);
            dc.DrawText("氧气具助燃性（非燃料）：铁丝火星四射，硫呈明亮蓝紫焰", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, ink);
        }
        else if (Section == 5)
        {
            // 2.3 氧气的制备: catalyst convergence curve vs tilted KMnO4 tube
            dc.FillRoundedRect(cx - 134.0f, cy - 42.0f, 122.0f, 82.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFF4EFE5"));
            dc.DrawLine(cx - 122.0f, cy + 28.0f, cx - 96.0f, cy - 26.0f, cyan, 2.2f);
            dc.DrawLine(cx - 96.0f, cy - 26.0f, cx - 22.0f, cy - 26.0f, cyan, 2.2f);
            dc.DrawLine(cx - 122.0f, cy + 28.0f, cx - 54.0f, cy - 26.0f, amber, 2.0f);
            dc.DrawLine(cx - 54.0f, cy - 26.0f, cx - 22.0f, cy - 26.0f, amber, 2.0f);
            ChemApparatusGfx.DrawTiltedTestTube(dc, cx + 12.0f, cy - 30.0f, 96.0f, 38.0f, ParseUtil.ParseColor("#997C44D4"), true, ActiveCase == 2 ? red : cyan);
            ChemApparatusGfx.DrawFlame(dc, cx + 38.0f, cy + 36.0f, 0.65f, amber, ink, _clock);
            dc.DrawText("催化剂只改速率不增总产量；排水法收尾先撤导管后熄灯", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, ink);
        }
        else if (Section == 6)
        {
            // 2.4 水的组成和净化: H-shaped Hofmann 2:1 voltameter
            dc.DrawLine(cx - 46.0f, cy + 12.0f, cx + 46.0f, cy + 12.0f, cyan, 4.0f);
            dc.StrokeRoundedRect(cx - 80.0f, cy - 42.0f, 34.0f, 84.0f, 6.0f, 6.0f, cyan, 1.7f);
            dc.FillRoundedRect(cx - 77.0f, cy - 39.0f, 28.0f, 42.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#55157A8E"));
            dc.StrokeRoundedRect(cx + 46.0f, cy - 42.0f, 34.0f, 84.0f, 6.0f, 6.0f, amber, 1.7f);
            dc.FillRoundedRect(cx + 49.0f, cy - 39.0f, 28.0f, 21.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#55D47E1E"));
            dc.DrawText("负氢 2V", cx - 88.0f, cy - 26.0f, 50.0f, 14.0f, "Droid Sans Fallback", 9.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
            dc.DrawText("正氧 1V", cx + 38.0f, cy - 34.0f, 50.0f, 14.0f, "Droid Sans Fallback", 9.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
            dc.DrawText("电解水正氧负氢 1:2：水由氢元素和氧元素组成（非氢气氧气）", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, teal);
        }
        else if (Section == 7)
        {
            if (ActiveCase != 1)
            {
                bool mix = ActiveCase == 2;
                dc.DrawText(mix ? "混合 · 不同粒子相互穿插" : "蒸发 · 水分子间隔增大", 44.0f, 18.0f, 440.0f, 22.0f, "Droid Sans Fallback", 14.0f, cyan);
                int n = 0;
                while (n < 8)
                {
                    float xx = 78.0f + (float)(n % 4) * 31.0f;
                    float yy = 78.0f + (float)(n / 4) * 30.0f;
                    int side = 0;
                    while (side < 2)
                    {
                        float px = side == 0 ? xx : 310.0f + (float)(n % 4) * (mix ? 28.0f : 48.0f) + pulse;
                        float py = side == 0 ? yy : 65.0f + (float)(n / 4) * (mix ? 27.0f : 56.0f) - pulse;
                        if (mix && n % 2 == 1) { ChemApparatusGfx.DrawSphere3D(dc, px, py, 9.0f, amber, border); }
                        else
                        {
                            ChemApparatusGfx.DrawSphere3D(dc, px, py, 6.0f, red, border);
                            ChemApparatusGfx.DrawSphere3D(dc, px - 6.0f, py + 5.0f, 3.5f, cyan, border);
                            ChemApparatusGfx.DrawSphere3D(dc, px + 6.0f, py + 5.0f, 3.5f, cyan, border);
                        }
                        side = side + 1;
                    }
                    n = n + 1;
                }
                ChemApparatusGfx.DrawArrow(dc, 215.0f, cy, 262.0f, cy, amber, 2.0f);
                dc.DrawText(mix ? "橙色代表酒精分子 · 混合后的总体积小于原体积之和" : "水分子的构成不变，变化的是分子间隔", 44.0f, 153.0f, 460.0f, 19.0f, "Droid Sans Fallback", 12.0f, ink);
                return;
            }
            dc.DrawText("水的电解 · 两个水分子重组为两个氢分子和一个氧分子", 44.0f, 18.0f, 460.0f, 22.0f, "Droid Sans Fallback", 13.0f, cyan);
            ChemApparatusGfx.DrawSphere3D(dc, cx + 88.0f, cy - 12.0f, 4.5f, cyan, border);
            ChemApparatusGfx.DrawSphere3D(dc, cx + 97.0f, cy - 12.0f, 4.5f, cyan, border);
            // 3.1 构成物质的微观粒子: evaporation intact H2O vs electrolysis split/recombine
            int i = 0;
            while (i < 2)
            {
                float mx = cx - 96.0f + (float)i * (44.0f + pulse * 1.8f);
                ChemApparatusGfx.DrawSphere3D(dc, mx, cy - 4.0f, 7.0f, red, ParseUtil.ParseColor("#28B63B32"));
                ChemApparatusGfx.DrawSphere3D(dc, mx - 7.5f, cy + 2.0f, 4.0f, cyan, ParseUtil.ParseColor("#28157A8E"));
                ChemApparatusGfx.DrawSphere3D(dc, mx + 7.5f, cy + 2.0f, 4.0f, cyan, ParseUtil.ParseColor("#28157A8E"));
                i = i + 1;
            }
            ChemApparatusGfx.DrawArrow(dc, cx - 12.0f, cy, cx + 18.0f, cy, amber, 2.0f);
            ChemApparatusGfx.DrawSphere3D(dc, cx + 44.0f, cy - 12.0f, 6.5f, red, ParseUtil.ParseColor("#28B63B32"));
            ChemApparatusGfx.DrawSphere3D(dc, cx + 56.0f, cy - 12.0f, 6.5f, red, ParseUtil.ParseColor("#28B63B32"));
            ChemApparatusGfx.DrawSphere3D(dc, cx + 88.0f, cy + 10.0f, 4.5f, cyan, ParseUtil.ParseColor("#28157A8E"));
            ChemApparatusGfx.DrawSphere3D(dc, cx + 97.0f, cy + 10.0f, 4.5f, cyan, ParseUtil.ParseColor("#28157A8E"));
            dc.DrawText("物理变化分子间隔变、单分子不变；化学变化分子裂为原子再重组", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, violet);
        }
        else if (Section == 8)
        {
            // 3.2 组成物质的化学元素: 3D Bohr 2-8-1 Na + locked Z=11
            dc.StrokeEllipse(cx - 24.0f, cy, 46.0f, 46.0f, ParseUtil.ParseColor("#666847C4"), 1.5f);
            dc.StrokeEllipse(cx - 24.0f, cy, 28.0f, 28.0f, ParseUtil.ParseColor("#99157A8E"), 1.5f);
            ChemApparatusGfx.DrawSphere3D(dc, cx - 24.0f, cy, 13.0f, amber, ParseUtil.ParseColor("#28D47E1E"));
            dc.DrawText("+11", cx - 36.0f, cy - 7.0f, 24.0f, 14.0f, "Consolas", 10.0f, ParseUtil.ParseColor("#FF1F252B"), HorizontalAlignment.Center, VerticalAlignment.Center);
            ChemApparatusGfx.DrawSphere3D(dc, cx - 24.0f + Math.Cosf(_clock * 1.8f) * 46.0f, cy + Math.Sinf(_clock * 1.8f) * 46.0f, 4.5f, cyan, ParseUtil.ParseColor("#28157A8E"));
            dc.FillRoundedRect(cx + 48.0f, cy - 28.0f, 64.0f, 56.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFF1ECFA"));
            dc.StrokeRoundedRect(cx + 48.0f, cy - 28.0f, 64.0f, 56.0f, 8.0f, 8.0f, amber, 1.5f);
            dc.DrawText("11 Na\nNa / Na+", cx + 50.0f, cy - 18.0f, 60.0f, 36.0f, "Consolas", 11.0f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.DrawText("质子数（核电荷数）决定元素种类，失电子变离子仍属同种元素", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, violet);
        }
        else if (Section == 9)
        {
            // 3.3 物质组成的表示和分析: Al(+3)x2 vs O(-2)x3 interlocking valence blocks
            dc.FillRoundedRect(cx - 104.0f, cy - 36.0f, 42.0f, 34.0f, 4.0f, 4.0f, amber);
            dc.FillRoundedRect(cx - 104.0f, cy + 2.0f, 42.0f, 34.0f, 4.0f, 4.0f, amber);
            dc.FillRoundedRect(cx - 56.0f, cy - 36.0f, 42.0f, 22.0f, 4.0f, 4.0f, cyan);
            dc.FillRoundedRect(cx - 56.0f, cy - 11.0f, 42.0f, 22.0f, 4.0f, 4.0f, cyan);
            dc.FillRoundedRect(cx - 56.0f, cy + 14.0f, 42.0f, 22.0f, 4.0f, 4.0f, cyan);
            dc.DrawText("Al2O3\n(+3)×2+(-2)×3=0\nMr = 102", cx + 4.0f, cy - 28.0f, 134.0f, 60.0f, "Droid Sans Fallback", 12.0f, teal);
            dc.DrawText("化合价代数和严格等于 0，清晰区分系数、下标与离子电荷", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, teal);
        }
        else if (Section == 10)
        {
            // 4.1 燃烧三条件与固有着火点红线
            ChemApparatusGfx.DrawBeaker(dc, cx - 122.0f, cy - 12.0f, 92.0f, 52.0f, 0.72f, ParseUtil.ParseColor("#55157A8E"), cyan);
            dc.FillRoundedRect(cx - 132.0f, cy - 18.0f, 112.0f, 7.0f, 2.0f, 2.0f, amber);
            ChemApparatusGfx.DrawFlame(dc, cx - 102.0f, cy - 18.0f, 0.56f, amber, ink, _clock);
            dc.FillEllipse(cx - 54.0f, cy - 22.0f, 6.0f, 4.0f, red);
            dc.FillRoundedRect(cx + 28.0f, cy - 34.0f, 24.0f, 72.0f, 4.0f, 4.0f, ActiveCase == 2 ? cyan : amber);
            ChemApparatusGfx.DrawDashedLine(dc, cx + 14.0f, cy - 6.0f, cx + 130.0f, cy - 6.0f, red, 2.0f);
            dc.DrawText("着火点 250℃ 不动!", cx + 58.0f, cy - 22.0f, 84.0f, 16.0f, "Droid Sans Fallback", 9.4f, red);
            dc.DrawText("着火点是物质固有属性不可降低，浇水是降温至着火点以下", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, amber);
        }
        else if (Section == 11)
        {
            // 4.2 质量守恒定律: beam balance open vs rigid sealed vs balloon buoyancy
            float tilt = ActiveCase == 0 ? 9.0f : (ActiveCase == 1 ? 3.5f : 0.0f);
            dc.DrawLine(cx - 88.0f, cy - tilt, cx + 88.0f, cy + tilt, ink, 3.4f);
            dc.FillRoundedRect(cx - 9.0f, cy, 18.0f, 40.0f, 4.0f, 4.0f, muted);
            dc.FillRoundedRect(cx - 110.0f, cy - tilt + 10.0f, 46.0f, 9.0f, 3.0f, 3.0f, cyan);
            dc.FillRoundedRect(cx + 64.0f, cy + tilt + 10.0f, 46.0f, 9.0f, 3.0f, 3.0f, amber);
            if (ActiveCase == 1)
            {
                dc.FillEllipse(cx - 88.0f, cy - tilt - 24.0f, 14.0f, 18.0f, ParseUtil.ParseColor("#66D47E1E"));
                ChemApparatusGfx.DrawArrow(dc, cx - 88.0f, cy - tilt - 42.0f, cx - 88.0f, cy - tilt - 58.0f, amber, 1.8f);
            }
            dc.DrawText("化学反应前后原子种类、数目、质量三不变（仅适用化学变化）", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, teal);
        }
        else if (Section == 12)
        {
            // 4.3 化学方程式书写: per-element balance preview
            dc.DrawText("4P + 5O2 ==(点燃)== 2P2O5", cx - 124.0f, cy - 38.0f, 248.0f, 24.0f, "Droid Sans Fallback", 15.0f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.FillRoundedRect(cx - 120.0f, cy - 6.0f, 110.0f, 24.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFECE5D6"));
            dc.DrawText("P: 左 4 = 右 4 ✓", cx - 116.0f, cy - 2.0f, 102.0f, 16.0f, "Droid Sans Fallback", 11.0f, cyan, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.FillRoundedRect(cx + 10.0f, cy - 6.0f, 110.0f, 24.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFECE5D6"));
            dc.DrawText("O: 左 10 = 右 10 ✓", cx + 14.0f, cy - 2.0f, 102.0f, 16.0f, "Droid Sans Fallback", 11.0f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.DrawText("尊重客观事实 + 遵守质量守恒：只调前系数，严禁改右下角下标", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, ink);
        }
        else if (Section == 13)
        {
            // 5.1 CO2 性质: 4 litmus flowers + stepped candles
            int k = 0;
            while (k < 4)
            {
                float fx = cx - 102.0f + (float)k * 68.0f;
                uint flowerCol = (k == 0 || k == 3) ? red : violet;
                dc.FillEllipse(fx - 7.0f, cy - 6.0f, 7.0f, 7.0f, flowerCol);
                dc.FillEllipse(fx + 7.0f, cy - 6.0f, 7.0f, 7.0f, flowerCol);
                dc.FillEllipse(fx, cy - 13.0f, 7.0f, 7.0f, flowerCol);
                dc.FillEllipse(fx, cy + 1.0f, 7.0f, 7.0f, flowerCol);
                dc.FillEllipse(fx, cy - 6.0f, 4.0f, 4.0f, amber);
                dc.DrawText("" + (k + 1), fx - 6.0f, cy + 12.0f, 12.0f, 14.0f, "Consolas", 10.0f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
                k = k + 1;
            }
            dc.DrawText("CO2 四花对照：第 3 朵(干+干CO2)仍紫，第 4 朵(湿+CO2)生碳酸变红", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, ink);
        }
        else if (Section == 14)
        {
            if (ActiveCase == 0)
            {
                int i = 0;
                while (i < 3)
                {
                    float x = 96.0f + (float)i * 174.0f;
                    uint mark = i == 0 ? teal : amber;
                    dc.FillRoundedRect(x - 81.0f, 4.0f, 162.0f, 172.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFF6F2E9"));
                    dc.DrawText(i == 0 ? "大理石 + 稀盐酸" : (i == 1 ? "大理石 + 稀硫酸" : "碳酸钠粉末 + 稀盐酸"), x - 80.0f, 14.0f, 160.0f, 18.0f, "Droid Sans Fallback", 11.0f, ink, HorizontalAlignment.Center);
                    ChemApparatusGfx.DrawConicalFlask(dc, x, 42.0f, 78.0f, 86.0f, 0.53f, ParseUtil.ParseColor("#55157A8E"), cyan);
                    dc.FillRoundedRect(x - 16.0f, 116.0f, 32.0f, 7.0f, 3.0f, 3.0f, i == 1 ? muted : border);
                    int j = 0;
                    while (j < (i == 0 ? 6 : (i == 1 ? 0 : 17)))
                    {
                        float q = _clock * (i == 0 ? 0.65f : 1.5f) + (float)j * 0.37f;
                        dc.StrokeEllipse(x + Math.Sinf((float)j * 4.1f) * 14.0f, 114.0f - (q - (float)((int)q)) * 26.0f, 1.7f, 1.7f, cyan, 0.7f);
                        j = j + 1;
                    }
                    dc.DrawText(i == 0 ? "持续、平稳" : (i == 1 ? "硫酸钙覆盖表面" : "过快，难收集"), x - 80.0f, 143.0f, 160.0f, 18.0f, "Droid Sans Fallback", 11.4f, mark, HorizontalAlignment.Center);
                    i = i + 1;
                }
            }
            else if (ActiveCase == 1)
            {
                float surface = 66.0f + 88.0f * (0.96f - 0.49f * 0.86f);
                bool sealedTip = _tip > surface;
                ChemApparatusGfx.DrawConicalFlask(dc, 150.0f, 66.0f, 104.0f, 88.0f, 0.49f, ParseUtil.ParseColor("#55157A8E"), cyan);
                dc.FillRoundedRect(131.0f, 62.0f, 38.0f, 10.0f, 2.0f, 2.0f, muted);
                dc.DrawLine(158.0f, 82.0f, 158.0f, 48.0f, ink, 2.0f);
                dc.DrawLine(158.0f, 48.0f, 222.0f, 48.0f, ink, 2.0f);
                dc.DrawLine(143.0f, _tip - 65.0f, 143.0f, _tip, cyan, 4.0f);
                dc.DrawPath("M 0 0 L 100 0 L 58 100 L 42 100 Z", 126.0f, _tip - 84.0f, 34.0f, 20.0f, ParseUtil.ParseColor("#FFE2F4F7"), cyan, 1.6f);
                dc.FillEllipse(143.0f, _tip, 3.6f, 3.6f, sealedTip ? teal : red);
                ChemApparatusGfx.DrawDashedLine(dc, 180.0f, surface, 254.0f, surface, cyan, 1.0f);
                dc.DrawText("上下拖动长颈漏斗", 270.0f, 42.0f, 240.0f, 24.0f, "Droid Sans Fallback", 15.0f, ink);
                dc.DrawText(sealedTip ? "已液封 · 下端在液面下" : "未液封 · 气体可能逸出", 270.0f, 82.0f, 245.0f, 22.0f, "Droid Sans Fallback", 13.0f, sealedTip ? teal : red);
                dc.DrawText("对照虚线观察漏斗下端的位置", 270.0f, 107.0f, 250.0f, 20.0f, "Droid Sans Fallback", 11.0f, cyan);
            }
            else
            {
                ChemApparatusGfx.DrawGasJar(dc, 115.0f, 52.0f, 92.0f, 104.0f, 0.0f, 0u, cyan, false, false);
                dc.DrawLine(64.0f, 26.0f, 146.0f, 26.0f, muted, 3.0f);
                dc.DrawLine(146.0f, 26.0f, 146.0f, 144.0f, muted, 3.0f);
                ChemApparatusGfx.DrawArrow(dc, 178.0f, 132.0f, 178.0f, 78.0f, cyan, 2.0f);
                dc.DrawLine(171.0f, 48.0f, 238.0f, 14.0f, amber, 4.0f);
                float cycle = _clock - 4.0f * (float)((int)(_clock / 4.0f));
                if (cycle < 2.0f) { ChemApparatusGfx.DrawFlame(dc, 171.0f, 48.0f, 0.45f, amber, red, _clock); }
                dc.StrokeEllipse(171.0f, 48.0f, 13.0f + pulse, 13.0f + pulse, red, 1.4f);
                dc.DrawText("瓶口验满", 267.0f, 40.0f, 228.0f, 24.0f, "Droid Sans Fallback", 16.0f, ink);
                dc.DrawText(cycle < 2.0f ? "观察瓶口的燃着木条" : "木条熄灭 · 集气瓶已满", 267.0f, 78.0f, 243.0f, 20.0f, "Droid Sans Fallback", 12.5f, cyan);
                dc.DrawText("验满与检验气体种类是不同的任务", 267.0f, 108.0f, 258.0f, 20.0f, "Droid Sans Fallback", 11.0f, muted);
            }
        }
        else
        {
            // 5.3 自然界中的碳循环: emission vs sink balance
            dc.FillRoundedRect(cx - 128.0f, cy - 26.0f, 118.0f, 18.0f, 5.0f, 5.0f, amber);
            dc.DrawText("碳排放 (燃烧/煅烧)", cx - 122.0f, cy - 42.0f, 118.0f, 14.0f, "Droid Sans Fallback", 9.6f, amber);
            dc.FillRoundedRect(cx + 10.0f, cy - 26.0f, 118.0f, 18.0f, 5.0f, 5.0f, teal);
            dc.DrawText("碳吸收 (光合/CCS)", cx + 14.0f, cy - 42.0f, 118.0f, 14.0f, "Droid Sans Fallback", 9.6f, teal);
            dc.DrawText("减排 + 增汇双轮协同 → 净碳通量 ≤ 0（碳中和）", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.6f, teal);
        }
    }

    private void RenderSpringSection(DrawingContext dc, float w, float h, float cx, float cy, float pulse, uint cyan, uint amber, uint violet, uint teal, uint ink, uint muted, uint red, uint border)
    {
        ChemSpringLesson sp = ChemSpringLesson.At(Section);
        if (!MinimalChrome)
        {
            dc.DrawText("九下化学图解 · " + sp.Title, 14.0f, 8.0f, w - 28.0f, 18.0f, "Droid Sans Fallback", 12.0f, violet);
        }

        if (Section == 0)
        {
            // 6.1 合金异径晶格 + CO 还原赤铁矿
            int i = 0;
            while (i < 5)
            {
                float ax = cx - 122.0f + (float)i * 22.0f;
                ChemApparatusGfx.DrawSphere3D(dc, ax, cy - 16.0f, 7.5f, cyan, ParseUtil.ParseColor("#1E157A8E"));
                ChemApparatusGfx.DrawSphere3D(dc, ax, cy + 6.0f, 7.5f, cyan, ParseUtil.ParseColor("#1E157A8E"));
                if (i == 1 || i == 3) { ChemApparatusGfx.DrawSphere3D(dc, ax + 11.0f, cy - 5.0f, 4.5f, amber, ParseUtil.ParseColor("#28D47E1E")); }
                i = i + 1;
            }
            dc.StrokeRoundedRect(cx + 16.0f, cy - 18.0f, 108.0f, 24.0f, 6.0f, 6.0f, ink, 1.5f);
            ChemApparatusGfx.DrawFlame(dc, cx + 70.0f, cy + 32.0f, 0.56f, amber, ink, _clock);
            dc.DrawText("合金异径原子阻滞滑移(更硬/熔点低)；CO 炼铁须先通后停点尾气", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);
        }
        else if (Section == 1)
        {
            // 6.2 金属优先置换 Ag -> Cu + 浅绿 Fe2+
            float bar1 = ActiveCase == 0 ? 112.0f : 156.0f;
            float bar2 = ActiveCase == 0 ? 44.0f : (ActiveCase == 1 ? 96.0f : 144.0f);
            dc.FillRoundedRect(cx - 118.0f, cy - 36.0f, 114.0f, 20.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFECE5D6"));
            dc.StrokeRoundedRect(cx - 118.0f, cy - 36.0f, 114.0f, 20.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF8D867A"), 1.0f);
            dc.DrawText("① 优先析出 Ag", cx - 112.0f, cy - 33.0f, 106.0f, 15.0f, "Droid Sans Fallback", 10.5f, ink);
            dc.FillRoundedRect(cx + 6.0f, cy - 32.0f, bar1 * 0.72f, 12.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF7A838C"));
            dc.DrawText("Ag", cx + 6.0f + bar1 * 0.72f + 6.0f, cy - 31.0f, 28.0f, 14.0f, "Consolas", 10.0f, ink);
            dc.FillRoundedRect(cx - 118.0f, cy - 9.0f, 114.0f, 20.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFFBF0DF"));
            dc.StrokeRoundedRect(cx - 118.0f, cy - 9.0f, 114.0f, 20.0f, 4.0f, 4.0f, amber, 1.0f);
            dc.DrawText("② 次之析出 Cu", cx - 112.0f, cy - 6.0f, 106.0f, 15.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF8A4B08"));
            dc.FillRoundedRect(cx + 6.0f, cy - 5.0f, bar2 * 0.72f, 12.0f, 6.0f, 6.0f, amber);
            dc.DrawText("Cu", cx + 6.0f + bar2 * 0.72f + 6.0f, cy - 4.0f, 28.0f, 14.0f, "Consolas", 10.0f, ParseUtil.ParseColor("#FF8A4B08"));
            dc.FillRoundedRect(cx - 118.0f, cy + 18.0f, 114.0f, 20.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFE4F5EE"));
            dc.StrokeRoundedRect(cx - 118.0f, cy + 18.0f, 114.0f, 20.0f, 4.0f, 4.0f, teal, 1.0f);
            dc.DrawText("浅绿色 Fe²⁺ (+2价)", cx - 114.0f, cy + 21.0f, 106.0f, 15.0f, "Droid Sans Fallback", 10.2f, ParseUtil.ParseColor("#FF146444"), HorizontalAlignment.Center, VerticalAlignment.Top);
            dc.DrawText("金属规律：距越远越先置换；铁单质置换一律呈浅绿 +2 价", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);
        }
        else if (Section == 2)
        {
            // 6.3 铁生锈三管控制变量
            int k = 0;
            while (k < 3)
            {
                float tx = cx - 92.0f + (float)k * 76.0f;
                dc.StrokeRoundedRect(tx, cy - 38.0f, 30.0f, 76.0f, 12.0f, 12.0f, cyan, 1.5f);
                if (k == 0) { dc.FillRoundedRect(tx + 3.0f, cy - 6.0f, 24.0f, 40.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#44157A8E")); dc.FillRect(tx + 3.0f, cy - 12.0f, 24.0f, 6.0f, amber); }
                else if (k == 1) { dc.FillRoundedRect(tx + 4.0f, cy + 24.0f, 22.0f, 10.0f, 4.0f, 4.0f, ink); }
                else { dc.FillRoundedRect(tx + 3.0f, cy + 6.0f, 24.0f, 28.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#55157A8E")); dc.FillEllipse(tx + 15.0f, cy + 6.0f, 9.0f, 6.0f, red); }
                dc.FillRoundedRect(tx + 12.0f, cy - 12.0f, 6.0f, 44.0f, 2.0f, 2.0f, k == 2 ? red : muted);
                k = k + 1;
            }
            dc.DrawText("铁生锈须同时接触水和氧气；铝表面致密 Al2O3 保护膜防锈", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);
        }
        else if (Section == 3)
        {
            // 7.1 有色溶液与溶解吸放热
            ChemApparatusGfx.DrawBeaker(dc, cx - 104.0f, cy - 36.0f, 64.0f, 72.0f, 0.70f, ParseUtil.ParseColor("#882288EE"), cyan);
            dc.StrokeRoundedRect(cx - 16.0f, cy - 36.0f, 16.0f, 72.0f, 8.0f, 8.0f, ink, 1.3f);
            float mh = ActiveCase == 2 ? 54.0f : (ActiveCase == 1 ? 20.0f : 36.0f);
            dc.FillRoundedRect(cx - 12.0f, cy + 32.0f - mh, 8.0f, mh, 4.0f, 4.0f, ActiveCase == 2 ? red : cyan);
            dc.DrawText("CuSO4 蓝(均一稳定)\nNH4NO3 吸热降温\nNaOH 放热升温", cx + 16.0f, cy - 26.0f, 134.0f, 62.0f, "Droid Sans Fallback", 10.8f, ink);
            dc.DrawText("溶液特征为均一、稳定、混合物（允许有色），区分乳化与溶解", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);
        }
        else if (Section == 4)
        {
            // 7.2 配制 6% NaCl 溶液误差链
            dc.FillRoundedRect(cx - 120.0f, cy - 18.0f, 240.0f, 22.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFECE5D6"));
            float bw = ActiveCase == 0 ? 110.0f : (ActiveCase == 1 ? 168.0f : 144.0f);
            dc.FillRoundedRect(cx - 120.0f, cy - 18.0f, bw, 22.0f, 6.0f, 6.0f, ActiveCase == 2 ? teal : amber);
            dc.DrawLine(cx + 24.0f, cy - 26.0f, cx + 24.0f, cy + 12.0f, cyan, 2.0f);
            dc.DrawText("左码右物偏小 · 俯视量水偏大 · 装瓶洒出因均一性 w 严格不变", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);
        }
        else if (Section == 5)
        {
            // 7.3 溶解度曲线 KNO3 / NaCl / Ca(OH)2
            dc.StrokeRoundedRect(cx - 118.0f, cy - 44.0f, 236.0f, 84.0f, 8.0f, 8.0f, border, 1.2f);
            dc.DrawLine(cx - 104.0f, cy + 20.0f, cx - 20.0f, cy + 2.0f, cyan, ActiveCase == 0 ? 3.0f : 1.6f);
            dc.DrawLine(cx - 20.0f, cy + 2.0f, cx + 104.0f, cy - 34.0f, cyan, ActiveCase == 0 ? 3.0f : 1.6f);
            dc.DrawLine(cx - 104.0f, cy + 4.0f, cx + 104.0f, cy + 1.0f, teal, ActiveCase == 1 ? 3.0f : 1.6f);
            dc.DrawLine(cx - 104.0f, cy + 30.0f, cx + 104.0f, cy + 34.0f, red, ActiveCase == 2 ? 3.0f : 1.6f);
            ChemApparatusGfx.DrawDashedLine(dc, cx - 32.0f + pulse * 6.0f, cy - 38.0f, cx - 32.0f + pulse * 6.0f, cy + 34.0f, amber, 1.3f);
            dc.DrawText("饱和 w = S/(100+S)×100%，Ca(OH)2 升温溶解度反降；粗盐余热蒸干", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);
        }
        else if (Section == 6)
        {
            // 8.1 pH 0-14 色带 + 浓硫酸酸入水
            int pi = 0;
            while (pi < 7)
            {
                uint cCol = pi == 0 ? red : (pi == 1 ? amber : (pi == 2 ? ParseUtil.ParseColor("#FFEAB308") : (pi == 3 ? teal : (pi == 4 ? cyan : (pi == 5 ? ParseUtil.ParseColor("#FF3B82F6") : violet)))));
                dc.FillRoundedRect(cx - 126.0f + (float)pi * 24.0f, cy - 20.0f, 22.0f, 20.0f, 3.0f, 3.0f, cCol);
                pi = pi + 1;
            }
            ChemApparatusGfx.DrawBeaker(dc, cx + 60.0f, cy - 36.0f, 56.0f, 70.0f, 0.58f, ParseUtil.ParseColor("#55157A8E"), cyan);
            dc.DrawLine(cx + 108.0f, cy - 42.0f, cx + 108.0f, cy - 2.0f, amber, 2.5f);
            dc.DrawText("pH 越小酸性越强，湿试纸稀释向 7 靠；浓硫酸必须酸入水不断搅", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);
        }
        else if (Section == 7)
        {
            if (ActiveCase == 1)
            {
                dc.DrawText("温度变化 · 恰好中和时达到峰值", 42.0f, 22.0f, 400.0f, 24.0f, "Droid Sans Fallback", 14.0f, cyan);
                dc.DrawLine(78.0f, 132.0f, 458.0f, 132.0f, muted, 1.0f);
                dc.DrawLine(78.0f, 122.0f, 268.0f, 60.0f, amber, 2.2f);
                dc.DrawLine(268.0f, 60.0f, 458.0f, 98.0f, cyan, 2.2f);
                dc.FillEllipse(268.0f, 60.0f, 5.0f + pulse * 0.35f, 5.0f + pulse * 0.35f, red);
                dc.DrawText("29.8 ℃", 282.0f, 40.0f, 110.0f, 18.0f, "Droid Sans Fallback", 12.0f, red);
                dc.DrawText("25 ℃", 48.0f, 100.0f, 70.0f, 18.0f, "Droid Sans Fallback", 11.0f, ink);
                dc.DrawText("20 mL", 249.0f, 138.0f, 76.0f, 18.0f, "Droid Sans Fallback", 11.0f, ink);
                dc.DrawText("加入盐酸的体积", 393.0f, 138.0f, 110.0f, 18.0f, "Droid Sans Fallback", 11.0f, ink);
                return;
            }
            if (ActiveCase == 2)
            {
                dc.DrawText("微观离子账本 · 旁观离子数目不变", 42.0f, 22.0f, 440.0f, 22.0f, "Droid Sans Fallback", 14.0f, cyan);
                dc.DrawText("Na⁺          Cl⁻                       Na⁺          Cl⁻", 98.0f, 55.0f, 420.0f, 22.0f, "Droid Sans Fallback", 14.0f, muted);
                dc.DrawText("H⁺   +   OH⁻", 98.0f + pulse, 104.0f, 145.0f, 24.0f, "Droid Sans Fallback", 17.0f, amber);
                ChemApparatusGfx.DrawArrow(dc, 234.0f, 113.0f, 311.0f, 113.0f, cyan, 2.0f);
                dc.DrawText("H₂O", 348.0f, 104.0f, 100.0f, 24.0f, "Droid Sans Fallback", 17.0f, teal);
                return;
            }
            // 8.2 酸碱中和滴定: burette + conical flask + pH S-curve
            ChemApparatusGfx.DrawConicalFlask(dc, cx - 84.0f, cy - 22.0f, 54.0f, 58.0f, 0.45f, ActiveCase == 0 ? ParseUtil.ParseColor("#99C94A84") : ParseUtil.ParseColor("#44157A8E"), cyan);
            dc.DrawLine(cx - 84.0f, cy - 46.0f, cx - 84.0f, cy - 24.0f, ink, 3.0f);
            dc.StrokeRoundedRect(cx - 16.0f, cy - 42.0f, 148.0f, 80.0f, 8.0f, 8.0f, border, 1.2f);
            dc.DrawLine(cx - 6.0f, cy - 26.0f, cx + 48.0f, cy - 20.0f, ParseUtil.ParseColor("#FFC94A84"), 2.2f);
            dc.DrawLine(cx + 48.0f, cy - 20.0f, cx + 64.0f, cy + 22.0f, teal, 2.8f);
            dc.DrawLine(cx + 64.0f, cy + 22.0f, cx + 122.0f, cy + 28.0f, cyan, 2.2f);
            dc.FillEllipse(cx + 56.0f, cy + pulse * 0.3f, 5.5f, 5.5f, amber);
            dc.DrawText("中和反应放热且 pH 骤降过 7，微观实质 H+ + OH- == H2O", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.5f, teal);
        }
        else if (Section == 8)
        {
            // 8.3 几种重要的盐: Cu(OH)2 blue precipitate + 3-redline purifier
            dc.StrokeRoundedRect(cx - 108.0f, cy - 38.0f, 38.0f, 76.0f, 14.0f, 14.0f, cyan, 1.6f);
            dc.FillRoundedRect(cx - 105.0f, cy + 14.0f, 32.0f, 22.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF2563EB"));
            dc.DrawText("纯碱 Na2CO3 = 盐\n复分解必生 ↓ / ↑ / H2O\n除杂：不增·不减·易分", cx - 50.0f, cy - 30.0f, 184.0f, 64.0f, "Droid Sans Fallback", 11.0f, teal);
            dc.DrawText("纯碱由 Na+ 与 CO₃²- 构成属盐非碱；除杂严守三红线", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);
        }
        else if (Section == 9)
        {
            string title = ActiveCase == 0 ? "化石能源 · 不可再生" : (ActiveCase == 1 ? "氢能 · 燃烧产物是水" : "化学电池 · 能量转换");
            dc.DrawText(title, 52.0f, 22.0f, 428.0f, 24.0f, "Droid Sans Fallback", 15.0f, cyan);
            if (ActiveCase == 1) { ChemApparatusGfx.DrawFlame(dc, 107.0f, 122.0f, 1.1f, amber, cyan, _clock); }
            else
            {
                dc.FillRoundedRect(72.0f, 74.0f, 78.0f, 40.0f, 6.0f, 6.0f, ActiveCase == 0 ? muted : teal);
                dc.DrawText(ActiveCase == 0 ? "煤与石油" : "−   电池   +", 75.0f, 86.0f, 76.0f, 18.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FFFFFFFF"), HorizontalAlignment.Center);
            }
            ChemApparatusGfx.DrawArrow(dc, 177.0f, cy, 226.0f + pulse, cy, amber, 2.0f);
            dc.DrawText(ActiveCase == 0 ? "石油分馏 · 物理变化\n煤的干馏 · 化学变化" : (ActiveCase == 1 ? "2H₂ + O₂ → 2H₂O\n燃烧阶段不产生二氧化碳" : "化学能 → 电能\n外电路中形成电流"), 256.0f, 74.0f, 255.0f, 64.0f, "Droid Sans Fallback", 13.0f, ink);
        }
        else if (Section == 10)
        {
            // 9.2 化学与材料研制: Organic vs Inorganic carbon trays
            dc.FillRoundedRect(cx - 118.0f, cy - 34.0f, 108.0f, 62.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFF4EFE5"));
            dc.StrokeRoundedRect(cx - 118.0f, cy - 34.0f, 108.0f, 62.0f, 8.0f, 8.0f, teal, 1.5f);
            dc.DrawText("有机物\nCH4 / 塑料", cx - 112.0f, cy - 22.0f, 96.0f, 40.0f, "Droid Sans Fallback", 10.8f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.FillRoundedRect(cx + 10.0f, cy - 34.0f, 108.0f, 62.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFF1ECFA"));
            dc.StrokeRoundedRect(cx + 10.0f, cy - 34.0f, 108.0f, 62.0f, 8.0f, 8.0f, amber, 1.5f);
            dc.DrawText("无机含碳例外\nCO2 / CaCO3", cx + 16.0f, cy - 22.0f, 96.0f, 40.0f, "Droid Sans Fallback", 10.8f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.DrawText("CO、CO2、H2CO3 与碳酸盐归无机；羊毛灼烧有烧焦羽毛味", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);
        }
        else if (Section == 11)
        {
            // 9.3 化学与人体健康: Ca / Fe / I / Zn element tiles
            string[] els = "Ca 骨骼|Fe 血红|I 甲状|Zn 发育".Split("|");
            int ei = 0;
            while (ei < 4)
            {
                float bx = cx - 148.0f + (float)ei * 76.0f;
                dc.FillRoundedRect(bx, cy - 24.0f, 68.0f, 48.0f, 7.0f, 7.0f, ParseUtil.ParseColor("#FFECE5D6"));
                dc.StrokeRoundedRect(bx, cy - 24.0f, 68.0f, 48.0f, 7.0f, 7.0f, ei == ActiveCase ? amber : cyan, 1.3f);
                dc.DrawText(els[ei], bx + 4.0f, cy - 10.0f, 60.0f, 22.0f, "Droid Sans Fallback", 10.5f, ei == ActiveCase ? amber : ink, HorizontalAlignment.Center, VerticalAlignment.Center);
                ei = ei + 1;
            }
            dc.DrawText("六大营养素均衡膳食，补钙补铁均指宏观“元素”而非单质", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);
        }
        else
        {
            // 9.4 化学与环境保护: rain cloud + pH 5.6 threshold gauge
            dc.FillEllipse(cx - 78.0f, cy - 18.0f, 34.0f, 14.0f, muted);
            float ry = cy + ChemCoreClient.Wrap(_clock * 40.0f, 28.0f);
            dc.DrawLine(cx - 92.0f, ry, cx - 95.0f, ry + 8.0f, red, 1.8f);
            dc.DrawLine(cx - 70.0f, ry, cx - 73.0f, ry + 8.0f, red, 1.8f);
            dc.FillRoundedRect(cx - 12.0f, cy - 8.0f, 136.0f, 18.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFECE5D6"));
            dc.FillRoundedRect(cx - 12.0f, cy - 8.0f, 88.0f, 18.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#44B63B32"));
            dc.DrawLine(cx + 76.0f, cy - 16.0f, cx + 76.0f, cy + 16.0f, amber, 2.0f);
            dc.DrawText("pH < 5.6 酸雨界限", cx + 18.0f, cy - 30.0f, 112.0f, 14.0f, "Droid Sans Fallback", 9.6f, amber);
            dc.DrawText("正常雨水溶 CO2 约 pH=5.6，pH < 5.6 才称酸雨；推广可降解塑料", 14.0f, h - 22.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);
        }
    }
}
