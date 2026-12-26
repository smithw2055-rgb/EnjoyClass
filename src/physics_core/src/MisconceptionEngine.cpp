#include "enjoyclass/MisconceptionEngine.hpp"

#include <algorithm>

namespace enjoyclass {

namespace {

constexpr std::array<MisconceptionDescriptor, MisconceptionEngine::kTagCount> kDescriptors = {{
    {
        MisconceptionTag::M_SOUND_PITCH_LOUDNESS,
        1u,
        "M_SOUND_PITCH_LOUDNESS",
        "dual_channel_pitch_loudness_compared",
        "轻声唱高音时，通道 B 的波峰是变密了，还是上下变高了？",
        "保持唱同一个音调不跑调，只把声音变大，看看蓝色波峰个数和橙色振幅高度哪一个变了？",
        "切换音叉和小提琴拉同一个 440 Hz 的音，蓝点和橙线都没变，波形上真正变了的是什么特征？",
    },
    {
        MisconceptionTag::M_SOUND_SPEED_LOUDNESS,
        1u,
        "M_SOUND_SPEED_LOUDNESS",
        "dual_tube_simultaneous_arrival",
        "重敲的波形振幅明显大得多，但看顶部计时器，两列波前到达 340 米终点的时间差是多少？",
        "如果音量越大声速就越快，你在操场上听远处广播，大力敲鼓和轻拉小提琴的节拍会不会越听越错位？",
        "把上管介质换成钢铁、下管保留空气，观察撞线时间——真正决定声速的因素是什么？",
    },
    {
        MisconceptionTag::M_SOUND_STOP_VIBRATION,
        1u,
        "M_SOUND_STOP_VIBRATION",
        "post_stop_wave_propagated",
        "手捏住音叉后不再产生新波圈了；但一毫秒前离开音叉的那几圈蓝色疏密波，是瞬间蒸发还是继续往前跑？",
        "所以发声体振动停止，停止的是‘发声’，还是已经发出去的声音的‘传播’？",
        "把右下角抽气泵拉到极限，观察铃声随气压下降的趋势：如果抽成绝对真空，声音会变成什么？",
    },
    {
        MisconceptionTag::M_OPT_MIRROR_SIZE,
        2u,
        "M_OPT_MIRROR_SIZE",
        "mirror_ruler_height_measured",
        "向后退一步后，用俯视图里的标尺量一下镜中像的身高，数值变小了吗？",
        "像的实际高度没变，那为什么人眼觉得它‘看起来变小了’？对比进入眼球的两条边界光线夹角怎么变了？",
        "把人移到镜前 0.5 米和 3.0 米两个位置对比，像距和物距、像高和物高始终满足什么关系？",
    },
    {
        MisconceptionTag::M_OPT_REFLECT_ANGLE,
        2u,
        "M_OPT_REFLECT_ANGLE",
        "normal_reference_protractor_checked",
        "把法线高亮打开：入射角指的是入射光线与镜面的夹角，还是与法线的夹角？",
        "试着转动平面镜 10 度，看看法线跟着转了多少度？入射光线不动时，入射角变化了多少？",
        "在实验里，是先改变入射角导致反射角跟着变，还是反射角决定入射角？",
    },
    {
        MisconceptionTag::M_OPT_SHADOW_IMAGE,
        2u,
        "M_OPT_SHADOW_IMAGE",
        "pinhole_aperture_sweep_observed",
        "把针孔从 1 mm 慢慢拉大到 5 cm，光屏上的倒立烛焰像发生了什么变化？",
        "影子和像，哪一个是光线‘没照到’的暗区，哪一个是光线‘汇聚照到’的亮区？",
        "把三角形小孔换成方形小孔（保持孔径很小），树荫或光屏上看到的太阳像是什么形状？",
    },
    {
        MisconceptionTag::M_LENS_HALF_BLOCK,
        3u,
        "M_LENS_HALF_BLOCK",
        "half_block_with_ray_overlay",
        "拖入黑纸挡住凸透镜上半部分后，光屏上的烛焰像缺了一半，还是依然完整？",
        "开启光路透视：烛焰尖端发出的光线还能通过下半块玻璃汇聚到同一个像点吗？",
        "既然像依然完整，挡住一半镜片后真正减少的是到达像点的什么物理量，所以像的亮度怎么变了？",
    },
    {
        MisconceptionTag::M_LENS_VIRTUAL_UNSEEN,
        3u,
        "M_LENS_VIRTUAL_UNSEEN",
        "u_lt_f_eye_view_switched",
        "把蜡烛移到一倍焦距以内后，透视图里折射光线是越靠越近，还是越张越开？",
        "两条越张越开的光线永远碰不到一起，光屏放在透镜后面还能接到实像吗？",
        "切换到人眼透过透镜观察视角：反向延长线交点在哪里？为什么眼睛迎着发散光线却能看到放大的像？",
    },
    {
        MisconceptionTag::M_OPT_REFRACT_ALWAYS_NORMAL,
        3u,
        "M_OPT_REFRACT_ALWAYS_NORMAL",
        "refraction_reversible_beam_swapped",
        "光从空气斜射入水中时，折射光线是向法线靠拢，还是远离法线？",
        "点击‘对调发射器与接收器’，让激光从水底沿原路反向射向空气，它还会往法线靠拢吗？",
        "记住空气这一侧的角度规律：无论光从哪边射向哪边，空气中的角和水/玻璃中的角谁总是更大？",
    },
    {
        MisconceptionTag::M_PHASE_WHITE_GAS,
        4u,
        "M_PHASE_WHITE_GAS",
        "kettle_gap_magnified",
        "把放大镜移到紧贴壶嘴那段空白处——如果水蒸气是白色的，为什么壶嘴口那一段反而什么都看不见？",
        "水蒸气飘到上方 3 cm 处碰到冷空气后，放大镜里的单分子聚成了什么？这属于汽化还是液化？",
        "切到‘冰棍周围’场景：冰棍冒的白气往下沉，这些液化的小水滴原本来自冰棍内部还是周围空气？",
    },
    {
        MisconceptionTag::M_PHASE_TEMP_RISE,
        4u,
        "M_PHASE_TEMP_RISE",
        "bc_plateau_energy_inspected",
        "进入 BC 熔化段后，酒精灯还在持续供热，但温度计示数和蓝色分子动能条有上升吗？",
        "既然吸收的热量没有让温度升高，看微观镜下方的橙色能量条和冰晶格——热量跑去干什么了？",
        "把物质切换成‘石蜡’重新加热，对比它和冰/海波的 T-t 曲线，为什么石蜡没有水平平台？",
    },
    {
        MisconceptionTag::M_PHASE_BOIL_AT_100,
        4u,
        "M_PHASE_BOIL_AT_100",
        "zero_delta_t_flux_observed",
        "小试管里的水温度计确实停在了 100.0°C，但看试管壁两侧的热流箭头，现在还在往里传热吗？",
        "试管里的水和外面沸水之间的温差 ΔT 是多少？没有温差，试管水还能满足‘继续吸热’条件吗？",
        "给小试管口接上针筒抽气降压，或把外杯纯水换成浓盐水——说说为什么这两种办法都能让试管水沸腾？",
    },
    {
        MisconceptionTag::M_MOTION_AVG_SPEED,
        5u,
        "M_MOTION_AVG_SPEED",
        "extreme_v2_ceiling_observed",
        "前半程 50 m 已经花掉 50 s。就算后半程瞬间传送不花时间，跑完 100 m 全程平均速度能超过 2 m/s 吗？",
        "看总时间占比条：蓝色慢速段占了总时间的 99%，平均速度该拿两个速度除以 2，还是总路程除以总时间？",
        "切到‘等时间分段’模式，看看两段时间占比变成几比几？什么时候平均速度才刚好等于 (v1+v2)/2？",
    },
    {
        MisconceptionTag::M_MOTION_GRAPH_CONFUSE,
        5u,
        "M_MOTION_GRAPH_CONFUSE",
        "stop_segment_st_vt_aligned",
        "把小车完全停在 5 m 刻度不动时，上方 s-t 图和下方 v-t 图分别画出了一条什么样的线？",
        "让小车以 2 m/s 做匀速直线运动，对比 s-t 图的斜直线和 v-t 图的水平线，纵坐标各代表什么物理量？",
        "分别在 s-t 图和 v-t 图中指认一条不与横轴重合的水平线，它们各自对应的运动状态是什么？",
    },
    {
        MisconceptionTag::M_OPT_COLOR_DISPERSION,
        2u,
        "M_OPT_COLOR_DISPERSION",
        "color_reflection_transmission_tested",
        "把舞台追光灯切成纯蓝光照射红裙时，红裙只反射红光——现在还有光反射进观众眼睛吗？",
        "对比白纸和红裙在纯绿光下的明暗差异：不透明物体的颜色是由它本身发光还是由反射的色光决定的？",
        "白光先后穿过红色和蓝色两片理想滤光片，末端还有光透过吗？对比串联滤光和三原色光叠加的区别。",
    },
}};

struct PredictionRule {
    std::string_view predictionId;
    MisconceptionTag tag;
};

constexpr std::array<PredictionRule, 16> kPredictionRules = {{
    {"pred_sound_a_higher_pitch", MisconceptionTag::M_SOUND_PITCH_LOUDNESS},
    {"pred_sound_loud_faster", MisconceptionTag::M_SOUND_SPEED_LOUDNESS},
    {"pred_sound_stop_vanish", MisconceptionTag::M_SOUND_STOP_VIBRATION},
    {"pred_mirror_far_smaller", MisconceptionTag::M_OPT_MIRROR_SIZE},
    {"pred_reflect_surface_angle", MisconceptionTag::M_OPT_REFLECT_ANGLE},
    {"pred_shadow_is_image", MisconceptionTag::M_OPT_SHADOW_IMAGE},
    {"pred_color_constant_under_monochrome", MisconceptionTag::M_OPT_COLOR_DISPERSION},
    {"pred_lens_missing_half", MisconceptionTag::M_LENS_HALF_BLOCK},
    {"pred_image_missing_top_half", MisconceptionTag::M_LENS_HALF_BLOCK},
    {"pred_lens_virtual_on_screen", MisconceptionTag::M_LENS_VIRTUAL_UNSEEN},
    {"pred_refract_always_toward_normal", MisconceptionTag::M_OPT_REFRACT_ALWAYS_NORMAL},
    {"pred_phase_white_gas_vapor", MisconceptionTag::M_PHASE_WHITE_GAS},
    {"pred_phase_temp_keeps_rising", MisconceptionTag::M_PHASE_TEMP_RISE},
    {"pred_phase_inner_cup_boils", MisconceptionTag::M_PHASE_BOIL_AT_100},
    {"pred_motion_avg_arithmetic", MisconceptionTag::M_MOTION_AVG_SPEED},
    {"pred_motion_st_horizontal_uniform", MisconceptionTag::M_MOTION_GRAPH_CONFUSE},
}};

bool Contains(std::string_view haystack, std::string_view needle) noexcept {
    return haystack.find(needle) != std::string_view::npos;
}

int PriorityRank(MisconceptionStatus status) noexcept {
    switch (status) {
        case MisconceptionStatus::Relapsed: return 0;
        case MisconceptionStatus::Active: return 1;
        case MisconceptionStatus::Verifying: return 2;
        case MisconceptionStatus::Resolved: return 3;
        case MisconceptionStatus::Unseen: return 4;
    }
    return 4;
}

bool HasAchievedVisualCheck(
    const std::vector<VisualObservationFlag>& visualChecks,
    std::string_view requiredId) noexcept {
    if (requiredId.empty()) {
        return false;
    }
    for (const auto& flag : visualChecks) {
        if (flag.checkId == requiredId && flag.achieved) {
            return true;
        }
    }
    return false;
}

} // namespace

const MisconceptionDescriptor& MisconceptionEngine::Describe(MisconceptionTag tag) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    return kDescriptors[idx < kTagCount ? idx : 0u];
}

