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

struct GuardrailReport {
    bool blockedDirectAnswer = false;
    std::size_t filteredHighlightCount = 0u;
    bool filledFallbackChips = false;
    std::string reason;
};

// Local post-processing guardrail applied to both L1 fast-track and L2 cloud LLM outputs:
// 1. Blocks premature direct textbook conclusions / answer leaks before stage 4 / rubric pass.
// 2. Filters out hallucinated UI highlight target IDs outside the lab's whitelist.
// 3. Guarantees non-empty junior-high-friendly quick chips for low-friction interaction.
class TutorOutputGuardrail final {
public:
    [[nodiscard]] static std::vector<std::string_view> AllowedHighlightIds(std::string_view labId);
    [[nodiscard]] static bool IsHighlightAllowed(std::string_view labId, std::string_view targetId) noexcept;

    [[nodiscard]] static bool ContainsForbiddenDirectAnswer(
        std::string_view replyText,
        std::optional<MisconceptionTag> activeTag) noexcept;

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
