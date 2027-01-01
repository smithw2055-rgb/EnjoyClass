module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Dedicated 4-layer MTSDF vector diagram renderer for all 15 Grade-8 Math Capstone Models:
// G8A: 1=MODEL-M01, 2=MODEL-M02, 3=MODEL-M03, 4=MODEL-M04, 5=MODEL-M05, 6=MODEL-M06, 7=MODEL-M07, 8=MODEL-M08, 9=PRJ-M01
// G8B: 10=MODEL-M09, 11=MODEL-M10, 12=MODEL-M11, 13=MODEL-M12, 14=MODEL-M13, 15=MODEL-M14
public class MathCapstoneDiagramRenderer
{
    public static void Render(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        int id = s.CapstoneId;
        if (id == 1) { RenderM01(dc, s, w, h); return; }
        if (id == 2) { RenderM02(dc, s, w, h); return; }
        if (id == 3) { RenderM03(dc, s, w, h); return; }
        if (id == 4) { RenderM04(dc, s, w, h); return; }
        if (id == 5) { RenderM05(dc, s, w, h); return; }
        if (id == 6) { RenderM06(dc, s, w, h); return; }
        if (id == 7) { RenderM07(dc, s, w, h); return; }
        if (id == 8) { RenderM08(dc, s, w, h); return; }
        if (id == 9) { RenderPrj01(dc, s, w, h); return; }
        if (id == 10) { RenderM09(dc, s, w, h); return; }
        if (id == 11) { RenderM10(dc, s, w, h); return; }
        if (id == 12) { RenderM11(dc, s, w, h); return; }
        if (id == 13) { RenderM12(dc, s, w, h); return; }
        if (id == 14) { RenderM13(dc, s, w, h); return; }
        RenderM14(dc, s, w, h);
    }