std::string_view MisconceptionEngine::TagCode(MisconceptionTag tag) noexcept {
    return Describe(tag).code;
}

std::optional<MisconceptionTag> MisconceptionEngine::TagFromCode(std::string_view code) noexcept {
    if (code == "CH02_COLOR_DISPERSION") {
        return MisconceptionTag::M_OPT_COLOR_DISPERSION;
    }
    for (std::size_t idx = 0u; idx < kTagCount; ++idx) {
        if (kDescriptors[idx].code == code) {
            return kDescriptors[idx].tag;
        }
    }
    return std::nullopt;
}

std::string_view MisconceptionEngine::RequiredVisualCheckId(MisconceptionTag tag) noexcept {
    return Describe(tag).requiredVisualCheckId;
}

void MisconceptionEngine::Reset() noexcept {
    for (auto& rec : records_) {
        rec = MisconceptionRecord{};
    }
}

void MisconceptionEngine::RestoreRecord(MisconceptionTag tag, const MisconceptionRecord& record) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx < kTagCount) {
        records_[idx] = record;
    }
}

void MisconceptionEngine::Trigger(MisconceptionTag tag, TriggerSource source) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return;
    }
    auto& rec = records_[idx];
    rec.lastTrigger = source;
    rec.triggerCount += 1u;

    if (rec.status == MisconceptionStatus::Resolved) {
        // Prior mastery relapsed: highest intervention priority and full re-verification required.
        rec.status = MisconceptionStatus::Relapsed;
        rec.relapseCount += 1u;
        rec.socraticTier = 1u;
        rec.stuckTurns = 0u;
        rec.observationVerified = false;
        rec.transferPassed = false;
        rec.rubricPassed = false;
        return;
    }

    if (rec.status == MisconceptionStatus::Relapsed) {
        return;
    }

    rec.status = MisconceptionStatus::Active;
    if (rec.socraticTier < 1u) {
        rec.socraticTier = 1u;
    }
}

