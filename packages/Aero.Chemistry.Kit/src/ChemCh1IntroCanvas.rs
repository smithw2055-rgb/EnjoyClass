module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 1 (开启化学之门, Stage 1 — strictly Chinese substance names, NO chemical formulas!):
// 1.1 4-Quadrant Chemistry Showcase, 1.2 Boiling vs Tilted-Tube Copper Carbonate Heating (one-way!),
// 1.3 Borosilicate Graduated Cylinder Parallax + Realistic 3-Zone Alcohol Lamp Safety.
public class ChemCh1IntroRenderer
{
    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFB86B14");
        uint teal = ParseUtil.ParseColor("#FF1A845C");
        uint violet = ParseUtil.ParseColor("#FF6847C4");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF68707A");
        uint panel = ParseUtil.ParseColor("#FFFEFDFB");

        if (c.SubMode == 2)
        {
            // 1.3 Graduated cylinder concave meniscus parallax + realistic 3-zone alcohol lamp
            c.DrawBackdrop(dc, w, h, "1.3 量筒凹液面俯仰视几何误差与酒精灯安全台");
            float angleDeg = Math.Clampf(c.ParamA, -30.0f, 30.0f);
            float targetMl = Math.Clampf(c.ParamB > 5.0f ? c.ParamB : 50.0f, 10.0f, 90.0f);
            bool measureMode = c.ToggleA;
            float rad = angleDeg * 0.0174533f;
            float cosR = Math.Cosf(rad);
            float tanR = Math.Sinf(rad) / (cosR > 0.2f ? cosR : 0.2f);
            float delta = 6.5f * tanR;
            float realMl = measureMode ? Math.Clampf(targetMl - delta, 0.0f, 100.0f) : targetMl;
            float readMl = measureMode ? targetMl : Math.Clampf(targetMl + delta, 0.0f, 100.0f);

            float cx = w * 0.34f;
            float botY = h - 84.0f;
            float topY = 86.0f;
            float span = botY - topY;

            // Hexagonal glass foot + borosilicate graduated cylinder body
            dc.FillEllipse(cx, botY + 8.0f, 62.0f, 6.0f, ParseUtil.ParseColor("#55040A12"));
            dc.DrawPath("M 8 0 L 92 0 L 100 100 L 0 100 Z", cx - 58.0f, botY - 2.0f, 116.0f, 13.0f, ParseUtil.ParseColor("#FF254058"), cyan, 1.3f);
            dc.FillRoundedRect(cx - 44.0f, topY, 88.0f, span, 6.0f, 6.0f, ParseUtil.ParseColor("#1E64BEEB"));
            float liqH = span * (realMl / 100.0f);
            float meniscusY = botY - liqH;
            dc.FillRoundedRect(cx - 41.0f, meniscusY, 82.0f, liqH, 3.0f, 3.0f, ParseUtil.ParseColor("#6638E2FF"));
            // True concave meniscus (walls climb up +5 px, center dips to exact meniscusY)
            float wave = Math.Sinf(c.AnimClock * 2.2f) * 0.8f;
            dc.DrawLine(cx - 41.0f, meniscusY - 5.5f, cx - 20.0f, meniscusY - 0.5f + wave, cyan, 2.0f);
            dc.DrawLine(cx - 20.0f, meniscusY - 0.5f + wave, cx, meniscusY + 1.0f + wave, ink, 2.2f);
            dc.DrawLine(cx, meniscusY + 1.0f + wave, cx + 20.0f, meniscusY - 0.5f + wave, ink, 2.2f);
            dc.DrawLine(cx + 20.0f, meniscusY - 0.5f + wave, cx + 41.0f, meniscusY - 5.5f, cyan, 2.0f);
            dc.StrokeRoundedRect(cx - 44.0f, topY, 88.0f, span, 6.0f, 6.0f, cyan, 1.9f);
            // Left glass specular highlight
            dc.DrawLine(cx - 36.0f, topY + 8.0f, cx - 36.0f, botY - 10.0f, ParseUtil.ParseColor("#55FFFFFF"), 2.4f);

            // Graduated tick marks 10..90 mL with labels
            int tick = 10;
            while (tick <= 90)
            {
                float ty = botY - span * ((float)tick / 100.0f);
                bool major = (tick % 20 == 0);
                dc.DrawLine(cx + (major ? 14.0f : 25.0f), ty, cx + 42.0f, ty, major ? ink : muted, major ? 1.5f : 1.0f);
                if (major) { dc.DrawText("" + tick, cx + 48.0f, ty - 7.0f, 28.0f, 14.0f, "Consolas", 9.5f, muted); }
                tick = tick + 10;
            }

            // Virtual eye + dashed sight ray tangent to concave meniscus bottom hitting exact scale wall
            float eyeX = cx - 144.0f;
            float eyeY = Math.Clampf(meniscusY - angleDeg * 2.1f, topY + 10.0f, botY - 10.0f);
            float hitY = botY - span * (readMl / 100.0f);
            dc.FillEllipse(eyeX, eyeY, 16.0f, 9.5f, ParseUtil.ParseColor("#FF14283D"));
            dc.StrokeEllipse(eyeX, eyeY, 16.0f, 9.5f, amber, 1.8f);
            dc.FillEllipse(eyeX + 4.0f, eyeY, 5.0f, 5.0f, cyan);
            bool level = Math.Absf(angleDeg) < 1.0f;
            ChemApparatusGfx.DrawDashedLine(dc, eyeX + 16.0f, eyeY, cx + 44.0f, hitY, level ? teal : red, 2.0f);
            dc.FillEllipse(cx, meniscusY + 1.0f, 3.8f, 3.8f, amber);
            dc.FillEllipse(cx + 44.0f, hitY, 4.8f, 4.8f, level ? teal : red);

            // Right telemetry readout card + realistic alcohol lamp safety inset
            float rx = w * 0.55f;
            float rw = w * 0.41f;
            dc.FillRoundedRect(rx, 86.0f, rw, 152.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(rx, 86.0f, rw, 152.0f, 10.0f, 10.0f, cyan, 1.1f);
            dc.DrawText(measureMode ? "模式：定体积量取 (目标 " + ChemCoreClient.Fmt1(targetMl) + " mL)" : "模式：读固定液柱", rx + 12.0f, 96.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, cyan);
            dc.DrawText("视线倾角：" + ChemCoreClient.Fmt1(angleDeg) + "°" + (angleDeg > 1.0f ? "（俯视）" : (angleDeg < -1.0f ? "（仰视）" : "（平视）")), rx + 12.0f, 122.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, amber);
            dc.DrawText("视线读数 V_读 = " + ChemCoreClient.Fmt1(readMl) + " mL", rx + 12.0f, 148.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 13.0f, ink);
            dc.DrawText("真实体积 V_真 = " + ChemCoreClient.Fmt1(realMl) + " mL", rx + 12.0f, 174.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 13.0f, teal);
            dc.DrawText(level ? "平视凹液面最低处无误差：V_读 = V_真 ✓" : (measureMode ? (angleDeg > 0.0f ? "俯视量取：提前读到目标刻度，真实体积偏小！" : "仰视量取：真实体积偏大！") : (angleDeg > 0.0f ? "俯视读数：读数偏大！" : "仰视读数：读数偏小！")), rx + 12.0f, 204.0f, rw - 24.0f, 28.0f, "Droid Sans Fallback", 11.2f, level ? teal : red);

            // Realistic Alcohol Lamp Safety Box
            float ly = 248.0f;
            dc.FillRoundedRect(rx, ly, rw, 98.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(rx, ly, rw, 98.0f, 10.0f, 10.0f, c.ToggleB ? red : teal, 1.3f);
            ChemApparatusGfx.DrawAlcoholLamp(dc, rx + 46.0f, ly + 86.0f, 0.92f, true, c.ToggleB, c.AnimClock);
            dc.DrawText(c.ToggleB ? "警报！严禁嘴吹酒精灯\n气流把火焰压入灯内易回火爆炸！" : "酒精灯安全三禁：\n灯帽盖灭 · 禁互点 · 禁燃着添酒", rx + 92.0f, ly + 22.0f, rw - 104.0f, 64.0f, "Droid Sans Fallback", 11.2f, c.ToggleB ? red : teal);

            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 1, "误差规律：读数“俯大仰小”  |  定体积量取“俯小仰大”", "", !c.ToggleB, c.ToggleB ? "触发安全警示" : "规范操作校验");
            return;
        }

        if (c.SubMode == 0)
        {
            // 1.1 Interactive 4-Quadrant Chemistry Science Showcase
            int sel = c.ModeTag % 4;
            c.DrawBackdrop(dc, w, h, "1.1 认识化学科学 · 创造自然界原本没有的新物质");
            string[] titles = "新材料研制|新能源与电池|医药合成突破|绿色环保治理".Split("|");
            string[] descs = "碳纤维、合成橡胶与光刻胶\n从原料经化学合成得高性能新材料|锂电池电解液与清洁氢能\n推动高效储能与低碳交通转型|青霉素与靶向抗病新药\n人工合成守护人类健康|烟气脱硫、海水淡化与可降解塑料\n源头减排体现绿色化学理念".Split("|");
            float cw = (w - 68.0f) * 0.50f;
            float ch = 112.0f;
            int qi = 0;
            while (qi < 4)
            {
                float qx = 26.0f + (float)(qi % 2) * (cw + 16.0f);
                float qy = 88.0f + (float)(qi / 2) * (ch + 12.0f);
                bool active = (qi == sel);
                uint acc = qi == 0 ? cyan : (qi == 1 ? amber : (qi == 2 ? violet : teal));
                dc.FillRoundedRect(qx, qy, cw, ch, 10.0f, 10.0f, active ? ParseUtil.ParseColor("#FFF4EFE5") : panel);
                dc.StrokeRoundedRect(qx, qy, cw, ch, 10.0f, 10.0f, active ? acc : ParseUtil.ParseColor("#FF284662"), active ? 2.0f : 1.1f);
                ChemApparatusGfx.DrawSphere3D(dc, qx + 26.0f, qy + 30.0f, 9.0f, acc, ParseUtil.ParseColor("#3338E2FF"));
                dc.DrawText(titles[qi], qx + 46.0f, qy + 18.0f, cw - 58.0f, 22.0f, "Droid Sans Fallback", 13.5f, acc);
                dc.DrawText(descs[qi], qx + 18.0f, qy + 48.0f, cw - 36.0f, 52.0f, "Droid Sans Fallback", 11.4f, ink);
                qi = qi + 1;
            }
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 1, "化学核心：在原子、分子水平研究物质组成、结构、性质与转化", "", true, "Stage 1 宏观认识化学");
            return;
        }

