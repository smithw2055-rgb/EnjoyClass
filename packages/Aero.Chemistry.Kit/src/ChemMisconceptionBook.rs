module Aero.Chemistry.Kit;

// Chemistry misconception record with dual cross-subject links (MathGapId + PhysicsLinkId).
public class ChemMisconceptionEntry
{
    public string TagId;
    public int Chapter;
    public string LabId;
    public string ShortTitle;
    public string Status; // UNSEEN | ACTIVE | VERIFYING | RESOLVED | RELAPSED
    public int SocraticTier;
    public int RelapseCount;
    public bool VisualCheckAchieved;
    public string MathGapId;
    public string PhysicsLinkId;
    public string CrossLinkCue;

    public ChemMisconceptionEntry(string tagId, int chapter, string labId, string shortTitle, string mathGapId, string physicsLinkId, string crossLinkCue)
    {
        TagId = tagId;
        Chapter = chapter;
        LabId = labId;
        ShortTitle = shortTitle;
        Status = "UNSEEN";
        SocraticTier = 1;
        RelapseCount = 0;
        VisualCheckAchieved = false;
        MathGapId = mathGapId;
        PhysicsLinkId = physicsLinkId;
        CrossLinkCue = crossLinkCue;
    }

    public int PriorityScore()
    {
        if (Status == "RELAPSED") { return 400 + RelapseCount * 10; }
        if (Status == "ACTIVE") { return 300; }
        if (Status == "VERIFYING") { return 200; }
        if (Status == "RESOLVED") { return 100; }
        return 0;
    }
}

public class ChemTransferItem
{
    public string Id;
    public string TargetTag;
    public string Prompt;
    public string OptA;
    public string OptB;
    public string OptC;
    public int PassIndex;
    public string Explanation;
    public string CrossCue;

    public ChemTransferItem(string id, string targetTag, string prompt, string optA, string optB, string optC, int passIdx, string explanation, string crossCue)
    {
        Id = id;
        TargetTag = targetTag;
        Prompt = prompt;
        OptA = optA;
        OptB = optB;
        OptC = optC;
        PassIndex = passIdx;
        Explanation = explanation;
        CrossCue = crossCue;
    }
}

// 21-tag G9A Chemistry Misconception Book aligned 1:1 with C++ ChemMisconceptionEngine & CHEM_MISCONCEPTION_CATALOG.md.
public class ChemMisconceptionBook
{
    public ChemMisconceptionEntry[] Entries { get; private set; }

