// @aero-asset guid=3b554813-3842-5f31-9fff-0555d34833e1
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Chapter 4 Thermal Phase Change controller (Crystal Melt / Double Cup / White Gas).
public class Ch4ThermalController
{
    private MainWindow _win;
    public int SubMode { get; set; } = 0; // 0=Melt, 1=DoubleCup, 2=WhiteGas
    public int Substance { get; set; } = 0; // 0=Ice, 1=Hypo, 2=Paraffin
    public float TimeSec { get; set; } = 60.0f;
    public bool HeaterOn { get; set; } = true;
    public float HeaterWatt { get; set; } = 150.0f;
    public float PressureKpa { get; set; } = 101.3f;
    public int WgScene { get; set; } = 0;
    public int MagZone { get; set; } = 0;
    public bool AutoPlaying { get; set; } = false;
    public bool VisualDone { get; set; } = false;

    // Records the time instant at which the spirit lamp was turned off so melting & warming stall.
    private float _heaterOffSec = -1.0f;
    public float HeaterOffSec { get { return _heaterOffSec; } }
    private float[] _ts;
    private float[] _temps;
    private float[] _pressures;
    private float[] _boilTemps;

    public Ch4ThermalController(MainWindow win)
    {
        _win = win;
        _ts = new float[0];
        _temps = new float[0];
        int i = 0;
        while (i < 61)
        {
            _ts.Push((float)i * 2.0f);
            _temps.Push(0.0f);
            i = i + 1;
        }
        _pressures = new float[0];
        _boilTemps = new float[0];
        int p = 0;
        while (p < 51)
        {
            float pk = 50.0f + (float)p * 2.0f;
            _pressures.Push(pk);
            _boilTemps.Push(LabPresetsCatalog.ComputeBoilingPointC(pk));
            p = p + 1;
        }
    }

    private string CurrentLabId()
    {
        if (SubMode == 0) { return "ch04_crystal_melt"; }
        if (SubMode == 1) { return "ch04_double_cup"; }
        return "ch04_white_gas";
    }

