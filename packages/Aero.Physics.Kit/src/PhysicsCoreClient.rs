module Aero.Physics.Kit;

import RealScript.Math;

// Thin RealScript facade representing the Single-Source-of-Truth boundary to C++ physics_core
// (`EnjoyClassCApi.h` / `PhysicsCoreBridge`). Chapter views & controllers dispatch ActionEvent JSON
// through this client, maintaining an aligned 10-action sliding window, C++-equivalent visual gates,
// and action-sequence misconception anomaly detection (e.g., M_LENS_VIRTUAL_UNSEEN).
public class PhysicsCoreClient
{
    public string ActiveLabId { get; set; } = "ch05_dual_graph";
    public string LastActionJson { get; set; } = "{}";
    public string LastSnapshotJson { get; set; } = "{}";
    public string LastTutorJson { get; set; } = "{}";
    public string LastBookJson { get; set; } = "{}";
    public bool NativeBound { get; set; } = false;

    // Action-window anomaly & visual observation gate flags mirrored from C++ physics_core
    public int VirtualScreenDragCount { get; private set; } = 0;
    public bool VirtualUnseenTriggered { get; private set; } = false;
    public bool Ch2MirrorSpanObserved { get; private set; } = false;
    public bool Ch2ReflectChecked { get; private set; } = false;
    public bool Ch2PinholeChecked { get; private set; } = false;
    public bool Ch4PlateauObserved { get; private set; } = false;
    public bool Ch4DoubleCupObserved { get; private set; } = false;
    public bool Ch4WhiteGasZoneA { get; private set; } = false;
    public bool Ch4WhiteGasZoneB { get; private set; } = false;
    // Grade 8 Spring observation gates mirrored from Density/Mechanics/FluidBuoyancy/MicroCosmic engines
    public bool G8BMassInvariantSeen { get; private set; } = false;
    public bool G8BDensityCutSeen { get; private set; } = false;
    public bool G8BDensityErrorSeen { get; private set; } = false;
    public bool G8BFrictionSeen { get; private set; } = false;
    public bool G8BGalileoZeroSeen { get; private set; } = false;
    public bool G8BBuoyPlateauSeen { get; private set; } = false;
    public bool G8BStoneBoatSeen { get; private set; } = false;
    public bool G8BChargeLedgerSeen { get; private set; } = false;

    private float _ch2MinU = 80.0f;
    private float _ch2MaxU = 80.0f;
    private int _tickSeq = 0;
    private string[] _recentActions;

    public PhysicsCoreClient()
    {
        _recentActions = new string[0];
    }

    public int ActionCount()
    {
        return _recentActions.Length;
    }

    public string BuildActionJson(int timestampMs, string controlId, string eventType, float numericValue, string stringValue)
    {
        return "{\"timestamp_ms\":" + ("" + timestampMs)
            + ",\"control_id\":\"" + controlId
            + "\",\"event_type\":\"" + eventType
            + "\",\"numeric_value\":" + LabPresetsCatalog.Fmt1(numericValue)
            + ",\"string_value\":\"" + stringValue + "\"}";
    }

    public string BuildTutorInputJson(string utterance, string inputMode, bool reverseErrorMode)
    {
        string rev = reverseErrorMode ? "true" : "false";
        return "{\"student_utterance\":\"" + utterance
            + "\",\"input_mode\":\"" + inputMode
            + "\",\"reverse_error_mode\":" + rev + "}";
    }

    public void SwitchLab(string labId)
    {
        ActiveLabId = labId;
    }