    public ChemMisconceptionBook()
    {
        Entries = new ChemMisconceptionEntry[0];
        // Chapter 1 (3)
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_CHANGE_PHENOM", 1, "chem_ch01_change_prop", "发光冒泡=化学变化", "", "phy_phase_melting", "跨学科回溯(物理八上 4.2)：物态变化无新物质生成"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_PROP_VS_CHANGE", 1, "chem_ch01_change_prop", "性质与变化混用", "", "", "辨析关键词：“能/易/可以”表性质，过程表变化"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_CYLINDER_READ", 1, "chem_ch01_lab_ops", "量筒俯仰视误差", "math_fraction_error_dir", "", "数学关联：读数俯大仰小，定体积量取恰相反（俯小仰大）"));
        // Chapter 2 (7)
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_AIR_MASS_VOL", 2, "chem_ch02_air_o2", "空气 21% 体积非质量", "math_volume_ratio_pct", "", "数学关联：空气 78%/21% 为体积分数，质量分数氧气约 23.2%"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_AIR_O2_ERR", 2, "chem_ch02_air_o2", "测氧偏小与木炭替代", "math_volume_ratio_pct", "phy_pres_gas", "跨学科回溯(物理八下 9.3)：密闭压降 Δp 驱动大气压压水"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_SMOKE_MIST_CONCL", 2, "chem_ch02_o2_burn", "白烟白雾与结论当现象", "", "phy_phase_vapor_condense", "跨学科回溯(物理八上 4.1)：雾为液滴、烟为固体颗粒，现象不写产物名"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_O2_FUEL", 2, "chem_ch02_o2_burn", "氧气助燃非可燃", "", "", "核心概念：氧气支持燃烧（助燃剂），本身不能作燃料"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_CATALYST_YIELD", 2, "chem_ch02_o2_prep", "催化剂不增总产量", "math_curve_slope_plateau", "", "数学关联：斜率（速率）变陡但水平平台终值（总产量）不变"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_SUCKBACK_ORDER", 2, "chem_ch02_o2_prep", "先熄灯引发冷水倒吸", "", "phy_pres_gas", "跨学科回溯(物理八下 9.3)：降温降压致 p_内 < p_外 引发倒吸"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_WATER_CONTAINS_GAS", 2, "chem_ch02_water_elec", "水由元素非氢氧气体", "math_volume_ratio_pct", "", "元素守恒：水为纯净物，由氢、氧元素组成（不含 H2/O2 分子）"));
        // Chapter 3 (4)
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_ATOM_DIVIDE_STATE", 3, "chem_ch03_particle_zoom", "物理变间隔化学裂分子", "", "phy_atom_molecule", "跨学科回溯(物理八下 10.1)：蒸发仅变分子间隔，电解才裂解分子"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_MACRO_MICRO_MIX", 3, "chem_ch03_particle_zoom", "宏微表达混用", "", "phy_atom_molecule", "语法双轨：宏观物质配元素（只讲种类），微观分子配原子（种类+个数）"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_ELEM_COUNT_ATOM", 3, "chem_ch03_element_table", "质子数决定元素种类", "", "phy_atom_structure", "跨学科回溯(物理八下 10.3)：得失电子成离子不改质子数与元素种类"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_VALENCE_SUBSCRIPT", 3, "chem_ch03_valence_builder", "系数下标电荷化合价", "math_stoich_proportion", "", "数学关联：最小公倍数配下标，正负化合价代数和严格等于 0"));
        // Chapter 4 (4)
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_IGNITION_POINT_LOWER", 4, "chem_ch04_burn_cond", "灭火降温不降着火点", "", "phy_phase_boiling", "跨学科回溯(物理八上 4.3)：水蒸发吸热降温度，固有着火点不变"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_MASS_OPEN_LOST", 4, "chem_ch04_mass_balance", "敞口逸气与气球浮力", "", "phy_buoy_archimedes", "跨学科回溯(物理八下 9.4)：敞口漏气未称入，气球鼓大受空气浮力"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_MASS_PHYS_APPLY", 4, "chem_ch04_mass_balance", "守恒定律限化学变化", "", "phy_prop_mass", "跨学科回溯(物理八下 6.1)：冰化水属物理质量不变，非质量守恒定律"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_EQ_UNBALANCED_ARROWS", 4, "chem_ch04_eq_balancer", "配平禁改下标与箭头", "math_lcm_balancing", "", "数学关联：只调系数不改下标，反应物有气时生成气不标 ↑"));
        // Chapter 5 (3)
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_CO2_ACID_DIRECT", 5, "chem_ch05_co2_prop", "CO2遇水生碳酸变红", "", "", "控制变量：干花遇干 CO2 仍紫，湿花生成 H2CO3 才变红"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_CO2_H2SO4_PASSIV", 5, "chem_ch05_co2_prep", "稀硫酸钝化与选药", "math_curve_slope_plateau", "", "表面钝化：微溶 CaSO4 裹住大理石使产气曲线迅速走平"));
        Entries.Push(new ChemMisconceptionEntry("M_CHEM_CO2_COLLECT_METHOD", 5, "chem_ch05_co2_prep", "长颈漏斗液封与瓶口验满", "", "phy_pres_gas", "跨学科回溯(物理八下 9.3)：未液封气体逃逸，验满木条放瓶口"));
    }

    public static ChemMisconceptionBook CreateGrade9SpringCatalog()
    {
        ChemMisconceptionBook b = new ChemMisconceptionBook();
        b.Entries = new ChemMisconceptionEntry[0];
        // Chapter 6 (4)
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_ALLOY_PURE_HARD", 6, "chem_ch06_iron_smelt", "合金更硬且熔点更低", "", "phy_prop_attributes", "跨学科回溯(物理八下 6.4)：异径原子阻滞滑移使合金硬度大熔点低"));
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_FE_HCL_FECL3", 6, "chem_ch06_metal_priority", "铁置换生成浅绿 Fe2+", "", "", "铁参与置换反应一律生成 +2 价亚铁盐，绝非黄色 Fe3+"));
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_METAL_PRIORITY", 6, "chem_ch06_metal_priority", "金属距远优先置换", "math_stoich_proportion", "", "优先置换最不活泼离子：Fe 先换 Ag+ 再换 Cu2+"));
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_RUST_WATER_ONLY", 6, "chem_ch06_rust_protect", "铁生锈需水氧共存", "", "", "疏松铁锈吸水加速腐蚀，铝致密氧化膜防锈"));
        // Chapter 7 (5)
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_SOLUTION_COLORLESS", 7, "chem_ch07_solution_mix", "溶液均一稳定可有色", "", "", "CuSO4 蓝、FeSO4 浅绿均属溶液"));
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_SATURATED_CONC", 7, "chem_ch07_solubility_curve", "饱和不一定是浓溶液", "math_fraction_error_dir", "", "20℃ Ca(OH)2 饱和溶液仅约 0.165%（S=0.165 g）仍极稀"));
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_SOLUBILITY_UNITS", 7, "chem_ch07_solubility_curve", "溶解度基准 100g 溶剂", "math_solubility_fraction", "", "饱和质量分数 w = S/(100+S)，Ca(OH)2 降温变不饱和"));
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_PREP_SOL_ERR", 7, "chem_ch07_mass_fraction", "配液误差与洒出不变", "math_fraction_error_dir", "phy_prop_mass", "跨学科回溯(物理八下 6.1)：左码右物溶质少，俯视量水溶剂少，洒出不变"));
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_EVAP_DRY_STOP", 7, "chem_ch07_solubility_curve", "蒸发见较多固体即停热", "", "phy_phase_boiling", "利用余热蒸干，防止过热爆溅"));
        // Chapter 8 (6)
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_PH_ACID_STRENGTH", 8, "chem_ch08_ph_indicator", "pH越小酸越强与湿试纸", "math_log_ph_scale", "", "湿润试纸稀释：测酸偏大、测碱偏小、中性不变"));
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_CONC_H2SO4_DILUTE", 8, "chem_ch08_ph_indicator", "浓硫酸稀释必酸入水", "", "phy_prop_density", "跨学科回溯(物理八下 6.2)：酸密度大强放热，水入酸会沸腾飞溅"));
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_NEUTRAL_NO_SIGN", 8, "chem_ch08_neutralization", "中和放热与 H⁺ + OH⁻ → H₂O", "math_curve_slope_plateau", "", "借助酚酞褪色、pH 骤降与温度峰值实证中和反应"));
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_NA2CO3_ALKALI", 8, "chem_ch08_metathesis_purify", "纯碱 Na2CO3 是盐非碱", "", "", "纯碱由 Na+ 与 CO₃²- 构成，属显碱性的盐"));
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_METATHESIS_COND", 8, "chem_ch08_metathesis_purify", "复分解必生沉淀气或水", "", "", "NaCl+KNO3 无沉淀气水，不发生复分解"));
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_PURIFY_NEW_IMPURITY", 8, "chem_ch08_metathesis_purify", "除杂不增不减易分", "", "", "除 NaCl 中 Na2CO3 用适量稀 HCl"));
        // Chapter 9 (1)
        b.Entries.Push(new ChemMisconceptionEntry("M_CHEM_ORGANIC_CO2", 9, "chem_bench_902", "CO/CO2/CaCO3 属无机物", "", "", "含碳化合物中的无机物例外清单"));
        return b;
    }

    public ChemMisconceptionEntry Find(string tagId)
    {
        int i = 0;
        while (i < Entries.Length)
        {
            if (Entries[i].TagId == tagId) { return Entries[i]; }
            i = i + 1;
        }
        return null;
    }

    public void Trigger(string tagId)
    {
        ChemMisconceptionEntry e = Find(tagId);
        if (e == null) { return; }
        if (e.Status == "RESOLVED")
        {
            e.Status = "RELAPSED";
            e.RelapseCount = e.RelapseCount + 1;
            e.VisualCheckAchieved = false;
        }
        else if (e.Status == "UNSEEN")
        {
            e.Status = "ACTIVE";
        }
    }

    public void MarkVisualObserved(string tagId)
    {
        ChemMisconceptionEntry e = Find(tagId);
        if (e == null) { return; }
        e.VisualCheckAchieved = true;
        if (e.Status == "ACTIVE" || e.Status == "RELAPSED")
        {
            e.Status = "VERIFYING";
        }
    }

    public bool TryResolve(string tagId, bool passed)
    {
        ChemMisconceptionEntry e = Find(tagId);
        if (e == null || !passed || !e.VisualCheckAchieved) { return false; }
        e.Status = "RESOLVED";
        return true;
    }

    public int OpenCount()
    {
        int n = 0;
        int i = 0;
        while (i < Entries.Length)
        {
            if (Entries[i].Status == "ACTIVE" || Entries[i].Status == "RELAPSED" || Entries[i].Status == "VERIFYING")
            {
                n = n + 1;
            }
            i = i + 1;
        }
        return n;
    }

    public int ResolvedCount()
    {
        int n = 0;
        int i = 0;
        while (i < Entries.Length)
        {
            if (Entries[i].Status == "RESOLVED") { n = n + 1; }
            i = i + 1;
        }
        return n;
    }
}