std::optional<MisconceptionTag> MisconceptionEngine::OnPredictionLocked(
    std::string_view predictionId) noexcept {
    for (const auto& rule : kPredictionRules) {
        if (rule.predictionId == predictionId) {
            Trigger(rule.tag, TriggerSource::BlindPrediction);
            return rule.tag;
        }
    }
    return std::nullopt;
}

std::optional<MisconceptionTag> MisconceptionEngine::OnPredictionLocked(
    PhysicsSnapshot& snapshot,
    std::string_view predictionId) {
    if (!snapshot.LockPrediction(predictionId)) {
        return std::nullopt;
    }
    const auto triggered = OnPredictionLocked(predictionId);
    PopulateSnapshot(snapshot);
    return triggered;
}

std::vector<MisconceptionTag> MisconceptionEngine::EvaluateActionWindow(
    const std::vector<ActionEvent>& recentActions,
    const ActionWindowContext& ctx) {
    std::vector<MisconceptionTag> triggered;
    std::array<bool, kTagCount> fired{};

    auto emit = [&](MisconceptionTag tag) {
        const auto idx = static_cast<std::size_t>(tag);
        if (idx < kTagCount && !fired[idx]) {
            fired[idx] = true;
            Trigger(tag, TriggerSource::SimulationActionLog);
            triggered.push_back(tag);
        }
    };

    // Rule 1: M_LENS_VIRTUAL_UNSEEN
    // When u < f (excluding focal point u == f) and eye-view is not enabled, >= 3 discrete drag_end events within 8s.
    if (ctx.opticsLensLabActive && (ctx.lensUCm < ctx.lensFCm - 0.25) && !ctx.lensEyeViewOn) {
        std::vector<std::uint64_t> dragTimestamps;
        dragTimestamps.reserve(recentActions.size());
        for (const auto& ev : recentActions) {
            if (ev.controlId == "screen_x_cm" && ev.eventType == "drag_end") {
                dragTimestamps.push_back(ev.timestampMs);
            }
        }
        if (dragTimestamps.size() >= kVirtualScreenDragThreshold) {
            std::sort(dragTimestamps.begin(), dragTimestamps.end());
            for (std::size_t i = 0u; i + kVirtualScreenDragThreshold <= dragTimestamps.size(); ++i) {
                const std::uint64_t startMs = dragTimestamps[i];
                const std::uint64_t endMs = dragTimestamps[i + kVirtualScreenDragThreshold - 1u];
                if (endMs >= startMs && (endMs - startMs) <= kVirtualScreenDragWindowMs) {
                    emit(MisconceptionTag::M_LENS_VIRTUAL_UNSEEN);
                    break;
                }
            }
        }
    }

    // Rule 2: M_LENS_HALF_BLOCK action-log mismatch.
    if (ctx.opticsLensLabActive) {
        for (const auto& ev : recentActions) {
            if (ev.controlId == "half_block_prediction" && ev.stringValue == "missing_half") {
                emit(MisconceptionTag::M_LENS_HALF_BLOCK);
                break;
            }
        }
    }

    // Rule 3: M_MOTION_GRAPH_CONFUSE action-log mismatch.
    if (ctx.motionDualGraphActive) {
        for (const auto& ev : recentActions) {
            if ((ev.controlId == "graph_match_st_horizontal" && ev.stringValue == "uniform") ||
                (ev.controlId == "graph_match_vt_horizontal" && ev.stringValue == "stationary")) {
                emit(MisconceptionTag::M_MOTION_GRAPH_CONFUSE);
                break;
            }
        }
    }

    return triggered;
}

