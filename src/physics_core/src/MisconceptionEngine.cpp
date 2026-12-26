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
    {
        MisconceptionTag::M_PROP_MASS_INVARIANT,
        6u,
        "M_PROP_MASS_INVARIANT",
        "mass_invariant_state_and_moon",
        "把泥团捏扁、把冰化成水，天平上的读数变化了吗？",
        "切换到月球环境后，天平读数和弹簧测力计读数哪一个变了？",
        "用一句话区分“物体所含物质的多少”和“地球对物体的吸引”。",
    },
    {
        MisconceptionTag::M_PROP_DENSITY_FORMULA,
        6u,
        "M_PROP_DENSITY_FORMULA",
        "density_cut_slope_constant",
        "质量减半时体积同时怎么变了？所有点在 m-V 图上的斜率变了吗？",
        "再切一次变成 1/4 块，新点是否仍落在同一条过原点的直线上？",
        "对比固液体切半与钢瓶内气体用去一半，体积各自有没有跟着变？",
    },
    {
        MisconceptionTag::M_PROP_DENSITY_ERROR,
        6u,
        "M_PROP_DENSITY_ERROR",
        "density_water_film_compared",
        "捞出石块表面挂着水膜会让质量偏大还是偏小？分子变大，算出的密度呢？",
        "对比标准顺序（先称后排）与颠倒顺序（先排后称），哪一个读数发生了偏移？",
        "如果石块上有气泡导致测得体积偏大，分式 m/V 会向哪边偏？",
    },
    {
        MisconceptionTag::M_FORCE_GRAVITY_PERP,
        7u,
        "M_FORCE_GRAVITY_PERP",
        "slope_gravity_plumbline_check",
        "斜面翘起来了，铅垂线的方向跟着歪了吗？",
        "对比竖直铅垂线与垂直于斜面的法向虚线，它们之间的夹角等于多少度？",
        "为什么建筑工人用重锤线砌墙，而不是垂直于坡面挂线？",
    },
    {
        MisconceptionTag::M_FORCE_FRIC_RESIST,
        7u,
        "M_FORCE_FRIC_RESIST",
        "walk_push_static_friction_seen",
        "关掉摩擦变成绝对光滑的冰面，人还能往前走吗？推人前进的力是谁给的？",
        "慢放正常走路蹬地瞬间，鞋底相对地面向哪边滑？地面给鞋底的静摩擦力指向哪边？",
        "摩擦力方向到底与“运动方向”相反，还是与“相对运动或趋势方向”相反？",
    },
    {
        MisconceptionTag::M_FORCE_FRIC_SPEED,
        7u,
        "M_FORCE_FRIC_SPEED",
        "friction_accel_sensor_constant",
        "加速拉动木块时测力计示数飙升了，下方接触面真实摩擦力传感器跟着变大了吗？",
        "对比加速前后压力与粗糙度有没有变？多出来的那部分拉力用来干什么了？",
        "比较静止未拉动时的静摩擦与滑动后的动摩擦，什么情况下 f 等于拉力？",
    },
    {
        MisconceptionTag::M_MOTION_FORCE_KEEP,
        8u,
        "M_MOTION_FORCE_KEEP",
        "galileo_zero_mu_glide_observed",
        "把摩擦因数调成 0 后撤掉推力，小车速度掉了吗？",
        "对比毛巾、棉布和光滑轨道，阻力越小时滑行距离和减速快慢怎么变？",
        "现实中小车最终停下来，是因为“没有力了”还是受到了什么力？",
    },
    {
        MisconceptionTag::M_MOTION_INERTIA_FORCE,
        8u,
        "M_MOTION_INERTIA_FORCE",
        "inertia_same_brake_mass_compared",
        "如果急刹车时存在“惯性力”，能找出它的施力物体是谁吗？",
        "相同制动力下，把初速度翻倍和把质量翻倍，哪一个改变了减速度大小？",
        "用“物体保持原有运动状态的性质”解释急刹车前倾和追尾后仰。",
    },
    {
        MisconceptionTag::M_FORCE_BALANCE_PAIR,
        8u,
        "M_FORCE_BALANCE_PAIR",
        "balance_vs_pair_table_removed",
        "重力和支持力这两个力作用在同一个物体还是两个物体上？",
        "撤掉桌子后，书的重力会跟着支持力一起消失吗？",
        "用作用对象个数和是否同步消失区分二力平衡与相互作用力。",
    },
    {
        MisconceptionTag::M_PRES_FORCE_EQUALS_G,
        9u,
        "M_PRES_FORCE_EQUALS_G",
        "solid_pressure_normal_vs_weight",
        "木块斜靠在斜面上或用手往下按时，支持面受到的压力还正好等于重力吗？",
        "把图钉水平按在墙上，墙面压力是由重力还是手指推力决定的？",
        "只有满足什么条件，水平面上的压力大小才等于物体重力？",
    },
    {
        MisconceptionTag::M_PRES_SHAPE_WEIGHT,
        9u,
        "M_PRES_SHAPE_WEIGHT",
        "liquid_vessels_equal_depth_checked",
        "三个异形容器水重差好几倍，相同深度处底部微压计读数为什么一模一样？",
        "只改探头深度或液体密度，U 形管液面差怎么变？",
        "液体压强公式 p = ρgh 中包含“液体总重量”吗？",
    },
    {
        MisconceptionTag::M_PRES_ATMOS_SUCK,
        9u,
        "M_PRES_ATMOS_SUCK",
        "atmos_suction_pressure_diff",
        "如果把杯口完全密封不让空气进去，再用力吸吸管，水还容易上来吗？",
        "降低吸盘内气压后，外部气压箭头与内部气压箭头哪一个更长？",
        "用内外压强差 Δp 描述吸管喝水和吸盘挂墙的受力过程。",
    },
    {
        MisconceptionTag::M_BUOY_DEPTH_INCREASE,
        9u,
        "M_BUOY_DEPTH_INCREASE",
        "buoyancy_submerged_plateau_checked",
        "浸没后再继续下沉，下表面水压增大时上表面水压变不变？压力差变了吗？",
        "对比 F浮-h 曲线浸没前后的斜率，哪一段排开体积 V排 不再增大？",
        "核对溢水杯读数：浮力大小与液体密度和什么体积有关？",
    },
    {
        MisconceptionTag::M_BUOY_FLOAT_BIGGER,
        9u,
        "M_BUOY_FLOAT_BIGGER",
        "float_vs_sink_vdisp_compared",
        "铁块沉底、木塞漂着，看右侧排开水量柱状图，浮力大小看状态还是看 V排？",
        "铁块沉底是因为浮力极小，还是因为它的重力大于浮力？",
        "轮船从河水驶入海水时始终漂浮，浮力和吃水深度分别怎么变？",
    },
    {
        MisconceptionTag::M_BUOY_STONE_BOAT,
        9u,
        "M_BUOY_STONE_BOAT",
        "stone_boat_water_level_dropped",
        "石头在船上排开的水重等于石头重，沉底只排开自身体积，哪一次体积大？",
        "对比船载排液 2.0 L 与沉底排液 0.8 L，水池液面应该上升还是下降？",
        "如果把船上的石头换成漂浮木块扔进水里，水面会怎么变？",
    },
    {
        MisconceptionTag::M_ATOM_FRIC_CREATE,
        10u,
        "M_ATOM_FRIC_CREATE",
        "electron_transfer_ledger_checked",
        "看计数器：总电子数变了吗？玻璃棒带正电是多出了质子还是丢了电子？",
        "摩擦 10 次后丝绸多出的电子数和玻璃棒丢失的电子数相等吗？",
        "解释摩擦起电过程中电荷守恒的本质。",
    },
    {
        MisconceptionTag::M_ATOM_DUST_MOLECULE,
        10u,
        "M_ATOM_DUST_MOLECULE",
        "dust_molecule_scale_and_still_air",
        "灰尘和单个分子大小差多少个零？关掉气流让空气静止，灰尘会掉下来吗？",
        "在六级尺规滑块上对比灰尘 (10⁻⁵ m) 与水分子 (10⁻¹⁰ m)。",
        "举出一个真正反映分子无规则热运动的例子。",
    },
    {
        MisconceptionTag::M_ATOM_ATTRACT_OPPOSITE,
        10u,
        "M_ATOM_ATTRACT_OPPOSITE",
        "induction_paper_polarization_seen",
        "纸屑原本电中性，为什么正电棒一靠近仍被吸过来？近端聚集了什么电荷？",
        "近端异种电荷距离更近、远端同种电荷更远，合作用力是吸引还是排斥？",
        "两个轻小物体相斥与相吸，哪一种能确定它们都带电？",
    },
}};

