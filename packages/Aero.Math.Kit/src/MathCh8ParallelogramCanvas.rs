module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// G8B Chapter 8 (中心对称图形——平行四边形, Stage 8) 精确几何 + 2D 旋转 vs 3D 掀页升级版
// 8.1 精确 Rt△ABC 连续旋转 · 8.2 中心对称 2D 旋转 vs 轴对称 3D 掀页 · 8.3 圆规摆腰反例 · 8.4★ 四边形演化族谱 · 8.5 动态中位线
public class MathCh8ParallelogramRenderer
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

        if (s.SubMode == 0)
        {
            // 8.1 EXACT Rt△ABC (∠ACB=90°, ∠BAC=35°), continuous rotation 0°→60°!
            s.DrawBackdrop(dc, w, h, "8.1 图形的旋转 · 精确 Rt△ABC 连续旋转与对应边夹角 ∠BAD=60°");
            float ox = 148.0f; float oy = topY + panelH - 32.0f;
            float hyp = 132.0f; // AB = 132
            float deg35 = 0.610865f;
            // Base AB along +x; C at ∠BAC=35° with |AC|=hyp*cos(35°)=108.1 => ∠ACB = 90.00° EXACT!
            float bx = ox + hyp; float by = oy;
            float ac = hyp * Math.Cosf(deg35);
            float cx = ox + ac * Math.Cosf(deg35); float cy = oy - ac * Math.Sinf(deg35);

            MathGeomGfx.DrawTri(dc, ox, oy, bx, by, cx, cy, ParseUtil.ParseColor("#161D9CB5"), cyan, 2.3f);
            MathGeomGfx.DrawRightAngleMark(dc, cx, cy, ox - cx, oy - cy, bx - cx, by - cy, 9.0f, cyan);

            // Continuous CCW rotation angle theta = pose * 60° (default show 60° if pose == 0 and !HasCustomDrag)
            float rotDeg = (s.HasCustomDrag || pose > 0.01f) ? (pose * 60.0f) : 60.0f;
            float rot = rotDeg * 0.017453f;
            float ca = Math.Cosf(rot); float sa = Math.Sinf(rot);
            float dx = ox + hyp * ca; float dy = oy - hyp * sa;
            float ex = ox + (cx - ox) * ca + (cy - oy) * sa;
            float ey = oy - (cx - ox) * sa + (cy - oy) * ca;

            // Concentric rotation arc from B -> D
            MathGeomGfx.DrawAngleArc(dc, ox, oy, hyp * 0.55f, -rot, 0.0f, teal, 1.8f, "θ=" + (int)(rotDeg + 0.5f) + "°");
            MathGeomGfx.DrawAngleArc(dc, ox, oy, hyp * 0.34f, -deg35, 0.0f, amber, 1.5f, "35°");
            MathGeomGfx.DrawTri(dc, ox, oy, dx, dy, ex, ey, ParseUtil.ParseColor("#1C2AC784"), teal, 2.4f);
            MathGeomGfx.DrawRightAngleMark(dc, ex, ey, ox - ex, oy - ey, dx - ex, dy - ey, 9.0f, teal);
            MathGeomGfx.DrawEndpointDot(dc, ox, oy, 4.8f, amber, true);
            dc.DrawText("A", ox - 14.0f, oy + 4.0f, 14.0f, 14.0f, "Consolas", 10.5f, amber);
            dc.DrawText("B", bx + 4.0f, by + 2.0f, 14.0f, 14.0f, "Consolas", 10.5f, cyan);
            dc.DrawText("C", cx + 4.0f, cy - 12.0f, 14.0f, 14.0f, "Consolas", 10.5f, cyan);
            dc.DrawText("D", dx + 4.0f, dy - 12.0f, 14.0f, 14.0f, "Consolas", 10.5f, teal);
            dc.DrawText("E", ex - 12.0f, ey - 14.0f, 14.0f, 14.0f, "Consolas", 10.5f, teal);

            MathGeomGfx.DrawMiniCard(dc, w * 0.55f, topY + 8.0f, w * 0.41f, panelH - 16.0f, s.CounterExampleOn ? red : teal,
                "精确直角旋转角识别",
                "• ∠ACB = 90°（严格直角标）\n• ∠BAC = 35°，旋转角 θ = " + (int)(rotDeg + 0.5f) + "°\n• AB 旋至 AD ⇒ 旋转角 = ∠BAD = 60°\n• ✘ 缝隙 ∠CAD = 25° 绝非旋转角！");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 8, s.CurrentStage, "旋转角 = 对应边夹角 ∠BAD = 60°（拖动滑块看同心弧）", !s.CounterExampleOn, "θ=" + (int)(rotDeg + 0.5f) + "° ✓");
            return;
        }

        if (s.SubMode == 1)
        {
            // 8.2 FLAGSHIP COMPARISON: 2D Central Symmetry (180° planar spin) vs 3D Axial Symmetry (180° out-of-plane flip)!
            bool isAxial3D = s.CaseIndex == 1;
            bool isEquiTri = s.CounterExampleOn;
            s.DrawBackdrop(dc, w, h, isAxial3D
                ? "8.2 轴对称 3D 立体掀页翻转 (0°→180°) · 对照中心对称"
                : "8.2 中心对称 2D 平面旋转 (0°→180°) · 对照轴对称");
            float ang = pose * 3.141593f;
            float cx = w * 0.30f; float cy = topY + panelH * 0.52f;
            if (!isAxial3D)
            {
                // 2D Planar Rotation around center O
                float[] bx = new float[4]; float[] by = new float[4]; int n = isEquiTri ? 3 : 4;
                if (isEquiTri) { bx[0] = -64.0f; by[0] = 44.0f; bx[1] = 64.0f; by[1] = 44.0f; bx[2] = 0.0f; by[2] = -64.0f; }
                else { bx[0] = -78.0f; by[0] = 36.0f; bx[1] = 44.0f; by[1] = 36.0f; bx[2] = 78.0f; by[2] = -36.0f; bx[3] = -44.0f; by[3] = -36.0f; }
                float[] ox = new float[4]; float[] oy = new float[4];
                float[] rx = new float[4]; float[] ry = new float[4];
                float ca = Math.Cosf(ang); float sa = Math.Sinf(ang);
                int i = 0;
                while (i < n)
                {
                    ox[i] = cx + bx[i]; oy[i] = cy + by[i];
                    rx[i] = cx + bx[i] * ca - by[i] * sa; ry[i] = cy + bx[i] * sa + by[i] * ca;
                    i = i + 1;
                }
                MathGeomGfx.DrawPoly(dc, ox, oy, n, ParseUtil.ParseColor("#18394048"), muted, 1.3f);
                bool ok = !isEquiTri;
                MathGeomGfx.DrawPoly(dc, rx, ry, n, ok ? ParseUtil.ParseColor("#302AC784") : ParseUtil.ParseColor("#30C8745B"), ok ? teal : red, 2.3f);
                MathGeomGfx.DrawEndpointDot(dc, cx, cy, 4.5f, amber, true);
                dc.DrawText("平面旋转 " + (int)(pose * 180.0f + 0.5f) + "°", cx - 50.0f, cy + 72.0f, 108.0f, 15.0f, "Droid Sans Fallback", 10.2f, ok ? teal : red, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else
            {
                // 3D Axial Flip around vertical symmetry axis
                float[] px = new float[4]; float[] py = new float[4]; int n = isEquiTri ? 3 : 4;
                if (isEquiTri) { px[0] = -0.9f; py[0] = -0.65f; px[1] = 0.9f; py[1] = -0.65f; px[2] = 0.0f; py[2] = 0.9f; }
                else { px[0] = -1.0f; py[0] = -0.5f; px[1] = 0.6f; py[1] = -0.5f; px[2] = 1.0f; py[2] = 0.5f; px[3] = -0.6f; py[3] = 0.5f; }
                Math3DWireframe.DrawMirrorFlip3D(dc, px, py, n, cx, cy, 80.0f, s.OrbitYaw, s.OrbitPitch, 0.0f, -1.25f, 0.0f, 1.25f, pose, true);
                Math3DWireframe.DrawOrbitHint(dc, 16.0f, topY + panelH - 12.0f, w * 0.52f);
            }
            MathGeomGfx.DrawMiniCard(dc, w * 0.57f, topY + 8.0f, w * 0.39f, panelH - 16.0f, teal,
                isEquiTri ? "当前：等边三角形（仅轴对称）" : "当前：平行四边形（仅中心对称）",
                "• 中心对称(构型①)：贴平面内转 180° 重合\n  平行四边形 ✓   等边三角形 ✘\n• 轴对称(构型②)：沿轴 3D 掀页 180° 重合\n  等边三角形 ✓   一般平行四边形 ✘\n• 双料皆是：矩形、菱形、正方形、圆！\n（开「反例」切换等边三角形对照）");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 8, s.CurrentStage, "中心对称 = 2D 转 180° · 轴对称 = 3D 掀页 180°", true, isAxial3D ? "3D 轴对称掀页" : "2D 中心旋转");
            return;
        }

        if (s.SubMode == 2)
        {
            // 8.3 Fixed-radius compass arc swinging leg BC around C between Parallelogram & Isosceles Trapezoid!
            s.DrawBackdrop(dc, w, h, "8.3 平行四边形判定 · 等半径圆规摆腰反例（证伪“一组平行另一组相等”）");
            float bx = 58.0f; float by = topY + panelH - 34.0f; float topYLine = topY + 46.0f;
            float baseLen = 190.0f;
            float legH = by - topYLine;
            float dxShift = 38.0f; // AD goes from (bx, by) to (bx+dxShift, topYLine)
            float legR = Math.Sqrtf(dxShift * dxShift + legH * legH);
            float cx0 = bx + baseLen; // C bottom right
            // Two intersections on top line y=topYLine: x = cx0 ± dxShift!
            float bPara = cx0 + dxShift;  // parallelogram vertex
            float bTrap = cx0 - dxShift;  // isosceles trapezoid vertex
            float curTopX = bPara + (bTrap - bPara) * (s.CounterExampleOn ? 1.0f : (1.0f - MathGeomGfx.DragT(s, bTrap, bPara, 1.0f - pose)));
            bool isTrap = curTopX < cx0;

            MathGeomGfx.DrawAngleArc(dc, cx0, by, legR, -2.15f, -0.98f, ParseUtil.ParseColor("#66B54D35"), 1.3f, "");
            dc.DrawLine(bx, by, cx0, by, cyan, 2.6f); // CD
            dc.DrawLine(bx, by, bx + dxShift, topYLine, amber, 2.5f); // AD
            dc.DrawLine(bx + dxShift, topYLine, curTopX, topYLine, cyan, 2.5f); // AB ∥ CD
            dc.DrawLine(cx0, by, curTopX, topYLine, isTrap ? red : teal, 2.8f); // swinging BC
            MathGeomGfx.DrawTickMarks(dc, bx, by, bx + dxShift, topYLine, 1, amber);
            MathGeomGfx.DrawTickMarks(dc, cx0, by, curTopX, topYLine, 1, isTrap ? red : teal);
            dc.DrawText("A", bx + dxShift - 12.0f, topYLine - 16.0f, 14.0f, 14.0f, "Consolas", 10.2f, ink);
            dc.DrawText("B", curTopX + 4.0f, topYLine - 16.0f, 14.0f, 14.0f, "Consolas", 10.2f, isTrap ? red : teal);
            dc.DrawText("C", cx0 + 4.0f, by + 3.0f, 14.0f, 14.0f, "Consolas", 10.2f, ink);
            dc.DrawText("D", bx - 12.0f, by + 3.0f, 14.0f, 14.0f, "Consolas", 10.2f, ink);
            MathGeomGfx.DrawMiniCard(dc, w * 0.55f, topY + 8.0f, w * 0.41f, panelH - 16.0f, isTrap ? red : teal,
                isTrap ? "✘ 摆成等腰梯形（反例！）" : "✓ 平行四边形（同一组对边）",
                "• 保持 AD = BC = 等半径圆弧\n• 拖动滑块将腰 BC 向左摆过圆弧\n• 一组平行(AB∥CD)另一组相等(AD=BC)\n  会产出等腰梯形，不能判平行四边形！\n• 必须是同一组对边平行且相等！");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 8, s.CurrentStage, "一组对边平行且相等须为同一组 · 等腰梯形为经典反例", !isTrap, isTrap ? "等腰梯形反例" : "平行四边形 ✓");
            return;
        }

        if (s.SubMode == 3)
        {
            // 8.4 ★ Hard Gate: Special Quadrilateral Morphing Lattice + non-spoiler Counterexamples!
            bool showCounter = s.CounterExampleOn;
            s.DrawBackdrop(dc, w, h, showCounter
                ? "8.4 ★ 特殊平行四边形 · 筝形/等腰梯形反例证伪（必先证平行四边形！）"
                : "8.4 ★ 矩形、菱形、正方形 · 交互式四边形演化族谱");
            if (showCounter)
            {
                float cw = (w - 64.0f) * 0.48f; float lx = 24.0f; float rx = lx + cw + 16.0f; float cy = topY + panelH * 0.52f;
                MathGeomGfx.DrawMiniCard(dc, lx, topY + 6.0f, cw, panelH - 12.0f, red, "反例①：筝形（对角线垂直 ≠ 菱形）", "");
                float kx = lx + cw * 0.5f; float ky = cy - 10.0f;
                MathGeomGfx.DrawQuad(dc, kx, ky - 36.0f, kx + 52.0f, ky, kx, ky + 68.0f, kx - 52.0f, ky, ParseUtil.ParseColor("#20C8745B"), red, 2.3f);
                dc.DrawLine(kx, ky - 36.0f, kx, ky + 68.0f, amber, 1.6f);
                dc.DrawLine(kx - 52.0f, ky, kx + 52.0f, ky, amber, 1.6f);
                MathGeomGfx.DrawRightAngleMark(dc, kx, ky, 1.0f, 0.0f, 0.0f, 1.0f, 8.0f, amber);
                dc.DrawText("垂直但未互相平分!", kx - 56.0f, topY + panelH - 26.0f, 118.0f, 14.0f, "Droid Sans Fallback", 9.8f, red, HorizontalAlignment.Center, VerticalAlignment.Top);

                MathGeomGfx.DrawMiniCard(dc, rx, topY + 6.0f, cw, panelH - 12.0f, amber, "反例②：等腰梯形（对角线相等 ≠ 矩形）", "");
                float tx = rx + cw * 0.5f; float tt = cy - 36.0f; float tb = cy + 44.0f;
                MathGeomGfx.DrawQuad(dc, tx - 40.0f, tt, tx + 40.0f, tt, tx + 74.0f, tb, tx - 74.0f, tb, ParseUtil.ParseColor("#20F2993A"), cyan, 2.3f);
                dc.DrawLine(tx - 40.0f, tt, tx + 74.0f, tb, teal, 1.6f);
                dc.DrawLine(tx + 40.0f, tt, tx - 74.0f, tb, teal, 1.6f);
                dc.DrawText("相等但不是平行四边形!", tx - 64.0f, topY + panelH - 26.0f, 134.0f, 14.0f, "Droid Sans Fallback", 9.8f, amber, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else
            {
                // Morphing parallelogram -> rectangle / rhombus -> square driven by pose!
                float morph = pose; // 0=parallelogram, 0.5=rectangle or rhombus, 1=square
                float cx0 = w * 0.28f; float cy0 = topY + panelH * 0.50f;
                float shear = (1.0f - morph) * 44.0f;
                float hw = 78.0f - (s.CaseIndex == 1 ? morph * 18.0f : 0.0f);
                float hh = 46.0f + (s.CaseIndex == 1 ? morph * 14.0f : morph * 10.0f);
                MathGeomGfx.DrawQuad(dc, cx0 - hw + shear, cy0 - hh, cx0 + hw + shear, cy0 - hh,
                                         cx0 + hw - shear, cy0 + hh, cx0 - hw - shear, cy0 + hh,
                                         ParseUtil.ParseColor("#221D9CB5"), teal, 2.5f);
                MathPaperTheme.DrawDashedLine(dc, cx0 - hw + shear, cy0 - hh, cx0 + hw - shear, cy0 + hh, amber, 1.5f, 5.0f);
                MathPaperTheme.DrawDashedLine(dc, cx0 + hw + shear, cy0 - hh, cx0 - hw - shear, cy0 + hh, amber, 1.5f, 5.0f);
                string stageName = morph < 0.25f ? "一般平行四边形" : (morph < 0.85f ? (s.CaseIndex == 1 ? "菱形（邻边相等/对角线垂直）" : "矩形（直角/对角线相等）") : "正方形（全能终极形态）");
                MathGeomGfx.DrawMiniCard(dc, w * 0.56f, topY + 8.0f, w * 0.40f, panelH - 16.0f, teal,
                    stageName,
                    "演化路线（先证平行四边形！）：\n• +一角90° 或 对角线相等 → 矩形\n• +邻边相等 或 对角线垂直 → 菱形\n• 双重条件叠加 → 正方形\n（开「反例」揭秘筝形与等腰梯形陷阱！）");
            }
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 8, s.CurrentStage, "先证平行四边形（对角线互相平分）再加垂直/相等", !showCounter, showCounter ? "双反例证伪 ✓" : "演化族谱");
            return;
        }

        // 8.5 Triangle Midline with draggable apex A & Case 1 Midpoint Quad morphing!
        s.DrawBackdrop(dc, w, h, s.CaseIndex == 1
            ? "8.5 中点四边形 · 跟随原四边形对角线关系秒变矩/菱/正"
            : "8.5 三角形的中位线 · 拖动顶点验证 DE ∥ BC 且 DE = ½BC");
        if (s.CaseIndex == 1)
        {
            float cx0 = w * 0.27f; float cy0 = topY + panelH * 0.52f;
            bool isPerp = pose < 0.5f;
            float ax = cx0 - 20.0f; float ay = cy0 - 68.0f;
            float bx = cx0 - 82.0f; float by = cy0 + 8.0f;
            float cx1 = cx0 + 18.0f; float cy1 = cy0 + 66.0f;
            float dx = cx0 + 86.0f; float dy = cy0 - 12.0f;
            if (!isPerp) { ay = cy0 - 64.0f; by = cy0 + 10.0f; cy1 = cy0 + 64.0f; dy = cy0 - 10.0f; ax = cx0 - 62.0f; dx = cx0 + 62.0f; bx = cx0 - 62.0f; cx1 = cx0 + 62.0f; }
            MathGeomGfx.DrawQuad(dc, ax, ay, bx, by, cx1, cy1, dx, dy, ParseUtil.ParseColor("#12394048"), muted, 1.5f);
            MathPaperTheme.DrawDashedLine(dc, ax, ay, cx1, cy1, amber, 1.5f, 5.0f);
            MathPaperTheme.DrawDashedLine(dc, bx, by, dx, dy, amber, 1.5f, 5.0f);
            // Midpoints
            MathGeomGfx.DrawQuad(dc, (ax + bx) * 0.5f, (ay + by) * 0.5f, (bx + cx1) * 0.5f, (by + cy1) * 0.5f,
                                     (cx1 + dx) * 0.5f, (cy1 + dy) * 0.5f, (dx + ax) * 0.5f, (dy + ay) * 0.5f,
                                     ParseUtil.ParseColor("#2E2AC784"), teal, 2.4f);
            MathGeomGfx.DrawMiniCard(dc, w * 0.55f, topY + 8.0f, w * 0.41f, panelH - 16.0f, teal,
                isPerp ? "原对角线近似垂直 → 中点矩形" : "原对角线相等 → 中点菱形",
                "• 任意四边形 → 平行四边形\n• 原对角线相等 → 菱形\n• 原对角线垂直 → 矩形\n• 垂直且相等 → 正方形\n• 周长恒等于 AC + BD");
        }
        else
        {
            float ox5 = 68.0f; float by5 = topY + panelH - 34.0f; float cx5 = 296.0f;
            float ax5 = 90.0f + MathGeomGfx.DragT(s, 90.0f, 280.0f, pose) * 190.0f; float ay5 = topY + 26.0f;
            MathGeomGfx.DrawTri(dc, ox5, by5, cx5, by5, ax5, ay5, ParseUtil.ParseColor("#161D9CB5"), cyan, 2.2f);
            float dx5 = (ox5 + ax5) * 0.5f; float dy5 = (by5 + ay5) * 0.5f;
            float ex5 = (cx5 + ax5) * 0.5f; float ey5 = (by5 + ay5) * 0.5f;
            dc.DrawLine(dx5, dy5, ex5, ey5, teal, 3.0f);
            MathGeomGfx.DrawEndpointDot(dc, dx5, dy5, 4.5f, amber, true);
            MathGeomGfx.DrawEndpointDot(dc, ex5, ey5, 4.5f, amber, true);
            dc.DrawText("A", ax5 - 4.0f, ay5 - 16.0f, 14.0f, 14.0f, "Consolas", 10.2f, ink);
            dc.DrawText("B", ox5 - 12.0f, by5 + 4.0f, 14.0f, 14.0f, "Consolas", 10.2f, ink);
            dc.DrawText("C", cx5 + 4.0f, by5 + 4.0f, 14.0f, 14.0f, "Consolas", 10.2f, ink);
            dc.DrawText("D", dx5 - 14.0f, dy5 - 6.0f, 14.0f, 14.0f, "Consolas", 10.2f, amber);
            dc.DrawText("E", ex5 + 5.0f, ey5 - 6.0f, 14.0f, 14.0f, "Consolas", 10.2f, amber);
            dc.DrawText("DE = ½BC = 5 (恒定)", (dx5 + ex5) * 0.5f - 54.0f, dy5 - 18.0f, 120.0f, 14.0f, "Droid Sans Fallback", 9.8f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);
            MathGeomGfx.DrawMiniCard(dc, w * 0.55f, topY + 8.0f, w * 0.41f, panelH - 16.0f, teal,
                "三角形中位线不变量",
                "• 拖动滑块横移顶点 A\n• D、E 始终平分 AB、AC\n• 无论形状怎么变：DE ∥ BC 且 DE = ½BC = 5\n（切「构型②」看中点四边形）");
        }
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 8, s.CurrentStage, "中位线 DE ∥ BC 且 DE=½BC · 中点四边形看原对角线", true, "中位线 ✓");
    }
}