std::vector<MisconceptionTag> MisconceptionEngine::OnDialogueClassified(
    std::string_view utterance,
    const std::vector<MisconceptionTag>& llmDetectedTags) {
    std::vector<MisconceptionTag> triggered;
    std::array<bool, kTagCount> fired{};

    auto emit = [&](MisconceptionTag tag) {
        const auto idx = static_cast<std::size_t>(tag);
        if (idx < kTagCount && !fired[idx]) {
            fired[idx] = true;
            Trigger(tag, TriggerSource::DialogueClassifier);
            triggered.push_back(tag);
        }
    };

    if (!utterance.empty()) {
        const auto hasNegation = [](std::string_view s) noexcept {
            return Contains(s, "不是") || Contains(s, "不会") || Contains(s, "不能") ||
                   Contains(s, "并非") || Contains(s, "不等于") || Contains(s, "不一定") ||
                   Contains(s, "没有") || Contains(s, "不对") || Contains(s, "不可能");
        };
        const bool negated = hasNegation(utterance);
        if (!negated &&
            ((Contains(utterance, "越尖") && Contains(utterance, "越大")) ||
             Contains(utterance, "音调高就是响度大"))) {
            emit(MisconceptionTag::M_SOUND_PITCH_LOUDNESS);
        }
        if (!negated &&
            (Contains(utterance, "越响") || Contains(utterance, "越大") || Contains(utterance, "用力")) &&
            Contains(utterance, "越快") &&
            (Contains(utterance, "声") || Contains(utterance, "鼓"))) {
            emit(MisconceptionTag::M_SOUND_SPEED_LOUDNESS);
        }
        if (!negated && Contains(utterance, "停止振动") &&
            (Contains(utterance, "立刻消失") || Contains(utterance, "马上消失") || Contains(utterance, "消失"))) {
            emit(MisconceptionTag::M_SOUND_STOP_VIBRATION);
        }
        if (!negated && (Contains(utterance, "像变小") || Contains(utterance, "像缩小")) &&
            Contains(utterance, "镜")) {
            emit(MisconceptionTag::M_OPT_MIRROR_SIZE);
        }
        if (!negated && Contains(utterance, "入射角") && Contains(utterance, "镜面")) {
            emit(MisconceptionTag::M_OPT_REFLECT_ANGLE);
        }
        if (!negated && Contains(utterance, "影子") && Contains(utterance, "小孔成像")) {
            emit(MisconceptionTag::M_OPT_SHADOW_IMAGE);
        }
        if (!negated && (Contains(utterance, "红裙") || Contains(utterance, "衣服颜色")) &&
            (Contains(utterance, "不会变") || Contains(utterance, "永远是红"))) {
            emit(MisconceptionTag::M_OPT_COLOR_DISPERSION);
        }
        if (!negated && (Contains(utterance, "缺一半") || Contains(utterance, "少了一半") ||
                         Contains(utterance, "半截像"))) {
            emit(MisconceptionTag::M_LENS_HALF_BLOCK);
        }
        if (!negated && Contains(utterance, "焦距内") && Contains(utterance, "光屏")) {
            emit(MisconceptionTag::M_LENS_VIRTUAL_UNSEEN);
        }
        if (!negated && Contains(utterance, "折射角") &&
            (Contains(utterance, "一定小于") || Contains(utterance, "永远小于"))) {
            emit(MisconceptionTag::M_OPT_REFRACT_ALWAYS_NORMAL);
        }
        if (!negated && Contains(utterance, "白气") && Contains(utterance, "水蒸气")) {
            emit(MisconceptionTag::M_PHASE_WHITE_GAS);
        }
        if (!negated && Contains(utterance, "吸热") &&
            (Contains(utterance, "一定升温") || Contains(utterance, "温度升高") ||
             Contains(utterance, "一直升温"))) {
            emit(MisconceptionTag::M_PHASE_TEMP_RISE);
        }
        if (!negated && ((Contains(utterance, "100") && Contains(utterance, "一定沸腾")) ||
                         Contains(utterance, "到100度就沸腾"))) {
            emit(MisconceptionTag::M_PHASE_BOIL_AT_100);
        }
        if (!negated && Contains(utterance, "平均速度") &&
            (Contains(utterance, "除以2") || Contains(utterance, "(v1+v2)/2"))) {
            emit(MisconceptionTag::M_MOTION_AVG_SPEED);
        }
        if (!negated && Contains(utterance, "s-t") && Contains(utterance, "水平线") &&
            Contains(utterance, "匀速")) {
            emit(MisconceptionTag::M_MOTION_GRAPH_CONFUSE);
        }
    }

    for (const auto tag : llmDetectedTags) {
        emit(tag);
    }

    return triggered;
}

