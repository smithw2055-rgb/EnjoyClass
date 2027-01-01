module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 1 (三角形, Stage 1) 动态 2D + 3D 掀页升级版渲染器
// SubMode: 0=1.1(铰链/可拖高线), 1=1.2(逆时针刚体重影), 2=1.3★(精确SSA圆规&HL锁), 3=1.4(将军饮马+3D掀页/角平分线), 4=1.5★(等腰铰链+三线分叉)
public class MathCh1TriangleRenderer
{
    public static bool HingeCloses(float c)
    {
        return c > 4.0f && c < 10.0f;
    }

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

        if (s.SubMode == 2)
        {
            // 1.3 ★ Hard Gate: Exact SSA Compass Counter-Example (C1 obtuse LEFT of A, C2 acute RIGHT of A) + HL Lock
            s.DrawBackdrop(dc, w, h, "1.3 ★ 全等三角形的判定 · 精确 SSA 圆规摆臂双解反例与 HL 直角锁");
            if (s.CaseIndex == 1)
            {
                // HL Right-angle lock vs unlocked flexing triangle
                float cx0 = 96.0f; float by0 = topY + panelH - 36.0f;
                bool locked = !s.CounterExampleOn;
                float legB = 110.0f;
                float ang = locked ? 1.570796f : (0.95f + pose * 1.15f);
                float ax0 = cx0 + Math.Cosf(ang) * legB;
                float ay0 = by0 - Math.Sinf(ang) * legB;
                float hyp = 175.0f;
                float rem = hyp * hyp - (ay0 - by0) * (ay0 - by0);
                float bx0 = ax0 + (rem > 4.0f ? Math.Sqrtf(rem) : 10.0f);
                dc.StrokeEllipse(ax0, ay0, hyp, hyp, ParseUtil.ParseColor("#446A717A"), 1.2f);
                dc.DrawLine(cx0, by0, bx0 + 20.0f, by0, muted, 1.5f);
                MathGeomGfx.DrawTri(dc, cx0, by0, ax0, ay0, bx0, by0,
                    locked ? ParseUtil.ParseColor("#202AC784") : ParseUtil.ParseColor("#20C8745B"),
                    locked ? teal : red, 2.5f);
                if (locked) { MathGeomGfx.DrawRightAngleMark(dc, cx0, by0, 1.0f, 0.0f, 0.0f, -1.0f, 12.0f, amber); }
                else { MathGeomGfx.DrawAngleArc(dc, cx0, by0, 22.0f, -ang, 0.0f, red, 1.8f, "≠90°"); }
                MathGeomGfx.DrawEndpointDot(dc, ax0, ay0, 4.5f, amber, true);
                MathGeomGfx.DrawEndpointDot(dc, bx0, by0, 4.5f, locked ? teal : red, true);
                dc.DrawText("C" + (locked ? " (直角锁已上)" : " (失锁晃动!)"), cx0 - 16.0f, by0 + 8.0f, 120.0f, 16.0f, "Droid Sans Fallback", 10.4f, locked ? teal : red);
                dc.DrawText("A", ax0 - 6.0f, ay0 - 18.0f, 18.0f, 16.0f, "Consolas", 11.0f, amber);
                dc.DrawText("B", bx0 + 6.0f, by0 + 6.0f, 18.0f, 16.0f, "Consolas", 11.0f, ink);
                MathGeomGfx.DrawMiniCard(dc, w * 0.56f, topY + 10.0f, w * 0.40f, panelH - 20.0f, locked ? teal : red,
                    "HL 直角锁定检验",
                    locked ? "✓ 已知 ∠C = 90° 锁死\n斜边 AB 与直角边 AC 定值\n⇒ 交点 B 唯一锁定\n⇒ Rt△ABC ≌ Rt△A'B'C' (HL)"
                           : "✘ 解除 90° 直角锁（切反例）\n拖动滑块可见斜边与直角边不变\n但 ∠C 改变导致 AB ≠ 唯一构型\n⇒ 使用 HL 必须先证 90°！");
                StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "HL 必须先证 Rt△（∠=90°） · 否则退回 SSA 失效", locked, locked ? "HL 锁定 ✓" : "HL 失锁反例");
                return;
            }

            float bx = 54.0f;
            float by = topY + panelH - 32.0f;
            float ax = bx + 126.0f;
            float dy = 100.0f;
            float ay = by - dy;
            float r = 118.0f;
            // Analytical circle-ray intersection: dx = sqrt(r^2 - dy^2)
            float dx = Math.Sqrtf(r * r - dy * dy); // ~62.64
            float c1x = ax - dx; // LEFT of A -> strictly obtuse ∠AC1B!
            float c2x = ax + dx; // RIGHT of A -> strictly acute ∠AC2B!

