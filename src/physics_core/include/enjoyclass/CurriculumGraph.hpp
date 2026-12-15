#pragma once

#include <array>
#include <cstdint>
#include <string_view>

#include "enjoyclass/MisconceptionEngine.hpp"

namespace enjoyclass {

struct CurriculumLinkDescriptor {
    MisconceptionTag tag;
    std::uint8_t chapter;
    std::string_view conceptId;
    std::string_view stdCode;
    std::string_view mathLinkId;
    std::string_view mathProbeCue;
};

// Zero-allocation, /GR- safe compile-time lookup table bridging MisconceptionEngine
// to curriculum concepts and cross-disciplinary math prerequisites (Grade 8 Fall).
class CurriculumGraph final {
public:
    static constexpr std::size_t kTagCount = MisconceptionEngine::kTagCount;

    [[nodiscard]] static constexpr const CurriculumLinkDescriptor& ForTag(MisconceptionTag tag) noexcept {
        const auto idx = static_cast<std::size_t>(tag);
        return kLinks[idx < kTagCount ? idx : 0u];
    }

    [[nodiscard]] static constexpr bool HasMathLink(MisconceptionTag tag) noexcept {
        return !ForTag(tag).mathLinkId.empty();
    }

private:
    static constexpr std::array<CurriculumLinkDescriptor, kTagCount> kLinks = {{
        {
            MisconceptionTag::M_SOUND_PITCH_LOUDNESS,
            1u,
            "phy_sound_pitch_loudness",
            "MOE2022:2.3.1",
            "math_wave_axes",
            "横轴表示时间，纵轴表示瞬时信号。比较等时窗内的周期数和偏离平衡位置的最大值。",
        },
        {
            MisconceptionTag::M_SOUND_SPEED_LOUDNESS,
            1u,
            "phy_sound_propagation",
            "MOE2022:2.3.1",
            "math_ratio_svt",
            "用 v = s/t 检查：两列波走过相同 340 m 用时相等，说明声速与振幅无关。",
        },
        {
            MisconceptionTag::M_SOUND_STOP_VIBRATION,
            1u,
            "phy_sound_propagation",
            "MOE2022:2.3.1",
            "",
            "",
        },
        {
            MisconceptionTag::M_OPT_MIRROR_SIZE,
            2u,
            "phy_opt_plane_mirror",
            "MOE2022:2.3.3",
            "math_symmetry_visual_angle",
            "区分轴对称成像的几何高度(像高=物高)与人眼视角夹角(近大远小)。",
        },
        {
            MisconceptionTag::M_OPT_REFLECT_ANGLE,
            2u,
            "phy_opt_reflection",
            "MOE2022:2.3.3",
            "math_complementary_angle",
            "法线垂直于镜面，入射角与光线-镜面夹角互余(之和为 90 度)。",
        },
        {
            MisconceptionTag::M_OPT_SHADOW_IMAGE,
            2u,
            "phy_opt_rectilinear",
            "MOE2022:2.3.2",
            "math_similar_triangle",
            "小孔成像中物距与像距构成相似三角形，像的大小随像距成正比变化。",
        },
        {
            MisconceptionTag::M_LENS_HALF_BLOCK,
            3u,
            "phy_lens_imaging",
            "MOE2022:2.3.5",
            "math_ray_bundle",
            "每一点发出的无数条光线构成光束，遮挡上半部仅减少总光通量而交点不变。",
        },
        {
            MisconceptionTag::M_LENS_VIRTUAL_UNSEEN,
            3u,
            "phy_lens_imaging",
            "MOE2022:2.3.5",
            "math_interval_reverse_ray",
            "关注 u < f 区间条件及两条发散射线的反向延长线交点。",
        },
        {
            MisconceptionTag::M_OPT_REFRACT_ALWAYS_NORMAL,
            3u,
            "phy_opt_refraction",
            "MOE2022:2.3.4",
            "math_angle_inequality",
            "比较法线两侧角的大小关系：空气中的角度始终大于水或玻璃中的角度。",
        },
        {
            MisconceptionTag::M_PHASE_WHITE_GAS,
            4u,
            "phy_phase_vapor_condense",
            "MOE2022:1.1.2",
            "",
            "",
        },
        {
            MisconceptionTag::M_PHASE_TEMP_RISE,
            4u,
            "phy_phase_melting",
            "MOE2022:1.1.2",
            "math_piecewise_plateau",
            "读取 T-t 分段函数图像：水平平台段表示随时间 t 推进，函数值 T 保持恒定。",
        },
        {
            MisconceptionTag::M_PHASE_BOIL_AT_100,
            4u,
            "phy_phase_boiling",
            "MOE2022:1.1.2",
            "math_temp_diff_zero",
            "判断热传递判据 ΔT = T外 - T内 = 0，温差为零时净热流归零。",
        },
        {
            MisconceptionTag::M_MOTION_AVG_SPEED,
            5u,
            "phy_motion_avg_speed",
            "MOE2022:2.2.3",
            "math_weighted_ratio",
            "两段路程相等但用时不相等时，平均速度是总路程除以总时间，不能算术平均。",
        },
        {
            MisconceptionTag::M_MOTION_GRAPH_CONFUSE,
            5u,
            "phy_motion_st_vt_graph",
            "MOE2022:2.2.3",
            "math_coord_slope",
            "先读纵轴物理量(s 或 v)，再判斜率(s-t 斜率是速度，v-t 水平线表示匀速)。",
        },
        {
            MisconceptionTag::M_OPT_COLOR_DISPERSION,
            2u,
            "phy_opt_dispersion",
            "MOE2022:2.3.6",
            "math_rgb_set_filter",
            "不透明物体只反射与其颜色匹配的色光；用纯蓝光照射只反射红光的物体时，反射光交集为空(呈黑色)。",
        },
    }};
};

} // namespace enjoyclass
