#pragma once

#include <array>
#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

namespace enjoyclass::chem {

enum class ChemMisconceptionStatus : std::uint8_t {
    Unseen = 0,
    Active = 1,
    Verifying = 2,
    Resolved = 3,
    Relapsed = 4,
};

enum class ChemTriggerSource : std::uint8_t {
    BlindPrediction = 0,
    SimulationActionLog = 1,
    DialogueClassifier = 2,
};

[[nodiscard]] inline constexpr std::string_view StatusCode(ChemMisconceptionStatus status) noexcept {
    switch (status) {
        case ChemMisconceptionStatus::Unseen: return "UNSEEN";
        case ChemMisconceptionStatus::Active: return "ACTIVE";
        case ChemMisconceptionStatus::Verifying: return "VERIFYING";
        case ChemMisconceptionStatus::Resolved: return "RESOLVED";
        case ChemMisconceptionStatus::Relapsed: return "RELAPSED";
    }
    return "UNSEEN";
}

[[nodiscard]] inline constexpr std::string_view TriggerSourceCode(ChemTriggerSource source) noexcept {
    switch (source) {
        case ChemTriggerSource::BlindPrediction: return "prediction_lock";
        case ChemTriggerSource::SimulationActionLog: return "action_log";
        case ChemTriggerSource::DialogueClassifier: return "dialogue_nlp";
    }
    return "prediction_lock";
}

// 21 Grade-9 Fall (G9A, 2024 HuJiao Ch1-Ch5) misconception tags matching CHEM_MISCONCEPTION_CATALOG.md.
enum class ChemMisconceptionTag : std::uint8_t {
    // Chapter 1: 开启化学之门 (3)
    M_CHEM_CHANGE_PHENOM = 0,
    M_CHEM_PROP_VS_CHANGE = 1,
    M_CHEM_CYLINDER_READ = 2,
    // Chapter 2: 空气与水资源 (7)
    M_CHEM_AIR_MASS_VOL = 3,
    M_CHEM_AIR_O2_ERR = 4,
    M_CHEM_SMOKE_MIST_CONCL = 5,
    M_CHEM_O2_FUEL = 6,
    M_CHEM_CATALYST_YIELD = 7,
    M_CHEM_SUCKBACK_ORDER = 8,
    M_CHEM_WATER_CONTAINS_GAS = 9,
    // Chapter 3: 物质构成的奥秘 (4)
    M_CHEM_ATOM_DIVIDE_STATE = 10,
    M_CHEM_MACRO_MICRO_MIX = 11,
    M_CHEM_ELEM_COUNT_ATOM = 12,
    M_CHEM_VALENCE_SUBSCRIPT = 13,
    // Chapter 4: 认识化学反应 (4)
    M_CHEM_IGNITION_POINT_LOWER = 14,
    M_CHEM_MASS_OPEN_LOST = 15,
    M_CHEM_MASS_PHYS_APPLY = 16,
    M_CHEM_EQ_UNBALANCED_ARROWS = 17,
    // Chapter 5: 奇妙的二氧化碳 (3)
    M_CHEM_CO2_ACID_DIRECT = 18,
    M_CHEM_CO2_H2SO4_PASSIV = 19,
    M_CHEM_CO2_COLLECT_METHOD = 20,
    // Grade-9 Spring (G9B, 2025 HuJiao Ch6-Ch9) (16)
    // Chapter 6: 金属资源综合利用 (4)
    M_CHEM_ALLOY_PURE_HARD = 21,
    M_CHEM_FE_HCL_FECL3 = 22,
    M_CHEM_METAL_PRIORITY = 23,
    M_CHEM_RUST_WATER_ONLY = 24,
    // Chapter 7: 溶液 (5)
    M_CHEM_SOLUTION_COLORLESS = 25,
    M_CHEM_SATURATED_CONC = 26,
    M_CHEM_SOLUBILITY_UNITS = 27,
    M_CHEM_PREP_SOL_ERR = 28,
    M_CHEM_EVAP_DRY_STOP = 29,
    // Chapter 8: 常见的酸、碱、盐 (6)
    M_CHEM_PH_ACID_STRENGTH = 30,
    M_CHEM_CONC_H2SO4_DILUTE = 31,
    M_CHEM_NEUTRAL_NO_SIGN = 32,
    M_CHEM_NA2CO3_ALKALI = 33,
    M_CHEM_METATHESIS_COND = 34,
    M_CHEM_PURIFY_NEW_IMPURITY = 35,
    // Chapter 9: 化学与社会发展 (1)
    M_CHEM_ORGANIC_CO2 = 36,
    Count = 37,
};

struct ChemTagMetadata {
    ChemMisconceptionTag tag;
    std::uint8_t chapter;
    std::string_view code;
    std::string_view requiredVisualCheckId;
    std::string_view summaryZh;
    std::string_view mathGapId;
    std::string_view physicsLinkId;
};

struct ChemMisconceptionRecord {
    ChemMisconceptionTag tag = ChemMisconceptionTag::M_CHEM_CHANGE_PHENOM;
    ChemMisconceptionStatus status = ChemMisconceptionStatus::Unseen;
    ChemTriggerSource lastTriggerSource = ChemTriggerSource::BlindPrediction;
    std::uint8_t socraticTier = 1u;
    std::uint8_t stuckTurns = 0u;
    std::uint32_t triggerCount = 0u;
    std::uint32_t relapseCount = 0u;
    bool visualCheckAchieved = false;
    bool rubricPassed = false;
    std::uint64_t lastUpdatedMs = 0u;
};

[[nodiscard]] const ChemTagMetadata& GetChemTagMetadata(ChemMisconceptionTag tag) noexcept;
[[nodiscard]] std::optional<ChemMisconceptionTag> ParseChemTagCode(std::string_view code) noexcept;
[[nodiscard]] std::string_view ChemTagCode(ChemMisconceptionTag tag) noexcept;

class ChemMisconceptionEngine {
public:
    static constexpr std::size_t kTagCount = static_cast<std::size_t>(ChemMisconceptionTag::Count);

    ChemMisconceptionEngine() noexcept;

    void Reset() noexcept;

    // Transitions UNSEEN -> ACTIVE or RESOLVED -> RELAPSED.
    bool Trigger(
        ChemMisconceptionTag tag,
        ChemTriggerSource source,
        std::uint64_t timestampMs) noexcept;

    // Marks required visual counter-evidence check achieved; ACTIVE/RELAPSED -> VERIFYING.
    bool RecordVisualCheck(
        std::string_view checkId,
        std::uint64_t timestampMs) noexcept;

    void AdvanceSocraticStuckTurn(ChemMisconceptionTag tag, std::uint64_t timestampMs) noexcept;

    // Dual-gate resolution: requires visualCheckAchieved && rubricPassed.
    bool TryResolve(
        ChemMisconceptionTag tag,
        bool rubricPassed,
        std::uint64_t timestampMs) noexcept;

    [[nodiscard]] const ChemMisconceptionRecord& Record(ChemMisconceptionTag tag) const noexcept;
    [[nodiscard]] std::vector<ChemMisconceptionRecord> PrioritySortedBook() const;
    [[nodiscard]] std::string BookToJson() const;

private:
    std::array<ChemMisconceptionRecord, kTagCount> records_{};
};

} // namespace enjoyclass::chem
