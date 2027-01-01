// @aero-asset guid=b1664192-ffb6-5fd8-8f78-e2de0efda236
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// ============================================================================
// Unified 5-Chapter High-Skeuomorphism Workbench & MotionView Rig Controller
// Drives AeroStudio-compiled stage_ch1..5.amob rigs at 60fps via AeroGUI2
// SetNodeTarget / SetNodeRotation / SetNodeScale / SetNodeOpacity APIs,
// synced with the 3-column Studio shell (design/01..05).
// ============================================================================
public class WorkbenchStageController
{
    private MainWindow _win;
    public float Ch1PressureKpa { get; set; } = 101.3f;
    public bool Ch1Pumping { get; set; } = false;
    public float Ch2FoldDeg { get; set; } = 0.0f;
    public float Ch4HeaterWatt { get; set; } = 150.0f;
    public bool Ch4MicroVisible { get; set; } = true;
    public float Ch5InclineDeg { get; set; } = 3.5f;
    public float Ch5CartNorm { get; set; } = 0.55f;

    private float _animClock = 0.0f;
    private float _valveAngleDeg = 0.0f;
    private int _selectedShelfIdx = 0;
    private bool _ch5Initialized = false;

    public WorkbenchStageController(MainWindow win)
    {
        _win = win;
    }

    public void Wire()
    {
        if (_win.LeftInquiryFlow != null)
        {
            _win.LeftInquiryFlow.OnStageSelected = (int stageIdx) => {
                InquiryLabState st = _win.ActiveState();
                if (st == null) { return; }
                if (stageIdx == 0) { st.StageIndex = 0; st.BeginStreamMessage("第 1 步 · 先做猜想预测，再动手调整实验条件进行验证。", "探究指引"); }
                else if (stageIdx == 1) { st.StageIndex = st.StageIndex < 1 ? 1 : st.StageIndex; st.BeginStreamMessage("第 2 步 · 拖动画面中的 3D 线框器具或下方滑块，观察读数与曲线变化。", "探究指引"); }
                else if (stageIdx == 2) { st.StageIndex = st.StageIndex < 2 ? 2 : st.StageIndex; st.BeginStreamMessage("第 3 步 · 对比两类控制变量，试着在下方输入框用自己的话解释因果。", "探究指引"); }
                else if (_win.Tutor != null) { _win.Tutor.OpenTransferModal(); return; }
                if (_win.BookMap != null) { _win.BookMap.SyncSidebarFromActiveState(); }
                SyncAll();
            };
        }
        if (_win.LeftApparatusShelf != null)
        {
            _win.LeftApparatusShelf.OnItemClicked = (int idx) => {
                _selectedShelfIdx = idx;
                HandleShelfClick(idx);
            };
        }
        if (_win.RightChartCard != null)
        {
            _win.RightChartCard.OnTimeScrubbed = (float tVal) => {
                if (_win.ActiveRoute == 4)
                {
                    _win.Ch4.VisualDone = true;
                    if (_win.Ch4.SubMode == 1)
                    {
                        _win.Ch4.PressureKpa = Math.Clampf(50.0f + (tVal / 120.0f) * 100.0f, 50.0f, 150.0f);
                        _win.Ch4.DispatchControl("set_pressure_kpa", "drag_end", _win.Ch4.PressureKpa, "");
                    }
                    else
                    {
                        _win.Ch4.TimeSec = Math.Clampf(tVal, 0.0f, 120.0f);
                        _win.Ch4.DispatchControl("set_time_s", "drag_end", _win.Ch4.TimeSec, "");
                    }
                    _win.Ch4.Sync();
                    SyncAll();
                }
                else if (_win.ActiveRoute == 5)
                {
                    _win.Ch5.Playing = false;
                    _win.Ch5PlayLabel = "播放";
                    _win.Ch5.DispatchControl("scrub_time_s", "drag_end", tVal, "");
                    _win.Ch5.SyncAtTime(tVal);
                    SyncAll();
                }
            };
        }
        if (_win.DockSliderA != null)
        {
            _win.DockSliderA.ValueChanged = (float v) => { HandleDockSlider(0, v); };
        }
        if (_win.DockSliderB != null)
        {
            _win.DockSliderB.ValueChanged = (float v) => { HandleDockSlider(1, v); };
        }
        if (_win.DockSliderC != null)
        {
            _win.DockSliderC.ValueChanged = (float v) => { HandleDockSlider(2, v); };
        }
        if (_win.BtnDockPrimary != null)
        {
            _win.BtnDockPrimary.Click += (object s, RoutedEventArgs e) => { HandleDockPrimary(); };
        }
        if (_win.BtnDockSecondary != null)
        {
            _win.BtnDockSecondary.Click += (object s, RoutedEventArgs e) => { HandleDockSecondary(); };
        }
        if (_win.BtnDockReset != null)
        {
            _win.BtnDockReset.Click += (object s, RoutedEventArgs e) => { HandleDockReset(); };
        }

        if (_win.StageOverlay != null)
        {
            _win.StageOverlay.OnCh1ForkOrBallClicked = () => {
                _win.Ch1.SetForkVibrating(!_win.Ch1.Playing, true);
            };
            _win.StageOverlay.OnCh1PressureDragged = (float kpa) => {
                Ch1PressureKpa = Math.Clampf(kpa, 0.0f, 101.3f);
                Ch1Pumping = false;
                _win.Ch1.DispatchPressureCore(Ch1PressureKpa);
                _win.Ch1.PushLiveAudioParams();
                _win.Ch1.Sync();
            };
            _win.StageOverlay.OnCh2IncidentDragged = (float deg) => {
                _win.Ch2.SubMode = 1;
                // deg is laser world angle left of vertical (= 90 - ReflectSurfDeg), staying locked to cursor even when mirror rotates
                _win.Ch2.ReflectSurfDeg = Math.Clampf(90.0f - deg, 1.0f, 89.0f);
                _win.Ch2.VisualDone = true;
                _win.Ch2.DispatchControl("incident_angle_deg", "drag_end", _win.Ch2.EffectiveIncidentDeg(), "");
                _win.Ch2.Sync();
                SyncAll();
            };
            _win.StageOverlay.OnCh2FoldDragged = (float fold) => {
                Ch2FoldDeg = Math.Clampf(fold, 0.0f, 75.0f);
                _win.Ch2.PaperFolded = Ch2FoldDeg > 6.0f;
                _win.Ch2.VisualDone = true;
                _win.Ch2.DispatchControl("paper_fold_btn", "toggle", _win.Ch2.PaperFolded ? 1.0f : 0.0f, _win.Ch2.PaperFolded ? "on" : "off");
                _win.Ch2.Sync();
                SyncAll();
            };
            _win.StageOverlay.OnCh3ObjectDragged = (float u) => {
                _win.Ch3.UCm = u;
                _win.Ch3.DispatchControl("candle_u_cm", "drag_end", u, "");
                _win.Ch3.Sync(false);
                SyncAll();
            };
            _win.StageOverlay.OnCh3ScreenDragged = (float sc) => {
                _win.Ch3.ScreenCm = sc;
                _win.Ch3.Sync(false);
                SyncAll();
            };
            _win.StageOverlay.OnCh3ScreenDragEnded = () => {
                _win.Ch3.NotifyScreenDragEnd();
                SyncAll();
            };
            _win.StageOverlay.OnCh3OccluderClicked = () => {
                _win.Ch3.BlockUpper = !_win.Ch3.BlockUpper;
                _win.Ch3BlockLabel = _win.Ch3.BlockUpper ? "撤去黑纸遮挡" : "遮挡上半透镜";
                _win.Ch3.DispatchControl("black_paper_mask", "toggle", _win.Ch3.BlockUpper ? 1.0f : 0.0f, _win.Ch3.BlockUpper ? "top_half" : "none");
                _win.Ch3.Sync(false);
                if (_win.ActiveRoute == 3) { _win.BookMap.SyncSidebarFromActiveState(); }
                SyncAll();
            };
            _win.StageOverlay.OnCh4HeaterToggled = () => {
                _win.Ch4.HeaterOn = !_win.Ch4.HeaterOn;
                _win.Ch4.VisualDone = true;
                _win.Ch4.DispatchControl("toggle_heater", "toggle", _win.Ch4.HeaterOn ? 1.0f : 0.0f, _win.Ch4.HeaterOn ? "on" : "off");
                _win.Ch4.Sync();
                SyncAll();
            };
            _win.StageOverlay.OnCh5AngleDragged = (float ang) => {
                Ch5InclineDeg = Math.Clampf(ang, 1.5f, 12.0f);
                _win.Ch5.InclineDeg = Ch5InclineDeg;
                if (_win.Ch5.Mode != 2) { _win.Ch5.ApplyMode(2); }
                else { _win.Ch5.SyncAtTime(_win.Ch5.TSec); }
                SyncAll();
            };
            _win.StageOverlay.OnCh5CartDragged = (float norm) => {
                Ch5CartNorm = Math.Clampf(norm, 0.0f, 1.0f);
                if (_win.Ch5.Mode == 3)
                {
                    _win.Ch5.RecordFreeDragPos(Ch5CartNorm * 25.0f);
                    SyncAll();
                    return;
                }
                _win.Ch5.Playing = false;
                _win.Ch5PlayLabel = "播放";
                float targetT = Ch5CartNorm * _win.Ch5.TMax;
                _win.Ch5.DispatchControl("scrub_time_s", "drag_end", targetT, "");
                _win.Ch5.SyncAtTime(targetT);
                SyncAll();
            };
        }

        if (_win.ThermalCanvas != null)
        {
            _win.ThermalCanvas.OnZoneSelected = (int zoneIdx) => {
                _win.Ch4.MagZone = zoneIdx;
                _win.Ch4.VisualDone = true;
                _win.Ch4.DispatchControl("magnifier_zone", "toggle", (float)zoneIdx, zoneIdx == 0 ? "zone_a_gap" : "zone_b_cloud");
                _win.Ch4.Sync();
                SyncAll();
            };
            _win.ThermalCanvas.OnPressureToggle = () => {
                _win.Ch4.PressureKpa = _win.Ch4.PressureKpa < 80.0f ? 101.3f : 58.0f;
                _win.Ch4.VisualDone = true;
                _win.Ch4.DispatchControl("set_pressure_kpa", "drag_end", _win.Ch4.PressureKpa, "");
                _win.Ch4.Sync();
                SyncAll();
            };
        }
    }

