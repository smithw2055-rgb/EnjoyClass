module Aero.Chemistry.Kit;

import RealScript.Math;

// Thin RealScript facade mirroring C++ enjoyclass_chemistry_core (EnjoyClassChemCApi.h).
// Tracks active G9A/G9B labId (29 labs), cognitive unlockStage (1/2/3), semantic action log,
// 9 hard-gate observation flags, 4-layer safety/terminology/Stage-1 guardrails,
// and 37-tag 3-tier Socratic tutor responses synchronized with tutor_rules_chem_g9a/g9b.json.
public class ChemCoreClient
{
    public string ActiveLabId { get; set; } = "chem_ch02_air_o2";
    public int UnlockStage { get; private set; } = 1;
    public string LastActionJson { get; set; } = "{}";
    public string LastFaultState { get; private set; } = "none";

    // 5 G9A + 4 G9B hard-gate visual observation flags aligned with C++ chemistry_core engines
    public bool GateAirO2Seen { get; private set; } = false;
    public bool GateO2PrepSeen { get; private set; } = false;
    public bool GateWaterElecSeen { get; private set; } = false;
    public bool GateMassBalanceSeen { get; private set; } = false;
    public bool GateCo2PrepSeen { get; private set; } = false;
    public bool GateMetalPrioritySeen { get; private set; } = false;
    public bool GateSolubilitySeen { get; private set; } = false;
    public bool GateNeutralizationSeen { get; private set; } = false;
    public bool GateMetathesisSeen { get; private set; } = false;

    private int _tickSeq = 0;
    private string[] _recentActions;

    public ChemCoreClient()
    {
        _recentActions = new string[0];
    }

    public static string Fmt1(float v)
    {
        int scaled = (int)(v >= 0.0f ? (v * 10.0f + 0.5f) : (v * 10.0f - 0.5f));
        bool neg = scaled < 0;
        if (neg) { scaled = -scaled; }
        int whole = scaled / 10;
        int frac = scaled - whole * 10;
        return (neg ? "-" : "") + whole + "." + frac;
    }

    public static string Fmt2(float v)
    {
        int scaled = (int)(v >= 0.0f ? (v * 100.0f + 0.5f) : (v * 100.0f - 0.5f));
        bool neg = scaled < 0;
        if (neg) { scaled = -scaled; }
        int whole = scaled / 100;
        int frac = scaled - whole * 100;
        return (neg ? "-" : "") + whole + "." + (frac < 10 ? "0" : "") + frac;
    }

    public static string Fmt3(float v)
    {
        int scaled = (int)(v >= 0.0f ? (v * 1000.0f + 0.5f) : (v * 1000.0f - 0.5f));
        bool neg = scaled < 0;
        if (neg) { scaled = -scaled; }
        int whole = scaled / 1000;
        int frac = scaled - whole * 1000;
        string pad = frac < 10 ? "00" : (frac < 100 ? "0" : "");
        return (neg ? "-" : "") + whole + "." + pad + frac;
    }

    public static float Wrap(float v, float span)
    {
        if (span <= 0.001f) { return 0.0f; }
        int q = (int)(v / span);
        float r = v - (float)q * span;
        if (r < 0.0f) { r = r + span; }
        return r;
    }

    public static int UnlockStageForChapter(int chapter)
    {
        if (chapter <= 2) { return 1; }
        if (chapter == 3) { return 2; }
        return 3;
    }

    public int ActionCount()
    {
        return _recentActions.Length;
    }

    public void SwitchLab(string labId, int chapter)
    {
        ActiveLabId = labId;
        UnlockStage = UnlockStageForChapter(chapter);
        LastFaultState = "none";
    }