            // Base ray BC
            MathGeomGfx.DrawArrow(dc, bx - 6.0f, by, bx + 318.0f, by, cyan, 2.0f, 8.0f);
            // Fixed side AB
            dc.DrawLine(bx, by, ax, ay, MathPaperTheme.Teal(), 2.8f);
            // True compass circle centered at A with radius r
            bool showSsa = s.CounterExampleOn || pose >= 0.35f;
            dc.StrokeEllipse(ax, ay, r, r, showSsa ? ParseUtil.ParseColor("#66B54D35") : ParseUtil.ParseColor("#446A717A"), showSsa ? 1.6f : 1.0f);

            // Constant-radius compass arm sweeping along circle arc from C1 to C2
            float sweepT = MathGeomGfx.DragT(s, c1x, c2x, pose);
            float theta1 = 1.570796f + Math.Sqrtf(1.0f - (dy / r) * (dy / r)); // left angle offset approx
            float halfArc = 0.56f; // asin(dx / r) ≈ asin(0.5308) ≈ 0.56 rad
            float armAng = 1.570796f + halfArc * (1.0f - 2.0f * sweepT); // pi/2+halfArc (C1) -> pi/2-halfArc (C2)
            float armX = ax + Math.Cosf(armAng) * r;
            float armY = ay + Math.Sinf(armAng) * r;

            // Shaded both triangles when SSA shown
            if (showSsa)
            {
                MathGeomGfx.DrawTri(dc, bx, by, ax, ay, c1x, by, ParseUtil.ParseColor("#20C8745B"), 0u, 0.0f);
                MathGeomGfx.DrawTri(dc, bx, by, ax, ay, c2x, by, ParseUtil.ParseColor("#182AC784"), 0u, 0.0f);
                dc.DrawLine(ax, ay, c1x, by, red, 2.5f);
                MathGeomGfx.DrawTickMarks(dc, ax, ay, c1x, by, 2, red);
                MathGeomGfx.DrawEndpointDot(dc, c1x, by, 5.2f, red, true);
                dc.DrawText("C1(钝角解)", c1x - 36.0f, by + 7.0f, 82.0f, 16.0f, "Droid Sans Fallback", 10.2f, red);
            }
            dc.DrawLine(ax, ay, c2x, by, teal, 2.4f);
            MathGeomGfx.DrawTickMarks(dc, ax, ay, c2x, by, 2, teal);
            MathGeomGfx.DrawEndpointDot(dc, c2x, by, 5.0f, teal, true);
            dc.DrawText("C2(锐角解)", c2x - 16.0f, by + 7.0f, 82.0f, 16.0f, "Droid Sans Fallback", 10.2f, teal);

            // Live swinging constant-radius compass arm
            dc.DrawLine(ax, ay, armX, armY, amber, 2.2f);
            MathGeomGfx.DrawEndpointDot(dc, armX, armY, 4.2f, amber, true);
            MathGeomGfx.DrawEndpointDot(dc, bx, by, 4.5f, ink, true);
            MathGeomGfx.DrawEndpointDot(dc, ax, ay, 4.8f, amber, true);
            dc.DrawText("B", bx - 14.0f, by + 5.0f, 16.0f, 16.0f, "Consolas", 11.0f, cyan);
            dc.DrawText("A (圆心)", ax - 24.0f, ay - 20.0f, 70.0f, 16.0f, "Droid Sans Fallback", 10.4f, amber);
            dc.DrawText("AC1 = AC2 = r", ax + 68.0f, ay + 24.0f, 96.0f, 16.0f, "Consolas", 9.6f, muted);

