module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// 纯中文暖纸质手绘实验台渲染器，覆盖 5 大精装核心实验：
// Hero 0 (Ch6/Sub1): Zn + CuSO4 -> ZnSO4 + Cu / Fe + 2HCl -> FeCl2 + H2↑
// Hero 1 (Ch8/Sub1): HCl + NaOH -> NaCl + H2O (酚酞褪色 + 中和放热 + 离子碰撞微观镜)
// Hero 2 (Ch5/Sub1): CaCO3 + 2HCl -> CO2↑ (气泡 / 稀硫酸 CaSO4 钝化壳显微)
// Hero 3 (Ch2/Sub0,3): 空气测氧与水的电解 (4H2O -> 4H2 + 2O2 裂解重组微观镜)
// Hero 4 (Ch4/Sub1): 质量守恒定律 (敞口/密闭托盘天平 + 原子守恒账本)
public class ChemInteractiveBenchRenderer
{
    public static bool IsHeroScene(int chapter, int subMode)
    {
        if (chapter == 6 && subMode == 1) { return true; }
        if (chapter == 8 && subMode == 1) { return true; }
        if (chapter == 5 && subMode == 1) { return true; }
        if (chapter == 2 && (subMode == 0 || subMode == 3)) { return true; }
        if (chapter == 4 && subMode == 1) { return true; }
        return false;
    }

    private static void DrawBeakerBenchEnv(DrawingContext dc, float stageX, float topY, float stageW, float stageH, float benchY)
    {
        Wireframe3DApparatus.DrawStudioBench3D(dc, stageX, topY, stageW, stageH, benchY);
    }

    private static void DrawMetalTray(DrawingContext dc, float x, float y, float w, float h)
    {
        Wireframe3DApparatus.DrawMetalTray3D(dc, x, y, w, h);
    }

    private static void DrawThermometer(DrawingContext dc, float cx, float topY, float botY, float heatFrac, float tempC)
    {
        Wireframe3DApparatus.DrawThermometer3D(dc, cx, topY, botY, heatFrac, tempC);
    }

    private static void DrawRetortStandAndClamp(DrawingContext dc, float poleX, float baseY, float topY, float clampY, float armEndX)
    {
        Wireframe3DApparatus.DrawRetortStand3D(dc, poleX, baseY, topY, clampY, armEndX);
    }

    private static void DrawDropper(DrawingContext dc, float x, float y)
    {
        uint ink = ParseUtil.ParseColor("#FF2A3036");
        dc.PushTransform(x, y, 1.0f, 1.0f, -15.0f);
        dc.FillEllipse(42.0f, 14.0f, 44.0f, 7.0f, ParseUtil.ParseColor("#20302820"));
        dc.DrawPath("M 0 50 L 18 32 L 100 30 L 100 68 L 18 66 Z",
            0.0f, -6.0f, 66.0f, 22.0f, ParseUtil.ParseColor("#CCE8F0F4"), ink, 1.35f);
        dc.DrawLine(16.0f, 2.0f, 54.0f, 2.0f, ParseUtil.ParseColor("#DDFFFFFF"), 2.0f);
        dc.FillRoundedRect(46.0f, -4.0f, 40.0f, 18.0f, 9.0f, 9.0f, ParseUtil.ParseColor("#FF585E64"));
        dc.StrokeRoundedRect(46.0f, -4.0f, 40.0f, 18.0f, 9.0f, 9.0f, ink, 1.4f);
        dc.FillEllipse(66.0f, 1.0f, 12.0f, 3.0f, ParseUtil.ParseColor("#55FFFFFF"));
        dc.PopTransform();
    }

    private static void DrawHeatRibbons(DrawingContext dc, float cx, float topY, float intensity, float animClock)
    {
        if (intensity < 0.04f) { return; }
        int i = 0;
        while (i < 3)
        {
            float rx = cx - 22.0f + (float)i * 22.0f;
            float phase = animClock * 2.2f + (float)i * 1.4f;
            float rise = ChemCoreClient.Wrap(animClock * 16.0f + (float)i * 20.0f, 26.0f);
            float yy = topY - rise;
            float sway = Math.Sinf(phase) * 7.0f;
            dc.DrawLine(rx, yy + 58.0f, rx + sway, yy + 28.0f, ParseUtil.ParseColor(intensity > 0.35f ? "#3AEFA05A" : "#22EFA05A"), 8.0f);
            dc.DrawLine(rx + sway, yy + 28.0f, rx - sway * 0.6f, yy, ParseUtil.ParseColor("#1EE87A3C"), 5.5f);
            i = i + 1;
        }
    }

    private static void DrawMicroSphere(DrawingContext dc, float cx, float cy, float r, uint fill, uint rim, string label, uint txtCol)
    {
        dc.FillEllipse(cx, cy, r, r, fill);
        dc.StrokeEllipse(cx, cy, r, r, rim, 1.25f);
        dc.FillEllipse(cx - r * 0.28f, cy - r * 0.28f, r * 0.28f, r * 0.22f, ParseUtil.ParseColor("#88FFFFFF"));
        if (label != "")
        {
            ChemPaperTheme.DrawTextMid(dc, label, cx - r, cy - r * 0.72f, r * 2.0f, r * 1.45f, "Consolas", r > 12.0f ? 9.4f : 8.2f, txtCol, HorizontalAlignment.Center);
        }
    }

    private static void DrawCurvedElectronArrow(DrawingContext dc, float x0, float y0, float x1, float y1, float bulge, float animClock, uint col)
    {
        float mx = (x0 + x1) * 0.5f;
        float my = (y0 + y1) * 0.5f - bulge;
        int segs = 12;
        int i = 0;
        while (i < segs)
        {
            float t0 = (float)i / (float)segs;
            float t1 = (float)(i + 1) / (float)segs;
            float ax0 = (1.0f - t0) * (1.0f - t0) * x0 + 2.0f * (1.0f - t0) * t0 * mx + t0 * t0 * x1;
            float ay0 = (1.0f - t0) * (1.0f - t0) * y0 + 2.0f * (1.0f - t0) * t0 * my + t0 * t0 * y1;
            float ax1 = (1.0f - t1) * (1.0f - t1) * x0 + 2.0f * (1.0f - t1) * t1 * mx + t1 * t1 * x1;
            float ay1 = (1.0f - t1) * (1.0f - t1) * y0 + 2.0f * (1.0f - t1) * t1 * my + t1 * t1 * y1;
            dc.DrawLine(ax0, ay0, ax1, ay1, ParseUtil.ParseColor("#44F5BC42"), 6.2f);
            dc.DrawLine(ax0, ay0, ax1, ay1, col, 2.2f);
            i = i + 1;
        }
        dc.DrawLine(x1, y1, x1 - 9.0f, y1 - 3.5f, col, 2.0f);
        dc.DrawLine(x1, y1, x1 - 6.0f, y1 + 6.5f, col, 2.0f);
        float te = ChemCoreClient.Wrap(animClock * 0.55f, 1.0f);
        float ex = (1.0f - te) * (1.0f - te) * x0 + 2.0f * (1.0f - te) * te * mx + te * te * x1;
        float ey = (1.0f - te) * (1.0f - te) * y0 + 2.0f * (1.0f - te) * te * my + te * te * y1;
        dc.FillEllipse(ex, ey, 4.2f, 4.2f, ParseUtil.ParseColor("#99F5BC42"));
        dc.FillEllipse(ex, ey, 2.4f, 2.4f, ParseUtil.ParseColor("#FFFFFFFF"));
    }