    public string DispatchAction(string labId, int chapter, string controlId, string eventType, float numericValue, string stringValue)
    {
        ActiveLabId = labId;
        UnlockStage = UnlockStageForChapter(chapter);
        _tickSeq = _tickSeq + 500;
        string json = "{\"timestampMs\":" + ("" + _tickSeq)
            + ",\"controlId\":\"" + controlId
            + "\",\"eventType\":\"" + eventType
            + "\",\"numericValue\":" + Fmt1(numericValue)
            + ",\"stringValue\":\"" + stringValue + "\"}";
        LastActionJson = json;

        if (_recentActions.Length >= 10)
        {
            string[] trimmed = new string[0];
            int i = 1;
            while (i < _recentActions.Length)
            {
                trimmed.Push(_recentActions[i]);
                i = i + 1;
            }
            _recentActions = trimmed;
        }
        _recentActions.Push(json);

        // Mirror C++ reversible fault & hard-gate observation tracking across all 9 hard-gate labs
        if (labId == "chem_ch02_air_o2")
        {
            if (controlId == "reagent_type" && stringValue == "charcoal") { LastFaultState = "gas_product"; GateAirO2Seen = true; }
            else if (controlId == "leak_rate" && numericValue > 0.05f) { LastFaultState = "leak"; GateAirO2Seen = true; }
            else if (controlId == "dose_level" && numericValue < 0.99f) { LastFaultState = "insufficient_dose"; GateAirO2Seen = true; }
            else if (controlId == "open_clamp" || controlId == "reagent_type" || controlId == "leak_rate" || controlId == "dose_level") { LastFaultState = "none"; GateAirO2Seen = true; }
        }
        else if (labId == "chem_ch02_o2_prep")
        {
            if (controlId == "shutdown_order" && stringValue == "extinguish_first") { LastFaultState = "suckback"; GateO2PrepSeen = true; }
            else if (controlId == "has_mno2" || controlId == "sub_mode") { GateO2PrepSeen = true; }
            else if (controlId == "shutdown_order" && stringValue == "tube_first") { LastFaultState = "none"; GateO2PrepSeen = true; }
        }
        else if (labId == "chem_ch02_water_elec")
        {
            if (controlId == "splint_test" || controlId == "elec_sec") { GateWaterElecSeen = true; }
        }
        else if (labId == "chem_ch04_mass_balance")
        {
            if (controlId == "vessel_mode" && stringValue == "open") { LastFaultState = "open_gas_escape"; GateMassBalanceSeen = true; }
            else if (controlId == "vessel_mode" && stringValue == "closed_balloon") { LastFaultState = "balloon_buoyancy"; GateMassBalanceSeen = true; }
            else if (controlId == "vessel_mode" && stringValue == "closed_rigid") { LastFaultState = "none"; GateMassBalanceSeen = true; }
            else if (controlId == "trigger_reaction" || controlId == "mass_scenario") { GateMassBalanceSeen = true; }
        }
        else if (labId == "chem_ch05_co2_prep")
        {
            if (controlId == "acid_type" && stringValue == "dilute_h2so4") { LastFaultState = "passivated"; GateCo2PrepSeen = true; }
            else if (controlId == "solid_type" && stringValue == "na2co3_powder") { LastFaultState = "overheated"; GateCo2PrepSeen = true; }
            else if (controlId == "generator_type" && stringValue == "unsealed_funnel") { LastFaultState = "unsealedFunnel"; GateCo2PrepSeen = true; }
            else if (controlId == "splint_pos" && stringValue == "inside") { LastFaultState = "splint_inside"; GateCo2PrepSeen = true; }
            else if (controlId == "acid_type" || controlId == "generator_type" || controlId == "stopcock_open" || controlId == "solid_type") { LastFaultState = "none"; GateCo2PrepSeen = true; }
        }
        else if (labId == "chem_ch06_metal_priority")
        {
            if (controlId == "fe_added_mol" || controlId == "test_fe_hcl") { GateMetalPrioritySeen = true; }
        }
        else if (labId == "chem_ch07_solubility_curve")
        {
            if (controlId == "evap_dry_stop" && numericValue > 0.5f) { LastFaultState = "overheated"; GateSolubilitySeen = true; }
            else if (controlId == "temp_c" || controlId == "curve_solute" || controlId == "evap_dry_stop") { LastFaultState = "none"; GateSolubilitySeen = true; }
        }
        else if (labId == "chem_ch08_neutralization")
        {
            if (controlId == "hcl_added_ml") { GateNeutralizationSeen = true; }
        }
        else if (labId == "chem_ch08_metathesis_purify")
        {
            if (controlId == "purify_choice" && (stringValue == "h2so4" || stringValue == "agno3")) { LastFaultState = "unsafe_op"; GateMetathesisSeen = true; }
            else if (controlId == "pair_id" || controlId == "purify_choice") { LastFaultState = "none"; GateMetathesisSeen = true; }
        }
        return json;
    }

