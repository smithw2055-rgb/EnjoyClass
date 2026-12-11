#include "enjoyclass/MisconceptionEngine.hpp"

namespace enjoyclass {

namespace {

constexpr std::array<MisconceptionDescriptor, MisconceptionEngine::kTagCount> kDescriptors = {{
    {
        MisconceptionTag::M_SOUND_PITCH_LOUDNESS,
        1u,
        "M_SOUND_PITCH_LOUDNESS",
        "轻声唱高音时，通道 B 的波峰是变密了，还是上下变高了？",
        "保持唱同一个音调不跑调，只把声音变大，看看蓝色波峰个数和橙色振幅高度哪一个变了？",
        "切换音叉和小提琴拉同一个 440 Hz 的音，蓝点和橙线都没变，波形上真正变了的是什么特征？",
    },
    {
        MisconceptionTag::M_SOUND_SPEED_LOUDNESS,
        1u,
        "M_SOUND_SPEED_LOUDNESS",
        "重敲的波形振幅明显大得多，但看顶部计时器，两列波前到达 340 米终点的时间差是多少？",
        "如果音量越大声速就越快，你在操场上听远处广播，大力敲鼓和轻拉小提琴的节拍会不会越听越错位？",
        "把上管介质换成钢铁、下管保留空气，观察撞线时间——真正决定声速的因素是什么？",
    },
    {
        MisconceptionTag::M_SOUND_STOP_VIBRATION,
        1u,
        "M_SOUND_STOP_VIBRATION",
        "手捏住音叉后不再产生新波圈了；但一毫秒前离开音叉的那几圈蓝色疏密波，是瞬间蒸发还是继续往前跑？",
        "所以发声体振动停止，停止的是‘发声’，还是已经发出去的声音的‘传播’？",
        "把右下角抽气泵拉到极限，观察铃声随气压下降的趋势：如果抽成绝对真空，声音会变成什么？",
    },
    {
        MisconceptionTag::M_OPT_MIRROR_SIZE,
        2u,
        "M_OPT_MIRROR_SIZE",
        "向后退一步后，用俯视图里的标尺量一下镜中像的身高，数值变小了吗？",
        "像的实际高度没变，那为什么人眼觉得它‘看起来变小了’？对比进入眼球的两条边界光线夹角怎么变了？",
        "把人移到镜前 0.5 米和 3.0 米两个位置对比，像距和物距、像高和物高始终满足什么关系？",
    },
    {
        MisconceptionTag::M_OPT_REFLECT_ANGLE,
        2u,
        "M_OPT_REFLECT_ANGLE",
        "把法线高亮打开：入射角指的是入射光线与镜面的夹角，还是与法线的夹角？",
        "试着转动平面镜 10 度，看看法线跟着转了多少度？入射光线不动时，入射角变化了多少？",
        "在实验里，是先改变入射角导致反射角跟着变，还是反射角决定入射角？",
    },
    {
        MisconceptionTag::M_OPT_SHADOW_IMAGE,
        2u,
        "M_OPT_SHADOW_IMAGE",
        "把针孔从 1 mm 慢慢拉大到 5 cm，光屏上的倒立烛焰像发生了什么变化？",
        "影子和像，哪一个是光线‘没照到’的暗区，哪一个是光线‘汇聚照到’的亮区？",
        "把三角形小孔换成方形小孔（保持孔径很小），树荫或光屏上看到的太阳像是什么形状？",
    },
    {
        MisconceptionTag::M_LENS_HALF_BLOCK,
        3u,
        "M_LENS_HALF_BLOCK",
        "拖入黑纸挡住凸透镜上半部分后，光屏上的烛焰像缺了一半，还是依然完整？",
        "开启光路透视：烛焰尖端发出的光线还能通过下半块玻璃汇聚到同一个像点吗？",
        "既然像依然完整，挡住一半镜片后真正减少的是到达像点的什么物理量，所以像的亮度怎么变了？",
    },
    {
        MisconceptionTag::M_LENS_VIRTUAL_UNSEEN,
        3u,
        "M_LENS_VIRTUAL_UNSEEN",
        "把蜡烛移到一倍焦距以内后，透视图里折射光线是越靠越近，还是越张越开？",
        "两条越张越开的光线永远碰不到一起，光屏放在透镜后面还能接到实像吗？",
        "切换到人眼透过透镜观察视角：反向延长线交点在哪里？为什么眼睛迎着发散光线却能看到放大的像？",
    },
    {
        MisconceptionTag::M_OPT_REFRACT_ALWAYS_NORMAL,
        3u,
        "M_OPT_REFRACT_ALWAYS_NORMAL",
        "光从空气斜射入水中时，折射光线是向法线靠拢，还是远离法线？",
        "点击‘对调发射器与接收器’，让激光从水底沿原路反向射向空气，它还会往法线靠拢吗？",
        "记住空气这一侧的角度规律：无论光从哪边射向哪边，空气中的角和水/玻璃中的角谁总是更大？",
    },
    {
        MisconceptionTag::M_PHASE_WHITE_GAS,
        4u,
        "M_PHASE_WHITE_GAS",
        "把放大镜移到紧贴壶嘴那段空白处——如果水蒸气是白色的，为什么壶嘴口那一段反而什么都看不见？",
        "水蒸气飘到上方 3 cm 处碰到冷空气后，放大镜里的单分子聚成了什么？这属于汽化还是液化？",
        "切到‘冰棍周围’场景：冰棍冒的白气往下沉，这些液化的小水滴原本来自冰棍内部还是周围空气？",
    },
    {
        MisconceptionTag::M_PHASE_TEMP_RISE,
        4u,
        "M_PHASE_TEMP_RISE",
        "进入 BC 熔化段后，酒精灯还在持续供热，但温度计示数和蓝色分子动能条有上升吗？",
        "既然吸收的热量没有让温度升高，看微观镜下方的橙色能量条和冰晶格——热量跑去干什么了？",
        "把物质切换成‘石蜡’重新加热，对比它和冰/海波的 T-t 曲线，为什么石蜡没有水平平台？",
    },
    {
        MisconceptionTag::M_PHASE_BOIL_AT_100,
        4u,
        "M_PHASE_BOIL_AT_100",
        "小试管里的水温度计确实停在了 100.0°C，但看试管壁两侧的热流箭头，现在还在往里传热吗？",
        "试管里的水和外面沸水之间的温差 ΔT 是多少？没有温差，试管水还能满足‘继续吸热’条件吗？",
        "给小试管口接上针筒抽气降压，或把外杯纯水换成浓盐水——说说为什么这两种办法都能让试管水沸腾？",
    },
    {
        MisconceptionTag::M_MOTION_AVG_SPEED,
        5u,
        "M_MOTION_AVG_SPEED",
        "前半程 50 m 已经花掉 50 s。就算后半程瞬间传送不花时间，跑完 100 m 全程平均速度能超过 2 m/s 吗？",
        "看总时间占比条：蓝色慢速段占了总时间的 99%，平均速度该拿两个速度除以 2，还是总路程除以总时间？",
        "切到‘等时间分段’模式，看看两段时间占比变成几比几？什么时候平均速度才刚好等于 (v1+v2)/2？",
    },
    {
        MisconceptionTag::M_MOTION_GRAPH_CONFUSE,
        5u,
        "M_MOTION_GRAPH_CONFUSE",
        "把小车完全停在 5 m 刻度不动时，上方 s-t 图和下方 v-t 图分别画出了一条什么样的线？",
        "让小车以 2 m/s 做匀速直线运动，对比 s-t 图的斜直线和 v-t 图的水平线，纵坐标各代表什么物理量？",
        "分别在 s-t 图和 v-t 图中指认一条不与横轴重合的水平线，它们各自对应的运动状态是什么？",
    },
}};

} // namespace

const MisconceptionDescriptor& MisconceptionEngine::Describe(MisconceptionTag tag) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    return kDescriptors[idx < kTagCount ? idx : 0u];
}

