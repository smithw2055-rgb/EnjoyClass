#pragma once

#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/PhysicsSnapshot.hpp"

namespace enjoyclass {

struct TransferOptionItem {
    std::string key;       // "A" | "B" | "C"
    std::string text;
    bool isPass = false;   // outcome == "pass"
    std::string mathGapId; // Optional cross-disciplinary math gap ID
};

struct TransferQuestionItem {
    int chapterId = 0;
    std::string itemId;
    std::string targetTag;
    std::string prompt;
    std::vector<TransferOptionItem> options;
    std::string explanation;
};

struct LabHighlightRule {
    std::string labId;
    std::vector<std::string> allowedIds;
};

struct TagTutorRule {
    std::string tagId;
    std::vector<std::string> bannedPhrases;
    std::vector<std::string> fallbackChips;
    std::string tier1Template;
    std::string tier2Template;
    std::string tier3Template;
};

struct TutorRuleSet {
    std::vector<std::string> globalBannedPhrases;
    std::vector<LabHighlightRule> labHighlights;
    std::vector<TagTutorRule> tagRules;

    [[nodiscard]] const TagTutorRule* FindTagRule(std::string_view tagId) const noexcept;
    [[nodiscard]] bool IsHighlightAllowed(std::string_view labId, std::string_view targetId) const noexcept;
    [[nodiscard]] bool ContainsForbiddenPhrase(std::string_view replyText, std::string_view tagId) const noexcept;
};

// Zero-dependency, /GR- safe C++17 data loader for curriculum transfer banks (`transfer/*.json`)
// and externalized L1 tutor / guardrail rules (`tutor_rules_*.json`).
class CurriculumAssetLoader final {
public:
    CurriculumAssetLoader() = default;

    // Loads all `ch*.json` transfer banks + optional `tutor_rules_g8a.json` from a curriculum root directory.
    // Returns number of transfer items successfully loaded.
    std::size_t LoadCurriculumRoot(const std::string& curriculumRootDir);

    // Parses a single transfer bank JSON text and appends items to the loaded bank.
    std::size_t LoadTransferJson(std::string_view jsonText);

    // Parses an externalized tutor_rules JSON text into the active TutorRuleSet.
    bool LoadTutorRulesJson(std::string_view jsonText);

    [[nodiscard]] const std::vector<TransferQuestionItem>& TransferItems() const noexcept { return transferItems_; }
    [[nodiscard]] const TutorRuleSet& Rules() const noexcept { return rules_; }
    [[nodiscard]] bool HasLoadedRules() const noexcept { return !rules_.tagRules.empty(); }

    // Selects a transfer question matching `tagCode`. When multiple items exist for the same tag,
    // prefers an item whose ID differs from `excludeItemId` so retests use fresh isomorphic variants.
    [[nodiscard]] std::optional<TransferQuestionItem> SelectQuestionForTag(
        std::string_view tagCode,
        std::string_view excludeItemId = {}) const;

    // Selects all transfer items for a given chapter (1..5).
    [[nodiscard]] std::vector<TransferQuestionItem> QuestionsForChapter(int chapterId) const;

    // Renders a `{placeholder}` template string using authoritative values from PhysicsSnapshot.domainState.
    [[nodiscard]] static std::string RenderTemplate(
        std::string_view tmpl,
        const PhysicsSnapshot& snapshot);

    // Serializes a TransferQuestionItem into deterministic JSON for C ABI / Studio UI modal.
    [[nodiscard]] static std::string SerializeTransferItemJson(const TransferQuestionItem& item);

private:
    std::vector<TransferQuestionItem> transferItems_;
    TutorRuleSet rules_;
};

} // namespace enjoyclass