    private void DispatchCore(string controlId, string eventType, float numVal, string strVal)
    {
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.DispatchAction(CurrentLabId(), controlId, eventType, numVal, strVal);
        }
    }

    public void ConfigureChart()
    {
        if (_win.ChartTT != null)
        {
            _win.ChartTT.Title = "温度-时间同步曲线 (T-t) | 拖动游标联动上方晶格与双能量条";
            _win.ChartTT.XAxisLabel = "t / s";
            _win.ChartTT.YAxisLabel = "T / C";
            _win.ChartTT.MinX = 0.0f;
            _win.ChartTT.MaxX = 120.0f;
            _win.ChartTT.MinY = -15.0f;
            _win.ChartTT.MaxY = 85.0f;
            _win.ChartTT.SeriesColorRgba = PhysicsThemeTokens.AmberAccent();
            _win.ChartTT.OnCursorScrubbed = (float scrubbedX) => {
                VisualDone = true;
                if (SubMode == 1)
                {
                    PressureKpa = Math.Clampf(scrubbedX, 50.0f, 150.0f);
                    DispatchCore("set_pressure_kpa", "drag_end", PressureKpa, "");
                }
                else
                {
                    TimeSec = Math.Clampf(scrubbedX, 0.0f, 120.0f);
                    DispatchCore("set_time_s", "drag_end", TimeSec, "");
                }
                Sync();
            };
        }
    }

    public void Wire()
    {
        if (_win.BtnCh4ModeMelt != null) { _win.BtnCh4ModeMelt.Click += (object s, RoutedEventArgs e) => { SetSubMode(0); }; }
        if (_win.BtnCh4ModeCup != null) { _win.BtnCh4ModeCup.Click += (object s, RoutedEventArgs e) => { SetSubMode(1); }; }
        if (_win.BtnCh4ModeWhiteGas != null) { _win.BtnCh4ModeWhiteGas.Click += (object s, RoutedEventArgs e) => { SetSubMode(2); }; }
        if (_win.BtnCh4Hypo != null) { _win.BtnCh4Hypo.Click += (object sender, RoutedEventArgs e) => ShowHypoPlateau(); }
        if (_win.BtnCh4PlayPause != null) { _win.BtnCh4PlayPause.Click += (object s, RoutedEventArgs e) => ToggleAutoPlay(); }
        if (_win.BtnCh4ActionA != null)
        {
            _win.BtnCh4ActionA.Click += (object s, RoutedEventArgs e) => {
                VisualDone = true;
                if (SubMode == 0) { Substance = 0; TimeSec = 0.0f; HeaterOn = true; _heaterOffSec = -1.0f; DispatchCore("set_substance", "toggle", 0.0f, "ice"); }
                else if (SubMode == 1) { PressureKpa = 101.3f; DispatchCore("set_pressure_kpa", "drag_end", PressureKpa, ""); }
                else { WgScene = 0; DispatchCore("set_white_gas_scene", "toggle", 0.0f, "kettle"); }
                Sync();
            };
        }
        if (_win.BtnCh4ActionB != null)
        {
            _win.BtnCh4ActionB.Click += (object s, RoutedEventArgs e) => {
                VisualDone = true;
                if (SubMode == 0) { Substance = 2; TimeSec = 0.0f; HeaterOn = true; _heaterOffSec = -1.0f; DispatchCore("set_substance", "toggle", 2.0f, "paraffin"); }
                else if (SubMode == 1) { PressureKpa = 58.0f; DispatchCore("set_pressure_kpa", "drag_end", PressureKpa, ""); }
                else { WgScene = 1; DispatchCore("set_white_gas_scene", "toggle", 1.0f, "popsicle"); }
                Sync();
            };
        }
        if (_win.BtnCh4ActionC != null)
        {
            _win.BtnCh4ActionC.Click += (object s, RoutedEventArgs e) => {
                VisualDone = true;
                if (SubMode == 0)
                {
                    HeaterOn = !HeaterOn;
                    _heaterOffSec = HeaterOn ? -1.0f : TimeSec;
                    DispatchCore("toggle_heater", "toggle", HeaterOn ? 1.0f : 0.0f, HeaterOn ? "on" : "off");
                }
                else if (SubMode == 1) { PressureKpa = 150.0f; DispatchCore("set_pressure_kpa", "drag_end", PressureKpa, ""); }
                else
                {
                    MagZone = (MagZone == 0) ? 1 : 0;
                    DispatchCore("magnifier_zone", "toggle", (float)MagZone, MagZone == 0 ? "zone_a_gap" : "zone_b_cloud");
                }
                Sync();
            };
        }
    }

    public void ShowHypoPlateau()
    {
        SubMode = 0;
        Substance = 1;
        TimeSec = 60.0f;
        HeaterOn = true;
        _heaterOffSec = -1.0f;
        VisualDone = true;
        DispatchCore("set_substance", "toggle", 1.0f, "hypo");
        DispatchCore("set_time_s", "drag_end", TimeSec, "");
        Sync();
    }

    public void ToggleAutoPlay()
    {
        if (SubMode != 0) { return; }
        AutoPlaying = !AutoPlaying;
        if (AutoPlaying)
        {
            VisualDone = true;
            if (TimeSec >= 119.5f) { TimeSec = 0.0f; }
            if (!HeaterOn)
            {
                HeaterOn = true;
                _heaterOffSec = -1.0f;
                DispatchCore("toggle_heater", "toggle", 1.0f, "on");
            }
        }
        _win.Ch4PlayLabel = AutoPlaying ? "暂停加热" : "自动加热";
        Sync();
    }

    public void Step(float dt)
    {
        if (!AutoPlaying || SubMode != 0) { return; }
        if (!HeaterOn)
        {
            AutoPlaying = false;
            _win.Ch4PlayLabel = "自动加热";
            BindingEngine.Flush();
            return;
        }
        float prevT = TimeSec;
        float nextT = TimeSec + dt * 5.0f;
        if (nextT >= 120.0f)
        {
            TimeSec = 120.0f;
            AutoPlaying = false;
            _win.Ch4PlayLabel = "自动加热";
            DispatchCore("set_time_s", "drag_end", TimeSec, "");
        }
        else
        {
            TimeSec = nextT;
            if (prevT < 60.0f && nextT >= 60.0f)
            {
                DispatchCore("set_time_s", "drag_end", TimeSec, "");
            }
        }
        Sync();
    }

    public void SetSubMode(int mode)
    {
        SubMode = mode;
        if (mode != 0 && AutoPlaying)
        {
            AutoPlaying = false;
            _win.Ch4PlayLabel = "自动加热";
        }
        if (mode == 0)
        {
            _win.Ch4ActionALabel = "冰 (0 C 晶体)";
            _win.Ch4ActionBLabel = "石蜡 (非晶体)";
            _win.Ch4ActionCLabel = "酒精灯开关";
        }
        else if (mode == 1)
        {
            _win.Ch4ActionALabel = "常压 101.3 kPa";
            _win.Ch4ActionBLabel = "抽气 58 kPa (复沸)";
            _win.Ch4ActionCLabel = "加压 150 kPa";
            if (_win.ActiveRoute == 4)
            {
                _win.PredictionPromptText = "常压下大烧杯里的水正在 100°C 沸腾，内部试管里的水也能沸腾吗？";
                _win.PredOptionALabel = "也能沸腾(同达100°C)";
                _win.PredOptionBLabel = "不能沸腾(无温差吸热)";
            }
            DispatchCore("inspect_heat_flux", "toggle", 1.0f, "on");
        }
        else
        {
            _win.Ch4ActionALabel = "开水壶嘴场景";
            _win.Ch4ActionBLabel = "夏日冰棍场景";
            _win.Ch4ActionCLabel = "切换 A/B 放大区";
            if (_win.ActiveRoute == 4)
            {
                _win.PredictionPromptText = "开水壶嘴冒出的白色“白气”究竟是什么物态？";
                _win.PredOptionALabel = "气态水蒸气";
                _win.PredOptionBLabel = "液化的小水滴";
            }
            DispatchCore("magnifier_zone", "toggle", (float)MagZone, MagZone == 0 ? "zone_a_gap" : "zone_b_cloud");
        }
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.SwitchLab(CurrentLabId());
        }
        Sync();
    }

    public void DispatchControl(string controlId, string eventType, float numVal, string strVal)
    {
        DispatchCore(controlId, eventType, numVal, strVal);
    }

    public float EffectiveHeatingTime(float tSec)
    {
        float rawT = (!HeaterOn && _heaterOffSec >= 0.0f && tSec > _heaterOffSec) ? _heaterOffSec : tSec;
        float powerScale = Math.Clampf(HeaterWatt / 150.0f, 0.25f, 2.0f);
        return rawT * powerScale;
    }

    public float CurrentLatticeRatio()
    {
        float effT = EffectiveHeatingTime(TimeSec);
        float curT = EvalTempAt(TimeSec);
        if (Substance == 2)
        {
            return Math.Clampf((curT - 45.0f) / 25.0f, 0.0f, 1.0f);
        }
        if (effT <= 40.0f) { return 0.0f; }
        if (effT >= 80.0f) { return 1.0f; }
        return (effT - 40.0f) / 40.0f;
    }

    public float EvalTempAt(float tSec)
    {
        float effT = EffectiveHeatingTime(tSec);
        if (Substance == 2)
        {
            return 30.0f + effT * 0.42f;
        }
        float mp = (Substance == 1) ? 48.0f : 0.0f;
        float tStart = mp - 10.0f;
        if (effT <= 40.0f) { return tStart + effT * 0.25f; }
        if (effT <= 80.0f) { return mp; }
        return mp + (effT - 80.0f) * 0.25f;
    }

    public void Sync()
    {
        // Keep stall anchor synchronized even when HeaterOn is toggled directly by scripts/tests.
        if (HeaterOn) { _heaterOffSec = -1.0f; }
        else if (_heaterOffSec < 0.0f) { _heaterOffSec = TimeSec; }

        if (_win.ThermalDevice != null) { _win.ThermalDevice.Visibility = SubMode == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.BtnCh4Hypo != null) { _win.BtnCh4Hypo.Visibility = SubMode == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.BtnCh4PlayPause != null) { _win.BtnCh4PlayPause.Visibility = SubMode == 0 ? Visibility.Visible : Visibility.Collapsed; }
        _win.Ch4PlayLabel = AutoPlaying ? "暂停加热" : "自动加热";
        if (_win.ActiveRoute == 4)
        {
            if (SubMode == 0)
            {
                _win.PredictionPromptText = Substance == 1
                    ? "水浴持续加热 48°C 海波，固体尚未完全熔化时，温度计示数怎么变？"
                    : (Substance == 2
                        ? "酒精灯持续加热石蜡（非晶体），石蜡软化熔化过程中温度计示数怎么变？"
                        : "对 0°C 冰水混合物持续加热，冰全部熔化前温度计示数怎么变？");
                _win.PredOptionALabel = "持续上升(吸热升温)";
                _win.PredOptionBLabel = Substance == 1 ? "保持48°C(平台)" : (Substance == 2 ? "保持不变(有熔点)" : "保持0°C(平台)");
            }
            _win.Instruments.ReadInstrument();
        }

        int i = 0;
        while (i < 61)
        {
            _temps[i] = EvalTempAt(_ts[i]);
            i = i + 1;
        }
        float effT = EffectiveHeatingTime(TimeSec);
        float curT = EvalTempAt(TimeSec);
        float latRatio = 0.0f;
        if (Substance == 2)
        {
            latRatio = Math.Clampf((curT - 45.0f) / 25.0f, 0.0f, 1.0f);
        }
        else
        {
            if (effT <= 40.0f) { latRatio = 0.0f; }
            else if (effT >= 80.0f) { latRatio = 1.0f; }
            else { latRatio = (effT - 40.0f) / 40.0f; }
        }

        if (_win.ActiveRoute == 4 && SubMode == 0 && _win.ThermalDevice != null)
        {
            int piece = 0;
            while (piece < 6)
            {
                bool present = Substance != 2 && (float)piece < (1.0f - latRatio) * 6.0f;
                float x = present ? 158.0f + (piece % 2 == 0 ? -1.0f : 1.0f) * (7.0f + (float)(piece % 3) * 1.4f) : -500.0f;
                float y = 242.0f - (float)(piece / 2) * 7.0f + (piece % 2 == 0 ? 0.0f : 3.0f);
                _win.ThermalDevice.SetNodeTarget("Crystal" + piece, x, y);
                _win.ThermalDevice.SetNodeTarget("Crystal" + piece + "Glint", x - 1.0f, y - 3.0f);
                piece = piece + 1;
            }
        }

        float boilPointC = LabPresetsCatalog.ComputeBoilingPointC(PressureKpa);
        float innerTempC = boilPointC < 100.0f ? boilPointC : 100.0f;
        float deltaTC = 100.0f - innerTempC;
        bool innerBoiling = deltaTC > 0.1f;

        InquiryLabState st = _win.StateCh4;
        string hiId = (st != null && st.ActiveHighlight != null) ? st.ActiveHighlight.TargetElementId : "";
        if (_win.ThermalCanvas != null)
        {
            _win.ThermalCanvas.SetCh4State(SubMode, Substance, curT, latRatio, HeaterOn, PressureKpa, innerBoiling, WgScene, MagZone, hiId);
        }
        if (_win.ChartTT != null)
        {
            if (SubMode == 1)
            {
                _win.ChartTT.Title = "气压-沸点曲线 (T_沸-P) | 拖动游标调节内管气压观察减压复沸";
                _win.ChartTT.XAxisLabel = "P / kPa";
                _win.ChartTT.YAxisLabel = "T / C";
                _win.ChartTT.MinX = 50.0f;
                _win.ChartTT.MaxX = 150.0f;
                _win.ChartTT.MinY = 75.0f;
                _win.ChartTT.MaxY = 115.0f;
                _win.ChartTT.SetSamples(_pressures, _boilTemps, 51);
                _win.ChartTT.SetCursor(PressureKpa, boilPointC);
                _win.ChartTT.SetHighlightFlags(false, false, true, 50.0f, 100.0f, "降压沸点 < 100°C (复沸区)", 0.65f);
            }
            else
            {
                _win.ChartTT.Title = "温度-时间同步曲线 (T-t) | 拖动游标联动上方晶格与双能量条";
                _win.ChartTT.XAxisLabel = "t / s";
                _win.ChartTT.YAxisLabel = "T / C";
                _win.ChartTT.MinX = 0.0f;
                _win.ChartTT.MaxX = 120.0f;
                _win.ChartTT.MinY = -15.0f;
                _win.ChartTT.MaxY = 85.0f;
                _win.ChartTT.SetSamples(_ts, _temps, 61);
                _win.ChartTT.SetCursor(TimeSec, curT);
                bool hiPlat = (SubMode == 0 && Substance != 2);
                _win.ChartTT.SetHighlightFlags(false, false, hiPlat, 40.0f, 80.0f, "BC 晶体恒温熔化平台", 0.7f);
            }
        }

        if (_win.ActiveRoute == 4)
        {
            if (SubMode == 0)
            {
                string fracLbl = Substance == 2 ? "软化程度 " : "晶格拆解 ";
                _win.TelemetryReadout = "Ch4 物态变化 | t = " + LabPresetsCatalog.Fmt1(TimeSec) + " s | T = " + LabPresetsCatalog.Fmt1(curT) + " C | " + fracLbl + ("" + (int)(latRatio * 100.0f)) + "%" + (HeaterOn ? "" : " (熄火停滞)");
            }
            else if (SubMode == 1)
            {
                _win.TelemetryReadout = "Ch4 套杯沸腾 | 气压 = " + LabPresetsCatalog.Fmt1(PressureKpa) + " kPa | 沸点 = " + LabPresetsCatalog.Fmt1(boilPointC) + " C | " + (innerBoiling ? ("ΔT = " + LabPresetsCatalog.Fmt1(deltaTC) + " C (复沸)") : "ΔT = 0.0 C (不沸腾)");
            }
            else
            {
                _win.TelemetryReadout = "Ch4 白气放大镜 | " + (MagZone == 0 ? "A区: 透明单分子水蒸气" : "B区: 液化小水滴团");
            }
        }

        RefreshSnapshot();
        if (_win.ActiveRoute == 4 && st != null) { _win.SnapshotPreview = st.SnapshotJson; }
        if (_win.ActiveRoute == 4 && _win.Stage != null) { _win.Stage.SyncAll(); }
        BindingEngine.Flush();
    }

    public void RefreshSnapshot()
    {
        InquiryLabState st = _win.StateCh4;
        if (st == null) { return; }
        float effT = EffectiveHeatingTime(TimeSec);
        float curT = EvalTempAt(TimeSec);
        float boilPointC = LabPresetsCatalog.ComputeBoilingPointC(PressureKpa);
        float innerTempC = boilPointC < 100.0f ? boilPointC : 100.0f;
        float deltaTC = 100.0f - innerTempC;
        bool innerBoiling = deltaTC > 0.1f;
        float latRatio = Substance == 2
            ? Math.Clampf((curT - 45.0f) / 25.0f, 0.0f, 1.0f)
            : (effT <= 40.0f ? 0.0f : (effT >= 80.0f ? 1.0f : (effT - 40.0f) / 40.0f));
        string subStr = SubMode == 0 ? "crystal_melt" : (SubMode == 1 ? "double_cup" : "white_gas");
        st.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch04\",\"lab_id\":\"ch04_" + subStr
            + "\",\"state\":\"" + st.MisconceptionStatus
            + "\",\"domain_state\":{\"kind\":\"thermal\",\"sub_mode\":\"" + subStr
            + "\",\"elapsed_s\":" + LabPresetsCatalog.Fmt1(TimeSec)
            + ",\"temp_c\":" + LabPresetsCatalog.Fmt1(curT)
            + ",\"heater_on\":" + (HeaterOn ? "true" : "false")
            + ",\"lattice_potential_ratio\":" + LabPresetsCatalog.Fmt1(latRatio)
            + ",\"pressure_kpa\":" + LabPresetsCatalog.Fmt1(PressureKpa)
            + ",\"boiling_point_c\":" + LabPresetsCatalog.Fmt1(boilPointC)
            + ",\"delta_t_c\":" + LabPresetsCatalog.Fmt1(deltaTC)
            + ",\"inner_boiling\":" + (innerBoiling ? "true" : "false") + "}}";
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.RecordNativeSnapshot("ch04_" + subStr, st.SnapshotJson);
        }
    }
}