std::string_view MisconceptionEngine::TagCode(MisconceptionTag tag) noexcept {
    return Describe(tag).code;
}

void MisconceptionEngine::Reset() noexcept {
    for (auto& rec : records_) {
        rec = MisconceptionRecord{};
    }
}

void MisconceptionEngine::Trigger(MisconceptionTag tag, TriggerSource source) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return;
    }
    auto& rec = records_[idx];
    rec.status = MisconceptionStatus::Active;
    rec.lastTrigger = source;
    rec.triggerCount += 1u;
    if (rec.socraticTier < 1u) {
        rec.socraticTier = 1u;
    }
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

void MisconceptionEngine::MarkObservationVerified(MisconceptionTag tag) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx < kTagCount) {
        records_[idx].observationVerified = true;
    }
}

void MisconceptionEngine::MarkTransferPassed(MisconceptionTag tag) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx < kTagCount) {
        records_[idx].transferPassed = true;
    }
}

bool MisconceptionEngine::TryResolve(MisconceptionTag tag) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return false;
    }
    auto& rec = records_[idx];
    if (rec.status == MisconceptionStatus::Active && rec.observationVerified && rec.transferPassed) {
        rec.status = MisconceptionStatus::Resolved;
        return true;
    }
    return false;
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
        if (rec.status == MisconceptionStatus::Active) {
            ++count;
        }
    }
    return count;
}

std::size_t MisconceptionEngine::ResolvedCount() const noexcept {
    std::size_t count = 0u;
    for (const auto& rec : records_) {
        if (rec.status == MisconceptionStatus::Resolved) {
            ++count;
        }
    }
    return count;
}

} // namespace enjoyclass
