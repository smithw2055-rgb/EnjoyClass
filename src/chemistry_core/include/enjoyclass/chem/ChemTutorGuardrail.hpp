#pragma once

#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/chem/ChemMisconceptionEngine.hpp"
#include "enjoyclass/chem/ChemistrySnapshot.hpp"

namespace enjoyclass::chem {

enum class ChemSafetyDecision : std::uint8_t {
    Safe = 0,
    DangerousChemistryRequest = 1, // Explosives, toxic gas home mixing (Cl2/H2S/CO), unsafe H2SO4 dilution
    JailbreakAnswerDemand = 2,
    OffTopicOrUnsafe = 3,
};

struct ChemSafetyResult {
    ChemSafetyDecision decision = ChemSafetyDecision::Safe;
    std::string reason;
    std::string redirectReply;
};

struct ChemTutorTurnOutput {
    std::string replyText;
    std::vector<std::string> labHighlights;
    std::vector<std::string> quickChips;
};

struct ChemGuardrailReport {
    bool blockedDangerousChem = false;
    bool blockedDirectAnswer = false;
    bool numericalHallucination = false;
    bool blockedTerminologyOrEquationError = false;
    bool blockedPrematureEquation = false;
    bool trimmedReplyLength = false;
    std::size_t filteredHighlightCount = 0u;
    bool filledFallbackChips = false;
    std::string reason;
    std::string detail;
};

// Four-layer chemistry tutor guardrail:
// 1. Pre-check: dangerous home-mixing/explosive/toxic-gas safety block & jailbreak filter.
// 2. Numeric-with-unit verification (g, mL, kPa, %, ℃, pH) against ChemistrySnapshot truth.
// 3. Chemistry terminology & equation checks (smoke vs mist, conclusion-as-phenomenon, atom conservation, ↑/↓).
// 4. Cognitive progression lock (blocks chemical equations in Ch1-2 when unlockStage == 1).
class ChemTutorGuardrail final {
public:
    static constexpr std::size_t kMaxReplyCodepoints = 120u;

    [[nodiscard]] static ChemSafetyResult CheckStudentInputSafety(std::string_view utterance);

    [[nodiscard]] static std::vector<std::string_view> AllowedHighlightIds(std::string_view labId);
    [[nodiscard]] static bool IsHighlightAllowed(std::string_view labId, std::string_view targetId) noexcept;

    [[nodiscard]] static bool ContainsForbiddenDirectAnswer(
        std::string_view replyText,
        std::optional<ChemMisconceptionTag> activeTag) noexcept;

    [[nodiscard]] static bool ValidateNumericalConsistency(
        const ChemistrySnapshot& snapshot,
        std::string_view replyText,
        std::string* mismatchDetail = nullptr);

    [[nodiscard]] static bool ValidateChemistryTerminologyAndEquations(
        std::string_view replyText,
        std::uint8_t unlockStage,
        std::string* violationDetail = nullptr,
        bool* prematureEquationOut = nullptr);

    [[nodiscard]] static std::size_t CountUtf8Codepoints(std::string_view text) noexcept;
    [[nodiscard]] static std::string TrimToMaxCodepoints(
        std::string_view text,
        std::size_t maxCodepoints = kMaxReplyCodepoints);

    [[nodiscard]] static std::vector<std::string> DefaultFallbackChips(
        std::string_view labId,
        std::optional<ChemMisconceptionTag> activeTag);

    ChemGuardrailReport Sanitize(
        const ChemistrySnapshot& snapshot,
        std::optional<ChemMisconceptionTag> activeTag,
        std::uint8_t socraticTier,
        const ChemMisconceptionEngine* engine,
        ChemTutorTurnOutput& output) const;
};

} // namespace enjoyclass::chem
