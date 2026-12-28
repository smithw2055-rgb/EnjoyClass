#ifndef ENJOYCLASS_MATH_C_API_H
#define ENJOYCLASS_MATH_C_API_H

#include <stddef.h>
#include <stdint.h>

#if defined(__EMSCRIPTEN__)
#include <emscripten/emscripten.h>
#define ENJOYCLASS_MATH_API EMSCRIPTEN_KEEPALIVE
#elif defined(_WIN32) && defined(ENJOYCLASS_BUILD_SHARED)
#define ENJOYCLASS_MATH_API __declspec(dllexport)
#elif defined(__GNUC__) || defined(__clang__)
#define ENJOYCLASS_MATH_API __attribute__((visibility("default")))
#else
#define ENJOYCLASS_MATH_API
#endif

#ifdef __cplusplus
extern "C" {
#endif

typedef struct EcMathSessionOpaque* EcMathSessionHandle;

#define EC_MATH_ERR_INVALID_ARG (-1)
#define EC_MATH_ERR_BUFFER_TOO_SMALL (-2)

ENJOYCLASS_MATH_API EcMathSessionHandle ec_math_session_create(const char* student_id);
ENJOYCLASS_MATH_API void ec_math_session_destroy(EcMathSessionHandle handle);

// Switches active math coach across all 28 G8A coachIds (19 sync lessons + 9 capstone models).
// Returns 1 on success, 0 otherwise.
ENJOYCLASS_MATH_API int ec_math_switch_coach(EcMathSessionHandle handle, const char* coach_id);

// Dispatches an action JSON ({"controlId":"...","eventType":"...","numericValue":0,"stringValue":"...","timestampMs":0})
// and writes updated MathSnapshot v1.0 JSON to out_buf.
ENJOYCLASS_MATH_API int ec_math_dispatch_action_json(
    EcMathSessionHandle handle,
    const char* action_json,
    char* out_buf,
    size_t buf_cap);

// Writes current MathSnapshot v1.0 JSON into out_buf.
ENJOYCLASS_MATH_API int ec_math_get_snapshot_json(
    EcMathSessionHandle handle,
    char* out_buf,
    size_t buf_cap);

// Writes priority-sorted Math Misconception Book JSON into out_buf.
ENJOYCLASS_MATH_API int ec_math_get_misconception_book_json(
    EcMathSessionHandle handle,
    char* out_buf,
    size_t buf_cap);

// Dual-gate tag resolution (requires visual counter-evidence + 2 consecutive transfer passes).
// pass_increment defaults to 1 (pass 2 to commit a verified 2-item streak in one call).
// Returns 1 if CLEARED, 0 if blocked/pending second pass, -1 if invalid.
ENJOYCLASS_MATH_API int ec_math_try_resolve_tag(
    EcMathSessionHandle handle,
    const char* tag_code,
    int transfer_passed,
    int pass_increment,
    uint64_t timestamp_ms);

// Checks student input for direct-answer demand / jailbreak and writes JSON report.
ENJOYCLASS_MATH_API int ec_math_check_input_json(
    EcMathSessionHandle handle,
    const char* utterance,
    char* out_buf,
    size_t buf_cap);

// Sanitizes a tutor reply through the 4-layer MathTutorGuardrail grounded in current snapshot.
ENJOYCLASS_MATH_API int ec_math_sanitize_tutor_json(
    EcMathSessionHandle handle,
    const char* active_tag_code,
    int socratic_tier,
    const char* reply_text,
    char* out_buf,
    size_t buf_cap);

#ifdef __cplusplus
}
#endif

#endif /* ENJOYCLASS_MATH_C_API_H */
