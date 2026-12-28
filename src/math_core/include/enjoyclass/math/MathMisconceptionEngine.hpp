#pragma once

#include <array>
#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

namespace enjoyclass::math {

enum class MathMisconceptionStatus : std::uint8_t {
    Unseen = 0,
    Active = 1,
    CounterEvidenceObserved = 2,
    Cleared = 3,
    Relapsed = 4,
};

enum class MathTriggerSource : std::uint8_t {
    StepDecodeStrategy = 0,
    StepSlotValidator = 1,
    TransferDistractor = 2,
    DialogueNlp = 3,
};

[[nodiscard]] inline constexpr std::string_view StatusCode(MathMisconceptionStatus status) noexcept {
    switch (status) {
        case MathMisconceptionStatus::Unseen: return "UNSEEN";
        case MathMisconceptionStatus::Active: return "ACTIVE";
        case MathMisconceptionStatus::CounterEvidenceObserved: return "COUNTER_EVIDENCE_OBSERVED";
        case MathMisconceptionStatus::Cleared: return "CLEARED";
        case MathMisconceptionStatus::Relapsed: return "RELAPSED";
    }
    return "UNSEEN";
}

[[nodiscard]] inline constexpr std::string_view TriggerSourceCode(MathTriggerSource source) noexcept {
    switch (source) {
        case MathTriggerSource::StepDecodeStrategy: return "step_decode_strategy";
        case MathTriggerSource::StepSlotValidator: return "step_slot_validator";
        case MathTriggerSource::TransferDistractor: return "transfer_distractor";
        case MathTriggerSource::DialogueNlp: return "dialogue_nlp";
    }
    return "step_decode_strategy";
}

// 40 Grade-8 full-year Math misconception tags matching MATH_MISCONCEPTION_CATALOG.md:
// G8A (2024 SuKe Ch1-Ch5): 24 tags (0..23)
// G8B (2024 SuKe 6 modules): 16 tags (24..39)
enum class MathMisconceptionTag : std::uint8_t {
    // G8A Chapter 1: 三角形 (9)
    M_MATH_TRI_INEQ_IGNORE = 0,
    M_MATH_TRI_ALTITUDE_OUT = 1,
    M_MATH_CONG_VERTEX_ORDER = 2,
    M_MATH_CONG_SSA_AAA = 3,
    M_MATH_CONG_HL_NON_RIGHT = 4,
    M_MATH_BISECTOR_NO_PERP = 5,
    M_MATH_SHORTEST_PATH_SAME = 6,
    M_MATH_ISO_CASE_OMIT = 7,
    M_MATH_ISO_3LINES_NON_APEX = 8,
    // G8A Chapter 2: 实数的初步认识 (5)
    M_MATH_SQRT_ARITH_CONFUSE = 9,
    M_MATH_SQRT_SQUARE_ABS = 10,
    M_MATH_CBRT_SIGN_CONFUSE = 11,
    M_MATH_IRRATIONAL_FRAC_PI = 12,
    M_MATH_APPROX_TRAILING_ZERO = 13,
    // G8A Chapter 3: 勾股定理 (3)
    M_MATH_PYTH_HYPOT_ASSUME = 14,
    M_MATH_PYTH_MAX_SIDE_CHECK = 15,
    M_MATH_PYTH_FOLD_EQ_MISS = 16,
    // G8A Chapter 4: 平面直角坐标系 (2)
    M_MATH_COORD_AXIS_DIST_SWAP = 17,
    M_MATH_COORD_SYM_SHIFT_SIGN = 18,
    // G8A Chapter 5: 一次函数 (5)
    M_MATH_FUNC_MULTI_Y_DOMAIN = 19,
    M_MATH_LINEAR_K_ZERO_MISS = 20,
    M_MATH_LINEAR_KB_SHIFT_RULE = 21,
    M_MATH_PIECEWISE_SLOPE_ORIGIN = 22,
    M_MATH_INEQ_GRAPH_ABOVE_X = 23,

