module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 3 (勾股定理, Stage 3) 赵爽弦图 + 等比逆定理 + 3D 翻折与圆柱展开升级版
// SubMode: 0=3.1★(动态赵爽弦图 & 3,4双构型), 1=3.2(严格等比 3-4-5+5-12-13), 2=3.3(3D纸片翻折 & 3D圆柱展开)
public class MathCh3PythagorasRenderer
{
    public static void Render(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = MathPaperTheme.TealDark();
        uint teal = MathPaperTheme.Emerald();
        uint amber = MathPaperTheme.Amber();
        uint red = MathPaperTheme.CoralText();
        uint ink = MathPaperTheme.Ink();
        uint muted = MathPaperTheme.Muted();

        float pose = Math.Clampf(s.PoseParam, 0.0f, 1.0f);
        float topY = s.CounterExampleOn ? 78.0f : 52.0f;
        float panelH = h - topY - 56.0f;

        if (s.SubMode == 0)
        {
            // 3.1 ★ Hard Gate: Case 0 = Interactive Zhao Shuang Square; Case 1 = 3,4 -> 5 vs √7
            s.DrawBackdrop(dc, w, h, "3.1 ★ 勾股定理 · 动态赵爽弦图面积证与未定斜边双构型（5 或 √7）");
            if (s.CaseIndex == 0)
            {
                // Morph between c² frame (pose=0) and shifted 2 rectangles / a²+b² view (pose=1)
                float su = Math.Minf(panelH - 36.0f, 156.0f) / 7.0f;
                float sx0 = w * 0.25f - 3.5f * su;
                float sy0 = topY + (panelH - 7.0f * su) * 0.5f;
                float sa = 3.0f * su; float sb = 4.0f * su; float ss = 7.0f * su;
                float shift = MathGeomGfx.DragT(s, sx0, sx0 + ss, pose);
                uint tFill = ParseUtil.ParseColor("#261D9CB5");
                uint tFill2 = ParseUtil.ParseColor("#26F2993A");
                // Exact Zhao Shuang inside (b+a)x(b+a) square comparison scaled to side
                dc.FillRect(sx0, sy0, ss, ss, ParseUtil.ParseColor("#0E2C261F"));
                dc.StrokeRect(sx0, sy0, ss, ss, ink, 1.6f);
                if (shift < 0.5f)
                {
                    // Pose 0: Inner tilted square c² = 25!
                    MathGeomGfx.DrawQuad(dc, sx0 + sa, sy0, sx0 + ss, sy0 + sa, sx0 + sb, sy0 + ss, sx0, sy0 + sb,
                        ParseUtil.ParseColor("#282AC784"), teal, 2.2f);
                    MathGeomGfx.DrawTri(dc, sx0, sy0, sx0 + sa, sy0, sx0, sy0 + sb, tFill, cyan, 1.4f);
                    MathGeomGfx.DrawTri(dc, sx0 + sa, sy0, sx0 + ss, sy0, sx0 + ss, sy0 + sa, tFill2, amber, 1.4f);
                    MathGeomGfx.DrawTri(dc, sx0 + ss, sy0 + sa, sx0 + ss, sy0 + ss, sx0 + sb, sy0 + ss, tFill, cyan, 1.4f);
                    MathGeomGfx.DrawTri(dc, sx0, sy0 + sb, sx0 + sb, sy0 + ss, sx0, sy0 + ss, tFill2, amber, 1.4f);
                    dc.DrawText("c² = 25", sx0 + 2.0f * su, sy0 + 3.0f * su, 3.0f * su, 20.0f, "Consolas", 12.0f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);
                }
                else
                {
                    // Pose 1: Rearranged into a² = 9 + b² = 16!
                    dc.FillRect(sx0, sy0, sa, sa, ParseUtil.ParseColor("#361D9CB5"));
                    dc.StrokeRect(sx0, sy0, sa, sa, cyan, 2.0f);
                    dc.FillRect(sx0 + sa, sy0 + sa, sb, sb, ParseUtil.ParseColor("#36F2993A"));
                    dc.StrokeRect(sx0 + sa, sy0 + sa, sb, sb, amber, 2.0f);
                    dc.DrawLine(sx0 + sa, sy0, sx0 + ss, sy0 + sa, ink, 1.4f);
                    dc.DrawLine(sx0, sy0 + sa, sx0 + sa, sy0 + ss, ink, 1.4f);
                    dc.DrawText("a²=9", sx0, sy0 + sa * 0.4f, sa, 18.0f, "Consolas", 11.2f, cyan, HorizontalAlignment.Center, VerticalAlignment.Top);
                    dc.DrawText("b²=16", sx0 + sa, sy0 + sa + sb * 0.4f, sb, 18.0f, "Consolas", 11.2f, amber, HorizontalAlignment.Center, VerticalAlignment.Top);
                }
                MathGeomGfx.DrawMiniCard(dc, w * 0.52f, topY + 10.0f, w * 0.44f, panelH - 20.0f, shift < 0.5f ? teal : amber,
                    "赵爽弦图 · 等积重组证明",
                    "外正方形边长 (a+b) = 7，面积 = 49\n扣除 4 个全等直角三角形 (4×½×3×4 = 24)：\n• 滑块左侧 (0%)：剩余倾斜大正方形 c² = 25\n• 滑块右侧 (100%)：平移重组为 a² + b² = 9 + 16\n⇒ 严格证得 a² + b² = c²！\n（切「构型②」验未定斜边 3,4 ⇒ 5 或 √7）");
                StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 3, s.CurrentStage, "拖动滑块重组 4 个直角三角形 · 见证 c² = a² + b²", shift >= 0.5f, shift >= 0.5f ? "a²+b²=25 ✓" : "c²=25");
                return;
            }

            // Case 1: 3,4 -> 5 vs √7
            bool caseB = pose >= 0.5f;
            float cw = (w - 64.0f) * 0.48f; float lx = 24.0f; float rx = lx + cw + 16.0f; float by = topY + panelH - 36.0f;
            dc.FillRoundedRect(lx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, MathPaperTheme.CardBg());
            dc.StrokeRoundedRect(lx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, !caseB ? cyan : muted, !caseB ? 1.8f : 1.0f);
            float tx = lx + 46.0f;
            MathGeomGfx.DrawTri(dc, tx, by, tx + 128.0f, by, tx, by - 96.0f, ParseUtil.ParseColor("#182AC784"), cyan, 2.5f);
            MathGeomGfx.DrawRightAngleMark(dc, tx, by, 1.0f, 0.0f, 0.0f, -1.0f, 11.0f, amber);
            dc.DrawText("构型①：3、4 为直角边 ⇒ 斜边 = 5", lx + 12.0f, topY + 14.0f, cw - 24.0f, 18.0f, "Droid Sans Fallback", 11.4f, cyan);
            dc.DrawText("3", tx - 14.0f, by - 54.0f, 14.0f, 14.0f, "Consolas", 11.0f, ink);
            dc.DrawText("4", tx + 58.0f, by + 6.0f, 14.0f, 14.0f, "Consolas", 11.0f, ink);
            dc.DrawText("c = 5", tx + 70.0f, by - 64.0f, 48.0f, 15.0f, "Consolas", 11.0f, teal);

            dc.FillRoundedRect(rx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, MathPaperTheme.CardInsetBg());
            dc.StrokeRoundedRect(rx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, caseB ? amber : muted, caseB ? 1.8f : 1.0f);
            float tx2 = rx + 46.0f;
            float l7 = Math.Sqrtf(7.0f) * 32.0f;
            MathGeomGfx.DrawTri(dc, tx2, by, tx2 + l7, by, tx2, by - 96.0f, ParseUtil.ParseColor("#18F2993A"), amber, 2.5f);
            MathGeomGfx.DrawRightAngleMark(dc, tx2, by, 1.0f, 0.0f, 0.0f, -1.0f, 11.0f, amber);
            dc.DrawText("构型②：4 作斜边 ⇒ 直角边 = √7", rx + 12.0f, topY + 14.0f, cw - 24.0f, 18.0f, "Droid Sans Fallback", 11.4f, amber);
            dc.DrawText("3", tx2 - 14.0f, by - 54.0f, 14.0f, 14.0f, "Consolas", 11.0f, ink);
            dc.DrawText("√7", tx2 + l7 * 0.4f, by + 6.0f, 36.0f, 14.0f, "Droid Sans Fallback", 11.0f, amber);
            dc.DrawText("斜边 = 4", tx2 + 44.0f, by - 62.0f, 64.0f, 15.0f, "Droid Sans Fallback", 10.8f, red);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 3, s.CurrentStage, "未指明斜边必须双解 {5, √7}", caseB && !s.CounterExampleOn, caseB ? "双解取证 ✓" : "滑至右侧验√7");
            return;
        }

        if (s.SubMode == 2)
        {
            // 3.3 FLAGSHIP 3D LESSON: Case 0 = 3D Foldable Paper; Case 1 = 3D Cylinder Unwrap!
            s.DrawBackdrop(dc, w, h, s.CaseIndex == 0
                ? "3.3 勾股定理应用 · 3D 矩形纸片翻折（0°→180° 空间掀页扣合）"
                : "3.3 勾股定理应用 · 3D 圆柱侧面平滑展开（螺旋蚁路拉直成斜边）");
            float cx3 = w * 0.31f; float cy3 = topY + panelH * 0.47f;
            if (s.CaseIndex == 0)
            {
                Math3DWireframe.DrawFoldPaper3D(dc, cx3, cy3, 96.0f, s.OrbitYaw, s.OrbitPitch, pose);
                MathGeomGfx.DrawMiniCard(dc, w * 0.57f, topY + 8.0f, w * 0.39f, panelH - 16.0f, teal,
                    "3D 翻折全等 → 方程建模",
                    "• 拖动滑块 0°→180° 立体掀页扣合\n• 拖动左侧画布旋转 3D 视角！\n• 全等搬运：AF = AB = 6, EF = BE = x\n• AC = 10 ⇒ FC = 4, EC = 8 - x\n• Rt△EFC：x² + 4² = (8 - x)² ⇒ x = 3\n（切「构型②」看 3D 圆柱展开！）");
            }
            else
            {
                bool fullTurn = s.CounterExampleOn;
                Math3DWireframe.DrawCylinderUnwrap3D(dc, cx3, cy3, 86.0f, s.OrbitYaw, s.OrbitPitch, pose, fullTurn,
                    fullTurn ? "整圈展开：√(12² + 8²) = 4√13 cm" : "半圈展开：√(6² + 8²) = 10 cm ✓");
                MathGeomGfx.DrawMiniCard(dc, w * 0.57f, topY + 8.0f, w * 0.39f, panelH - 16.0f, amber,
                    fullTurn ? "整圈绕行对比（反例对照）" : "半圈最短路径（经典展开）",
                    "• 拖动滑块 0%→100% 沿母线摊平\n• 圆柱周长 C = 12 cm, 高 h = 8 cm\n• 半圈宽 = C/2 = 6 ⇒ 最短 √(6²+8²) = 10\n• 整圈宽 = C = 12 ⇒ 最短 √(12²+8²) = 4√13\n• 曲线在立体面，展开即变直角三角形斜边！");
            }
            Math3DWireframe.DrawOrbitHint(dc, 16.0f, topY + panelH - 12.0f, w * 0.52f);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 3, s.CurrentStage, "可拖拽画布旋转 3D 视角 · 翻折与展开均转化为 Rt△ 求解", !s.CounterExampleOn, "3D 空间建模 ✓");
            return;
        }

        // SubMode 1: 3.2 Converse EXACT to-scale quadrilateral ABCD (3-4-5 + 5-12-13, ∠B=90°, ∠ACD=90°!)
        s.DrawBackdrop(dc, w, h, "3.2 勾股定理的逆定理 · 严格等比 3-4-5 + 5-12-13 判定四边形");
        float u3 = Math.Minf(14.5f, (panelH - 36.0f) / 13.0f);
        // Local coords: B(0,0), C(4,0), A(0,3), D(11.2, 9.6) -> verify CD=12, AD=13, ∠ACD=90°!
        float ox3 = 72.0f; float oy3 = topY + panelH - 28.0f;
        float bx3 = ox3; float by3 = oy3;
        float cx3_ = ox3 + 4.0f * u3; float cy3_ = oy3;
        float ax3 = ox3; float ay3 = oy3 - 3.0f * u3;
        float dx3 = ox3 + 11.2f * u3; float dy3 = oy3 - 9.6f * u3;

        MathGeomGfx.DrawTri(dc, ax3, ay3, bx3, by3, cx3_, cy3_, ParseUtil.ParseColor("#1E1D9CB5"), cyan, 2.3f);
        MathGeomGfx.DrawRightAngleMark(dc, bx3, by3, 1.0f, 0.0f, 0.0f, -1.0f, 8.0f, cyan);
        if (s.AuxLineReveal || pose >= 0.35f)
        {
            MathGeomGfx.DrawTri(dc, ax3, ay3, cx3_, cy3_, dx3, dy3, ParseUtil.ParseColor("#1E2AC784"), teal, 2.3f);
            dc.DrawLine(ax3, ay3, cx3_, cy3_, amber, 2.6f); // Diagonal AC = 5
            MathGeomGfx.DrawRightAngleMark(dc, cx3_, cy3_, ax3 - cx3_, ay3 - cy3_, dx3 - cx3_, dy3 - cy3_, 9.0f, red);
            dc.DrawText("AC=5", (ax3 + cx3_) * 0.5f - 28.0f, (ay3 + cy3_) * 0.5f + 2.0f, 40.0f, 14.0f, "Consolas", 9.6f, amber);
        }
        else
        {
            dc.DrawLine(cx3_, cy3_, dx3, dy3, teal, 2.3f);
            dc.DrawLine(ax3, ay3, dx3, dy3, red, 2.4f);
        }
        dc.DrawText("A", ax3 - 13.0f, ay3 - 10.0f, 14.0f, 14.0f, "Consolas", 10.5f, ink);
        dc.DrawText("B", bx3 - 13.0f, by3 + 2.0f, 14.0f, 14.0f, "Consolas", 10.5f, ink);
        dc.DrawText("C", cx3_ + 5.0f, cy3_ + 2.0f, 14.0f, 14.0f, "Consolas", 10.5f, ink);
        dc.DrawText("D", dx3 + 5.0f, dy3 - 10.0f, 14.0f, 14.0f, "Consolas", 10.5f, ink);
        dc.DrawText("3", bx3 - 12.0f, (ay3 + by3) * 0.5f - 6.0f, 12.0f, 14.0f, "Consolas", 9.6f, cyan);
        dc.DrawText("4", (bx3 + cx3_) * 0.5f - 4.0f, by3 + 5.0f, 12.0f, 14.0f, "Consolas", 9.6f, cyan);
        dc.DrawText("12", (cx3_ + dx3) * 0.5f + 6.0f, (cy3_ + dy3) * 0.5f, 22.0f, 14.0f, "Consolas", 9.6f, teal);
        dc.DrawText("13 (最大边)", (ax3 + dx3) * 0.5f - 30.0f, (ay3 + dy3) * 0.5f - 18.0f, 80.0f, 14.0f, "Droid Sans Fallback", 9.6f, red);

        // Balance bar card
        float cardX = w * 0.52f; float cardW = w * 0.44f;
        MathGeomGfx.DrawMiniCard(dc, cardX, topY + 8.0f, cardW, panelH - 16.0f, teal,
            "严格等比验证 · 平方和天平",
            "1. 在 Rt△ABC 中：AC = √(3²+4²) = 5\n2. 找最大边：AD = 13\n3. 检验：5² + 12² = 25 + 144 = 169 = 13² ✓\n4. 锁定：∠ACD = 90°（正对最大边 AD）\n5. 总面积 = ½×3×4 + ½×5×12 = 6 + 30 = 36！");
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 3, s.CurrentStage, "先定最大边 AD=13 验 5²+12²=13² · 锁定直角", !s.CounterExampleOn, "面积 = 36 ✓");
    }
}