void MisconceptionEngine::AdvanceSocraticTier(MisconceptionTag tag) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return;
    }
    auto& rec = records_[idx];
    if (rec.socraticTier < 3u) {
        rec.socraticTier += 1u;
    }
}

void MisconceptionEngine::RecordStuckTurn(MisconceptionTag tag) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return;
    }
    auto& rec = records_[idx];
    if (rec.stuckTurns < 255u) {
        rec.stuckTurns += 1u;
    }
}

void MisconceptionEngine::MarkObservationVerified(MisconceptionTag tag) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return;
    }
    auto& rec = records_[idx];
    rec.observationVerified = true;
    if (rec.status == MisconceptionStatus::Active ||
        rec.status == MisconceptionStatus::Relapsed) {
        rec.status = MisconceptionStatus::Verifying;
    }
}

void MisconceptionEngine::SyncVisualObservations(
    const std::vector<VisualObservationFlag>& visualChecks) noexcept {
    for (std::size_t idx = 0u; idx < kTagCount; ++idx) {
        const auto tag = static_cast<MisconceptionTag>(idx);
        const auto status = records_[idx].status;
        if (status == MisconceptionStatus::Active || status == MisconceptionStatus::Relapsed) {
            if (HasAchievedVisualCheck(visualChecks, kDescriptors[idx].requiredVisualCheckId)) {
                MarkObservationVerified(tag);
            }
        }
    }
}