    private static void DrawTestTubeRack(DrawingContext dc, float x, float y, float w, float h,
        string l0, float f0, uint c0, string v0, string u0,
        string l1, float f1, uint c1, string v1, string u1,
        string l2, float f2, uint c2, string v2, string u2)
    {
        uint ink = ParseUtil.ParseColor("#FF2A3036");
        uint wood = ParseUtil.ParseColor("#FFD8D1C4");
        uint woodDark = ParseUtil.ParseColor("#FFB7B0A3");

        dc.FillRoundedRect(x + 6.0f, y + h - 8.0f, w, 18.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#202D261E"));
        dc.FillRect(x + 4.0f, y + 40.0f, 8.0f, h - 56.0f, woodDark);
        dc.StrokeRect(x + 4.0f, y + 40.0f, 8.0f, h - 56.0f, ink, 1.2f);
        dc.FillRect(x + w - 12.0f, y + 40.0f, 8.0f, h - 56.0f, woodDark);
        dc.StrokeRect(x + w - 12.0f, y + 40.0f, 8.0f, h - 56.0f, ink, 1.2f);
        dc.FillRoundedRect(x - 4.0f, y + h - 24.0f, w + 8.0f, 16.0f, 3.0f, 3.0f, wood);
        dc.StrokeRoundedRect(x - 4.0f, y + h - 24.0f, w + 8.0f, 16.0f, 3.0f, 3.0f, ink, 1.3f);
        dc.FillRoundedRect(x - 4.0f, y + 36.0f, w + 8.0f, 14.0f, 3.0f, 3.0f, wood);
        dc.StrokeRoundedRect(x - 4.0f, y + 36.0f, w + 8.0f, 14.0f, 3.0f, 3.0f, ink, 1.3f);

        float[] fracs = new float[3]; fracs[0] = Math.Clampf(f0, 0.0f, 0.88f); fracs[1] = Math.Clampf(f1, 0.0f, 0.88f); fracs[2] = Math.Clampf(f2, 0.0f, 0.88f);
        uint[] cols = new uint[3]; cols[0] = c0; cols[1] = c1; cols[2] = c2;
        string[] heads = new string[3]; heads[0] = l0; heads[1] = l1; heads[2] = l2;
        string[] vals = new string[3]; vals[0] = v0; vals[1] = v1; vals[2] = v2;
        string[] units = new string[3]; units[0] = u0; units[1] = u1; units[2] = u2;

        float tubeW = 30.0f;
        float tubeH = h - 22.0f;
        float gap = (w - 30.0f) / 3.0f;
        int i = 0;
        while (i < 3)
        {
            float tx = x + 16.0f + (float)i * gap;
            float ty = y + 4.0f;
            float tcx = tx + tubeW * 0.5f;

            FormulaDraw.Text(dc, heads[i], tcx - 28.0f, y - 26.0f, 56.0f, 20.0f, "Droid Sans Fallback", 12.0f, ChemPaperTheme.Ink(), HorizontalAlignment.Center, VerticalAlignment.Top);
            dc.FillRoundedRect(tx, ty, tubeW, tubeH, 14.0f, 14.0f, ParseUtil.ParseColor("#99EAF4F8"));
            if (fracs[i] > 0.02f)
            {
                float lh = (tubeH - 22.0f) * fracs[i];
                float ly = ty + tubeH - 4.0f - lh;
                dc.FillRoundedRect(tx + 2.5f, ly, tubeW - 5.0f, lh, 11.0f, 11.0f, cols[i]);
                dc.FillEllipse(tcx, ly, (tubeW - 5.0f) * 0.5f, 3.6f, ParseUtil.ParseColor("#66FFFFFF"));
                dc.StrokeEllipse(tcx, ly, (tubeW - 5.0f) * 0.5f, 3.6f, ink, 0.85f);
            }
            dc.DrawLine(tx + 6.0f, ty + 14.0f, tx + 6.0f, ty + tubeH - 18.0f, ParseUtil.ParseColor("#BBFFFFFF"), 2.4f);
            dc.StrokeRoundedRect(tx, ty, tubeW, tubeH, 14.0f, 14.0f, ink, 1.45f);
            dc.FillRoundedRect(tx - 3.0f, ty - 4.0f, tubeW + 6.0f, 9.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFBCC2C6"));
            dc.StrokeRoundedRect(tx - 3.0f, ty - 4.0f, tubeW + 6.0f, 9.0f, 4.0f, 4.0f, ink, 1.2f);
            if (i < 2)
            {
                dc.FillRoundedRect(tx + 5.0f, ty + 64.0f, tubeW - 10.0f, 16.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#00000000"));
            }
            dc.DrawText(vals[i], tcx - 28.0f, y + h + 8.0f, 56.0f, 18.0f, "Consolas", 11.8f, ChemPaperTheme.Ink(), HorizontalAlignment.Center, VerticalAlignment.Top);
            dc.DrawText(units[i], tcx - 28.0f, y + h + 25.0f, 56.0f, 16.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF4A525A"), HorizontalAlignment.Center, VerticalAlignment.Top);
            i = i + 1;
        }
        dc.DrawLine(x - 2.0f, y + 48.0f, x + w + 2.0f, y + 48.0f, ink, 1.1f);
        dc.DrawLine(x - 2.0f, y + h - 22.0f, x + w + 2.0f, y + h - 22.0f, ink, 1.1f);
    }

    public static void RenderStage(DrawingContext dc, ChemLabCanvas c, float stageX, float topY, float stageW, float stageH)
    {
        float p = Math.Clampf(c.ReactionProgress, 0.0f, 1.0f);
        float benchY = topY + stageH * 0.67f;
        uint ink = ParseUtil.ParseColor("#FF242A30");

        // Map chapter/subMode to 0=Zn+CuSO4, 1=Fe+2HCl, 2=HCl+NaOH, 3=CaCO3+2HCl, 4=AirO2/Electrolysis, 5=MassBalance
        int scene = 0;
        if (c.Chapter == 6 && c.SubMode == 1) { scene = c.ToggleA ? 1 : 0; }
        else if (c.Chapter == 8 && c.SubMode == 1) { scene = 2; }
        else if (c.Chapter == 5 && c.SubMode == 1) { scene = 3; }
        else if (c.Chapter == 2 && (c.SubMode == 0 || c.SubMode == 3)) { scene = 4; }
        else if (c.Chapter == 4 && c.SubMode == 1) { scene = 5; }

        DrawBeakerBenchEnv(dc, stageX, topY, stageW, stageH, benchY);

        float trayW = Math.Clampf(stageW * 0.44f, 330.0f, 420.0f);
        float trayH = 74.0f;
        float trayX = stageX + Math.Clampf(stageW * 0.14f, 82.0f, 142.0f);
        float trayY = benchY - 22.0f;
        float beakerW = 166.0f;
        float beakerH = 198.0f;
        float beakerX = trayX + trayW * 0.22f;
        float beakerY = trayY - beakerH + 46.0f;
        float beakerCx = beakerX + beakerW * 0.5f;
        float poleX = trayX - 24.0f;
        float standBaseY = trayY - 22.0f;
        float clampY = beakerY - 118.0f;
        float standTopY = clampY - 58.0f;
        float armEndX = beakerCx - 26.0f;
        float thermoX = poleX - 46.0f;

        c.SetDropperHit(trayX + trayW - 118.0f, trayY + 22.0f, 104.0f, 36.0f);
        c.SetFocusHit(beakerCx + 10.0f, beakerY + beakerH * 0.70f, 28.0f);

        float tempC = scene == 0 ? (22.0f + p * 12.8f) : (scene == 1 ? (22.0f + p * 8.4f) : (scene == 2 ? (22.0f + p * 6.2f) : (22.0f + p * 2.4f)));

        if (scene == 5)
        {
            // Hero 4: 4.2 质量守恒定律 — 跨学科统一 3D 线框托盘天平（敞口 vs 密闭气球对照）
            DrawMetalTray(dc, trayX - 18.0f, trayY, trayW + 36.0f, trayH);
            float balCx = trayX + trayW * 0.48f;
            float balBaseY = trayY + 26.0f;
            float tiltDeg = c.ToggleA ? (p * 7.0f) : 0.0f;
            float sBal = 1.04f;
            Wireframe3DApparatus.DrawBalance3D(dc, balCx, balBaseY, sBal, tiltDeg,
                c.ToggleA ? "敞口烧杯" : "密闭装置", "标准砝码", true, 0.20f);
            float rad = tiltDeg * 0.01745329252f;
            float pilTopY = balBaseY - (22.0f + 98.0f) * sBal;
            float lx = balCx - Math.Cosf(rad) * 104.0f * sBal;
            float ly = pilTopY - Math.Sinf(rad) * 104.0f * sBal - 22.0f * sBal;
            float rx = balCx + Math.Cosf(rad) * 104.0f * sBal;
            float ry = pilTopY + Math.Sinf(rad) * 104.0f * sBal - 22.0f * sBal;
            Wireframe3DApparatus.DrawBeaker3D(dc, lx - 22.0f, ly - 44.0f, 44.0f, 44.0f, 0.52f, ParseUtil.ParseColor("#661D9CB5"), Wireframe3DApparatus.Teal(), false);
            if (!c.ToggleA)
            {
                Wireframe3DApparatus.DrawWireSphere3D(dc, lx, ly - 58.0f - p * 6.0f, 12.0f + p * 6.0f,
                    ParseUtil.ParseColor("#55EFA038"), Wireframe3DApparatus.Amber(), Wireframe3DApparatus.HiddenInk());
            }
            Wireframe3DApparatus.DrawWeight3D(dc, rx, ry, 28.0f, 30.0f, "100g", Wireframe3DApparatus.Ink());
            ChemPaperTheme.DrawPlainMid(dc, c.ToggleA ? "敞口烧杯（气体逸出，示数减小）" : "密闭装置（原子守恒，天平平衡）", trayX, trayY + 42.0f, trayW, 20.0f, "Droid Sans Fallback", 11.4f, c.ToggleA ? ChemPaperTheme.Crimson() : ChemPaperTheme.TealDark(), HorizontalAlignment.Center);
        }
        else if (scene == 4)
        {
            // Hero 3: 2.1 空气测氧 / 2.4 水的电解（手绘电解槽双管）
            DrawMetalTray(dc, trayX, trayY, trayW, trayH);
            bool isElec = (c.SubMode == 3);
            if (isElec)
            {
                dc.FillRoundedRect(beakerX, beakerY + 14.0f, beakerW, beakerH - 12.0f, 14.0f, 16.0f, ParseUtil.ParseColor("#667AD8F4"));
                dc.StrokeRoundedRect(beakerX, beakerY + 14.0f, beakerW, beakerH - 12.0f, 14.0f, 16.0f, ink, 1.6f);
                float h2Gas = 22.0f + p * 68.0f;
                float o2Gas = h2Gas * 0.5f;
                // 左侧负极管（H2，2份体积）
                dc.FillRoundedRect(beakerCx - 48.0f, beakerY - 34.0f, 34.0f, 160.0f, 14.0f, 14.0f, ParseUtil.ParseColor("#88A2DEF4"));
                dc.FillRoundedRect(beakerCx - 46.0f, beakerY - 32.0f, 30.0f, h2Gas, 12.0f, 12.0f, ParseUtil.ParseColor("#EEFBF9F4"));
                dc.StrokeRoundedRect(beakerCx - 48.0f, beakerY - 34.0f, 34.0f, 160.0f, 14.0f, 14.0f, ink, 1.4f);
                ChemPaperTheme.DrawPlainMid(dc, "H₂(2份)", beakerCx - 60.0f, beakerY - 56.0f, 58.0f, 18.0f, "Droid Sans Fallback", 10.6f, ChemPaperTheme.TealDark(), HorizontalAlignment.Center);
                // 右侧正极管（O2，1份体积）
                dc.FillRoundedRect(beakerCx + 14.0f, beakerY - 34.0f, 34.0f, 160.0f, 14.0f, 14.0f, ParseUtil.ParseColor("#88A2DEF4"));
                dc.FillRoundedRect(beakerCx + 16.0f, beakerY - 32.0f, 30.0f, o2Gas, 12.0f, 12.0f, ParseUtil.ParseColor("#EEFBF9F4"));
                dc.StrokeRoundedRect(beakerCx + 14.0f, beakerY - 34.0f, 34.0f, 160.0f, 14.0f, 14.0f, ink, 1.4f);
                ChemPaperTheme.DrawPlainMid(dc, "O₂(1份)", beakerCx + 2.0f, beakerY - 56.0f, 58.0f, 18.0f, "Droid Sans Fallback", 10.6f, ChemPaperTheme.Crimson(), HorizontalAlignment.Center);
                DrawDropper(dc, trayX + trayW - 114.0f, trayY + 34.0f);
            }
            else
            {
                // 2.1 空气测氧集气瓶 + 倒吸水柱
                DrawThermometer(dc, thermoX, clampY + 34.0f, standBaseY + 14.0f, p, 22.0f + p * 8.0f);
                float jarX = beakerX + 18.0f;
                float jarY = beakerY + 6.0f;
                float jarW = 132.0f;
                float jarH = 192.0f;
                dc.FillRoundedRect(jarX, jarY, jarW, jarH, 16.0f, 16.0f, ParseUtil.ParseColor("#33EAF4F8"));
                float riseFrac = c.ToggleA ? 0.04f : (0.06f + p * 0.16f);
                float lh = (jarH - 12.0f) * riseFrac;
                dc.FillRoundedRect(jarX + 4.0f, jarY + jarH - 4.0f - lh, jarW - 8.0f, lh, 10.0f, 10.0f, ParseUtil.ParseColor("#9938C4E8"));
                dc.StrokeRoundedRect(jarX, jarY, jarW, jarH, 16.0f, 16.0f, ink, 1.7f);
                int ti = 1;
                while (ti <= 4) { float ty = jarY + jarH - (jarH * 0.2f * (float)ti); dc.DrawLine(jarX + jarW - 18.0f, ty, jarX + jarW - 6.0f, ty, ink, 1.0f); ti = ti + 1; }
                dc.FillRoundedRect(jarX + 26.0f, jarY - 12.0f, 80.0f, 18.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF686E74"));
                ChemPaperTheme.DrawPlainMid(dc, c.ToggleA ? "木炭对照：产CO₂压强不变" : "红磷测氧：水升约 1/5", jarX - 24.0f, jarY + jarH + 22.0f, jarW + 48.0f, 20.0f, "Droid Sans Fallback", 11.2f, c.ToggleA ? ChemPaperTheme.Crimson() : ChemPaperTheme.TealDark(), HorizontalAlignment.Center);
            }
        }
        else
        {
            // Hero 0/1/2: 温度计 + 铁架台 + 金属托盘 + 烧杯 + 金属片/大理石 + 滴管
            DrawThermometer(dc, thermoX, clampY + 34.0f, standBaseY + 14.0f, p, tempC);
            if (scene == 0 || scene == 1) { DrawRetortStandAndClamp(dc, poleX, standBaseY, standTopY, clampY, armEndX); }
            DrawMetalTray(dc, trayX, trayY, trayW, trayH);

            uint solCol; uint rimCol;
            if (scene == 0)
            {
                if (p < 0.25f) { solCol = ParseUtil.ParseColor("#B82AAEE8"); }
                else if (p < 0.55f) { solCol = ParseUtil.ParseColor("#9647BBE5"); }
                else if (p < 0.80f) { solCol = ParseUtil.ParseColor("#7E62C6E4"); }
                else { solCol = ParseUtil.ParseColor("#6086D2E6"); }
                rimCol = ParseUtil.ParseColor("#AA8CDFF4");
            }
            else if (scene == 1)
            {
                if (p < 0.30f) { solCol = ParseUtil.ParseColor("#68CBE8EE"); }
                else if (p < 0.65f) { solCol = ParseUtil.ParseColor("#887CD6B4"); }
                else { solCol = ParseUtil.ParseColor("#A052C992"); }
                rimCol = ParseUtil.ParseColor("#88A4DFC8");
            }
            else if (scene == 2)
            {
                if (p < 0.28f) { solCol = ParseUtil.ParseColor("#AAEC6BA2"); }
                else if (p < 0.50f) { solCol = ParseUtil.ParseColor("#88EE96BC"); }
                else if (p < 0.68f) { solCol = ParseUtil.ParseColor("#60EFC2D2"); }
                else { solCol = ParseUtil.ParseColor("#50DAEBF2"); }
                rimCol = ParseUtil.ParseColor("#88E8C8D4");
            }
            else
            {
                solCol = ParseUtil.ParseColor("#77D4EBF5");
                rimCol = ParseUtil.ParseColor("#88A2D4E8");
            }

            if (scene == 0 || scene == 2) { DrawHeatRibbons(dc, beakerCx + 8.0f, beakerY - 24.0f, p, c.AnimClock); }

            float liqFill = 0.64f;
            float liqTopY = beakerY + beakerH - 12.0f - (beakerH - 28.0f) * liqFill;
            dc.FillRoundedRect(beakerX + 4.0f, beakerY + 10.0f, beakerW - 8.0f, beakerH - 12.0f, 12.0f, 18.0f, ParseUtil.ParseColor("#38EAF4F8"));
            dc.StrokeEllipse(beakerCx, beakerY + 12.0f, beakerW * 0.48f, 12.0f, ink, 1.3f);

            if (scene == 0 || scene == 1)
            {
                dc.PushTransform(armEndX + 2.0f, clampY + 28.0f, 1.0f, 1.0f, -10.0f);
                float stripW = scene == 0 ? 44.0f : 16.0f;
                float stripH = 266.0f;
                float sx0 = -stripW * 0.5f;
                dc.FillRoundedRect(sx0, 0.0f, stripW, stripH, 3.0f, 3.0f, scene == 0 ? ParseUtil.ParseColor("#FFC7CACB") : ParseUtil.ParseColor("#FF959AA0"));
                dc.FillRect(sx0 + 5.0f, 2.0f, stripW * 0.28f, stripH - 4.0f, ParseUtil.ParseColor("#44FFFFFF"));
                int hi = 0;
                while (hi < 9) { float hy = 12.0f + (float)hi * 12.0f; dc.DrawLine(sx0 + 3.0f, hy, sx0 + stripW - 3.0f, hy + 8.0f, ParseUtil.ParseColor("#30444C54"), 0.8f); hi = hi + 1; }
                if (scene == 0 && p > 0.02f)
                {
                    float depH = 98.0f * (0.25f + 0.75f * p);
                    float depY = stripH - depH - 6.0f;
                    dc.FillRoundedRect(sx0 - 1.5f, depY, stripW + 3.0f, depH, 4.0f, 4.0f, ParseUtil.ParseColor("#99D96F3C"));
                    dc.FillEllipse(0.0f, depY + depH * 0.42f, stripW * 0.48f, depH * 0.36f, ParseUtil.ParseColor("#CCA84B24"));
                    dc.FillEllipse(4.0f, depY + depH * 0.58f, stripW * 0.40f, depH * 0.26f, ParseUtil.ParseColor("#BBE07C46"));
                }
                dc.StrokeRoundedRect(sx0, 0.0f, stripW, stripH, 3.0f, 3.0f, ink, 1.45f);
                dc.FillEllipse(0.0f, 10.0f, 3.6f, 3.6f, ParseUtil.ParseColor("#FFF8F4EC"));
                dc.StrokeEllipse(0.0f, 10.0f, 3.6f, 3.6f, ink, 1.1f);
                dc.PopTransform();
            }
            else if (scene == 3)
            {
                dc.FillEllipse(beakerCx - 24.0f, beakerY + beakerH - 24.0f, 20.0f, 12.0f, ParseUtil.ParseColor("#FFD6D3CC"));
                dc.StrokeEllipse(beakerCx - 24.0f, beakerY + beakerH - 24.0f, 20.0f, 12.0f, ink, 1.2f);
                dc.FillEllipse(beakerCx + 12.0f, beakerY + beakerH - 21.0f, 24.0f, 13.0f, ParseUtil.ParseColor("#FFE5E2DA"));
                dc.StrokeEllipse(beakerCx + 12.0f, beakerY + beakerH - 21.0f, 24.0f, 13.0f, ink, 1.2f);
                if (c.ToggleA) { dc.StrokeEllipse(beakerCx + 12.0f, beakerY + beakerH - 21.0f, 26.0f, 15.0f, ParseUtil.ParseColor("#EEFFFFFF"), 3.2f); }
            }

            float liqH = (beakerY + beakerH - 6.0f) - liqTopY;
            dc.FillRoundedRect(beakerX + 5.0f, liqTopY, beakerW - 10.0f, liqH, 8.0f, 14.0f, solCol);
            dc.FillEllipse(beakerCx, liqTopY, (beakerW - 10.0f) * 0.5f, 11.0f, rimCol);
            dc.StrokeEllipse(beakerCx, liqTopY, (beakerW - 10.0f) * 0.5f, 11.0f, ParseUtil.ParseColor("#884E788E"), 1.0f);

            if ((scene == 1 || (scene == 3 && !c.ToggleA)) && p > 0.03f)
            {
                int bi = 0;
                int bCount = scene == 3 ? 11 : 8;
                while (bi < bCount)
                {
                    float bx = beakerCx - 30.0f + (float)(bi % 5) * 15.0f + Math.Sinf(c.AnimClock * 3.0f + (float)bi) * 4.0f;
                    float by = beakerY + beakerH - 24.0f - ChemCoreClient.Wrap(c.AnimClock * (28.0f + (float)(bi % 3) * 12.0f) + (float)bi * 23.0f, liqH - 12.0f);
                    float br = scene == 3 ? 4.4f : 3.4f;
                    dc.FillEllipse(bx, by, br, br, ParseUtil.ParseColor("#99FFFFFF"));
                    dc.StrokeEllipse(bx, by, br, br, ParseUtil.ParseColor("#AA4C6B78"), 1.0f);
                    bi = bi + 1;
                }
            }

            float wall = beakerW * 0.06f;
            dc.DrawLine(beakerX, beakerY + 8.0f, beakerX + wall, beakerY + 18.0f, ink, 1.8f);
            dc.DrawLine(beakerX + beakerW, beakerY + 8.0f, beakerX + beakerW - wall, beakerY + 18.0f, ink, 1.8f);
            dc.DrawLine(beakerX + wall, beakerY + 18.0f, beakerX + wall, beakerY + beakerH, ink, 1.8f);
            dc.DrawLine(beakerX + beakerW - wall, beakerY + 18.0f, beakerX + beakerW - wall, beakerY + beakerH, ink, 1.8f);
            dc.DrawLine(beakerX + wall, beakerY + beakerH, beakerX + beakerW - wall, beakerY + beakerH, ink, 1.8f);
            dc.DrawLine(beakerX + 18.0f, beakerY + 26.0f, beakerX + 18.0f, beakerY + beakerH - 24.0f, ParseUtil.ParseColor("#BBFFFFFF"), 4.2f);
            dc.DrawLine(beakerX + beakerW - 18.0f, beakerY + 28.0f, beakerX + beakerW - 18.0f, beakerY + beakerH - 28.0f, ParseUtil.ParseColor("#77FFFFFF"), 2.4f);
            int gi = 1;
            while (gi <= 5) { float gy = beakerY + beakerH - 20.0f - (float)gi * 26.0f; dc.DrawLine(beakerX + beakerW - 22.0f, gy, beakerX + beakerW - 12.0f, gy, ParseUtil.ParseColor("#883C464E"), 1.05f); gi = gi + 1; }
            DrawDropper(dc, trayX + trayW - 114.0f, trayY + 34.0f);
        }

        // 圆形「微观透视 (10⁷×)」放大镜（全学段宽松模式自由开关）
        if (c.MicroLensOn)
        {
            float fx = beakerCx + 10.0f;
            float fy = beakerY + beakerH * 0.70f;
            float fr = 19.0f;
            float lensCx = stageX + stageW * 0.56f;
            float lensCy = topY + stageH * 0.34f;
            float lensR = Math.Clampf(stageH * 0.165f, 92.0f, 118.0f);

            dc.StrokeEllipse(fx, fy, fr, fr, ink, 1.25f);
            dc.DrawLine(fx - 10.0f, fy - fr + 2.0f, lensCx - lensR * 0.72f, lensCy - lensR * 0.68f, ink, 1.2f);
            dc.DrawLine(fx + 10.0f, fy + fr - 2.0f, lensCx - lensR * 0.42f, lensCy + lensR * 0.90f, ink, 1.2f);

            FormulaDraw.Text(dc, "微观透视 (10^7×)", lensCx - 120.0f, lensCy - lensR - 30.0f, 240.0f, 22.0f, "Droid Sans Fallback", 13.0f, ChemPaperTheme.Ink(), HorizontalAlignment.Center, VerticalAlignment.Top);
            dc.FillEllipse(lensCx, lensCy + 5.0f, lensR + 2.0f, lensR + 2.0f, ParseUtil.ParseColor("#1820262C"));
            dc.FillEllipse(lensCx, lensCy, lensR, lensR, ParseUtil.ParseColor("#FFEBF5FA"));
            dc.FillEllipse(lensCx + lensR * 0.18f, lensCy + lensR * 0.06f, lensR * 0.66f, lensR * 0.74f, ParseUtil.ParseColor("#3A74CBE8"));

            if (scene == 0)
            {
                uint znFill = ParseUtil.ParseColor("#FFD6DBDE");
                uint znRim = ParseUtil.ParseColor("#FF464E56");
                int row = 0;
                while (row < 5)
                {
                    int col = 0;
                    int maxCol = (row == 0 || row == 4) ? 2 : 3;
                    while (col < maxCol)
                    {
                        float ox = (row % 2 == 1) ? 10.0f : 0.0f;
                        float ax = lensCx - lensR * 0.62f + (float)col * 25.0f + ox;
                        float ay = lensCy - 54.0f + (float)row * 26.0f;
                        float dx = ax - lensCx; float dy = ay - lensCy;
                        if (dx * dx + dy * dy < (lensR - 18.0f) * (lensR - 18.0f)) { DrawMicroSphere(dc, ax, ay, 13.0f, znFill, znRim, "Zn", ChemPaperTheme.Ink()); }
                        col = col + 1;
                    }
                    row = row + 1;
                }
                uint cuFill = ParseUtil.ParseColor("#FFEB9662");
                uint cuRim = ParseUtil.ParseColor("#FF9E4420");
                int cuCount = 1 + (int)(p * 4.5f); if (cuCount > 5) { cuCount = 5; }
                float[] cux = new float[5]; float[] cuy = new float[5];
                cux[0] = lensCx - 4.0f; cuy[0] = lensCy + 28.0f;
                cux[1] = lensCx + 10.0f; cuy[1] = lensCy + 48.0f;
                cux[2] = lensCx - 10.0f; cuy[2] = lensCy + 56.0f;
                cux[3] = lensCx + 12.0f; cuy[3] = lensCy + 18.0f;
                cux[4] = lensCx - 12.0f; cuy[4] = lensCy + 4.0f;
                int ci = 0;
                while (ci < cuCount) { DrawMicroSphere(dc, cux[ci], cuy[ci], 12.5f, cuFill, cuRim, "Cu", ParseUtil.ParseColor("#FF3B1A0B")); ci = ci + 1; }

                DrawCurvedElectronArrow(dc, lensCx - 18.0f, lensCy - 24.0f, lensCx + 36.0f, lensCy - 42.0f, 18.0f, c.AnimClock, ChemPaperTheme.Gold());
                DrawCurvedElectronArrow(dc, lensCx - 14.0f, lensCy - 4.0f, lensCx + 32.0f, lensCy + 2.0f, 10.0f, c.AnimClock + 0.5f, ChemPaperTheme.Gold());
                FormulaDraw.Text(dc, "2e^-", lensCx - 2.0f, lensCy - 60.0f, 36.0f, 16.0f, "Consolas", 11.2f, ParseUtil.ParseColor("#FF5C4B20"), HorizontalAlignment.Center, VerticalAlignment.Top);

                int cuIonCount = p < 0.35f ? 4 : (p < 0.72f ? 3 : 2);
                int ii = 0;
                while (ii < cuIonCount)
                {
                    float ix = lensCx + 52.0f - (float)(ii % 2) * 14.0f + Math.Sinf(c.AnimClock * 2.0f + (float)ii * 1.7f) * 3.5f;
                    float iy = lensCy - 44.0f + (float)ii * 38.0f;
                    dc.FillEllipse(ix, iy, 19.0f, 19.0f, ParseUtil.ParseColor("#3329B1DB"));
                    DrawMicroSphere(dc, ix, iy, 14.0f, ParseUtil.ParseColor("#FF79D8F5"), ParseUtil.ParseColor("#FF1C7A9E"), "Cu^{2+}", ParseUtil.ParseColor("#FF0B3548"));
                    ii = ii + 1;
                }
                int znIonCount = p > 0.7f ? 3 : (p > 0.25f ? 2 : 1);
                int zi = 0;
                while (zi < znIonCount)
                {
                    float zx = lensCx + 76.0f - (float)zi * 16.0f + Math.Cosf(c.AnimClock * 1.8f + (float)zi * 2.1f) * 3.0f;
                    float zy = lensCy - 18.0f + (float)zi * 42.0f;
                    DrawMicroSphere(dc, zx, zy, 8.2f, ParseUtil.ParseColor("#FFD6DCE0"), ParseUtil.ParseColor("#FF68747E"), "", ink);
                    zi = zi + 1;
                }

                // 纯中文不交叉标注引线
                dc.DrawLine(lensCx - lensR - 18.0f, lensCy - 78.0f, lensCx + 10.0f, lensCy - 78.0f, ink, 1.0f);
                dc.DrawLine(lensCx + 10.0f, lensCy - 78.0f, lensCx + 10.0f, lensCy - 64.0f, ink, 1.0f);
                FormulaDraw.Text(dc, "2e^- 转移", lensCx - lensR - 94.0f, lensCy - 87.0f, 74.0f, 18.0f, "Droid Sans Fallback", 11.2f, ink, HorizontalAlignment.Right, VerticalAlignment.Top);
                dc.DrawLine(lensCx - lensR - 18.0f, lensCy - 20.0f, lensCx - lensR + 28.0f, lensCy - 18.0f, ink, 1.0f);
                dc.DrawText("锌原子晶格", lensCx - lensR - 92.0f, lensCy - 29.0f, 72.0f, 18.0f, "Droid Sans Fallback", 11.2f, ink, HorizontalAlignment.Right, VerticalAlignment.Top);
                dc.DrawLine(lensCx + 62.0f, lensCy - 48.0f, lensCx + lensR + 14.0f, lensCy - 68.0f, ink, 1.0f);
                FormulaDraw.Text(dc, "Cu^{2+} 离子", lensCx + lensR + 18.0f, lensCy - 76.0f, 76.0f, 18.0f, "Droid Sans Fallback", 11.2f, ink, HorizontalAlignment.Left, VerticalAlignment.Top);
                dc.DrawLine(lensCx + 80.0f, lensCy - 18.0f, lensCx + lensR + 16.0f, lensCy - 18.0f, ink, 1.0f);
                FormulaDraw.Text(dc, "Zn^{2+} 离子", lensCx + lensR + 20.0f, lensCy - 26.0f, 76.0f, 18.0f, "Droid Sans Fallback", 11.2f, ink, HorizontalAlignment.Left, VerticalAlignment.Top);
                dc.DrawLine(lensCx + 8.0f, lensCy + 52.0f, lensCx + 6.0f, lensCy + lensR + 16.0f, ink, 1.0f);
                dc.DrawText("沉积铜层 (Cu)", lensCx - 48.0f, lensCy + lensR + 18.0f, 108.0f, 18.0f, "Droid Sans Fallback", 11.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else if (scene == 1)
            {
                int r = 0; while (r < 4) { DrawMicroSphere(dc, lensCx - 54.0f, lensCy - 40.0f + (float)r * 26.0f, 12.5f, ParseUtil.ParseColor("#FFB2BCC4"), ParseUtil.ParseColor("#FF434C56"), "Fe", ink); r = r + 1; }
                DrawCurvedElectronArrow(dc, lensCx - 38.0f, lensCy - 14.0f, lensCx + 18.0f, lensCy - 24.0f, 16.0f, c.AnimClock, ChemPaperTheme.Gold());
                DrawMicroSphere(dc, lensCx + 34.0f, lensCy - 28.0f, 13.0f, ParseUtil.ParseColor("#FF88E4BA"), ParseUtil.ParseColor("#FF1F7F5A"), "Fe^{2+}", ink);
                DrawMicroSphere(dc, lensCx + 18.0f, lensCy + 24.0f, 10.5f, ParseUtil.ParseColor("#FF9CD8F6"), ParseUtil.ParseColor("#FF267BA0"), "H^+", ink);
                DrawMicroSphere(dc, lensCx + 52.0f, lensCy + 22.0f, 9.5f, ParseUtil.ParseColor("#FFF4FAFC"), ParseUtil.ParseColor("#FF587686"), "H_2", ink);
                FormulaDraw.Text(dc, "Fe → Fe^{2+} + 2e^-  |  浅绿亚铁盐", lensCx - 115.0f, lensCy + lensR + 14.0f, 230.0f, 18.0f, "Droid Sans Fallback", 10.8f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else if (scene == 2)
            {
                int waters = 1 + (int)(p * 3.0f);
                int wi = 0;
                while (wi < waters)
                {
                    float wx = lensCx - 50.0f + (float)wi * 36.0f;
                    float wy = lensCy + Math.Sinf(c.AnimClock * 2.2f + (float)wi) * 8.0f;
                    DrawMicroSphere(dc, wx, wy, 13.0f, ParseUtil.ParseColor("#FFEC8686"), ParseUtil.ParseColor("#FF983A3A"), "H_2O", ParseUtil.ParseColor("#FFFFFFFF"));
                    wi = wi + 1;
                }
                DrawMicroSphere(dc, lensCx - 38.0f, lensCy - 48.0f, 13.5f, ParseUtil.ParseColor("#FFC7B6F5"), ParseUtil.ParseColor("#FF5D46A8"), "Na^+", ink);
                DrawMicroSphere(dc, lensCx + 38.0f, lensCy + 48.0f, 13.5f, ParseUtil.ParseColor("#FF92E2D2"), ParseUtil.ParseColor("#FF1F7D6E"), "Cl^-", ink);
                FormulaDraw.Text(dc, "H^+ + OH^- → H_2O（Na^+, Cl^- 旁观）", lensCx - 122.0f, lensCy + lensR + 18.0f, 244.0f, 20.0f, "Droid Sans Fallback", 11.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else if (scene == 3)
            {
                DrawMicroSphere(dc, lensCx - 36.0f, lensCy + 14.0f, 18.0f, ParseUtil.ParseColor("#FFDCD8CE"), ParseUtil.ParseColor("#FF58534B"), "Ca", ink);
                DrawMicroSphere(dc, lensCx - 8.0f, lensCy + 34.0f, 15.0f, ParseUtil.ParseColor("#FFE8E4DA"), ParseUtil.ParseColor("#FF58534B"), "CO_3", ink);
                if (c.ToggleA)
                {
                    dc.StrokeEllipse(lensCx - 22.0f, lensCy + 24.0f, 38.0f, 34.0f, ParseUtil.ParseColor("#EEFFFFFF"), 5.5f);
                    dc.StrokeEllipse(lensCx - 22.0f, lensCy + 24.0f, 41.0f, 37.0f, ChemPaperTheme.Crimson(), 1.5f);
                    FormulaDraw.Text(dc, "微溶 CaSO_4 钝化壳包裹阻断！", lensCx - 115.0f, lensCy + lensR + 14.0f, 230.0f, 18.0f, "Droid Sans Fallback", 10.8f, ChemPaperTheme.Crimson(), HorizontalAlignment.Center, VerticalAlignment.Top);
                }
                else
                {
                    DrawMicroSphere(dc, lensCx + 38.0f, lensCy - 28.0f, 13.0f, ParseUtil.ParseColor("#FF9EDFF6"), ParseUtil.ParseColor("#FF1E7B9C"), "CO_2", ink);
                    DrawCurvedElectronArrow(dc, lensCx - 4.0f, lensCy + 14.0f, lensCx + 24.0f, lensCy - 18.0f, 12.0f, c.AnimClock, ChemPaperTheme.Cyan());
                    FormulaDraw.Text(dc, "CaCO_3 + 2H^+ → Ca^{2+} + H_2O + CO_2↑", lensCx - 125.0f, lensCy + lensR + 14.0f, 250.0f, 18.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
                }
            }
            else if (scene == 4)
            {
                // 分子裂解为原子再重组（严格 4 O + 8 H 守恒）
                DrawMicroSphere(dc, lensCx - 44.0f, lensCy - 18.0f, 12.0f, ParseUtil.ParseColor("#FFEC8686"), ParseUtil.ParseColor("#FF983A3A"), "O", ParseUtil.ParseColor("#FFFFFFFF"));
                DrawMicroSphere(dc, lensCx - 22.0f, lensCy - 18.0f, 12.0f, ParseUtil.ParseColor("#FFEC8686"), ParseUtil.ParseColor("#FF983A3A"), "O", ParseUtil.ParseColor("#FFFFFFFF"));
                DrawMicroSphere(dc, lensCx + 28.0f, lensCy - 28.0f, 9.0f, ParseUtil.ParseColor("#FF80D4F4"), ParseUtil.ParseColor("#FF1D7E9F"), "H", ink);
                DrawMicroSphere(dc, lensCx + 46.0f, lensCy - 28.0f, 9.0f, ParseUtil.ParseColor("#FF80D4F4"), ParseUtil.ParseColor("#FF1D7E9F"), "H", ink);
                DrawMicroSphere(dc, lensCx + 28.0f, lensCy + 20.0f, 9.0f, ParseUtil.ParseColor("#FF80D4F4"), ParseUtil.ParseColor("#FF1D7E9F"), "H", ink);
                DrawMicroSphere(dc, lensCx + 46.0f, lensCy + 20.0f, 9.0f, ParseUtil.ParseColor("#FF80D4F4"), ParseUtil.ParseColor("#FF1D7E9F"), "H", ink);
                FormulaDraw.Text(dc, "原子不裂再重组 · 体积比 H_2 : O_2 = 2 : 1", lensCx - 130.0f, lensCy + lensR + 18.0f, 260.0f, 20.0f, "Droid Sans Fallback", 11.2f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else
            {
                // 质量守恒原子账本
                int ai = 0;
                while (ai < 4)
                {
                    DrawMicroSphere(dc, lensCx - 48.0f, lensCy - 36.0f + (float)ai * 24.0f, 9.0f, ParseUtil.ParseColor("#FF78D0EE"), ParseUtil.ParseColor("#FF1B779A"), "", ink);
                    DrawMicroSphere(dc, lensCx + 48.0f, lensCy - 36.0f + (float)ai * 24.0f, 9.0f, ParseUtil.ParseColor("#FF78D0EE"), ParseUtil.ParseColor("#FF1B779A"), "", ink);
                    ai = ai + 1;
                }
                DrawCurvedElectronArrow(dc, lensCx - 30.0f, lensCy, lensCx + 30.0f, lensCy, 14.0f, c.AnimClock, ChemPaperTheme.Emerald());
                dc.DrawText("反应前后原子种类与数目完全守恒", lensCx - 115.0f, lensCy + lensR + 14.0f, 230.0f, 18.0f, "Droid Sans Fallback", 10.8f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
            }

            dc.StrokeEllipse(lensCx, lensCy, lensR, lensR, ink, 1.9f);
            dc.StrokeEllipse(lensCx, lensCy, lensR - 3.0f, lensR - 3.0f, ParseUtil.ParseColor("#AAFFFFFF"), 1.6f);
        }

        // 右侧三联定量试管架（全中文标注）
        float rackW = 152.0f;
        float rackH = 148.0f;
        float rackX = stageX + stageW - rackW - 60.0f;
        float rackY = benchY - rackH + 14.0f;

        if (scene == 0)
        {
            DrawTestTubeRack(dc, rackX, rackY, rackW, rackH,
                "Cu^{2+}", 0.24f + 0.62f * (1.0f - p), ParseUtil.ParseColor("#CC64D3EE"), ChemCoreClient.Fmt2(1.0f - p), "mol",
                "Zn^{2+}", 0.14f + 0.68f * p, ParseUtil.ParseColor("#CCAB97EE"), ChemCoreClient.Fmt2(p), "mol",
                "放热", 0.18f + 0.66f * p, ParseUtil.ParseColor("#CCF5BE68"), ChemCoreClient.Fmt1(-21.4f * p), "kJ");
        }
        else if (scene == 1)
        {
            DrawTestTubeRack(dc, rackX, rackY, rackW, rackH,
                "H^+", 0.18f + 0.66f * (1.0f - p), ParseUtil.ParseColor("#CC68D2EC"), ChemCoreClient.Fmt2(1.0f - p), "mol",
                "Fe^{2+}", 0.14f + 0.68f * p, ParseUtil.ParseColor("#CC6AD9A8"), ChemCoreClient.Fmt2(0.5f * p), "mol",
                "H_2", 0.14f + 0.68f * p, ParseUtil.ParseColor("#CCF5C86A"), ChemCoreClient.Fmt1(11.2f * p), "L");
        }
        else if (scene == 2)
        {
            DrawTestTubeRack(dc, rackX, rackY, rackW, rackH,
                "OH^-", 0.16f + 0.68f * (1.0f - p), ParseUtil.ParseColor("#CCEE95B8"), ChemCoreClient.Fmt2(1.0f - p), "mol",
                "H_2O", 0.18f + 0.64f * p, ParseUtil.ParseColor("#CC7AD2F2"), ChemCoreClient.Fmt2(p), "mol",
                "放热", 0.16f + 0.66f * p, ParseUtil.ParseColor("#CCF4BA5E"), ChemCoreClient.Fmt1(-57.3f * p), "kJ");
        }
        else if (scene == 3)
        {
            float effP = c.ToggleA ? 0.08f : p;
            DrawTestTubeRack(dc, rackX, rackY, rackW, rackH,
                "CaCO_3", 0.18f + 0.66f * (1.0f - effP), ParseUtil.ParseColor("#CCD0CBC0"), ChemCoreClient.Fmt2(1.0f - effP), "mol",
                "CO_2", 0.16f + 0.68f * effP, ParseUtil.ParseColor("#CC7CD0EE"), ChemCoreClient.Fmt2(effP), "mol",
                "pH", 0.18f + 0.62f * ((1.5f + effP * 4.5f) / 7.0f), ParseUtil.ParseColor("#CCF2BA64"), ChemCoreClient.Fmt1(1.5f + effP * 4.5f), "");
        }
        else if (scene == 4)
        {
            DrawTestTubeRack(dc, rackX, rackY, rackW, rackH,
                "H_2", 0.16f + 0.68f * p, ParseUtil.ParseColor("#CC68D2EC"), ChemCoreClient.Fmt1(20.0f * p), "mL",
                "O_2", 0.16f + 0.34f * p, ParseUtil.ParseColor("#CCEC9A9A"), ChemCoreClient.Fmt1(10.0f * p), "mL",
                "比例", 0.50f, ParseUtil.ParseColor("#CCF4C46A"), "2:1", "体积");
        }
        else
        {
            float diff = c.ToggleA ? (-2.2f * p) : 0.0f;
            DrawTestTubeRack(dc, rackX, rackY, rackW, rackH,
                "反应前", 0.68f, ParseUtil.ParseColor("#CC68D2EC"), "100.0", "g",
                "反应后", 0.68f + diff * 0.04f, ParseUtil.ParseColor("#CC6AD9A8"), ChemCoreClient.Fmt1(100.0f + diff), "g",
                "差值", c.ToggleA ? 0.42f : 0.08f, ParseUtil.ParseColor("#CCF4BA5E"), ChemCoreClient.Fmt1(diff), "g");
        }
    }
}