public class ChemTransferCatalog
{
    public static ChemTransferItem ForTag(string tag)
    {
        if (tag == "M_CHEM_CHANGE_PHENOM") { return new ChemTransferItem("tr_chem_ch1_change_01", tag, "下列伴随发光放热或冒泡的现象，属于化学变化的是？", "白炽灯通电发光发热", "水沸腾冒出大量气泡", "镁条燃烧发出白光生成白色固体", 2, "化学变化本质是有新物质生成。", "物理回溯：物态变化无新物质"); }
        if (tag == "M_CHEM_PROP_VS_CHANGE") { return new ChemTransferItem("tr_chem_ch1_prop_01", tag, "下列对酒精的描述中，属于化学性质的是？", "酒精易挥发", "酒精具有可燃性（能燃烧）", "酒精灯里的酒精正在燃烧", 1, "“能燃烧”是在化学变化中表现的本领。", "辨析“性质”与“变化”"); }
        if (tag == "M_CHEM_CYLINDER_READ") { return new ChemTransferItem("tr_chem_ch1_cyl_01", tag, "用量筒量取 50 mL 水时俯视读数至 50 mL 停倒，实际量得体积？", "小于 50 mL", "大于 50 mL", "恰好等于 50 mL", 0, "俯视读数偏大，提前停倒故实际偏小。", "数学关联：误差反向关系"); }
        if (tag == "M_CHEM_AIR_MASS_VOL") { return new ChemTransferItem("tr_chem_ch2_airvol_01", tag, "空气中氮气约占 78%、氧气约占 21%，这里指的是？", "质量分数", "体积分数", "密度比", 1, "空气成分百分比均按体积分数计。", "数学关联：体积分数 21%"); }
        if (tag == "M_CHEM_AIR_O2_ERR") { return new ChemTransferItem("tr_chem_ch2_airo2_02", tag, "用木炭代替红磷测氧（烧杯装水），压强几乎不降的原因是？", "木炭不耗氧", "生成等体积 CO2 气体补足了瓶内压强", "木炭放热太少", 1, "消耗 O2 同时生成 CO2 导致缺乏压差。", "物理回溯：大气压压差 Δp"); }
        if (tag == "M_CHEM_SMOKE_MIST_CONCL") { return new ChemTransferItem("tr_chem_ch2_smoke_01", tag, "下列关于燃烧“实验现象”描述完全规范的是？", "红磷燃烧产生大量白雾", "铁丝燃烧生成四氧化三铁", "铁丝剧烈燃烧，火星四射，生成黑色固体", 2, "白烟为固体小颗粒，现象不可写生成物名。", "物理回溯：烟固雾液区分"); }
        if (tag == "M_CHEM_O2_FUEL") { return new ChemTransferItem("tr_chem_ch2_fuel_01", tag, "运载火箭携带液氢和液氧，液氧的作用是？", "作燃料（可燃性）", "作助燃剂（助燃性）", "作灭火保护气", 1, "氧气支持燃烧但本身不可燃。", "区分助燃性与可燃性"); }
        if (tag == "M_CHEM_CATALYST_YIELD") { return new ChemTransferItem("tr_chem_ch2_cat_01", tag, "等量双氧水甲加 MnO2、乙不加，完全反应后氧气总质量？", "甲远大于乙", "甲乙相等，仅甲反应更快", "乙不产生氧气", 1, "催化剂只改速率，不增加最终总产量。", "数学关联：斜率与平台终值"); }
        if (tag == "M_CHEM_SUCKBACK_ORDER") { return new ChemTransferItem("tr_chem_ch2_suck_01", tag, "加热高锰酸钾排水法制氧结束时，正确顺序是？", "先熄灯再撤导管", "先撤导管出水面，再熄灭酒精灯", "顺序无影响", 1, "防降温降压引起冷水倒吸炸裂试管。", "物理回溯：大气压压差倒吸"); }
        if (tag == "M_CHEM_WATER_CONTAINS_GAS") { return new ChemTransferItem("tr_chem_ch2_wat_01", tag, "电解水正极产氧、负极产氢（1:2），正确结论是？", "水由氢气和氧气组成", "水由氢元素和氧元素组成", "水分子含氢分子", 1, "水是纯净物，由氢、氧元素组成。", "元素守恒结论"); }
        if (tag == "M_CHEM_ATOM_DIVIDE_STATE") { return new ChemTransferItem("tr_chem_ch3_div_01", tag, "水沸腾变成水蒸气把壶盖顶起，微观上？", "水分子变大了很多倍", "水分子裂成氢氧原子", "单个水分子大小不变，分子间间隔增大", 2, "物理变化分子本身不变，仅间隔拉大。", "物理回溯：分子间隔"); }
        if (tag == "M_CHEM_MACRO_MICRO_MIX") { return new ChemTransferItem("tr_chem_ch3_mix_01", tag, "关于水的宏观组成与微观构成表述规范的是？", "水由两个氢原子和一个氧原子构成", "一个水分子由氢元素和氧元素组成", "水由氢、氧元素组成，一个水分子由 2 个氢原子和 1 个氧原子构成", 2, "宏观物质配元素，微观分子配原子。", "宏微双轨语法"); }
        if (tag == "M_CHEM_ELEM_COUNT_ATOM") { return new ChemTransferItem("tr_chem_ch3_elem_01", tag, "钠原子失 1 电子成 Na+，两者关系是？", "质子数同为 11，属同种元素，化学性质不同", "电子变了不再是钠元素", "质子数减为 10", 0, "质子数决定元素种类，最外层电子数决定化学性质。", "物理回溯：核式结构"); }
        if (tag == "M_CHEM_VALENCE_SUBSCRIPT") { return new ChemTransferItem("tr_chem_ch3_val_02", tag, "铝 +3 价、氧 -2 价，氧化铝化学式与相对分子质量是？", "AlO, 43", "Al2O3, 102", "Al3O2, 113", 1, "正负化合价代数和为 0，Mr=27×2+16×3=102。", "数学关联：最小公倍数"); }
        if (tag == "M_CHEM_IGNITION_POINT_LOWER") { return new ChemTransferItem("tr_chem_ch4_ign_01", tag, "用水扑灭木材火灾的主要原理表述最科学的是？", "水降低了木材的着火点", "水蒸发吸热使木材温度降至着火点以下", "水把木材变不可燃", 1, "着火点固有不可降，降低的是实际温度。", "物理回溯：蒸发吸热降温"); }
        if (tag == "M_CHEM_MASS_OPEN_LOST") { return new ChemTransferItem("tr_chem_ch4_mass_02", tag, "套气球密闭瓶内碳酸钠+盐酸反应后气球鼓大、示数略小，原因是？", "质量守恒定律失效了", "气球膨胀排开空气增多，空气浮力增大", "CO2 变成了零质量", 1, "向上空气浮力 ΔF_浮 = ρ_空 g ΔV 托举左盘。", "物理回溯：阿基米德浮力"); }
        if (tag == "M_CHEM_MASS_PHYS_APPLY") { return new ChemTransferItem("tr_chem_ch4_phys_01", tag, "下列现象能用“质量守恒定律”解释的是？", "10 g 冰化成 10 g 水", "5 g 盐溶于 95 g 水得 100 g 盐水", "2.4 g 镁燃烧结合 1.6 g 氧气生成 4.0 g 氧化镁", 2, "质量守恒定律仅适用于化学变化。", "物理回溯：质量物理属性"); }
        if (tag == "M_CHEM_EQ_UNBALANCED_ARROWS") { return new ChemTransferItem("tr_chem_ch4_eq_01", tag, "下列化学方程式书写完全规范的是？", "C + O2 ==(点燃)== CO2↑", "H2 + O2 ==(点燃)== H2O2", "4P + 5O2 ==(点燃)== 2P2O5", 2, "反应物已有气体不标 ↑，配平禁改下标。", "数学关联：最小公倍数配平"); }
        if (tag == "M_CHEM_CO2_ACID_DIRECT") { return new ChemTransferItem("tr_chem_ch5_acid_01", tag, "干燥紫色石蕊纸花放入干燥 CO2 集气瓶中，纸花将？", "立刻变红", "保持紫色不变（CO2 本身不能使石蕊变红）", "变成无色", 1, "是 CO2 与水生成的碳酸使石蕊变红。", "控制变量对照"); }
        if (tag == "M_CHEM_CO2_H2SO4_PASSIV") { return new ChemTransferItem("tr_chem_ch5_h2so4_01", tag, "实验室不用块状大理石和稀硫酸制 CO2 的根本原因是？", "两者不反应", "生成微溶 CaSO4 包裹大理石表面阻止反应继续", "反应太剧烈", 1, "微溶硫酸钙形成钝化层使产气骤停。", "曲线迅速走平判读"); }
        if (tag == "M_CHEM_CO2_COLLECT_METHOD") { return new ChemTransferItem("tr_chem_ch5_app_02", tag, "向上排空气法收集 CO2 时，检验是否集满的正确操作是？", "燃着木条伸入瓶底", "燃着木条放在集气瓶口处看是否熄灭", "倒入澄清石灰水", 1, "验满放瓶口，澄清石灰水用于检验是否为 CO2。", "物理回溯：气体密度与压强"); }
        // Grade 9 Spring (16 G9B tags)
        if (tag == "M_CHEM_ALLOY_PURE_HARD") { return new ChemTransferItem("tr_chem_ch6_alloy_01", tag, "黄铜片与纯铜片互相刻画，纯铜片留下明显划痕，说明合金？", "硬度比组分纯金属大、熔点一般更低", "硬度更小、熔点更高", "属于纯净物", 0, "合金异径原子阻滞滑移，一般硬度更大、熔点更低。", "物理回溯：材料硬度属性"); }
        if (tag == "M_CHEM_FE_HCL_FECL3") { return new ChemTransferItem("tr_chem_ch6_fe_01", tag, "铁钉投入稀盐酸反应生成物与溶液颜色正确的是？", "FeCl3，黄色溶液", "FeCl2 + H2↑，浅绿色溶液", "不反应", 1, "铁单质参与置换反应一律生成 +2 价浅绿色亚铁盐。", "铁单质置换价态规律"); }
        if (tag == "M_CHEM_METAL_PRIORITY") { return new ChemTransferItem("tr_chem_ch6_prio_01", tag, "向 Cu(NO3)2 与 AgNO3 混合液加少量铁粉，过滤后滤渣最先出现？", "只有 Cu", "只有 Ag", "Fe 和 Cu", 1, "活动性表上 Fe 距 Ag 更远，优先置换出 Ag。", "金属活动性距远优先"); }
        if (tag == "M_CHEM_RUST_WATER_ONLY") { return new ChemTransferItem("tr_chem_ch6_rust_01", tag, "铁制品生锈必须同时具备的条件是？", "只需接触水", "同时接触水和氧气", "只需接触干燥空气", 1, "铁生锈需要水与氧气共同作用，缺一不可。", "控制变量三管对照"); }
        if (tag == "M_CHEM_SOLUTION_COLORLESS") { return new ChemTransferItem("tr_chem_ch7_col_01", tag, "关于溶液特征的说法正确的是？", "溶液一定无色透明", "硫酸铜溶液呈蓝色，但均一稳定属于溶液", "泥水属于溶液", 1, "溶液核心特征是均一、稳定、混合物，可以有颜色。", "常见有色溶液辨析"); }
        if (tag == "M_CHEM_SATURATED_CONC") { return new ChemTransferItem("tr_chem_ch7_sat_01", tag, "20 ℃ 时 100 g 水溶 0.165 g Ca(OH)2 即饱和，说明？", "饱和溶液一定是浓溶液", "饱和溶液也可能是极稀溶液", "稀溶液一定不饱和", 1, "饱和与否取决于溶解度，与浓稀没有必然等价关系。", "饱和与浓稀辨析"); }
        if (tag == "M_CHEM_SOLUBILITY_UNITS") { return new ChemTransferItem("tr_chem_ch7_sol_01", tag, "20 ℃ NaCl 溶解度为 36 g，其饱和溶液溶质质量分数列式为？", "36 / 100 × 100%", "36 / (100 + 36) × 100%", "100 / 36 × 100%", 1, "溶解度基准为 100 g 溶剂，故饱和质量分数 w = S/(100+S)。", "数学关联：分母 100+S"); }
        if (tag == "M_CHEM_PREP_SOL_ERR") { return new ChemTransferItem("tr_chem_ch7_prep_01", tag, "配制 6% 盐水量水时俯视读数，最终溶质质量分数会？", "偏大（实际量水偏少）", "偏小", "不变", 0, "俯视量水使溶剂偏少，分母变小导致 w 偏大；装瓶洒出 w 不变。", "物理回溯：量筒误差与均一性"); }
        if (tag == "M_CHEM_EVAP_DRY_STOP") { return new ChemTransferItem("tr_chem_ch7_evap_01", tag, "粗盐提纯蒸发结晶操作中，正确的停止加热时机是？", "水分完全蒸干烧焦为止", "蒸发皿中出现较多固体时即熄灯，利用余热蒸干", "刚冒热气就熄灯", 1, "余热蒸干可防止局部过热导致固体爆溅。", "防过热爆溅安全规范"); }
        if (tag == "M_CHEM_PH_ACID_STRENGTH") { return new ChemTransferItem("tr_chem_ch8_ph_01", tag, "用蒸馏水润湿的 pH 试纸测稀盐酸（pH=2）和 NaOH（pH=12），结果？", "测酸偏大、测碱偏小", "测酸偏小、测碱偏大", "均无误差", 0, "润湿相当于稀释，酸碱性均减弱向 pH=7 靠拢。", "pH 稀释误差方向"); }
        if (tag == "M_CHEM_CONC_H2SO4_DILUTE") { return new ChemTransferItem("tr_chem_ch8_h2so4_01", tag, "实验室稀释浓硫酸的正确安全操作是？", "把水慢慢倒入浓硫酸", "把浓硫酸沿器壁慢慢注入水中并不断搅拌", "在量筒内直接稀释", 1, "浓硫酸密度大且溶水剧烈放热，必须酸入水不断搅拌。", "物理回溯：密度与散热"); }
        if (tag == "M_CHEM_NEUTRAL_NO_SIGN") { return new ChemTransferItem("tr_chem_ch8_neut_01", tag, "NaOH 与稀盐酸混合无明显沉淀或气泡，下列最能证明发生中和反应的是？", "滴酚酞由红褪无色、pH 骤降过 7 且温度升高", "肉眼看不到气泡说明没反应", "溶液质量变轻", 0, "中和反应放热并伴随 pH 突变，微观实质为 H+ + OH- == H2O。", "数字化 pH-V 与温度传感"); }
        if (tag == "M_CHEM_NA2CO3_ALKALI") { return new ChemTransferItem("tr_chem_ch8_soda_01", tag, "纯碱 Na2CO3 水溶液使酚酞变红，按物质组成它属于？", "碱", "盐（显碱性的盐）", "氧化物", 1, "Na2CO3 由金属离子 Na+ 和酸根离子 CO₃²- 构成，属盐非碱。", "离子组成决定分类"); }
        if (tag == "M_CHEM_METATHESIS_COND") { return new ChemTransferItem("tr_chem_ch8_meta_01", tag, "把 NaCl 溶液与 KNO3 溶液混合，能否发生复分解反应？", "能，交换离子即可", "不能，无沉淀 ↓、气体 ↑ 或水 H2O 生成", "会剧烈冒泡", 1, "复分解反应必须生成沉淀、气体或水之一使自由离子减少。", "复分解三条件判据"); }
        if (tag == "M_CHEM_PURIFY_NEW_IMPURITY") { return new ChemTransferItem("tr_chem_ch8_pur_01", tag, "除去 NaCl 溶液中少量 Na2CO3 的最佳除杂试剂是？", "稀硫酸", "适量稀盐酸", "硝酸银溶液", 1, "稀硫酸引新杂 Na2SO4，AgNO3 耗主成分 NaCl，适量稀盐酸达标。", "除杂不增不减易分三红线"); }
        return new ChemTransferItem("tr_chem_ch9_org_01", "M_CHEM_ORGANIC_CO2", "下列含碳物质中，按化学分类属于无机化合物的是？", "甲烷 CH4", "乙醇 C2H5OH", "二氧化碳 CO2 与碳酸钙 CaCO3", 2, "CO、CO2、H2CO3 与碳酸盐虽含碳但性质与无机物相似，归为无机物。", "有机/无机例外清单");
    }
}