        // 1.2 Physical vs Chemical Change apparatus (fixes C-02 tilted test tube & one-way reaction + C-06 no Stage-1 formulas!)
        bool isChem = c.ToggleA;
        bool propCard = (c.ModeTag % 2 == 1);
        c.DrawBackdrop(dc, w, h, propCard ? "1.2 物质“性质” vs “变化”双栏辨析台" : "1.2 物理变化 vs 化学变化本质对照台");

        float bx = 26.0f;
        float by = 88.0f;
        float bw = w * 0.54f;
        float bh = 248.0f;
        dc.FillRoundedRect(bx, by, bw, bh, 12.0f, 12.0f, panel);
        dc.StrokeRoundedRect(bx, by, bw, bh, 12.0f, 12.0f, isChem ? amber : cyan, 1.5f);
        dc.DrawText(isChem ? "化学变化台：加热绿色碱式碳酸铜（管口略向下倾斜）" : "物理变化台：酒精灯加热沸腾的蒸馏水", bx + 14.0f, by + 10.0f, bw - 28.0f, 22.0f, "Droid Sans Fallback", 12.4f, isChem ? amber : cyan);

        if (!isChem)
        {
            // Boiling borosilicate beaker over wire gauze & realistic alcohol lamp
            float acx = bx + bw * 0.48f;
            float baseY = by + 204.0f;
            ChemApparatusGfx.DrawAlcoholLamp(dc, acx, baseY, 0.90f, true, false, c.AnimClock);
            // Tripod & wire gauze
            dc.DrawLine(acx - 46.0f, baseY - 62.0f, acx + 46.0f, baseY - 62.0f, muted, 3.0f);
            dc.DrawLine(acx - 38.0f, baseY - 62.0f, acx - 50.0f, baseY, muted, 2.2f);
            dc.DrawLine(acx + 38.0f, baseY - 62.0f, acx + 50.0f, baseY, muted, 2.2f);
            ChemApparatusGfx.DrawBeaker(dc, acx - 42.0f, baseY - 144.0f, 84.0f, 80.0f, 0.56f, ParseUtil.ParseColor("#6638E2FF"), cyan);
            // Rising steam bubbles + wispy vapor
            int b = 0;
            while (b < 5)
            {
                float phase = ChemCoreClient.Wrap(c.AnimClock * 42.0f + (float)b * 15.0f, 68.0f);
                float bpx = acx - 24.0f + (float)b * 12.0f + Math.Sinf(c.AnimClock * 3.0f + (float)b) * 3.0f;
                float bpy = baseY - 72.0f - phase;
                dc.StrokeEllipse(bpx, bpy, 3.8f, 3.8f, bpy < baseY - 108.0f ? muted : ink, 1.2f);
                b = b + 1;
            }
            dc.DrawText("仅液态水受热变为水蒸气，遇冷复原 → 无新物质生成！", bx + 14.0f, by + bh - 32.0f, bw - 28.0f, 22.0f, "Droid Sans Fallback", 11.4f, ink);
        }
        else
        {
            // Authentic solid-heating setup: retort stand + mouth-tilted-downward test tube + alcohol lamp + delivery tube into cloudy limewater
            float baseY = by + 206.0f;
            float tx = bx + 54.0f;
            float ty = by + 70.0f;
            // One-way reaction progress (0..1 over 10s, stays black at end instead of oscillating green<->black!)
            float prog = Math.Clampf(c.AnimClock * 0.14f, 0.0f, 1.0f);
            uint powCol = prog < 0.35f ? teal : (prog < 0.72f ? ParseUtil.ParseColor("#FF2B5B4A") : ParseUtil.ParseColor("#FF222A33"));
            ChemApparatusGfx.DrawRetortStand(dc, bx + 26.0f, baseY, by + 44.0f, ty + 26.0f, tx + 68.0f);
            ChemApparatusGfx.DrawTiltedTestTube(dc, tx, ty, 118.0f, 44.0f, powCol, false, cyan);
            // Condensing water droplets inside inclined tube mouth
            if (prog > 0.25f)
            {
                dc.FillEllipse(tx + 92.0f, ty + 34.0f, 2.8f, 3.5f, cyan);
                dc.FillEllipse(tx + 100.0f, ty + 38.0f, 2.5f, 3.2f, cyan);
            }
            ChemApparatusGfx.DrawAlcoholLamp(dc, tx + 24.0f, baseY, 0.85f, true, false, c.AnimClock);
            // Bent glass delivery tube into limewater test tube
            float tubeOutX = tx + 128.0f;
            float tubeOutY = ty + 23.0f;
            float lwX = bx + bw - 68.0f;
            dc.DrawLine(tubeOutX, tubeOutY, lwX + 18.0f, tubeOutY, ParseUtil.ParseColor("#AA95AFC6"), 3.4f);
            dc.DrawLine(lwX + 18.0f, tubeOutY, lwX + 18.0f, baseY - 22.0f, ParseUtil.ParseColor("#AA95AFC6"), 3.4f);
            // Limewater test tube gradually turning milky white
            uint lwCol = prog > 0.45f ? ParseUtil.ParseColor("#BBEAF6FF") : ParseUtil.ParseColor("#4438E2FF");
            dc.FillRoundedRect(lwX + 3.0f, baseY - 56.0f, 30.0f, 52.0f, 8.0f, 8.0f, lwCol);
            dc.StrokeRoundedRect(lwX, baseY - 82.0f, 36.0f, 80.0f, 10.0f, 10.0f, cyan, 1.6f);
            float bubY = baseY - 22.0f - ChemCoreClient.Wrap(c.AnimClock * 28.0f, 32.0f);
            dc.StrokeEllipse(lwX + 18.0f, bubY, 3.2f, 3.2f, ink, 1.2f);
            dc.DrawText("绿粉变黑 + 管口水珠 + 石灰水变浑浊 → 生成三种新物质！", bx + 14.0f, by + bh - 32.0f, bw - 28.0f, 22.0f, "Droid Sans Fallback", 11.4f, teal);
        }

