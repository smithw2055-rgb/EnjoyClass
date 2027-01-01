module Aero.Physics.Kit;

// Isomorphic transfer quiz rotation bank covering all 18 Grade-8 Spring misconception tags.
// Mirrors packages/Aero.Physics.Kit/Resources/curriculum/transfer/ch6..ch10*.json.
public class SpringTransferCatalog
{
    public static TransferQuizItem NextSpringTransferItem(string tag, string excludeItemId)
    {
        TransferQuizItem bankItem = LabPresetsCatalog.NextTransferItemFromBank(tag, excludeItemId, 1);
        if (bankItem != null) { return bankItem; }
        if (tag == "M_PROP_MASS_INVARIANT")
        {
            if (excludeItemId == "tr_ch6_mass_inv_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch6_mass_inv_02", tag,
                    "将 1 kg 的冰块完全熔化成水（无蒸发损耗），它的质量与体积如何变化？",
                    "A. 质量变小，体积变大", "B. 质量不变（仍为 1 kg），体积变小", "C. 质量和体积都变小",
                    1, "math_mass_unit_scale", "物态变化不改变物质多少。", "质量仍为 1 kg，水密度大于冰故体积变小。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch6_mass_inv_01", tag,
                "一块 200 g 的橡皮泥捏成小船又带到太空站失重环境中，此时它的质量是多少？",
                "A. 200 g（质量不随形状和位置改变）", "B. 0 g（失重后没有质量）", "C. 约 100 g",
                0, "math_mass_unit_scale", "1 kg = 1000 g；质量是固有属性。", "质量不随形状、物态或空间位置改变。");
        }
        if (tag == "M_PROP_DENSITY_FORMULA")
        {
            if (excludeItemId == "tr_ch6_density_cut_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch6_density_cut_03", tag,
                    "一瓶氧气用去一半后，瓶内剩余氧气的密度如何变化？",
                    "A. 不变", "B. 变为原来 2 倍", "C. 变为原来一半（气体体积仍为钢瓶容积）",
                    2, "math_linear_slope_density", "对比固液体切半与气体容积不变。", "气体质量减半而体积不变，密度减半。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch6_density_cut_01", tag,
                "均匀铁棒密度为 7.9 g/cm³，均分为两段后每段铁棒的密度是多少？",
                "A. 3.95 g/cm³", "B. 7.9 g/cm³", "C. 15.8 g/cm³",
                1, "math_linear_slope_density", "m-V 图像斜率 k = m/V = ρ 恒定。", "质量与体积同时减半，密度不变。");
        }
        if (tag == "M_PROP_DENSITY_ERROR")
        {
            if (excludeItemId == "tr_ch6_density_err_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch6_density_err_02", tag,
                    "质量准确测出 54 g，但排水测体积时石块表面粘气泡使 V_测 偏大，算出密度会？",
                    "A. 偏大", "B. 不受影响", "C. 偏小（分母 V 偏大）",
                    2, "math_fraction_error_dir", "分子不变分母偏大时商偏小。", "气泡增大了读数 V，导致 ρ_测 偏小。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch6_density_err_01", tag,
                "先用排水法测体积再捞出挂水膜的石块直接称质量，算出的密度会怎样？",
                "A. 偏小", "B. 偏大（水膜使测得质量 m 偏大）", "C. 完全准确",
                1, "math_fraction_error_dir", "分子 m 偏大导致商 ρ=m/V 偏大。", "先排后称表面水膜使质量读数偏大。");
        }
        if (tag == "M_FORCE_GRAVITY_PERP")
        {
            if (excludeItemId == "tr_ch7_grav_perp_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch7_grav_perp_03", tag,
                    "把盛水杯子放在 20° 斜面上，水静止后自由水面与什么方向平行？",
                    "A. 平行于斜面", "B. 与竖直成 20°", "C. 平行于水平面（垂直重力方向）",
                    2, "math_vector_angle_decomp", "重力始终竖直向下。", "静止自由水面始终保持水平。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch7_grav_perp_01", tag,
                "一个木块静止在倾角 30° 斜面上，它受到的重力方向应该如何画？",
                "A. 垂直斜面向下", "B. 竖直向下（垂直水平面）", "C. 沿斜面向下",
                1, "math_vector_angle_decomp", "铅垂线方向与斜面法向夹角等于 θ。", "重力方向始终竖直向下。");
        }
        if (tag == "M_FORCE_FRIC_RESIST")
        {
            if (excludeItemId == "tr_ch7_fric_resist_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch7_fric_resist_02", tag,
                    "传送带上的箱子随带一起向右加速启动且无打滑，箱子所受静摩擦力方向？",
                    "A. 向右（充当加速动力）", "B. 向左", "C. 为零",
                    0, "math_piecewise_friction", "摩擦力阻碍相对运动趋势。", "相对向左滑趋势，静摩擦向右推箱子。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch7_fric_resist_01", tag,
                "人向前正常走路时，后脚鞋底蹬地瞬间受到地面的静摩擦力方向指向哪里？",
                "A. 向后", "B. 向前（阻碍鞋底向后滑趋势）", "C. 没有摩擦力",
                1, "math_piecewise_friction", "静摩擦力可以作为前进动力。", "地面给鞋底向前的静摩擦力推动前进。");
        }
        if (tag == "M_FORCE_FRIC_SPEED")
        {
            if (excludeItemId == "tr_ch7_fric_speed_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch7_fric_speed_02", tag,
                    "同一木块在同一水平木板先后以 0.2 与 0.8 m/s 匀速滑行，滑动摩擦力关系？",
                    "A. f2 = 4 f1", "B. f2 > f1", "C. f1 = f2",
                    2, "math_piecewise_friction", "滑动摩擦锁定为 f = μN。", "压力与粗糙度不变，与速度无关。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch7_fric_speed_01", tag,
                "木块匀速滑行拉力 4 N，改用 7 N 拉着加速前进时滑动摩擦力为多少？",
                "A. 7 N", "B. 4 N（压力和粗糙度未变）", "C. 5.5 N",
                1, "math_piecewise_friction", "多余的 3 N 产生加速，不改变滑动摩擦。", "滑动摩擦力仍为 4 N。");
        }
        if (tag == "M_FORCE_BALANCE_PAIR")
        {
            if (excludeItemId == "tr_ch8_balance_pair_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch8_balance_pair_03", tag,
                    "把水平桌面瞬间抽走，书本原本的重力和支持力会怎样变化？",
                    "A. 同时消失", "B. 重力消失支持力保留", "C. 支持力立刻消失，重力仍在",
                    2, "math_net_force_zero", "相互作用力同步生灭，平衡力不一定。", "地球引力不受桌面抽走影响。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch8_balance_pair_01", tag,
                "一本书静止放在水平桌面上，下列哪一对力属于平衡力？",
                "A. 书对桌面压力与支持力", "B. 书的重力和桌面对书的支持力", "C. 书的重力与对桌压力",
                1, "math_net_force_zero", "平衡力作用在同一物体上。", "重力与支持力同体等大反向共线。");
        }
        if (tag == "M_MOTION_FORCE_KEEP")
        {
            if (excludeItemId == "tr_ch8_force_keep_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch8_force_keep_02", tag,
                    "骑自行车停止蹬踏板后车最终停下，真正让车停下来的原因是什么？",
                    "A. 没力维持运动", "B. 惯性用完了", "C. 受到摩擦与空气阻力",
                    2, "math_limit_extrapolation", "力是改变运动状态的原因。", "阻力使车减速停止。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch8_force_keep_01", tag,
                "光滑冰面滑行的冰壶脱离手后，假如一切外力突然全部消失，它将？",
                "A. 立刻停止", "B. 保持脱离时速度匀速直线运动", "C. 慢慢减速停下",
                1, "math_limit_extrapolation", "μ→0 极限外推速度恒定。", "牛顿第一定律：无外力保持匀速直线运动。");
        }
        if (tag == "M_MOTION_INERTIA_FORCE")
        {
            if (excludeItemId == "tr_ch8_inertia_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch8_inertia_02", tag,
                    "相同制动力刹车：甲车 1000 kg、10 m/s；乙车 2000 kg、10 m/s，谁惯性更大？",
                    "A. 一样大", "B. 乙车更大（质量 2 倍）", "C. 甲车更大",
                    1, "math_accel_inverse_mass", "|a| = F/m，质量越大越难减速。", "质量是惯性大小的唯一量度。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch8_inertia_01", tag,
                "关于汽车急刹车时乘客向前倾倒的说法，哪一项严谨？",
                "A. 乘客受向前惯性力", "B. 车速越快惯性越大", "C. 乘客具有惯性，上半身保持前进状态",
                2, "math_accel_inverse_mass", "惯性是属性而非力。", "不能说受到惯性力，惯性只看质量。");
        }
        if (tag == "M_PRES_FORCE_EQUALS_G")
        {
            if (excludeItemId == "tr_ch9_pres_fg_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch9_pres_fg_02", tag,
                    "重 20 N 木块水平放置又用手竖直向下压 10 N，木块对桌面压力是多少？",
                    "A. 30 N", "B. 20 N", "C. 10 N",
                    0, "math_pressure_ratio", "水平面受外力时 F_压 = G ± F_外。", "F_压 = 20 + 10 = 30 N。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch9_pres_fg_01", tag,
                "重 10 N 图钉被手指用 25 N 水平力按在竖直墙上，墙面所受压力为？",
                "A. 10 N", "B. 25 N", "C. 35 N",
                1, "math_pressure_ratio", "压力垂直于受压面。", "竖直墙面压力由 25 N 水平力决定。");
        }
        if (tag == "M_PRES_SHAPE_WEIGHT")
        {
            if (excludeItemId == "tr_ch9_pres_shape_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch9_pres_shape_03", tag,
                    "g=10 N/kg、ρ_水=1000 kg/m³，水面下 20 cm 处液体压强是多少？",
                    "A. 2000 Pa", "B. 200000 Pa", "C. 200 Pa",
                    0, "math_hydrostatic_linear", "h = 20 cm = 0.20 m。", "p = 1000 × 10 × 0.20 = 2000 Pa。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch9_pres_shape_01", tag,
                "底面积相同的三种异形容器装等深同种水，底部液体压强关系？",
                "A. 上宽下窄最大", "B. 三个容器底部压强完全相等", "C. 细管最大",
                1, "math_hydrostatic_linear", "p = ρgh 与容器形状无关。", "只与液体密度和竖直深度有关。");
        }
        if (tag == "M_PRES_ATMOS_SUCK")
        {
            if (excludeItemId == "tr_ch9_atmos_suck_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch9_atmos_suck_03", tag,
                    "真空罩里的吸盘挂钩在不断抽气后自行脱落，说明？",
                    "A. 橡皮老化", "B. 胶水干了", "C. 原本压住吸盘的是外界大气压而非吸力",
                    2, "math_pressure_diff_balance", "Δp = p_外 - p_内。", "抽空外侧气压后压差消失。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch9_atmos_suck_01", tag,
                "用吸管喝饮料时，液面沿吸管上升的真正原因是什么？",
                "A. 嘴发出吸力拉上去", "B. 管内气压减小，外界大气压把饮料压上去", "C. 吸管浮力变大",
                1, "math_pressure_diff_balance", "p_外 > p_内 产生净压力。", "大气压压迫液面进入吸管。");
        }
        if (tag == "M_BUOY_DEPTH_INCREASE")
        {
            if (excludeItemId == "tr_ch9_buoy_depth_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch9_buoy_depth_03", tag,
                    "边长 10 cm 正方体完全浸没在水中（g=10 N/kg），浮力是多少？",
                    "A. 10 N", "B. 100 N", "C. 1 N",
                    0, "math_buoyancy_piecewise", "V = 0.1³ = 10⁻³ m³。", "F_浮 = 1000 × 10 × 0.001 = 10 N。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch9_buoy_depth_01", tag,
                "石块完全浸没水中后继续下沉至 2 m 深（未触底），浮力怎样变化？",
                "A. 越来越大", "B. 保持不变（V排 与 ρ水 均不变）", "C. 越来越小",
                1, "math_buoyancy_piecewise", "浸没后 F_浮-h 进入水平平台。", "上下表面压强差恒定。");
        }
        if (tag == "M_BUOY_FLOAT_BIGGER")
        {
            if (excludeItemId == "tr_ch9_buoy_float_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch9_buoy_float_03", tag,
                    "轮船从淡水河驶入海水（自重不变），浮力与吃水深度如何变？",
                    "A. 浮力不变，吃水变浅", "B. 浮力变大，吃水变深", "C. 浮力变大，吃水变浅",
                    0, "math_equivalent_volume", "漂浮时 F_浮 = G_船。", "ρ 增大故排开体积 V_排 变小。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch9_buoy_float_01", tag,
                "1 L 铁块沉底与 0.02 L 木塞漂浮在水中，谁受浮力更大？",
                "A. 小木塞", "B. 铁块（排开体积 V排 远大于木塞）", "C. 一样大",
                1, "math_equivalent_volume", "浮力看 ρ_液 与 V_排 而非浮沉。", "沉底只因 G > F_浮。");
        }
        if (tag == "M_BUOY_STONE_BOAT")
        {
            if (excludeItemId == "tr_ch9_buoy_boat_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch9_buoy_boat_03", tag,
                    "2 kg、密度 2.5×10³ kg/m³ 石块从船上抛入水中沉底，排开水体积减少了多少？",
                    "A. 减少了 1.2 L", "B. 减少了 2.0 L", "C. 没有减少",
                    0, "math_equivalent_volume", "V1 = 2/1 = 2.0 L，V2 = 2/2.5 = 0.8 L。", "2.0 - 0.8 = 1.2 L。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch9_buoy_boat_01", tag,
                "小船载密度大于水的石块漂浮在水池，把石块扔入池中沉底后水面会？",
                "A. 上升", "B. 不变", "C. 下降（沉底排液小于船载）",
                2, "math_equivalent_volume", "m/ρ_液 > m/ρ_石。", "总排开水体积减小，液面下降。");
        }
        if (tag == "M_ATOM_DUST_MOLECULE")
        {
            if (excludeItemId == "tr_ch10_dust_mol_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch10_dust_mol_03", tag,
                    "灰尘直径约 10⁻⁵ m，水分子约 10⁻¹⁰ m，两者相差约多少倍？",
                    "A. 约 10 倍", "B. 约 100 倍", "C. 约 10⁵ 倍",
                    2, "math_scientific_notation", "10⁻⁵ / 10⁻¹⁰ = 10⁵。", "灰尘比分子大十万倍。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch10_dust_mol_01", tag,
                "阳光下无数灰尘在空中飞舞，这一现象属于？",
                "A. 分子热运动", "B. 气流推动的宏观微粒机械运动", "C. 电子运动",
                1, "math_scientific_notation", "关掉气流灰尘会沉降。", "肉眼看不见单个分子运动。");
        }
        if (tag == "M_ATOM_FRIC_CREATE")
        {
            if (excludeItemId == "tr_ch10_fric_create_01")
            {
                return LabPresetsCatalog.MakeTransferItem("tr_ch10_fric_create_02", tag,
                    "玻璃棒丢失 1000 个电子，丝绸得到电子数及系统总电荷变化？",
                    "A. 得 1000 电子，总电荷仍 0", "B. 得 500 电子", "C. 得 1000 质子",
                    0, "math_charge_conservation", "电子总数守恒。", "一失一得代数和恒为 0。");
            }
            return LabPresetsCatalog.MakeTransferItem("tr_ch10_fric_create_01", tag,
                "用丝绸摩擦玻璃棒后玻璃棒带正电、丝绸带负电，是因为？",
                "A. 创造了新电荷", "B. 玻璃棒部分电子转移到了丝绸上", "C. 质子转移了",
                1, "math_charge_conservation", "摩擦起电本质是电子转移。", "失电子带正电，得电子带负电。");
        }
        return LabPresetsCatalog.MakeTransferItem("tr_ch10_attract_opp_01", tag,
            "甲、乙两个轻小物体相互吸引，关于它们的带电情况正确的是？",
            "A. 一定带异种电荷", "B. 可能带异种电荷，也可能一个带电一个不带电", "C. 一定都不带电",
            1, "math_charge_conservation", "静电感应使中性物体近端聚异种电荷。", "只有相互排斥能确定都带电。");
    }
}
