#include "enjoyclass/LocalRuleTutorProvider.hpp"

#include <cstdio>
#include <string>
#include <variant>

namespace enjoyclass {

namespace {

std::string Fmt(double value, int precision = 1) {
    char buf[64];
    std::snprintf(buf, sizeof(buf), "%.*f", precision, value);
    return std::string(buf);
}

bool Contains(std::string_view haystack, std::string_view needle) noexcept {
    return !needle.empty() && haystack.find(needle) != std::string_view::npos;
}

std::optional<MisconceptionTag> TagFromCode(std::string_view code) noexcept {
    for (std::size_t idx = 0u; idx < MisconceptionEngine::kTagCount; ++idx) {
        const auto tag = static_cast<MisconceptionTag>(idx);
        if (MisconceptionEngine::TagCode(tag) == code) {
            return tag;
        }
    }
    return std::nullopt;
}

std::optional<MisconceptionTag> DefaultTagForLab(std::string_view labId) noexcept {
    if (labId == "ch01_oscilloscope") {
        return MisconceptionTag::M_SOUND_PITCH_LOUDNESS;
    }
    if (labId == "ch01_echo_vacuum") {
        return MisconceptionTag::M_SOUND_STOP_VIBRATION;
    }
    if (labId == "ch03_convex_lens") {
        return MisconceptionTag::M_LENS_HALF_BLOCK;
    }
    if (labId == "ch05_dual_graph") {
        return MisconceptionTag::M_MOTION_GRAPH_CONFUSE;
    }
    if (labId == "ch05_avg_speed_race") {
        return MisconceptionTag::M_MOTION_AVG_SPEED;
    }
    return std::nullopt;
}

int TargetPriority(MisconceptionStatus status) noexcept {
    switch (status) {
        case MisconceptionStatus::Relapsed: return 0;
        case MisconceptionStatus::Active: return 1;
        case MisconceptionStatus::Verifying: return 2;
        case MisconceptionStatus::Resolved: return 3;
        case MisconceptionStatus::Unseen: return 4;
    }
    return 4;
}

// Advances byte index by at most maxBytes while landing on a valid UTF-8 codepoint boundary.
std::size_t NextUtf8ChunkEnd(std::string_view text, std::size_t start, std::size_t maxBytes) noexcept {
    if (start >= text.size()) {
        return text.size();
    }
    std::size_t end = start + maxBytes;
    if (end >= text.size()) {
        return text.size();
    }
    while (end > start && (static_cast<unsigned char>(text[end]) & 0xC0u) == 0x80u) {
        --end;
    }
    if (end == start) {
        // Advance past the full multi-byte sequence to avoid stalling.
        end = start + 1u;
        while (end < text.size() && (static_cast<unsigned char>(text[end]) & 0xC0u) == 0x80u) {
            ++end;
        }
    }
    return end;
}

} // namespace

LocalRuleTutorProvider::LocalRuleTutorProvider(const MisconceptionEngine& engine) noexcept
    : engine_(engine) {}

LocalRuleTutorProvider::ActiveTarget LocalRuleTutorProvider::ResolveActiveTarget(
    const PhysicsSnapshot& snapshot) const noexcept {
    ActiveTarget best;
    int bestRank = 99;

    for (const auto& entry : snapshot.misconceptions) {
        if (entry.status == MisconceptionStatus::Unseen ||
            entry.status == MisconceptionStatus::Resolved) {
            continue;
        }
        const int rank = TargetPriority(entry.status);
        if (rank < bestRank) {
            const auto parsed = TagFromCode(entry.tagId);
            if (parsed.has_value()) {
                bestRank = rank;
                best.tag = parsed;
                best.status = entry.status;
                best.tier = (entry.socraticTier >= 1u && entry.socraticTier <= 3u)
                    ? entry.socraticTier
                    : 1u;
                best.stuckTurns = entry.stuckTurns;
            }
        }
    }

    if (!best.tag.has_value()) {
        best.tag = DefaultTagForLab(snapshot.labId);
        if (best.tag.has_value()) {
            const auto& rec = engine_.GetRecord(*best.tag);
            best.status = rec.status;
            best.tier = (rec.socraticTier >= 1u && rec.socraticTier <= 3u) ? rec.socraticTier : 1u;
            best.stuckTurns = rec.stuckTurns;
        }
    }
    return best;
}

bool LocalRuleTutorProvider::EvaluateOralRubric(
    MisconceptionTag tag,
    std::string_view utterance) noexcept {
    if (utterance.empty()) {
        return false;
    }
    switch (tag) {
        case MisconceptionTag::M_SOUND_PITCH_LOUDNESS: {
            const bool mentionsPitch = Contains(utterance, "频率") || Contains(utterance, "波峰密") || Contains(utterance, "疏密");
            const bool mentionsLoudness = Contains(utterance, "振幅") || Contains(utterance, "高度") || Contains(utterance, "高低");
            const bool confused = Contains(utterance, "越尖") && Contains(utterance, "越大");
            return mentionsPitch && mentionsLoudness && !confused;
        }
        case MisconceptionTag::M_LENS_HALF_BLOCK: {
            const bool mentionsComplete = Contains(utterance, "完整") || Contains(utterance, "不缺");
            const bool mentionsDim = Contains(utterance, "变暗") || Contains(utterance, "亮度") || Contains(utterance, "光线少") || Contains(utterance, "一半");
            const bool confused = Contains(utterance, "缺一半") || Contains(utterance, "少了一半");
            return mentionsComplete && mentionsDim && !confused;
        }
        case MisconceptionTag::M_LENS_VIRTUAL_UNSEEN: {
            const bool mentionsDiverge = Contains(utterance, "发散") || Contains(utterance, "张开") || Contains(utterance, "不相交") || Contains(utterance, "反向延长");
            const bool mentionsVirtual = Contains(utterance, "虚像") || Contains(utterance, "光屏接不到") || Contains(utterance, "透过透镜");
            return mentionsDiverge && mentionsVirtual;
        }
        case MisconceptionTag::M_MOTION_GRAPH_CONFUSE: {
            const bool mentionsStop = Contains(utterance, "静止") || Contains(utterance, "不动");
            const bool mentionsUniform = Contains(utterance, "匀速") || Contains(utterance, "速度不变");
            const bool confused = Contains(utterance, "s-t") && Contains(utterance, "水平线") && Contains(utterance, "匀速") && !mentionsStop;
            return mentionsStop && mentionsUniform && !confused;
        }
        case MisconceptionTag::M_MOTION_AVG_SPEED: {
            const bool mentionsTotalRatio = Contains(utterance, "总路程") && Contains(utterance, "总时间");
            const bool mentionsEqualTime = Contains(utterance, "等时间");
            return mentionsTotalRatio || mentionsEqualTime;
        }
        default:
            return false;
    }
}

TutorTurnOutput LocalRuleTutorProvider::RespondSync(const TutorTurnInput& input) {
    TutorTurnOutput out;
    out.routeUsed = TutorRoute::LocalRuleFastTrack;

    const ActiveTarget target = ResolveActiveTarget(input.snapshot);
    out.nextSocraticTier = target.tier;

    // 1. Lightweight dialogue misconception detection (without mutating engine_).
    if (!input.studentUtterance.empty()) {
        MisconceptionEngine probe;
        const auto detected = probe.OnDialogueClassified(input.studentUtterance);
        for (const auto tag : detected) {
            out.detectedTags.emplace_back(MisconceptionEngine::TagCode(tag));
        }
    }

    if (!target.tag.has_value()) {
        out.replyText = "先观察实验台上的参数变化，说说你注意到了什么现象？";
        out.quickChips = {"我观察到变化了", "需要操作提示", "重置实验再试"};
        guardrail_.Sanitize(input.snapshot, target.tag, target.tier, &engine_, out);
        return out;
    }

    const MisconceptionTag tag = *target.tag;
    const bool isStuck = (target.stuckTurns >= 2u);
    const std::uint32_t hiDuration = isStuck ? 4000u : 2500u;

    // 2. Check oral rubric pass (only when student submitted a substantive reply).
    if (!input.studentUtterance.empty() && EvaluateOralRubric(tag, input.studentUtterance)) {
        out.rubricPassed = true;
        out.nextSocraticTier = 3u;
        out.replyText = "说得非常精准！你已经抓住了核心物理因果，接下来可以去做同源变式题验收了。";
        out.quickChips = {"进入变式验收", "继续自由探究"};
        guardrail_.Sanitize(input.snapshot, tag, out.nextSocraticTier, &engine_, out);
        return out;
    }

    // 3. Reverse-error rebuttal mode: AI intentionally states a misconception for the student to refute.
    if (input.reverseErrorMode) {
        out.nextSocraticTier = 3u;
        switch (tag) {
            case MisconceptionTag::M_SOUND_PITCH_LOUDNESS:
                out.replyText = "我觉得声音越尖就说明振幅越高，你看波形拉高了声音不就更尖吗？你能用双通道示波器数据反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"channelB_blue_peaks", "pulse_blue", hiDuration});
                out.quickChips = {"不对，尖细看蓝色波峰疏密", "高低只影响响度", "我来调振幅证明给你看"};
                break;
            case MisconceptionTag::M_LENS_HALF_BLOCK:
                out.replyText = "黑纸挡掉了上半块凸透镜，蜡烛上半截的光全没了，光屏上的像肯定缺一半！你能用光路透视反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"lens_lower_rays", "pulse_orange", hiDuration});
                out.quickChips = {"下半镜片仍能汇聚完整光线", "像完整但亮度变暗了", "看光屏实景证明"};
                break;
            case MisconceptionTag::M_MOTION_GRAPH_CONFUSE:
                out.replyText = "我觉得只要图像画成一条水平直线，小车就一定在匀速前进！你能用 s-t 和 v-t 双图找出我的漏洞吗？";
                out.highlights.push_back(UiHighlightDirective{"st_y_axis", "pulse_blue", hiDuration});
                out.quickChips = {"先看纵轴是 s 还是 v", "s-t 水平线其实在静止", "切到静止模式给你看"};
                break;
            case MisconceptionTag::M_MOTION_AVG_SPEED:
                out.replyText = "前半程 1 m/s、后半程 100 m/s，平均一下肯定是 50.5 m/s 呀！你能用总时间占比反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"time_share_bar", "pulse_orange", hiDuration});
                out.quickChips = {"慢速段占了 99% 时间", "要拿总路程除以总时间", "只有等时间才能取均值"};
                break;
            default:
                out.replyText = "如果按直觉猜，这个现象应该刚好相反——你能用左侧实验数据做一个反例来说服我吗？";
                out.quickChips = {"我用实验数据反驳", "看当前数值读数"};
                break;
        }
        guardrail_.Sanitize(input.snapshot, tag, out.nextSocraticTier, &engine_, out);
        return out;
    }

    // 4. Snapshot-grounded L1 Socratic guidance (with stuck_turns >= 2 binary convergence).
    switch (tag) {
        case MisconceptionTag::M_SOUND_PITCH_LOUDNESS: {
            const auto* ac = std::get_if<AcousticsState>(&input.snapshot.domainState);
            const double fA = (ac != nullptr) ? ac->channelAFreqHz : 220.0;
            const double fB = (ac != nullptr) ? ac->channelBFreqHz : 660.0;
            const double aA = (ac != nullptr) ? ac->channelAAmpNorm : 0.88;
            const double aB = (ac != nullptr) ? ac->channelBAmpNorm : 0.25;

            if (isStuck) {
                out.replyText = "盯住闪烁的蓝色波峰和橙色高度：通道 B 频率 " + Fmt(fB, 0) +
                                " Hz 比通道 A（" + Fmt(fA, 0) + " Hz）更密，决定声音更尖的是波峰更密还是更高？";
                out.highlights.push_back(UiHighlightDirective{"channelB_blue_peaks", "pulse_blue", hiDuration});
                out.highlights.push_back(UiHighlightDirective{"channelA_amp_arrow", "pulse_orange", hiDuration});
                out.quickChips = {"蓝色波峰更密（频率高）", "橙色上下更高（振幅大）"};
            } else if (target.tier == 1u) {
                out.replyText = "对比当前波形：通道 A（" + Fmt(fA, 0) + " Hz, 振幅 " + Fmt(aA * 100.0, 0) +
                                "%）高而疏，通道 B（" + Fmt(fB, 0) + " Hz, 振幅 " + Fmt(aB * 100.0, 0) +
                                "%）矮而密。轻声唱高音时，通道 B 的波峰是变密了还是变高了？";
                out.highlights.push_back(UiHighlightDirective{"channelB_blue_peaks", "pulse_blue", hiDuration});
                out.quickChips = {"通道 B 波峰变密了", "通道 A 波峰更高", "我想调一次振幅看看"};
                out.nextSocraticTier = 2u;
            } else if (target.tier == 2u) {
                out.replyText = "保持通道频率锁定不变，只增大振幅：观察闪烁的蓝色波峰个数和橙色高度箭头，哪一个变了？";
                out.highlights.push_back(UiHighlightDirective{"channelA_amp_arrow", "pulse_orange", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "保持频率不变，增大振幅试试",
                    "{\"control_id\":\"set_channel_a_amp\",\"event_type\":\"drag_end\",\"numeric_value\":0.95}",
                };
                out.quickChips = {"只有橙色振幅高度变大了", "蓝色波峰个数也变了", "我再试一次"};
                out.nextSocraticTier = 3u;
            } else {
                out.replyText = "现在切换音叉和小提琴播放相同 440 Hz 与相同振幅：蓝点密度和橙线高度都没变，波形上真正变了什么特征？";
                out.highlights.push_back(UiHighlightDirective{"timbre_selector", "pulse_blue", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "一键切换小提琴音色对比",
                    "{\"control_id\":\"set_timbre\",\"event_type\":\"toggle\",\"string_value\":\"violin\"}",
                };
                out.quickChips = {"波形轮廓形状（音色）变了", "频率和振幅都没变", "进入变式验收"};
                out.nextSocraticTier = 3u;
            }
            break;
        }

        case MisconceptionTag::M_LENS_HALF_BLOCK: {
            const auto* op = std::get_if<OpticsState>(&input.snapshot.domainState);
            const std::uint32_t totalRays = (op != nullptr) ? op->raysTotal : 20u;
            const std::uint32_t hitRays = (op != nullptr) ? op->raysReachingImage : 10u;
            const double brightPct = (op != nullptr) ? (op->imageBrightnessRatio * 100.0) : 50.0;

            if (isStuck) {
                out.replyText = "看闪烁的光屏实景与下半光束（仍有 " + std::to_string(hitRays) + "/" +
                                std::to_string(totalRays) + " 条光线汇聚）：光屏上的烛焰像现在是缺了一半，还是完整但变暗了？";
                out.highlights.push_back(UiHighlightDirective{"lens_lower_rays", "pulse_orange", hiDuration});
                out.highlights.push_back(UiHighlightDirective{"screen_preview_brightness", "pulse_blue", hiDuration});
                out.quickChips = {"像依然完整，只是变暗了", "像缺了一半"};
            } else if (target.tier == 1u) {
                out.replyText = "拖入黑纸遮住凸透镜上半部分后，观察右下角光屏实景：烛焰像是少了一截，还是依然完整但亮度降到了约 " +
                                Fmt(brightPct, 0) + "%？";
                out.highlights.push_back(UiHighlightDirective{"screen_preview_brightness", "pulse_orange", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "一键遮挡上半透镜",
                    "{\"control_id\":\"black_paper_mask\",\"event_type\":\"toggle\",\"string_value\":\"top_half\"}",
                };
                out.quickChips = {"像依然完整但变暗了", "像好像少了一半", "帮我打开光路透视"};
                out.nextSocraticTier = 2u;
            } else if (target.tier == 2u) {
                out.replyText = "打开光路透视，数一数烛焰尖端射出的 " + std::to_string(totalRays) +
                                " 条光线：挡住上半镜片后，穿过下半镜片的 " + std::to_string(hitRays) +
                                " 条光线最终汇聚在同一个像点吗？";
                out.highlights.push_back(UiHighlightDirective{"lens_lower_rays", "pulse_orange", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "一键开启光路透视",
                    "{\"control_id\":\"ray_overlay\",\"event_type\":\"toggle\",\"string_value\":\"on\"}",
                };
                out.quickChips = {"都汇聚到同一个像点", "只是通过的光线少了一半", "需要再看一遍"};
                out.nextSocraticTier = 3u;
            } else {
                out.replyText = "既然像点位置和完整度都没变，如果换成挡住透镜最中间一小块，光屏上的像会不会中间多出一个黑洞？为什么？";
                out.highlights.push_back(UiHighlightDirective{"black_paper_mask", "pulse_blue", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "试试遮挡透镜中心",
                    "{\"control_id\":\"black_paper_mask\",\"event_type\":\"toggle\",\"string_value\":\"center\"}",
                };
                out.quickChips = {"不会出黑洞，像仍完整只是略暗", "因为周围玻璃仍能汇聚光线", "进入变式验收"};
                out.nextSocraticTier = 3u;
            }
            break;
        }

        case MisconceptionTag::M_LENS_VIRTUAL_UNSEEN: {
            const auto* op = std::get_if<OpticsState>(&input.snapshot.domainState);
            const double uCm = (op != nullptr) ? op->uCm : 6.5;
            const double fCm = (op != nullptr) ? op->fCm : 10.0;

            if (isStuck) {
                out.replyText = "现在物距 u = " + Fmt(uCm, 1) + " cm 小于焦距 f = " + Fmt(fCm, 1) +
                                " cm，盯住闪烁的折射光线：它们穿过透镜后是越靠越近，还是越张越开？";
                out.highlights.push_back(UiHighlightDirective{"lens_diverging_rays", "pulse_orange", hiDuration});
                out.quickChips = {"越张越开（发散）", "越靠越近（汇聚）"};
            } else if (target.tier == 1u) {
                out.replyText = "你把蜡烛移到了 u = " + Fmt(uCm, 1) + " cm（焦距 f = " + Fmt(fCm, 1) +
                                " cm 以内），反复拖光屏都接不到像——看透视图里折射光线是汇聚还是发散？";
                out.highlights.push_back(UiHighlightDirective{"lens_diverging_rays", "pulse_orange", hiDuration});
                out.quickChips = {"光线越张越开发散了", "光线永远碰不到一起", "为什么光屏接不到"};
                out.nextSocraticTier = 2u;
            } else {
                out.replyText = "既然发散光线在透镜右侧永远不相交，试着点击闪烁的「人眼视角」从右侧透过透镜看：反向延长线交在哪里？";
                out.highlights.push_back(UiHighlightDirective{"btn_eye_view", "pulse_blue", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "一键切换人眼透过透镜观察",
                    "{\"control_id\":\"eye_view\",\"event_type\":\"toggle\",\"string_value\":\"on\"}",
                };
                out.quickChips = {"在同侧看到正立放大虚像", "发散光反向延长相交成虚像", "进入变式验收"};
                out.nextSocraticTier = 3u;
            }
            break;
        }

        case MisconceptionTag::M_MOTION_GRAPH_CONFUSE: {
            const auto* kin = std::get_if<KinematicsState>(&input.snapshot.domainState);
            const double sM = (kin != nullptr) ? kin->sM : 5.0;
            const double vMs = (kin != nullptr) ? kin->vMs : 0.0;

            if (isStuck) {
                out.replyText = "先盯死闪烁的纵轴标签：小车停在 s = " + Fmt(sM, 1) + " m、速度 v = " + Fmt(vMs, 1) +
                                " m/s 时，哪一张图画出了不与横轴重合的水平线？";
                out.highlights.push_back(UiHighlightDirective{"st_y_axis", "pulse_blue", hiDuration});
                out.highlights.push_back(UiHighlightDirective{"vt_y_axis", "pulse_orange", hiDuration});
                out.quickChips = {"s-t 图（路程不变）", "v-t 图（速度不变）"};
            } else if (target.tier == 1u) {
                out.replyText = "看当前读数：小车停在 s = " + Fmt(sM, 1) + " m 不动、速度 v = " + Fmt(vMs, 1) +
                                " m/s 时，上方 s-t 图和下方 v-t 图分别画出了什么样的线？";
                out.highlights.push_back(UiHighlightDirective{"stop_segment_highlight", "pulse_orange", hiDuration});
                out.quickChips = {"s-t 是水平线，v-t 贴着 0", "两张图都是水平线", "切到匀速对比看看"};
                out.nextSocraticTier = 2u;
            } else if (target.tier == 2u) {
                out.replyText = "每次看图像先盯死纵轴写的是 s 还是 v！切到匀速模式后，两张图里哪一张变成斜直线，哪一张反而是水平线？";
                out.highlights.push_back(UiHighlightDirective{"st_y_axis", "pulse_blue", hiDuration});
                out.highlights.push_back(UiHighlightDirective{"vt_y_axis", "pulse_orange", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "一键切到匀速 (2 m/s) 对比",
                    "{\"control_id\":\"mode_switch\",\"event_type\":\"toggle\",\"string_value\":\"uniform_linear\"}",
                };
                out.quickChips = {"s-t 变斜直线，v-t 是水平线", "纵轴含义不同所以线形相反", "我明白了"};
                out.nextSocraticTier = 3u;
            } else {
                out.replyText = "用一句话区分两张图的水平线：s-t 水平线和 v-t 非零水平线分别对应小车的什么运动状态？";
                out.highlights.push_back(UiHighlightDirective{"time_cursor", "pulse_blue", hiDuration});
                out.quickChips = {"s-t水平线是静止，v-t水平线是匀速", "帮我再对照一次双图"};
                out.nextSocraticTier = 3u;
            }
            break;
        }

        case MisconceptionTag::M_MOTION_AVG_SPEED: {
            if (isStuck) {
                out.replyText = "盯住闪烁的时间占比条：前半程慢速占了 99% 时间，全程平均速度应该拿两个速度除以 2，还是总路程除以总时间？";
                out.highlights.push_back(UiHighlightDirective{"time_share_bar", "pulse_orange", hiDuration});
                out.quickChips = {"总路程除以总时间", "两个速度相加除以 2"};
            } else if (target.tier == 1u) {
                out.replyText = "前半程 50 m 已经花掉 50 s。就算后半程瞬间传送不花时间，跑完 100 m 全程平均速度能超过 2 m/s 吗？";
                out.highlights.push_back(UiHighlightDirective{"v_avg_readout", "pulse_orange", hiDuration});
                out.quickChips = {"不可能超过 2 m/s", "我觉得应该接近 50 m/s", "看时间占比条"};
                out.nextSocraticTier = 2u;
            } else if (target.tier == 2u) {
                out.replyText = "看闪烁的时间占比条：蓝色慢速段占了总时间的 99%，橙色高速段只占 1%。算平均速度必须用哪两个总量相除？";
                out.highlights.push_back(UiHighlightDirective{"time_share_bar", "pulse_blue", hiDuration});
                out.quickChips = {"总路程除以总时间", "为什么不能直接取均值", "切到等时间分段看看"};
                out.nextSocraticTier = 3u;
            } else {
                out.replyText = "点击切换「等时间分段」看看两段时间占比变成几比几？满足什么条件时全程平均速度才刚好等于 (v1+v2)/2？";
                out.highlights.push_back(UiHighlightDirective{"mode_equal_time_btn", "pulse_orange", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "一键切到等时间分段对比",
                    "{\"control_id\":\"split_mode\",\"event_type\":\"toggle\",\"string_value\":\"equal_time\"}",
                };
                out.quickChips = {"两段运动时间相等时", "用总路程除以总时间最保险", "进入变式验收"};
                out.nextSocraticTier = 3u;
            }
            break;
        }

        default: {
            out.replyText = std::string(engine_.GetDeterministicFallbackPrompt(tag));
            if (isStuck) {
                out.quickChips = {"现象和预测相反", "我需要操作指引"};
            } else {
                out.quickChips = {"我观察到了变化", "再给一步提示", "我想试一次反例"};
            }
            out.nextSocraticTier = (target.tier < 3u) ? static_cast<std::uint8_t>(target.tier + 1u) : 3u;
            break;
        }
    }

    guardrail_.Sanitize(input.snapshot, tag, target.tier, &engine_, out);
    return out;
}

void LocalRuleTutorProvider::RespondStream(
    const TutorTurnInput& input,
    std::function<void(std::string_view tokenChunk)> onToken,
    std::function<void(const TutorTurnOutput& finalOutput)> onComplete) {
    state_ = AiTutorState::Streaming;
    const TutorTurnOutput out = RespondSync(input);

    if (onToken) {
        const std::string_view text(out.replyText);
        std::size_t pos = 0u;
        constexpr std::size_t kChunkBytes = 24u;
        while (pos < text.size()) {
            const std::size_t next = NextUtf8ChunkEnd(text, pos, kChunkBytes);
            onToken(text.substr(pos, next - pos));
            pos = next;
        }
    }

    state_ = AiTutorState::Idle;
    if (onComplete) {
        onComplete(out);
    }
}

void LocalRuleTutorProvider::RequestGuidance(const AiTutorRequest& request, AiTutorCallbacks callbacks) {
    state_ = AiTutorState::FallbackOffline;
    const std::string_view prompt = engine_.GetDeterministicFallbackPrompt(request.activeTag);
    if (callbacks.onToken) {
        callbacks.onToken(request.requestId, prompt);
    }
    state_ = AiTutorState::Idle;
    if (callbacks.onComplete) {
        callbacks.onComplete(request.requestId, AiTutorState::FallbackOffline, prompt);
    }
}

void LocalRuleTutorProvider::Cancel(std::uint64_t /*requestId*/) noexcept {
    state_ = AiTutorState::Idle;
}

} // namespace enjoyclass
