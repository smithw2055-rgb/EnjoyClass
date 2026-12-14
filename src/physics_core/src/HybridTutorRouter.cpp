#include "enjoyclass/HybridTutorRouter.hpp"

namespace enjoyclass {

namespace {

bool Contains(std::string_view haystack, std::string_view needle) noexcept {
    return !needle.empty() && haystack.find(needle) != std::string_view::npos;
}

bool HasVerifyingTag(const PhysicsSnapshot& snapshot) noexcept {
    for (const auto& entry : snapshot.misconceptions) {
        if (entry.status == MisconceptionStatus::Verifying) {
            return true;
        }
    }
    return false;
}

} // namespace

HybridTutorRouter::HybridTutorRouter(
    const MisconceptionEngine& engine,
    CloudLlmTutorProvider* cloudProvider,
    const IHttpStreamClient* transportStatus) noexcept
    : engine_(engine),
      localProvider_(engine),
      cloudProvider_(cloudProvider),
      transportStatus_(transportStatus) {}

TutorRoute HybridTutorRouter::ChooseRoute(const TutorTurnInput& input) const noexcept {
    if (cloudProvider_ == nullptr) {
        return TutorRoute::LocalRuleFastTrack;
    }
    if (transportStatus_ != nullptr && !transportStatus_->IsOnline()) {
        return TutorRoute::LocalRuleFastTrack;
    }

    // Standard system events (prediction lock-in, action-window anomaly) always use L1 (<20ms, zero cost).
    if (input.inputMode == "system_event" && !input.reverseErrorMode) {
        return TutorRoute::LocalRuleFastTrack;
    }

    // Free-form student speech/text, reverse-error rebuttal, or VERIFYING oral assessment escalates to L2.
    if (input.inputMode == "free_text" || input.inputMode == "voice" || input.reverseErrorMode) {
        return TutorRoute::CloudLlmStream;
    }

    if (input.inputMode == "quick_chip") {
        const bool asksWhy = Contains(input.studentUtterance, "为什么") || Contains(input.studentUtterance, "怎么解释");
        if (asksWhy || (HasVerifyingTag(input.snapshot) && !input.studentUtterance.empty())) {
            return TutorRoute::CloudLlmStream;
        }
        return TutorRoute::LocalRuleFastTrack;
    }

    return TutorRoute::LocalRuleFastTrack;
}

TutorTurnOutput HybridTutorRouter::RespondSync(const TutorTurnInput& input) {
    TutorTurnOutput result;
    RespondStream(
        input,
        nullptr,
        [&](const TutorTurnOutput& out) { result = out; });
    return result;
}

void HybridTutorRouter::RespondStream(
    const TutorTurnInput& input,
    std::function<void(std::string_view tokenChunk)> onToken,
    std::function<void(const TutorTurnOutput& finalOutput)> onComplete) {
    // 0. Run pre-check safety guard once across both L1 & L2 tracks.
    const InputSafetyResult safety = TutorOutputGuardrail::CheckStudentInputSafety(input.studentUtterance);
    if (safety.decision != InputSafetyDecision::Safe) {
        ++metrics_.safetyRedirectCount;
        TutorTurnOutput blocked;
        blocked.routeUsed = TutorRoute::LocalRuleFastTrack;
        blocked.replyText = safety.redirectReply;
        blocked.guardrailTriggered = true;
        blocked.guardrailReason = safety.reason;
        blocked.quickChips = TutorOutputGuardrail::DefaultFallbackChips(input.snapshot.labId, std::nullopt);
        if (onToken) {
            onToken(blocked.replyText);
        }
        state_ = AiTutorState::Idle;
        if (onComplete) {
            onComplete(blocked);
        }
        return;
    }

    const TutorRoute route = ChooseRoute(input);
    if (route == TutorRoute::LocalRuleFastTrack) {
        ++metrics_.l1DirectCount;
        state_ = AiTutorState::Streaming;
        localProvider_.RespondStream(
            input,
            onToken,
            [&](const TutorTurnOutput& out) {
                state_ = AiTutorState::Idle;
                if (onComplete) {
                    onComplete(out);
                }
            });
        return;
    }

    // L2 Cloud LLM track with automatic seamless fallback to L1 on timeout/error/malformed JSON.
    state_ = AiTutorState::Streaming;
    bool l2EmittedTokens = false;
    cloudProvider_->RespondStream(
        input,
        [&](std::string_view chunk) {
            l2EmittedTokens = true;
            if (onToken) {
                onToken(chunk);
            }
        },
        [&](const TutorTurnOutput& cloudOut) {
            const bool cloudFailed = cloudProvider_->LastTurnFailed() || cloudOut.replyText.empty();
            if (!cloudFailed) {
                ++metrics_.l2SuccessCount;
                state_ = AiTutorState::Idle;
                if (onComplete) {
                    onComplete(cloudOut);
                }
                return;
            }

            // Seamless fallback to L1 deterministic local rule provider.
            ++metrics_.l2FallbackToL1Count;
            TutorTurnOutput fallbackOut = localProvider_.RespondSync(input);
            fallbackOut.routeUsed = TutorRoute::LocalRuleFastTrack;
            fallbackOut.guardrailTriggered = true;
            if (fallbackOut.guardrailReason.empty()) {
                fallbackOut.guardrailReason =
                    cloudOut.guardrailReason.empty() ? "l2_fallback_to_l1" : ("fallback:" + cloudOut.guardrailReason);
            }
            if (!l2EmittedTokens && onToken) {
                onToken(fallbackOut.replyText);
            }
            state_ = AiTutorState::Idle;
            if (onComplete) {
                onComplete(fallbackOut);
            }
        });
}

void HybridTutorRouter::RequestGuidance(const AiTutorRequest& request, AiTutorCallbacks callbacks) {
    TutorTurnInput input;
    input.studentUtterance = request.studentUtterance;
    input.inputMode = request.studentUtterance.empty() ? "system_event" : "free_text";
    input.snapshot.misconceptions.push_back(SnapshotMisconceptionEntry{
        std::string(MisconceptionEngine::TagCode(request.activeTag)),
        MisconceptionStatus::Active,
        TriggerSource::BlindPrediction,
        request.socraticTier,
        0u,
        0u,
    });

    RespondStream(
        input,
        [&](std::string_view chunk) {
            if (callbacks.onToken) {
                callbacks.onToken(request.requestId, chunk);
            }
        },
        [&](const TutorTurnOutput& out) {
            if (callbacks.onComplete) {
                const AiTutorState finalState = (out.routeUsed == TutorRoute::LocalRuleFastTrack)
                    ? AiTutorState::FallbackOffline
                    : AiTutorState::Idle;
                callbacks.onComplete(request.requestId, finalState, out.replyText);
            }
        });
}

void HybridTutorRouter::Cancel(std::uint64_t requestId) noexcept {
    localProvider_.Cancel(requestId);
    if (cloudProvider_ != nullptr) {
        cloudProvider_->Cancel(requestId);
    }
    state_ = AiTutorState::Idle;
}

} // namespace enjoyclass