struct PredictionRule {
    std::string_view predictionId;
    MisconceptionTag tag;
};

constexpr std::array<PredictionRule, 34> kPredictionRules = {{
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
    {"pred_mass_changes_moon_shape", MisconceptionTag::M_PROP_MASS_INVARIANT},
    {"pred_density_cut_halved", MisconceptionTag::M_PROP_DENSITY_FORMULA},
    {"pred_density_dip_first_smaller", MisconceptionTag::M_PROP_DENSITY_ERROR},
    {"pred_gravity_perp_slope", MisconceptionTag::M_FORCE_GRAVITY_PERP},
    {"pred_friction_always_resist", MisconceptionTag::M_FORCE_FRIC_RESIST},
    {"pred_friction_faster_bigger", MisconceptionTag::M_FORCE_FRIC_SPEED},
    {"pred_motion_needs_force", MisconceptionTag::M_MOTION_FORCE_KEEP},
    {"pred_inertia_is_force", MisconceptionTag::M_MOTION_INERTIA_FORCE},
    {"pred_balance_is_interaction", MisconceptionTag::M_FORCE_BALANCE_PAIR},
    {"pred_pressure_always_equals_g", MisconceptionTag::M_PRES_FORCE_EQUALS_G},
    {"pred_liquid_more_water_higher_p", MisconceptionTag::M_PRES_SHAPE_WEIGHT},
    {"pred_atmos_straw_suck_force", MisconceptionTag::M_PRES_ATMOS_SUCK},
    {"pred_buoy_deeper_bigger", MisconceptionTag::M_BUOY_DEPTH_INCREASE},
    {"pred_buoy_float_always_bigger", MisconceptionTag::M_BUOY_FLOAT_BIGGER},
    {"pred_stone_boat_level_up", MisconceptionTag::M_BUOY_STONE_BOAT},
    {"pred_friction_creates_charge", MisconceptionTag::M_ATOM_FRIC_CREATE},
    {"pred_dust_is_molecule", MisconceptionTag::M_ATOM_DUST_MOLECULE},
    {"pred_attract_must_both_charged", MisconceptionTag::M_ATOM_ATTRACT_OPPOSITE},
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
        // Grade 8 Spring (Ch6-Ch10) dialogue triggers
        if (!negated && Contains(utterance, "质量") &&
            (Contains(utterance, "月球") || Contains(utterance, "捏扁") || Contains(utterance, "化水")) &&
            (Contains(utterance, "变小") || Contains(utterance, "变大") || Contains(utterance, "变轻"))) {
            emit(MisconceptionTag::M_PROP_MASS_INVARIANT);
        }
        if (!negated && Contains(utterance, "密度") && Contains(utterance, "切") &&
            (Contains(utterance, "减半") || Contains(utterance, "变小"))) {
            emit(MisconceptionTag::M_PROP_DENSITY_FORMULA);
        }
        if (!negated && (Contains(utterance, "先排水") || Contains(utterance, "先测体积")) &&
            Contains(utterance, "偏小")) {
            emit(MisconceptionTag::M_PROP_DENSITY_ERROR);
        }
        if (!negated && Contains(utterance, "重力") && Contains(utterance, "垂直") && Contains(utterance, "斜面")) {
            emit(MisconceptionTag::M_FORCE_GRAVITY_PERP);
        }
        if (!negated && Contains(utterance, "摩擦力") &&
            (Contains(utterance, "一定是阻力") || Contains(utterance, "总是阻碍"))) {
            emit(MisconceptionTag::M_FORCE_FRIC_RESIST);
        }
        if (!negated && Contains(utterance, "摩擦力") &&
            (Contains(utterance, "拉得越快") || Contains(utterance, "速度越大"))) {
            emit(MisconceptionTag::M_FORCE_FRIC_SPEED);
        }
        if (!negated && (Contains(utterance, "有力才运动") || Contains(utterance, "撤力就停"))) {
            emit(MisconceptionTag::M_MOTION_FORCE_KEEP);
        }
        if (!negated && (Contains(utterance, "惯性力") ||
                         (Contains(utterance, "速度越大") && Contains(utterance, "惯性")))) {
            emit(MisconceptionTag::M_MOTION_INERTIA_FORCE);
        }
        if (!negated && Contains(utterance, "平衡力") && Contains(utterance, "相互作用力") &&
            Contains(utterance, "一样")) {
            emit(MisconceptionTag::M_FORCE_BALANCE_PAIR);
        }
        if (!negated && Contains(utterance, "压力") &&
            (Contains(utterance, "就是重力") || Contains(utterance, "一定等于重力"))) {
            emit(MisconceptionTag::M_PRES_FORCE_EQUALS_G);
        }
        if (!negated && Contains(utterance, "水越多") && Contains(utterance, "压强越大")) {
            emit(MisconceptionTag::M_PRES_SHAPE_WEIGHT);
        }
        if (!negated && (Contains(utterance, "吸管") || Contains(utterance, "吸盘")) &&
            Contains(utterance, "吸力")) {
            emit(MisconceptionTag::M_PRES_ATMOS_SUCK);
        }
        if (!negated && Contains(utterance, "越深") && Contains(utterance, "浮力越大")) {
            emit(MisconceptionTag::M_BUOY_DEPTH_INCREASE);
        }
        if (!negated && Contains(utterance, "漂浮") && Contains(utterance, "浮力一定大")) {
            emit(MisconceptionTag::M_BUOY_FLOAT_BIGGER);
        }
        if (!negated && Contains(utterance, "石头扔进水") &&
            (Contains(utterance, "水面上升") || Contains(utterance, "水面不变"))) {
            emit(MisconceptionTag::M_BUOY_STONE_BOAT);
        }
        if (!negated && Contains(utterance, "摩擦起电") && Contains(utterance, "创造")) {
            emit(MisconceptionTag::M_ATOM_FRIC_CREATE);
        }
        if (!negated && Contains(utterance, "灰尘") && Contains(utterance, "分子")) {
            emit(MisconceptionTag::M_ATOM_DUST_MOLECULE);
        }
        if (!negated && Contains(utterance, "相吸") && Contains(utterance, "一定带异种")) {
            emit(MisconceptionTag::M_ATOM_ATTRACT_OPPOSITE);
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