            MathGeomGfx.DrawMiniCard(dc, w * 0.56f, topY + 6.0f, w * 0.40f, panelH - 12.0f, showSsa ? red : cyan,
                "全等五判定工具箱（Stage 1）",
                "✓ 合法：SSS · SAS(夹角) · ASA · AAS · HL\n✘ 拦截：SSA(边边角) 与 AAA(角角角)\n\n" +
                (showSsa
                    ? "严格解析圆弧交点 dx=√(r²-h²)：\nC1 在 A 左侧构成钝角 ∠AC1B\nC2 在 A 右侧构成锐角 ∠AC2B\n满足 AC1=AC2=r 却显然不全等！"
                    : "拖动滑块沿圆弧摆动恒定半径 r，\n观察圆弧与射线 BC 的双交点！\n（切换「双解姿态」可看 HL 直角锁）"));
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "SAS 必为夹角 · HL 必先证 90° · 严禁 SSA", !showSsa && s.CurrentStage >= 4, showSsa ? "SSA 双解证伪 ✓" : "硬门禁演练");
            return;
        }

        if (s.SubMode == 4)
        {
            // 1.5 ★ Hard Gate: Case 0 = 3,3,7 vs 7,7,3 compass arcs; Case 1 = Apex 3-in-1 vs Leg 3-diverging
            s.DrawBackdrop(dc, w, h, "1.5 ★ 等腰三角形 · 分类讨论三边安检门与腰上三线分叉反例");
            if (s.CaseIndex == 1)
            {
                // Apex 3-lines-in-one vs Leg 3-lines-diverging
                float cw = (w - 64.0f) * 0.48f; float lx = 24.0f; float rx = lx + cw + 16.0f;
                float by = topY + panelH - 34.0f; float tipY = topY + 56.0f;
                // Left: Apex three lines coinciding
                MathGeomGfx.DrawMiniCard(dc, lx, topY + 6.0f, cw, panelH - 12.0f, teal, "顶角/底边：三线合一 ✓", "");
                float mx = lx + cw * 0.5f;
                MathGeomGfx.DrawTri(dc, mx - 70.0f, by, mx + 70.0f, by, mx, tipY, ParseUtil.ParseColor("#162AC784"), cyan, 2.2f);
                dc.DrawLine(mx, tipY, mx, by, teal, 3.0f);
                MathGeomGfx.DrawRightAngleMark(dc, mx, by, 1.0f, 0.0f, 0.0f, -1.0f, 10.0f, teal);
                dc.DrawText("高 = 中线 = 角平分线", mx - 68.0f, by + 6.0f, 138.0f, 15.0f, "Droid Sans Fallback", 10.0f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);

                // Right: Leg three lines diverging!
                MathGeomGfx.DrawMiniCard(dc, rx, topY + 6.0f, cw, panelH - 12.0f, red, "底角/腰上：三线分叉 ✘", "");
                float bL = rx + 62.0f; float bR = rx + cw - 52.0f; float axR = (bL + bR) * 0.5f;
                float ayR = tipY;
                MathGeomGfx.DrawTri(dc, bL, by, bR, by, axR, ayR, ParseUtil.ParseColor("#14C8745B"), ink, 2.0f);
                // Median from B(bL,by) to midpoint of AC
                float medX = (axR + bR) * 0.5f; float medY = (ayR + by) * 0.5f;
                dc.DrawLine(bL, by, medX, medY, cyan, 2.2f);
                // Altitude from B perpendicular to AC
                float vx = bR - axR; float vy = by - ayR;
                float vlen2 = vx * vx + vy * vy;
                float tAlt = ((bL - axR) * vx + (by - ayR) * vy) / vlen2;
                float altX = axR + tAlt * vx; float altY = ayR + tAlt * vy;
                dc.DrawLine(bL, by, altX, altY, red, 2.2f);
                MathGeomGfx.DrawRightAngleMark(dc, altX, altY, bL - altX, by - altY, axR - altX, ayR - altY, 8.0f, red);
                // Angle bisector of B (visually between median & altitude)
                float bisX = (medX + altX) * 0.5f; float bisY = (medY + altY) * 0.5f;
                dc.DrawLine(bL, by, bisX, bisY, amber, 2.0f);
                dc.DrawText("高(红) · 平分线(橙) · 中线(青) 三线明显分离!", rx + 10.0f, by + 6.0f, cw - 20.0f, 15.0f, "Droid Sans Fallback", 9.8f, red, HorizontalAlignment.Center, VerticalAlignment.Top);
                StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "三线合一仅限顶角与底边 · 腰上高/中/平分线分叉", true, "三线辨析 ✓");
                return;
            }

            bool showCaseB = pose >= 0.5f;
            float lx0 = 24.0f; float cw0 = (w - 64.0f) * 0.48f; float rx0 = lx0 + cw0 + 16.0f;
            float baseY = topY + panelH - 36.0f;
            // Left: 3,3,7 with compass arcs clearly failing to intersect!
            dc.FillRoundedRect(lx0, topY + 6.0f, cw0, panelH - 12.0f, 10.0f, 10.0f, MathPaperTheme.CardInsetBg());
            dc.StrokeRoundedRect(lx0, topY + 6.0f, cw0, panelH - 12.0f, 10.0f, 10.0f, !showCaseB ? red : muted, !showCaseB ? 1.8f : 1.0f);
            float bL0 = lx0 + 44.0f; float bR0 = lx0 + cw0 - 44.0f;
            float span = bR0 - bL0;
            float r3 = span * (3.0f / 7.0f);
            float lift = 0.08f + (1.0f - pose) * 0.65f;
            dc.DrawLine(bL0, baseY, bR0, baseY, cyan, 3.0f);
            MathGeomGfx.DrawAngleArc(dc, bL0, baseY, r3, -1.0f, 0.0f, ParseUtil.ParseColor("#66B54D35"), 1.3f, "");
            MathGeomGfx.DrawAngleArc(dc, bR0, baseY, r3, -3.14159f, -2.14f, ParseUtil.ParseColor("#66B54D35"), 1.3f, "");
            dc.DrawLine(bL0, baseY, bL0 + Math.Cosf(lift) * r3, baseY - Math.Sinf(lift) * r3, red, 3.0f);
            dc.DrawLine(bR0, baseY, bR0 - Math.Cosf(lift) * r3, baseY - Math.Sinf(lift) * r3, red, 3.0f);
            dc.DrawText("情况①：3, 3, 7（两圆弧留有缺口！）", lx0 + 12.0f, topY + 14.0f, cw0 - 24.0f, 18.0f, "Droid Sans Fallback", 11.4f, red);
            dc.DrawText("✘ 3 + 3 = 6 < 7 永不相交，舍去 13！", lx0 + 12.0f, topY + 38.0f, cw0 - 24.0f, 18.0f, "Droid Sans Fallback", 10.6f, red);
            dc.DrawText("缺口 = 1", (bL0 + bR0) * 0.5f - 28.0f, baseY - 18.0f, 60.0f, 15.0f, "Droid Sans Fallback", 9.8f, red, HorizontalAlignment.Center, VerticalAlignment.Top);

            // Right: 7,7,3 valid
            dc.FillRoundedRect(rx0, topY + 6.0f, cw0, panelH - 12.0f, 10.0f, 10.0f, MathPaperTheme.CardBg());
            dc.StrokeRoundedRect(rx0, topY + 6.0f, cw0, panelH - 12.0f, 10.0f, 10.0f, showCaseB ? teal : muted, showCaseB ? 1.8f : 1.0f);
            float mX = rx0 + cw0 * 0.5f;
            float base3 = span * (3.0f / 7.0f) * 0.85f;
            float leg7 = base3 * (7.0f / 3.0f);
            float ht = Math.Sqrtf(leg7 * leg7 - base3 * base3 * 0.25f) * 0.45f;
            MathGeomGfx.DrawTri(dc, mX - base3 * 0.5f, baseY, mX + base3 * 0.5f, baseY, mX, baseY - ht, ParseUtil.ParseColor("#1E2AC784"), teal, 2.5f);
            if (s.AuxLineReveal)
            {
                MathPaperTheme.DrawDashedLine(dc, mX, baseY - ht, mX, baseY, amber, 1.8f, 5.0f);
                MathGeomGfx.DrawRightAngleMark(dc, mX, baseY, 1.0f, 0.0f, 0.0f, -1.0f, 9.0f, amber);
            }
            dc.DrawText("情况②：7, 7, 3（严格闭合 ✓）", rx0 + 12.0f, topY + 14.0f, cw0 - 24.0f, 18.0f, "Droid Sans Fallback", 11.4f, teal);
            dc.DrawText("✓ 7 + 3 > 7，唯一周长 = 17！（切构型②看三线）", rx0 + 12.0f, topY + 38.0f, cw0 - 24.0f, 18.0f, "Droid Sans Fallback", 10.4f, teal);
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "分类讨论必过三边关系安检 · 切换构型②验腰上三线分叉", showCaseB, showCaseB ? "周长=17 ✓" : "3,3,7 缺口舍去");
            return;
        }

        if (s.SubMode == 3)
        {
            // 1.4 Perpendicular/Angle Bisector & General's Horse with 3D Mirror Flip!
            s.DrawBackdrop(dc, w, h, "1.4 垂直平分线、角平分线（垂线≤斜线）与将军饮马 3D 掀页对称");
            if (s.CaseIndex == 1)
            {
                // Angle bisector: drag point E along ray OB to verify oblique PE >= perpendicular PD = 4
                float ox = 58.0f; float oy = topY + panelH - 34.0f;
                MathGeomGfx.DrawArrow(dc, ox, oy, ox + 290.0f, oy, cyan, 2.0f, 8.0f);
                MathGeomGfx.DrawArrow(dc, ox, oy, ox + 230.0f, oy - 134.0f, cyan, 2.0f, 8.0f);
                // Bisector ray
                float bisAng = 0.26f;
                MathPaperTheme.DrawDashedLine(dc, ox, oy, ox + 270.0f, oy - Math.Sinf(bisAng) / Math.Cosf(bisAng) * 270.0f, amber, 1.8f, 6.0f);
                float px = ox + 170.0f; float py = oy - Math.Sinf(bisAng) / Math.Cosf(bisAng) * 170.0f;
                // Perpendicular foot D on OA
                float pd = oy - py;
                // Draggable E on OA
                float ex = ox + 66.0f + MathGeomGfx.DragT(s, ox + 66.0f, ox + 276.0f, pose) * 210.0f;
                float pe = Math.Sqrtf((ex - px) * (ex - px) + pd * pd);
                dc.DrawLine(px, py, px, oy, teal, 2.8f);
                MathGeomGfx.DrawRightAngleMark(dc, px, oy, 1.0f, 0.0f, 0.0f, -1.0f, 10.0f, teal);
                dc.DrawLine(px, py, ex, oy, Math.Absf(ex - px) < 6.0f ? teal : red, 2.2f);
                MathGeomGfx.DrawEndpointDot(dc, px, py, 4.8f, amber, true);
                MathGeomGfx.DrawEndpointDot(dc, px, oy, 4.5f, teal, true);
                MathGeomGfx.DrawEndpointDot(dc, ex, oy, 5.0f, red, false);
                dc.DrawText("D(垂足)", px - 22.0f, oy + 7.0f, 60.0f, 15.0f, "Droid Sans Fallback", 9.8f, teal);
                dc.DrawText("E(拖动)", ex - 18.0f, oy + 20.0f, 60.0f, 15.0f, "Droid Sans Fallback", 9.8f, red);
                dc.DrawText("P", px - 4.0f, py - 18.0f, 16.0f, 15.0f, "Consolas", 10.5f, amber);
                float ratio = pe / (pd > 0.1f ? pd : 1.0f);
                MathGeomGfx.DrawMiniCard(dc, w * 0.56f, topY + 10.0f, w * 0.40f, panelH - 20.0f, Math.Absf(ex - px) < 6.0f ? teal : amber,
                    "角平分线距离检验",
                    "垂线段 PD = 4.00（最短！）\n斜线段 PE = " + MathCoreClient.Fmt2(4.0f * ratio) + "\n\n" +
                    (Math.Absf(ex - px) < 6.0f ? "✓ E 与垂足 D 重合，达到最短距离！" : "拖动滑块将点 E 移向 D，\n亲眼看斜线段 > 垂线段！"));
                StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "角平分线上点到两边距离必看垂线段 · 垂线段最短", true, "PD ≤ PE ✓");
                return;
            }

            // General's Horse with 3D Mirror Flip across River Axis l!
            float cx3 = w * 0.31f; float cy3 = topY + panelH * 0.56f; float sc3 = 100.0f;
            float[] triX = new float[2]; float[] triY = new float[2];
            // Flip point A segment/triangle visually across horizontal river y=0
            float[] flipX = new float[3]; float[] flipY = new float[3];
            flipX[0] = -1.2f; flipY[0] = 0.0f;
            flipX[1] = -0.8f; flipY[1] = 0.0f;
            flipX[2] = -1.0f; flipY[2] = 0.68f;
            Math3DWireframe.DrawMirrorFlip3D(dc, flipX, flipY, 3, cx3, cy3, sc3, s.OrbitYaw, s.OrbitPitch, -1.6f, 0.0f, 1.5f, 0.0f, pose, true);
            // Draw river B and draggable P
            Math3DWireframe.Project(-1.2f, 0.0f, 0.0f, s.OrbitYaw, s.OrbitPitch, cx3, cy3, sc3, 7.4f);
            float rMinPx = Math3DWireframe.LastPx;
            Math3DWireframe.Project(1.2f, 0.0f, 0.0f, s.OrbitYaw, s.OrbitPitch, cx3, cy3, sc3, 7.4f);
            float rMaxPx = Math3DWireframe.LastPx;
            float pT = MathGeomGfx.DragT(s, rMinPx, rMaxPx, 0.45f);
            float pWorldX = -1.2f + pT * 2.4f;
            Math3DWireframe.Project(-1.0f, 0.68f, 0.0f, s.OrbitYaw, s.OrbitPitch, cx3, cy3, sc3, 7.4f);
            float sax = Math3DWireframe.LastPx; float say = Math3DWireframe.LastPy;
            Math3DWireframe.Project(-1.0f, -0.68f, 0.0f, s.OrbitYaw, s.OrbitPitch, cx3, cy3, sc3, 7.4f);
            float sapx = Math3DWireframe.LastPx; float sapy = Math3DWireframe.LastPy;
            Math3DWireframe.Project(1.05f, 0.85f, 0.0f, s.OrbitYaw, s.OrbitPitch, cx3, cy3, sc3, 7.4f);
            float sbx = Math3DWireframe.LastPx; float sby = Math3DWireframe.LastPy;
            Math3DWireframe.Project(pWorldX, 0.0f, 0.0f, s.OrbitYaw, s.OrbitPitch, cx3, cy3, sc3, 7.4f);
            float spx = Math3DWireframe.LastPx; float spy = Math3DWireframe.LastPy;
            if (!s.CounterExampleOn)
            {
                MathPaperTheme.DrawDashedLine(dc, sapx, sapy, sbx, sby, teal, 2.2f, 6.0f);
                dc.DrawLine(sax, say, spx, spy, amber, 2.3f);
                dc.DrawLine(spx, spy, sbx, sby, amber, 2.3f);
            }
            else
            {
                dc.DrawLine(sax, say, sbx, sby, red, 2.5f);
            }
            MathGeomGfx.DrawEndpointDot(dc, sax, say, 4.5f, amber, true);
            MathGeomGfx.DrawEndpointDot(dc, sbx, sby, 4.5f, teal, true);
            MathGeomGfx.DrawEndpointDot(dc, spx, spy, 5.0f, ink, true);
            dc.DrawText("A", sax - 14.0f, say - 14.0f, 16.0f, 14.0f, "Consolas", 10.5f, amber);
            dc.DrawText("A'", sapx - 16.0f, sapy + 3.0f, 20.0f, 14.0f, "Consolas", 10.5f, teal);
            dc.DrawText("B", sbx + 5.0f, sby - 14.0f, 16.0f, 14.0f, "Consolas", 10.5f, teal);
            dc.DrawText("P", spx - 4.0f, spy + 6.0f, 16.0f, 14.0f, "Consolas", 10.5f, ink);
            Math3DWireframe.DrawOrbitHint(dc, 20.0f, topY + panelH - 14.0f, w * 0.50f);

            float dPA = Math.Sqrtf((pWorldX + 1.0f) * (pWorldX + 1.0f) + 0.68f * 0.68f);
            float dPB = Math.Sqrtf((pWorldX - 1.05f) * (pWorldX - 1.05f) + 0.85f * 0.85f);
            float dMin = Math.Sqrtf(2.05f * 2.05f + 1.53f * 1.53f);
            MathGeomGfx.DrawMiniCard(dc, w * 0.57f, topY + 8.0f, w * 0.39f, panelH - 16.0f, s.CounterExampleOn ? red : teal,
                "3D 对称掀页 · 将军饮马",
                "• 沿河岸 l 空间掀页 180° ⇒ PA = PA'\n• 当前折线 PA+PB = " + MathCoreClient.Fmt2(dPA + dPB) +
                "\n• 直线最短 A'B   = " + MathCoreClient.Fmt2(dMin) +
                "\n• 拖动滑块控制掀页角（当前 " + (int)(pose * 180.0f + 0.5f) + "°）\n• 切构型②可练角平分线垂线≤斜线");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "3D 掀页证 PA=PA' · 两点之间线段最短", !s.CounterExampleOn, "3D掀页对称 ✓");
            return;
        }

        // SubMode 0 (1.1 Seg/Hinge/Altitude) & SubMode 1 (1.2 CCW Rigid Alignment)
        bool isCong = (s.SubMode == 1);
        s.DrawBackdrop(dc, w, h, isCong
            ? "1.2 全等三角形 · 逆时针刚体重影贴合与 ≌ 对应顶点校验"
            : "1.1 三角形中的线段和角 · 高与中线 · 三边铰链 (3, 7, c)");
        float cy = topY + panelH - 36.0f;
        if (!isCong)
        {
            float scale = s.TriangleScale(w);
            float middle = topY + panelH * 0.50f;
            dc.PushTransform(0.0f, middle, scale, scale, 0.0f);
            if (s.CaseIndex == 1)
            {
                // Triangle inequality hinge a=3, b=7, c in [2, 12]
                cy = 26.0f;
                float bL = 94.0f; float bLen = 168.0f; // b=7 -> 24px/unit
                float aLen = 72.0f;                    // a=3 -> 24px/unit
                float cVal = (float)((int)(pose * 1000.0f + 0.5f) + 200) / 100.0f;      // [2, 12]
                float cLen = cVal * 24.0f;
                bool valid = HingeCloses(cVal);
                float bx1 = bL + bLen;
                dc.DrawLine(bL, cy, bx1, cy, cyan, 3.0f);
                float cosA = (bLen * bLen + aLen * aLen - cLen * cLen) / (2.0f * bLen * aLen);
                if (valid)
                {
                    float sinA = Math.Sqrtf(1.0f - cosA * cosA);
                    float ax1 = bL + cosA * aLen; float ay1 = cy - sinA * aLen;
                    MathGeomGfx.DrawTri(dc, bL, cy, bx1, cy, ax1, ay1, ParseUtil.ParseColor("#202AC784"), teal, 2.5f);
                    dc.DrawText("a = 3", ax1 - 18.0f, ay1 - 19.0f, 66.0f, 18.0f, "Consolas", 11.5f, cyan);
                    dc.DrawText("c = " + MathCoreClient.Fmt2(cVal), (bx1 + ax1) * 0.5f, (ay1 + cy) * 0.5f - 20.0f, 88.0f, 18.0f, "Consolas", 11.5f, teal);
                }
                else
                {
                    // Collapsed flat collinear alarm
                    float dir = cVal <= 4.0f ? 1.0f : -1.0f;
                    dc.DrawLine(bL, cy - 10.0f, bL + dir * aLen, cy - 10.0f, red, 3.0f);
                    MathPaperTheme.DrawDashedLine(dc, bL + dir * aLen, cy - 10.0f, bx1, cy - 10.0f, amber, 2.2f, 5.0f);
                }
                dc.DrawText("b = 7", bL + 64.0f, cy + 8.0f, 70.0f, 18.0f, "Consolas", 12.0f, cyan);
                dc.PopTransform();
                MathGeomGfx.DrawMiniCard(dc, w * 0.56f, middle - 65.0f, w * 0.42f, 130.0f, valid ? teal : red,
                    "三边不等式铰链 (a=3, b=7)",
                    "当前第三边 c = " + MathCoreClient.Fmt2(cVal) + "\n合法区间：7 - 3 < c < 7 + 3 (4 < c < 10)\n奇数解：{5, 7, 9}\n左右拖动图面，比较 c = 4 和 10\n" +
                    (valid ? "✓ 三角形严格闭合！" : "✘ 触发崩塌！两边之和/差边界无法成三角形！"));
                StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "|a-b| < c < a+b · 拖动滑块在 c=4、10 观察崩塌", valid, valid ? "闭合 ✓" : "崩塌反例");
                return;
            }
            // Continuous draggable apex A sweeping altitude foot D outside <-> inside BC
            float bx = 128.0f; float cx = 292.0f;
            float ax = 54.0f + pose * 250.0f;
            float ay = -52.0f;
            cy = 44.0f;
            bool right = Math.Absf(ax - bx) < 0.01f || Math.Absf(ax - cx) < 0.01f;
            bool obtuse = !right && (ax < bx || ax > cx);
            MathGeomGfx.DrawTri(dc, bx, cy, cx, cy, ax, ay, ParseUtil.ParseColor("#1624B5D8"), cyan, 2.4f);
            if (s.AuxLineReveal)
            {
                float mx = (bx + cx) * 0.5f;
                MathGeomGfx.DrawTri(dc, bx, cy, mx, cy, ax, ay, ParseUtil.ParseColor("#20F2993A"), 0u, 0.0f);
                MathPaperTheme.DrawDashedLine(dc, ax, ay, mx, cy, amber, 1.8f, 5.0f);
                dc.DrawText("M", mx - 3.0f, cy + 19.0f, 16.0f, 14.0f, "Droid Sans Fallback", 9.6f, amber);
            }
            if (ax < bx) { MathPaperTheme.DrawDashedLine(dc, ax, cy, bx, cy, amber, 1.8f, 5.0f); }
            if (ax > cx) { MathPaperTheme.DrawDashedLine(dc, cx, cy, ax, cy, amber, 1.8f, 5.0f); }
            dc.DrawLine(ax, ay, ax, cy, obtuse ? red : teal, 2.4f);
            MathGeomGfx.DrawRightAngleMark(dc, ax, cy, (ax <= bx ? 1.0f : -1.0f), 0.0f, 0.0f, -1.0f, 9.0f, obtuse ? red : teal);
            MathGeomGfx.DrawEndpointDot(dc, ax, cy, 4.2f, obtuse ? red : teal, true);
            dc.DrawText("A(拖)", ax - 14.0f, ay - 18.0f, 44.0f, 15.0f, "Droid Sans Fallback", 10.2f, ink);
            dc.DrawText("B", bx - 6.0f, cy + 5.0f, 16.0f, 15.0f, "Consolas", 10.5f, cyan);
            dc.DrawText("C", cx - 4.0f, cy + 5.0f, 16.0f, 15.0f, "Consolas", 10.5f, cyan);
            dc.DrawText(right ? "D(端点)" : (obtuse ? "D(形外高)" : "D(形内高)"), ax - 24.0f, cy + (Math.Absf(ax - bx) < 38.0f || Math.Absf(ax - cx) < 38.0f ? 23.0f : 5.0f), 68.0f, 15.0f, "Droid Sans Fallback", 9.8f, obtuse ? red : teal);
            dc.PopTransform();
            MathGeomGfx.DrawMiniCard(dc, w * 0.56f, middle - 65.0f, w * 0.42f, 130.0f, obtuse ? amber : teal,
                s.AuxLineReveal ? "中线 AM · 等底同高" : (right ? "直角三角形 · 垂足在端点" : (obtuse ? "形外高 · 延长 BC" : "形内高 · D 在 BC 上")),
                s.AuxLineReveal ? "左右拖动顶点 A，观察两侧面积\nM 为 BC 中点，BM = MC\n两侧共用同一条高 AD\n面积比始终为 1 : 1" :
                "左右拖动顶点 A，观察垂足 D\n形内相加：∠BAC = ∠BAD + ∠CAD\n形外相减：∠BAC = |∠BAD - ∠CAD|\n试着让 D 与 B 或 C 重合");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "高线位置随顶角连续变化 · 钝角高在形外", true, right ? "直角" : (obtuse ? "形外高" : "形内高 ✓"));
        }
        else
        {
            // 1.2 Fixed side-length labels (AB=92 shorter, AC=122 longer) & TRUE CCW rotation!
            float ox = 152.0f; float oy = topY + panelH * 0.56f;
            float bvx = 78.0f; float bvy = -49.0f; // |AB| = sqrt(6084+2401) ≈ 92.1 (shorter!)
            float cvx = 112.0f; float cvy = 48.0f; // |AC| = sqrt(12544+2304) ≈ 121.8 (longer!)
            MathGeomGfx.DrawTri(dc, ox, oy, ox + bvx, oy + bvy, ox + cvx, oy + cvy, ParseUtil.ParseColor("#181D9CB5"), cyan, 2.4f);
            MathGeomGfx.DrawTickMarks(dc, ox, oy, ox + bvx, oy + bvy, 1, cyan);
            MathGeomGfx.DrawTickMarks(dc, ox, oy, ox + cvx, oy + cvy, 2, cyan);

            // True mathematical CCW rotation in y-down screen coordinates: (x*cos + y*sin, -x*sin + y*cos)
            float ang = (1.0f - pose) * 1.15f; // pose=0 rotated CCW 66 deg, pose=1 aligns flush onto △ABC!
            float ca = Math.Cosf(ang); float sa = Math.Sinf(ang);
            float dvx = bvx * ca + bvy * sa; float dvy = -bvx * sa + bvy * ca;
            float evx = cvx * ca + cvy * sa; float evy = -cvx * sa + cvy * ca;
            uint c2 = s.CounterExampleOn ? red : teal;
            MathGeomGfx.DrawTri(dc, ox, oy, ox + dvx, oy + dvy, ox + evx, oy + evy,
                s.CounterExampleOn ? ParseUtil.ParseColor("#20B54D35") : ParseUtil.ParseColor("#1C2AC784"), c2, 2.4f);
            MathGeomGfx.DrawTickMarks(dc, ox, oy, ox + dvx, oy + dvy, 1, c2);
            MathGeomGfx.DrawTickMarks(dc, ox, oy, ox + evx, oy + evy, 2, c2);
            dc.DrawText("A(中心)", ox - 52.0f, oy - 6.0f, 52.0f, 15.0f, "Droid Sans Fallback", 9.8f, amber);
            dc.DrawText("B", ox + bvx + 4.0f, oy + bvy - 12.0f, 16.0f, 14.0f, "Consolas", 10.6f, cyan);
            dc.DrawText("C", ox + cvx + 4.0f, oy + cvy - 4.0f, 16.0f, 14.0f, "Consolas", 10.6f, cyan);
            dc.DrawText("D", ox + dvx + 4.0f, oy + dvy - 14.0f, 16.0f, 14.0f, "Consolas", 10.6f, c2);
            dc.DrawText("E", ox + evx + 4.0f, oy + evy - 4.0f, 16.0f, 14.0f, "Consolas", 10.6f, c2);
            MathGeomGfx.DrawMiniCard(dc, w * 0.56f, topY + 8.0f, w * 0.40f, panelH - 16.0f, s.CounterExampleOn ? red : teal,
                s.CounterExampleOn ? "✘ 错位：△ABC ≌ △AED 冲突！" : "✓ 逆时针叠合：△ABC ≌ △ADE",
                "• A ↔ A（公共旋转中心）\n• B ↔ D（短边 AB=92 = AD）\n• C ↔ E（长边 AC=122 = AE）\n• 拖动滑块将 △ADE 顺向贴合检验\n  当前夹角 ≈ " + (int)(ang * 57.2958f + 0.5f) + "°");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 1, s.CurrentStage, "符号 ≌ 锁死对应顶点 · 短边对短边，长边对长边", !s.CounterExampleOn, pose > 0.92f ? "叠合对齐 ✓" : "逆时针旋转");
        }
    }
}
