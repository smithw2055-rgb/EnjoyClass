#include "enjoyclass/LocalRuleTutorProvider.hpp"

#include <cstdio>
#include <cstring>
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
    return MisconceptionEngine::TagFromCode(code);
}

std::optional<MisconceptionTag> DefaultTagForLab(std::string_view labId) noexcept {
    if (labId == "ch01_oscilloscope") {
        return MisconceptionTag::M_SOUND_PITCH_LOUDNESS;
    }
    if (labId == "ch01_echo_vacuum") {
        return MisconceptionTag::M_SOUND_STOP_VIBRATION;
    }
    if (labId == "ch02_plane_mirror") {
        return MisconceptionTag::M_OPT_MIRROR_SIZE;
    }
    if (labId == "ch02_reflection_protractor") {
        return MisconceptionTag::M_OPT_REFLECT_ANGLE;
    }
    if (labId == "ch02_pinhole_shadow") {
        return MisconceptionTag::M_OPT_SHADOW_IMAGE;
    }
    if (labId == "ch03_convex_lens") {
        return MisconceptionTag::M_LENS_HALF_BLOCK;
    }
    if (labId == "ch04_crystal_melt") {
        return MisconceptionTag::M_PHASE_TEMP_RISE;
    }
    if (labId == "ch04_double_cup") {
        return MisconceptionTag::M_PHASE_BOIL_AT_100;
    }
    if (labId == "ch04_white_gas") {
        return MisconceptionTag::M_PHASE_WHITE_GAS;
    }
    if (labId == "ch05_dual_graph") {
        return MisconceptionTag::M_MOTION_GRAPH_CONFUSE;
    }
    if (labId == "ch05_avg_speed_race") {
        return MisconceptionTag::M_MOTION_AVG_SPEED;
    }
    if (labId == "ch06_balance_measure") { return MisconceptionTag::M_PROP_MASS_INVARIANT; }
    if (labId == "ch06_density_cut") { return MisconceptionTag::M_PROP_DENSITY_FORMULA; }
    if (labId == "ch06_density_error") { return MisconceptionTag::M_PROP_DENSITY_ERROR; }
    if (labId == "ch07_gravity_slope") { return MisconceptionTag::M_FORCE_GRAVITY_PERP; }
    if (labId == "ch07_friction_bench") { return MisconceptionTag::M_FORCE_FRIC_SPEED; }
    if (labId == "ch08_balance_pair") { return MisconceptionTag::M_FORCE_BALANCE_PAIR; }
    if (labId == "ch08_galileo_track") { return MisconceptionTag::M_MOTION_FORCE_KEEP; }
    if (labId == "ch08_inertia_brake") { return MisconceptionTag::M_MOTION_INERTIA_FORCE; }
    if (labId == "ch09_solid_pressure") { return MisconceptionTag::M_PRES_FORCE_EQUALS_G; }
    if (labId == "ch09_liquid_vessels") { return MisconceptionTag::M_PRES_SHAPE_WEIGHT; }
    if (labId == "ch09_atmos_pressure") { return MisconceptionTag::M_PRES_ATMOS_SUCK; }
    if (labId == "ch09_buoyancy_depth") { return MisconceptionTag::M_BUOY_DEPTH_INCREASE; }
    if (labId == "ch09_float_boat") { return MisconceptionTag::M_BUOY_STONE_BOAT; }
    if (labId == "ch10_molecule_zoom") { return MisconceptionTag::M_ATOM_DUST_MOLECULE; }
    if (labId == "ch10_electrostatic") { return MisconceptionTag::M_ATOM_FRIC_CREATE; }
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
            const bool swapped = Contains(utterance, "频率决定响度") || Contains(utterance, "振幅决定音调");
            const bool confused = (Contains(utterance, "越尖") && Contains(utterance, "越大")) || swapped;
            return mentionsPitch && mentionsLoudness && !confused;
        }
        case MisconceptionTag::M_SOUND_SPEED_LOUDNESS: {
            const bool mentionsMedium = Contains(utterance, "介质") || Contains(utterance, "温度");
            const bool mentionsIndep = Contains(utterance, "无关") || Contains(utterance, "同时到达") || Contains(utterance, "相同");
            return mentionsMedium && mentionsIndep;
        }
        case MisconceptionTag::M_SOUND_STOP_VIBRATION: {
            const bool mentionsStop = Contains(utterance, "停止") || Contains(utterance, "不发声");
            const bool mentionsContinue = Contains(utterance, "继续传播") || Contains(utterance, "回声") || Contains(utterance, "真空不能传声");
            return mentionsStop && mentionsContinue;
        }
        case MisconceptionTag::M_OPT_MIRROR_SIZE: {
            const bool mentionsEqual = Contains(utterance, "等大") || Contains(utterance, "高度不变") || Contains(utterance, "没变小");
            const bool mentionsAngle = Contains(utterance, "视角变小") || Contains(utterance, "视角减小") ||
                                       (Contains(utterance, "视角") && !Contains(utterance, "视角也不变") && !Contains(utterance, "视角不变"));
            return mentionsEqual && mentionsAngle;
        }
        case MisconceptionTag::M_OPT_REFLECT_ANGLE: {
            const bool mentionsNormal = Contains(utterance, "法线") && !Contains(utterance, "没关系") && !Contains(utterance, "无关");
            const bool mentionsCause = Contains(utterance, "反射角等于入射角") || Contains(utterance, "垂直");
            return mentionsNormal && mentionsCause;
        }
        case MisconceptionTag::M_OPT_SHADOW_IMAGE: {
            const bool mentionsShape = Contains(utterance, "形状无关") || Contains(utterance, "与光源") || Contains(utterance, "跟烛焰一致");
            const bool mentionsShadow = Contains(utterance, "暗区") || Contains(utterance, "倒立实像");
            return mentionsShape && mentionsShadow;
        }
        case MisconceptionTag::M_OPT_COLOR_DISPERSION: {
            const bool mentionsReflect = Contains(utterance, "反射") && (Contains(utterance, "吸收") || Contains(utterance, "只"));
            const bool mentionsDark = Contains(utterance, "变黑") || Contains(utterance, "黑色") || Contains(utterance, "紫光偏折");
            return mentionsReflect || mentionsDark;
        }
        case MisconceptionTag::M_OPT_REFRACT_ALWAYS_NORMAL: {
            const bool mentionsAir = Contains(utterance, "空气") && Contains(utterance, "更大");
            const bool mentionsAway = Contains(utterance, "远离法线") || Contains(utterance, "可逆");
            return mentionsAir || mentionsAway;
        }
        case MisconceptionTag::M_LENS_HALF_BLOCK: {
            const bool mentionsComplete = Contains(utterance, "完整") || Contains(utterance, "不缺");
            const bool mentionsDim = Contains(utterance, "变暗") || Contains(utterance, "亮度") || Contains(utterance, "光线少") || Contains(utterance, "一半");
            const bool negatedHalf = Contains(utterance, "不会缺一半") || Contains(utterance, "不缺一半") || Contains(utterance, "没少一半");
            const bool confused = !negatedHalf && (Contains(utterance, "缺一半") || Contains(utterance, "少了一半"));
            return mentionsComplete && mentionsDim && !confused;
        }
        case MisconceptionTag::M_LENS_VIRTUAL_UNSEEN: {
            const bool mentionsDiverge = Contains(utterance, "发散") || Contains(utterance, "张开") || Contains(utterance, "不相交") || Contains(utterance, "反向延长");
            const bool mentionsVirtual = Contains(utterance, "虚像") || Contains(utterance, "光屏接不到") || Contains(utterance, "透过透镜");
            return mentionsDiverge && mentionsVirtual;
        }
        case MisconceptionTag::M_PHASE_TEMP_RISE: {
            const bool mentionsConst = Contains(utterance, "温度不变") || Contains(utterance, "锁") || Contains(utterance, "水平平台");
            const bool mentionsLattice = Contains(utterance, "晶格") || Contains(utterance, "势能") || Contains(utterance, "熔化");
            return mentionsConst && mentionsLattice;
        }
        case MisconceptionTag::M_PHASE_BOIL_AT_100: {
            const bool mentionsDeltaT = Contains(utterance, "温差") || Contains(utterance, "继续吸热") || Contains(utterance, "无热流");
            const bool mentionsNoBoil = Contains(utterance, "不能沸腾") || Contains(utterance, "不会沸腾") || Contains(utterance, "降压");
            return mentionsDeltaT && mentionsNoBoil;
        }
        case MisconceptionTag::M_PHASE_WHITE_GAS: {
            const bool mentionsDroplet = Contains(utterance, "小水滴") || Contains(utterance, "液化");
            const bool mentionsInvisible = Contains(utterance, "看不见") || Contains(utterance, "透明") || Contains(utterance, "不是水蒸气");
            return mentionsDroplet && mentionsInvisible;
        }
        case MisconceptionTag::M_MOTION_GRAPH_CONFUSE: {
            const bool mentionsStop = Contains(utterance, "静止") || Contains(utterance, "不动");
            const bool mentionsUniform = Contains(utterance, "匀速") || Contains(utterance, "速度不变");
            const bool confused = Contains(utterance, "s-t") && Contains(utterance, "水平线") && Contains(utterance, "匀速") && !mentionsStop;
            return mentionsStop && mentionsUniform && !confused;
        }
        case MisconceptionTag::M_MOTION_AVG_SPEED: {
            const bool mentionsTotalRatio = Contains(utterance, "总路程") && Contains(utterance, "总时间");
            const bool mentionsEqualTimeCond = Contains(utterance, "只有等时间") || (Contains(utterance, "时间相等") && !Contains(utterance, "不知道"));
            return mentionsTotalRatio || mentionsEqualTimeCond;
        }
        case MisconceptionTag::M_PROP_MASS_INVARIANT:
            return (Contains(utterance, "质量不变") || Contains(utterance, "固有属性")) &&
                   (Contains(utterance, "重力") || Contains(utterance, "位置") || Contains(utterance, "形状") || Contains(utterance, "物态"));
        case MisconceptionTag::M_PROP_DENSITY_FORMULA:
            return (Contains(utterance, "密度不变") || Contains(utterance, "斜率不变")) &&
                   (Contains(utterance, "体积") || Contains(utterance, "物质") || Contains(utterance, "比值"));
        case MisconceptionTag::M_PROP_DENSITY_ERROR:
            return (Contains(utterance, "水膜") || Contains(utterance, "质量偏大")) &&
                   (Contains(utterance, "偏大") || Contains(utterance, "气泡"));
        case MisconceptionTag::M_FORCE_GRAVITY_PERP:
            return Contains(utterance, "竖直向下") && !Contains(utterance, "垂直于斜面");
        case MisconceptionTag::M_FORCE_FRIC_RESIST:
            return Contains(utterance, "动力") || Contains(utterance, "相对运动");
        case MisconceptionTag::M_FORCE_FRIC_SPEED:
            return (Contains(utterance, "压力") && Contains(utterance, "粗糙")) &&
                   (Contains(utterance, "不变") || Contains(utterance, "无关"));
        case MisconceptionTag::M_MOTION_FORCE_KEEP:
            return (Contains(utterance, "阻力") || Contains(utterance, "摩擦")) &&
                   (Contains(utterance, "改变运动状态") || Contains(utterance, "匀速直线"));
        case MisconceptionTag::M_MOTION_INERTIA_FORCE:
            return Contains(utterance, "不是力") && Contains(utterance, "质量");
        case MisconceptionTag::M_FORCE_BALANCE_PAIR:
            return (Contains(utterance, "同一物体") || Contains(utterance, "一个物体")) &&
                   (Contains(utterance, "两个物体") || Contains(utterance, "同时消失"));
        case MisconceptionTag::M_PRES_FORCE_EQUALS_G:
            return Contains(utterance, "不等于重力") || Contains(utterance, "不一定等于重力") ||
                   Contains(utterance, "垂直于接触面") || Contains(utterance, "cos");
        case MisconceptionTag::M_PRES_SHAPE_WEIGHT:
            return Contains(utterance, "密度") && Contains(utterance, "深度") &&
                   (Contains(utterance, "无关") || Contains(utterance, "相等"));
        case MisconceptionTag::M_PRES_ATMOS_SUCK:
            return (Contains(utterance, "大气压") || Contains(utterance, "压强差")) &&
                   (Contains(utterance, "压") || Contains(utterance, "推"));
        case MisconceptionTag::M_BUOY_DEPTH_INCREASE:
            return (Contains(utterance, "不变") || Contains(utterance, "无关")) &&
                   (Contains(utterance, "排开") || Contains(utterance, "压强差"));
        case MisconceptionTag::M_BUOY_FLOAT_BIGGER:
            return (Contains(utterance, "排开") || Contains(utterance, "V排")) &&
                   (Contains(utterance, "浮沉") || Contains(utterance, "重力"));
        case MisconceptionTag::M_BUOY_STONE_BOAT:
            return Contains(utterance, "下降") &&
                   (Contains(utterance, "排开") || Contains(utterance, "体积"));
        case MisconceptionTag::M_ATOM_DUST_MOLECULE:
            return (Contains(utterance, "气流") || Contains(utterance, "机械运动")) &&
                   (Contains(utterance, "不是分子") || Contains(utterance, "大得多"));
        case MisconceptionTag::M_ATOM_FRIC_CREATE:
            return Contains(utterance, "电子转移") || (Contains(utterance, "电子") && Contains(utterance, "守恒"));
        case MisconceptionTag::M_ATOM_ATTRACT_OPPOSITE:
            return Contains(utterance, "静电感应") || (Contains(utterance, "轻小物体") && Contains(utterance, "不一定"));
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
            case MisconceptionTag::M_OPT_MIRROR_SIZE:
                out.replyText = "人向后退离平面镜越远，我在镜子里明明看见人变小了，所以像的实际高度一定缩小了！你能用标尺反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"mirror_ruler_height", "pulse_blue", hiDuration});
                out.quickChips = {"标尺测出像高一直没变", "只是人眼视角夹角变小了", "看双视角标尺证明"};
                break;
            case MisconceptionTag::M_OPT_REFLECT_ANGLE:
                out.replyText = "激光和镜面夹角是 30°，那入射角和反射角不都是 30° 吗？你能指着法线反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"normal_zero_axis", "pulse_orange", hiDuration});
                out.quickChips = {"入射角要和法线量", "应该用90度减去30度", "看量角器0度基准线"};
                break;
            case MisconceptionTag::M_OPT_SHADOW_IMAGE:
                out.replyText = "把小孔换成三角形，光穿过三角形的洞肯定在光屏上投出三角形的像！你能调小孔径反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"pinhole_aperture_slider", "pulse_orange", hiDuration});
                out.quickChips = {"孔够小时像只跟光源形状一致", "拉大孔径才糊成孔形光斑", "看光束交叉透视"};
                break;
            case MisconceptionTag::M_LENS_HALF_BLOCK:
                out.replyText = "黑纸挡掉了上半块凸透镜，蜡烛上半截的光全没了，光屏上的像肯定缺一半！你能用光路透视反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"lens_lower_rays", "pulse_orange", hiDuration});
                out.quickChips = {"下半镜片仍能汇聚完整光线", "像完整但亮度变暗了", "看光屏实景证明"};
                break;
            case MisconceptionTag::M_PHASE_TEMP_RISE:
                out.replyText = "酒精灯一直给冰水混合物加热，吸了这么多热，温度计示数肯定得一路往上升呀！你能用双能量条反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"lattice_potential_bar", "pulse_orange", hiDuration});
                out.quickChips = {"晶体熔化温度锁在熔点不动", "热量用来拆散规则晶格了", "看晶格势能条变化"};
                break;
            case MisconceptionTag::M_PHASE_BOIL_AT_100:
                out.replyText = "小试管里的水已经升到 100°C 达到沸点了，那它肯定会跟着外面的大烧杯一起沸腾！你能用温差反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"heat_flux_arrows", "pulse_orange", hiDuration});
                out.quickChips = {"内外温差为0无法继续吸热", "沸腾必须同时满足两条件", "用针筒抽气降压试试"};
                break;
            case MisconceptionTag::M_PHASE_WHITE_GAS:
                out.replyText = "水壶嘴上方冒出的浓浓白气，就是水沸腾汽化产生的白色水蒸气嘛！你能用放大镜反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"magnifier_zone_a", "pulse_blue", hiDuration});
                out.quickChips = {"壶嘴紧贴处透明看不见", "白气是遇冷液化的小水滴", "放大镜对比A/B两区"};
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
            case MisconceptionTag::M_PROP_DENSITY_FORMULA:
                out.replyText = "把均匀铜块切掉一半，质量少了一半，那密度肯定也跟着减半呀！你能用 m-V 图反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"mv_scatter_plot", "pulse_blue", hiDuration});
                out.quickChips = {"质量减半时体积也减半", "所有点都在同一斜线上"};
                break;
            case MisconceptionTag::M_FORCE_FRIC_SPEED:
                out.replyText = "木块拉得越快、测力计读数飙越高，说明滑动摩擦力肯定跟着变大了！你能看下方传感器反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"dual_friction_gauges", "pulse_orange", hiDuration});
                out.quickChips = {"压力和粗糙度没变", "多余拉力用来加速"};
                break;
            case MisconceptionTag::M_MOTION_FORCE_KEEP:
                out.replyText = "小车滑一段就停了，肯定是因为撤掉推力后没力维持运动！你能把 μ 调到 0 反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"surface_mu_selector", "pulse_blue", hiDuration});
                out.quickChips = {"μ=0 时速度不掉", "现实停下是阻力导致"};
                break;
            case MisconceptionTag::M_BUOY_DEPTH_INCREASE:
                out.replyText = "铁块沉得越深水压越大，所以浮力一定越来越大！你能用 F浮-h 曲线反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"fbuoy_h_chart", "pulse_orange", hiDuration});
                out.quickChips = {"浸没后曲线变成水平线", "上下表面压强差不变"};
                break;
            case MisconceptionTag::M_BUOY_STONE_BOAT:
                out.replyText = "船上石头扔进水池，石块还在水里占空间，所以水面一定不变或上升！你能对比两次 V排 反驳我吗？";
                out.highlights.push_back(UiHighlightDirective{"vdisp_bar_chart", "pulse_blue", hiDuration});
                out.quickChips = {"船载按等重排液更大", "沉底只排自身体积"};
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
                const std::string denser = (fB >= fA) ? ("通道 B（" + Fmt(fB, 0) + " Hz）") : ("通道 A（" + Fmt(fA, 0) + " Hz）");
                out.replyText = "盯住闪烁的蓝色波峰和橙色高度：当前 " + denser + " 频率更高、波峰更密，决定声音更尖的是波峰更密还是更高？";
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

        case MisconceptionTag::M_OPT_MIRROR_SIZE: {
            const auto* ch2 = std::get_if<OpticsPhenomenaState>(&input.snapshot.domainState);
            const double hImg = (ch2 != nullptr) ? ch2->imageHeightCm : 160.0;
            const double uCm = (ch2 != nullptr) ? ch2->uCm : 240.0;
            const double alpha = (ch2 != nullptr) ? ch2->visualAngleDeg : 18.9;

            if (isStuck) {
                out.replyText = "看闪烁的俯视标尺和侧视视角锥：物距 " + Fmt(uCm, 0) + " cm 时像高仍是 " +
                                Fmt(hImg, 0) + " cm，真正变小的是像的实际身高，还是进入人眼的视角夹角（" + Fmt(alpha, 1) + "°）？";
                out.highlights.push_back(UiHighlightDirective{"mirror_ruler_height", "pulse_blue", hiDuration});
                out.highlights.push_back(UiHighlightDirective{"eye_visual_angle_cone", "pulse_orange", hiDuration});
                out.quickChips = {"人眼视角夹角变小了", "像的实际身高变小了"};
            } else if (target.tier == 1u) {
                out.replyText = "把人物拉远到 " + Fmt(uCm, 0) + " cm 后，看上方青碧色标尺：镜中像的身高读数（" +
                                Fmt(hImg, 0) + " cm）比原来变小了吗？";
                out.highlights.push_back(UiHighlightDirective{"mirror_ruler_height", "pulse_blue", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "拉远到 240 cm 标尺实测",
                    "{\"control_id\":\"mirror_u_cm\",\"event_type\":\"drag_end\",\"numeric_value\":240.0}",
                };
                out.quickChips = {"标尺读数没变", "看起来好像变小了", "查看侧视视角锥"};
                out.nextSocraticTier = 2u;
            } else if (target.tier == 2u) {
                out.replyText = "标尺像高一直是 " + Fmt(hImg, 0) + " cm 没变，为什么人眼觉得它变小了？看闪烁的橙色视角夹角（" +
                                Fmt(alpha, 1) + "°）怎么变了？";
                out.highlights.push_back(UiHighlightDirective{"eye_visual_angle_cone", "pulse_orange", hiDuration});
                out.quickChips = {"离远后视角张角变小了", "像距始终等于物距", "把光屏放像位置试试"};
                out.nextSocraticTier = 3u;
            } else {
                out.replyText = "把白纸光屏放到镜后像的位置，光屏上能接到像吗？用一句话总结像高与视角的关系。";
                out.highlights.push_back(UiHighlightDirective{"virtual_screen_card", "pulse_blue", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "放置光屏验证虚像",
                    "{\"control_id\":\"virtual_screen_card\",\"event_type\":\"toggle\",\"string_value\":\"on\"}",
                };
                out.quickChips = {"像高始终等大，只是视角变小", "虚像无法呈现在光屏上", "进入变式验收"};
                out.nextSocraticTier = 3u;
            }
            break;
        }

        case MisconceptionTag::M_OPT_REFLECT_ANGLE: {
            const auto* ch2 = std::get_if<OpticsPhenomenaState>(&input.snapshot.domainState);
            const double surfDeg = (ch2 != nullptr) ? ch2->surfaceAngleDeg : 30.0;
            const double incDeg = (ch2 != nullptr) ? ch2->incidentAngleDeg : 60.0;
            const double rotDeg = (ch2 != nullptr) ? ch2->mirrorRotationDeg : 0.0;

            if (isStuck) {
                out.replyText = "盯住量角器闪烁的 0° 法线：激光与镜面夹角 " + Fmt(surfDeg, 0) +
                                "° 时，它与法线的夹角（入射角）是 " + Fmt(incDeg, 0) + "°" +
                                (std::fabs(surfDeg - 45.0) > 1.0 ? (" 还是 " + Fmt(surfDeg, 0) + "°？") : "（与镜面互余，此时恰好相等）？");
                out.highlights.push_back(UiHighlightDirective{"normal_zero_axis", "pulse_blue", hiDuration});
                out.highlights.push_back(UiHighlightDirective{"incident_angle_arc", "pulse_orange", hiDuration});
                out.quickChips = {"与法线夹角（互余角）", "与镜面夹角"};
            } else if (target.tier == 1u) {
                out.replyText = "盯住钴蓝色 0° 基准线（法线）：激光与镜面成 " + Fmt(surfDeg, 0) +
                                "° 夹角时，量角器上入射光线与法线的夹角读数是多少度？";
                out.highlights.push_back(UiHighlightDirective{"normal_zero_axis", "pulse_blue", hiDuration});
                out.quickChips = {"入射角是与法线的夹角", "入射角与镜面角之和为90度", "转动平面镜试试"};
                out.nextSocraticTier = 2u;
            } else if (target.tier == 2u) {
                out.replyText = "保持入射激光不动，把平面镜转过 10°（当前镜转 " + Fmt(rotDeg, 0) +
                                "°）：垂直于镜面的法线跟着转了多少度？入射角和反射光线各偏转了多少？";
                out.highlights.push_back(UiHighlightDirective{"mirror_rotate_knob", "pulse_orange", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "一键旋转平面镜 10°",
                    "{\"control_id\":\"mirror_rotate_knob\",\"event_type\":\"drag_end\",\"numeric_value\":10.0}",
                };
                out.quickChips = {"法线转10度，反射光转20度", "入射角增大了10度", "我来试试折纸光屏"};
                out.nextSocraticTier = 3u;
            } else {
                out.replyText = "实验中是先有入射角才有反射角，所以该怎么准确表述两角相等的因果关系？";
                out.highlights.push_back(UiHighlightDirective{"reflected_angle_arc", "pulse_orange", hiDuration});
                out.quickChips = {"反射角等于入射角", "法线垂直镜面是0度基准", "进入变式验收"};
                out.nextSocraticTier = 3u;
            }
            break;
        }

        case MisconceptionTag::M_OPT_SHADOW_IMAGE: {
            const auto* ch2 = std::get_if<OpticsPhenomenaState>(&input.snapshot.domainState);
            const double apMm = (ch2 != nullptr) ? ch2->apertureMm : 2.0;

            if (isStuck) {
                out.replyText = "当前孔径 " + Fmt(apMm, 0) + " mm：把小孔在圆形、三角形、方形之间切换时，孔够小的时候像的形状跟小孔一致还是跟烛焰一致？";
                out.highlights.push_back(UiHighlightDirective{"aperture_shape_selector", "pulse_blue", hiDuration});
                out.quickChips = {"跟烛焰（光源）形状一致", "跟小孔形状一致"};
            } else if (target.tier == 1u) {
                out.replyText = "孔径为 " + Fmt(apMm, 0) + " mm 时，把小孔从圆形切成三角形，光屏上的倒立烛焰像变成三角形了吗？";
                out.highlights.push_back(UiHighlightDirective{"aperture_shape_selector", "pulse_blue", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "切为三角形小孔观察",
                    "{\"control_id\":\"aperture_shape_selector\",\"event_type\":\"toggle\",\"string_value\":\"triangle\"}",
                };
                out.quickChips = {"没有，仍是倒立烛焰像", "好像变模糊了", "把孔径拉大到40mm试试"};
                out.nextSocraticTier = 2u;
            } else if (target.tier == 2u) {
                out.replyText = "把孔径从 2 mm 拉大到 40 mm，再点开「影子对比」：哪一个是光线被挡住没照到的暗区，哪一个是光线穿过汇聚的亮像？";
                out.highlights.push_back(UiHighlightDirective{"pinhole_aperture_slider", "pulse_orange", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "一键拉大孔径至 40 mm",
                    "{\"control_id\":\"pinhole_aperture_slider\",\"event_type\":\"drag_end\",\"numeric_value\":40.0}",
                };
                out.quickChips = {"影子是暗区，小孔成亮像", "孔太大无数像叠加糊成孔形", "进入变式验收"};
                out.nextSocraticTier = 3u;
            } else {
                out.replyText = "保持蜡烛和光屏不动，把小孔板移近蜡烛（物距变小、像距变大），由相似三角形比例判断倒立像会变大还是变小？";
                out.highlights.push_back(UiHighlightDirective{"ray_cone_overlay", "pulse_blue", hiDuration});
                out.quickChips = {"像会变大（像距/物距变大）", "与小孔形状无关", "进入变式验收"};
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

        case MisconceptionTag::M_PHASE_TEMP_RISE: {
            const auto* th = std::get_if<ThermalState>(&input.snapshot.domainState);
            const double tempC = (th != nullptr) ? th->tempC : 0.0;
            const double latticePct = (th != nullptr) ? (th->latticePotentialRatio * 100.0) : 50.0;

            if (isStuck) {
                out.replyText = "盯住闪烁的蓝色动能条与橙色晶格条：现在温度锁在 " + Fmt(tempC, 1) +
                                "°C（晶格拆解 " + Fmt(latticePct, 0) + "%），吸收的热量是用来升温还是拆散晶格？";
                out.highlights.push_back(UiHighlightDirective{"kinetic_energy_bar", "pulse_blue", hiDuration});
                out.highlights.push_back(UiHighlightDirective{"lattice_potential_bar", "pulse_orange", hiDuration});
                out.quickChips = {"用来拆散规则晶格结构", "用来不断升高温度"};
            } else if (target.tier == 1u) {
                out.replyText = "进入 BC 熔化平台后，酒精灯还在持续供热，但温度计示数停在 " + Fmt(tempC, 1) +
                                "°C——蓝色分子动能条有上升吗？";
                out.highlights.push_back(UiHighlightDirective{"tt_plateau_band", "pulse_orange", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "推进至 BC 熔化平台观察",
                    "{\"control_id\":\"advance_time_s\",\"event_type\":\"drag_end\",\"numeric_value\":60.0}",
                };
                out.quickChips = {"温度和动能条都没上升", "热量跑去拆散晶格了", "熄灭酒精灯试试"};
                out.nextSocraticTier = 2u;
            } else if (target.tier == 2u) {
                out.replyText = "看微观镜下方的橙色晶格势能条（已拆解 " + Fmt(latticePct, 0) +
                                "%）：晶体吸热却不升温，这些能量究竟转化成了什么？";
                out.highlights.push_back(UiHighlightDirective{"lattice_potential_bar", "pulse_orange", hiDuration});
                out.quickChips = {"用于破坏规则晶格转化为势能", "熄火后熔化立刻停止", "切到石蜡对比曲线"};
                out.nextSocraticTier = 3u;
            } else {
                out.replyText = "把物质切换到非晶体「石蜡」重新加热，对比 T-t 曲线：为什么石蜡没有出现水平平台？";
                out.highlights.push_back(UiHighlightDirective{"substance_selector", "pulse_blue", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "一键切换石蜡对比曲线",
                    "{\"control_id\":\"set_substance\",\"event_type\":\"toggle\",\"string_value\":\"paraffin\"}",
                };
                out.quickChips = {"晶体有固定熔点平台，非晶体没有", "温度不变但仍持续吸热", "进入变式验收"};
                out.nextSocraticTier = 3u;
            }
            break;
        }

        case MisconceptionTag::M_PHASE_BOIL_AT_100: {
            const auto* th = std::get_if<ThermalState>(&input.snapshot.domainState);
            const double innerC = (th != nullptr) ? th->innerTempC : 100.0;
            const double deltaT = (th != nullptr) ? th->deltaTC : 0.0;
            const double pKpa = (th != nullptr) ? th->pressureKpa : 101.3;

            if (isStuck) {
                out.replyText = "看闪烁的热流箭头：小试管水温 " + Fmt(innerC, 1) + "°C，与外杯温差 ΔT = " +
                                Fmt(deltaT, 1) + "°C，没有温差还能继续吸热沸腾吗？";
                out.highlights.push_back(UiHighlightDirective{"heat_flux_arrows", "pulse_orange", hiDuration});
                out.quickChips = {"不能继续吸热，不会沸腾", "到了100度就会沸腾"};
            } else if (target.tier == 1u) {
                out.replyText = "小试管里水温已经到了 " + Fmt(innerC, 1) + "°C，但看管壁两侧闪烁的热流箭头（温差 ΔT = " +
                                Fmt(deltaT, 1) + "°C），还有热量传进小试管吗？";
                out.highlights.push_back(UiHighlightDirective{"heat_flux_arrows", "pulse_orange", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "透视 ΔT=0 热流归零",
                    "{\"control_id\":\"inspect_heat_flux\",\"event_type\":\"toggle\",\"string_value\":\"on\"}",
                };
                out.quickChips = {"温差为0，热流归零", "无法继续吸热所以不沸腾", "用针筒抽气降压试试"};
                out.nextSocraticTier = 2u;
            } else if (target.tier == 2u) {
                out.replyText = "当前管内气压 " + Fmt(pKpa, 1) + " kPa。如果用针筒向外抽气把气压降到 58 kPa，小试管里的沸点和温差会发生什么变化？";
                out.highlights.push_back(UiHighlightDirective{"pressure_syringe_slider", "pulse_blue", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "一键抽气降至 58 kPa 复沸",
                    "{\"control_id\":\"set_pressure_kpa\",\"event_type\":\"drag_end\",\"numeric_value\":58.0}",
                };
                out.quickChips = {"降压降低沸点恢复温差", "沸腾需达沸点且继续吸热", "进入变式验收"};
                out.nextSocraticTier = 3u;
            } else {
                out.replyText = "用一句话总结液体沸腾必须同时满足哪两个条件，为什么同温套杯里小试管不能沸腾？";
                out.highlights.push_back(UiHighlightDirective{"inner_thermometer", "pulse_orange", hiDuration});
                out.quickChips = {"达沸点且继续吸热，温差为0不能沸腾", "降压可降低沸点恢复吸热", "进入变式验收"};
                out.nextSocraticTier = 3u;
            }
            break;
        }

        case MisconceptionTag::M_PHASE_WHITE_GAS: {
            if (isStuck) {
                out.replyText = "对比放大镜 A 区（壶嘴透明空隙）和 B 区（3 cm 上方白雾）：肉眼可见的“白气”究竟是水蒸气还是液化小水滴？";
                out.highlights.push_back(UiHighlightDirective{"magnifier_zone_a", "pulse_blue", hiDuration});
                out.highlights.push_back(UiHighlightDirective{"magnifier_zone_b", "pulse_orange", hiDuration});
                out.quickChips = {"遇冷液化形成的小水滴", "汽化产生的白色水蒸气"};
            } else if (target.tier == 1u) {
                out.replyText = "盯住紧贴壶嘴的 A 区空白段：如果水蒸气真是白色的，为什么壶嘴口温度最高的那一段反而完全透明看不见？";
                out.highlights.push_back(UiHighlightDirective{"magnifier_zone_a", "pulse_blue", hiDuration});
                out.quickChips = {"水蒸气无色透明看不见", "切到B区看小水滴", "我再放大看看"};
                out.nextSocraticTier = 2u;
            } else if (target.tier == 2u) {
                out.replyText = "把放大镜移到上方 B 区白雾处：高温水蒸气碰到冷空气后聚成了什么状态？这是汽化还是液化？";
                out.highlights.push_back(UiHighlightDirective{"magnifier_zone_b", "pulse_orange", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "移动放大镜透视 B 区小水滴",
                    "{\"control_id\":\"magnifier_zone\",\"event_type\":\"toggle\",\"string_value\":\"zone_b_cloud\"}",
                };
                out.quickChips = {"遇冷放热液化成小水滴", "热白气向上飘", "切到冰棍场景对比"};
                out.nextSocraticTier = 3u;
            } else {
                out.replyText = "切换到「冰棍周围」场景：为什么冰棍冒的白气往下沉？这些水蒸气原本来自冰棍内部还是周围空气？";
                out.highlights.push_back(UiHighlightDirective{"scene_selector", "pulse_blue", hiDuration});
                out.presetAction = SuggestedPresetAction{
                    true,
                    "一键切换冰棍场景对比",
                    "{\"control_id\":\"set_white_gas_scene\",\"event_type\":\"toggle\",\"string_value\":\"popsicle\"}",
                };
                out.quickChips = {"来自周围热空气遇冷液化", "水蒸气看不见，白气是小水滴", "进入变式验收"};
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
                out.replyText = "看当前读数：小车位置 s = " + Fmt(sM, 1) + " m、速度 v = " + Fmt(vMs, 1) +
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

void LocalRuleTutorProvider::Cancel(std::uint64_t /*requestId*/) noexcept {
    state_ = AiTutorState::Idle;
}

} // namespace enjoyclass
