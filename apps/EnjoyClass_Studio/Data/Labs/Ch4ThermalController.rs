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
    public float PressureKpa { get; set; } = 101.3f;
    public int WgScene { get; set; } = 0;
    public int MagZone { get; set; } = 0;
    public bool VisualDone { get; set; } = false;
    private float[] _ts;
    private float[] _temps;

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
            _win.ChartTT.OnCursorScrubbed = (float scrubbedT) => {
                TimeSec = Math.Clampf(scrubbedT, 0.0f, 120.0f);
                VisualDone = true;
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
        if (_win.BtnCh4ActionA != null)
        {
            _win.BtnCh4ActionA.Click += (object s, RoutedEventArgs e) => {
                VisualDone = true;
                if (SubMode == 0) { Substance = 0; }
                else if (SubMode == 1) { PressureKpa = 101.3f; }
                else { WgScene = 0; }
                Sync();
            };
        }
        if (_win.BtnCh4ActionB != null)
        {
            _win.BtnCh4ActionB.Click += (object s, RoutedEventArgs e) => {
                VisualDone = true;
                if (SubMode == 0) { Substance = 2; }
                else if (SubMode == 1) { PressureKpa = 58.0f; }
                else { WgScene = 1; }
                Sync();
            };
        }
        if (_win.BtnCh4ActionC != null)
        {
            _win.BtnCh4ActionC.Click += (object s, RoutedEventArgs e) => {
                VisualDone = true;
                if (SubMode == 0) { TimeSec = 60.0f; HeaterOn = !HeaterOn; }
                else if (SubMode == 1) { PressureKpa = 150.0f; }
                else { MagZone = (MagZone == 0) ? 1 : 0; }
                Sync();
            };
        }
    }

    public void ShowHypoPlateau()
    {
        SubMode = 0;
        Substance = 1;
        TimeSec = 60.0f;
        VisualDone = true;
        Sync();
    }

    public void SetSubMode(int mode)
    {
        SubMode = mode;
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
        }
        else
        {
            _win.Ch4ActionALabel = "开水壶嘴场景";
            _win.Ch4ActionBLabel = "夏日冰棍场景";
            _win.Ch4ActionCLabel = "切换 A/B 放大区";
        }
        Sync();
    }

    public float EvalTempAt(float tSec)
    {
        if (Substance == 2)
        {
            return 30.0f + tSec * 0.42f;
        }
        float mp = (Substance == 1) ? 48.0f : 0.0f;
        float tStart = mp - 10.0f;
        if (tSec <= 40.0f) { return tStart + tSec * 0.25f; }
        if (tSec <= 80.0f) { return mp; }
        return mp + (tSec - 80.0f) * 0.25f;
    }

    public void Sync()
    {
        int i = 0;
        _win.ThermalDevice.Visibility = SubMode == 0 ? Visibility.Visible : Visibility.Collapsed;
        _win.BtnCh4Hypo.Visibility = SubMode == 0 ? Visibility.Visible : Visibility.Collapsed;
        if (_win.ActiveRoute == 4)
        {
            if (SubMode == 0)
            {
                _win.PredictionPromptText = Substance == 1
                    ? "水浴持续加热 48°C 海波，固体尚未完全熔化时，温度计示数怎么变？"
                    : "对 0°C 冰水混合物持续加热，冰全部熔化前温度计示数怎么变？";
                _win.PredOptionBLabel = Substance == 1 ? "保持 48°C（熔化平台）" : "保持 0°C（熔化平台）";
            }
            _win.Instruments.ReadInstrument();
        }
        while (i < 61)
        {
            _temps[i] = EvalTempAt(_ts[i]);
            i = i + 1;
        }
        float curT = EvalTempAt(TimeSec);
        float latRatio = 0.0f;
        if (Substance == 2)
        {
            latRatio = Math.Clampf((curT - 45.0f) / 25.0f, 0.0f, 1.0f);
        }
        else
        {
            if (TimeSec <= 40.0f) { latRatio = 0.0f; }
            else if (TimeSec >= 80.0f) { latRatio = 1.0f; }
            else { latRatio = (TimeSec - 40.0f) / 40.0f; }
        }

        if (_win.ActiveRoute == 4 && SubMode == 0)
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
        bool innerBoiling = (PressureKpa < 95.0f);
        InquiryLabState st = _win.StateCh4;
        string hiId = (st != null && st.ActiveHighlight != null) ? st.ActiveHighlight.TargetElementId : "";
        if (_win.ThermalCanvas != null)
        {
            _win.ThermalCanvas.SetCh4State(SubMode, Substance, curT, latRatio, HeaterOn, PressureKpa, innerBoiling, WgScene, MagZone, hiId);
        }
        if (_win.ChartTT != null)
        {
            _win.ChartTT.SetSamples(_ts, _temps, 61);
            _win.ChartTT.SetCursor(TimeSec, curT);
            bool hiPlat = (Substance != 2);
            _win.ChartTT.SetHighlightFlags(false, false, hiPlat, 40.0f, 80.0f, "BC 晶体恒温熔化平台", 0.7f);
        }

        if (_win.ActiveRoute == 4)
        {
            if (SubMode == 0)
            {
                _win.TelemetryReadout = "Ch4 物态变化 | t = " + LabPresetsCatalog.Fmt1(TimeSec) + " s | T = " + LabPresetsCatalog.Fmt1(curT) + " C | 晶格拆解 " + ("" + (int)(latRatio * 100.0f)) + "%";
            }
            else if (SubMode == 1)
            {
                _win.TelemetryReadout = "Ch4 套杯沸腾 | 气压 = " + LabPresetsCatalog.Fmt1(PressureKpa) + " kPa | " + (innerBoiling ? "沸点降至 ~84.8 C (复沸)" : "ΔT = 0 C (不沸腾)");
            }
            else
            {
                _win.TelemetryReadout = "Ch4 白气放大镜 | " + (MagZone == 0 ? "A区: 透明单分子水蒸气" : "B区: 液化小水滴团");
            }
        }

        RefreshSnapshot();
        if (_win.ActiveRoute == 4) { _win.SnapshotPreview = st.SnapshotJson; }
        BindingEngine.Flush();
    }

    public void RefreshSnapshot()
    {
        InquiryLabState st = _win.StateCh4;
        if (st == null) { return; }
        float curT = EvalTempAt(TimeSec);
        string subStr = SubMode == 0 ? "crystal_melt" : (SubMode == 1 ? "double_cup" : "white_gas");
        st.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch04\",\"lab_id\":\"ch04_" + subStr + "\",\"state\":\"" + st.MisconceptionStatus + "\",\"domain_state\":{\"sub_mode\":\"" + subStr + "\",\"time_s\":" + LabPresetsCatalog.Fmt1(TimeSec) + ",\"temp_c\":" + LabPresetsCatalog.Fmt1(curT) + ",\"pressure_kpa\":" + LabPresetsCatalog.Fmt1(PressureKpa) + "}}";
    }
}