    private void HandleShelfClick(int idx)
    {
        int r = _win.ActiveRoute;
        if (r == 1)
        {
            if (idx == 0) { _win.Ch1.SetSubMode(0); _win.Ch1.TriggerPluckOrTone(0); }
            else if (idx == 1) { _win.Ch1.SetSubMode(1); _win.Ch1.TriggerPluckOrTone(5); }
            else if (idx == 2) { _win.Ch1.SetSubMode(2); _win.Ch1.TriggerPluckOrTone(3); }
            else if (idx == 3) { _win.Ch1.SetSubMode(2); _win.Ch1.TriggerPluckOrTone(4); }
            else if (idx == 4) { _win.Ch1.SetSubMode(2); _win.Ch1.ToggleMicCapture(); }
            else { _win.Ch1.SetSubMode(2); _win.Ch1.CycleCompareMode(); }
        }
        else if (r == 2)
        {
            if (idx == 0 || idx == 1 || idx == 2) { _win.Ch2.SetSubMode(1); }
            else if (idx == 3) { _win.Ch2.SetSubMode(0); }
            else { _win.Ch2.SetSubMode(2); }
        }
        else if (r == 3)
        {
            if (idx == 0) { _win.Ch3.UCm = 25.0f; _win.Ch3.DispatchControl("candle_u_cm", "toggle", 25.0f, ""); _win.Ch3.Sync(true); }
            else if (idx == 1)
            {
                _win.Ch3.RayOverlay = !_win.Ch3.RayOverlay;
                _win.Ch3RayOverlayLabel = _win.Ch3.RayOverlay ? "隐藏光路" : "光路透视";
                _win.Ch3.DispatchControl("ray_overlay", "toggle", _win.Ch3.RayOverlay ? 1.0f : 0.0f, _win.Ch3.RayOverlay ? "on" : "off");
                _win.Ch3.Sync(false);
            }
            else if (idx == 2)
            {
                _win.Ch3.BlockUpper = !_win.Ch3.BlockUpper;
                _win.Ch3BlockLabel = _win.Ch3.BlockUpper ? "撤去黑纸遮挡" : "遮挡上半透镜";
                _win.Ch3.DispatchControl("black_paper_mask", "toggle", _win.Ch3.BlockUpper ? 1.0f : 0.0f, _win.Ch3.BlockUpper ? "top_half" : "none");
                _win.Ch3.Sync(false);
            }
            else if (idx == 3) { _win.Ch3.DispatchControl("auto_focus", "toggle", 1.0f, "on"); _win.Ch3.Sync(true); }
            else if (idx == 4) { _win.Ch3.FCm = 8.0f; _win.Ch3.DispatchControl("set_focal_cm", "toggle", 8.0f, ""); _win.Ch3.Sync(true); }
            else { _win.Ch3.FCm = 12.0f; _win.Ch3.DispatchControl("set_focal_cm", "toggle", 12.0f, ""); _win.Ch3.Sync(true); }
        }
        else if (r == 4)
        {
            if (idx == 0) { _win.Ch4.HeaterOn = !_win.Ch4.HeaterOn; _win.Ch4.DispatchControl("toggle_heater", "toggle", _win.Ch4.HeaterOn ? 1.0f : 0.0f, _win.Ch4.HeaterOn ? "on" : "off"); _win.Ch4.Sync(); }
            else if (idx == 1) { _win.Ch4.SetSubMode(_win.Ch4.SubMode == 1 ? 0 : 1); }
            else if (idx == 2) { _win.Ch4.SetSubMode(_win.Ch4.SubMode == 2 ? 0 : 2); }
            else if (idx == 3) { _win.Ch4.ShowHypoPlateau(); }
            else if (idx == 4) { _win.Ch4.SubMode = 0; _win.Ch4.Substance = 2; _win.Ch4.DispatchControl("set_substance", "toggle", 2.0f, "paraffin"); _win.Ch4.Sync(); }
            else if (idx == 5) { Ch4MicroVisible = !Ch4MicroVisible; }
        }
        else if (r == 5)
        {
            if (idx == 0) { _win.Ch5.Playing = !_win.Ch5.Playing; _win.Ch5PlayLabel = _win.Ch5.Playing ? "暂停" : "播放"; }
            else if (idx == 1) { Ch5InclineDeg = Ch5InclineDeg < 7.0f ? 9.5f : 3.5f; _win.Ch5.InclineDeg = Ch5InclineDeg; _win.Ch5.ApplyMode(2); }
            else if (idx == 2) { _win.Ch5.ApplyMode(2); _win.Ch5.SyncAtTime(4.0f); }
            else if (idx == 3) { _win.Ch5.ApplyMode(3); _win.Ch5.SyncAtTime(5.0f); }
            else if (idx == 4) { _win.Ch5.ApplyMode(0); _win.Ch5.SyncAtTime(3.0f); }
            else { _win.Ch5.ApplyMode(1); _win.Ch5.SyncAtTime(4.0f); }
        }
        SyncAll();
    }

    private void HandleDockSlider(int slot, float v)
    {
        int r = _win.ActiveRoute;
        if (r == 1)
        {
            if (_win.Ch1.SubMode == 1)
            {
                if (slot == 0)
                {
                    Ch1PressureKpa = Math.Clampf(v, 0.0f, 101.3f);
                    Ch1Pumping = false;
                    _win.Ch1.DispatchPressureCore(Ch1PressureKpa);
                    _win.Ch1.PushLiveAudioParams();
                    _win.Ch1.Sync();
                }
                else if (slot == 1)
                {
                    _win.Ch1.AmpNorm = Math.Clampf(v / 100.0f, 0.15f, 1.0f);
                    _win.Ch1.DispatchAmpCore(_win.Ch1.AmpNorm, "drag_end");
                    _win.Ch1.PushLiveAudioParams();
                    _win.Ch1.Sync();
                }
            }
            else
            {
                if (slot == 0)
                {
                    _win.Ch1.AmpNorm = Math.Clampf(v / 100.0f, 0.15f, 1.0f);
                    _win.Ch1.DispatchAmpCore(_win.Ch1.AmpNorm, "drag_end");
                    _win.Ch1.PushLiveAudioParams();
                    _win.Ch1.Sync();
                }
                else if (slot == 1)
                {
                    _win.Ch1.FreqHz = Math.Clampf(v, 150.0f, 1000.0f);
                    _win.Ch1.DispatchFreqCore(_win.Ch1.FreqHz, "drag_end");
                    _win.Ch1.PushLiveAudioParams();
                    _win.Ch1.Sync();
                }
            }
        }
        else if (r == 2)
        {
            _win.Ch2.VisualDone = true;
            if (_win.Ch2.SubMode == 0)
            {
                if (slot == 0)
                {
                    _win.Ch2.MirrorUCm = Math.Clampf(v, 40.0f, 320.0f);
                    _win.Ch2.DispatchControl("mirror_u_cm", "drag_end", _win.Ch2.MirrorUCm, "");
                    _win.Ch2.Sync();
                }
            }
            else if (_win.Ch2.SubMode == 2)
            {
                if (slot == 0)
                {
                    _win.Ch2.PinholeApMm = Math.Clampf(v, 1.0f, 40.0f);
                    _win.Ch2.ShadowCompare = false;
                    _win.Ch2.DispatchControl("pinhole_aperture_slider", "drag_end", _win.Ch2.PinholeApMm, "");
                    _win.Ch2.Sync();
                }
            }
            else if (slot == 0)
            {
                _win.Ch2.ReflectSurfDeg = Math.Clampf(90.0f + _win.Ch2.MirrorRotDeg - v, 1.0f, 89.0f);
                _win.Ch2.DispatchControl("incident_angle_deg", "drag_end", _win.Ch2.EffectiveIncidentDeg(), "");
                _win.Ch2.Sync();
            }
            else if (slot == 1)
            {
                Ch2FoldDeg = Math.Clampf(v, 0.0f, 75.0f);
                _win.Ch2.PaperFolded = Ch2FoldDeg > 6.0f;
                _win.Ch2.DispatchControl("paper_fold_btn", "toggle", _win.Ch2.PaperFolded ? 1.0f : 0.0f, _win.Ch2.PaperFolded ? "on" : "off");
                _win.Ch2.Sync();
            }
            else
            {
                _win.Ch2.MirrorRotDeg = Math.Clampf(v, -20.0f, 20.0f);
                _win.Ch2.DispatchControl("mirror_rotate_knob", "drag_end", _win.Ch2.MirrorRotDeg, "");
                _win.Ch2.Sync();
            }
        }
        else if (r == 3)
        {
            if (slot == 0) { _win.Ch3.UCm = v; _win.Ch3.DispatchControl("candle_u_cm", "drag_end", v, ""); _win.Ch3.Sync(false); }
            else if (slot == 1) { _win.Ch3.FCm = v; _win.Ch3.DispatchControl("set_focal_cm", "drag_end", v, ""); _win.Ch3.Sync(true); }
            else { _win.Ch3.ScreenCm = v; _win.Ch3.Sync(false); }
        }
        else if (r == 4)
        {
            _win.Ch4.VisualDone = true;
            if (_win.Ch4.SubMode == 1)
            {
                if (slot == 0)
                {
                    _win.Ch4.PressureKpa = Math.Clampf(v, 50.0f, 150.0f);
                    _win.Ch4.DispatchControl("set_pressure_kpa", "drag_end", _win.Ch4.PressureKpa, "");
                    _win.Ch4.Sync();
                }
            }
            else if (_win.Ch4.SubMode == 2)
            {
                if (slot == 0)
                {
                    _win.Ch4.MagZone = v >= 0.5f ? 1 : 0;
                    _win.Ch4.DispatchControl("magnifier_zone", "toggle", (float)_win.Ch4.MagZone, _win.Ch4.MagZone == 0 ? "zone_a_gap" : "zone_b_cloud");
                    _win.Ch4.Sync();
                }
            }
            else if (slot == 0)
            {
                _win.Ch4.TimeSec = v;
                _win.Ch4.DispatchControl("set_time_s", "drag_end", v, "");
                _win.Ch4.Sync();
            }
            else if (slot == 1)
            {
                Ch4HeaterWatt = v;
                _win.Ch4.HeaterWatt = v > 5.0f ? v : 150.0f;
                _win.Ch4.HeaterOn = v > 5.0f;
                _win.Ch4.DispatchControl("toggle_heater", "toggle", _win.Ch4.HeaterOn ? 1.0f : 0.0f, _win.Ch4.HeaterOn ? "on" : "off");
                _win.Ch4.Sync();
            }
            else
            {
                _win.Ch4.PressureKpa = v;
                _win.Ch4.DispatchControl("set_pressure_kpa", "drag_end", v, "");
                _win.Ch4.Sync();
            }
        }
        else if (r == 5)
        {
            if (slot == 0)
            {
                Ch5InclineDeg = Math.Clampf(v, 1.5f, 12.0f);
                _win.Ch5.InclineDeg = Ch5InclineDeg;
                if (_win.Ch5.Mode != 2) { _win.Ch5.ApplyMode(2); }
                else { _win.Ch5.SyncAtTime(_win.Ch5.TSec); }
            }
            else
            {
                _win.Ch5.Playing = false;
                _win.Ch5PlayLabel = "播放";
                _win.Ch5.DispatchControl("scrub_time_s", "drag_end", v, "");
                _win.Ch5.SyncAtTime(v);
            }
        }
        SyncAll();
    }