        // Right panel: Essence ruler or Property-vs-Change comparison card + locked Stage-1 MicroLens
        float rx2 = bx + bw + 12.0f;
        float rw2 = w - rx2 - 20.0f;
        dc.FillRoundedRect(rx2, by, rw2, 146.0f, 10.0f, 10.0f, panel);
        dc.StrokeRoundedRect(rx2, by, rw2, 146.0f, 10.0f, 10.0f, propCard ? violet : ParseUtil.ParseColor("#FF335577"), 1.2f);
        if (propCard)
        {
            dc.DrawText("性质（能力） vs 变化（过程）", rx2 + 12.0f, by + 10.0f, rw2 - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, violet);
            dc.DrawText("• 物理性质：酒精易挥发、铜导电\n• 化学性质：酒精能燃烧、碱式碳酸铜受热易分解\n• 变化过程：酒精正在燃烧、铁杵磨成针", rx2 + 12.0f, by + 36.0f, rw2 - 24.0f, 102.0f, "Droid Sans Fallback", 11.0f, ink);
        }
        else
        {
            dc.DrawText("核心辨析标尺", rx2 + 12.0f, by + 10.0f, rw2 - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, amber);
            dc.DrawText("• 唯一本质：有无新物质生成\n• 发光/放热/冒泡/变色只是伴随现象\n• 加热固体试管口必须略向下倾斜，防冷凝水倒流炸裂试管", rx2 + 12.0f, by + 36.0f, rw2 - 24.0f, 102.0f, "Droid Sans Fallback", 11.0f, ink);
        }
        MicroLensOverlay.Render(dc, rx2, by + 154.0f, rw2, 94.0f, 1, false, "locked", c.AnimClock, "");
        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 1, isChem ? "碱式碳酸铜 —加热→ 氧化铜 + 水 + 二氧化碳" : "水(液) —加热→ 水蒸气(气)（无新物质）", "", true, "Stage 1 仅展示文字表达式");
    }
}