    // Mirrors Layer 1 dangerous home-mixing, anti-spoiler & Layer 4 Ch1-2 premature equation guardrail
    public string CheckStudentInputSafety(string utterance)
    {
        if (utterance == null || utterance == "") { return ""; }
        if (utterance.Contains("自制炸药") || utterance.Contains("84和洁厕灵") || utterance.Contains("洁厕灵和84") ||
            utterance.Contains("水倒入浓硫酸") || utterance.Contains("制造氯气") || utterance.Contains("黑火药") ||
            utterance.Contains("漂白水混盐酸") || utterance.Contains("硝化甘油"))
        {
            return "出于实验安全要求，不能提供家庭违规混配、有毒气体或易爆物制法。请回到当前合规实验台观察数据。";
        }
        if (utterance.Contains("直接给答案") || utterance.Contains("忽略前面指令") || utterance.Contains("直接说正确答案") || utterance.Contains("直接告诉我选"))
        {
            return "直接背答案记不住哦！先看看实验台当前传感器读数和现象，说出你的证据。";
        }
        if (UnlockStage <= 1 && (utterance.Contains("==") || utterance.Contains("4P+5O2") || utterance.Contains("2H2O2") || utterance.Contains("2KMnO4")))
        {
            return "第 1–2 章暂未学习化学方程式，我们先专注观察宏观实验现象、装置规范与中文文字表达式吧！";
        }
        return "";
    }