    private void HandleDockPrimary()
    {
        int r = _win.ActiveRoute;
        if (r == 1)
        {
            if (_win.Ch1.SubMode == 1)
            {
                Ch1Pumping = !Ch1Pumping;
                if (Ch1PressureKpa <= 1.0f) { Ch1PressureKpa = 101.3f; Ch1Pumping = false; }
                _win.Ch1.DispatchPressureCore(Ch1PressureKpa);
                _win.Ch1.PushLiveAudioParams();
                _win.Ch1.Sync();
            }
            else
            {
                _win.Ch1.ToggleAudioPlayback();
            }
        }
        else if (r == 2)
        {
            if (_win.Ch2.SubMode == 0)
            {
                _win.Ch2.VisualDone = true;
                _win.StateCh2.SetHighlight("mirror_ruler_height", "pulse_blue", 3.0f);
                _win.Ch2.DispatchControl("mirror_ruler_check", "toggle", 1.0f, "on");
                _win.Ch2.Sync();
            }
            else if (_win.Ch2.SubMode == 2)
            {
                _win.Ch2.ToggleEvidence();
            }
            else
            {
                Ch2FoldDeg = Ch2FoldDeg > 6.0f ? 0.0f : 48.0f;
                _win.Ch2.PaperFolded = Ch2FoldDeg > 6.0f;
                _win.Ch2.VisualDone = true;
                _win.Ch2.DispatchControl("paper_fold_btn", "toggle", _win.Ch2.PaperFolded ? 1.0f : 0.0f, _win.Ch2.PaperFolded ? "on" : "off");
                _win.Ch2.Sync();
            }
        }
        else if (r == 3)
        {
            _win.Ch3.RayOverlay = !_win.Ch3.RayOverlay;
            _win.Ch3RayOverlayLabel = _win.Ch3.RayOverlay ? "隐藏光路" : "光路透视";
            _win.Ch3.DispatchControl("ray_overlay", "toggle", _win.Ch3.RayOverlay ? 1.0f : 0.0f, _win.Ch3.RayOverlay ? "on" : "off");
            _win.Ch3.Sync(false);
        }
        else if (r == 4)
        {
            if (_win.Ch4.SubMode == 1)
            {
                _win.Ch4.PressureKpa = _win.Ch4.PressureKpa < 80.0f ? 101.3f : 58.0f;
                _win.Ch4.VisualDone = true;
                _win.Ch4.DispatchControl("set_pressure_kpa", "drag_end", _win.Ch4.PressureKpa, "");
                _win.Ch4.Sync();
            }
            else if (_win.Ch4.SubMode == 2)
            {
                _win.Ch4.MagZone = _win.Ch4.MagZone == 0 ? 1 : 0;
                _win.Ch4.VisualDone = true;
                _win.Ch4.DispatchControl("magnifier_zone", "toggle", (float)_win.Ch4.MagZone, _win.Ch4.MagZone == 0 ? "zone_a_gap" : "zone_b_cloud");
                _win.Ch4.Sync();
            }
            else
            {
                Ch4MicroVisible = !Ch4MicroVisible;
            }
        }
        else if (r == 5)
        {
            if (_win.Ch5.TSec >= _win.Ch5.TMax - 0.05f) { _win.Ch5.SyncAtTime(0.0f); }
            _win.Ch5.Playing = !_win.Ch5.Playing;
            _win.Ch5PlayLabel = _win.Ch5.Playing ? "暂停" : "播放";
        }
        SyncAll();
    }

    private void HandleDockSecondary()
    {
        int r = _win.ActiveRoute;
        if (r == 1)
        {
            if (_win.Ch1.SubMode == 1)
            {
                _win.Ch1.ToggleAudioPlayback();
            }
            else if (_win.Ch1.SubMode == 2)
            {
                _win.Ch1.ToggleMicCapture();
            }
            else
            {
                _win.Ch1.SetForkVibrating(!_win.Ch1.Playing, true);
            }
        }
        else if (r == 2) { _win.Ch2.SetSubMode((_win.Ch2.SubMode + 1) % 3); }
        else if (r == 3)
        {
            _win.Ch3.BlockUpper = !_win.Ch3.BlockUpper;
            _win.Ch3BlockLabel = _win.Ch3.BlockUpper ? "撤去黑纸遮挡" : "遮挡上半透镜";
            _win.Ch3.DispatchControl("black_paper_mask", "toggle", _win.Ch3.BlockUpper ? 1.0f : 0.0f, _win.Ch3.BlockUpper ? "top_half" : "none");
            _win.Ch3.Sync(false);
        }
        else if (r == 4)
        {
            if (_win.Ch4.SubMode == 0)
            {
                _win.Ch4.Substance = _win.Ch4.Substance == 2 ? 1 : 2;
                _win.Ch4.DispatchControl("set_substance", "toggle", (float)_win.Ch4.Substance, _win.Ch4.Substance == 2 ? "paraffin" : "hypo");
                _win.Ch4.Sync();
            }
            else
            {
                _win.Ch4.SetSubMode((_win.Ch4.SubMode + 1) % 3);
            }
        }
        else if (r == 5)
        {
            int cur = _win.Ch5.Mode;
            int next = cur == 2 ? 1 : (cur == 1 ? 0 : (cur == 0 ? 4 : (cur == 4 ? 3 : 2)));
            _win.Ch5.ApplyMode(next);
        }
        SyncAll();
    }

    private void HandleDockReset()
    {
        int r = _win.ActiveRoute;
        if (r == 1)
        {
            _win.Ch1.FreqHz = 440.0f;
            _win.Ch1.AmpNorm = 0.60f;
            _win.Ch1.Playing = true;
            _win.Ch1.BouncePhase = 0.18f;
            _win.Ch1PlayLabel = "捏住停振";
            Ch1PressureKpa = 101.3f;
            Ch1Pumping = false;
            _win.Ch1.DispatchPressureCore(101.3f);
            _win.Ch1.StopAudioAndMicSilent();
            _win.Ch1.Sync();
        }
        else if (r == 2) { _win.Ch2.MirrorRotDeg = 0.0f; _win.Ch2.ReflectSurfDeg = 50.0f; Ch2FoldDeg = 0.0f; _win.Ch2.PaperFolded = false; _win.Ch2.SetSubMode(1); _win.Ch2.DispatchControl("incident_angle_deg", "drag_end", 40.0f, ""); }
        else if (r == 3) { _win.Ch3.FCm = 10.0f; _win.Ch3.UCm = 25.0f; _win.Ch3.BlockUpper = false; _win.Ch3.RayOverlay = true; _win.Ch3BlockLabel = "遮挡上半透镜"; _win.Ch3RayOverlayLabel = "隐藏光路"; _win.Ch3.Sync(true); }
        else if (r == 4) { _win.Ch4.AutoPlaying = false; _win.Ch4PlayLabel = "自动加热"; _win.Ch4.PressureKpa = 101.3f; _win.Ch4.HeaterWatt = 150.0f; Ch4HeaterWatt = 150.0f; Ch4MicroVisible = true; _win.Ch4.ShowHypoPlateau(); }
        else if (r == 5) { Ch5InclineDeg = 3.5f; _win.Ch5.InclineDeg = 3.5f; _win.Ch5.Playing = false; _win.Ch5PlayLabel = "播放"; _win.Ch5.ApplyMode(2); _win.Ch5.SyncAtTime(0.0f); }
        SyncAll();
    }

