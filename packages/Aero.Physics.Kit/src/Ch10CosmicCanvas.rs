module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 10 (Particles to the Universe) lifelike animated modular vector renderer:
// - SubMode 0: Scale Ladder + Brownian dust/water molecules + Coexisting intermolecular force curves (ToggleB)
// - SubMode 1: Electrostatics conservation ledger + Glass/Silk vs Rubber/Fur (ToggleA) + Neutral Paper-Scrap Induction + Electroscope
// - SubMode 2: 10.3 Rutherford Planetary Atom & Quark Substructure Zoom
// - SubMode 3: 10.4 Heliocentric Solar System Orrery (vs Geocentric Epicycle contrast via ToggleA)
// - SubMode 4: 10.5 Milky Way Galaxy, Light-Year Scale & Cosmological Redshift Expansion
public class Ch10CosmicRenderer
{
    public static void Render(DrawingContext dc, SpringLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFD97706");
        uint teal = ParseUtil.ParseColor("#FF0F8B6C");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF5C6670");
        uint red = ParseUtil.ParseColor("#FFC84632");
        uint steel = ParseUtil.ParseColor("#FF6B7B8C");
        uint panel = ParseUtil.ParseColor("#FFF9F6F0");

        if (c.SubMode == 1)
        {
            // 10.2 Electrostatics: Conservation Ledger + Glass/Silk vs Rubber/Fur + Paper-Scrap Induction Visual + Electroscope
            int rubs = (int)(Math.Clampf(c.ParamA, 0.0f, 20.0f) + 0.5f);
            float dist = Math.Clampf(c.ParamB, 1.0f, 20.0f);
            bool rubberFur = c.ToggleA;
            int xfer = rubs * 50;
            bool polar = rubs > 0 && dist <= 5.0f;
            c.DrawBackdrop(dc, w, h, rubberFur ? "10.2 橡胶棒摩擦毛皮 · 电子转移守恒与纸屑感应" : "10.2 玻璃棒摩擦丝绸 · 电子转移守恒与纸屑感应");

            string rodLbl = rubberFur ? ("橡胶棒 -" + xfer + "e") : ("玻璃棒 +" + xfer + "e");
            string clothLbl = rubberFur ? ("毛皮 +" + xfer + "e") : ("丝绸 -" + xfer + "e");
            uint rodCol = rubberFur ? cyan : amber;
            uint clothCol = rubberFur ? amber : cyan;

            dc.FillRoundedRect(52.0f, 82.0f, 168.0f, 30.0f, 13.0f, 13.0f, rodCol);
            FormulaDraw.Text(dc, rodLbl, 66.0f, 87.0f, 140.0f, 20.0f, "Droid Sans Fallback", 13.5f, ParseUtil.ParseColor("#FFFFFFFF"));
            dc.FillRoundedRect(292.0f, 82.0f, 168.0f, 30.0f, 13.0f, 13.0f, clothCol);
            FormulaDraw.Text(dc, clothLbl, 308.0f, 87.0f, 140.0f, 20.0f, "Droid Sans Fallback", 13.5f, ParseUtil.ParseColor("#FFFFFFFF"));

            if (rubs > 0)
            {
                // Animated electrons transferring (Glass->Silk rightward; Fur->Rubber leftward!)
                int ei = 0;
                while (ei < 3)
                {
                    float ePh = c.AnimClock * 0.9f + (float)ei * 0.33f;
                    float ef = ePh - (float)((int)ePh);
                    float exE = rubberFur ? (288.0f - ef * 64.0f) : (224.0f + ef * 64.0f);
                    float eyE = 97.0f - Math.Sinf(ef * 3.14159f) * 14.0f;
                    dc.FillEllipse(exE, eyE, 4.0f, 4.0f, cyan);
                    ei = ei + 1;
                }
            }

            FormulaDraw.Text(dc, "总质子数 = 10000（不变） | 总电子数 = 10000（转移守恒）", 52.0f, 126.0f, 440.0f, 22.0f, "Droid Sans Fallback", 14.0f, teal);

            // Lifelike Neutral Paper-Scrap Electrostatic Induction Sandbox!
            float indY = 212.0f;
            float rodEndX = 166.0f;
            float scrapX = rodEndX + 26.0f + Math.Clampf(dist, 1.0f, 20.0f) * 7.5f;
            dc.FillRoundedRect(52.0f, indY - 12.0f, 114.0f, 24.0f, 10.0f, 10.0f, rodCol);
            FormulaDraw.Text(dc, rubs > 0 ? (rubberFur ? "- - - 棒" : "+ + + 棒") : "未带电棒", 64.0f, indY - 7.0f, 92.0f, 16.0f, "Droid Sans Fallback", 11.5f, ParseUtil.ParseColor("#FFFFFFFF"));
            // Neutral paper scrap card
            dc.FillRoundedRect(scrapX, indY - 22.0f, 84.0f, 44.0f, 6.0f, 6.0f, panel);
            dc.StrokeRoundedRect(scrapX, indY - 22.0f, 84.0f, 44.0f, 6.0f, 6.0f, polar ? teal : ink, polar ? 2.0f : 1.3f);
            if (polar)
            {
                FormulaDraw.Text(dc, rubberFur ? "+ +" : "- -", scrapX + 8.0f, indY - 10.0f, 30.0f, 18.0f, "Consolas", 13.5f, rubberFur ? red : cyan);
                FormulaDraw.Text(dc, rubberFur ? "- -" : "+ +", scrapX + 48.0f, indY - 10.0f, 30.0f, 18.0f, "Consolas", 13.5f, rubberFur ? cyan : red);
                c.DrawArrow(dc, scrapX - 2.0f, indY, rodEndX + 8.0f, indY, teal, 3.0f);
                FormulaDraw.Text(dc, "近端异种感应电荷", scrapX - 6.0f, indY + 26.0f, 112.0f, 16.0f, "Droid Sans Fallback", 10.5f, teal);
            }
            else
            {
                FormulaDraw.Text(dc, "+ - + -", scrapX + 12.0f, indY - 9.0f, 64.0f, 18.0f, "Consolas", 12.5f, muted);
                FormulaDraw.Text(dc, "中性纸屑 (净电荷=0)", scrapX - 10.0f, indY + 26.0f, 120.0f, 16.0f, "Droid Sans Fallback", 10.5f, muted);
            }
            FormulaDraw.Text(dc, "棒与纸屑距离：" + LabPresetsCatalog.Fmt1(dist) + " cm · " + (polar ? "感应极化净相吸！(相吸不能断定都带电)" : "移近至 ≤5 cm 观察静电感应极化"),
                52.0f, 272.0f, w - 196.0f, 22.0f, "Droid Sans Fallback", 13.0f, polar ? amber : muted);

            // Electroscope on right
            float ex = w - 104.0f;
            float ey = 176.0f;
            float spread = Math.Clampf((float)xfer * 0.0012f, 0.04f, 0.75f);
            dc.StrokeEllipse(ex, ey + 28.0f, 44.0f, 44.0f, steel, 1.8f);
            dc.FillEllipse(ex, ey - 28.0f, 12.0f, 12.0f, amber);
            dc.DrawLine(ex, ey - 16.0f, ex, ey + 22.0f, steel, 3.0f);
            dc.DrawLine(ex, ey + 22.0f, ex - Math.Sinf(spread) * 32.0f, ey + 22.0f + Math.Cosf(spread) * 32.0f, amber, 3.0f);
            dc.DrawLine(ex, ey + 22.0f, ex + Math.Sinf(spread) * 32.0f, ey + 22.0f + Math.Cosf(spread) * 32.0f, amber, 3.0f);
            FormulaDraw.Text(dc, "验电器(同斥)", ex - 38.0f, ey + 80.0f, 88.0f, 18.0f, "Droid Sans Fallback", 11.0f, muted);
            return;
        }

        if (c.SubMode == 2)
        {
            // 10.3 Dedicated Rutherford Planetary Atom & Quark Substructure Zoom!
            int lvl = c.ModeTag % 4; // 0=Atom 10^-10, 1=Nucleus 10^-15, 2=Proton/Neutron, 3=Quark
            c.DrawBackdrop(dc, w, h, "10.3 探索更小的微粒 · 卢瑟福原子核式结构与夸克层级");
            float cx = w * 0.36f;
            float cy = h * 0.50f;
            if (lvl == 0)
            {
                dc.StrokeEllipse(cx, cy, 122.0f, 42.0f, ParseUtil.ParseColor("#7738D9F5"), 1.6f);
                dc.StrokeEllipse(cx, cy, 42.0f, 88.0f, ParseUtil.ParseColor("#774CDCC9"), 1.6f);
                dc.FillEllipse(cx, cy, 14.0f, 14.0f, ParseUtil.ParseColor("#44FFB65E"));
                dc.FillEllipse(cx, cy, 8.0f, 8.0f, red);
                dc.FillEllipse(cx + Math.Cosf(c.AnimClock * 2.3f) * 122.0f, cy + Math.Sinf(c.AnimClock * 2.3f) * 42.0f, 6.0f, 6.0f, cyan);
                dc.FillEllipse(cx + Math.Cosf(c.AnimClock * 1.9f + 1.4f) * 42.0f, cy + Math.Sinf(c.AnimClock * 1.9f + 1.4f) * 88.0f, 6.0f, 6.0f, teal);
            }
            else if (lvl == 1)
            {
                // Zoomed compact nucleus cluster (protons red + neutrons steel)
                dc.StrokeEllipse(cx, cy, 74.0f, 74.0f, ParseUtil.ParseColor("#55FFB65E"), 1.6f);
                int ni = 0;
                while (ni < 7)
                {
                    float a = (float)ni * 0.897f + c.AnimClock * 0.6f;
                    float rad = ni == 0 ? 0.0f : 26.0f;
                    dc.FillEllipse(cx + Math.Cosf(a) * rad, cy + Math.Sinf(a) * rad, 14.0f, 14.0f, ni % 2 == 0 ? red : steel);
                    FormulaDraw.Text(dc, ni % 2 == 0 ? "+" : "0", cx + Math.Cosf(a) * rad - 4.0f, cy + Math.Sinf(a) * rad - 8.0f, 16.0f, 16.0f, "Consolas", 12.0f, ink);
                    ni = ni + 1;
                }
            }
            else
            {
                // Proton/Neutron internal 3-quark model (u-u-d)
                dc.StrokeEllipse(cx, cy, 68.0f, 68.0f, red, 2.2f);
                float[] qx = new float[3]; float[] qy = new float[3];
                int qi = 0;
                while (qi < 3)
                {
                    float a = (float)qi * 2.094f + c.AnimClock * 1.8f;
                    qx[qi] = cx + Math.Cosf(a) * 32.0f;
                    qy[qi] = cy + Math.Sinf(a) * 32.0f;
                    qi = qi + 1;
                }
                dc.DrawLine(qx[0], qy[0], qx[1], qy[1], teal, 2.0f);
                dc.DrawLine(qx[1], qy[1], qx[2], qy[2], teal, 2.0f);
                dc.DrawLine(qx[2], qy[2], qx[0], qy[0], teal, 2.0f);
                dc.FillEllipse(qx[0], qy[0], 13.0f, 13.0f, amber);
                dc.FillEllipse(qx[1], qy[1], 13.0f, 13.0f, cyan);
                dc.FillEllipse(qx[2], qy[2], 13.0f, 13.0f, teal);
                FormulaDraw.Text(dc, "u", qx[0] - 4.0f, qy[0] - 8.0f, 14.0f, 16.0f, "Consolas", 12.0f, ParseUtil.ParseColor("#FFFFFFFF"));
                FormulaDraw.Text(dc, "u", qx[1] - 4.0f, qy[1] - 8.0f, 14.0f, 16.0f, "Consolas", 12.0f, ParseUtil.ParseColor("#FFFFFFFF"));
                FormulaDraw.Text(dc, "d", qx[2] - 4.0f, qy[2] - 8.0f, 14.0f, 16.0f, "Consolas", 12.0f, ParseUtil.ParseColor("#FFFFFFFF"));
            }

            float rx = w * 0.62f;
            float rw = w - rx - 22.0f;
            dc.FillRoundedRect(rx, 74.0f, rw, h - 122.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(rx, 74.0f, rw, h - 122.0f, 10.0f, 10.0f, cyan, 1.2f);
            FormulaDraw.Text(dc, "微观层级排序 (大 → 小)：", rx + 14.0f, 92.0f, rw - 28.0f, 20.0f, "Droid Sans Fallback", 13.5f, amber);
            FormulaDraw.Text(dc, "1. 分子 / 原子 (~10⁻¹⁰ m)", rx + 14.0f, 126.0f, rw - 28.0f, 20.0f, "Droid Sans Fallback", 12.8f, lvl == 0 ? cyan : ink);
            FormulaDraw.Text(dc, "2. 原子核 (~10⁻¹⁵ m, 集中质量)", rx + 14.0f, 156.0f, rw - 28.0f, 20.0f, "Droid Sans Fallback", 12.8f, lvl == 1 ? cyan : ink);
            FormulaDraw.Text(dc, "3. 质子(+) / 中子(不带电)", rx + 14.0f, 186.0f, rw - 28.0f, 20.0f, "Droid Sans Fallback", 12.8f, lvl == 2 ? cyan : ink);
            FormulaDraw.Text(dc, "4. 夸克 (<10⁻¹⁸ m) & 电子(-)", rx + 14.0f, 216.0f, rw - 28.0f, 20.0f, "Droid Sans Fallback", 12.8f, lvl == 3 ? cyan : ink);
            FormulaDraw.Text(dc, "点击「切换档位」逐级放大原子内部结构！", rx + 14.0f, 256.0f, rw - 28.0f, 34.0f, "Droid Sans Fallback", 11.8f, teal);
            return;
        }

        if (c.SubMode == 3)
        {
            // 10.4 Dedicated Heliocentric Solar System Orrery!
            bool geocentric = c.ToggleA;
            c.DrawBackdrop(dc, w, h, geocentric ? "10.4 地心说对比 · 本轮均轮难以简洁解释行星逆行" : "10.4 哥白尼日心说 · 太阳系八大行星公转沙箱");
            float cx = w * 0.44f;
            float cy = h * 0.50f;
            dc.FillEllipse(cx, cy, 24.0f, 24.0f, geocentric ? ParseUtil.ParseColor("#4438D9F5") : ParseUtil.ParseColor("#44FFB65E"));
            dc.FillEllipse(cx, cy, 14.0f, 14.0f, geocentric ? cyan : amber);
            FormulaDraw.Text(dc, geocentric ? "地" : "日", cx - 6.0f, cy - 8.0f, 16.0f, 16.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FFFFFFFF"));

            float[] rxList = new float[5];
            float[] spdList = new float[5];
            rxList[0] = 46.0f; rxList[1] = 80.0f; rxList[2] = 118.0f; rxList[3] = 158.0f; rxList[4] = 200.0f;
            spdList[0] = 2.4f; spdList[1] = 1.6f; spdList[2] = 1.15f; spdList[3] = 0.75f; spdList[4] = 0.45f;
            int pi = 0;
            while (pi < 5)
            {
                float rX = rxList[pi];
                float rY = rX * 0.48f;
                dc.StrokeEllipse(cx, cy, rX, rY, ParseUtil.ParseColor("#448DA6BC"), 1.2f);
                float a = c.AnimClock * spdList[pi] + (float)pi * 1.1f;
                float px = cx + Math.Cosf(a) * rX;
                float py = cy + Math.Sinf(a) * rY;
                if (geocentric && pi == 2)
                {
                    // Show epicycle loop for retrograde motion under geocentric model
                    dc.StrokeEllipse(px, py, 16.0f, 16.0f, ParseUtil.ParseColor("#66FF6B6B"), 1.1f);
                    px = px + Math.Cosf(c.AnimClock * 4.5f) * 16.0f;
                    py = py + Math.Sinf(c.AnimClock * 4.5f) * 16.0f;
                }
                uint pCol = pi == 0 ? steel : (pi == 1 ? amber : (pi == 2 ? cyan : (pi == 3 ? red : teal)));
                float pr = pi == 4 ? 9.0f : (pi == 2 ? 6.5f : 5.5f);
                dc.FillEllipse(px, py, pr, pr, pCol);
                if (pi == 4) { dc.StrokeEllipse(px, py, 15.0f, 5.0f, amber, 1.4f); } // Saturn ring
                pi = pi + 1;
            }
            FormulaDraw.Text(dc, "八大行星顺序（近→远）：水、金、地、火、木、土、天、海", 48.0f, h - 78.0f, w - 96.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
            FormulaDraw.Text(dc, "恒星(太阳自发光) · 行星(绕日公转) · 卫星(月球绕地) | 日地平均距离约 1.5×10¹¹ m", 48.0f, h - 56.0f, w - 96.0f, 18.0f, "Droid Sans Fallback", 11.8f, muted);
            return;
        }

        if (c.SubMode == 4)
        {
            // 10.5 Dedicated Milky Way, Light-Year & Redshift Cosmic Expansion Stage!
            c.DrawBackdrop(dc, w, h, "10.5 宇宙探秘 · 光年尺度、银河系与星系谱线红移");
            float cx = w * 0.34f;
            float cy = h * 0.50f;
            dc.StrokeEllipse(cx, cy, 126.0f, 52.0f, ParseUtil.ParseColor("#88157A8E"), 1.8f);
            dc.StrokeEllipse(cx, cy, 82.0f, 34.0f, ParseUtil.ParseColor("#AA1A845C"), 1.6f);
            // Warm luminous galactic core (fix pitch-black leftover!)
            dc.FillEllipse(cx, cy, 24.0f, 16.0f, ParseUtil.ParseColor("#44EFA038"));
            dc.FillEllipse(cx, cy, 14.0f, 10.0f, ParseUtil.ParseColor("#FFF5C25A"));
            dc.StrokeEllipse(cx, cy, 14.0f, 10.0f, amber, 1.2f);
            int gi = 0;
            while (gi < 10)
            {
                float a = (float)gi * 0.628f + c.AnimClock * 0.25f;
                float exPh = (c.AnimClock * 0.28f + (float)(gi % 3) * 0.33f);
                float ef = exPh - (float)((int)exPh);
                float d = 34.0f + ef * 96.0f;
                dc.FillEllipse(cx + Math.Cosf(a) * d * 1.25f, cy + Math.Sinf(a) * d * 0.55f, 4.0f, 4.0f, ef > 0.5f ? red : amber);
                gi = gi + 1;
            }

            float rx = w * 0.58f;
            float rw = w - rx - 22.0f;
            dc.FillRoundedRect(rx, 72.0f, rw, h - 120.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(rx, 72.0f, rw, h - 120.0f, 10.0f, 10.0f, red, 1.2f);
            FormulaDraw.Text(dc, "1 光年 ≈ 9.46×10¹⁵ m", rx + 14.0f, 92.0f, rw - 28.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
            FormulaDraw.Text(dc, "注意 光年是长度(距离)单位，绝非时间！", rx + 14.0f, 122.0f, rw - 28.0f, 20.0f, "Droid Sans Fallback", 12.5f, red);
            FormulaDraw.Text(dc, "银河系直径约 10 万光年，含千亿颗恒星。", rx + 14.0f, 154.0f, rw - 28.0f, 20.0f, "Droid Sans Fallback", 12.2f, ink);
            FormulaDraw.Text(dc, "河外星系谱线红移（波长变长）→ 远离我们 → 支持宇宙大爆炸与膨胀理论。", rx + 14.0f, 188.0f, rw - 28.0f, 52.0f, "Droid Sans Fallback", 12.2f, cyan);
            // Mini redshift spectrum bar
            dc.FillRoundedRect(rx + 14.0f, 250.0f, rw - 28.0f, 16.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFE8E2D7"));
            float shiftX = rx + 26.0f + ((c.AnimClock * 24.0f) - (float)((int)(c.AnimClock * 24.0f / (rw - 70.0f))) * (rw - 70.0f));
            dc.FillRect(shiftX, 250.0f, 10.0f, 16.0f, red);
            FormulaDraw.Text(dc, "蓝端 → 谱线红移 → 红端", rx + 14.0f, 270.0f, rw - 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, muted);
            return;
        }

        // SubMode == 0 && ToggleB: Coexisting intermolecular attraction & repulsion curves + animated molecule pair!
        if (c.SubMode == 0 && c.ToggleB)
        {
            float rOverR0 = Math.Clampf(0.75f + ((c.ParamA + 15.0f) / 41.0f) * 1.25f, 0.75f, 2.0f);
            c.DrawBackdrop(dc, w, h, "10.1 分子间作用力 · 引力与斥力始终同时存在");
            float ox = 72.0f;
            float oy = h * 0.56f;
            float aw = w - 144.0f;
            float ah = h * 0.34f;
            c.DrawArrow(dc, ox, oy, ox + aw, oy, ink, 1.8f);
            c.DrawArrow(dc, ox, oy + ah * 0.65f, ox, oy - ah, ink, 1.8f);
            FormulaDraw.Text(dc, "r / r0", ox + aw - 44.0f, oy + 8.0f, 52.0f, 16.0f, "Droid Sans Fallback", 11.5f, muted);
            FormulaDraw.Text(dc, "斥力 (+)", ox + 8.0f, oy - ah, 72.0f, 16.0f, "Droid Sans Fallback", 11.5f, amber);
            FormulaDraw.Text(dc, "引力 (-)", ox + 8.0f, oy + ah * 0.52f, 72.0f, 16.0f, "Droid Sans Fallback", 11.5f, cyan);

            int si = 0;
            float prevX = 0.0f;
            float prevRepY = 0.0f;
            float prevAttY = 0.0f;
            while (si <= 25)
            {
                float rr = 0.75f + (float)si * 0.05f;
                float rr2 = rr * rr;
                float rr4 = rr2 * rr2;
                float fa = Math.Clampf(1.0f / (rr4 * rr2 * rr), 0.0f, 3.0f);
                float fr = Math.Clampf(1.0f / (rr4 * rr4 * rr4 * rr), 0.0f, 3.0f);
                float px = ox + ((rr - 0.75f) / 1.25f) * aw;
                float ry = oy - (fr / 3.0f) * ah;
                float ay = oy + (fa / 3.0f) * (ah * 0.65f);
                if (si > 0)
                {
                    dc.DrawLine(prevX, prevRepY, px, ry, amber, 2.2f);
                    dc.DrawLine(prevX, prevAttY, px, ay, cyan, 2.2f);
                }
                prevX = px; prevRepY = ry; prevAttY = ay;
                si = si + 1;
            }
            float r0X = ox + ((1.0f - 0.75f) / 1.25f) * aw;
            dc.DrawLine(r0X, oy - ah, r0X, oy + ah * 0.65f, teal, 1.4f);
            FormulaDraw.Text(dc, "平衡距 r0 (F引=F斥)", r0X + 6.0f, oy - ah + 14.0f, 150.0f, 18.0f, "Droid Sans Fallback", 11.5f, teal);
            float curX = ox + ((rOverR0 - 0.75f) / 1.25f) * aw;
            dc.DrawLine(curX, oy - ah * 0.85f, curX, oy + ah * 0.55f, ink, 1.4f);
            string dom = Math.Absf(rOverR0 - 1.0f) < 0.04f ? "平衡位置：引力与斥力大小相等" : (rOverR0 < 1.0f ? "压缩 (r < r0)：斥力占主导，但引力仍存在" : "拉伸 (r > r0)：引力占主导，但斥力仍存在");
            FormulaDraw.Text(dc, "当前 r/r0 = " + LabPresetsCatalog.Fmt2(rOverR0) + " | " + dom, 72.0f, 66.0f, 540.0f, 22.0f, "Droid Sans Fallback", 13.5f, teal);
            return;
        }

        // SubMode == 0 default: Log scale hierarchy + live animated particle preview
        float logS = Math.Clampf(c.ParamA, -15.0f, 26.0f);
        bool airOn = !c.ToggleA;
        string lbl = logS <= -14.0f ? "原子核 / 夸克 (~10^-15 m)" : (logS <= -9.0f ? "水分子 (~3×10^-10 m)" : (logS <= -7.0f ? "病毒 (~10^-7 m)" : (logS <= -4.0f ? "阳光灰尘 (~10^-5 m)" : (logS <= 12.0f ? "太阳系 (~10^11 m)" : "银河系 / 可观测宇宙 (~10^22+ m)"))));
        c.DrawBackdrop(dc, w, h, "10.1 尺度阶梯视窗 · 宏观灰尘 vs 微观分子热运动");
        FormulaDraw.Text(dc, "当前尺度数量级：10^" + LabPresetsCatalog.Fmt1(logS) + " m", 60.0f, 96.0f, 380.0f, 26.0f, "Droid Sans Fallback", 18.0f, cyan);
        FormulaDraw.Text(dc, "代表对象：" + lbl, 60.0f, 140.0f, 440.0f, 24.0f, "Droid Sans Fallback", 16.0f, amber);
        dc.DrawLine(60.0f, 214.0f, w - 60.0f, 214.0f, steel, 4.0f);
        string[] marks = "-15|-10|-5|0|11|22|26".Split("|");
        string[] names = "核|分子|灰尘|宏观|太阳系|银河|宇宙".Split("|");
        float[] mVals = new float[7];
        mVals[0] = -15.0f; mVals[1] = -10.0f; mVals[2] = -5.0f; mVals[3] = 0.0f; mVals[4] = 11.0f; mVals[5] = 22.0f; mVals[6] = 26.0f;
        int mi = 0;
        while (mi < 7)
        {
            float mt = (mVals[mi] + 15.0f) / 41.0f;
            float mx = 60.0f + mt * (w - 120.0f);
            dc.DrawLine(mx, 206.0f, mx, 222.0f, ink, 1.4f);
            FormulaDraw.Text(dc, "10^" + marks[mi], mx - 18.0f, 186.0f, 44.0f, 15.0f, "Droid Sans Fallback", 10.0f, muted);
            FormulaDraw.Text(dc, names[mi], mx - 16.0f, 226.0f, 40.0f, 15.0f, "Droid Sans Fallback", 10.5f, cyan);
            mi = mi + 1;
        }
        float t = (logS + 15.0f) / 41.0f;
        float px = 60.0f + t * (w - 120.0f);
        dc.FillEllipse(px, 214.0f, 12.0f, 12.0f, amber);

        // Live animated microscopic viewport box on top right
        float vx = w - 210.0f;
        float vy = 66.0f;
        dc.FillRoundedRect(vx, vy, 152.0f, 92.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FFF4EFE5"));
        dc.StrokeRoundedRect(vx, vy, 152.0f, 92.0f, 10.0f, 10.0f, cyan, 1.1f);
        float speedMul = logS <= -9.0f ? (c.ModeTag == 0 ? 1.8f : (c.ModeTag == 1 ? 3.2f : 5.0f)) : (airOn ? 1.4f : 0.35f);
        int pti = 0;
        while (pti < 7)
        {
            float seed = (float)(pti + 1);
            float mxP = vx + 22.0f + (float)((pti * 21) % 108) + Math.Sinf(c.AnimClock * speedMul + seed * 1.7f) * (airOn || logS <= -9.0f ? 10.0f : 1.5f);
            float myP = (!airOn && logS >= -6.0f && logS <= -3.0f)
                ? (vy + 76.0f - (float)(pti % 3) * 4.0f)
                : (vy + 22.0f + (float)((pti * 17) % 48) + Math.Cosf(c.AnimClock * speedMul * 1.3f + seed * 2.1f) * 8.0f);
            dc.FillEllipse(mxP, myP, logS <= -9.0f ? 3.5f : 5.0f, logS <= -9.0f ? 3.5f : 5.0f, logS <= -9.0f ? teal : amber);
            pti = pti + 1;
        }

        if (logS >= -6.0f && logS <= -3.0f)
        {
            FormulaDraw.Text(dc, airOn ? "气流开启：灰尘随空气流动飞舞（机械运动）" : "气流关闭：灰尘在重力作用下慢慢沉降！", 60.0f, 264.0f, 480.0f, 24.0f, "Droid Sans Fallback", 15.0f, airOn ? amber : teal);
        }
        else if (logS <= -9.0f)
        {
            float waterTemp = c.ModeTag == 0 ? 20.0f : (c.ModeTag == 1 ? 50.0f : 80.0f);
            FormulaDraw.Text(dc, "分子尺度 (水温 " + LabPresetsCatalog.Fmt1(waterTemp) + "°C)：温度越高热运动越剧烈，比灰尘小约 10^5 倍。", 60.0f, 264.0f, 540.0f, 24.0f, "Droid Sans Fallback", 14.5f, teal);
        }
    }
}
