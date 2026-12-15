module Aero.Physics.Kit;

// Thin RealScript facade representing the Single-Source-of-Truth boundary to C++ physics_core
// (`EnjoyClassCApi.h` / `PhysicsCoreBridge`). Chapter views & controllers dispatch ActionEvent JSON
// through this client instead of duplicating deterministic physics math or fake AI keywords.
public class PhysicsCoreClient
{
    public string ActiveLabId { get; set; } = "ch05_dual_graph";
    public string LastSnapshotJson { get; set; } = "{}";
    public string LastTutorJson { get; set; } = "{}";
    public string LastBookJson { get; set; } = "{}";
    public bool NativeBound { get; set; } = false;

    public string BuildActionJson(long timestampMs, string controlId, string eventType, float numericValue, string stringValue)
    {
        return "{\"timestamp_ms\":" + ("" + timestampMs)
            + ",\"control_id\":\"" + controlId
            + "\",\"event_type\":\"" + eventType
            + "\",\"numeric_value\":" + ("" + numericValue)
            + ",\"string_value\":\"" + stringValue + "\"}";
    }

    public string BuildTutorInputJson(string utterance, string inputMode, bool reverseErrorMode)
    {
        string rev = reverseErrorMode ? "true" : "false";
        return "{\"student_utterance\":\"" + utterance
            + "\",\"input_mode\":\"" + inputMode
            + "\",\"reverse_error_mode\":" + rev + "}";
    }

    public void RecordNativeSnapshot(string labId, string snapshotJson)
    {
        ActiveLabId = labId;
        LastSnapshotJson = snapshotJson;
        NativeBound = true;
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