    // Records a standardized ActionEvent into the 10-event sliding window and evaluates
    // deterministic visual observation gates aligned with C++ physics_core engines (G8A + G8B).
    public string DispatchAction(string labId, string controlId, string eventType, float numericValue, string stringValue)
    {
        ActiveLabId = labId;
        _tickSeq = _tickSeq + 500;
        string json = BuildActionJson(_tickSeq, controlId, eventType, numericValue, stringValue);
        LastActionJson = json;

        if (_recentActions.Length >= 10)
        {
            string[] trimmed = new string[0];
            int i = 1;
            while (i < _recentActions.Length)
            {
                trimmed.Push(_recentActions[i]);
                i = i + 1;
            }
            _recentActions = trimmed;
        }
        _recentActions.Push(json);

        // Ch2 observation gates (mirrors OpticsEngine.cpp)
        if (controlId == "mirror_u_cm")
        {
            if (numericValue < _ch2MinU) { _ch2MinU = numericValue; }
            if (numericValue > _ch2MaxU) { _ch2MaxU = numericValue; }
            if ((_ch2MaxU - _ch2MinU) >= 30.0f) { Ch2MirrorSpanObserved = true; }
        }
        else if (controlId == "mirror_ruler_check")
        {
            Ch2MirrorSpanObserved = true;
        }
        else if (controlId == "mirror_rotate_knob" || controlId == "paper_fold_btn" || controlId == "incident_angle_deg")
        {
            Ch2ReflectChecked = true;
        }
        else if (controlId == "pinhole_aperture_slider" || controlId == "aperture_shape_selector" || controlId == "shadow_compare_toggle")
        {
            Ch2PinholeChecked = true;
        }

        // Ch4 observation gates (mirrors ThermalPhaseEngine.cpp)
        if ((controlId == "advance_time_s" || controlId == "set_time_s") && numericValue >= 40.0f && numericValue <= 80.0f)
        {
            Ch4PlateauObserved = true;
        }
        else if (controlId == "set_pressure_kpa" || controlId == "inspect_heat_flux")
        {
            Ch4DoubleCupObserved = true;
        }
        else if (controlId == "magnifier_zone")
        {
            if (stringValue == "zone_a_gap") { Ch4WhiteGasZoneA = true; }
            if (stringValue == "zone_b_cloud") { Ch4WhiteGasZoneB = true; }
        }

        // G8B gates (accept both exact C++ physics_core controlIds and legacy generic aliases)
        if (labId == "ch06_balance_measure" && (controlId == "set_planet" || controlId == "set_state_form" || controlId == "toggle_a")) { G8BMassInvariantSeen = true; }
        if (labId == "ch06_density_cut" && (controlId == "set_cut_denom" || controlId == "mode_cycle")) { G8BDensityCutSeen = true; }
        if (labId == "ch06_density_error" && (controlId == "set_measure_order" || controlId == "set_liquid_residue_ml" || controlId == "toggle_a")) { G8BDensityErrorSeen = true; }
        if (labId == "ch07_friction_bench" && (controlId == "set_pull_n" || controlId == "set_walk_push" || controlId == "set_pull_board_mode" || controlId == "param_a" || controlId == "toggle_a")) { G8BFrictionSeen = true; }
        if (labId == "ch08_galileo_track" && ((controlId == "set_mu" && numericValue <= 0.001f) || (controlId == "mode_cycle" && numericValue >= 3.0f))) { G8BGalileoZeroSeen = true; }
        if (labId == "ch09_buoyancy_depth" && (controlId == "set_winch_depth_cm" || controlId == "param_a") && numericValue >= 10.0f) { G8BBuoyPlateauSeen = true; }
        if (labId == "ch09_float_boat" && (controlId == "set_stone_dropped" || controlId == "toggle_a")) { G8BStoneBoatSeen = true; }
        if (labId == "ch10_electrostatic" && (controlId == "set_rub_count" || controlId == "param_a") && numericValue >= 1.0f) { G8BChargeLedgerSeen = true; }

        return json;
    }

    // Tracks screen drags when u < f to detect M_LENS_VIRTUAL_UNSEEN (mirrors MisconceptionEngine::EvaluateActionWindow).
    // Returns true on the turn the 3-drag threshold is crossed.
    public bool TrackLensScreenDrag(float uCm, float fCm, float screenCm)
    {
        DispatchAction("ch03_convex_lens", "screen_x_cm", "drag_end", screenCm, "");
        if (uCm < fCm - 0.05f)
        {
            VirtualScreenDragCount = VirtualScreenDragCount + 1;
            if (VirtualScreenDragCount >= 3 && !VirtualUnseenTriggered)
            {
                VirtualUnseenTriggered = true;
                return true;
            }
        }
        else
        {
            VirtualScreenDragCount = 0;
        }
        return false;
    }

    public bool HasCh2VisualGate(int subMode)
    {
        if (subMode == 0) { return Ch2MirrorSpanObserved; }
        if (subMode == 1) { return Ch2ReflectChecked; }
        return Ch2PinholeChecked;
    }

    public bool HasCh4VisualGate(int subMode)
    {
        if (subMode == 0) { return Ch4PlateauObserved; }
        if (subMode == 1) { return Ch4DoubleCupObserved; }
        return Ch4WhiteGasZoneA && Ch4WhiteGasZoneB;
    }

    public void RecordNativeSnapshot(string labId, string snapshotJson)
    {
        ActiveLabId = labId;
        LastSnapshotJson = snapshotJson;
    }

    public void RecordNativeTutorOutput(string tutorJson)
    {
        LastTutorJson = tutorJson;
    }

    public void RecordNativeBook(string bookJson)
    {
        LastBookJson = bookJson;
    }
}
