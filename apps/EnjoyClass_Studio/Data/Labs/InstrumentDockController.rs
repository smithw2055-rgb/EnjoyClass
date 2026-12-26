// @aero-asset guid=8ca66ace-fdee-58fd-878b-49c7df2221ed
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Left instrument ruler dock & live apparatus node alignment controller.
public class InstrumentDockController
{
    private MainWindow _win;
    public int Channel { get; set; } = 0;

    public InstrumentDockController(MainWindow win)
    {
        _win = win;
    }

    public void Wire()
    {
        if (_win.SourceCanvas != null) { _win.SourceCanvas.Device = _win.SourceDevice; }
        if (_win.BenchCanvas != null) { _win.BenchCanvas.Device = _win.BenchDevice; }
        if (_win.TrackCanvas != null) { _win.TrackCanvas.Device = _win.TrackDevice; }
        if (_win.LabRuler != null) { _win.LabRuler.Changed = (float v) => { AdjustInstrument(v); }; }
        if (_win.BtnLess != null) { _win.BtnLess.Click += (object s, RoutedEventArgs e) => { if (_win.LabRuler != null) { _win.LabRuler.Nudge(-1.0f); } }; }
        if (_win.BtnMore != null) { _win.BtnMore.Click += (object s, RoutedEventArgs e) => { if (_win.LabRuler != null) { _win.LabRuler.Nudge(1.0f); } }; }
        if (_win.BtnTicks != null) { _win.BtnTicks.Click += (object s, RoutedEventArgs e) => { if (_win.LabRuler != null) { _win.LabRuler.ToggleTicks(); } }; }
        if (_win.BtnChannel != null)
        {
            _win.BtnChannel.Click += (object s, RoutedEventArgs e) => {
                if (_win.ActiveRoute == 1) { Channel = 1 - Channel; }
                if (_win.ActiveRoute == 3) { Channel = (Channel + 1) % 3; }
                ReadInstrument();
            };
        }
    }

    public void PositionDevice()
    {
        int route = _win.ActiveRoute;
        if (route == 1 && _win.SourceDevice != null && _win.SourceCanvas != null)
        {
            _win.SourceDevice.SetMargin4(42.0f, _win.SourceCanvas.ActualHeight * 0.57f - 67.0f, 0.0f, 0.0f);
            float vib = Math.Sinf(_win.Ch1.PhaseRad) * _win.Ch1.AmpNorm * 2.5f;
            _win.SourceDevice.SetNodeTarget("Left", 26.0f - vib, 58.0f);
            _win.SourceDevice.SetNodeTarget("Right", 54.0f + vib, 58.0f);
            _win.SourceDevice.SetNodeTarget("LeftEdge", 25.0f - vib, 58.0f);
            _win.SourceDevice.SetNodeTarget("RightEdge", 53.0f + vib, 58.0f);
        }
        if (route == 3 && _win.BenchDevice != null && _win.BenchCanvas != null)
        {
            float w = _win.BenchCanvas.ActualWidth;
            float h = _win.BenchCanvas.ActualHeight;
            _win.BenchDevice.SetMargin4(w * 0.5f - _win.Ch3.UCm * (w - 64.0f) / 84.0f - 40.0f, h * 0.54f - Math.Clampf(h * 0.16f, 34.0f, 56.0f) - 75.0f, 0.0f, 0.0f);
        }
        if (route == 5 && _win.TrackDevice != null && _win.TrackCanvas != null)
        {
            _win.TrackDevice.SetMargin4(4.0f + (_win.TrackCanvas.ActualWidth - 88.0f) * _win.TrackCanvas.PositionM / 25.0f, _win.TrackCanvas.ActualHeight - 126.0f, 0.0f, 0.0f);
        }
    }