void MisconceptionEngine::MarkTransferPassed(MisconceptionTag tag) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx < kTagCount) {
        records_[idx].transferPassed = true;
    }
}

bool MisconceptionEngine::TryResolveInternal(
    MisconceptionTag tag,
    bool hasExplicitRubricResult,
    bool rubricPassed,
    bool visualCheckSatisfiedInSnapshot) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return false;
    }
    auto& rec = records_[idx];
    const bool isOpen =
        rec.status == MisconceptionStatus::Active ||
        rec.status == MisconceptionStatus::Verifying ||
        rec.status == MisconceptionStatus::Relapsed;
    if (!isOpen) {
        return false;
    }

    if (visualCheckSatisfiedInSnapshot && !rec.observationVerified) {
        MarkObservationVerified(tag);
    }

    // Hard Gate 1: Required visual observation MUST be completed before resolution.
    if (!rec.observationVerified) {
        return false;
    }

    if (hasExplicitRubricResult && rubricPassed) {
        rec.rubricPassed = true;
    }

    // Hard Gate 2: Rubric oral verification OR transfer quiz must pass.
    if (rec.rubricPassed || rec.transferPassed) {
        rec.status = MisconceptionStatus::Resolved;
        rec.stuckTurns = 0u;
        return true;
    }

    // Verification failed: revert Verifying back to Active (or Relapsed if previously relapsed).
    if (hasExplicitRubricResult && !rubricPassed) {
        rec.status = (rec.relapseCount > 0u)
            ? MisconceptionStatus::Relapsed
            : MisconceptionStatus::Active;
        if (rec.stuckTurns < 255u) {
            rec.stuckTurns += 1u;
        }
    }
    return false;
}