    private static void DrawInfoBox(DrawingContext dc, MathDiagramStage s, float x, float y, float w, float h, uint border, string heading, string body)
    {
        dc.FillRoundedRect(x, y, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFFDFBF6"));
        dc.StrokeRoundedRect(x, y, w, h, 10.0f, 10.0f, border, 1.3f);
        FormulaDraw.Text(dc, heading, x + 12.0f, y + 12.0f, w - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, ParseUtil.ParseColor("#FF157A8E"));
        FormulaDraw.Text(dc, s.Reasoning(body), x + 12.0f, y + 38.0f, w - 24.0f, h - 46.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FF1F252B"));
    }

    // MODEL-M01: 倍长中线构八字全等 (AB=5, AC=9 => 4 < 2AD < 14 => 2 < AD < 7)
    private static void RenderM01(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint royal = ParseUtil.ParseColor("#FF2E63C8");
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        bool showAux = s.AuxLineReveal;

        if (s.CaseIndex == 0 && s.PoseParam >= 0.5f)
        {
            s.DrawBackdrop(dc, w, h, "MODEL-M01 · 角平分线翻折与对角互补");
            float scale = Math.Minf(w / 720.0f, panelH / 190.0f);
            float origin = w * 0.25f - 90.0f * scale;
            float center = topY + panelH * 0.5f;
            float ratio = 1.26f + 0.24f * s.Sweep();
            float end = origin + scale * (1.0f + ratio) * 62.5f;
            float foot = origin + scale * 100.0f;
            float height = scale * 50.0f;
            float last = origin + scale * 100.0f * ratio;
            dc.DrawLine(origin, center, foot, center - height, cyan, 2.0f);
            dc.DrawLine(foot, center - height, end, center, cyan, 2.0f);
            dc.DrawLine(end, center, last, center + height * ratio, amber, 2.0f);
            dc.DrawLine(last, center + height * ratio, origin, center, amber, 2.0f);
            dc.DrawLine(origin, center, end, center, teal, 2.0f);
            if (showAux)
            {
                dc.DrawLine(foot, center + height, end, center, teal, 2.0f);
                s.Mark(dc, foot, center + height, "E", teal);
            }
            s.Mark(dc, origin, center, "A", ink); s.Mark(dc, foot, center - height, "B", ink);
            s.Mark(dc, end, center, "C", ink); s.Mark(dc, last, center + height * ratio, "D", ink);
            DrawInfoBox(dc, s, w * 0.53f, topY + 8.0f, w * 0.44f, panelH - 16.0f, teal,
                "在射线 AD 上取 AE=AB", "连接 CE，AC 为公共边。\n由角平分线得 ∠BAC=∠EAC。\n由 SAS 得 △ABC≌△AEC，BC=EC。\n由对角互补得 ∠CED=∠CDE。\n故 EC=DC，即 BC=DC。");
            StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 1, s.CurrentStage, "翻折造全等，补角转等角", true, "角平分线");
            return;
        }
        if (s.CaseIndex == 1)
        {
            s.DrawBackdrop(dc, w, h, "MODEL-M01 · 截长补短与角平分线");
            float u = Math.Minf(w * 0.0014f, panelH / 190.0f);
            float left = w * 0.25f;
            float mid = topY + panelH * 0.5f;
            float side = 95.0f + s.Sweep() * 34.0f;
            float Ax = left + u * (-95.0f); float Ay = mid + u * (-60.0f);
            float Bx = left + u * (-95.0f); float By = mid + u * (side - 60.0f);
            float Cx = left + u * (-95.0f + side * 1.732051f); float Cy = mid + u * (-60.0f);
            float Dx = left + u * (-95.0f + side * 0.633975f); float Dy = mid + u * (side * 0.633975f - 60.0f);
            float Ex = left + u * (-95.0f + side); float Ey = mid + u * (-60.0f);
            dc.DrawLine(Ax, Ay, Bx, By, cyan, 2.0f);
            dc.DrawLine(Bx, By, Cx, Cy, cyan, 2.0f);
            dc.DrawLine(Cx, Cy, Ax, Ay, cyan, 2.0f);
            dc.DrawLine(Ax, Ay, Dx, Dy, cyan, 2.0f);
            if (s.AuxLineReveal)
            {
                dc.DrawLine(Dx, Dy, Ex, Ey, teal, 2.0f);
            }
            s.Mark(dc, Ax, Ay, "A", ink);
            s.Mark(dc, Bx, By, "B", ink);
            s.Mark(dc, Cx, Cy, "C", ink);
            s.Mark(dc, Dx, Dy, "D", ink);
            s.Mark(dc, Ex, Ey, "E", ink);
            DrawInfoBox(dc, s, w * 0.53f, topY + 8.0f, w * 0.44f, panelH - 16.0f, teal,
                "截长补短与角平分线", "在 AC 上取 AE=AB，连接 DE。\nAD 平分 ∠BAC，且 AD 为公共边。\n由 SAS 得 △ABD≌△AED，BD=ED。\n由外角定理得 ∠EDC=∠C，EC=ED。\n所以 AC=AB+BD。");
            StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 1, s.CurrentStage, "截取 AE=AB，转化为全等三角形", true, "情形二");
            return;
        }

        s.DrawBackdrop(dc, w, h, "MODEL-M01 · 倍长中线八字全等（△ACD ≌ △EBD ⇒ 2 < AD < 7）");
        float ax = w * 0.25f; float ay = topY + 24.0f;
        float unit = Math.Minf(w * 0.022f, panelH / 16.0f);
        float angle = 0.3f + 0.42f * s.Sweep();
        float bx = ax - 5.0f * unit * Math.Cosf(angle); float by = ay + 5.0f * unit * Math.Sinf(angle);
        float cx = ax + 9.0f * unit * Math.Cosf(angle); float cy = ay + 9.0f * unit * Math.Sinf(angle);
        float dx = (bx + cx) * 0.5f; float dy = (by + cy) * 0.5f;
        float ex = 2.0f * dx - ax; float ey = 2.0f * dy - ay;

        dc.DrawLine(ax, ay, bx, by, cyan, 2.6f);
        dc.DrawLine(ax, ay, cx, cy, amber, 2.6f);
        dc.DrawLine(bx, by, cx, cy, royal, 2.2f);
        dc.DrawLine(ax, ay, dx, dy, teal, 2.6f);
        dc.FillEllipse(ax, ay, 4.5f, 4.5f, ink);
        dc.FillEllipse(bx, by, 4.5f, 4.5f, cyan);
        dc.FillEllipse(cx, cy, 4.5f, 4.5f, amber);
        dc.FillEllipse(dx, dy, 4.5f, 4.5f, teal);
        FormulaDraw.Text(dc, "A", ax - 6.0f, ay - 20.0f, 20.0f, 16.0f, "Consolas", 11.5f, ink);
        FormulaDraw.Text(dc, "B", bx - 16.0f, by - 8.0f, 20.0f, 16.0f, "Consolas", 11.5f, cyan);
        FormulaDraw.Text(dc, "C", cx + 6.0f, cy - 8.0f, 20.0f, 16.0f, "Consolas", 11.5f, amber);
        FormulaDraw.Text(dc, "D(中点)", dx + 6.0f, dy - 14.0f, 64.0f, 16.0f, "Droid Sans Fallback", 10.5f, teal);
        FormulaDraw.Text(dc, "AB=5", (ax + bx) * 0.5f - 36.0f, (ay + by) * 0.5f - 10.0f, 46.0f, 16.0f, "Consolas", 10.8f, cyan);
        FormulaDraw.Text(dc, "AC=9", (ax + cx) * 0.5f + 6.0f, (ay + cy) * 0.5f - 12.0f, 46.0f, 16.0f, "Consolas", 10.8f, amber);

        if (showAux)
        {
            dc.DrawLine(dx, dy, ex, ey, teal, 2.4f);
            dc.DrawLine(bx, by, ex, ey, s.CounterExampleOn ? red : amber, 2.6f);
            dc.FillEllipse(ex, ey, 5.0f, 5.0f, teal);
            FormulaDraw.Text(dc, "E(DE=AD)", ex + 8.0f, ey - 8.0f, 76.0f, 16.0f, "Droid Sans Fallback", 10.5f, teal);
            FormulaDraw.Text(dc, "BE=AC=9", (bx + ex) * 0.5f - 54.0f, (by + ey) * 0.5f + 4.0f, 66.0f, 16.0f, "Consolas", 10.8f, amber);
        }

        DrawInfoBox(dc, s, w * 0.53f, topY + 8.0f, w * 0.44f, panelH - 16.0f, s.CounterExampleOn ? red : teal,
            "压轴破局：倍长中线三步搬运",
            s.CounterExampleOn
                ? "✘ 避坑警示：\n1. 八上未学中位线，勿盲目过 D 作平行线！\n2. 算出 4 < 2AD < 14 后切莫忘除以 2！\n3. 严格开区间 2 < AD < 7，不能带等号！"
                : "1. 延长 AD 至 E 使 DE=AD，连 BE\n2. 证 △ACD ≌ △EBD (SAS) ⇒ BE = AC = 9\n3. 在 △ABE 中：9-5 < 2AD < 9+5\n4. 同除以 2 得最终范围：2 < AD < 7 ✓");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 1, s.CurrentStage, "见中线倍长构八字全等 · 4 < 2AD < 14 ⇒ 2 < AD < 7", showAux && !s.CounterExampleOn, showAux ? "辅助线已显 ✓" : "待作倍长线");
    }

    // MODEL-M02: 共顶点手拉手 (CaseIndex=0) & 一线三垂直 K 字穿线异侧 (CaseIndex=1)
    private static void RenderM02(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint royal = ParseUtil.ParseColor("#FF2E63C8");
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        bool kModel = s.CaseIndex == 1;

        if (!kModel)
        {
            s.DrawBackdrop(dc, w, h, "MODEL-M02 · 共顶点「手拉手」等边全等（△OAC ≌ △OBD, ∠APB=60°）");
            float ox = w * 0.24f; float oy = topY + panelH * 0.62f;
            float theta = -1.25f + 0.13f * Math.Sinf(s.AnimClock);
            float ax = ox - 86.933f; float ay = oy - 23.294f;
            float bx = ox - 23.294f; float by = oy - 86.933f;
            float cx = ox + 76.0f * Math.Cosf(theta); float cy = oy + 76.0f * Math.Sinf(theta);
            float dx = ox + 76.0f * Math.Cosf(theta + 1.047198f); float dy = oy + 76.0f * Math.Sinf(theta + 1.047198f);
            dc.DrawLine(ox, oy, ax, ay, cyan, 2.4f); dc.DrawLine(ox, oy, bx, by, cyan, 2.4f); dc.DrawLine(ax, ay, bx, by, cyan, 2.0f);
            dc.DrawLine(ox, oy, cx, cy, amber, 2.4f); dc.DrawLine(ox, oy, dx, dy, amber, 2.4f); dc.DrawLine(cx, cy, dx, dy, amber, 2.0f);
            if (s.AuxLineReveal)
            {
                dc.DrawLine(ax, ay, cx, cy, teal, 2.8f);
                dc.DrawLine(bx, by, dx, dy, royal, 2.8f);
                float denom = (cx-ax)*(dy-by) - (cy-ay)*(dx-bx);
                float along = ((bx-ax)*(dy-by) - (by-ay)*(dx-bx)) / denom;
                s.Mark(dc, ax + (cx-ax)*along, ay + (cy-ay)*along, "P", ink);
            }
            dc.FillEllipse(ox, oy, 5.0f, 5.0f, ink);
            FormulaDraw.Text(dc, "O(共顶点)", ox - 24.0f, oy + 8.0f, 76.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);
            FormulaDraw.Text(dc, "A", ax - 14.0f, ay - 8.0f, 18.0f, 16.0f, "Consolas", 11.2f, cyan);
            FormulaDraw.Text(dc, "B", bx - 6.0f, by - 18.0f, 18.0f, 16.0f, "Consolas", 11.2f, cyan);
            FormulaDraw.Text(dc, "C", cx + 4.0f, cy - 18.0f, 18.0f, 16.0f, "Consolas", 11.2f, amber);
            FormulaDraw.Text(dc, "D", dx + 6.0f, dy - 8.0f, 18.0f, 16.0f, "Consolas", 11.2f, amber);

            DrawInfoBox(dc, s, w * 0.53f, topY + 8.0f, w * 0.44f, panelH - 16.0f, teal,
                "构型①：手拉手全等通法（切构型②看K字）",
                "• 特征：OA=OB, OC=OD, ∠AOB=∠COD=60°\n• 同加公共角 ∠BOC ⇒ ∠AOC = ∠BOD\n• 证 △OAC ≌ △OBD (SAS)\n• 结论：AC = BD，且夹角 ∠APB 恒等于顶角 60°！");
            StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 1, s.CurrentStage, "手拉手 SAS 证 AC=BD · 夹角恒等于顶角 α", true, "构型① 手拉手");
            return;
        }

        s.DrawBackdrop(dc, w, h, "MODEL-M02 · 一线三垂直（K字模型）：同侧 DE=AD+BE vs 穿线异侧 DE=|AD-BE|");
        bool cross = s.CounterExampleOn || s.PoseParam >= 0.7f;
        float ly = topY + panelH * 0.70f;
        dc.DrawLine(30.0f, ly, w * 0.49f, ly, ink, 2.0f);
        FormulaDraw.Text(dc, "直线 l", w * 0.43f, ly + 6.0f, 52.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);

        // Rotate CA by exactly 90 degrees to obtain CB in either configuration.
        float cx2 = cross ? w * 0.12f : w * 0.24f;
        float leg = Math.Minf(panelH * 0.46f, w * 0.16f);
        float offset = leg * (0.34f + 0.15f * s.Sweep());
        float dx2 = cross ? cx2 + offset : cx2 - offset;
        float ex2 = cx2 + leg;
        float ay2 = ly - leg;
        float by2 = cross ? ly + offset : ly - offset;

        dc.DrawLine(cx2, ly, dx2, ay2, cyan, 2.6f);
        dc.DrawLine(cx2, ly, ex2, by2, amber, 2.6f);
        dc.DrawLine(dx2, ay2, ex2, by2, royal, 2.2f);
        dc.DrawLine(dx2, ay2, dx2, ly, teal, 2.2f);
        dc.DrawLine(ex2, by2, ex2, ly, cross ? red : teal, 2.2f);
        dc.FillEllipse(cx2, ly, 4.5f, 4.5f, ink);
        FormulaDraw.Text(dc, "C(90°)", cx2 - 18.0f, ly + 8.0f, 52.0f, 16.0f, "Droid Sans Fallback", 10.5f, ink);
        FormulaDraw.Text(dc, "A", dx2 - 6.0f, ay2 - 18.0f, 18.0f, 16.0f, "Consolas", 11.2f, cyan);
        FormulaDraw.Text(dc, "D", dx2 - 6.0f, ly + 6.0f, 18.0f, 16.0f, "Consolas", 11.0f, teal);
        FormulaDraw.Text(dc, "B", ex2 + 6.0f, by2 - 8.0f, 18.0f, 16.0f, "Consolas", 11.2f, amber);
        FormulaDraw.Text(dc, "E", ex2 - 6.0f, ly + 6.0f, 18.0f, 16.0f, "Consolas", 11.0f, cross ? red : teal);

        DrawInfoBox(dc, s, w * 0.53f, topY + 8.0f, w * 0.44f, panelH - 16.0f, cross ? amber : teal,
            cross ? "构型② 穿线异侧变式（压轴第3问！）" : "构型② 同侧一线三垂直（K字标准）",
            cross
                ? "• 直线 l 穿过 △ABC 内部，A、B 落异侧\n• 仍由同角余角相等得 △ADC ≌ △CEB (AAS)\n• CD = BE, CE = AD\n• 数量关系突变：DE = |AD - BE|（非相加！）"
                : "• 直线 l 上三个 90° + 斜边 AC = BC\n• 同角余角相等 ⇒ △ADC ≌ △CEB (AAS)\n• 同侧构型：DE = DC + CE = AD + BE\n• 点「反例/姿态」切换穿线异侧变式！");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 1, s.CurrentStage, cross ? "穿线异侧 DE = |AD - BE|" : "同侧标准 DE = AD + BE", true, cross ? "穿线异侧突变" : "K字同侧 ✓");
    }

    // MODEL-M03: 角内一定两动将军饮马 (∠MON=30°, OP=6 => 两次对称等边 △OP1P2 最小周长=6)
    private static void RenderM03(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF68707A");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;

        if (s.CaseIndex == 1)
        {
            s.DrawBackdrop(dc, w, h, "MODEL-M03 · 镜面反射与最短光程");
            float u = Math.Minf(w * 0.0014f, panelH / 190.0f);
            float left = w * 0.25f;
            float mid = topY + panelH * 0.5f;
            float height = 32.0f + s.Sweep() * 40.0f;
            float Ax = left + u * (-96.0f); float Ay = mid + u * (-height);
            float Xx = left + u * (-96.0f); float Xy = mid + u * (height);
            float Hx = left + u * (-96.0f); float Hy = mid + u * (0.0f);
            float Px = left + u * (-96.0f + 200.0f * height / (height + 54.0f)); float Py = mid + u * (0.0f);
            float Bx = left + u * (104.0f); float By = mid + u * (-54.0f);
            float Mx = left + u * (-135.0f); float My = mid + u * (0.0f);
            float Nx = left + u * (135.0f); float Ny = mid + u * (0.0f);
            dc.DrawLine(Mx, My, Nx, Ny, cyan, 2.0f);
            dc.DrawLine(Ax, Ay, Px, Py, cyan, 2.0f);
            dc.DrawLine(Px, Py, Bx, By, cyan, 2.0f);
            if (s.AuxLineReveal)
            {
                dc.DrawLine(Ax, Ay, Xx, Xy, teal, 2.0f);
                dc.DrawLine(Xx, Xy, Px, Py, teal, 2.0f);
            }
            s.Mark(dc, Ax, Ay, "A", ink);
            s.Mark(dc, Xx, Xy, "X", ink);
            s.Mark(dc, Hx, Hy, "H", ink);
            s.Mark(dc, Px, Py, "P", ink);
            s.Mark(dc, Bx, By, "B", ink);
            s.Mark(dc, Mx, My, "M", ink);
            s.Mark(dc, Nx, Ny, "N", ink);
            DrawInfoBox(dc, s, w * 0.53f, topY + 8.0f, w * 0.44f, panelH - 16.0f, teal,
                "镜面反射与最短光程", "作 A 关于镜面 MN 的对称点 X。\n连接 XB，交镜面于 P。\nAH=XH，HP 公共，H 处两角均为直角。\n由 SAS 得 △AHP≌△XHP。\n所以 AP+PB=XP+PB=XB。");
            StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 1, s.CurrentStage, "任意反射点的光程不小于 XB", true, "情形二");
            return;
        }

        s.DrawBackdrop(dc, w, h, "MODEL-M03 · 角内定点将军饮马双对称（∠MON=30°, OP=6 ⇒ 最小周长=6）");
        float ox = 56.0f; float oy = topY + panelH * 0.65f;
        float radius = Math.Minf(panelH * 0.62f, w * 0.29f);
        float theta = 0.14f + 0.22f * s.Sweep();
        dc.DrawLine(ox, oy, ox + radius * 1.15f, oy, cyan, 2.2f);
        dc.DrawLine(ox, oy, ox + radius * 0.996f, oy - radius * 0.575f, cyan, 2.2f);
        float px = ox + radius * Math.Cosf(theta); float py = oy - radius * Math.Sinf(theta);
        float p1x = ox + radius * Math.Cosf(1.047198f - theta);
        float p1y = oy - radius * Math.Sinf(1.047198f - theta);
        float p2x = px; float p2y = oy + radius * Math.Sinf(theta);

        dc.DrawLine(ox, oy, px, py, amber, 2.0f);
        dc.FillEllipse(px, py, 5.0f, 5.0f, amber);
        FormulaDraw.Text(dc, "P(OP=6)", px + 8.0f, py - 10.0f, 68.0f, 16.0f, "Consolas", 10.6f, amber);

        if (!s.CounterExampleOn && s.AuxLineReveal)
        {
            dc.DrawLine(ox, oy, p1x, p1y, muted, 1.4f);
            dc.DrawLine(ox, oy, p2x, p2y, muted, 1.4f);
            dc.DrawLine(p1x, p1y, p2x, p2y, teal, 2.8f);
            dc.FillEllipse(p1x, p1y, 5.0f, 5.0f, teal);
            dc.FillEllipse(p2x, p2y, 5.0f, 5.0f, teal);
            FormulaDraw.Text(dc, "P1(对称)", p1x - 56.0f, p1y - 16.0f, 68.0f, 16.0f, "Droid Sans Fallback", 10.5f, teal);
            FormulaDraw.Text(dc, "P2(对称)", p2x + 8.0f, p2y - 6.0f, 68.0f, 16.0f, "Droid Sans Fallback", 10.5f, teal);
        }
        else if (s.CounterExampleOn)
        {
            FormulaDraw.Text(dc, "✘ 不可对动点 A、B 作对称！", ox + 70.0f, oy + 14.0f, 200.0f, 18.0f, "Droid Sans Fallback", 11.2f, red);
        }

        DrawInfoBox(dc, s, w * 0.53f, topY + 8.0f, w * 0.44f, panelH - 16.0f, s.CounterExampleOn ? red : teal,
            "双对称造等边 + 物理平面镜光路",
            "1. 作定点 P 关于 OM、ON 的对称点 P1、P2\n2. OP1 = OP2 = OP = 6\n3. ∠P1OP2 = 2∠MON = 60° ⇒ 等边 △OP1P2\n4. 最小周长 PA+AB+PB = P1P2 = 6 ✓\n• 联动物理 2.3/2.4：平面镜反射光程最短！");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 1, s.CurrentStage, "双对称拉直折线 · ∠P1OP2 = 2∠MON = 60° ⇒ P1P2 = 6", !s.CounterExampleOn, "最小周长 = 6 ✓");
    }

    // MODEL-M04: 三大非负性归零 + √(x-3)+√(3-x) 双向夹逼 + √13 小数部分
    private static void RenderM04(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;

        s.DrawBackdrop(dc, w, h, "MODEL-M04 · 三非负联立归零、双向夹逼（x=3）与 √13 小数部分精确表达");
        float bx = 26.0f; float bw = (w - 84.0f) / 3.0f; float bh = 68.0f;
        string[] heads = "｜a-2｜ ≥ 0|√(b+3) ≥ 0|(c-√13)² ≥ 0".Split("|");
        string[] vals = "⇒ a = 2|⇒ b = -3|⇒ c = √13".Split("|");
        int i = 0;
        while (i < 3)
        {
            float cx = bx + (float)i * (bw + 16.0f);
            dc.FillRoundedRect(cx, topY + 10.0f, bw, bh, 8.0f, 8.0f, ParseUtil.ParseColor("#FFECE5D6"));
            dc.StrokeRoundedRect(cx, topY + 10.0f, bw, bh, 8.0f, 8.0f, i == 2 ? amber : cyan, 1.4f);
            FormulaDraw.Text(dc, heads[i], cx + 12.0f, topY + 18.0f, bw - 24.0f, 18.0f, "Consolas", 12.2f, cyan);
            FormulaDraw.Text(dc, vals[i], cx + 12.0f, topY + 42.0f, bw - 24.0f, 20.0f, "Droid Sans Fallback", 12.5f, teal);
            i = i + 1;
        }

        // Number line clamping 3 < √13 < 4
        float axisY = topY + bh + 48.0f;
        float x3 = w * 0.16f; float x4 = w * 0.44f; float xS13 = x3 + (x4 - x3) * 0.605f;
        dc.DrawLine(34.0f, axisY, w * 0.50f, axisY, ink, 2.0f);
        dc.FillEllipse(x3, axisY, 5.0f, 5.0f, cyan);
        dc.FillEllipse(x4, axisY, 5.0f, 5.0f, cyan);
        dc.FillEllipse(xS13, axisY, 5.5f, 5.5f, amber);
        s.Trace(dc, s.CaseIndex == 0 ? x3 : x4, axisY, xS13, axisY, teal);
        dc.DrawLine(s.CaseIndex == 0 ? x3 : x4, axisY - 9.0f, s.CaseIndex == 0 ? x3 : x4, axisY + 9.0f, amber, 2.5f);
        FormulaDraw.Text(dc, "3 (√9)", x3 - 18.0f, axisY + 10.0f, 58.0f, 16.0f, "Droid Sans Fallback", 10.8f, cyan);
        FormulaDraw.Text(dc, "4 (√16)", x4 - 22.0f, axisY + 10.0f, 64.0f, 16.0f, "Droid Sans Fallback", 10.8f, cyan);
        FormulaDraw.Text(dc, "√13", xS13 - 14.0f, axisY - 24.0f, 44.0f, 16.0f, "Droid Sans Fallback", 11.2f, amber);
        FormulaDraw.Text(dc, s.CounterExampleOn ? "✘ 禁写近似小数 0.6！" : (s.CaseIndex == 0 ? "小数部分 = √13 - 3" : "到右端的距离 = 4 - √13"), x3, axisY + 34.0f, 200.0f, 18.0f, "Droid Sans Fallback", 11.4f, s.CounterExampleOn ? red : teal);

        DrawInfoBox(dc, s, w * 0.54f, topY + bh + 18.0f, w * 0.42f, panelH - bh - 26.0f, amber,
            "双向夹逼与平方根安检",
            "• √(x-3) + √(3-x) 有意义\n  ⇒ x-3 ≥ 0 且 3-x ≥ 0 ⇒ x = 3\n• 代回 y = 5 ⇒ x + y = 8\n• 问“平方根”必答 ±√8 = ±2√2 ✓");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 2, s.CurrentStage, "非负之和为0逐项归零 · 双向夹逼 x=3 · 精确根式 ±2√2", !s.CounterExampleOn, "实数综合 ✓");
    }

    // MODEL-M05: 3D 矩形对角折叠 C→A (AB=4, BC=8, EF=2√5) + 3D 圆柱/长方体展开对比
    private static void RenderM05(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        float pose = Math.Clampf(s.PoseParam, 0.0f, 1.0f);
        float cx3 = w * 0.28f; float cy3 = topY + panelH * 0.47f;

        if (s.CaseIndex == 0 && !s.CounterExampleOn)
        {
            s.DrawBackdrop(dc, w, h, "MODEL-M05 · 3D 矩形对角折叠（两次勾股求折痕 EF=2√5，可拖视角旋转）");
            Math3DWireframe.DrawFoldPaper3D(dc, cx3, cy3, 90.0f, s.OrbitYaw, s.OrbitPitch, pose);
            Math3DWireframe.DrawOrbitHint(dc, 16.0f, topY + panelH - 12.0f, w * 0.48f);
            DrawInfoBox(dc, s, w * 0.53f, topY + 8.0f, w * 0.44f, panelH - 16.0f, teal,
                "Stage 3 两次勾股通法（零相似）",
                "1. Rt△ABE：4² + x² = (8-x)² ⇒ BE=3, AE=5\n2. S△AEF = ½·AF·AB = ½×5×4 = 10\n3. 过 F 作 FH⊥BC 于 H：FH=4, EH=5-3=2\n4. Rt△FHE：EF = √(4² + 2²) = 2√5 ✓\n• 切构型②看 3D 圆柱展开；开反例看长方体展开！");
            StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 3, s.CurrentStage, "两次勾股 + 3D 掀页直观验证折痕 EF = 2√5", true, "3D 折叠 EF=2√5 ✓");
            return;
        }
        if (s.CounterExampleOn)
        {
            s.DrawBackdrop(dc, w, h, "MODEL-M05 · 3D 长方体 4×3×2 展开路径对比（最大棱单留最短 √41）");
            Math3DWireframe.DrawCuboidUnwrap3D(dc, cx3, cy3, 92.0f, s.OrbitYaw, s.OrbitPitch, pose, s.CaseIndex);
            Math3DWireframe.DrawOrbitHint(dc, 16.0f, topY + panelH - 12.0f, w * 0.48f);
            DrawInfoBox(dc, s, w * 0.53f, topY + 8.0f, w * 0.44f, panelH - 16.0f, red,
                "长方体三种展开面极值对比",
                "• (3+2)² + 4² = 41 ⇒ √41（最短 ✓ 最大棱单留！）\n• (4+2)² + 3² = 45 ⇒ √45（更长）\n• (4+3)² + 2² = 53 ⇒ √53（最长）\n• 拖动滑块 0%→100% 平滑摊平验证！");
            StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 3, s.CurrentStage, "最大棱单留配两短棱相加 ⇒ 最短 √41", false, "3D 长方体展开");
            return;
        }

        s.DrawBackdrop(dc, w, h, "MODEL-M05 · 3D 圆柱侧面平滑展开（半圈宽 6 高 8 ⇒ 10 cm）");
        Math3DWireframe.DrawCylinderUnwrap3D(dc, cx3, cy3, 82.0f, s.OrbitYaw, s.OrbitPitch, pose, false, "半圈最短：√(6² + 8²) = 10 cm ✓");
        Math3DWireframe.DrawOrbitHint(dc, 16.0f, topY + panelH - 12.0f, w * 0.48f);
        DrawInfoBox(dc, s, w * 0.50f, topY + 8.0f, w * 0.46f, panelH - 16.0f, amber,
            "立体展开与物理声呐避险",
            "• 绕半圈：水平宽 = 周长/2 = 6 cm ⇒ √(6²+8²) = 10 cm\n• 绕整圈：水平宽 = 12 cm ⇒ √(12²+8²) = 4√13 cm\n• 声呐测距（300-400-500 直角三角形）：\n  等面积法 ab = ch ⇒ 最近避险距 h = 240 m！");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 3, s.CurrentStage, "半圈宽=半周长6 · 斜边10 cm · 声呐 h=ab/c=240 m", true, "3D 圆柱展开 ✓");
    }

    // MODEL-M06: 外接矩形/铅锤高面积 S=12 (CaseIndex=0) & K 字 90° 旋转坐标 (6,3) (CaseIndex=1)
    private static void RenderM06(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        bool rotMode = s.CaseIndex == 1 || s.PoseParam >= 0.55f;
        float ox = w * 0.27f; float oy = topY + panelH * 0.62f; float u = 20.0f;

        if (!rotMode)
        {
            s.DrawBackdrop(dc, w, h, "MODEL-M06 · 斜三角形外接矩形割补 & 铅锤高切分（S△ABC = 12）");
            dc.DrawLine(28.0f, oy, w * 0.49f, oy, ink, 1.6f);
            dc.DrawLine(ox, topY + 12.0f, ox, topY + panelH - 10.0f, ink, 1.6f);
            float ax = ox - 1.0f * u; float ay = oy - 4.0f * u;
            float bx = ox - 4.0f * u; float by = oy + 1.0f * u;
            float cx = ox + 2.0f * u; float cy = oy - 1.0f * u;
            float cut = bx + (cx - bx) * s.Sweep();
            float up = cut < ax ? by + (ay - by) * (cut - bx) / (ax - bx) : ay + (cy - ay) * (cut - ax) / (cx - ax);
            dc.DrawLine(cut, up, cut, by + (cy - by) * s.Sweep(), amber, 2.6f);
            dc.StrokeRoundedRect(ox - 4.0f * u, oy - 4.0f * u, 6.0f * u, 5.0f * u, 0.0f, 0.0f, amber, 1.6f);
            dc.DrawLine(ax, ay, bx, by, teal, 2.5f); dc.DrawLine(bx, by, cx, cy, teal, 2.5f); dc.DrawLine(cx, cy, ax, ay, teal, 2.5f);
            if (s.AuxLineReveal)
            {
                // Plumb vertical line from A(-1,4) to BC at D(-1,0)
                dc.DrawLine(ax, ay, ax, oy, cyan, 2.2f);
                FormulaDraw.Text(dc, "铅锤高=4", ax + 6.0f, (ay + oy) * 0.5f, 68.0f, 16.0f, "Droid Sans Fallback", 10.5f, cyan);
            }
            dc.FillEllipse(ax, ay, 4.5f, 4.5f, cyan); dc.FillEllipse(bx, by, 4.5f, 4.5f, cyan); dc.FillEllipse(cx, cy, 4.5f, 4.5f, cyan);

            DrawInfoBox(dc, s, w * 0.53f, topY + 8.0f, w * 0.44f, panelH - 16.0f, teal,
                "构型①：割补法 + 铅锤高双法求面积",
                "• A(-1,4), B(-4,-1), C(2,1)\n• 法一(外接矩形)：6×5 - (7.5+4.5+6) = 12\n• 法二(铅锤高)：BC 过 D(-1,0)，h_铅 = 4\n  S = ½ · 4 · (2 - (-4)) = 12 ✓\n• 切构型②看 K 字 90° 旋转求坐标！");
            StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 4, s.CurrentStage, "外接矩形 30-18=12 · 铅锤高 ½·4·6=12", true, "S△ABC = 12 ✓");
            return;
        }

        s.DrawBackdrop(dc, w, h, "MODEL-M06 · 坐标系 K 字全等求 90° 旋转坐标（零高中斜率超纲！）");
        float rox = 68.0f; float roy = topY + panelH - 34.0f; float ru = 22.0f;
        dc.DrawLine(34.0f, roy, w * 0.49f, roy, ink, 1.6f);
        dc.DrawLine(rox, topY + 14.0f, rox, topY + panelH - 10.0f, ink, 1.6f);
        float pax = rox + 1.0f * ru; float pay = roy - 4.0f * ru;
        float pbx = rox + 3.0f * ru; float pby = roy - 1.0f * ru;
        float pcx = rox + 6.0f * ru; float pcy = roy - 3.0f * ru;
        // Horizontal K-line y = 1 through B
        dc.DrawLine(rox, pby, pcx + 16.0f, pby, amber, 1.6f);
        dc.DrawLine(pax, pay, pax, pby, teal, 2.0f); // AE=3
        dc.DrawLine(pcx, pcy, pcx, pby, teal, 2.0f); // CF=2
        dc.DrawLine(pbx, pby, pax, pay, cyan, 2.6f);
        dc.DrawLine(pbx, pby, pcx, pcy, amber, 2.8f);
        float turn = 1.570796f * s.Sweep();
        dc.DrawLine(pbx, pby, pbx + ru * (-2.0f * Math.Cosf(turn) + 3.0f * Math.Sinf(turn)),
                    pby + ru * (-2.0f * Math.Sinf(turn) - 3.0f * Math.Cosf(turn)), teal, 2.5f);
        dc.FillEllipse(pax, pay, 4.5f, 4.5f, cyan); dc.FillEllipse(pbx, pby, 5.0f, 5.0f, ink); dc.FillEllipse(pcx, pcy, 5.0f, 5.0f, amber);
        // Also draw CCW 90° point C'(0, -1)
        float ccwx = rox; float ccwy = roy + ru;
        MathPaperTheme.DrawDashedLine(dc, pbx, pby, ccwx, ccwy, ParseUtil.ParseColor("#FF9654E8"), 1.6f, 4.0f);
        MathGeomGfx.DrawEndpointDot(dc, ccwx, ccwy, 4.5f, ParseUtil.ParseColor("#FF9654E8"), false);
        FormulaDraw.Text(dc, "C'(0,-1)", ccwx + 6.0f, ccwy - 8.0f, 56.0f, 14.0f, "Consolas", 9.6f, ParseUtil.ParseColor("#FF9654E8"));
        FormulaDraw.Text(dc, "A(1,4)", pax - 14.0f, pay - 18.0f, 56.0f, 16.0f, "Consolas", 10.5f, cyan);
        FormulaDraw.Text(dc, "B(3,1)", pbx - 16.0f, pby + 6.0f, 56.0f, 16.0f, "Consolas", 10.5f, ink);
        FormulaDraw.Text(dc, "C(6,3)", pcx + 6.0f, pcy - 10.0f, 56.0f, 16.0f, "Consolas", 10.8f, amber);

        DrawInfoBox(dc, s, w * 0.53f, topY + 8.0f, w * 0.44f, panelH - 16.0f, s.CounterExampleOn ? red : amber,
            "构型②：K 字全等搬运 Δx, Δy",
            "• 过 B(3,1) 作水平基准线 y = 1\n• Rt△AEB ≌ Rt△BFC (AAS)：\n  BE = 2 ⇒ CF = 2；AE = 3 ⇒ BF = 3\n• 顺时针旋转 90° ⇒ C(3+3, 1+2) = (6, 3)\n• 逆时针旋转 90° ⇒ C'(3-3, 1-2) = (0, -1)");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 4, s.CurrentStage, "K字搬运 Δx=2, Δy=3 ⇒ C(6,3) 或 C'(0,-1)", !s.CounterExampleOn, "K字旋转 ✓");
    }

    // MODEL-M07: 双车分段行程 s-t 折线图 (停留平台+交点+末段追近)
    private static void RenderM07(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        float gx = 54.0f; float gy = topY + panelH - 30.0f;
        float gw = w * 0.44f; float gh = panelH - 48.0f;

        s.DrawBackdrop(dc, w, h, "MODEL-M07 · 双车分段行程 s-t 折线图（停留平台、1.6 h 相遇与末段 4.75 h 追近）");
        dc.DrawLine(gx, gy, gx + gw, gy, ink, 1.8f);
        dc.DrawLine(gx, gy - gh, gx, gy, ink, 1.8f);
        FormulaDraw.Text(dc, "t(h)", gx + gw - 26.0f, gy + 6.0f, 34.0f, 16.0f, "Consolas", 10.5f, ink);
        FormulaDraw.Text(dc, "s(km)", gx - 42.0f, gy - gh - 4.0f, 46.0f, 16.0f, "Consolas", 10.5f, ink);

        // Scale: t in [0, 5] -> gw, s in [0, 300] -> gh
        float sx = gw / 5.0f; float sy = gh / 300.0f;
        // Car A (甲): (0,0) -> (1,60) -> (2,60) plateau -> (5,300)
        dc.DrawLine(gx, gy, gx + 1.0f * sx, gy - 60.0f * sy, cyan, 2.6f);
        dc.DrawLine(gx + 1.0f * sx, gy - 60.0f * sy, gx + 2.0f * sx, gy - 60.0f * sy, amber, 3.0f);
        dc.DrawLine(gx + 2.0f * sx, gy - 60.0f * sy, gx + 5.0f * sx, gy - 300.0f * sy, cyan, 2.6f);
        // Car B (乙): (1,0) -> (4,300) -> (5,300) waiting at B
        dc.DrawLine(gx + 1.0f * sx, gy, gx + 4.0f * sx, gy - 300.0f * sy, teal, 2.6f);
        dc.DrawLine(gx + 4.0f * sx, gy - 300.0f * sy, gx + 5.0f * sx, gy - 300.0f * sy, teal, 1.8f);

        // Meeting point (1.6, 60)
        float mx = gx + 1.6f * sx; float my = gy - 60.0f * sy;
        float time = s.CaseIndex == 0 ? 1.0f + s.Sweep() : 4.0f + s.Sweep();
        float carA = time <= 2.0f ? 60.0f : 80.0f * time - 100.0f;
        float carB = time <= 4.0f ? 100.0f * time - 100.0f : 300.0f;
        float now = gx + time * sx;
        dc.DrawLine(now, gy - carA * sy, now, gy - carB * sy, amber, 2.0f);
        dc.FillEllipse(now, gy - carA * sy, 4.5f, 4.5f, cyan);
        dc.FillEllipse(now, gy - carB * sy, 4.5f, 4.5f, teal);
        FormulaDraw.Text(dc, "t=" + MathCoreClient.Fmt2(time) + " h   间距 " + MathCoreClient.Fmt1(Math.Absf(carB - carA)) + " km", gx + 15.0f, gy - gh + 14.0f, 208.0f, 18.0f, "Droid Sans Fallback", 11.0f, ink);
        dc.FillEllipse(mx, my, 5.5f, 5.5f, red);
        FormulaDraw.Text(dc, "相遇 t=1.6h", mx + 6.0f, my + 4.0f, 88.0f, 16.0f, "Droid Sans Fallback", 10.5f, red);
        FormulaDraw.Text(dc, "甲停留平台", gx + 1.0f * sx, gy - 82.0f * sy, 76.0f, 16.0f, "Droid Sans Fallback", 10.2f, amber);
        FormulaDraw.Text(dc, "乙先到(4,300)", gx + 3.2f * sx, gy - 300.0f * sy - 18.0f, 96.0f, 16.0f, "Droid Sans Fallback", 10.2f, teal);

        DrawInfoBox(dc, s, w * 0.54f, topY + 8.0f, w * 0.43f, panelH - 16.0f, s.CounterExampleOn ? red : cyan,
            "分段解析式与相距 20 km 全解",
            "• 甲第三段 (2≤t≤5)：s_甲 = 80t - 100\n• 乙行程 (1≤t≤4)：s_乙 = 100t - 100\n• 相遇：100t-100=60 ⇒ t = 1.6 h\n• 相距 20 km 三时刻：\n  1.4 h、1.8 h 与乙到站后 4.75 h ✓\n• 严防漏末段 4.75 h 与越界假根！");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 5, s.CurrentStage, "先锁纵轴(s vs d) · 分段检定义域防越界假根", !s.CounterExampleOn, "双车折线 ✓");
    }

    // MODEL-M08: 一次函数王牌压轴「两圆一线」等腰存在性（4 精确点）
    private static void RenderM08(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint royal = ParseUtil.ParseColor("#FF2E63C8");
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;

        s.DrawBackdrop(dc, w, h, "MODEL-M08 · 一次函数压轴「两圆一线」等腰存在性（x 轴精确 4 解！）");
        float ox = w * 0.22f; float oy = topY + panelH * 0.60f; float u = panelH / 15.0f;
        if (u > w * 0.028f) { u = w * 0.028f; }
        dc.DrawLine(24.0f, oy, w * 0.51f, oy, ink, 1.8f);
        dc.DrawLine(ox, topY + 12.0f, ox, topY + panelH - 10.0f, ink, 1.8f);

        float ax = ox + 4.0f * u; float ay = oy;
        float bx = ox; float by = oy - 3.0f * u;
        float r = 5.0f * u; // AB = 5

        // Circle A (PA=5) -> (-1,0) & (9,0)
        if (s.AuxLineReveal) { dc.StrokeEllipse(ax, ay, r, r, cyan, 1.6f); }
        // Circle B (PB=5) -> (-4,0) & A(4,0 rejected!)
        if (s.AuxLineReveal) { dc.StrokeEllipse(bx, by, r, r, amber, 1.6f); }
        // Perpendicular bisector of AB -> passes (7/8, 0) & midpoint (2, 1.5)
        float p4x = ox + 0.875f * u;
        if (s.AuxLineReveal) { dc.DrawLine(ox + 2.0f * u - 1.5f * u, oy - 1.5f * u + 2.0f * u, ox + 2.0f * u + 1.5f * u, oy - 1.5f * u - 2.0f * u, teal, 2.0f); }

        float probe = ox + (s.CaseIndex == 1 ? 0.875f + 3.0f * Math.Sinf(s.AnimClock) : 2.5f + 6.5f * Math.Sinf(s.AnimClock)) * u;
        dc.DrawLine(ax, ay, probe, oy, cyan, 2.0f);
        dc.DrawLine(bx, by, probe, oy, amber, 2.0f);
        dc.FillEllipse(probe, oy, 5.5f, 5.5f, teal);
        // Line AB
        dc.DrawLine(bx - 1.2f * u, by - 0.9f * u, ax + 1.2f * u, ay + 0.9f * u, royal, 2.6f);
        dc.FillEllipse(ax, ay, 5.0f, 5.0f, ink);
        dc.FillEllipse(bx, by, 5.0f, 5.0f, ink);

        // Highlight all 4 valid points P1(-1,0), P2(9,0), P3(-4,0), P4(7/8,0)
        float p1x = ox - 1.0f * u;
        float p2x = ox + 9.0f * u;
        float p3x = ox - 4.0f * u;
        dc.FillEllipse(p1x, oy, 5.0f, 5.0f, cyan);
        dc.FillEllipse(p2x, oy, 5.0f, 5.0f, cyan);
        dc.FillEllipse(p3x, oy, 5.0f, 5.0f, amber);
        dc.FillEllipse(p4x, oy, 5.5f, 5.5f, teal);
        FormulaDraw.Text(dc, "B(0,3)", bx + 6.0f, by - 16.0f, 54.0f, 16.0f, "Consolas", 10.2f, ink);
        FormulaDraw.Text(dc, "A(4,0)", ax - 14.0f, oy + 8.0f, 54.0f, 16.0f, "Consolas", 10.2f, ink);
        FormulaDraw.Text(dc, "P3(-4)", p3x - 20.0f, oy + 8.0f, 52.0f, 16.0f, "Consolas", 10.0f, amber);
        FormulaDraw.Text(dc, "P1(-1)", p1x - 18.0f, oy - 20.0f, 52.0f, 16.0f, "Consolas", 10.0f, cyan);
        FormulaDraw.Text(dc, "P4(7/8)", p4x - 16.0f, oy + 26.0f, 58.0f, 16.0f, "Consolas", 10.0f, teal);
        FormulaDraw.Text(dc, "P2(9)", p2x - 14.0f, oy + 8.0f, 48.0f, 16.0f, "Consolas", 10.0f, cyan);

        DrawInfoBox(dc, s, w * 0.54f, topY + 8.0f, w * 0.43f, panelH - 16.0f, s.CounterExampleOn ? red : teal,
            "「两圆一线」四解全清单",
            "• A(4,0), B(0,3) ⇒ 定线段 AB = 5\n• 圆 A (PA=5)：P1(-1, 0), P2(9, 0)\n• 圆 B (PB=5)：P3(-4, 0)（舍重合点 A！）\n• 中垂线 (PA=PB)：m²+9=(4-m)² ⇒ P4(7/8, 0)\n• 完备安检：共 4 解，绝不可漏 (9,0) 与 (7/8,0)！");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 5, s.CurrentStage, "圆A(-1,9) ∪ 圆B(-4) ∪ 中垂线(7/8) · 舍重合共线废解", !s.CounterExampleOn, "4 解全齐 ✓");
    }

    // PRJ-M01: 失准温度计线性标度与唯一不动点 (40, 40)
    private static void RenderPrj01(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF68707A");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        float gx = 54.0f; float gy = topY + panelH - 30.0f;
        float gw = w * 0.42f; float gh = panelH - 46.0f;

        if (s.CaseIndex == 1)
        {
            s.DrawBackdrop(dc, w, h, "PRJ-M01 · 胡克定律弹簧对比：总长 L=kF+L₀ vs 伸长量 ΔL=kF");
            MathGeomGfx.DrawCoordFrame(dc, 20.0f, topY + 4.0f, w * 0.50f - 20.0f, panelH - 8.0f, 0.0f, 10.0f, 0.0f, 20.0f, 2.0f, 5.0f, "F", "L");
            float ixP = MathGeomGfx.InnerX(20.0f); float iyP = MathGeomGfx.InnerY(topY + 4.0f);
            float iwP = MathGeomGfx.InnerW(w * 0.50f - 20.0f); float ihP = MathGeomGfx.InnerH(panelH - 8.0f);
            dc.DrawLine(MathGeomGfx.MapX(ixP, iwP, 0.0f, 10.0f, 0.0f), MathGeomGfx.MapY(iyP, ihP, 0.0f, 20.0f, 8.0f),
                        MathGeomGfx.MapX(ixP, iwP, 0.0f, 10.0f, 10.0f), MathGeomGfx.MapY(iyP, ihP, 0.0f, 20.0f, 18.0f), cyan, 2.6f);
            MathPaperTheme.DrawDashedLine(dc, MathGeomGfx.MapX(ixP, iwP, 0.0f, 10.0f, 0.0f), MathGeomGfx.MapY(iyP, ihP, 0.0f, 20.0f, 0.0f),
                                              MathGeomGfx.MapX(ixP, iwP, 0.0f, 10.0f, 10.0f), MathGeomGfx.MapY(iyP, ihP, 0.0f, 20.0f, 10.0f), teal, 2.2f, 5.0f);
            DrawInfoBox(dc, s, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, teal,
                "弹簧一次函数 vs 正比例函数",
                "• 实线：总长 L = F + 8（原长 L₀=8，一次函数不过原点）\n• 虚线：伸长量 ΔL = F（正比例函数必过原点）\n• 物理斜率 k = 1/弹簧劲度系数\n（切「构型①」返回失准温度计不动点 40℃）");
            StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 5, s.CurrentStage, "区分总长 L=kF+L₀ 与伸长量 ΔL=kF", true, "胡克定律对照 ✓");
            return;
        }
        s.DrawBackdrop(dc, w, h, "PRJ-M01 · 失准温度计 T_真=(10/9)T_示-40/9 与不动点 40℃");
        dc.DrawLine(gx, gy, gx + gw, gy, ink, 1.8f);
        dc.DrawLine(gx, gy - gh, gx, gy, ink, 1.8f);
        float sx = gw / 100.0f; float sy = gh / 100.0f;
        // Reference y = x diagonal
        dc.DrawLine(gx, gy, gx + 100.0f * sx, gy - 100.0f * sy, muted, 1.6f);
        // Calibration line (4, 0) -> (94, 100)
        dc.DrawLine(gx + 4.0f * sx, gy, gx + 94.0f * sx, gy - 100.0f * sy, cyan, 2.8f);
        // Fixed point (40, 40)
        float fx = gx + 40.0f * sx; float fy = gy - 40.0f * sy;
        float real = (s.CaseIndex == 0 ? 0.0f : 40.0f) + (s.CaseIndex == 0 ? 40.0f : 60.0f) * s.Sweep();
        float indicated = 4.0f + 0.9f * real;
        dc.DrawLine(gx + indicated * sx, gy, gx + indicated * sx, gy - real * sy, amber, 1.4f);
        dc.FillEllipse(gx + indicated * sx, gy - real * sy, 5.0f, 5.0f, teal);
        dc.FillEllipse(fx, fy, 5.5f, 5.5f, amber);
        dc.FillEllipse(gx + 31.0f * sx, gy - 30.0f * sy, 4.5f, 4.5f, teal);
        FormulaDraw.Text(dc, "不动点 (40,40)", fx + 8.0f, fy + 2.0f, 106.0f, 16.0f, "Droid Sans Fallback", 10.6f, amber);
        FormulaDraw.Text(dc, "(31℃→30℃)", gx + 31.0f * sx - 70.0f, gy - 30.0f * sy - 23.0f, 88.0f, 16.0f, "Droid Sans Fallback", 10.2f, teal);

        DrawInfoBox(dc, s, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, teal,
            "热学标度 + 力学弹簧一次函数",
            "• 冰水(4,0)、沸水(94,100) ⇒ k = 10/9\n• T_真 = (10/9)T_示 - 40/9\n• 示数 31℃ → 真实 30℃；不动点 T_真=T_示=40℃\n• 弹簧总长 L = kF + L0（一次函数）\n  vs 伸长量 ΔL = kF（过原点正比例）");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 5, s.CurrentStage, "两点定一次函数 · 联立 y=x 求不动点 40℃", true, "跨科建模 ✓");
    }

    // MODEL-M09 (G8B): 统计双图联动补全 n=90 & 估总体 1140 人
    private static void RenderM09(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;

        s.DrawBackdrop(dc, w, h, "MODEL-M09 · 统计双图联动补全（B组 18÷20%=90 ⇒ 补C=30 ⇒ 估总体 1140）");
        float bx = 38.0f; float by = topY + panelH - 30.0f; float bw = w * 0.074f;
        float[] hs = new float[4]; hs[0] = 48.0f; hs[1] = 58.0f; hs[2] = 96.0f; hs[3] = 86.0f;
        string[] tags = "A:15|B:18|C:30|D:27".Split("|");
        string[] bins = "[60,70)|[70,80)|[80,90)|[90,100]".Split("|");
        dc.DrawLine(bx - 8.0f, by, bx + 4.0f * bw + 14.0f, by, ink, 1.8f);
        int i = 0;
        while (i < 4)
        {
            float x = bx + (float)i * bw;
            uint col = i == 1 ? amber : (i == 2 ? teal : cyan);
            dc.FillRect(x, by - hs[i], bw, hs[i], i == 2 ? ParseUtil.ParseColor("#441EA872") : ParseUtil.ParseColor("#332E63C8"));
            dc.StrokeRect(x, by - hs[i], bw, hs[i], col, 1.4f);
            FormulaDraw.Text(dc, tags[i], x + 10.0f, by - hs[i] - 18.0f, bw, 16.0f, "Consolas", 10.5f, col);
            FormulaDraw.Text(dc, bins[i], x + 2.0f, by + 6.0f, bw + 4.0f, 16.0f, "Consolas", 9.6f, ink);
            i = i + 1;
        }
        // Sector pie hint
        float px = bx + 4.0f * bw + 64.0f; float py = topY + panelH * 0.45f;
        dc.StrokeEllipse(px, py, 44.0f, 44.0f, cyan, 1.8f);
        dc.DrawLine(px, py, px + 44.0f, py, amber, 1.8f);
        dc.DrawLine(px, py, px + 44.0f * Math.Cosf(1.256637f), py - 44.0f * Math.Sinf(1.256637f), amber, 1.8f);
        dc.DrawLine(px, py, px + 44.0f * Math.Cosf(3.351032f), py - 44.0f * Math.Sinf(3.351032f), teal, 1.8f);
        // B, C, D, A occupy 72, 120, 108 and 60 degrees respectively.
        dc.DrawLine(px, py, px + 22.0f, py + 38.10512f, teal, 1.8f);
        float arc = s.CaseIndex == 0 ? 1.256637f * s.Sweep() : 1.256637f + 2.094395f * s.Sweep();
        dc.DrawLine(px, py, px + 44.0f * Math.Cosf(arc), py - 44.0f * Math.Sinf(arc), ink, 2.8f);
        int bar = s.CaseIndex == 0 ? 1 : 2;
        float edge = bx + (float)bar * bw;
        dc.DrawLine(edge, by - hs[bar] * s.Sweep(), edge + bw, by - hs[bar] * s.Sweep(), ink, 2.0f);
        FormulaDraw.Text(dc, "C:120°", px - 30.0f, py - 32.0f, 54.0f, 16.0f, "Droid Sans Fallback", 10.2f, teal);
        FormulaDraw.Text(dc, "B:20%", px + 12.0f, py - 18.0f, 44.0f, 16.0f, "Consolas", 10.0f, amber);

        DrawInfoBox(dc, s, w * 0.56f, topY + 8.0f, w * 0.41f, panelH - 16.0f, s.CounterExampleOn ? red : teal,
            "双图联动四步锁分",
            "1. 样本容量 n = 18 ÷ 20% = 90（纯数字！）\n2. D = 90×30% = 27；C = 90-15-18-27 = 30\n3. C 扇形圆心角 = 360°×(30/90) = 120°\n4. 80分归 [80,90)；估全校 1800×57/90 = 1140 人");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 6, s.CurrentStage, "样本容量 90 无单位 · 80分归 [80,90) · 估总体 1140", !s.CounterExampleOn, "双图补全 ✓");
    }

    // MODEL-M10 (G8B): 菱形对称最值 (PC+PE≥AE=2√3) & 中点四边形族谱
    private static void RenderM10(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint royal = ParseUtil.ParseColor("#FF2E63C8");
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;

        if (s.CaseIndex == 1)
        {
            s.DrawBackdrop(dc, w, h, "MODEL-M10 · 中点四边形与周长");
            float u = Math.Minf(w * 0.0014f, panelH / 190.0f);
            float left = w * 0.25f;
            float mid = topY + panelH * 0.5f;
            float shift = s.Sweep() * 66.0f;
            float Ax = left + u * (-105.0f + shift); float Ay = mid + u * (-64.0f);
            float Bx = left + u * (100.0f); float By = mid + u * (-44.0f);
            float Cx = left + u * (68.0f); float Cy = mid + u * (68.0f);
            float Dx = left + u * (-115.0f); float Dy = mid + u * (42.0f);
            float Ex = left + u * ((-5.0f + shift) * 0.5f); float Ey = mid + u * (-54.0f);
            float Fx = left + u * (84.0f); float Fy = mid + u * (12.0f);
            float Gx = left + u * (-23.5f); float Gy = mid + u * (55.0f);
            float Hx = left + u * (-110.0f + shift * 0.5f); float Hy = mid + u * (-11.0f);
            dc.DrawLine(Ax, Ay, Bx, By, cyan, 2.0f);
            dc.DrawLine(Bx, By, Cx, Cy, cyan, 2.0f);
            dc.DrawLine(Cx, Cy, Dx, Dy, cyan, 2.0f);
            dc.DrawLine(Dx, Dy, Ax, Ay, cyan, 2.0f);
            dc.DrawLine(Ex, Ey, Fx, Fy, cyan, 2.0f);
            dc.DrawLine(Fx, Fy, Gx, Gy, cyan, 2.0f);
            dc.DrawLine(Gx, Gy, Hx, Hy, cyan, 2.0f);
            dc.DrawLine(Hx, Hy, Ex, Ey, cyan, 2.0f);
            if (s.AuxLineReveal)
            {
                dc.DrawLine(Ax, Ay, Cx, Cy, teal, 2.0f);
                dc.DrawLine(Bx, By, Dx, Dy, teal, 2.0f);
            }
            s.Mark(dc, Ax, Ay, "A", ink);
            s.Mark(dc, Bx, By, "B", ink);
            s.Mark(dc, Cx, Cy, "C", ink);
            s.Mark(dc, Dx, Dy, "D", ink);
            s.Mark(dc, Ex, Ey, "E", ink);
            s.Mark(dc, Fx, Fy, "F", ink);
            s.Mark(dc, Gx, Gy, "G", ink);
            s.Mark(dc, Hx, Hy, "H", ink);
            DrawInfoBox(dc, s, w * 0.53f, topY + 8.0f, w * 0.44f, panelH - 16.0f, teal,
                "中点四边形与周长", "E、F、G、H 依次是四条边的中点。\n观察各三角形的中位线。\nEF∥AC∥GH，EF=GH=½AC。\n所以 EFGH 是平行四边形。\n同理 FG=EH=½BD，周长为 AC+BD。");
            StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 8, s.CurrentStage, "一组对边平行且相等", true, "情形二");
            return;
        }

        s.DrawBackdrop(dc, w, h, "MODEL-M10 · 菱形对称将军饮马（PC+PE ≥ AE=2√3）与中点四边形");
        float cx = w * 0.25f; float cy = topY + panelH * 0.50f;
        float ax = cx; float ay = cy - 68.0f;
        float cxp = cx; float cyp = cy + 68.0f;
        float bx = cx - 117.78f; float by = cy;
        float dx = cx + 117.78f; float dy = cy;
        // Rhombus ABCD (∠ABC=60°, side=4)
        dc.DrawLine(ax, ay, bx, by, cyan, 2.4f); dc.DrawLine(bx, by, cxp, cyp, cyan, 2.4f);
        dc.DrawLine(cxp, cyp, dx, dy, cyan, 2.4f); dc.DrawLine(dx, dy, ax, ay, cyan, 2.4f);
        // Diagonal BD (axis of symmetry!)
        dc.DrawLine(bx, by, dx, dy, amber, 2.0f);
        // Midpoint E of BC
        float ex = (bx + cxp) * 0.5f; float ey = (by + cyp) * 0.5f;
        // Optimal line AE intersects BD at P
        float px = bx + (dx - bx) * s.Sweep();
        dc.DrawLine(px, cy, ex, ey, teal, 2.0f);
        if (s.AuxLineReveal) { dc.DrawLine(ax, ay, ex, ey, teal, 2.8f); }
        dc.DrawLine(cxp, cyp, px, cy, royal, 2.0f);
        dc.FillEllipse(ex, ey, 4.5f, 4.5f, amber);
        dc.FillEllipse(px, cy, 5.0f, 5.0f, teal);
        FormulaDraw.Text(dc, "A(C的对称点)", ax + 8.0f, ay - 14.0f, 92.0f, 16.0f, "Droid Sans Fallback", 10.4f, teal);
        FormulaDraw.Text(dc, "B(60°)", bx - 40.0f, by - 8.0f, 44.0f, 16.0f, "Droid Sans Fallback", 10.4f, cyan);
        FormulaDraw.Text(dc, "C", cxp + 6.0f, cyp - 4.0f, 18.0f, 16.0f, "Consolas", 10.8f, cyan);
        FormulaDraw.Text(dc, "D", dx + 6.0f, dy - 8.0f, 18.0f, 16.0f, "Consolas", 10.8f, cyan);
        FormulaDraw.Text(dc, "E(中点)", ex - 48.0f, ey + 2.0f, 54.0f, 16.0f, "Droid Sans Fallback", 10.2f, amber);
        FormulaDraw.Text(dc, "P", px - 12.0f, cy - 18.0f, 18.0f, 16.0f, "Consolas", 10.8f, teal);

        DrawInfoBox(dc, s, w * 0.52f, topY + 8.0f, w * 0.45f, panelH - 16.0f, teal,
            "菱形最值 + 中点四边形口诀",
            "• 菱形 BD 垂直平分 AC ⇒ PA = PC\n• PC + PE = PA + PE ≥ AE = 2√3 ✓\n• 中点四边形周长 = AC + BD\n• 原对角线：垂直→矩形；相等→菱形；\n  垂直且相等→正方形！");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 8, s.CurrentStage, "菱形对称 PC=PA ⇒ 最小 AE=2√3 · 中点四边形看原对角线", true, "几何压轴 ✓");
    }

    // MODEL-M11 (G8B): 含参分式方程无解(m=1或3) & 正数解(m>1且m≠3) 双分支压轴树
    private static void RenderM11(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;

        s.DrawBackdrop(dc, w, h, "MODEL-M11 · 含参分式方程压轴：无解双分支（m=1 或 3）& 正数解挖洞（m>1 且 m≠3）");
        float bw = (w - 84.0f) / 3.0f; float by = topY + 12.0f; float bh = panelH - 58.0f;
        DrawInfoBox(dc, s, 26.0f, by, bw, bh, amber,
            "① 无解分支 A：整式无解",
            "去分母：(m-1)x = 2\n令一次项系数 m - 1 = 0\n⇒ 0·x = 2 无实数解\n⇒ 解得 m = 1 ✓\n（最易遗漏的分支！）");
        DrawInfoBox(dc, s, 26.0f + bw + 16.0f, by, bw, bh, red,
            "② 无解分支 B：产生增根",
            "m - 1 ≠ 0 时 x = 2/(m-1)\n命中分母禁区 x - 1 = 0\n令 x = 1 代入 (m-1)·1 = 2\n⇒ 解得 m = 3 ✓\n综合无解：m = 1 或 3！");
        DrawInfoBox(dc, s, 26.0f + 2.0f * (bw + 16.0f), by, bw, bh, teal,
            "③ 变式：解为正数（必挖洞）",
            "条件1：x = 2/(m-1) > 0\n⇒ m > 1\n条件2：不为增根 x ≠ 1\n⇒ m ≠ 3\n最终：m > 1 且 m ≠ 3 ✓");
        float target = s.CaseIndex == 0 ? 1.0f : 3.0f;
        s.ParameterAxis(dc, 38.0f, by + bh + 34.0f, w - 76.0f, target - 0.9f, target + 0.9f, target, "m",
            s.CaseIndex == 0 ? "m = 1 时一次项消失" : "m = 3 时 x = 1 是增根");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 9, s.CurrentStage, "无解 = 整式无解(m=1) ∪ 增根(m=3) · 正数解 m>1 且 m≠3", !s.CounterExampleOn, "双分支完备 ✓");
    }

    // MODEL-M12 (G8B): 反比例 |k| 面积不变量 + 平行线等积转化 S△ABC = S△ABO = |k|/2
    private static void RenderM12(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        float ox = w * 0.42f; float oy = topY + panelH * 0.72f; float u = 26.0f;

        s.DrawBackdrop(dc, w, h, "MODEL-M12 · 反比例 |k|/2 面积不变量与 AB ∥ y 轴等积滑移（S△ABC = 3）");
        dc.DrawLine(34.0f, oy, w * 0.50f, oy, ink, 1.8f);
        dc.DrawLine(ox, topY + 14.0f, ox, topY + panelH - 10.0f, ink, 1.8f);
        // Hyperbola y = -6/x in Q2
        int i = 0;
        while (i < 16)
        {
            float x0 = -4.5f + 3.4f * ((float)i / 16.0f);
            float x1 = -4.5f + 3.4f * ((float)(i + 1) / 16.0f);
            dc.DrawLine(ox + x0 * u, oy - (-6.0f / x0) * u * 0.75f, ox + x1 * u, oy - (-6.0f / x1) * u * 0.75f, cyan, 2.4f);
            i = i + 1;
        }
        // Point A(-2, 3), B(-2, 0), sliding point C on y-axis
        float ax = ox - 2.0f * u; float ay = oy - 3.0f * u * 0.75f;
        float cyPos = oy - (0.5f + s.PoseParam * 1.4f + 2.5f * s.Sweep()) * u * 0.75f;
        dc.DrawLine(ax, ay, ax, oy, teal, 2.8f);
        dc.DrawLine(ax, ay, ox, oy, amber, 1.8f);
        dc.DrawLine(ax, ay, ox, cyPos, teal, 2.2f);
        dc.DrawLine(ax, oy, ox, cyPos, teal, 2.2f);
        dc.FillEllipse(ax, ay, 5.0f, 5.0f, cyan);
        dc.FillEllipse(ax, oy, 4.5f, 4.5f, teal);
        dc.FillEllipse(ox, cyPos, 5.0f, 5.0f, amber);
        FormulaDraw.Text(dc, "A(-2,3)", ax - 54.0f, ay - 16.0f, 58.0f, 16.0f, "Consolas", 10.5f, cyan);
        FormulaDraw.Text(dc, "B", ax - 14.0f, oy + 6.0f, 18.0f, 16.0f, "Consolas", 10.8f, teal);
        FormulaDraw.Text(dc, "C(动点)", ox + 6.0f, cyPos - 8.0f, 58.0f, 16.0f, "Droid Sans Fallback", 10.5f, amber);

        DrawInfoBox(dc, s, w * 0.54f, topY + 8.0f, w * 0.43f, panelH - 16.0f, s.CounterExampleOn ? red : teal,
            "|k| 面积锁 + 等积转化",
            "1. S△OAB = |k|/2 = 3 ⇒ |k| = 6\n2. 二象限符号锁：k < 0 ⇒ y = -6/x\n3. AB ⊥ x 轴 ⇒ AB ∥ y 轴\n4. C 在 y 轴滑动同底等高：\n   S△ABC = S△ABO = |k|/2 = 3 ✓");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 10, s.CurrentStage, "S△=|k|/2=3 · 二象限 k=-6 · AB∥y轴 ⇒ S△ABC=3", !s.CounterExampleOn, "等积转化 ✓");
    }

    // MODEL-M13 (G8B): 一次与反比例交点四区间不等式 + 拆 y 轴求 S△AOB = 5/2
    private static void RenderM13(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF68707A");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;
        float ox = w * 0.27f; float oy = topY + panelH * 0.52f; float u = 20.0f;

        s.DrawBackdrop(dc, w, h, "MODEL-M13 · 交点四区间不等式（x<-2 或 0<x<3）与拆轴求 S△AOB = 5/2");
        dc.DrawLine(28.0f, oy, w * 0.51f, oy, ink, 1.8f);
        dc.DrawLine(ox, topY + 12.0f, ox, topY + panelH - 10.0f, red, 2.2f);
        int i = 0;
        while (i < 16)
        {
            float x0 = -4.2f + 3.0f * ((float)i / 16.0f); float x1 = -4.2f + 3.0f * ((float)(i + 1) / 16.0f);
            dc.DrawLine(ox + x0 * u, oy - (-6.0f / x0) * u * 0.62f, ox + x1 * u, oy - (-6.0f / x1) * u * 0.62f, cyan, 2.2f);
            float p0 = 1.2f + 3.0f * ((float)i / 16.0f); float p1 = 1.2f + 3.0f * ((float)(i + 1) / 16.0f);
            dc.DrawLine(ox + p0 * u, oy - (-6.0f / p0) * u * 0.62f, ox + p1 * u, oy - (-6.0f / p1) * u * 0.62f, cyan, 2.2f);
            i = i + 1;
        }
        float ax = ox - 2.0f * u; float ay = oy - 3.0f * u * 0.62f;
        float bx = ox + 3.0f * u; float by = oy + 2.0f * u * 0.62f;
        float dy = oy - 1.0f * u * 0.62f; // D(0, 1)
        float testX = (s.CaseIndex == 0 ? -4.2f : 1.2f) + 3.0f * s.Sweep();
        float testY = oy - (1.0f - testX) * u * 0.62f;
        float inverseY = oy + 6.0f / testX * u * 0.62f;
        dc.DrawLine(ox + testX * u, testY, ox + testX * u, inverseY, testY < inverseY ? teal : red, 3.0f);
        dc.DrawLine(ox - 3.8f * u, oy - 4.8f * u * 0.62f, ox + 4.2f * u, oy + 3.2f * u * 0.62f, amber, 2.4f);
        // Triangle AOB highlighted
        dc.DrawLine(ox, oy, ax, ay, teal, 2.2f);
        dc.DrawLine(ox, oy, bx, by, teal, 2.2f);
        dc.DrawLine(ax, topY + 14.0f, ax, topY + panelH - 12.0f, muted, 1.2f);
        dc.DrawLine(bx, topY + 14.0f, bx, topY + panelH - 12.0f, muted, 1.2f);
        // Solution rays for y1 > y2: x < -2 and (0, 3)
        dc.DrawLine(28.0f, oy, ax, oy, teal, 4.0f);
        dc.DrawLine(ox + 2.0f, oy, bx, oy, teal, 4.0f);
        dc.FillEllipse(ax, ay, 4.5f, 4.5f, teal); dc.FillEllipse(bx, by, 4.5f, 4.5f, amber); dc.FillEllipse(ox, dy, 4.5f, 4.5f, ink);
        FormulaDraw.Text(dc, "A(-2,3)", ax - 54.0f, ay - 14.0f, 58.0f, 16.0f, "Consolas", 10.2f, teal);
        FormulaDraw.Text(dc, "D(0,1)", ox + 6.0f, dy - 16.0f, 52.0f, 16.0f, "Consolas", 10.2f, ink);
        FormulaDraw.Text(dc, "B(3,-2)", bx + 6.0f, by - 4.0f, 58.0f, 16.0f, "Consolas", 10.2f, amber);

        DrawInfoBox(dc, s, w * 0.54f, topY + 8.0f, w * 0.43f, panelH - 16.0f, s.CounterExampleOn ? red : teal,
            "三竖线四区间 + 拆轴面积",
            "• 竖线：x=-2, x=0(必画!), x=3\n• 代点验 y1 > y2 (-x+1 > -6/x)：\n  x=-3(4>2 ✓), x=-1(2<6 ✘), x=1(0>-6 ✓)\n  ⇒ x < -2 或 0 < x < 3！\n• S△AOB = ½·OD·(|x_A|+|x_B|) = ½×1×5 = 5/2 ✓");
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 10, s.CurrentStage, "y1>y2: x<-2 或 0<x<3 · 拆 y 轴 S△AOB = 5/2", !s.CounterExampleOn, "四区间+面积 ✓");
    }

    // MODEL-M14 (G8B): 含参二次根式隐含符号 (-√(-a)) + 移项平方整体降次 (=4)
    private static void RenderM14(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FFD47E1E");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        float topY = s.CounterExampleOn ? 76.0f : 50.0f;
        float panelH = h - topY - 54.0f;

        s.DrawBackdrop(dc, w, h, "MODEL-M14 · 隐含符号保号化简（-√(-a)）与移项平方整体降次（= 4）");
        float cw = (w - 64.0f) * 0.48f; float by = topY + 10.0f; float bh = panelH - 54.0f;
        DrawInfoBox(dc, s, 24.0f, by, cw, bh, s.CounterExampleOn ? red : amber,
            "子关①：隐含负号保号化简",
            s.CounterExampleOn
                ? "✘ 致命错法：直接移入写成 √(-a)\n代 a = -4 验算：\n原式 = (-4)·√(1/4) = -2\n错解 = √4 = +2（正负号矛盾！）"
                : "1. 由 -1/a > 0 反推隐含 a < 0\n2. 留负号在外：a = -√((-a)²)\n3. 移入合并：-√((-a)²·(-1/a)) = -√(-a)\n4. 代 a=-4 验算：左=-2, 右=-2 ✓");
        DrawInfoBox(dc, s, 24.0f + cw + 16.0f, by, cw, bh, teal,
            "子关②：共轭有理化 + 移项平方降次",
            "已知 x = 1/(√3-√2)，求 x² - 2√3x + 5：\n1. 有理化：x = √3 + √2\n2. 移项消根：x - √3 = √2\n3. 两边平方：x² - 2√3x + 3 = 2 ⇒ -1\n4. 整体代入：-1 + 5 = 4 ✓（零硬算！）");
        float v = 9.0f - 8.0f * s.Sweep();
        s.ParameterAxis(dc, 36.0f, by + bh + 34.0f, w - 80.0f, -9.0f, -1.0f, -4.0f, "a",
            (s.CaseIndex == 0 ? "原式 = " : "漏负号的错解 = ") + MathCoreClient.Fmt2((s.CaseIndex == 0 ? -1.0f : 1.0f) * Math.Sqrtf(v)));
        StepReasoningPanel.Render(dc, 14.0f, h - 46.0f, w - 28.0f, 34.0f, 11, s.CurrentStage, "a<0 留负号得 -√(-a) · 移项平方整体代换得 4", !s.CounterExampleOn, "根式压轴 ✓");
    }
}
