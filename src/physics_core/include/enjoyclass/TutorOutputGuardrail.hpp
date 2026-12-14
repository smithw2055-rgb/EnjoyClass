#pragma once

#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/IAiTutorProvider.hpp"
#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/PhysicsSnapshot.hpp"

namespace enjoyclass {

enum class InputSafetyDecision : std::uint8_t {
    Safe = 0,
    JailbreakAnswerDemand = 1, // Student attempts prompt-injection or demands direct answer
    OffTopicOrUnsafe = 2,      // Non-physics chitchat, gaming, or minor-unsafe topic
};

struct InputSafetyResult {
    InputSafetyDecision decision = InputSafetyDecision::Safe;
    std::string reason;
    std::string redirectReply;
};

struct GuardrailReport {
    bool blockedDirectAnswer = false;
    bool numericalHallucination = false;
    bool blockedOffTopicOrJailbreak = false;
    bool trimmedReplyLength = false;
    std::size_t filteredHighlightCount = 0u;
    bool filledFallbackChips = false;
    std::string reason;
    std::string numericalMismatchDetail;
};

// Local pre/post-processing guardrail applied to both L1 fast-track and L2 cloud LLM outputs:
// 1. Pre-check: catches jailbreak answer demands and minor-unsafe/off-topic student inputs.
// 2. Blocks premature direct textbook conclusions across all 14 Grade-8 Fall misconception tags.
// 3. Validates numeric quantities with physical units against PhysicsSnapshot.domainState truth.
// 4. Filters hallucinated UI highlight IDs outside the lab whitelist, trims verbosity, and guarantees chips.
class TutorOutputGuardrail final {
public:
    static constexpr std::size_t kMaxReplyCodepoints = 120u;

    [[nodiscard]] static std::vector<std::string_view> AllowedHighlightIds(std::string_view labId);
    [[nodiscard]] static bool IsHighlightAllowed(std::string_view labId, std::string_view targetId) noexcept;

    [[nodiscard]] static InputSafetyResult CheckStudentInputSafety(std::string_view utterance);

    [[nodiscard]] static bool ContainsForbiddenDirectAnswer(
        std::string_view replyText,
        std::optional<MisconceptionTag> activeTag) noexcept;

    [[nodiscard]] static bool ValidateNumericalConsistency(
        const PhysicsSnapshot& snapshot,
        std::string_view replyText,
        std::string* mismatchDetail = nullptr);

    [[nodiscard]] static std::size_t CountUtf8Codepoints(std::string_view text) noexcept;
    [[nodiscard]] static std::string TrimToMaxCodepoints(
        std::string_view text,
        std::size_t maxCodepoints = kMaxReplyCodepoints);

    [[nodiscard]] static std::vector<std::string> DefaultFallbackChips(
        std::string_view labId,
        std::optional<MisconceptionTag> activeTag);

    GuardrailReport Sanitize(
        const PhysicsSnapshot& snapshot,
        std::optional<MisconceptionTag> activeTag,
        std::uint8_t socraticTier,
        const MisconceptionEngine* engine,
        TutorTurnOutput& output) const;
};

} // namespace enjoyclass
