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
        {
            MisconceptionTag::M_PROP_MASS_INVARIANT,
            6u,
            "phy_prop_mass",
            "MOE2022:1.2.1",
            "math_mass_unit_scale",
            "1 kg = 1000 g；形状、物态或空间位置变化不改变物体所含物质的多少。",
        },
        {
            MisconceptionTag::M_PROP_DENSITY_FORMULA,
            6u,
            "phy_prop_density",
            "MOE2022:1.2.3",
            "math_linear_slope_density",
            "同一物质 m-V 图线过原点，斜率 k = m/V = ρ 保持恒定。",
        },
        {
            MisconceptionTag::M_PROP_DENSITY_ERROR,
            6u,
            "phy_prop_density_app",
            "MOE2022:4.1.3",
            "math_fraction_error_dir",
            "在 ρ = m/V 中，分子 m 偏大导致商偏大，分母 V 偏大导致商偏小。",
        },
        {
            MisconceptionTag::M_FORCE_GRAVITY_PERP,
            7u,
            "phy_force_gravity",
            "MOE2022:2.2.3",
            "math_vector_angle_decomp",
            "重力始终竖直向下，与斜面法向之间的夹角等于斜面倾角 θ。",
        },
        {
            MisconceptionTag::M_FORCE_FRIC_RESIST,
            7u,
            "phy_force_friction",
            "MOE2022:2.2.3",
            "math_piecewise_friction",
            "摩擦力方向与相对运动或趋势方向相反，蹬地时静摩擦力可作为前进动力。",
        },
        {
            MisconceptionTag::M_FORCE_FRIC_SPEED,
            7u,
            "phy_force_friction",
            "MOE2022:4.2.1",
            "math_piecewise_friction",
            "滑动后摩擦力锁定为 f = μN，不再随拉动速度或外拉力飙升。",
        },
        {
            MisconceptionTag::M_MOTION_FORCE_KEEP,
            8u,
            "phy_dyn_newton1",
            "MOE2022:2.2.4",
            "math_limit_extrapolation",
            "μ 趋近 0 时减速度斜率趋近 0，外推得无外力时保持匀速直线运动。",
        },
        {
            MisconceptionTag::M_MOTION_INERTIA_FORCE,
            8u,
            "phy_dyn_inertia",
            "MOE2022:2.2.4",
            "math_accel_inverse_mass",
            "相同制动力下 |a| = F/m 与质量成反比而与初速度无关，惯性不是力。",
        },
        {
            MisconceptionTag::M_FORCE_BALANCE_PAIR,
            8u,
            "phy_dyn_balance",
            "MOE2022:2.2.5",
            "math_net_force_zero",
            "先判作用对象：平衡力同体，相互作用力异体且同步消失。",
        },
        {
            MisconceptionTag::M_PRES_FORCE_EQUALS_G,
            9u,
            "phy_pres_solid",
            "MOE2022:2.2.7",
            "math_pressure_ratio",
            "斜面压力 F = G cosθ，手按压力 F = G ± F外，压强 p = F/S。",
        },
        {
            MisconceptionTag::M_PRES_SHAPE_WEIGHT,
            9u,
            "phy_pres_liquid",
            "MOE2022:2.2.8",
            "math_hydrostatic_linear",
            "p = ρgh 只与密度和竖直深度有关，与容器形状及液体总重无关。",
        },
        {
            MisconceptionTag::M_PRES_ATMOS_SUCK,
            9u,
            "phy_pres_gas",
            "MOE2022:2.2.8",
            "math_pressure_diff_balance",
            "只有存在 Δp = p外 - p内 > 0 时，外界大气压才会将液柱或吸盘压住/压入。",
        },
        {
            MisconceptionTag::M_BUOY_DEPTH_INCREASE,
            9u,
            "phy_buoy_archimedes",
            "MOE2022:2.2.9",
            "math_buoyancy_piecewise",
            "h ≥ H 完全浸没后 V排 恒定，F浮-h 曲线进入水平平台段。",
        },
        {
            MisconceptionTag::M_BUOY_FLOAT_BIGGER,
            9u,
            "phy_buoy_sink_float",
            "MOE2022:2.2.9",
            "math_equivalent_volume",
            "比较浮力大小应看 ρ液 与 V排，而非物体的浮沉状态。",
        },
        {
            MisconceptionTag::M_BUOY_STONE_BOAT,
            9u,
            "phy_buoy_sink_float",
            "MOE2022:2.2.9",
            "math_equivalent_volume",
            "石块 ρ石 > ρ液，船载排液 m/ρ液 大于沉底排液 m/ρ石，液面下降。",
        },
        {
            MisconceptionTag::M_ATOM_FRIC_CREATE,
            10u,
            "phy_atom_electrostatic",
            "MOE2022:2.4.1",
            "math_charge_conservation",
            "摩擦仅发生电子转移，总质子数与总电子数代数和恒定。",
        },
        {
            MisconceptionTag::M_ATOM_DUST_MOLECULE,
            10u,
            "phy_atom_molecule",
            "MOE2022:1.3.1",
            "math_scientific_notation",
            "灰尘 (~10⁻⁵ m) 比水分子 (~10⁻¹⁰ m) 大约 10⁵ 倍。",
        },
        {
            MisconceptionTag::M_ATOM_ATTRACT_OPPOSITE,
            10u,
            "phy_atom_electrostatic",
            "MOE2022:2.4.1",
            "math_charge_conservation",
            "带电体靠近电中性轻小物体时，静电感应使近端聚异种电荷并产生净引力。",
        },
    }};
};

} // namespace enjoyclass
