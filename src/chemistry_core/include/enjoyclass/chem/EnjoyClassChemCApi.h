#ifndef ENJOYCLASS_CHEM_C_API_H
#define ENJOYCLASS_CHEM_C_API_H

#include <stddef.h>
#include <stdint.h>

#if defined(__EMSCRIPTEN__)
#include <emscripten/emscripten.h>
#define ENJOYCLASS_CHEM_API EMSCRIPTEN_KEEPALIVE
#elif defined(_WIN32) && defined(ENJOYCLASS_BUILD_SHARED)
#define ENJOYCLASS_CHEM_API __declspec(dllexport)
#elif defined(__GNUC__) || defined(__clang__)
#define ENJOYCLASS_CHEM_API __attribute__((visibility("default")))
#else
#define ENJOYCLASS_CHEM_API
#endif

#ifdef __cplusplus
extern "C" {
#endif

typedef struct EcChemSessionOpaque* EcChemSessionHandle;

#define EC_CHEM_ERR_INVALID_ARG (-1)
#define EC_CHEM_ERR_BUFFER_TOO_SMALL (-2)

ENJOYCLASS_CHEM_API EcChemSessionHandle ec_chem_session_create(const char* student_id);
ENJOYCLASS_CHEM_API void ec_chem_session_destroy(EcChemSessionHandle handle);

// Switches active chemistry lab across all 16 G9A labIds. Returns 1 on success, 0 otherwise.
ENJOYCLASS_CHEM_API int ec_chem_switch_lab(EcChemSessionHandle handle, const char* lab_id);

// Dispatches an action JSON ({"controlId":"...","eventType":"...","numericValue":0,"stringValue":"...","timestampMs":0})
// and writes updated ChemistrySnapshot v1.0 JSON to out_buf.
ENJOYCLASS_CHEM_API int ec_chem_dispatch_action_json(
    EcChemSessionHandle handle,
    const char* action_json,
    char* out_buf,
    size_t buf_cap);

// Writes current ChemistrySnapshot v1.0 JSON into out_buf.
ENJOYCLASS_CHEM_API int ec_chem_get_snapshot_json(
    EcChemSessionHandle handle,
    char* out_buf,
    size_t buf_cap);

// Writes priority-sorted Chemistry Misconception Book JSON into out_buf.
ENJOYCLASS_CHEM_API int ec_chem_get_misconception_book_json(
    EcChemSessionHandle handle,
    char* out_buf,
    size_t buf_cap);

// Dual-gate tag resolution. Returns 1 if RESOLVED, 0 if blocked, -1 if invalid.
ENJOYCLASS_CHEM_API int ec_chem_try_resolve_tag(
    EcChemSessionHandle handle,
    const char* tag_code,
    int rubric_passed,
    uint64_t timestamp_ms);

// Runs Chemistry pre-check input safety (dangerous home-mixing / jailbreak) and returns JSON report.
ENJOYCLASS_CHEM_API int ec_chem_check_input_safety_json(
    EcChemSessionHandle handle,
    const char* utterance,
    char* out_buf,
    size_t buf_cap);

// Sanitizes a tutor reply through the 4-layer ChemistryTutorGuardrail grounded in current snapshot.
ENJOYCLASS_CHEM_API int ec_chem_sanitize_tutor_json(
    EcChemSessionHandle handle,
    const char* active_tag_code,
    int socratic_tier,
    const char* reply_text,
    char* out_buf,
    size_t buf_cap);

#ifdef __cplusplus
}
#endif

#endif /* ENJOYCLASS_CHEM_C_API_H */