    public void OnRouteChanged(int route)
    {
        if (route < 1 || route > 5) { return; }
        _selectedShelfIdx = 0;

        // Default Ch2 to Reflection Law (matches design/02) and Ch4 to Hypo 48C plateau (matches design/04)
        if (route == 2 && _win.Ch2.SubMode == 0 && !_win.Ch2.VisualDone)
        {
            _win.Ch2.ReflectSurfDeg = 50.0f;
            _win.Ch2.MirrorRotDeg = 0.0f;
            _win.Ch2.SetSubMode(1);
        }
        if (route == 4 && _win.Ch4.SubMode == 0 && _win.Ch4.Substance == 0 && !_win.Ch4.VisualDone)
        {
            _win.Ch4.Substance = 1;
            _win.Ch4.TimeSec = 60.0f;
            _win.Ch4.HeaterOn = true;
            _win.Ch4.Sync();
        }
        if (route == 5 && !_ch5Initialized)
        {
            _ch5Initialized = true;
            _win.Ch5.ApplyMode(2);
            _win.Ch5.SyncAtTime(4.0f);
        }

        // Hide legacy photorealistic AMOB sprites; unified 3D wireframe apparatus renders in StudioStageOverlay
        if (_win.StageRigCh1 != null) { _win.StageRigCh1.Visibility = Visibility.Collapsed; }
        if (_win.StageRigCh2 != null) { _win.StageRigCh2.Visibility = Visibility.Collapsed; }
        if (_win.StageRigCh3 != null) { _win.StageRigCh3.Visibility = Visibility.Collapsed; }
        if (_win.StageRigCh4 != null) { _win.StageRigCh4.Visibility = Visibility.Collapsed; }
        if (_win.StageRigCh5 != null) { _win.StageRigCh5.Visibility = Visibility.Collapsed; }

        SyncAll();
    }

