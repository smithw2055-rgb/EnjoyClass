// @aero-asset guid=69b905d7-c33b-5e1c-b341-355f9b2ea18a
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Chapter 3 Convex Lens Optics lab controller.
public class Ch3OpticsController
{
    private MainWindow _win;
    public float FCm { get; set; } = 10.0f;
    public float UCm { get; set; } = 24.0f;
    public float ScreenCm { get; set; } = 17.1f;
    public bool BlockUpper { get; set; } = false;
    public bool RayOverlay { get; set; } = true;

    public Ch3OpticsController(MainWindow win)
    {
        _win = win;
    }

    private void DispatchCore(string controlId, string eventType, float numVal, string strVal)
    {
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.DispatchAction("ch03_convex_lens", controlId, eventType, numVal, strVal);
        }
    }

    public void DispatchControl(string controlId, string eventType, float numVal, string strVal)
    {
        DispatchCore(controlId, eventType, numVal, strVal);
    }

    public void NotifyScreenDragEnd()
    {
        bool triggeredVirtual = false;
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            triggeredVirtual = _win.Tutor.CoreClient.TrackLensScreenDrag(UCm, FCm, ScreenCm);
        }
        Sync(false);
        if (triggeredVirtual && _win.Tutor != null)
        {
            _win.Tutor.NotifyVirtualImageScreenTrap();
        }
    }

    public void Wire()
    {
        if (_win.BenchCanvas != null)
        {
            _win.BenchCanvas.OnCandleDragged = (float newU) => {
                UCm = newU;
                DispatchCore("candle_u_cm", "drag_end", UCm, "");
                Sync(false);
            };
            _win.BenchCanvas.OnScreenDragged = (float newS) => {
                ScreenCm = newS;
                bool triggeredVirtual = false;
                if (_win.Tutor != null && _win.Tutor.CoreClient != null)
                {
                    triggeredVirtual = _win.Tutor.CoreClient.TrackLensScreenDrag(UCm, FCm, ScreenCm);
                }
                Sync(false);
                if (triggeredVirtual && _win.Tutor != null)
                {
                    _win.Tutor.NotifyVirtualImageScreenTrap();
                }
            };
        }
        if (_win.BtnCh3Far != null) { _win.BtnCh3Far.Click += (object s, RoutedEventArgs e) => { UCm = 26.0f; DispatchCore("candle_u_cm", "toggle", UCm, ""); Sync(true); }; }
        if (_win.BtnCh3At2F != null) { _win.BtnCh3At2F.Click += (object s, RoutedEventArgs e) => { UCm = FCm * 2.0f; DispatchCore("candle_u_cm", "toggle", UCm, ""); Sync(true); }; }
        if (_win.BtnCh3Mid != null) { _win.BtnCh3Mid.Click += (object s, RoutedEventArgs e) => { UCm = FCm * 1.5f; DispatchCore("candle_u_cm", "toggle", UCm, ""); Sync(true); }; }
        if (_win.BtnCh3Virtual != null) { _win.BtnCh3Virtual.Click += (object s, RoutedEventArgs e) => { UCm = FCm * 0.65f; DispatchCore("candle_u_cm", "toggle", UCm, ""); Sync(false); }; }
        if (_win.BtnCh3ToggleBlock != null)
        {
            _win.BtnCh3ToggleBlock.Click += (object s, RoutedEventArgs e) => {
                BlockUpper = !BlockUpper;
                _win.Ch3BlockLabel = BlockUpper ? "撤去黑纸遮挡" : "遮挡上半透镜";
                DispatchCore("black_paper_mask", "toggle", BlockUpper ? 1.0f : 0.0f, BlockUpper ? "top_half" : "none");
                Sync(false);
                if (_win.ActiveRoute == 3) { _win.BookMap.SyncSidebarFromActiveState(); }
            };
        }
        if (_win.BtnCh3ToggleRays != null)
        {
            _win.BtnCh3ToggleRays.Click += (object s, RoutedEventArgs e) => {
                RayOverlay = !RayOverlay;
                _win.Ch3RayOverlayLabel = RayOverlay ? "隐藏光路" : "光路透视";
                DispatchCore("ray_overlay", "toggle", RayOverlay ? 1.0f : 0.0f, RayOverlay ? "on" : "off");
                Sync(false);
                if (_win.ActiveRoute == 3) { _win.BookMap.SyncSidebarFromActiveState(); }
            };
        }
        if (_win.BtnCh3AutoFocus != null) { _win.BtnCh3AutoFocus.Click += (object s, RoutedEventArgs e) => { DispatchCore("auto_focus", "toggle", 1.0f, "on"); Sync(true); }; }
        if (_win.BtnCh3F8 != null) { _win.BtnCh3F8.Click += (object s, RoutedEventArgs e) => { FCm = 8.0f; DispatchCore("set_focal_cm", "toggle", FCm, ""); Sync(true); }; }
        if (_win.BtnCh3F10 != null) { _win.BtnCh3F10.Click += (object s, RoutedEventArgs e) => { FCm = 10.0f; DispatchCore("set_focal_cm", "toggle", FCm, ""); Sync(true); }; }
        if (_win.BtnCh3F12 != null) { _win.BtnCh3F12.Click += (object s, RoutedEventArgs e) => { FCm = 12.0f; DispatchCore("set_focal_cm", "toggle", FCm, ""); Sync(true); }; }
    }

    public void Sync(bool autoFocus)
    {
        float denom = UCm - FCm;
        bool isAtFocus = Math.Absf(denom) <= 0.25f;
        bool isReal = denom > 0.25f;
        float vCm = isAtFocus ? 999.0f : (UCm * FCm) / denom;
        float mag = isAtFocus ? 0.0f : (-vCm / UCm);

        if (autoFocus && isReal) { ScreenCm = Math.Clampf(vCm, 6.0f, 39.0f); }
        float blurPx = isReal ? (Math.Absf(ScreenCm - vCm) * 2.2f) : 0.0f;

        if (_win.BenchCanvas != null) { _win.BenchCanvas.SetOpticsState(FCm, UCm, ScreenCm, BlockUpper, RayOverlay); }
        if (_win.ActiveRoute == 3) { _win.Instruments.ReadInstrument(); }
        InquiryLabState st = _win.StateCh3;
        if (_win.ScreenPreview != null)
        {
            bool hiBright = st != null && st.IsHighlightActive("screen_preview_brightness");
            _win.ScreenPreview.SetPreview(isReal, mag, blurPx, BlockUpper, hiBright, isAtFocus);
        }

        if (isAtFocus)
        {
            _win.Ch3RegimeText = "成像性质：u = f 平行光射出，不成像（探照灯原理）";
            _win.Ch3DetailText = "蜡烛位于焦点处，折射光线互相平行，光屏上无法成像。";
        }
        else if (isReal)
        {
            if (UCm > FCm * 2.0f + 0.40f)
            {
                _win.Ch3RegimeText = "成像性质：倒立、缩小、实像（照相机原理）";
                _win.Ch3DetailText = "u > 2f，像距在 f 与 2f 之间。到达像点光线：" + (BlockUpper ? "10/20 条（亮度 50%）" : "20/20 条（亮度 100%）") + "。";
            }
            else if (Math.Absf(UCm - FCm * 2.0f) <= 0.40f)
            {
                _win.Ch3RegimeText = "成像性质：倒立、等大、实像（测焦距临界点）";
                _win.Ch3DetailText = "u = 2f 时 v = 2f，像与物等大，可用于测量凸透镜焦距。";
            }
            else
            {
                _win.Ch3RegimeText = "成像性质：倒立、放大、实像（投影仪原理）";
                _win.Ch3DetailText = "f < u < 2f，像距 v > 2f，放大倍数 " + LabPresetsCatalog.Fmt1(Math.Absf(mag)) + " 倍。";
            }
        }
        else
        {
            _win.Ch3RegimeText = "成像性质：正立、放大、虚像（放大镜原理）";
            _win.Ch3DetailText = "u < f 时折射光线发散，光屏承接不到实像，反向延长线汇聚成虚像。";
        }

        if (_win.ActiveRoute == 3)
        {
            _win.TelemetryReadout = "Ch3 光学 | f = " + LabPresetsCatalog.Fmt1(FCm) + " cm | u = " + LabPresetsCatalog.Fmt1(UCm) + " cm | v = " + (isAtFocus ? "无穷远" : (LabPresetsCatalog.Fmt1(vCm) + " cm"));
        }
        RefreshSnapshot();
        if (_win.ActiveRoute == 3 && st != null) { _win.SnapshotPreview = st.SnapshotJson; }
        if (_win.ActiveRoute == 3 && _win.Stage != null) { _win.Stage.SyncAll(); }
        BindingEngine.Flush();
    }

    public void RefreshSnapshot()
    {
        InquiryLabState st = _win.StateCh3;
        if (st == null) { return; }
        float denom = UCm - FCm;
        bool isAtFocus = Math.Absf(denom) <= 0.25f;
        bool isReal = denom > 0.25f;
        float vCm = isAtFocus ? 0.0f : (UCm * FCm) / denom;
        float blur = isReal ? (Math.Absf(ScreenCm - vCm) * 0.22f) : 1.0f;
        string blkStr = BlockUpper ? "top_half" : "none";
        string raysStr = BlockUpper ? "10" : "20";
        string brightStr = BlockUpper ? "0.50" : "1.00";
        st.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch03\",\"lab_id\":\"ch03_convex_lens\",\"state\":\"" + st.MisconceptionStatus
            + "\",\"domain_state\":{\"kind\":\"optics\",\"f_cm\":" + LabPresetsCatalog.Fmt1(FCm)
            + ",\"u_cm\":" + LabPresetsCatalog.Fmt1(UCm)
            + ",\"v_cm\":" + LabPresetsCatalog.Fmt1(vCm)
            + ",\"screen_x_cm\":" + LabPresetsCatalog.Fmt1(ScreenCm)
            + ",\"blur_radius\":" + LabPresetsCatalog.Fmt1(blur)
            + ",\"block_mask\":\"" + blkStr
            + "\",\"ray_overlay_on\":" + (RayOverlay ? "true" : "false")
            + ",\"rays_reaching_image\":" + raysStr
            + ",\"image_brightness_ratio\":" + brightStr
            + ",\"image_completeness\":1.0}}";
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.RecordNativeSnapshot("ch03_convex_lens", st.SnapshotJson);
        }
    }
}