    public void AdjustInstrument(float v)
    {
        int route = _win.ActiveRoute;
        PhysicsCoreClient core = (_win.Tutor != null) ? _win.Tutor.CoreClient : null;
        if (route == 1)
        {
            if (_win.Ch1.SubMode == 1 && Channel == 0 && _win.Stage != null)
            {
                _win.Stage.Ch1PressureKpa = Math.Clampf(v, 0.0f, 101.3f);
                _win.Stage.Ch1Pumping = false;
                _win.Ch1.DispatchPressureCore(_win.Stage.Ch1PressureKpa);
            }
            else if (Channel == 0)
            {
                _win.Ch1.FreqHz = v;
                string ch1Lab = _win.Ch1.SubMode == 1 ? "ch01_echo_vacuum" : "ch01_oscilloscope";
                if (core != null) { core.DispatchAction(ch1Lab, "set_channel_a_freq", "drag_end", v, ""); }
            }
            else
            {
                _win.Ch1.AmpNorm = v / 100.0f;
                string ch1Lab = _win.Ch1.SubMode == 1 ? "ch01_echo_vacuum" : "ch01_oscilloscope";
                if (core != null) { core.DispatchAction(ch1Lab, "set_channel_a_amp", "drag_end", _win.Ch1.AmpNorm, ""); }
            }
            _win.Ch1.PushLiveAudioParams();
            _win.Ch1.Sync();
        }
        else if (route == 2)
        {
            if (_win.Ch2.SubMode == 0) { _win.Ch2.MirrorUCm = v; if (core != null) { core.DispatchAction("ch02_plane_mirror", "mirror_u_cm", "drag_end", v, ""); } }
            else if (_win.Ch2.SubMode == 1) { _win.Ch2.ReflectSurfDeg = 90.0f + _win.Ch2.MirrorRotDeg - v; if (core != null) { core.DispatchAction("ch02_reflection_protractor", "incident_angle_deg", "drag_end", v, ""); } }
            else { _win.Ch2.PinholeApMm = v; if (core != null) { core.DispatchAction("ch02_pinhole_shadow", "pinhole_aperture_slider", "drag_end", v, ""); } }
            _win.Ch2.VisualDone = true;
            _win.Ch2.Sync();
        }
        else if (route == 3)
        {
            if (Channel == 0) { _win.Ch3.UCm = v; if (core != null) { core.DispatchAction("ch03_convex_lens", "candle_u_cm", "drag_end", v, ""); } }
            else if (Channel == 1) { _win.Ch3.ScreenCm = v; if (core != null) { core.DispatchAction("ch03_convex_lens", "screen_x_cm", "drag_end", v, ""); } }
            else { _win.Ch3.FCm = v; if (core != null) { core.DispatchAction("ch03_convex_lens", "set_focal_cm", "drag_end", v, ""); } }
            _win.Ch3.Sync(false);
        }
        else if (route == 4)
        {
            if (_win.Ch4.SubMode == 0) { _win.Ch4.TimeSec = v; if (core != null) { core.DispatchAction("ch04_crystal_melt", "set_time_s", "drag_end", v, ""); } }
            else if (_win.Ch4.SubMode == 1) { _win.Ch4.PressureKpa = v < 1.0f ? 58.0f : (v < 2.0f ? 101.3f : 150.0f); if (core != null) { core.DispatchAction("ch04_double_cup", "set_pressure_kpa", "drag_end", _win.Ch4.PressureKpa, ""); } }
            else { _win.Ch4.MagZone = (int)v; if (core != null) { core.DispatchAction("ch04_white_gas", "magnifier_zone", "toggle", (float)_win.Ch4.MagZone, _win.Ch4.MagZone == 0 ? "zone_a_gap" : "zone_b_cloud"); } }
            _win.Ch4.VisualDone = true;
            _win.Ch4.Sync();
        }
        else if (route == 5)
        {
            _win.Ch5.Playing = false;
            _win.Ch5PlayLabel = "播放";
            if (core != null) { core.DispatchAction("ch05_dual_graph", "scrub_time_s", "drag_end", v, ""); }
            _win.Ch5.SyncAtTime(v);
        }
    }