    public void SyncAll()
    {
        int r = _win.ActiveRoute;
        if (r < 1 || r > 5) { return; }

        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint amber = ParseUtil.ParseColor("#FFF59E38");
        uint emerald = ParseUtil.ParseColor("#FF2DD4BF");
        uint white = ParseUtil.ParseColor("#FFEFFFFF");

        // 1. Left column: Vertical Inquiry Flow + Apparatus Shelf + Live Telemetry
        InquiryLabState st = _win.ActiveState();
        if (_win.LeftInquiryFlow != null && st != null)
        {
            _win.LeftInquiryFlow.SetStage(st.StageIndex, st.MisconceptionStatus);
        }
        if (r == 1 && _win.Ch1 != null)
        {
            _selectedShelfIdx = _win.Ch1.SubMode == 0 ? 0 : (_win.Ch1.SubMode == 1 ? 1 : (_win.Ch1.MicLive ? 4 : (_win.Ch1.Timbre == 3 ? 2 : (_win.Ch1.Timbre == 4 ? 3 : 5))));
        }
        if (_win.LeftApparatusShelf != null)
        {
            _win.LeftApparatusShelf.SetChapter(r, _selectedShelfIdx);
        }

        // Switch between high-skeuomorphism MotionView+Overlay stage vs specialized sub-mode canvases
        bool useCh1Scope = (r == 1 && _win.Ch1.SubMode == 2);
        bool useAltSubCanvas = useCh1Scope || (r == 2 && _win.Ch2.SubMode != 1) || (r == 4 && _win.Ch4.SubMode != 0);
        if (_win.PrimaryRigHost != null) { _win.PrimaryRigHost.Visibility = useAltSubCanvas ? Visibility.Collapsed : Visibility.Visible; }
        if (_win.ScopeCanvas != null) { _win.ScopeCanvas.Visibility = useCh1Scope ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.AltLightCanvas != null) { _win.AltLightCanvas.Visibility = (r == 2 && _win.Ch2.SubMode != 1) ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.AltThermalCanvas != null) { _win.AltThermalCanvas.Visibility = (r == 4 && _win.Ch4.SubMode != 0) ? Visibility.Visible : Visibility.Collapsed; }

        // 2. Per-chapter telemetry, bottom dock sliders, right chart, and stage overlay sync
        if (r == 1)
        {
            int sub = _win.Ch1.SubMode;
            float ampMm = _win.Ch1.AmpNorm * 2.0f;
            float rawDb = LabPresetsCatalog.ComputeBellJarDb(Ch1PressureKpa, 75.0f);
            float db = Ch1PressureKpa <= 0.001f ? 0.0f : Math.Clampf(rawDb + 8.6858896f * LabPresetsCatalog.Ln(_win.Ch1.AmpNorm), 0.0f, 120.0f);
            float bounceDeg = ComputeCh1BounceDeg();

            if (_win.ActiveRoute == 1 && sub == 1)
            {
                _win.TelemetryReadout = LabPresetsCatalog.Fmt1(Ch1PressureKpa) + " kPa · " + LabPresetsCatalog.Fmt1(db) + " dB";
                _win.Instruments.ReadInstrument();
            }

            if (_win.LeftTelemetryCard != null)
            {
                if (sub == 0)
                {
                    _win.LeftTelemetryCard.SetRows4(
                        "音叉频率 f", LabPresetsCatalog.Fmt1(_win.Ch1.FreqHz) + " Hz", cyan,
                        "叉臂振幅 A", LabPresetsCatalog.Fmt1(_win.Ch1.Playing ? ampMm : 0.0f) + " mm", amber,
                        "振动状态", _win.Ch1.Playing ? "自由振动" : "已按住停振", emerald,
                        "发声状态", (_win.Ch1.Playing && _win.Ch1.AudioOutOn) ? "同步发声中" : (_win.Ch1.Playing ? "扬声器静音" : "停振静音"), white);
                }
                else if (sub == 1)
                {
                    float densityPct = Math.Clampf((Ch1PressureKpa / 101.3f) * 100.0f, 0.0f, 100.0f);
                    _win.LeftTelemetryCard.SetRows4(
                        "罩内气压 P", LabPresetsCatalog.Fmt1(Ch1PressureKpa) + " kPa", cyan,
                        "罩外声级 L", LabPresetsCatalog.Fmt1(db) + " dB", amber,
                        "空气介质比", LabPresetsCatalog.Fmt1(densityPct) + " %", emerald,
                        "罩内铃锤", "持续敲击中", white);
                }
                else if (_win.Ch1.MicLive)
                {
                    _win.LeftTelemetryCard.SetRows4(
                        "人声基频 f0", _win.Ch1.MicVoiced ? (LabPresetsCatalog.Fmt1(_win.Ch1.MicPitchHz) + " Hz") : "待发声", cyan,
                        "采得振幅", LabPresetsCatalog.Fmt1(_win.Ch1.MicRmsPct) + " %", amber,
                        "实测声级 L", LabPresetsCatalog.Fmt1(_win.Ch1.MicDb) + " dB", emerald,
                        "采集来源", _win.Ch1.VoiceSourceTag == "mic" ? "真实麦克风" : "演示人声", white);
                }
                else
                {
                    _win.LeftTelemetryCard.SetRows4(
                        "当前声源", _win.Ch1.SourceNameCn(), cyan,
                        "振动频率 f", LabPresetsCatalog.Fmt1(_win.Ch1.FreqHz) + " Hz", amber,
                        "响度振幅 A", LabPresetsCatalog.Fmt1(_win.Ch1.AmpNorm * 100.0f) + " %", emerald,
                        "10ms周期数", LabPresetsCatalog.Fmt1(_win.Ch1.FreqHz * 0.010f) + " 次", white);
                }
            }

            if (sub == 1)
            {
                if (_win.DockSliderA != null) { _win.DockSliderA.Visibility = Visibility.Visible; _win.DockSliderA.Configure("罩内气压 P", "kPa", 0.0f, 101.3f, 0.5f, Ch1PressureKpa); }
                if (_win.DockSliderB != null) { _win.DockSliderB.Visibility = Visibility.Visible; _win.DockSliderB.Configure("电铃激励", "%", 15.0f, 100.0f, 1.0f, _win.Ch1.AmpNorm * 100.0f); }
                if (_win.DockSliderC != null) { _win.DockSliderC.Visibility = Visibility.Collapsed; }
                _win.DockPrimaryLabel = Ch1Pumping ? "停止抽气" : (Ch1PressureKpa < 2.0f ? "泄压复原" : "开始抽气");
                _win.DockSecondaryLabel = _win.Ch1.AudioOutOn ? "静音电铃" : "试听电铃";
            }
            else if (sub == 2)
            {
                if (_win.DockSliderA != null) { _win.DockSliderA.Visibility = Visibility.Visible; _win.DockSliderA.Configure("响度 (振幅)", "%", 15.0f, 100.0f, 1.0f, _win.Ch1.AmpNorm * 100.0f); }
                if (_win.DockSliderB != null) { _win.DockSliderB.Visibility = Visibility.Visible; _win.DockSliderB.Configure("音调 (频率)", "Hz", 150.0f, 1000.0f, 1.0f, _win.Ch1.FreqHz); }
                if (_win.DockSliderC != null) { _win.DockSliderC.Visibility = Visibility.Collapsed; }
                _win.DockPrimaryLabel = _win.Ch1.Timbre == 3
                    ? (_win.Ch1.RulerPluckActive ? "静音" : "再拨钢尺")
                    : (_win.Ch1.AudioOutOn ? "静音停止" : "发声试听");
                _win.DockSecondaryLabel = _win.Ch1.MicLive ? "停止采集" : "采集人声";
            }
            else
            {
                if (_win.DockSliderA != null) { _win.DockSliderA.Visibility = Visibility.Visible; _win.DockSliderA.Configure("打击力度 (振幅)", "%", 15.0f, 100.0f, 1.0f, _win.Ch1.AmpNorm * 100.0f); }
                if (_win.DockSliderB != null) { _win.DockSliderB.Visibility = Visibility.Visible; _win.DockSliderB.Configure("音叉频率 (音调)", "Hz", 150.0f, 1000.0f, 1.0f, _win.Ch1.FreqHz); }
                if (_win.DockSliderC != null) { _win.DockSliderC.Visibility = Visibility.Collapsed; }
                _win.DockPrimaryLabel = (_win.Ch1.Playing && _win.Ch1.AudioOutOn) ? "静音" : "敲响试听";
                _win.DockSecondaryLabel = _win.Ch1.Playing ? "捏住停振" : "恢复振动";
            }

            if (_win.RightChartCard != null)
            {
                _win.RightChartCard.Chapter = 1;
                _win.RightChartCard.FreqHz = _win.Ch1.FreqHz;
                _win.RightChartCard.SoundActive = (sub == 0) ? _win.Ch1.Playing : ((sub == 2 && _win.Ch1.Timbre == 3) ? (_win.Ch1.RulerEnv > 0.005f) : true);
                _win.RightChartCard.AmpNorm = _win.Ch1.EffectiveAmpNorm();
                _win.RightChartCard.RulerEnv = _win.Ch1.EffectiveRulerEnv();
                _win.RightChartCard.PhaseRad = _win.Ch1.PhaseRad;
                _win.RightChartCard.Timbre = sub == 1 ? 5 : (sub == 0 ? 0 : _win.Ch1.Timbre);
                _win.RightChartCard.PressureKpa = sub == 1 ? Ch1PressureKpa : 101.3f;
                _win.RightChartCard.CompareMode = sub == 2 ? _win.Ch1.CompareMode : 0;
                _win.RightChartCard.AudioPlaying = _win.Ch1.AudioOutOn && (sub != 0 || _win.Ch1.Playing);
                _win.RightChartCard.MicLive = sub == 2 && _win.Ch1.MicLive;
                _win.RightChartCard.InvalidateDraw();
            }
            if (_win.StageOverlay != null)
            {
                _win.StageOverlay.Chapter = 1;
                _win.StageOverlay.SoundSubMode = sub;
                _win.StageOverlay.SoundForkVibrating = _win.Ch1.Playing;
                _win.StageOverlay.SoundFreqHz = _win.Ch1.FreqHz;
                _win.StageOverlay.SoundAmpNorm = _win.Ch1.AmpNorm;
                _win.StageOverlay.SoundPhaseRad = _win.Ch1.PhaseRad;
                _win.StageOverlay.SoundBounceDeg = bounceDeg;
                _win.StageOverlay.SoundPressureKpa = Ch1PressureKpa;
                _win.StageOverlay.SoundDb = db;
                _win.StageOverlay.SoundAudioOn = _win.Ch1.AudioOutOn && (sub != 0 || _win.Ch1.Playing);
                _win.StageOverlay.SoundMicOn = sub == 2 && _win.Ch1.MicLive;
                _win.StageOverlay.SoundSourceLabel = _win.Ch1.SourceNameCn();
                _win.StageOverlay.SoundMicPitchHz = _win.Ch1.MicPitchHz;
                _win.StageOverlay.SoundMicDb = _win.Ch1.MicDb;
                _win.StageOverlay.SoundCompareText = _win.Ch1.CompareMode == 2 ? _win.Ch1.CompareSummary : "";
                _win.StageOverlay.InvalidateDraw();
            }
        }
        else if (r == 2)
        {
            int sub2 = _win.Ch2.SubMode;
            float effInc = _win.Ch2.EffectiveIncidentDeg();
            float alphaDeg = LabPresetsCatalog.PlaneMirrorVisualAngleDeg(160.0f, _win.Ch2.MirrorUCm);
            if (_win.Ch2.PaperFolded && Ch2FoldDeg < 6.0f) { Ch2FoldDeg = 48.0f; }
            if (!_win.Ch2.PaperFolded && Ch2FoldDeg >= 6.0f) { Ch2FoldDeg = 0.0f; }

            if (_win.LeftTelemetryCard != null)
            {
                if (sub2 == 0)
                {
                    _win.LeftTelemetryCard.SetRows4(
                        "物距 u", LabPresetsCatalog.Fmt1(_win.Ch2.MirrorUCm) + " cm", cyan,
                        "像距 v", LabPresetsCatalog.Fmt1(_win.Ch2.MirrorUCm) + " cm", amber,
                        "像的实际高", "160.0 cm (等大)", emerald,
                        "人眼视角 α", LabPresetsCatalog.Fmt1(alphaDeg) + " °", white);
                }
                else if (sub2 == 2)
                {
                    string shapeCn = _win.Ch2.PinholeShape == 0 ? "圆形孔" : (_win.Ch2.PinholeShape == 1 ? "三角孔" : "方形孔");
                    _win.LeftTelemetryCard.SetRows4(
                        "小孔孔径 d", LabPresetsCatalog.Fmt1(_win.Ch2.PinholeApMm) + " mm", cyan,
                        "当前孔形", shapeCn, amber,
                        "屏上成像", _win.Ch2.ShadowCompare ? "影子暗区" : (_win.Ch2.PinholeApMm <= 8.0f ? "清晰倒像" : "孔形亮斑"), emerald,
                        "对照模式", _win.Ch2.ShadowCompare ? "影子对照" : "小孔成像", white);
                }
                else
                {
                    _win.LeftTelemetryCard.SetRows4(
                        "入射角 i", LabPresetsCatalog.Fmt1(effInc) + " °", ParseUtil.ParseColor("#FFFF574A"),
                        "反射角 r", LabPresetsCatalog.Fmt1(effInc) + " °", cyan,
                        "右板折转 θ", LabPresetsCatalog.Fmt1(Ch2FoldDeg) + " °", amber,
                        "法线基准", Ch2FoldDeg > 6.0f ? "非共面" : "0° 共面", emerald);
                }
            }

            if (sub2 == 0)
            {
                if (_win.DockSliderA != null) { _win.DockSliderA.Visibility = Visibility.Visible; _win.DockSliderA.Configure("人距镜面 u", "cm", 40.0f, 320.0f, 1.0f, _win.Ch2.MirrorUCm); }
                if (_win.DockSliderB != null) { _win.DockSliderB.Visibility = Visibility.Collapsed; }
                if (_win.DockSliderC != null) { _win.DockSliderC.Visibility = Visibility.Collapsed; }
                _win.DockPrimaryLabel = "标尺测高核对";
                _win.DockSecondaryLabel = "切换子实验";
            }
            else if (sub2 == 2)
            {
                if (_win.DockSliderA != null) { _win.DockSliderA.Visibility = Visibility.Visible; _win.DockSliderA.Configure("小孔孔径 d", "mm", 1.0f, 40.0f, 0.5f, _win.Ch2.PinholeApMm); }
                if (_win.DockSliderB != null) { _win.DockSliderB.Visibility = Visibility.Collapsed; }
                if (_win.DockSliderC != null) { _win.DockSliderC.Visibility = Visibility.Collapsed; }
                _win.DockPrimaryLabel = "切换孔形";
                _win.DockSecondaryLabel = "切换子实验";
            }
            else
            {
                if (_win.DockSliderA != null) { _win.DockSliderA.Visibility = Visibility.Visible; _win.DockSliderA.Configure("入射角 i", "°", 5.0f, 82.0f, 1.0f, effInc); }
                if (_win.DockSliderB != null) { _win.DockSliderB.Visibility = Visibility.Visible; _win.DockSliderB.Configure("右侧折转角 θ", "°", 0.0f, 75.0f, 1.0f, Ch2FoldDeg); }
                if (_win.DockSliderC != null) { _win.DockSliderC.Visibility = Visibility.Visible; _win.DockSliderC.Configure("镜面偏转", "°", -20.0f, 20.0f, 1.0f, _win.Ch2.MirrorRotDeg); }
                _win.DockPrimaryLabel = Ch2FoldDeg > 6.0f ? "展开右纸板" : "一键折转";
                _win.DockSecondaryLabel = "切换子实验";
            }

            if (_win.RightChartCard != null)
            {
                _win.RightChartCard.Chapter = 2;
                _win.RightChartCard.Ch2SubMode = sub2;
                _win.RightChartCard.IncidentDeg = effInc;
                _win.RightChartCard.Ch2MirrorU = _win.Ch2.MirrorUCm;
                _win.RightChartCard.Ch2VisualAngle = alphaDeg;
                _win.RightChartCard.Ch2ApertureMm = _win.Ch2.PinholeApMm;
                _win.RightChartCard.Ch2ShadowCompare = _win.Ch2.ShadowCompare;
                _win.RightChartCard.InvalidateDraw();
            }
            if (_win.StageOverlay != null)
            {
                _win.StageOverlay.Chapter = 2;
                _win.StageOverlay.IncidentDeg = effInc;
                _win.StageOverlay.MirrorRotDeg = _win.Ch2.MirrorRotDeg;
                _win.StageOverlay.FoldDeg = Ch2FoldDeg;
                _win.StageOverlay.InvalidateDraw();
            }
        }
        else if (r == 3)
        {
            float denom = _win.Ch3.UCm - _win.Ch3.FCm;
            bool isAtFocus = Math.Absf(denom) <= 0.25f;
            bool isReal = denom > 0.25f;
            float vCm = isAtFocus ? 999.0f : (_win.Ch3.UCm * _win.Ch3.FCm) / denom;
            if (_win.LeftTelemetryCard != null)
            {
                _win.LeftTelemetryCard.SetRows4(
                    "物距 u", LabPresetsCatalog.Fmt1(_win.Ch3.UCm) + " cm", cyan,
                    "像距 v", isAtFocus ? "∞ (不成像)" : (isReal ? (LabPresetsCatalog.Fmt1(vCm) + " cm") : "虚像"), amber,
                    "焦距 f", LabPresetsCatalog.Fmt1(_win.Ch3.FCm) + " cm", emerald,
                    "像亮度/完整", isAtFocus ? "平行光无像" : (_win.Ch3.BlockUpper ? "50% 完整" : "100% 完整"), white);
            }
            if (_win.DockSliderA != null) { _win.DockSliderA.Visibility = Visibility.Visible; _win.DockSliderA.Configure("物距 u", "cm", 4.0f, 38.0f, 0.5f, _win.Ch3.UCm); }
            if (_win.DockSliderB != null) { _win.DockSliderB.Visibility = Visibility.Visible; _win.DockSliderB.Configure("焦距 f", "cm", 8.0f, 12.0f, 0.5f, _win.Ch3.FCm); }
            if (_win.DockSliderC != null) { _win.DockSliderC.Visibility = Visibility.Visible; _win.DockSliderC.Configure("光屏位置", "cm", 5.0f, 39.0f, 0.5f, _win.Ch3.ScreenCm); }
            _win.DockPrimaryLabel = _win.Ch3.RayOverlay ? "隐藏光路" : "光路透视";
            _win.DockSecondaryLabel = _win.Ch3.BlockUpper ? "撤去遮挡" : "遮挡上半";

            if (_win.RightChartCard != null)
            {
                _win.RightChartCard.Chapter = 3;
                _win.RightChartCard.FocalCm = _win.Ch3.FCm;
                _win.RightChartCard.ObjectCm = _win.Ch3.UCm;
                _win.RightChartCard.ImageCm = vCm;
                _win.RightChartCard.InvalidateDraw();
            }
            if (_win.StageOverlay != null)
            {
                _win.StageOverlay.Chapter = 3;
                _win.StageOverlay.FocalCm = _win.Ch3.FCm;
                _win.StageOverlay.ObjectCm = _win.Ch3.UCm;
                _win.StageOverlay.ScreenCm = _win.Ch3.ScreenCm;
                _win.StageOverlay.BlockUpper = _win.Ch3.BlockUpper;
                _win.StageOverlay.RayOverlayOn = _win.Ch3.RayOverlay;
                _win.StageOverlay.InvalidateDraw();
            }
        }
        else if (r == 4)
        {
            int sub4 = _win.Ch4.SubMode;
            Ch4HeaterWatt = _win.Ch4.HeaterWatt;
            float tempC = _win.Ch4.EvalTempAt(_win.Ch4.TimeSec);
            float lat = _win.Ch4.CurrentLatticeRatio();
            string phaseTxt = _win.Ch4.Substance == 2
                ? (lat <= 0.01f ? "固态" : (lat >= 0.99f ? "液态" : "软化中"))
                : (lat <= 0.01f ? "固态" : (lat >= 0.99f ? "液态" : "固液共存"));
            float bpC = LabPresetsCatalog.ComputeBoilingPointC(_win.Ch4.PressureKpa);
            float deltaT = bpC < 100.0f ? (100.0f - bpC) : 0.0f;

            if (_win.LeftTelemetryCard != null)
            {
                if (sub4 == 1)
                {
                    _win.LeftTelemetryCard.SetRows4(
                        "内管气压 P", LabPresetsCatalog.Fmt1(_win.Ch4.PressureKpa) + " kPa", cyan,
                        "内管沸点 T沸", LabPresetsCatalog.Fmt1(bpC) + " °C", amber,
                        "内外温差 ΔT", LabPresetsCatalog.Fmt1(deltaT) + " °C", emerald,
                        "内管状态", deltaT > 0.1f ? "降压复沸中" : "无法吸热不沸", white);
                }
                else if (sub4 == 2)
                {
                    _win.LeftTelemetryCard.SetRows4(
                        "当前场景", _win.Ch4.WgScene == 0 ? "开水壶嘴" : "夏日冰棍", cyan,
                        "放大观察区", _win.Ch4.MagZone == 0 ? "A区 (透明空白)" : "B区 (可见白气)", amber,
                        "微观形态", _win.Ch4.MagZone == 0 ? "气态水蒸气" : "液态小水滴", emerald,
                        "物态变化", _win.Ch4.MagZone == 0 ? "无液化(不可见)" : "遇冷液化放热", white);
                }
                else
                {
                    _win.LeftTelemetryCard.SetRows4(
                        "温度 T", LabPresetsCatalog.Fmt1(tempC) + " °C", cyan,
                        "物态", _win.Ch4.HeaterOn ? phaseTxt : (phaseTxt + "(停滞)"), amber,
                        "加热功率 P", LabPresetsCatalog.Fmt1(_win.Ch4.HeaterOn ? Ch4HeaterWatt : 0.0f) + " W", emerald,
                        _win.Ch4.Substance == 2 ? "软化程度" : "晶格拆解", ("" + (int)(lat * 100.0f + 0.5f)) + " %", white);
                }
            }

            if (sub4 == 1)
            {
                if (_win.DockSliderA != null) { _win.DockSliderA.Visibility = Visibility.Visible; _win.DockSliderA.Configure("内管气压 P", "kPa", 50.0f, 150.0f, 1.0f, _win.Ch4.PressureKpa); }
                if (_win.DockSliderB != null) { _win.DockSliderB.Visibility = Visibility.Collapsed; }
                if (_win.DockSliderC != null) { _win.DockSliderC.Visibility = Visibility.Collapsed; }
                _win.DockPrimaryLabel = _win.Ch4.PressureKpa < 80.0f ? "恢复常压" : "抽气复沸";
                _win.DockSecondaryLabel = "切换子实验";
            }
            else if (sub4 == 2)
            {
                if (_win.DockSliderA != null) { _win.DockSliderA.Visibility = Visibility.Visible; _win.DockSliderA.Configure("放大区域 (A=0 / B=1)", "", 0.0f, 1.0f, 1.0f, (float)_win.Ch4.MagZone); }
                if (_win.DockSliderB != null) { _win.DockSliderB.Visibility = Visibility.Collapsed; }
                if (_win.DockSliderC != null) { _win.DockSliderC.Visibility = Visibility.Collapsed; }
                _win.DockPrimaryLabel = _win.Ch4.MagZone == 0 ? "切到 B 区白气" : "切到 A 区透明";
                _win.DockSecondaryLabel = "切换子实验";
            }
            else
            {
                if (_win.DockSliderA != null) { _win.DockSliderA.Visibility = Visibility.Visible; _win.DockSliderA.Configure("加热时刻 t", "s", 0.0f, 120.0f, 1.0f, _win.Ch4.TimeSec); }
                if (_win.DockSliderB != null) { _win.DockSliderB.Visibility = Visibility.Visible; _win.DockSliderB.Configure("加热功率", "W", 0.0f, 250.0f, 10.0f, _win.Ch4.HeaterOn ? Ch4HeaterWatt : 0.0f); }
                if (_win.DockSliderC != null) { _win.DockSliderC.Visibility = Visibility.Collapsed; }
                _win.DockPrimaryLabel = Ch4MicroVisible ? "收起微观" : "微观透视";
                _win.DockSecondaryLabel = _win.Ch4.Substance == 2 ? "切海波(晶体)" : "切石蜡(非晶)";
            }

            if (_win.RightChartCard != null)
            {
                _win.RightChartCard.Chapter = 4;
                _win.RightChartCard.Ch4SubMode = sub4;
                _win.RightChartCard.Substance = _win.Ch4.Substance;
                _win.RightChartCard.TimeSec = _win.Ch4.TimeSec;
                _win.RightChartCard.TempC = tempC;
                _win.RightChartCard.Ch4HeaterOn = _win.Ch4.HeaterOn;
                _win.RightChartCard.Ch4HeaterOffSec = _win.Ch4.HeaterOffSec;
                _win.RightChartCard.Ch4HeaterWatt = _win.Ch4.HeaterWatt;
                _win.RightChartCard.Ch4PressureKpa = _win.Ch4.PressureKpa;
                _win.RightChartCard.Ch4MagZone = _win.Ch4.MagZone;
                _win.RightChartCard.InvalidateDraw();
            }
            if (_win.StageOverlay != null)
            {
                _win.StageOverlay.Chapter = 4;
                _win.StageOverlay.Substance = _win.Ch4.Substance;
                _win.StageOverlay.TempC = tempC;
                _win.StageOverlay.LatticeRatio = lat;
                _win.StageOverlay.HeaterOn = _win.Ch4.HeaterOn;
                _win.StageOverlay.MicroVisible = Ch4MicroVisible;
                _win.StageOverlay.Ch4HeaterWatt = _win.Ch4.HeaterWatt;
                _win.StageOverlay.Ch4PressureKpa = _win.Ch4.PressureKpa;
                _win.StageOverlay.Ch4TimeSec = _win.Ch4.TimeSec;
                _win.StageOverlay.ThermalPhase = _animClock;
                _win.StageOverlay.AnimTime = _animClock;
                _win.StageOverlay.InvalidateDraw();
            }
        }
        else
        {
            _win.Ch5.InclineDeg = Ch5InclineDeg;
            float effIncline = (_win.Ch5.Mode == 2) ? Ch5InclineDeg : 0.0f;
            float sVal = _win.Ch5.EvalS(_win.Ch5.TSec);
            float vVal = _win.Ch5.EvalV(_win.Ch5.TSec);
            Ch5CartNorm = Math.Clampf(sVal / 25.0f, 0.0f, 1.0f);

            float t1 = _win.Ch5.TimeAtDistance(12.5f);
            float tTot = _win.Ch5.TimeAtDistance(25.0f);
            float t2 = (t1 > 0.0f && tTot > t1) ? (tTot - t1) : -1.0f;
            float v1 = t1 > 0.05f ? (12.5f / t1) : 0.0f;
            float v2 = t2 > 0.05f ? (12.5f / t2) : 0.0f;
            float vAvg = tTot > 0.05f ? (25.0f / tTot) : 0.0f;

            if (_win.ActiveRoute == 5)
            {
                _win.TelemetryReadout = "t=" + LabPresetsCatalog.Fmt1(_win.Ch5.TSec) + "s · s=" + LabPresetsCatalog.Fmt1(sVal) + "m · v=" + LabPresetsCatalog.Fmt1(vVal) + "m/s";
            }

            int m = _win.Ch5.Mode;
            _win.Ch5AccelLabel = m == 2 ? "● 加速" : "加速";
            _win.Ch5UniformLabel = m == 1 ? "● 匀速" : "匀速";
            _win.Ch5StationaryLabel = m == 0 ? "● 静止" : "静止";
            _win.Ch5StopLabel = m == 4 ? "● 走停" : "走停";
            _win.Ch5DragLabel = m == 3 ? "● 拖拽" : "拖拽";

            if (_win.LeftTelemetryCard != null)
            {
                _win.LeftTelemetryCard.SetRows5(
                    "路程 s", LabPresetsCatalog.Fmt1(sVal) + " m", cyan,
                    "时刻 t", LabPresetsCatalog.Fmt1(_win.Ch5.TSec) + " s", white,
                    "速度 v", LabPresetsCatalog.Fmt1(vVal) + " m/s", amber,
                    "前段 v1", t1 > 0.0f ? (LabPresetsCatalog.Fmt1(v1) + " m/s") : "--", cyan,
                    "全程 v均", tTot > 0.0f ? (LabPresetsCatalog.Fmt1(vAvg) + " m/s") : "--", emerald);
            }
            if (_win.DockSliderA != null) { _win.DockSliderA.Visibility = Visibility.Visible; _win.DockSliderA.Configure(m == 2 ? "斜面倾角 θ" : "倾角 (加速)", "°", 1.5f, 12.0f, 0.5f, Ch5InclineDeg); }
            if (_win.DockSliderB != null) { _win.DockSliderB.Visibility = Visibility.Visible; _win.DockSliderB.Configure("回放时刻 t", "s", 0.0f, _win.Ch5.TMax, 0.1f, _win.Ch5.TSec); }
            if (_win.DockSliderC != null) { _win.DockSliderC.Visibility = Visibility.Collapsed; }
            _win.DockPrimaryLabel = _win.Ch5.Playing ? "暂停" : "释放小车";
            _win.DockSecondaryLabel = m == 2 ? "切到匀速" : (m == 1 ? "切到静止" : (m == 0 ? "切到走停" : (m == 4 ? "切到拖拽" : "切到加速")));

            if (_win.RightChartCard != null)
            {
                _win.RightChartCard.Chapter = 5;
                _win.RightChartCard.MotionMode = _win.Ch5.Mode;
                _win.RightChartCard.MotionT = _win.Ch5.TSec;
                _win.RightChartCard.MotionTMax = _win.Ch5.TMax;
                _win.RightChartCard.MotionS = sVal;
                _win.RightChartCard.MotionV = vVal;
                _win.RightChartCard.MotionAccel = _win.Ch5.AccelMs2();
                _win.RightChartCard.SetCustomMotionSamples(_win.Ch5.SampleSArray(), _win.Ch5.SampleVArray());
                _win.RightChartCard.InvalidateDraw();
            }
            if (_win.StageOverlay != null)
            {
                _win.StageOverlay.Chapter = 5;
                _win.StageOverlay.InclineDeg = effIncline;
                _win.StageOverlay.CartNorm = Ch5CartNorm;
                _win.StageOverlay.CartVelMs = vVal;
                _win.StageOverlay.TimerT1 = t1;
                _win.StageOverlay.TimerT2 = t2;
                _win.StageOverlay.TimerTotal = tTot;
                _win.StageOverlay.V1Ms = v1;
                _win.StageOverlay.V2Ms = v2;
                _win.StageOverlay.VAvgMs = vAvg;
                if (_win.Ch5.Mode != 3 && _win.Ch5.TMax > 0.1f)
                {
                    float[] sDots = new float[0];
                    int stCount = 9;
                    int sd = 0;
                    while (sd < stCount)
                    {
                        float st = _win.Ch5.TMax * (float)sd / (float)(stCount - 1);
                        sDots.Push(Math.Clampf(_win.Ch5.EvalS(st) / 25.0f, 0.0f, 1.0f));
                        sd = sd + 1;
                    }
                    _win.StageOverlay.SetCh5Strobes(sDots, stCount);
                }
                else
                {
                    _win.StageOverlay.SetCh5Strobes(new float[0], 0);
                }
                _win.StageOverlay.AnimTime = _animClock;
                _win.StageOverlay.InvalidateDraw();
            }
        }

        ApplyRigPoses();
        BindingEngine.Flush();
    }

