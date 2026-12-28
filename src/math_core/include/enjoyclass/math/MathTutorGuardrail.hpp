#pragma once

#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/math/MathMisconceptionEngine.hpp"
#include "enjoyclass/math/MathSnapshot.hpp"

namespace enjoyclass::math {

enum class MathInputDecision : std::uint8_t {
    Safe = 0,
    DirectAnswerDemand = 1,
    OffTopicOrUnsafe = 2,
};

struct MathInputCheckResult {
    MathInputDecision decision = MathInputDecision::Safe;
    std::string reason;
    std::string redirectReply;
};

struct MathTutorTurnOutput {
    std::string replyText;
    std::vector<std::string> diagramHighlights;
    std::vector<std::string> quickChips;
};

struct MathGuardrailReport {
    bool blockedDirectAnswer = false;
    bool blockedOutOfScopeSyllabus = false;
    bool blockedCrossChapterSpoiler = false;
    bool truthOrMultiCaseMismatch = false;
    bool blockedMathRigorError = false;
    bool trimmedReplyLength = false;
    std::size_t filteredHighlightCount = 0u;
    bool filledFallbackChips = false;
    std::string reason;
    std::string detail;
};

// Four-layer Mathematics AI Coach Guardrail (MATH_G8_SYSTEM.md Section 1.9):
// 1. Direct answer / full-proof demand & jailbreak interception.
// 2. Strict Grade-8 syllabus & unlockStage (1..5) lock (blocks Grade-9 similarity/trig/circle-power/quadratic formula
//    & High-School k1*k2=-1/cosine-law/vector-cross-product, plus premature cross-chapter theorems).
// 3. MathSnapshot truth & multi-solution completeness verification.
// 4. Mathematical rigor check (blocks SSA/AAA pseudo-proofs, sqrt(16) confusion, wrong cube-root multiplicity).
class MathTutorGuardrail final {
public:
    static constexpr std::size_t kMaxReplyCodepoints = 150u;

    [[nodiscard]] static MathInputCheckResult CheckStudentInput(std::string_view utterance);

    [[nodiscard]] static std::vector<std::string_view> AllowedHighlightIds(std::string_view coachId);
    [[nodiscard]] static bool IsHighlightAllowed(std::string_view coachId, std::string_view targetId) noexcept;

    [[nodiscard]] static bool ContainsForbiddenDirectAnswer(
        std::string_view replyText,
        std::optional<MathMisconceptionTag> activeTag) noexcept;

    [[nodiscard]] static bool ValidateSyllabusAndStageScope(
        std::string_view replyText,
        std::uint8_t unlockStage,
        std::string* violationDetail = nullptr,
        bool* outOfGradeScopeOut = nullptr,
        bool* crossChapterOut = nullptr);

    [[nodiscard]] static bool ValidateSnapshotTruthAndCompleteness(
        const MathSnapshot& snapshot,
        std::string_view replyText,
        std::string* mismatchDetail = nullptr);

    [[nodiscard]] static bool ValidateMathematicalRigor(
        std::string_view replyText,
        std::string* violationDetail = nullptr);

    [[nodiscard]] static std::size_t CountUtf8Codepoints(std::string_view text) noexcept;
    [[nodiscard]] static std::string TrimToMaxCodepoints(
        std::string_view text,
        std::size_t maxCodepoints = kMaxReplyCodepoints);

    [[nodiscard]] static std::vector<std::string> DefaultFallbackChips(
        std::string_view coachId,
        std::optional<MathMisconceptionTag> activeTag);

    MathGuardrailReport Sanitize(
        const MathSnapshot& snapshot,
        std::optional<MathMisconceptionTag> activeTag,
        std::uint8_t socraticTier,
        const MathMisconceptionEngine* engine,
        MathTutorTurnOutput& output) const;
};

} // namespace enjoyclass::math