    private void Meter(string title, string unit, float min, float max, float step, float v)
    {
        _win.MeterTitle.Text = title;
        _win.MeterValue.Text = LabPresetsCatalog.Fmt1(v) + " " + unit;
        _win.MeterStep.Text = "微调步长   " + LabPresetsCatalog.Fmt1(step) + " " + unit;
        _win.BtnTicks.IsEnabled = max - min > 2.0f * step;
        _win.LabRuler.BindReading(_win.LabPart, min, max, step, v);
    }

    public void ReadInstrument()
    {
        int route = _win.ActiveRoute;
        if (route < 1 || route > 5) { return; }
        _win.BtnChannel.Visibility = (route == 1 || route == 3) ? Visibility.Visible : Visibility.Collapsed;
        if (route == 1)
        {
            if (_win.Ch1.SubMode == 1 && Channel == 0 && _win.Stage != null)
            {
                Meter("真空罩 · 气压", "kPa", 0.0f, 101.3f, 1.0f, _win.Stage.Ch1PressureKpa);
            }
            else if (Channel == 0) { Meter("信号源 · 频率", "Hz", 150.0f, 1000.0f, 1.0f, _win.Ch1.FreqHz); }
            else { Meter("信号源 · 振幅", "%", 15.0f, 100.0f, 1.0f, _win.Ch1.AmpNorm * 100.0f); }
        }
        else if (route == 2)
        {
            if (_win.Ch2.SubMode == 0) { Meter("镜前标尺 · 物距", "cm", 40.0f, 320.0f, 1.0f, _win.Ch2.MirrorUCm); }
            else if (_win.Ch2.SubMode == 1) { Meter("量角器 · 入射角", "°", 0.0f, 89.0f, 1.0f, _win.Ch2.EffectiveIncidentDeg()); }
            else { Meter("小孔板 · 孔径", "mm", 1.0f, 40.0f, 0.1f, _win.Ch2.PinholeApMm); }
        }
        else if (route == 3)
        {
            if (Channel == 0) { Meter("光具座 · 物距", "cm", 4.0f, 38.0f, 0.1f, _win.Ch3.UCm); }
            else if (Channel == 1) { Meter("光具座 · 屏距", "cm", 5.0f, 39.0f, 0.1f, _win.Ch3.ScreenCm); }
            else { Meter("凸透镜 · 焦距", "cm", 8.0f, 12.0f, 0.1f, _win.Ch3.FCm); }
        }
        else if (route == 4)
        {
            if (_win.Ch4.SubMode == 0)
            {
                Meter("加热曲线 · 时刻", "s", 0.0f, 120.0f, 1.0f, _win.Ch4.TimeSec);
                float temp = _win.Ch4.EvalTempAt(_win.Ch4.TimeSec);
                LabScale.Temperature(_win.LabPart, 116.0f, 80.0f, temp);
                if (_win.ThermalDevice != null)
                {
                    LabScale.Temperature(_win.ThermalDevice, 158.0f, 80.0f, temp);
                    float flameX = _win.Ch4.HeaterOn ? 158.0f : -500.0f;
                    _win.ThermalDevice.SetNodeTarget("HeatHalo", flameX, 313.0f);
                    _win.ThermalDevice.SetNodeTarget("Flame", flameX, 312.0f);
                    _win.ThermalDevice.SetNodeTarget("WickGlow", flameX, 317.0f);
                }
                _win.MeterTitle.Text = "温度计   " + LabPresetsCatalog.Fmt1(temp) + " °C";
            }
            else if (_win.Ch4.SubMode == 1)
            {
                Meter("气压档位", "档", 0.0f, 2.0f, 1.0f, _win.Ch4.PressureKpa < 90.0f ? 0.0f : (_win.Ch4.PressureKpa > 110.0f ? 2.0f : 1.0f));
                _win.MeterValue.Text = LabPresetsCatalog.Fmt1(_win.Ch4.PressureKpa) + " kPa";
            }
            else { Meter("微观放大镜 · 区域", "区", 0.0f, 1.0f, 1.0f, (float)_win.Ch4.MagZone); }
        }
        else { Meter("运动计时器", "s", 0.0f, _win.Ch5.TMax, 0.1f, _win.Ch5.TSec); }
    }
}