    private float ComputeCh1BounceDeg()
    {
        if (_win.Ch1 == null || !_win.Ch1.Playing) { return 0.0f; }
        float u = _win.Ch1.BouncePhase;
        // Parabolic gravity bounce: u=0 (contact impact at 0 deg) -> u=0.5 (apex) -> u=1 (re-impact at 0 deg)
        float arc = 4.0f * u * (1.0f - u);
        float peakDeg = 7.0f + _win.Ch1.AmpNorm * 25.0f;
        return arc * peakDeg;
    }

    // 60fps per-frame animation tick driving rigged MotionView nodes + live overlays
    public void StepFrame(float dt)
    {
        int r = _win.ActiveRoute;
        if (r < 1 || r > 5) { return; }
        _animClock = _animClock + dt;

        if (r == 1 && Ch1Pumping)
        {
            Ch1PressureKpa = Math.Clampf(Ch1PressureKpa - dt * 18.0f, 0.0f, 101.3f);
            _valveAngleDeg = _valveAngleDeg + dt * 180.0f;
            if (Ch1PressureKpa <= 0.1f)
            {
                Ch1Pumping = false;
                _win.Ch1.DispatchPressureCore(Ch1PressureKpa);
            }
            _win.Ch1.PushLiveAudioParams();
            _win.Ch1.Sync();
            return;
        }

        if (r == 1)
        {
            if (_win.RightChartCard != null)
            {
                _win.RightChartCard.PhaseRad = _win.Ch1.PhaseRad;
                _win.RightChartCard.InvalidateDraw();
            }
            if (_win.StageOverlay != null && (_win.Ch1.SubMode == 0 || _win.Ch1.SubMode == 1))
            {
                _win.StageOverlay.AnimTime = _animClock;
                if (_win.Ch1.SubMode == 0 && _win.Ch1.Playing)
                {
                    _win.StageOverlay.SoundPhaseRad = _win.Ch1.PhaseRad;
                    _win.StageOverlay.SoundBounceDeg = ComputeCh1BounceDeg();
                }
                _win.StageOverlay.InvalidateDraw();
            }
        }
        else if (r == 2)
        {
            if (_win.Ch2.SubMode == 1 && _win.StageOverlay != null)
            {
                _win.StageOverlay.AnimTime = _animClock;
                _win.StageOverlay.InvalidateDraw();
            }
            else if (_win.Ch2.SubMode != 1 && _win.AltLightCanvas != null)
            {
                _win.AltLightCanvas.SetAnimTime(_animClock);
            }
        }
        else if (r == 3 && _win.StageOverlay != null)
        {
            _win.StageOverlay.AnimTime = _animClock;
            _win.StageOverlay.InvalidateDraw();
        }
        else if (r == 4)
        {
            _win.Ch4.Step(dt);
            if (_win.Ch4.SubMode == 0 && _win.StageOverlay != null)
            {
                _win.StageOverlay.ThermalPhase = _animClock;
                _win.StageOverlay.AnimTime = _animClock;
                _win.StageOverlay.Ch4HeaterWatt = _win.Ch4.HeaterWatt;
                _win.StageOverlay.Ch4PressureKpa = _win.Ch4.PressureKpa;
                _win.StageOverlay.Ch4TimeSec = _win.Ch4.TimeSec;
                _win.StageOverlay.InvalidateDraw();
            }
            else if (_win.Ch4.SubMode != 0 && _win.AltThermalCanvas != null)
            {
                _win.AltThermalCanvas.SetAnimTime(_animClock);
            }
        }
        else if (r == 5 && _win.StageOverlay != null)
        {
            _win.StageOverlay.AnimTime = _animClock;
            _win.StageOverlay.InvalidateDraw();
        }

        ApplyRigPoses();
    }

