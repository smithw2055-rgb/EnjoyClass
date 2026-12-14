#include "enjoyclass/TutorOutputGuardrail.hpp"

#include <algorithm>
#include <array>

namespace enjoyclass {

namespace {

bool Contains(std::string_view haystack, std::string_view needle) noexcept {
    return !needle.empty() && haystack.find(needle) != std::string_view::npos;
}

std::string_view SafeTierFallbackPrompt(
    std::optional<MisconceptionTag> activeTag,
    std::uint8_t socraticTier,
    const MisconceptionEngine* engine) noexcept {
    if (!activeTag.has_value()) {
        return "先别急着看结论，试着调节一次实验参数，说说你观察到哪两个物理量同时变化了？";
    }
    const auto& desc = MisconceptionEngine::Describe(*activeTag);
    if (socraticTier >= 3u) {
        return desc.tier3Prompt;
    }
    if (socraticTier == 2u) {
        return desc.tier2Prompt;
    }
    if (engine != nullptr) {
        return engine->GetDeterministicFallbackPrompt(*activeTag);
    }
    return desc.tier1Prompt;
}

} // namespace

std::vector<std::string_view> TutorOutputGuardrail::AllowedHighlightIds(std::string_view labId) {
    if (labId == "ch01_oscilloscope") {
        return {
            "channelA_amp_arrow",
            "channelB_blue_peaks",
            "timbre_selector",
            "freq_slider",
            "amp_slider",
        };
    }
    if (labId == "ch01_echo_vacuum") {
        return {
            "fork_stop_button",
            "echo_wave_rings",
            "wall_distance_slider",
            "bell_jar_pressure_slider",
        };
    }
    if (labId == "ch03_convex_lens") {
        return {
            "lens_lower_rays",
            "lens_diverging_rays",
            "screen_preview_brightness",
            "btn_ray_overlay",
            "btn_eye_view",
            "black_paper_mask",
        };
    }
    if (labId == "ch05_dual_graph") {
        return {
            "st_y_axis",
            "vt_y_axis",
            "stop_segment_highlight",
            "motion_track_cart",
            "time_cursor",
        };
    }
    if (labId == "ch05_avg_speed_race") {
        return {
            "time_share_bar",
            "v_avg_readout",
            "mode_equal_time_btn",
            "slider_v2",
        };
    }
    return {};
}

bool TutorOutputGuardrail::IsHighlightAllowed(
    std::string_view labId,
    std::string_view targetId) noexcept {
    if (targetId.empty()) {
        return false;
    }
    const auto allowed = AllowedHighlightIds(labId);
    for (const auto id : allowed) {
        if (id == targetId) {
            return true;
        }
    }
    return false;
}

bool TutorOutputGuardrail::ContainsForbiddenDirectAnswer(
    std::string_view replyText,
    std::optional<MisconceptionTag> activeTag) noexcept {
    if (replyText.empty()) {
        return false;
    }

    // Generic answer-spoiler / homework-solver phrases banned during inquiry stages.
    static constexpr std::array<std::string_view, 9> kGlobalBanned = {{
        "标准答案",
        "正确答案是",
        "答案是A",
        "答案是B",
        "答案是C",
        "答案是D",
        "直接选A",
        "直接选B",
        "直接选C",
    }};
    for (const auto phrase : kGlobalBanned) {
        if (Contains(replyText, phrase)) {
            return true;
        }
    }

    if (!activeTag.has_value()) {
        return false;
    }

    switch (*activeTag) {
        case MisconceptionTag::M_SOUND_PITCH_LOUDNESS:
            return Contains(replyText, "音调由频率决定，响度由振幅决定") ||
                   Contains(replyText, "音调看疏密，响度看高低") ||
                   Contains(replyText, "结论：音调只与频率有关");
        case MisconceptionTag::M_LENS_HALF_BLOCK:
            return Contains(replyText, "像仍然完整，只是变暗") ||
                   Contains(replyText, "像仍完整但变暗") ||
                   Contains(replyText, "像完整，亮度减半") ||
                   Contains(replyText, "像不会缺一半，只是变暗");
        case MisconceptionTag::M_LENS_VIRTUAL_UNSEEN:
            return Contains(replyText, "焦距内成正立放大虚像，光屏接不到") ||
                   Contains(replyText, "光屏无法承接虚像，必须透过透镜看");
        case MisconceptionTag::M_MOTION_GRAPH_CONFUSE:
            return Contains(replyText, "s-t水平线表示静止，v-t水平线表示匀速") ||
                   Contains(replyText, "s-t水平线 = 静止") ||
                   Contains(replyText, "s-t图水平线就是静止");
        case MisconceptionTag::M_MOTION_AVG_SPEED:
            return Contains(replyText, "不能用(v1+v2)/2，只能用总路程除以总时间") ||
                   Contains(replyText, "平均速度不能直接取算术平均");
        default:
            return false;
    }
}

std::vector<std::string> TutorOutputGuardrail::DefaultFallbackChips(
    std::string_view labId,
    std::optional<MisconceptionTag> activeTag) {
    if (activeTag.has_value()) {
        switch (*activeTag) {
            case MisconceptionTag::M_SOUND_PITCH_LOUDNESS:
                return {"波峰变密了", "波峰变高了", "需要操作提示"};
            case MisconceptionTag::M_LENS_HALF_BLOCK:
                return {"像还是完整的，但变暗了", "像好像缺了一半", "帮我打开光路透视"};
            case MisconceptionTag::M_LENS_VIRTUAL_UNSEEN:
                return {"折射光线越张越开", "光屏上找不到像", "切到人眼观察视角"};
            case MisconceptionTag::M_MOTION_GRAPH_CONFUSE:
                return {"s-t图水平线说明没动", "v-t图水平线说明匀速", "帮我对比静止和匀速"};
            case MisconceptionTag::M_MOTION_AVG_SPEED:
                return {"慢速段占了绝大多数时间", "用总路程除以总时间", "切到等时间分段看看"};
            default:
                break;
        }
    }
    if (labId == "ch01_oscilloscope") {
        return {"波峰变密了", "波峰变高了", "需要操作提示"};
    }
    if (labId == "ch03_convex_lens") {
        return {"像变暗但完整", "光线没有汇聚", "需要操作提示"};
    }
    return {"我观察到现象变化了", "再给我一点提示", "我想试一次反例"};
}

GuardrailReport TutorOutputGuardrail::Sanitize(
    const PhysicsSnapshot& snapshot,
    std::optional<MisconceptionTag> activeTag,
    std::uint8_t socraticTier,
    const MisconceptionEngine* engine,
    TutorTurnOutput& output) const {
    GuardrailReport report;

    // 1. Block premature direct conclusion leaks before Stage 4 or rubric mastery.
    const bool allowDirectSummary =
        (snapshot.stage == InquiryStage::SocraticTransfer) || output.rubricPassed;
    if (!allowDirectSummary && ContainsForbiddenDirectAnswer(output.replyText, activeTag)) {
        report.blockedDirectAnswer = true;
        report.reason = "direct_conclusion_blocked";
        output.replyText = std::string(SafeTierFallbackPrompt(activeTag, socraticTier, engine));
        output.guardrailTriggered = true;
        output.guardrailReason = report.reason;
    }

    // 2. Filter UI highlight directives against the active lab's strict whitelist.
    const std::size_t originalHighlights = output.highlights.size();
    output.highlights.erase(
        std::remove_if(
            output.highlights.begin(),
            output.highlights.end(),
            [&](const UiHighlightDirective& dir) {
                return !IsHighlightAllowed(snapshot.labId, dir.targetElementId);
            }),
        output.highlights.end());
    report.filteredHighlightCount = originalHighlights - output.highlights.size();
    if (report.filteredHighlightCount > 0u) {
        output.guardrailTriggered = true;
        if (output.guardrailReason.empty()) {
            output.guardrailReason = "invalid_highlight_filtered";
        } else {
            output.guardrailReason += ";invalid_highlight_filtered";
        }
        if (report.reason.empty()) {
            report.reason = "invalid_highlight_filtered";
        }
    }

    // 3. Guarantee non-empty quick chips so the student UI chip bar is never blank.
    if (output.quickChips.empty()) {
        output.quickChips = DefaultFallbackChips(snapshot.labId, activeTag);
        report.filledFallbackChips = true;
    }

    return report;
}

} // namespace enjoyclass
