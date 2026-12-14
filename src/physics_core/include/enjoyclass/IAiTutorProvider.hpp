#pragma once

#include <cstdint>
#include <functional>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/PhysicsSnapshot.hpp"

namespace enjoyclass {

enum class AiTutorState : std::uint8_t {
    Idle = 0,
    Streaming = 1,
    FallbackOffline = 2,
    Error = 3,
};

enum class TutorRoute : std::uint8_t {
    LocalRuleFastTrack = 1, // L1: Deterministic local state machine (<20ms, zero cost, offline-safe)
    CloudLlmStream = 2,     // L2: Cloud streaming LLM (free-form dialogue & oral rubric verification)
};

struct UiHighlightDirective {
    std::string targetElementId; // e.g. "channelB_blue_peaks", "lens_lower_rays", "st_y_axis"
    std::string style;           // "pulse_blue" | "pulse_orange" | "draw_arrow"
    std::uint32_t durationMs = 2500u;
};

struct SuggestedPresetAction {
    bool enabled = false;
    std::string buttonLabel; // e.g. "切到等时间分段试试" / "开启光路透视"
    std::string actionJson;  // Dispatched directly back into physics_core on click
};

struct TutorTurnInput {
    PhysicsSnapshot snapshot;
    std::string studentUtterance;          // Voice transcript, typed text, or quick-chip label
    std::string inputMode = "system_event";// "system_event" | "quick_chip" | "free_text" | "voice"
    bool reverseErrorMode = false;         // When true, tutor intentionally voices a misconception for student rebuttal
};

struct TutorTurnOutput {
    TutorRoute routeUsed = TutorRoute::LocalRuleFastTrack;
    std::string replyText;                         // Concise Socratic guidance (1-3 sentences, <=110 chars target)
    std::uint8_t nextSocraticTier = 1u;            // 1=Phenomenon, 2=Method/ControlVar, 3=Counterexample/Transfer
    std::vector<std::string> quickChips;           // 2-4 low-friction tap chips for junior high students
    std::vector<UiHighlightDirective> highlights;  // Synchronized canvas highlight cues
    SuggestedPresetAction presetAction;            // Optional one-click extreme counterexample / scaffold preset
    bool rubricPassed = false;                     // Oral explanation verification result for VERIFYING state
    std::vector<std::string> detectedTags;         // Any M_* tags newly detected from studentUtterance
    bool guardrailTriggered = false;               // True if TutorOutputGuardrail intervened
    std::string guardrailReason;
};

// Platform-agnostic AI tutor contract (v2 structured turns).
// Implementations MUST remain non-blocking so AeroGUI2 DesktopEventHost::CanSleepIdle()
// returns to 0% CPU/GPU usage when no stream is active.
class IAiTutorProvider {
public:
    virtual ~IAiTutorProvider() = default;

    // v2 Structured Socratic turn API (L1 local fast-track & L2 cloud streaming).
    virtual TutorTurnOutput RespondSync(const TutorTurnInput& input) = 0;
    virtual void RespondStream(
        const TutorTurnInput& input,
        std::function<void(std::string_view tokenChunk)> onToken,
        std::function<void(const TutorTurnOutput& finalOutput)> onComplete) = 0;

    virtual void Cancel(std::uint64_t requestId) noexcept = 0;
    [[nodiscard]] virtual AiTutorState State() const noexcept = 0;
};

} // namespace enjoyclass
