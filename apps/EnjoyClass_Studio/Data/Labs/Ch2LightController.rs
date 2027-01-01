// @aero-asset guid=39b1099f-5c66-55e4-9f4f-25437f3d1318
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Chapter 2 Light Phenomena controller (Plane Mirror / Reflection / Pinhole).
public class Ch2LightController
{
    private MainWindow _win;
    public int SubMode { get; set; } = 0; // 0=Mirror, 1=Reflect, 2=Pinhole
    public float MirrorUCm { get; set; } = 80.0f;
    public float ReflectSurfDeg { get; set; } = 30.0f;
    public float MirrorRotDeg { get; set; } = 0.0f;
    public float PinholeApMm { get; set; } = 2.0f;
    public int PinholeShape { get; set; } = 1;
    public bool ShadowCompare { get; set; } = false;
    public bool PaperFolded { get; set; } = false;
    public bool VisualDone { get; set; } = false;

    public Ch2LightController(MainWindow win)
    {
        _win = win;
    }

    private string CurrentLabId()
    {
        if (SubMode == 0) { return "ch02_plane_mirror"; }
        if (SubMode == 1) { return "ch02_reflection_protractor"; }
        return "ch02_pinhole_shadow";
    }

    private void DispatchCore(string controlId, string eventType, float numVal, string strVal)
    {
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.DispatchAction(CurrentLabId(), controlId, eventType, numVal, strVal);
        }
    }

    public void DispatchControl(string controlId, string eventType, float numVal, string strVal)
    {
        DispatchCore(controlId, eventType, numVal, strVal);
    }

    public float EffectiveIncidentDeg()
    {
        return Math.Clampf((90.0f - ReflectSurfDeg) + MirrorRotDeg, 0.0f, 89.0f);
    }

    public void Wire()
    {
        if (_win.LightCanvas != null)
        {
            _win.LightCanvas.OnMirrorUCmDragged = (float newU) => {
                MirrorUCm = newU;
                VisualDone = true;
                DispatchCore("mirror_u_cm", "drag_end", MirrorUCm, "");
                Sync();
            };
        }
        if (_win.BtnCh2ModeMirror != null) { _win.BtnCh2ModeMirror.Click += (object s, RoutedEventArgs e) => { SetSubMode(0); }; }
        if (_win.BtnCh2ModeReflect != null) { _win.BtnCh2ModeReflect.Click += (object s, RoutedEventArgs e) => { SetSubMode(1); }; }
        if (_win.BtnCh2ModePinhole != null) { _win.BtnCh2ModePinhole.Click += (object s, RoutedEventArgs e) => { SetSubMode(2); }; }

        _win.BtnCh2Fold.Click += (object s, RoutedEventArgs e) => { ToggleEvidence(); };

        if (_win.BtnCh2ActionA != null)
        {
            _win.BtnCh2ActionA.Click += (object s, RoutedEventArgs e) => {
                VisualDone = true;
                if (SubMode == 0) { MirrorUCm = 240.0f; DispatchCore("mirror_u_cm", "drag_end", MirrorUCm, ""); }
                else if (SubMode == 1) { MirrorRotDeg = 0.0f; DispatchCore("mirror_rotate_knob", "drag_end", MirrorRotDeg, ""); }
                else { PinholeApMm = 2.0f; ShadowCompare = false; DispatchCore("pinhole_aperture_slider", "drag_end", PinholeApMm, ""); }
                Sync();
            };
        }
        if (_win.BtnCh2ActionB != null)
        {
            _win.BtnCh2ActionB.Click += (object s, RoutedEventArgs e) => {
                VisualDone = true;
                if (SubMode == 0) { MirrorUCm = 80.0f; DispatchCore("mirror_u_cm", "drag_end", MirrorUCm, ""); }
                else if (SubMode == 1) { MirrorRotDeg = 10.0f; DispatchCore("mirror_rotate_knob", "drag_end", MirrorRotDeg, ""); }
                else { PinholeApMm = 40.0f; ShadowCompare = false; DispatchCore("pinhole_aperture_slider", "drag_end", PinholeApMm, ""); }
                Sync();
            };
        }
        if (_win.BtnCh2ActionC != null)
        {
            _win.BtnCh2ActionC.Click += (object s, RoutedEventArgs e) => {
                VisualDone = true;
                if (SubMode == 0) { _win.StateCh2.SetHighlight("mirror_ruler_height", "pulse_blue", 3.0f); DispatchCore("mirror_ruler_check", "toggle", 1.0f, "on"); }
                else if (SubMode == 1) { MirrorRotDeg = -10.0f; DispatchCore("mirror_rotate_knob", "drag_end", MirrorRotDeg, ""); }
                else { ShadowCompare = !ShadowCompare; DispatchCore("shadow_compare_toggle", "toggle", ShadowCompare ? 1.0f : 0.0f, ShadowCompare ? "on" : "off"); }
                Sync();
            };
        }
    }

    public void ToggleEvidence()
    {
        if (SubMode == 1)
        {
            PaperFolded = !PaperFolded;
            DispatchCore("paper_fold_btn", "toggle", PaperFolded ? 1.0f : 0.0f, PaperFolded ? "on" : "off");
        }
        else if (SubMode == 2)
        {
            PinholeShape = (PinholeShape + 1) % 3;
            string sName = PinholeShape == 0 ? "circle" : (PinholeShape == 1 ? "triangle" : "square");
            DispatchCore("aperture_shape_selector", "toggle", (float)PinholeShape, sName);
        }
        else { return; }
        VisualDone = true;
        Sync();
    }

    public void SetSubMode(int mode)
    {
        SubMode = mode;
        _win.BtnCh2Fold.Visibility = mode != 0 ? Visibility.Visible : Visibility.Collapsed;
        if (mode == 0)
        {
            _win.Ch2ActionALabel = "拉远至 240 cm";
            _win.Ch2ActionBLabel = "拉近至 80 cm";
            _win.Ch2ActionCLabel = "标尺测高核对";
            if (_win.ActiveRoute == 2)
            {
                _win.PredictionPromptText = "人从镜前 120 cm 退远至 240 cm，平面镜里的虚像实际高度会怎么变？";
                _win.PredOptionALabel = "虚像变小(离远变小)";
                _win.PredOptionBLabel = "像高恒等不变";
            }
        }
        else if (mode == 1)
        {
            _win.Ch2ActionALabel = "镜面归零 (0度)";
            _win.Ch2ActionBLabel = "镜面顺转 +10度";
            _win.Ch2ActionCLabel = "镜面逆转 -10度";
            if (_win.ActiveRoute == 2)
            {
                _win.PredictionPromptText = "保持入射光方向不变，将平面镜顺时针转动 10°，反射光线会转过多少度？";
                _win.PredOptionALabel = "跟着转 10°";
                _win.PredOptionBLabel = "偏转 20° (2倍)";
            }
        }
        else
        {
            _win.Ch2ActionALabel = "小孔 2 mm";
            _win.Ch2ActionBLabel = "大孔 40 mm";
            _win.Ch2ActionCLabel = "切换影子对比";
            if (_win.ActiveRoute == 2)
            {
                _win.PredictionPromptText = "把小孔成像的圆孔换成三角形小孔，光屏上烛焰的像会变成什么形状？";
                _win.PredOptionALabel = "变成三角形亮斑";
                _win.PredOptionBLabel = "仍是倒立烛焰像";
            }
        }
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.SwitchLab(CurrentLabId());
        }
        Sync();
    }

    public void Sync()
    {
        // Keep base surface angle immutable under mirror rotation; only clamp effective incident angle.
        float effInc = EffectiveIncidentDeg();
        float alphaDeg = LabPresetsCatalog.PlaneMirrorVisualAngleDeg(160.0f, MirrorUCm);

        InquiryLabState st = _win.StateCh2;
        string hiId = (st != null && st.ActiveHighlight != null) ? st.ActiveHighlight.TargetElementId : "";
        if (_win.ActiveRoute == 2) { _win.Instruments.ReadInstrument(); }
        if (_win.LightCanvas != null)
        {
            _win.LightCanvas.PaperFolded = PaperFolded;
            _win.LightCanvas.SetCh2State(SubMode, MirrorUCm, ReflectSurfDeg, MirrorRotDeg, PinholeApMm, PinholeShape, ShadowCompare, hiId);
        }

        if (SubMode == 0)
        {
            _win.Ch2SummaryTitle = "平面镜成像特点：像高 = 物高 = 160.0 cm | 像距 v = 物距 u = " + LabPresetsCatalog.Fmt1(MirrorUCm) + " cm";
            _win.Ch2SummaryDetail = "当前人眼视角张角约 " + LabPresetsCatalog.Fmt1(alphaDeg) + " 度：向后退远时像的实际高度不变，仅视角夹角缩小。";
            if (_win.ActiveRoute == 2) { _win.TelemetryReadout = "Ch2 光现象 | 平面镜 u=v=" + LabPresetsCatalog.Fmt1(MirrorUCm) + " cm | 像高=160 cm"; }
        }
        else if (SubMode == 1)
        {
            float defl = 2.0f * (effInc - (90.0f - ReflectSurfDeg));
            _win.Ch2SummaryTitle = "反射定律量角器：入射角 i = 反射角 r = " + LabPresetsCatalog.Fmt1(effInc) + " 度 | 反射光线偏转 " + LabPresetsCatalog.Fmt1(defl) + " 度";
            _win.Ch2SummaryDetail = "法线始终垂直于镜面（0 度基准）：镜面转过 " + LabPresetsCatalog.Fmt1(MirrorRotDeg) + " 度时，法线同步转 " + LabPresetsCatalog.Fmt1(MirrorRotDeg) + " 度，反射光线偏转 2 倍角度（受镜面范围限制）。";
            if (_win.ActiveRoute == 2) { _win.TelemetryReadout = "Ch2 光现象 | 反射量角器 i=r=" + LabPresetsCatalog.Fmt1(effInc) + " 度"; }
        }
        else
        {
            _win.Ch2SummaryTitle = ShadowCompare ? "影子对照模式：不透明障碍物挡光形成的暗区" : ("小孔成像孔径 = " + LabPresetsCatalog.Fmt1(PinholeApMm) + " mm | " + (PinholeApMm <= 8.0f ? "清晰倒立实像（与孔形无关）" : (PinholeApMm < 25.0f ? "模糊过渡光斑" : "孔径过大糊成孔形亮斑")));
            _win.Ch2SummaryDetail = ShadowCompare
                ? "影子是不透明物体挡住直线传播的光线后在光屏上留下的暗区，不是物体所成的像；切回小孔模式可对比倒立实像。"
                : "小孔只允许各物点的一小束光沿直线通过。来自不同物点的光在孔处交叉，在屏上形成倒像；孔足够小时，孔形不决定像形。";
            if (_win.ActiveRoute == 2) { _win.TelemetryReadout = "Ch2 光现象 | 小孔孔径 " + LabPresetsCatalog.Fmt1(PinholeApMm) + " mm"; }
        }

        _win.Ch2FoldLabel = SubMode == 2 ? "只换孔形" : (PaperFolded ? "展开右纸板" : "折右纸板");
        if (SubMode == 1 && PaperFolded)
        {
            _win.Ch2SummaryDetail = "镜面与光源没有移动，反射方向不变。右半纸板已折离原平面，因此板上看不到反射光迹。";
        }
        RefreshSnapshot();
        if (_win.ActiveRoute == 2 && st != null) { _win.SnapshotPreview = st.SnapshotJson; }
        if (_win.ActiveRoute == 2 && _win.Stage != null) { _win.Stage.SyncAll(); }
        BindingEngine.Flush();
    }

    public void RefreshSnapshot()
    {
        InquiryLabState st = _win.StateCh2;
        if (st == null) { return; }
        string subStr = SubMode == 0 ? "plane_mirror" : (SubMode == 1 ? "reflection_protractor" : "pinhole_shadow");
        float effInc = EffectiveIncidentDeg();
        float surfAngle = 90.0f - effInc;
        float alphaDeg = LabPresetsCatalog.PlaneMirrorVisualAngleDeg(160.0f, MirrorUCm);
        string shapeStr = PinholeShape == 0 ? "circle" : (PinholeShape == 1 ? "triangle" : "square");
        st.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch02\",\"lab_id\":\"ch02_" + subStr
            + "\",\"state\":\"" + st.MisconceptionStatus
            + "\",\"domain_state\":{\"kind\":\"optics_phenomena\",\"sub_mode\":\"" + subStr
            + "\",\"u_cm\":" + LabPresetsCatalog.Fmt1(MirrorUCm)
            + ",\"v_cm\":" + LabPresetsCatalog.Fmt1(MirrorUCm)
            + ",\"image_height_cm\":160.0,\"visual_angle_deg\":" + LabPresetsCatalog.Fmt1(alphaDeg)
            + ",\"surface_angle_deg\":" + LabPresetsCatalog.Fmt1(surfAngle)
            + ",\"incident_angle_deg\":" + LabPresetsCatalog.Fmt1(effInc)
            + ",\"reflected_angle_deg\":" + LabPresetsCatalog.Fmt1(effInc)
            + ",\"mirror_rotation_deg\":" + LabPresetsCatalog.Fmt1(MirrorRotDeg)
            + ",\"reflected_deflection_deg\":" + LabPresetsCatalog.Fmt1(2.0f * MirrorRotDeg)
            + ",\"screen_folded\":" + (PaperFolded ? "true" : "false")
            + ",\"aperture_mm\":" + LabPresetsCatalog.Fmt1(PinholeApMm)
            + ",\"aperture_shape\":\"" + shapeStr + "\"}}";
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.RecordNativeSnapshot("ch02_" + subStr, st.SnapshotJson);
        }
    }
}
