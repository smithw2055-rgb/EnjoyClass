#pragma once

#include <cstddef>
#include <cstdint>
#include <functional>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/IAiTutorProvider.hpp"
#include "enjoyclass/IHttpStreamClient.hpp"
#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/TutorOutputGuardrail.hpp"

namespace enjoyclass {

struct CloudLlmConfig {
    std::string endpointUrl = "https://api.enjoyclass.local/v1/chat/completions";
    std::string apiKey;
    std::string modelName = "gemini-2.5-flash";
    std::uint32_t timeoutMs = 3500u;
    std::size_t maxHistoryTurns = 4u;
};

struct DialogueTurn {
    std::string role; // "student" | "tutor"
    std::string text;
};

// L2 Cloud Streaming LLM Tutor Provider (zero-dependency, /GR- safe).
// Assembles anti-hallucination System Prompt from PhysicsSnapshot v2.0, parses strict JSON output,
// enforces TutorOutputGuardrail (pre-check + numerical consistency + direct-answer blocker), and
// cleanly degrades on network/timeout/malformed responses.
class CloudLlmTutorProvider final : public IAiTutorProvider {
public:
    CloudLlmTutorProvider(
        IHttpStreamClient& httpClient,
        const MisconceptionEngine& engine,
        CloudLlmConfig config = {}) noexcept;

    // Builds the production anti-hallucination system prompt grounded in PhysicsSnapshot v2.0.
    [[nodiscard]] std::string BuildSystemPrompt(const TutorTurnInput& input) const;

    // Builds the JSON request payload (system prompt + rolling 4-turn history + student utterance).
    [[nodiscard]] std::string BuildRequestPayloadJson(const TutorTurnInput& input) const;

    // Parses strict JSON (or ```json fenced block) into TutorTurnOutput; returns false if malformed.
    [[nodiscard]] static bool ParseStructuredResponse(
        std::string_view rawResponse,
        TutorTurnOutput& outOutput);

    void ClearHistory() noexcept { history_.clear(); }
    [[nodiscard]] const std::vector<DialogueTurn>& History() const noexcept { return history_; }
    [[nodiscard]] bool LastTurnFailed() const noexcept { return lastTurnFailed_; }

    // IAiTutorProvider contract
    TutorTurnOutput RespondSync(const TutorTurnInput& input) override;

    void RespondStream(
        const TutorTurnInput& input,
        std::function<void(std::string_view tokenChunk)> onToken,
        std::function<void(const TutorTurnOutput& finalOutput)> onComplete) override;

    void RequestGuidance(const AiTutorRequest& request, AiTutorCallbacks callbacks) override;
    void Cancel(std::uint64_t requestId) noexcept override;
    [[nodiscard]] AiTutorState State() const noexcept override { return state_; }

private:
    struct ActiveContext {
        std::optional<MisconceptionTag> tag;
        std::uint8_t tier = 1u;
    };

    [[nodiscard]] ActiveContext ResolveActiveContext(const PhysicsSnapshot& snapshot) const noexcept;
    void AppendHistory(std::string_view studentUtterance, std::string_view tutorReply);

    IHttpStreamClient& httpClient_;
    const MisconceptionEngine& engine_;
    CloudLlmConfig config_;
    TutorOutputGuardrail guardrail_{};
    std::vector<DialogueTurn> history_;
    AiTutorState state_ = AiTutorState::Idle;
    std::uint64_t activeHttpHandle_ = 0u;
    bool lastTurnFailed_ = false;
};

} // namespace enjoyclass