bool MisconceptionEngine::TryResolve(MisconceptionTag tag) noexcept {
    return TryResolveInternal(tag, false, false, false);
}

bool MisconceptionEngine::TryResolve(MisconceptionTag tag, bool rubricPassed) noexcept {
    return TryResolveInternal(tag, true, rubricPassed, false);
}

bool MisconceptionEngine::TryResolve(
    MisconceptionTag tag,
    bool rubricPassed,
    const std::vector<VisualObservationFlag>& visualChecks) noexcept {
    const bool visualOk = HasAchievedVisualCheck(visualChecks, RequiredVisualCheckId(tag));
    return TryResolveInternal(tag, true, rubricPassed, visualOk);
}

const MisconceptionRecord& MisconceptionEngine::GetRecord(MisconceptionTag tag) const noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    return records_[idx < kTagCount ? idx : 0u];
}

std::string_view MisconceptionEngine::GetDeterministicFallbackPrompt(MisconceptionTag tag) const noexcept {
    const auto& desc = Describe(tag);
    const auto tier = GetRecord(tag).socraticTier;
    if (tier >= 3u) {
        return desc.tier3Prompt;
    }
    if (tier == 2u) {
        return desc.tier2Prompt;
    }
    return desc.tier1Prompt;
}

std::size_t MisconceptionEngine::ActiveCount() const noexcept {
    std::size_t count = 0u;
    for (const auto& rec : records_) {
        if (rec.status == MisconceptionStatus::Active ||
            rec.status == MisconceptionStatus::Verifying ||
            rec.status == MisconceptionStatus::Relapsed) {
            ++count;
        }
    }
    return count;
}

std::size_t MisconceptionEngine::VerifyingCount() const noexcept {
    return CountByStatus(MisconceptionStatus::Verifying);
}

std::size_t MisconceptionEngine::RelapsedCount() const noexcept {
    return CountByStatus(MisconceptionStatus::Relapsed);
}

std::size_t MisconceptionEngine::ResolvedCount() const noexcept {
    return CountByStatus(MisconceptionStatus::Resolved);
}

std::size_t MisconceptionEngine::CountByStatus(MisconceptionStatus status) const noexcept {
    std::size_t count = 0u;
    for (const auto& rec : records_) {
        if (rec.status == status) {
            ++count;
        }
    }
    return count;
}

std::vector<SnapshotMisconceptionEntry> MisconceptionEngine::ExportSnapshotEntries() const {
    std::vector<SnapshotMisconceptionEntry> entries;
    for (std::size_t idx = 0u; idx < kTagCount; ++idx) {
        const auto& rec = records_[idx];
        if (rec.status == MisconceptionStatus::Unseen) {
            continue;
        }
        entries.push_back(SnapshotMisconceptionEntry{
            std::string(kDescriptors[idx].code),
            rec.status,
            rec.lastTrigger,
            rec.socraticTier,
            rec.stuckTurns,
            rec.relapseCount,
        });
    }
    std::stable_sort(
        entries.begin(),
        entries.end(),
        [](const SnapshotMisconceptionEntry& a, const SnapshotMisconceptionEntry& b) {
            return PriorityRank(a.status) < PriorityRank(b.status);
        });
    return entries;
}

void MisconceptionEngine::PopulateSnapshot(PhysicsSnapshot& snapshot) const {
    snapshot.misconceptions = ExportSnapshotEntries();
}

} // namespace enjoyclass
