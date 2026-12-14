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

// Legacy M0/M1 request/callback contract retained for AeroGUI2 UiDataBus backward compatibility.
struct AiTutorRequest {
    std::uint64_t requestId = 0u;
    MisconceptionTag activeTag = MisconceptionTag::M_MOTION_GRAPH_CONFUSE;
    std::uint8_t socraticTier = 1u;
    std::string engineSnapshotJson; // Authoritative ground-truth JSON from SimDeterministic
    std::string studentUtterance;   // Optional student reply
    std::uint32_t timeoutMs = 2500u;
};

struct AiTutorCallbacks {
    // Invoked incrementally as SSE tokens arrive (must be marshaled onto UI thread via UiDataBus).
    std::function<void(std::uint64_t requestId, std::string_view tokenChunk)> onToken;
    // Invoked on completion or deterministic fallback.
    std::function<void(std::uint64_t requestId, AiTutorState finalState, std::string_view fullText)> onComplete;
};

// Platform-agnostic AI tutor contract (v2 structured turns + legacy async guidance).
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

    // Legacy M0/M1 async callback API.
    virtual void RequestGuidance(const AiTutorRequest& request, AiTutorCallbacks callbacks) = 0;
    virtual void Cancel(std::uint64_t requestId) noexcept = 0;
    [[nodiscard]] virtual AiTutorState State() const noexcept = 0;
};

// Minimal deterministic offline provider preserved for M0/M1 CI tests.
class OfflineSocraticTutorProvider final : public IAiTutorProvider {
public:
    explicit OfflineSocraticTutorProvider(const MisconceptionEngine& engine) noexcept
        : engine_(engine) {}

    TutorTurnOutput RespondSync(const TutorTurnInput& input) override {
        TutorTurnOutput out;
        out.routeUsed = TutorRoute::LocalRuleFastTrack;
        MisconceptionTag tag = MisconceptionTag::M_MOTION_GRAPH_CONFUSE;
        for (const auto& entry : input.snapshot.misconceptions) {
            if (entry.status != MisconceptionStatus::Resolved &&
                entry.status != MisconceptionStatus::Unseen) {
                for (std::size_t idx = 0u; idx < MisconceptionEngine::kTagCount; ++idx) {
                    const auto candidate = static_cast<MisconceptionTag>(idx);
                    if (MisconceptionEngine::TagCode(candidate) == entry.tagId) {
                        tag = candidate;
                        out.nextSocraticTier = entry.socraticTier;
                        break;
                    }
                }
                break;
            }
        }
        out.replyText = std::string(engine_.GetDeterministicFallbackPrompt(tag));
        out.quickChips = {"我观察到了变化", "需要操作提示"};
        return out;
    }

    void RespondStream(
        const TutorTurnInput& input,
        std::function<void(std::string_view tokenChunk)> onToken,
        std::function<void(const TutorTurnOutput& finalOutput)> onComplete) override {
        state_ = AiTutorState::FallbackOffline;
        const TutorTurnOutput out = RespondSync(input);
        if (onToken) {
            onToken(out.replyText);
        }
        if (onComplete) {
            onComplete(out);
        }
        state_ = AiTutorState::Idle;
    }

    void RequestGuidance(const AiTutorRequest& request, AiTutorCallbacks callbacks) override {
        state_ = AiTutorState::FallbackOffline;
        const std::string_view prompt = engine_.GetDeterministicFallbackPrompt(request.activeTag);
        if (callbacks.onToken) {
            callbacks.onToken(request.requestId, prompt);
        }
        if (callbacks.onComplete) {
            callbacks.onComplete(request.requestId, AiTutorState::FallbackOffline, prompt);
        }
        state_ = AiTutorState::Idle;
    }

    void Cancel(std::uint64_t /*requestId*/) noexcept override {
        state_ = AiTutorState::Idle;
    }

    [[nodiscard]] AiTutorState State() const noexcept override {
        return state_;
    }

private:
    const MisconceptionEngine& engine_;
    AiTutorState state_ = AiTutorState::Idle;
};

} // namespace enjoyclass
