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

    // Reads optional runtime configuration from environment variables:
    //   ENJOYCLASS_LLM_ENDPOINT, ENJOYCLASS_LLM_API_KEY, ENJOYCLASS_LLM_MODEL, ENJOYCLASS_LLM_TIMEOUT_MS
    [[nodiscard]] static CloudLlmConfig FromEnvironment();

    // True only when a non-placeholder endpoint and non-empty API key are configured.
    [[nodiscard]] bool IsConfigured() const noexcept;
};

struct DialogueTurn {
    std::string role; // "student" | "tutor"
    std::string text;
};

// Incremental extractor that consumes raw JSON (or ```json fenced) text from an LLM stream
// and emits ONLY the decoded UTF-8 prose inside the top-level `"reply_text"` string field.
// Prevents raw JSON syntax, braces, or metadata fields from ever leaking into the student UI.
class ReplyTextStreamExtractor final {
public:
    void Reset() noexcept;

    // Feeds an incremental chunk of LLM model text and returns newly decoded reply_text UTF-8 delta.
    [[nodiscard]] std::string Feed(std::string_view modelTextChunk);

    [[nodiscard]] bool Finished() const noexcept { return state_ == State::Done; }

private:
    enum class State : std::uint8_t {
        SeekObject = 0,
        InObjectExpectKey = 1,
        InKeyString = 2,
        AfterKeySeekColon = 3,
        AfterColonSeekValue = 4,
        SkipValueString = 5,
        SkipValueOther = 6,
        InReplyString = 7,
        Done = 8,
    };

    void ProcessChar(char ch, std::string& outDelta);
    void EmitPendingUtf8(char byte, std::string& outDelta);

    State state_ = State::SeekObject;
    int depth_ = 0;
    bool inEscape_ = false;
    bool inUnicodeEscape_ = false;
    std::string unicodeHex_;
    std::uint32_t pendingHighSurrogate_ = 0u;
    bool awaitingLowSurrogateSlash_ = false;
    bool awaitingLowSurrogateU_ = false;
    std::string currentKey_;
    bool currentKeyIsReplyText_ = false;
    std::string utf8Hold_;
};

// L2 Cloud Streaming LLM Tutor Provider (zero-dependency, /GR- safe).
// Assembles anti-hallucination System Prompt from PhysicsSnapshot v2.0, supports both SSE
// (OpenAI/Gemini `data: {...}` streams) and plain JSON responses, streams only decoded `reply_text`
// prose tokens to UI callbacks, enforces TutorOutputGuardrail, and cleanly degrades on failures.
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

    // Extracts content delta from a single SSE `data:` JSON payload (OpenAI delta.content or Gemini parts.text).
    [[nodiscard]] static bool ExtractSseContentDelta(
        std::string_view sseDataJson,
        std::string& outDelta);

    // Parses strict JSON (or ```json fenced block) into TutorTurnOutput; returns false if malformed.
    [[nodiscard]] static bool ParseStructuredResponse(
        std::string_view rawResponse,
        TutorTurnOutput& outOutput);

    void ClearHistory() noexcept { history_.clear(); }
    [[nodiscard]] const std::vector<DialogueTurn>& History() const noexcept { return history_; }
    [[nodiscard]] bool LastTurnFailed() const noexcept { return lastTurnFailed_; }
    [[nodiscard]] const CloudLlmConfig& Config() const noexcept { return config_; }

    // IAiTutorProvider contract
    TutorTurnOutput RespondSync(const TutorTurnInput& input) override;

    void RespondStream(
        const TutorTurnInput& input,
        std::function<void(std::string_view tokenChunk)> onToken,
        std::function<void(const TutorTurnOutput& finalOutput)> onComplete) override;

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