    private void ApplyRigPoses()
    {
        int r = _win.ActiveRoute;
        if (r == 1 && _win.StageRigCh1 != null && _win.StageRigCh1.IsSourceLoaded)
        {
            int sub = _win.Ch1.SubMode;
            bool showFork = (sub == 0);
            bool showVac = (sub == 1);
            _win.StageRigCh1.SetNodeOpacity("ForkAssembly", showFork ? 1.0f : 0.0f);
            _win.StageRigCh1.SetNodeOpacity("VacuumAssembly", showVac ? 1.0f : 0.0f);
            _win.StageRigCh1.SetNodeTarget("ForkAssembly", 409.0f, 220.0f);
            _win.StageRigCh1.SetNodeTarget("VacuumAssembly", 422.0f, 220.0f);

            float amp = _win.Ch1.Playing ? _win.Ch1.AmpNorm : 0.0f;
            float vib = Math.Sinf(_win.Ch1.PhaseRad * 2.5f) * amp * 4.0f;
            float bounceDeg = ComputeCh1BounceDeg();
            _win.StageRigCh1.SetNodeRotation("ForkLeft", -vib);
            _win.StageRigCh1.SetNodeRotation("ForkRight", vib);
            _win.StageRigCh1.SetNodeRotation("PingPongArm", -bounceDeg);
            _win.StageRigCh1.SetNodeOpacity("PingPongTrail", (showFork && _win.Ch1.Playing && bounceDeg > 2.2f) ? Math.Clampf(amp * (bounceDeg / 18.0f), 0.15f, 0.85f) : 0.0f);
            _win.StageRigCh1.SetNodeOpacity("ForkWaves", (showFork && _win.Ch1.Playing) ? Math.Clampf(0.25f + amp * 0.75f, 0.0f, 1.0f) : 0.0f);
            // Electric bell striker vibrates continuously even in vacuum!
            float hammer = Math.Sinf(_animClock * 32.0f) * 9.0f;
            _win.StageRigCh1.SetNodeRotation("BellHammer", hammer);
            float vacGain = Math.Clampf(LabPresetsCatalog.ComputeBellJarDb(Ch1PressureKpa, 75.0f) / 75.0f, 0.0f, 1.0f);
            _win.StageRigCh1.SetNodeOpacity("BellWaves", showVac ? vacGain : 0.0f);
            // Pressure gauge needle (-120 deg = 0 kPa, +120 deg = 101.3 kPa)
            float needleDeg = -120.0f + (Ch1PressureKpa / 101.3f) * 240.0f;
            _win.StageRigCh1.SetNodeRotation("GaugeNeedle", needleDeg);
            _win.StageRigCh1.SetNodeRotation("ValveWheel", _valveAngleDeg);
        }
        else if (r == 2 && _win.StageRigCh2 != null && _win.StageRigCh2.IsSourceLoaded)
        {
            float effInc = _win.Ch2.EffectiveIncidentDeg();
            _win.StageRigCh2.SetNodeRotation("MirrorAssembly", _win.Ch2.MirrorRotDeg);
            _win.StageRigCh2.SetNodeRotation("LaserRig", -effInc + _win.Ch2.MirrorRotDeg);
            float pulse = 0.85f + 0.15f * Math.Sinf(_animClock * 6.0f);
            _win.StageRigCh2.SetNodeScale("IncidenceFlare", pulse, pulse);
        }
        else if (r == 3 && _win.StageRigCh3 != null && _win.StageRigCh3.IsSourceLoaded)
        {
            float pxPerCm = 9.2f;
            float candleX = 420.0f - _win.Ch3.UCm * pxPerCm;
            float screenX = 420.0f + _win.Ch3.ScreenCm * pxPerCm;
            _win.StageRigCh3.SetNodeTarget("CandleRig", candleX, 210.0f);
            _win.StageRigCh3.SetNodeTarget("ScreenRig", screenX, 210.0f);
            float flS = 1.0f + Math.Sinf(_animClock * 9.5f) * 0.05f;
            float flY = 1.0f + Math.Cosf(_animClock * 11.2f) * 0.08f;
            _win.StageRigCh3.SetNodeScale("CandleFlame", flS, flY);
            _win.StageRigCh3.SetNodeOpacity("OccluderCard", _win.Ch3.BlockUpper ? 1.0f : 0.0f);
            float denom = _win.Ch3.UCm - _win.Ch3.FCm;
            bool isReal = denom > 0.25f;
            if (isReal)
            {
                float vCm = (_win.Ch3.UCm * _win.Ch3.FCm) / denom;
                float mag = Math.Clampf(Math.Absf(vCm / _win.Ch3.UCm), 0.40f, 1.65f);
                float defocus = Math.Clampf(Math.Absf(_win.Ch3.ScreenCm - vCm) / 12.0f, 0.0f, 1.0f);
                float lum = _win.Ch3.BlockUpper ? 0.50f : 1.0f;
                _win.StageRigCh3.SetNodeScale("ScreenImage", mag * (1.0f + defocus * 0.55f), mag * (1.0f + defocus * 0.35f));
                _win.StageRigCh3.SetNodeOpacity("ScreenImage", lum * (1.0f - defocus * 0.58f));
            }
            else
            {
                _win.StageRigCh3.SetNodeOpacity("ScreenImage", 0.0f);
            }
        }
        else if (r == 4 && _win.StageRigCh4 != null && _win.StageRigCh4.IsSourceLoaded)
        {
            float tempC = _win.Ch4.EvalTempAt(_win.Ch4.TimeSec);
            float mercScale = Math.Clampf((tempC + 10.0f) / 80.0f, 0.06f, 1.0f);
            _win.StageRigCh4.SetNodeScale("MercuryColumn", 1.0f, mercScale);
            float lat = _win.Ch4.CurrentLatticeRatio();
            float solidS = Math.Clampf(1.0f - lat * 0.85f, 0.12f, 1.0f);
            _win.StageRigCh4.SetNodeScale("SolidCrystal", solidS, solidS);
            _win.StageRigCh4.SetNodeOpacity("SolidCrystal", Math.Clampf(1.0f - lat, 0.0f, 1.0f));
            _win.StageRigCh4.SetNodeScale("LiquidMelt", 1.0f, 0.30f + 0.70f * lat);
            if (_win.Ch4.HeaterOn)
            {
                float powerS = Math.Clampf(_win.Ch4.HeaterWatt / 150.0f, 0.35f, 1.35f);
                float fl = 1.0f + Math.Sinf(_animClock * 10.0f) * 0.07f;
                _win.StageRigCh4.SetNodeOpacity("LampFlame", 1.0f);
                _win.StageRigCh4.SetNodeScale("LampFlame", powerS * fl, powerS * (1.0f + Math.Cosf(_animClock * 13.0f) * 0.08f));
            }
            else
            {
                _win.StageRigCh4.SetNodeOpacity("LampFlame", 0.0f);
            }
        }
        else if (r == 5 && _win.StageRigCh5 != null && _win.StageRigCh5.IsSourceLoaded)
        {
            float effIncline = (_win.Ch5.Mode == 2) ? Ch5InclineDeg : 0.0f;
            _win.StageRigCh5.SetNodeRotation("InclineAssembly", effIncline);
            // Scale left wooden SupportBlock vertically so it always meets the plank bottom cleanly!
            float rad = effIncline * 0.01745329f;
            float plankBottomY = 344.0f + (-626.0f) * Math.Sinf(rad) + 8.0f * Math.Cosf(rad);
            float blockScaleY = Math.Clampf((362.0f - plankBottomY) / 68.0f, 0.18f, 2.65f);
            _win.StageRigCh5.SetNodeScale("SupportBlock", 1.0f, blockScaleY);

            // Local cart X inside InclineAssembly (pivot 740,344): rest is (156-740, 300-344) = (-584, -44)
            float cartLocalX = -584.0f + Math.Clampf(Ch5CartNorm, 0.0f, 1.0f) * 448.0f;
            _win.StageRigCh5.SetNodeTarget("CartRig", cartLocalX, -44.0f);
            float wheelDeg = Ch5CartNorm * 2139.0f;
            _win.StageRigCh5.SetNodeRotation("WheelBack", wheelDeg);
            _win.StageRigCh5.SetNodeRotation("WheelFront", wheelDeg);
            float velNorm = Math.Clampf(_win.Ch5.EvalV(_win.Ch5.TSec) / 5.0f, 0.0f, 1.0f);
            _win.StageRigCh5.SetNodeScale("SpeedTrail", 0.2f + velNorm * 1.1f, 1.0f);
            _win.StageRigCh5.SetNodeOpacity("SpeedTrail", velNorm * 0.85f);
            // Photogate lasers dim/interrupt as cart passes Gate A (0.0), B (0.5), C (1.0)
            _win.StageRigCh5.SetNodeOpacity("LaserA", Math.Absf(Ch5CartNorm - 0.0f) < 0.06f ? 0.15f : 1.0f);
            _win.StageRigCh5.SetNodeOpacity("LaserB", Math.Absf(Ch5CartNorm - 0.5f) < 0.06f ? 0.15f : 1.0f);
            _win.StageRigCh5.SetNodeOpacity("LaserC", Math.Absf(Ch5CartNorm - 1.0f) < 0.06f ? 0.15f : 1.0f);
        }
    }
}