    // G8B Module 1-2: 统计与概率 (3)
    M_MATH_STAT_SAMPLE_SIZE = 24,
    M_MATH_STAT_HIST_BOUND = 25,
    M_MATH_PROB_SMALL_TRIAL = 26,
    // G8B Module 3: 中心对称图形——平行四边形 (4)
    M_MATH_PARA_DIAG_CRIT = 27,
    M_MATH_RECT_RHOMB_PREM = 28,
    M_MATH_ROT_ANGLE_MISIDENT = 29,
    M_MATH_MIDLINE_AUX_MISS = 30,
    // G8B Module 4: 分式 (4)
    M_MATH_FRAC_ZERO_DENOM = 31,
    M_MATH_FRAC_DROP_DENOM = 32,
    M_MATH_FRAC_EQ_EXTRANEOUS = 33,
    M_MATH_FRAC_EQ_NO_SOL_2CASE = 34,
    // G8B Module 5: 反比例函数 (3)
    M_MATH_INV_CROSS_QUAD_MONO = 35,
    M_MATH_INV_K_AREA_HALF = 36,
    M_MATH_INV_LIN_4INTERVALS = 37,
    // G8B Module 6: 二次根式 (2)
    M_MATH_RAD_HIDDEN_SIGN = 38,
    M_MATH_RAD_ADD_UNDER_ROOT = 39,

    Count = 40,
};

struct MathTagMetadata {
    MathMisconceptionTag tag;
    std::uint8_t chapter; // 1..5 for G8A, 6..11 for G8B
    std::string_view code;
    std::string_view requiredVisualCheckId;
    std::string_view summaryZh;
    std::string_view physicsLinkId;
    std::string_view chemLinkId;
};

struct MathMisconceptionRecord {
    MathMisconceptionTag tag = MathMisconceptionTag::M_MATH_TRI_INEQ_IGNORE;
    MathMisconceptionStatus status = MathMisconceptionStatus::Unseen;
    MathTriggerSource lastTriggerSource = MathTriggerSource::StepDecodeStrategy;
    std::uint8_t socraticTier = 1u;
    std::uint8_t stuckTurns = 0u;
    std::uint8_t consecutiveTransferPasses = 0u;
    std::uint32_t triggerCount = 0u;
    std::uint32_t relapseCount = 0u;
    bool visualCheckAchieved = false;
    std::uint64_t lastUpdatedMs = 0u;
};

[[nodiscard]] const MathTagMetadata& GetMathTagMetadata(MathMisconceptionTag tag) noexcept;
[[nodiscard]] std::optional<MathMisconceptionTag> ParseMathTagCode(std::string_view code) noexcept;
[[nodiscard]] std::string_view MathTagCode(MathMisconceptionTag tag) noexcept;

class MathMisconceptionEngine {
public:
    static constexpr std::size_t kTagCount = static_cast<std::size_t>(MathMisconceptionTag::Count);
    static constexpr std::size_t kG8ATagCount = 24u;
    static constexpr std::uint8_t kRequiredTransferStreak = 2u;

    MathMisconceptionEngine() noexcept;

    void Reset() noexcept;

    // Transitions UNSEEN -> ACTIVE or CLEARED -> RELAPSED; resets transfer streak.
    bool Trigger(
        MathMisconceptionTag tag,
        MathTriggerSource source,
        std::uint64_t timestampMs) noexcept;

    // Marks required visual counter-evidence check achieved; ACTIVE/RELAPSED -> COUNTER_EVIDENCE_OBSERVED.
    bool RecordVisualCheck(
        std::string_view checkId,
        std::uint64_t timestampMs) noexcept;

    void AdvanceSocraticStuckTurn(MathMisconceptionTag tag, std::uint64_t timestampMs) noexcept;

    // Dual-gate resolution: requires visualCheckAchieved && 2 consecutive independent transfer passes.
    // When transferPassed is true, increments streak and clears upon reaching kRequiredTransferStreak (2).
    // When transferPassed is false, resets streak and re-activates/relapses the tag.
    bool TryResolve(
        MathMisconceptionTag tag,
        bool transferPassed,
        std::uint64_t timestampMs,
        std::uint8_t passIncrement = 1u) noexcept;

    [[nodiscard]] const MathMisconceptionRecord& Record(MathMisconceptionTag tag) const noexcept;
    [[nodiscard]] std::vector<MathMisconceptionRecord> PrioritySortedBook() const;
    [[nodiscard]] std::string BookToJson() const;

private:
    std::array<MathMisconceptionRecord, kTagCount> records_{};
};

} // namespace enjoyclass::math
