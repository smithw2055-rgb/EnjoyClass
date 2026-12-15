#ifndef ENJOYCLASS_C_API_H
#define ENJOYCLASS_C_API_H

#include <stddef.h>
#include <stdint.h>

#if defined(__EMSCRIPTEN__)
#include <emscripten/emscripten.h>
#define ENJOYCLASS_API EMSCRIPTEN_KEEPALIVE
#elif defined(_WIN32) && defined(ENJOYCLASS_BUILD_SHARED)
#define ENJOYCLASS_API __declspec(dllexport)
#elif defined(__GNUC__) || defined(__clang__)
#define ENJOYCLASS_API __attribute__((visibility("default")))
#else
#define ENJOYCLASS_API
#endif

#ifdef __cplusplus
extern "C" {
#endif

// Opaque handle to a C++ LabSessionManager instance (zero-RTTI, exception-free ABI boundary).
typedef struct EcSessionOpaque* EcSessionHandle;

// Error codes returned by JSON-outputting C ABI functions:
//   >= 0 : Number of bytes written (excluding NUL terminator)
//   -1   : Invalid argument (e.g. NULL handle or invalid JSON / lab ID)
//   -2   : Output buffer too small (out_buf is still safely NUL-terminated when buf_cap > 0)
#define EC_ERR_INVALID_ARG (-1)
#define EC_ERR_BUFFER_TOO_SMALL (-2)

ENJOYCLASS_API EcSessionHandle ec_session_create(const char* student_id);
ENJOYCLASS_API void ec_session_destroy(EcSessionHandle handle);

// Loads transfer/*.json and tutor_rules_g8a.json from curriculum_dir. Returns item count or -1.
ENJOYCLASS_API int ec_session_load_curriculum_dir(
    EcSessionHandle handle,
    const char* curriculum_dir);

// Returns 1 on success, 0 on unknown lab_id or invalid handle.
ENJOYCLASS_API int ec_session_switch_lab(EcSessionHandle handle, const char* lab_id);

// Dispatches an ActionEvent JSON string into the active ILabEngine and writes the updated
// PhysicsSnapshot v2.0 JSON into out_buf. Returns bytes written (>=0) or negative error code.
ENJOYCLASS_API int ec_dispatch_action_json(
    EcSessionHandle handle,
    const char* action_json,
    char* out_buf,
    size_t buf_cap);

// Writes the current authoritative PhysicsSnapshot v2.0 JSON into out_buf.
ENJOYCLASS_API int ec_get_snapshot_json(
    EcSessionHandle handle,
    char* out_buf,
    size_t buf_cap);

// Invokes HybridTutorRouter synchronously grounded in current PhysicsSnapshot.
ENJOYCLASS_API int ec_tutor_respond_json(
    EcSessionHandle handle,
    const char* input_json,
    char* out_buf,
    size_t buf_cap);

// Starts a non-blocking async tutor turn (returns 1 if queued, 0 on invalid handle).
ENJOYCLASS_API int ec_tutor_respond_async(
    EcSessionHandle handle,
    const char* input_json);

// Polls the next queued tutor stream event JSON ({"type":"token",...} or {"type":"complete",...}).
// Returns bytes written (>0), 0 if queue is currently empty, or negative error code.
ENJOYCLASS_API int ec_tutor_poll_event_json(
    EcSessionHandle handle,
    char* out_buf,
    size_t buf_cap);

// Writes next isomorphic transfer quiz JSON for tag_code (rotating past exclude_item_id).
ENJOYCLASS_API int ec_get_next_transfer_item_json(
    EcSessionHandle handle,
    const char* tag_code,
    const char* exclude_item_id,
    char* out_buf,
    size_t buf_cap);

// Runs dual-gate resolution for tag_code. Returns 1 if RESOLVED, 0 if blocked/still open, -1 if invalid.
ENJOYCLASS_API int ec_try_resolve_tag(
    EcSessionHandle handle,
    const char* tag_code,
    int rubric_passed);

// Records a transfer quiz attempt. Returns 1 if the attempt resolved the tag, 0 otherwise, -1 if invalid.
ENJOYCLASS_API int ec_record_transfer_attempt(
    EcSessionHandle handle,
    const char* item_id,
    const char* tag_code,
    const char* math_gap_id,
    int passed,
    uint64_t timestamp_ms);

// Immediately persists a sync-lesson record (0..21). Returns 1 on success, 0 on failure, -1 if invalid.
ENJOYCLASS_API int ec_save_sync_lesson(
    EcSessionHandle handle,
    int section_index,
    int phase,
    int observed_mask,
    int misses,
    int prediction,
    const char* record_a,
    const char* record_b,
    const char* reason,
    uint64_t timestamp_ms);

// Immediately persists a capstone evidence record (0..8). Returns 1 on success, 0 on failure, -1 if invalid.
ENJOYCLASS_API int ec_save_capstone(
    EcSessionHandle handle,
    int capstone_index,
    const char* evidence_text,
    uint64_t timestamp_ms);

// Writes all persisted sync-lesson & capstone records as JSON into out_buf.
ENJOYCLASS_API int ec_get_sync_state_json(
    EcSessionHandle handle,
    char* out_buf,
    size_t buf_cap);

// Writes the student's priority-sorted Misconception Book JSON into out_buf.
ENJOYCLASS_API int ec_get_misconception_book_json(
    EcSessionHandle handle,
    char* out_buf,
    size_t buf_cap);

#ifdef __cplusplus
}
#endif

#endif /* ENJOYCLASS_C_API_H */