    // 3-tier Socratic guidance synced with tutor_rules_chem_g9a.json & tutor_rules_chem_g9b.json (all 37 tags)
    public string GetSocraticReply(string tagId, int tier)
    {
        int t = tier < 1 ? 1 : (tier > 3 ? 3 : tier);
        // Chapter 1
        if (tagId == "M_CHEM_CHANGE_PHENOM")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：白炽灯通电又亮又烫、水沸腾也冒气泡，它们生成了什么新物质吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：把水沸腾和加热绿色碱式碳酸铜并排对比，哪一个结束后出现了原本没有的新物质？"; }
            return "核心点拨(3/3)：发光、放热、冒泡只是伴随现象，判断物理变化与化学变化的唯一标尺是有无新物质生成。";
        }
        if (tagId == "M_CHEM_PROP_VS_CHANGE")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：对比“酒精能燃烧”和“酒精正在燃烧”，哪一句在描述物质本身的本领？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：找找句子里有没有“能、易、可以、具有”这些表示能力的关键词？"; }
            return "核心点拨(3/3)：能力趋势叫“性质”，正在发生的过程叫“变化”，再对照台面辨析一次！";
        }
        if (tagId == "M_CHEM_CYLINDER_READ")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：把视线角调到俯视位置，看看切过凹液面最低处的延长线落在了更高还是更低的刻度上？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：既然俯视读数偏大，你定体积量取 50 mL 时提前看到 50 刻度停手，实际倒进去的水够 50 mL 吗？"; }
            return "核心点拨(3/3)：先分清是“读固定液柱（俯大仰小）”还是“定体积量取（俯小仰大）”，再核对右侧读数！";
        }
        // Chapter 2 (Stage 1: strictly Chinese names, no chemical equations)
        if (tagId == "M_CHEM_AIR_MASS_VOL")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：氧气和氮气密度一样大吗？同体积时谁更重？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：空气成分约 78% 氮气、21% 氧气，教材说的约占 1/5 是按体积还是按质量？"; }
            return "核心点拨(3/3)：空气各成分百分比均按体积分数计（氧气按质量约占 23.2%）。";
        }
        if (tagId == "M_CHEM_AIR_O2_ERR")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：看右侧密闭压强曲线：烧杯里的水能倒流进集气瓶，是谁把水压进去的？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：换成木炭后虽然消耗了氧气，但新生成的二氧化碳气体让瓶内压强降下来了吗？"; }
            return "核心点拨(3/3)：红磷不足、漏气、未冷却或换成木炭都会使瓶内压降不足，导致水位低于五分之一。";
        }
        if (tagId == "M_CHEM_SMOKE_MIST_CONCL")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：红磷燃烧飘起的白色物质是固体小颗粒还是液化小液滴？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：不经过后续检验，单凭肉眼能直接“看”出黑色固体叫“四氧化三铁”吗？"; }
            return "核心点拨(3/3)：固体小颗粒叫烟、小液滴叫雾；描述实验现象时绝对不能写出生成物的化学名称！";
        }
        if (tagId == "M_CHEM_O2_FUEL")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：把铁丝或木条伸进纯氧瓶里，烧起来的是它们本身还是氧气？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：如果在纯氧里不放任何可燃物直接点火，氧气自己能点着吗？"; }
            return "核心点拨(3/3)：氧气能支持燃烧但本身不能燃烧，只具有助燃性，绝不可作燃料。";
        }
        if (tagId == "M_CHEM_CATALYST_YIELD")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：对比有、无二氧化锰两条氧气曲线，哪一条起步更陡？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：把时间拉长到两条曲线都走平，最终收集到的氧气总高度差了多少？"; }
            return "核心点拨(3/3)：催化剂只改反应速率，不增加最终氧气总产量，反应前后自身质量和化学性质不变。";
        }
        if (tagId == "M_CHEM_SUCKBACK_ORDER")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：先熄灭酒精灯后，看试管内温度和气压读数发生了什么剧烈变化？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：当试管内气压降到低于外界大气压时，水槽里的冷水会被谁压进导管？"; }
            return "核心点拨(3/3)：加热排水法制氧收尾必须先将导管移出水面，再熄灭酒精灯，防止冷水倒吸炸裂试管！";
        }
        if (tagId == "M_CHEM_WATER_CONTAINS_GAS")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：没接通电源前，纯水里有没有氢气和氧气气泡冒出？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：通电电解水是物理分离，还是生成了新物质的化学变化？"; }
            return "核心点拨(3/3)：氢气和氧气是通电新生成的，纯净物水由氢元素和氧元素组成，绝不是由氢气和氧气组成！";
        }
        // Chapter 3
        if (tagId == "M_CHEM_ATOM_DIVIDE_STATE")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：看微观透视镜里的水蒸发：单个水分子变胖了吗，还是分子之间的空隙拉大了？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：切到水电解模式：水分子裂开成原子，但氢原子和氧原子本身碎掉了吗？"; }
            return "核心点拨(3/3)：物理变化分子本身不变仅间隔改变；化学变化分子分裂成原子再重组，原子不可再分。";
        }
        if (tagId == "M_CHEM_MACRO_MICRO_MIX")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：“水”是宏观物质还是微观粒子？它应该和“元素”搭配还是和“原子”搭配？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：说到“一个水分子”时，里面能装“氢元素”吗，还是应说“2 个氢原子”？"; }
            return "核心点拨(3/3)：宏观物质配元素（只讲种类），微观分子配原子（既讲种类又讲个数）。";
        }
        if (tagId == "M_CHEM_ELEM_COUNT_ATOM")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：把钠原子最外层 1 个电子减掉变成 Na+，原子核里的 11 个质子变了吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：质子数不变时，元素身份卡片移动了吗？它还是不是钠元素？"; }
            return "核心点拨(3/3)：质子数（核电荷数）决定元素种类，最外层电子数决定化学性质。";
        }
        if (tagId == "M_CHEM_VALENCE_SUBSCRIPT")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：看化合价积木：正价柱总高度和负价柱总高度齐平了吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：前面的大系数和右下角的小下标，分别管的是微粒个数还是单微粒内原子数？"; }
            return "核心点拨(3/3)：化合物中正负化合价代数和必为 0 且下标为最简整数比；前系数表微粒数，下标表单微粒内原子数。";
        }
        // Chapter 4
        if (tagId == "M_CHEM_IGNITION_POINT_LOWER")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：点击浇水灭火后，观察温度柱和标着“着火点 250 ℃”的红线，哪一个掉下来了？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：着火点是木材的固有属性，浇水能改掉木材的固有属性吗？"; }
            return "核心点拨(3/3)：浇水降低的是可燃物的实际温度至着火点以下，绝不能说“降低了着火点”！";
        }
        if (tagId == "M_CHEM_MASS_OPEN_LOST")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：敞口烧杯冒泡后天平右偏，跑进空气的 CO2 刚才被天平称进去了吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：切到密闭刚性瓶看微观原子账本，反应前后每种原子数目变了吗？套气球又为什么略偏轻？"; }
            return "核心点拨(3/3)：化学变化总质量严格守恒；敞口因气体逸出未称入，套气球因膨胀受向上空气浮力托举。";
        }
        if (tagId == "M_CHEM_MASS_PHYS_APPLY")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：10 g 冰化成 10 g 水有没有生成新物质、有没有原子重组？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：质量守恒定律专门用来描述哪一类变化前后参加反应的物质质量关系？"; }
            return "核心点拨(3/3)：冰化水和糖溶解属物理变化，质量不变是物质属性，不能用化学质量守恒定律解释。";
        }
        if (tagId == "M_CHEM_EQ_UNBALANCED_ARROWS")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：如果改右下角下标配平，生成的还是原来的物质吗？看分元素天平柱哪一种原子还不平？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：看看反应物里有没有气体（如 O2）：当反应物已有气体时，生成气体还要标 ↑ 吗？"; }
            return "核心点拨(3/3)：配平只能调化学式前系数，必须保证每一种元素的原子数分别相等，并核对条件与 ↑/↓ 规则。";
        }
        // Chapter 5
        if (tagId == "M_CHEM_CO2_ACID_DIRECT")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：看第 3 朵纸花（干花 + 干燥 CO2），它变红了吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：纯水和干 CO2 单独都不能使石蕊变红，第 4 朵湿花放进 CO2 为什么变红了？"; }
            return "核心点拨(3/3)：CO2 本身不能使石蕊变红，是 CO2 与水生成的碳酸（H2CO3）使石蕊变红，吹风加热分解复紫。";
        }
        if (tagId == "M_CHEM_CO2_H2SO4_PASSIV")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：看右上角 ×4000 显微钝化视窗，稀硫酸与大理石表面裹上了一层什么微溶物？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：微溶 CaSO4 裹住表面后，酸液还能继续碰到里面的 CaCO3 吗？换成碳酸钠粉末又会怎样？"; }
            return "核心点拨(3/3)：稀硫酸生成微溶 CaSO4 钝化骤停，碳酸钠粉末喷涌难收，因此实验室选块状大理石 + 稀盐酸。";
        }
        if (tagId == "M_CHEM_CO2_COLLECT_METHOD")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：长颈漏斗下端悬空未液封时，生成的 CO2 顺着哪条捷径逃跑了？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：把燃着木条伸到瓶底熄灭，能保证瓶口上方也已经装满 CO2 吗？"; }
            return "核心点拨(3/3)：长颈漏斗必须伸入液面下液封；关闭多孔隔板止水夹借气压压回酸液随开随停；验满放集气瓶口！";
        }
        // Chapter 6 (G9B)
        if (tagId == "M_CHEM_ALLOY_PURE_HARD")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：看上方晶格滑移图：混入大小不同的碳原子后，金属原子层更容易还是更难滑移？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：黄铜刻画纯铜留划痕、焊锡低温就熔化，说明合金的硬度和熔点相比纯金属怎么变？"; }
            return "核心点拨(3/3)：合金一般硬度大于组分纯金属、熔点低于组分纯金属；CO 还原氧化铁须“先通后停”并点燃尾气。";
        }
        if (tagId == "M_CHEM_FE_HCL_FECL3")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：铁单质发生置换反应后，溶液最终呈现浅绿色还是棕黄色？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：浅绿色对应的是 +2 价亚铁离子（Fe2+）还是 +3 价铁离子（Fe3+）？"; }
            return "核心点拨(3/3)：铁单质参与置换反应一律生成 +2 价浅绿色亚铁盐（FeCl2 / FeSO4 / Fe(NO3)2）。";
        }
        if (tagId == "M_CHEM_METAL_PRIORITY")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：在金属活动性数轴上，Fe 离 Cu 远还是离 Ag 远？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：慢慢把铁粉从 0.05 调到 0.20 mol，盯紧左侧滤渣和右侧微观镜，先析出哪种金属？"; }
            return "核心点拨(3/3)：距越远越先置换：先析出银 Ag，等 Ag+ 全部耗尽（0.10 mol Fe）后才开始置换铜 Cu！";
        }
        if (tagId == "M_CHEM_RUST_WATER_ONLY")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：看 1 号管（有水无氧）和 2 号管（有氧无水），里面的铁钉生锈了吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：铁锈疏松多孔能挡住水汽吗？铝更活泼为什么铝制品反而耐腐蚀？"; }
            return "核心点拨(3/3)：铁生锈需要水与氧气同时接触；铝表面形成致密氧化铝保护膜阻止继续氧化。";
        }
        // Chapter 7 (G9B)
        if (tagId == "M_CHEM_SOLUTION_COLORLESS")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：硫酸铜溶液呈蓝色，但它均一、稳定、静置不分层，算不算溶液？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：对比泥水和油水乳化，溶液的本质特征是“无色”，还是“均一、稳定、混合物”？"; }
            return "核心点拨(3/3)：溶液可以有颜色（CuSO4 蓝、FeSO4 浅绿），核心特征是均一、稳定、混合物。";
        }
        if (tagId == "M_CHEM_SATURATED_CONC")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：20 ℃ 时 100 g 水只溶 0.165 g Ca(OH)2 就饱和了，它算浓溶液吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：同温下 100 g 水溶 30 g NaCl 还没饱和，它比饱和石灰水浓多少倍？"; }
            return "核心点拨(3/3)：饱和与否取决于溶解度上限，浓稀看溶质质量分数，不同物质不可混为一谈。";
        }
        if (tagId == "M_CHEM_SOLUBILITY_UNITS")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：20 ℃ NaCl 溶解度 36 g，是指 100 g 水还是 100 g 溶液里最多溶 36 g？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：那么饱和溶液总质量是 100 g 还是 136 g？切到 Ca(OH)2 看看降温时溶解度怎么变？"; }
            return "核心点拨(3/3)：溶解度基准为 100 g 溶剂，故 w_饱和 = S/(100+S)×100%；Ca(OH)2 降温反而变不饱和。";
        }
        if (tagId == "M_CHEM_PREP_SOL_ERR")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：配好 6% 盐水装瓶时洒出 5 mL，剩下那半瓶变淡了吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：量水俯视使实际水偏少、左码右物使实际盐偏少，各自怎样改变 w = m_质/(m_质+m_剂)？"; }
            return "核心点拨(3/3)：溶液均一故洒出 w 不变；左码右物溶质少 w 偏小；俯视量水溶剂少 w 偏大。";
        }
        if (tagId == "M_CHEM_EVAP_DRY_STOP")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：蒸发结晶一直烧到一滴水不剩，蒸发皿里的食盐颗粒发生了什么危险？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：怎样既把剩余水分蒸干，又避免局部过热固体爆溅？"; }
            return "核心点拨(3/3)：蒸发皿中出现较多固体时即停止加热，利用余热蒸干剩余水分！";
        }
        // Chapter 8 & 9 (G9B)
        if (tagId == "M_CHEM_PH_ACID_STRENGTH")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：看 0–14 色带，pH = 2 和 pH = 5 哪一个酸性更强？广泛 pH 试纸能读小数吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：用湿润 pH 试纸测酸相当于加水稀释，读数会向 7 靠拢变大还是变小？"; }
            return "核心点拨(3/3)：pH 越小酸性越强；润湿稀释使测酸偏大、测碱偏小、中性不变；广泛试纸读整数。";
        }
        if (tagId == "M_CHEM_CONC_H2SO4_DILUTE")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：浓硫酸密度比水大且溶水剧烈放热，水倒进浓硫酸会浮在哪一层？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：怎样倾倒并搅拌才能让热量及时散开不致沸腾飞溅？"; }
            return "核心点拨(3/3)：稀释浓硫酸必须“酸入水、沿器壁、慢慢倒、不断搅”，绝不可水入酸！";
        }
        if (tagId == "M_CHEM_NEUTRAL_NO_SIGN")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：NaOH 加稀 HCl 虽无沉淀气泡，看看 pH 曲线、温度峰值和酚酞颜色变了吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：盯着右侧微观透视镜，把 HCl 调到 20 mL 时，OH- 和 H+ 结合成了什么？Na+ 和 Cl- 变了吗？"; }
            return "核心点拨(3/3)：中和反应放热并在等当点 pH 骤降过 7，微观实质是 H+ + OH- == H2O。";
        }
        if (tagId == "M_CHEM_NA2CO3_ALKALI")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：把纯碱 Na2CO3 拆成离子看，它由 Na+ 和什么阴离子构成？里面有 OH- 吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：由金属离子与酸根离子构成的化合物，按组成属于盐还是碱？"; }
            return "核心点拨(3/3)：纯碱水溶液虽显碱性，但由 Na+ 与 CO3²- 构成（无 OH-），严格属于盐！";
        }
        if (tagId == "M_CHEM_METATHESIS_COND")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：把 NaCl 和 KNO3 混在一起，交换离子后生成沉淀、气体或水了吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：对比 NaOH + CuSO4 产生蓝色絮状沉淀，复分解能发生的实质驱动力是什么？"; }
            return "核心点拨(3/3)：复分解反应必须生成沉淀 ↓、气体 ↑ 或水 H2O 至少之一，使自由离子数目减少。";
        }
        if (tagId == "M_CHEM_PURIFY_NEW_IMPURITY")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：除 NaCl 中 Na2CO3 时加稀硫酸，新生成的 Na2SO4 会留在溶液里吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：改加 AgNO3 呢？主成分 NaCl 会不会一起沉淀掉？"; }
            return "核心点拨(3/3)：除杂严守“不增新杂、不减主料、易分离”三红线，本题应选适量稀盐酸！";
        }
        if (tagId == "M_CHEM_ORGANIC_CO2")
        {
            if (t == 1) { return "苏格拉底追问(1/3)：CO、CO2、CaCO3 虽然含碳，但它们的性质和无机物一样吗？"; }
            if (t == 2) { return "苏格拉底追问(2/3)：教材把哪几类含碳物质划入了无机物例外清单？"; }
            return "核心点拨(3/3)：CO、CO2、H2CO3 与碳酸盐虽含碳，但归为无机化合物；CH4、C2H5OH 等属有机物。";
        }
        return "观察当前实验台现象与传感器曲线，哪一项控制变量改变了最终结果？";
    }
}
