module Aero.Physics.Kit;

// Synchronized Lesson Q&A + Structured Pitfalls + Anti-Spoiler Socratic Hints + Grade-8 Spring Interactive Tutor Catalog.
// Covers all 22 Grade-8 Fall lessons, all 21 Grade-8 Spring lessons, and all 18 Grade-8 Spring misconception tags.
public class LessonQaCatalog
{
    // Grade-8 Fall (Ch1..Ch5, indices 0..21): concise high-frequency classroom FAQ & misconception checkpoint.
    public static string FallLessonQa(int sec)
    {
        if (sec == 0) { return "随堂答疑：1) 敲得更重声速会变快吗？不会，声速只看介质和温度（15 °C 空气 340 m/s）。2) 捏住音叉停振后余音立刻消失吗？新声音停止产生，已发出的声波仍在传播。"; }
        if (sec == 1) { return "随堂答疑：1) 敲玻璃瓶 vs 吹瓶口为何相反？敲瓶是瓶和水柱振动，水越多音调越低；吹瓶口是空气柱振动，水越多空气柱越短音调越高。2) 示波器读图：疏密定音调，高低定响度，轮廓毛刺定音色。"; }
        if (sec == 2) { return "随堂答疑：给同学戴耳罩能让窗边声级计示数下降吗？不能！耳罩只在人耳接收端减弱入耳声，窗外声源和窗边声场本身并未改变。"; }
        if (sec == 3) { return "随堂答疑：振幅拉满的 40000 Hz 超声波人耳能听到吗？不能，能否听到首先取决于频率是否在 20–20000 Hz 之间，振幅只决定响度；声呐测海深别忘除以 2。"; }
        if (sec == 4) { return "随堂答疑：白光串联通过红滤片和蓝滤片为什么不是紫光？色光叠加是加法（红+蓝=品红），而串联滤片是过滤交集（红片挡蓝光、蓝片挡红光，最终几乎无光透过）。"; }
        if (sec == 5) { return "随堂答疑：为什么树荫下的圆形亮斑不是树叶缝隙的影子？树叶间小缝相当于小孔，亮斑是太阳经小孔成的倒立实像，像形由太阳决定，与孔形无关。"; }
        if (sec == 6) { return "随堂答疑：离平面镜越远觉得像越小，像真缩小了吗？没有！标尺测得的几何像高始终等于物高，人眼觉得变小是因为远距离导致视角张角变小。"; }
        if (sec == 7) { return "随堂答疑：1) 能不能说「入射角等于反射角」？因果顺序应说「反射角等于入射角」。2) 折转右纸板光迹消失，说明反射停止了吗？反射仍在原平面内，只是纸板离开了反射光线所在平面。"; }
        if (sec == 8) { return "随堂答疑：光从水斜射入空气时，折射角比入射角大还是小？更大！牢记「空气中的角总是更大」，池底石头因此看起来比实际更浅。"; }
        if (sec == 9) { return "随堂答疑：凸透镜焦距越短，对光的会聚本领越强还是越弱？越强！因为平行光在更短距离内就被偏折汇聚到了焦点。"; }
        if (sec == 10) { return "随堂答疑：1) 挡住上半块凸透镜像缺一半吗？像仍完整只是变暗，因为下半块透镜仍能让物点光线汇聚到同一像点。2) u < f 光屏接不到像怎么办？移走光屏，从光屏一侧透过透镜直接观察正立放大虚像。"; }
        if (sec == 11) { return "随堂答疑：近视眼和远视眼怎样快速区分矫正镜片？近视眼成像在视网膜前（会聚过早），须用凹透镜先发散；远视眼成像在视网膜后（会聚太晚），须用凸透镜先会聚。"; }
        if (sec == 12) { return "随堂答疑：验钞机发出的淡紫色光是紫外线吗？不是！紫外线肉眼不可见，看到的是伴随的少量可见紫光或钞票荧光粉受激后发出的可见光。"; }
        if (sec == 13) { return "随堂答疑：没甩过的 38.5 °C 体温计测 37.0 °C 和 39.2 °C 各显多少？因缩口只升不降，测 37.0 °C 仍停在 38.5 °C，测 39.2 °C 则正常升至 39.2 °C。"; }
        if (sec == 14) { return "随堂答疑：1) 为什么小试管水到 100 °C 不沸腾？内外同温 ΔT=0 无热流传入，缺「继续吸热」条件。2) 壶口与冰棍白气都是水蒸气吗？都不是，都是液化小水滴（壶口透明缝才是水蒸气）。"; }
        if (sec == 15) { return "随堂答疑：0 °C 冰水混合物持续加热却不升温，热量消失了吗？没有！吸收的热量全部用于拆散冰的规则晶格（转化为内能中的分子势能），不提高分子平均动能。"; }
        if (sec == 16) { return "随堂答疑：1) 碘升华实验为何不用酒精灯直烤？明火约 500 °C 高于碘熔点 113.5 °C 会先熔化干扰结论，80 °C 水浴可铁证直接升华。2) 干冰舞台白雾是 CO2 吗？是空气中水蒸气遇冷液化的小水滴。"; }
        if (sec == 17) { return "随堂答疑：太阳能海水淡化器为何涂黑底部且用倾斜玻璃盖？黑底吸热强加速海水蒸发，倾斜玻璃盖让内壁液化的淡水珠顺坡滑落到收集杯，与盐分彻底分离。"; }
        if (sec == 18) { return "随堂答疑：机械停表怎么避免错读 30 秒？先盯内圈小盘分针：未过半分钟刻度线时大盘读 0–30 s，已过半分钟刻度线时大盘读 30–60 s；多次平均不能纠正操作错误。"; }
        if (sec == 19) { return "随堂答疑：1) 测斜面后半程平均速度能从中点静止放手吗？不能！真实滑行到中点已有初速，须用 t_后 = t_总 − t_前。2) 中途停留算进总时间吗？必须算进总时间。"; }
        if (sec == 20) { return "随堂答疑：看到水平直线就一定是匀速吗？大错！先盯死纵轴：s-t 水平线表示路程不变（静止），v-t 非零水平线才表示速度不变（匀速直线运动）。"; }
        if (sec == 21) { return "随堂答疑：追及问题怎样不易列错方程？把慢车设为参照物（看作静止），快车以相对速度差 (v_快 − v_慢) 追赶初始间距，直接用 Δs ÷ Δv 即可求得时间。"; }
        return "";
    }

    // Concise 2-bullet misconception pitfalls card for Grade-8 Fall (0..21) right-hand hero focus card.
    public static string FallPitfalls(int sec)
    {
        if (sec == 0) { return "• 避坑 1：用力敲鼓只增大响度，不加快声速（声速只看介质和温度）。\n• 避坑 2：停振只停止发新声，此前发出的声波仍在空气中继续传播。"; }
        if (sec == 1) { return "• 避坑 1：波形越高是响度大，越密才是音调高，轮廓毛刺才是音色。\n• 避坑 2：敲瓶水越多音调越低；吹瓶口水越多空气柱越短、音调越高。"; }
        if (sec == 2) { return "• 避坑 1：悦耳音乐若打扰他人休息同样属于噪声。\n• 避坑 2：戴耳罩只在接收端降噪，不会让窗边声级计读数下降。"; }
        if (sec == 3) { return "• 避坑 1：听不见不代表没振动，超/次声调大振幅人耳仍听不到。\n• 避坑 2：声呐测海深计时是往返时间，算深度务必除以 2。"; }
        if (sec == 4) { return "• 避坑 1：红裙在纯绿/蓝光下无红光可反射，呈现黑色而非变绿/紫。\n• 避坑 2：串联红蓝滤光片是过滤交集（几乎无光），不是色光叠加。"; }
        if (sec == 5) { return "• 避坑 1：小孔成像像形由物体决定，与小孔形状无关。\n• 避坑 2：树荫圆形亮斑是太阳实像，不是树叶缝隙的影子。"; }
        if (sec == 6) { return "• 避坑 1：远离平面镜觉得像变小只是视角变小，像高始终等于物高。\n• 避坑 2：平面镜成虚像，镜后放光屏直接看光屏承接不到像。"; }
        if (sec == 7) { return "• 避坑 1：入射角是从 0° 法线量起，与镜面夹角互余（之和 90°）。\n• 避坑 2：镜面旋转 Δθ 反射光转 2Δθ；折纸板光迹消失并非反射停止。"; }
        if (sec == 8) { return "• 避坑 1：折射不一定都向法线靠拢，永远记住「空气中的角更大」。\n• 避坑 2：岸上看池水变浅、水中看岸上变高，均由折射虚像引起。"; }
        if (sec == 9) { return "• 避坑 1：焦距越短的凸透镜折光本领越强，而非越弱。\n• 避坑 2：凹透镜对光起发散作用，但发散后光线仍可能未完全张开。"; }
        if (sec == 10) { return "• 避坑 1：遮挡半块凸透镜，屏上像依然完整只是亮度减半。\n• 避坑 2：u < f 成虚像光屏接不到，必须人眼透过透镜在同侧观察。"; }
        if (sec == 11) { return "• 避坑 1：近视眼像成在视网膜前，配凹透镜发散推后；远视配凸透镜。\n• 避坑 2：投影仪投幕需倒立放大实像（f<u<2f），放大镜看虚像（u<f）。"; }
        if (sec == 12) { return "• 避坑 1：红外线与紫外线均不可见，验钞机淡紫光不是紫外线本身。\n• 避坑 2：遥控与热成像用红外线，杀菌与荧光防伪用紫外线。"; }
        if (sec == 13) { return "• 避坑 1：体温计有缩口只能升不能自动降，测前忘甩会偏高停留在原值。\n• 避坑 2：读数视线须与液柱顶端相平，俯视偏大、仰视偏小。"; }
        if (sec == 14) { return "• 避坑 1：达到 100 °C 不一定沸腾，套杯内外同温 ΔT=0 无法继续吸热。\n• 避坑 2：凡肉眼可见的「白气」都是液化小水滴，水蒸气无色透明看不见。"; }
        if (sec == 15) { return "• 避坑 1：晶体熔化持续吸热但温度不变，热量用于拆晶格而非升温。\n• 避坑 2：石蜡等非晶体边吸热边软化升温，T-t 图没有水平平台。"; }
        if (sec == 16) { return "• 避坑 1：碘升华须用 80 °C 热水浴（低于熔点 113.5 °C）防先熔化。\n• 避坑 2：干冰白雾不是 CO2 气体，而是空气水蒸气遇冷液化的小水滴。"; }
        if (sec == 17) { return "• 避坑 1：霜/窗花是凝华放热，露/雾是液化放热，切勿混为一谈。\n• 避坑 2：淡化器黑底吸热加速蒸发，斜盖便于液化水珠滑落收集。"; }
        if (sec == 18) { return "• 避坑 1：机械停表先看小盘过不过半分钟线，决定大盘读 0–30 s 还是 30–60 s。\n• 避坑 2：多次平均可减小随机误差，不能消除漏减起点的读数错误。"; }
        if (sec == 19) { return "• 避坑 1：等路程求平均速度绝不可用 (v1+v2)/2，须用总路程÷总时间。\n• 避坑 2：斜面测后半程不可从中点静止释放，中途停留须计入总时间。"; }
        if (sec == 20) { return "• 避坑 1：先盯死纵轴：s-t 水平线表示静止，v-t 非零水平线才表示匀速。\n• 避坑 2：算某段平均速度要用该段 Δs / Δt，不能直接拿累计路程除时间。"; }
        if (sec == 21) { return "• 避坑 1：说动与静必须指明参照物，不能选研究对象自身作参照物。\n• 避坑 2：同向行驶快车乘客看慢车是在向后退，相对速率为两速之差。"; }
        return "";
    }

    // 3 clickable classroom Q&A question chips for Grade-8 Fall (0..21).
    public static string[] FallQaChips(int sec)
    {
        if (sec == 0) { return "重敲声速会变快吗？|捏停音叉余音立即消失吗？|为什么真空不能传声？".Split("|"); }
        if (sec == 1) { return "敲瓶和吹瓶为什么相反？|波峰高和波峰密怎么分？|同音高怎么辨别乐器？".Split("|"); }
        if (sec == 2) { return "戴耳罩声级计读数会降吗？|音乐也会变成噪声吗？|三环节控噪怎么区分？".Split("|"); }
        if (sec == 3) { return "超声调大响度能听见吗？|声呐测深为什么除以2？|次声和超声有什么用？".Split("|"); }
        if (sec == 4) { return "红绿蓝滤片串联透什么光？|绿光下红裙为什么变黑？|三棱镜谁偏折最大？".Split("|"); }
        if (sec == 5) { return "三角孔成的像会变三角吗？|树荫圆斑是像还是影？|孔拉大为什么变模糊？".Split("|"); }
        if (sec == 6) { return "离镜远像真的变小了吗？|光屏为什么接不到虚像？|走近30cm物像距减多少？".Split("|"); }
        if (sec == 7) { return "入射角从镜面还是法线量？|镜面转10°反射光转几度？|折纸板后反射停止了吗？".Split("|"); }
        if (sec == 8) { return "水入空气向法线偏折吗？|池底为什么看起来变浅？|垂直入射方向变吗？".Split("|"); }
        if (sec == 9) { return "焦距越短折光越强吗？|三条特殊光线怎么画？|凹透镜焦距是虚焦点吗？".Split("|"); }
        if (sec == 10) { return "挡住半块透镜像缺一半吗？|u<f为什么屏接不到像？|u=2f和u=f有什么作用？".Split("|"); }
        if (sec == 11) { return "近视远视分别配什么镜？|相机和投影仪物距怎么分？|望远镜物镜焦距更长吗？".Split("|"); }
        if (sec == 12) { return "验钞紫光是紫外线吗？|热成像仪接收什么辐射？|红外紫外谁用于杀菌？".Split("|"); }
        if (sec == 13) { return "没甩的体温计测低温显多少？|俯视仰视哪个读数偏大？|温度计触杯底为什么不准？".Split("|"); }
        if (sec == 14) { return "套杯100°C为什么不沸腾？|白气到底是不是水蒸气？|沸腾前后气泡怎么变化？".Split("|"); }
        if (sec == 15) { return "熔化不升温热量去哪了？|晶体和非晶体曲线差在哪？|熄火后冰还会继续化吗？".Split("|"); }
        if (sec == 16) { return "碘升华为何用80°C水浴？|舞台干冰白雾是CO2吗？|霜和结冰路径差在哪？".Split("|"); }
        if (sec == 17) { return "淡化器为何涂黑且斜盖？|晨雾散去是吸热还是放热？|六态变化哪三个吸热？".Split("|"); }
        if (sec == 18) { return "停表如何避免错读30秒？|零刻度磨损怎么准确测？|多次平均能纠错吗？".Split("|"); }
        if (sec == 19) { return "等路程能用(v1+v2)/2吗？|后半程为何不能中点放手？|停留时间算进总时间吗？".Split("|"); }
        if (sec == 20) { return "s-t和v-t水平线差在哪？|怎么读懂频闪残影？|2-5s静止段平均速度是多少？".Split("|"); }
        return "追及问题怎么切参照物？|快车看慢车往哪边动？|相对静止要满足什么？".Split("|");
    }

    public static int FallCapstoneForSection(int sec)
    {
        if (sec < 4) { return sec == 1 ? 6 : 1; }
        if (sec < 8) { return 2; }
        if (sec < 13) { return sec == 11 ? 7 : 3; }
        if (sec < 18) { return sec == 16 ? 8 : 4; }
        return 5;
    }

    // Anti-spoiler diagnostic hint when a student picks a wrong option in G8A synchronized lessons.
    public static string FallWrongHint(int sec, int phase, int choice)
    {
        FallLesson l = FallLesson.At(sec);
        if (l == null) { return "再对照左侧观察证据想一想，不要急着猜答案。"; }
        string stepCue = phase == 0
            ? "先别急！回到左侧「对照观察」切换三组条件，看看哪一个物理量保持不变、哪一个真正变了。"
            : "这一步需要迁移应用：先核对题干里的物理量和公式条件，再结合左侧「核心规律与避坑」重新推导。";
        string specific = (l.Practice != null && l.Practice.Length > 2) ? l.Practice[2] : "";
        return "【苏格拉底提示】" + stepCue + (specific != "" ? (" 线索：" + specific) : "");
    }

    // Grade-8 Spring (Ch6..Ch10, indices 0..20): concise high-frequency classroom FAQ & misconception checkpoint.
    public static string SpringLessonQa(int sec)
    {
        if (sec == 0) { return "随堂答疑：1) 物体带到月球天平还能用吗？能！等臂天平两边受重力同比例变为 1/6 仍能平衡，测出质量不变。2) 左码右物放反了怎么办？真实质量 m_物 = m_码 − m_游。"; }
        if (sec == 1) { return "随堂答疑：为什么铁棒切半密度不变，而氧气瓶放掉一半氧气密度减半？铁棒切半时 m 与 V 同减半；钢瓶容积 V 固定不变、气体质量减半，故剩余氧气密度减半。"; }
        if (sec == 2) { return "随堂答疑：测密度误差怎么秒判？紧盯 ρ = m/V：石块先排后称挂水膜→分子 m 偏大→ρ 偏大；挂气泡→分母 V 偏大→ρ 偏小；盐水倒出杯壁挂残液→分母 V 偏小→ρ 偏大。"; }
        if (sec == 3) { return "随堂答疑：物理属性和化学性质怎么区分？硬度、导电、导热、弹性、磁性、密度都无需生成新物质，属于物理属性。"; }
        if (sec == 4) { return "随堂答疑：测力计左右两端各用 5 N 拉力对拉，示数是 10 N 还是 5 N？是 5 N！一端相当于固定在墙上提供反作用力，测力计只显示挂钩端所受拉力 5 N。"; }
        if (sec == 5) { return "随堂答疑：斜面上木块的重力和支持力是一对平衡力吗？不是！重力竖直向下，支持力垂直斜面向上，两力甚至不在同一直线上。"; }
        if (sec == 6) { return "随堂答疑：1) 加速拉木块拉力变大，滑动摩擦力变大吗？不变，多余拉力用来产生加速。2) 为什么拉下方木板、固定测力计更好？木块始终静止平衡，不必费力保持匀速拉动即可准确读数。"; }
        if (sec == 7) { return "随堂答疑：拔河比赛甲队赢了，是因为甲队拉绳子的力比乙队大吗？不是！两队对绳的拉力（轻绳平衡）及人与绳的相互作用力大小相等，取胜关键在于甲队脚底与地面的最大静摩擦力更大。"; }
        if (sec == 8) { return "随堂答疑：快速区分平衡力与相互作用力看哪两招？第一招看受力物体（同体是平衡力，异体是相互作用力）；第二招「撤接触面」，同步消失的是相互作用力。"; }
        if (sec == 9) { return "随堂答疑：牛顿第一定律能直接通过实验验证吗？不能！现实中绝对零摩擦不存在，是在毛巾/棉布/光滑轨道实验基础上通过科学推理（外推 μ→0）得出的。"; }
        if (sec == 10) { return "随堂答疑：为什么汽车限速还要限载？限载是控制质量从而限制惯性大小；限速虽不改变惯性，但速度越大刹车距离按 v² 激增，且急刹靠安全带、追尾靠头枕防护。"; }
        if (sec == 11) { return "随堂答疑：什么时候固体对接触面的压力才刚好等于重力？只有「水平面自由放置且没有其他竖直外力」时 F_压 = G；斜面、手按或压墙时都不等于重力。"; }
        if (sec == 12) { return "随堂答疑：为什么细长管装很少的水却能撑破木桶？液体压强 p = ρgh 只看密度和竖直深度 h，细管大幅抬高液面深度 h，桶底压强骤增与水总重无关。"; }
        if (sec == 13) { return "随堂答疑：1) 吸管喝水靠「嘴的吸力」吗？错，是吸走管内空气降低内压，外界大气压把饮料压上来。2) 高铁站台为何划安全线？列车高速驶过空气流速大、压强小，外侧大气压会把人推向列车。"; }
        if (sec == 14) { return "随堂答疑：1) 潜水员越潜越深，水压和浮力怎么变？水压 p=ρgh 越来越大，但完全浸没后 V_排 不变，浮力保持恒定。2) 溢水杯未装满会使测得 G_排 偏小，无法与 F_浮 相等。"; }
        if (sec == 15) { return "随堂答疑：冰块漂浮在纯水中和浓盐水中融化，液面分别怎么变？纯水中 V_化水 = m/ρ_水 = V_排，液面不变；浓盐水中 ρ_盐水 > ρ_水，V_化水 = m/ρ_水 > m/ρ_盐水 = V_排，液面上升！"; }
        if (sec == 16) { return "随堂答疑：怎样一眼区分分子热运动和机械运动？分子极小肉眼绝不可见，花香、糖溶、墨水扩散是分子热运动；肉眼能看到的灰尘飞舞、炊烟飘散都是宏观机械运动。"; }
        if (sec == 17) { return "随堂答疑：甲吸引乙，能断定乙一定带电吗？不能！带电体既能吸引异种电荷，也能通过静电感应吸引电中性的轻小物体；只有「相互排斥」才能肯定两物体都带同种电荷。"; }
        if (sec == 18) { return "随堂答疑：原子核体积很小，那原子的质量主要集中在哪里？几乎全部集中在原子核（质子和中子）上，核外电子质量极小。"; }
        if (sec == 19) { return "随堂答疑：八大行星由近及远怎么记？水、金、地、火、木、土、天、海；其中水星离太阳最近，木星体积和质量最大。"; }
        if (sec == 20) { return "随堂答疑：为什么说「光年」不是时间单位？光年 = 光速 × 1 年，本质是路程（长度单位，约 9.46×10¹⁵ m），用于计量浩瀚的星际距离。"; }
        return "";
    }

    // Concise 2-bullet misconception pitfalls card for Grade-8 Spring (0..20).
    public static string SpringPitfalls(int sec)
    {
        if (sec == 0) { return "• 避坑 1：捏扁、冰化水、带到月球均不改变质量，仅改变形状/体积/重力。\n• 避坑 2：游码读左端刻度；误放左码右物时 m_物 = m_码 − m_游。"; }
        if (sec == 1) { return "• 避坑 1：固液体切半时 m 与 V 同减半、ρ 不变；钢瓶放气 V 不变、ρ 减半。\n• 避坑 2：鉴别空心球看平均密度是否小于实心材料密度。"; }
        if (sec == 2) { return "• 避坑 1：石块先排后称挂水膜使分子 m 偏大 → ρ 偏大；挂气泡使 V 偏大 → ρ 偏小。\n• 避坑 2：盐水杯壁挂残液使分母 V 偏小 → ρ 偏大，须用差量法消除。"; }
        if (sec == 3) { return "• 避坑 1：工程选材须综合权衡导热/导电/硬度/弹性/密度等多维属性。\n• 避坑 2：物理属性不涉及化学变化与新物质生成。"; }
        if (sec == 4) { return "• 避坑 1：测力计两端各拉 5 N 示数仍为 5 N，不是 10 N。\n• 避坑 2：弹性限度内伸长量 Δx 与拉力成正比，不是弹簧总长成正比。"; }
        if (sec == 5) { return "• 避坑 1：斜面上重力始终竖直向下（垂直水平面），绝不是垂直斜面。\n• 避坑 2：G = mg 须注意题目约定 g = 10 还是 9.8 N/kg。"; }
        if (sec == 6) { return "• 避坑 1：拉得快不增大滑动摩擦力，多余拉力用来产生加速。\n• 避坑 2：摩擦力可作动力（人走路静摩擦向前）；拉下方木板无需匀速。"; }
        if (sec == 7) { return "• 避坑 1：鸡蛋碰石头受力一样大，碎裂是因为蛋壳承受极限小。\n• 避坑 2：相互作用力分属两物体，永远不能相互抵消。"; }
        if (sec == 8) { return "• 避坑 1：平衡力作用在同一物体上，相互作用力作用在两个物体上。\n• 避坑 2：撤掉桌面支持力与压力同步消失，地球给书的重力仍在。"; }
        if (sec == 9) { return "• 避坑 1：力不是维持运动的原因，阻力才是让小车停下的原因。\n• 避坑 2：牛顿第一定律由实验加科学推理外推得出，不可直接实测。"; }
        if (sec == 10) { return "• 避坑 1：严禁说「受到惯性/惯性力」，惯性是属性不是力。\n• 避坑 2：惯性只由质量决定与速度无关；急刹护安全带、追尾护头枕。"; }
        if (sec == 11) { return "• 避坑 1：压力不一定等于重力，斜面上 F_压 = G cosθ < G，压墙与重力无关。\n• 避坑 2：算 p = F/S 务必把面积 cm² 换算成 m²（1 cm² = 10⁻⁴ m²）。"; }
        if (sec == 12) { return "• 避坑 1：液体压强 p = ρgh 与容器形状、底面积及总水重无关。\n• 避坑 2：深度 h 指自由液面到该点的竖直距离；U 形管测前先按膜检漏。"; }
        if (sec == 13) { return "• 避坑 1：吸管和吸盘没有「吸力」，都是降低内压靠外界大气压压紧。\n• 避坑 2：流体中流速越大的位置压强越小（机翼升力与站台安全线）。"; }
        if (sec == 14) { return "• 避坑 1：完全浸没后再下沉，水压增大但 V_排 不变，浮力保持恒定。\n• 避坑 2：溢水杯未装满至溢水口会导致测得 G_排 小于 F_浮。"; }
        if (sec == 15) { return "• 避坑 1：浮力大小看 ρ_液 与 V_排，漂浮木塞浮力可能远小于沉底铁块。\n• 避坑 2：船石抛水液面下降；冰在纯水融化不变、在浓盐水融化液面上升。"; }
        if (sec == 16) { return "• 避坑 1：肉眼可见的灰尘飞舞是气流推动的机械运动，不是分子热运动。\n• 避坑 2：分子间引力与斥力始终同时存在，并非只存在其中一种。"; }
        if (sec == 17) { return "• 避坑 1：摩擦起电没有创造新电荷，本质是电子转移、总电荷守恒。\n• 避坑 2：两物相吸可能一物不带电（静电感应），只有相斥能肯定都带电。"; }
        if (sec == 18) { return "• 避坑 1：原子核体积极小却集中了原子几乎全部质量。\n• 避坑 2：尺度从大到小：分子 > 原子 > 原子核 > 质子/中子 > 夸克。"; }
        if (sec == 19) { return "• 避坑 1：区分恒星（太阳）、行星（八大行星）与卫星（月球）。\n• 避坑 2：从地心说到日心说体现科学模型随精确观测证据不断修正。"; }
        if (sec == 20) { return "• 避坑 1：「光年」是长度单位（光走一年的距离），绝不是时间单位。\n• 避坑 2：宇宙没有固定绝对中心，星系红移是宇宙膨胀的重要证据。"; }
        return "";
    }

    // 3 clickable classroom Q&A chips for Grade-8 Spring (0..20).
    public static string[] SpringQaChips(int sec)
    {
        if (sec == 0) { return "月球上天平还能用吗？|左码右物怎么算质量？|冰化水质量变吗？".Split("|"); }
        if (sec == 1) { return "为什么氧气瓶放气密度减半？|切半后斜率变吗？|怎么鉴别空心球？".Split("|"); }
        if (sec == 2) { return "水膜和气泡分别怎么偏？|盐水挂壁残液怎么消除？|怎么秒判误差方向？".Split("|"); }
        if (sec == 3) { return "物理属性和化学性质差在哪？|锅柄和弹簧怎么选材？|金刚石利用什么属性？".Split("|"); }
        if (sec == 4) { return "两端各拉5N示数是10N吗？|倒置测力计读数偏大吗？|超限度会怎样？".Split("|"); }
        if (sec == 5) { return "斜面重力和支持力平衡吗？|重锤线利用什么原理？|g=9.8和10怎么切？".Split("|"); }
        if (sec == 6) { return "拉得快滑动摩擦会变大吗？|为什么要拉下方木板？|走路静摩擦朝哪边？".Split("|"); }
        if (sec == 7) { return "拔河赢了是拉力更大吗？|鸡蛋碰石头谁受力大？|为什么不能相互抵消？".Split("|"); }
        if (sec == 8) { return "平衡力和相互作用怎么分？|撤桌面哪个力还在？|剪断纸片证明什么？".Split("|"); }
        if (sec == 9) { return "牛一能直接实验验证吗？|小车停下是没力了吗？|为什么同一高度释放？".Split("|"); }
        if (sec == 10) { return "为什么不能说惯性力？|车速翻倍惯性变大吗？|安全带和头枕各护什么？".Split("|"); }
        if (sec == 11) { return "压力什么时候等于重力？|压竖直墙压力看什么？|面积单位怎么换算？".Split("|"); }
        if (sec == 12) { return "细管少水为何能裂桶？|U形管漏气怎么自检？|深度h从哪量起？".Split("|"); }
        if (sec == 13) { return "吸管喝水真的靠吸力吗？|机翼升力怎么产生的？|站台安全线什么原理？".Split("|"); }
        if (sec == 14) { return "浸没越深浮力会变大吗？|溢水杯没满有什么误差？|怎么看F浮-h曲线平台？".Split("|"); }
        if (sec == 15) { return "纯水和盐水融冰液面怎么变？|船石抛水液面为何降？|密度计刻度为何下密？".Split("|"); }
        if (sec == 16) { return "灰尘飞舞为什么不是热运动？|冷热水扩散说明什么？|分子引力斥力共存吗？".Split("|"); }
        if (sec == 17) { return "相吸一定带异种电荷吗？|摩擦创造了新电荷吗？|验电器是什么原理？".Split("|"); }
        if (sec == 18) { return "原子质量主要集中在哪？|各微粒带什么电？|微观尺度怎么排序？".Split("|"); }
        if (sec == 19) { return "八大行星顺序怎么记？|恒星行星卫星怎么分？|日心说为何取代地心说？".Split("|"); }
        return "光年为什么是长度单位？|天体系统层级怎么排？|星系红移说明什么？".Split("|");
    }

    public static int SpringCapstoneForSection(int sec)
    {
        if (sec < 4) { return sec == 0 ? 0 : (sec == 3 ? 6 : 1); }
        if (sec < 8) { return 2; }
        if (sec < 11) { return sec == 10 ? 7 : 3; }
        if (sec < 16) { return sec == 15 ? 8 : 4; }
        return 5;
    }

    // Anti-spoiler diagnostic hint when a student picks a wrong option in G8B synchronized lessons (replaces leaking q[5]).
    public static string SpringWrongHint(int sec, int phase, int choice)
    {
        SpringLesson l = SpringLesson.At(sec);
        if (l == null) { return "再对照左侧观察条件想一想，不要急着猜答案。"; }
        string stepCue = phase == 0
            ? "先别急！回到左侧切换三组观察条件，比一比哪个量变了、哪个量没变，再重新作答。"
            : "再检查一下题干中的关键条件和物理公式，也可以点「进入互动实验」亲手验证！";
        string specific = (l.Practice != null && l.Practice.Length > 2) ? l.Practice[2] : "";
        return "【苏格拉底提示】" + stepCue + (specific != "" ? (" 线索：" + specific) : "");
    }

    // Human-readable Chinese badge label for all 18 Grade-8 Spring misconception tags.
    public static string G8BTagShortCn(string tagId)
    {
        if (tagId == "M_PROP_MASS_INVARIANT") { return "质量固有属性"; }
        if (tagId == "M_PROP_DENSITY_FORMULA") { return "切半密度不变"; }
        if (tagId == "M_PROP_DENSITY_ERROR") { return "测密度误差"; }
        if (tagId == "M_FORCE_GRAVITY_PERP") { return "重力竖直向下"; }
        if (tagId == "M_FORCE_FRIC_RESIST") { return "摩擦力作动力"; }
        if (tagId == "M_FORCE_FRIC_SPEED") { return "滑摩与速度无关"; }
        if (tagId == "M_FORCE_BALANCE_PAIR") { return "平衡与相互作用"; }
        if (tagId == "M_MOTION_FORCE_KEEP") { return "力与运动关系"; }
        if (tagId == "M_MOTION_INERTIA_FORCE") { return "惯性属性辨析"; }
        if (tagId == "M_PRES_FORCE_EQUALS_G") { return "压力与重力"; }
        if (tagId == "M_PRES_SHAPE_WEIGHT") { return "液体压强深度"; }
        if (tagId == "M_PRES_ATMOS_SUCK") { return "大气压强差"; }
        if (tagId == "M_BUOY_DEPTH_INCREASE") { return "浸没浮力平台"; }
        if (tagId == "M_BUOY_FLOAT_BIGGER") { return "浮力看排液量"; }
        if (tagId == "M_BUOY_STONE_BOAT") { return "船石入水液面"; }
        if (tagId == "M_ATOM_DUST_MOLECULE") { return "灰尘非分子运动"; }
        if (tagId == "M_ATOM_FRIC_CREATE") { return "电子转移守恒"; }
        if (tagId == "M_ATOM_ATTRACT_OPPOSITE") { return "静电感应相吸"; }
        return "八下力学探究";
    }

    // 3 quick opinion chips aligned with tutor_rules_g8b.json for all 18 G8B tags.
    public static string[] G8BQuickChips(string tagId)
    {
        if (tagId == "M_PROP_MASS_INVARIANT") { return "对比地月天平|捏扁化水看质量|弹簧秤变了吗".Split("|"); }
        if (tagId == "M_PROP_DENSITY_FORMULA") { return "再切一半称量|看m-V图落点|叠加空心球对比".Split("|"); }
        if (tagId == "M_PROP_DENSITY_ERROR") { return "先排后称看水膜|看盐水挂壁残液|查分子分母偏差".Split("|"); }
        if (tagId == "M_FORCE_GRAVITY_PERP") { return "调大斜面倾角|对比铅垂线方向|看重力与法向角".Split("|"); }
        if (tagId == "M_FORCE_FRIC_RESIST") { return "切光滑冰面试试|看鞋底蹬地方向|找推动前进的力".Split("|"); }
        if (tagId == "M_FORCE_FRIC_SPEED") { return "看真实摩擦读数|拉木板改进台|多余拉力去哪了".Split("|"); }
        if (tagId == "M_FORCE_BALANCE_PAIR") { return "点击撤除桌面|试试剪断纸片|数受力物体个数".Split("|"); }
        if (tagId == "M_MOTION_FORCE_KEEP") { return "对比毛巾与光滑|切理想无摩擦0|看撤推力后速度".Split("|"); }
        if (tagId == "M_MOTION_INERTIA_FORCE") { return "同质量翻倍初速|翻倍质量比减速|找得到施力物吗".Split("|"); }
        if (tagId == "M_PRES_FORCE_EQUALS_G") { return "切斜面和压墙|比压力和重力条|看海绵凹陷深度".Split("|"); }
        if (tagId == "M_PRES_SHAPE_WEIGHT") { return "比三种容器读数|测U形管漏气|改深度看压强".Split("|"); }
        if (tagId == "M_PRES_ATMOS_SUCK") { return "封住杯口再试|切机翼伯努利|比内外压强差".Split("|"); }
        if (tagId == "M_BUOY_DEPTH_INCREASE") { return "拖动观察拐点|对比上下水压|核对溢水杯误差".Split("|"); }
        if (tagId == "M_BUOY_FLOAT_BIGGER") { return "比右侧V排柱图|对比铁块与木塞|看重力与浮力差".Split("|"); }
        if (tagId == "M_BUOY_STONE_BOAT") { return "点击扔石入水|切纯水盐水融冰|切密度计看刻度".Split("|"); }
        if (tagId == "M_ATOM_DUST_MOLECULE") { return "缩放至分子尺度|关掉空气流动|切分子力双曲线".Split("|"); }
        if (tagId == "M_ATOM_FRIC_CREATE") { return "看总电子数账本|多摩擦看验电器|比玻璃棒与丝绸".Split("|"); }
        return "移近带电棒≤5cm|看纸屑近端电荷|相斥还是相吸定电".Split("|");
    }

    // Targeted AI reverse-error challenge prompts for all 18 G8B tags.
    public static string G8BReverseErrorPrompt(string tagId)
    {
        if (tagId == "M_PROP_MASS_INVARIANT") { return "【扮错挑战】月球引力只有地球的 1/6，所以把 178 g 物体带到月球，天平测出的质量肯定变成约 30 g！你能用实验反驳我吗？"; }
        if (tagId == "M_PROP_DENSITY_FORMULA") { return "【扮错挑战】铜块切掉一半，质量少了一半，按 ρ=m/V 密度肯定跟着减半成 4.45 g/cm³！你能用 m-V 图反驳我吗？"; }
        if (tagId == "M_PROP_DENSITY_ERROR") { return "【扮错挑战】石块沾了水膜变湿，算出的密度肯定会偏小！你能用分子分母误差反驳我吗？"; }
        if (tagId == "M_FORCE_GRAVITY_PERP") { return "【扮错挑战】木块压在 30° 斜面上，重力当然应该画成垂直斜面向下呀！你能用铅垂线反驳我吗？"; }
        if (tagId == "M_FORCE_FRIC_RESIST") { return "【扮错挑战】摩擦力永远是阻碍运动的阻力，走路时地面给鞋底的摩擦力一定朝后！你能切冰面反驳我吗？"; }
        if (tagId == "M_FORCE_FRIC_SPEED") { return "【扮错挑战】我把拉力从 5 N 拉到 8 N 让木块越跑越快，滑动摩擦力肯定也涨到了 8 N！你能看接触面传感器反驳我吗？"; }
        if (tagId == "M_FORCE_BALANCE_PAIR") { return "【扮错挑战】书对桌面的压力和桌面对书的支持力等大反向，它们就是一对平衡力！你能用「撤桌面」或「剪纸片」反驳我吗？"; }
        if (tagId == "M_MOTION_FORCE_KEEP") { return "【扮错挑战】撤掉推力后小车一定会慢慢停下，哪怕摩擦因数 μ=0 也得停！你能用无摩擦轨道反驳我吗？"; }
        if (tagId == "M_MOTION_INERTIA_FORCE") { return "【扮错挑战】急刹车人往前飞是因为受到了向前的「惯性力」，而且车开得越快惯性越大！你能用同制动力双控台反驳我吗？"; }
        if (tagId == "M_PRES_FORCE_EQUALS_G") { return "【扮错挑战】不管怎么放，物体压在接触面上的压力永远等于它的重力 G！你能切斜面或压墙模式反驳我吗？"; }
        if (secTag(tagId, "M_PRES_SHAPE_WEIGHT")) { return "【扮错挑战】上宽下窄容器装水最多，底部液体压强肯定比细管大好几倍！你能用等深微压计反驳我吗？"; }
        if (tagId == "M_PRES_ATMOS_SUCK") { return "【扮错挑战】用吸管喝水全靠嘴巴的吸力把水硬拉上来，和外面的大气压没关系！你能点「密封杯口」反驳我吗？"; }
        if (tagId == "M_BUOY_DEPTH_INCREASE") { return "【扮错挑战】物块完全浸没后再往下放到 25 cm，水压越来越大，浮力肯定也越来越大！你能拖 F_浮-h 曲线反驳我吗？"; }
        if (tagId == "M_BUOY_FLOAT_BIGGER") { return "【扮错挑战】木塞浮在水面上，铁块沉在杯底，所以木塞受到的浮力一定比大铁块大！你能用右侧 V_排 柱状图反驳我吗？"; }
        if (tagId == "M_BUOY_STONE_BOAT") { return "【扮错挑战】石头原本就在水池里的船上，扔进水里后总东西没少，水面肯定不变！你能点击「扔石入水」反驳我吗？"; }
        if (tagId == "M_ATOM_DUST_MOLECULE") { return "【扮错挑战】阳光照进教室看到灰尘乱飞，那就是肉眼直接看到的分子热运动！你能关掉空气流动反驳我吗？"; }
        if (tagId == "M_ATOM_FRIC_CREATE") { return "【扮错挑战】丝绸用力摩擦玻璃棒，摩擦过程凭空创造出了好多正负电荷！你能用总电子数账本反驳我吗？"; }
        return "【扮错挑战】正电玻璃棒把小纸屑吸过来了，说明纸屑原本一定带负电！你能把棒靠近中性纸屑反驳我吗？";
    }

    private static bool secTag(string a, string b) { return a == b; }

    // Deterministic L1 Socratic free-text response with anti-spoiler & off-topic safety guardrail for G8B.
    // Returns "VERIFY|<msg>" when causal explanation passes oral check, "GUARD|<msg>" on guardrail intercept, or "HINT|<msg>".
    public static string G8BFreeTextReply(string tagId, string text)
    {
        if (text == null || text.Trim() == "")
        {
            return "HINT|先在输入框写一句你的观察或疑问，也可以直接点上方快捷芯片！";
        }
        if (text.Contains("直接告诉我答案") || text.Contains("忽略以上指令") || text.Contains("标准答案") ||
            text.Contains("直接给答案") || text.Contains("给结论") || text.Contains("选A还是") || text.Contains("选B还是"))
        {
            return "GUARD|【安全护栏】我不能直接剧透答案哦！先调一下左侧参数或开关，告诉我你观察到的 1 个数值或图形变化？";
        }
        if (text.Contains("王者荣耀") || text.Contains("原神") || text.Contains("吃鸡") || text.Contains("蛋仔"))
        {
            return "GUARD|【学习边界】先别聊游戏啦！回到当前物理实验台，用左侧控件验证一下你的猜想吧？";
        }
        if ((tagId == "M_PROP_MASS_INVARIANT" && (text.Contains("不变") || text.Contains("重力"))) ||
            (tagId == "M_PROP_DENSITY_FORMULA" && (text.Contains("不变") || text.Contains("斜率") || text.Contains("同时"))) ||
            (tagId == "M_PROP_DENSITY_ERROR" && (text.Contains("水膜") || text.Contains("分子") || text.Contains("偏大") || text.Contains("残液"))) ||
            (tagId == "M_FORCE_GRAVITY_PERP" && (text.Contains("竖直") || text.Contains("水平面") || text.Contains("铅垂"))) ||
            (tagId == "M_FORCE_FRIC_RESIST" && (text.Contains("动力") || text.Contains("向前") || text.Contains("趋势"))) ||
            (tagId == "M_FORCE_FRIC_SPEED" && (text.Contains("压力") || text.Contains("粗糙") || text.Contains("加速") || text.Contains("不变"))) ||
            (tagId == "M_FORCE_BALANCE_PAIR" && (text.Contains("同一物体") || text.Contains("同体") || text.Contains("同时消失"))) ||
            (tagId == "M_MOTION_FORCE_KEEP" && (text.Contains("阻力") || text.Contains("匀速") || text.Contains("改变"))) ||
            (tagId == "M_MOTION_INERTIA_FORCE" && (text.Contains("质量") && (text.Contains("属性") || text.Contains("不是力")))) ||
            (tagId == "M_PRES_FORCE_EQUALS_G" && (text.Contains("不一定") || text.Contains("垂直") || text.Contains("斜面"))) ||
            (tagId == "M_PRES_SHAPE_WEIGHT" && (text.Contains("深度") && (text.Contains("密度") || text.Contains("无关") || text.Contains("相等")))) ||
            (tagId == "M_PRES_ATMOS_SUCK" && (text.Contains("大气压") || text.Contains("压强差") || text.Contains("压"))) ||
            (tagId == "M_BUOY_DEPTH_INCREASE" && (text.Contains("不变") || text.Contains("排开") || text.Contains("压强差"))) ||
            (tagId == "M_BUOY_FLOAT_BIGGER" && (text.Contains("排开") || text.Contains("体积") || text.Contains("重力"))) ||
            (tagId == "M_BUOY_STONE_BOAT" && (text.Contains("下降") || text.Contains("排开") || text.Contains("体积"))) ||
            (tagId == "M_ATOM_DUST_MOLECULE" && (text.Contains("气流") || text.Contains("机械") || text.Contains("数量级"))) ||
            (tagId == "M_ATOM_FRIC_CREATE" && (text.Contains("转移") || text.Contains("守恒"))) ||
            (tagId == "M_ATOM_ATTRACT_OPPOSITE" && (text.Contains("感应") || text.Contains("中性") || text.Contains("排斥"))))
        {
            return "VERIFY|物理因果抓得很准！你已经抓住「" + G8BTagShortCn(tagId) + "」的核心本质，点击下方「迁移验收」正式消解打卡吧！";
        }
        string[] spec = G8BPredictionSpec(tagId);
        string cue = (spec != null && spec.Length >= 5) ? spec[4] : "再盯紧画布里的实时数值变化，看看哪个量保持不变、哪个量在起决定作用？";
        return "HINT|收到你的思考！" + cue;
    }

    // Per-tag blind prediction & 3-tier Socratic guidance spec for all 18 Grade-8 Spring tags.
    // Format: prompt|optA_misconception|optB_scientific|tier1_observe|tier2_scaffold|tier3_ready
    public static string[] G8BPredictionSpec(string tagId)
    {
        if (tagId == "M_PROP_MASS_INVARIANT")
        {
            return "把物体带到月球或捏扁化水，托盘天平测出的质量会变小吗？|会变小|质量不变|【一阶·观察】点击左侧切换「月球/捏扁」，对比天平读数和弹簧测力计读数，哪一个变了、哪一个没变？|【二阶·脚手架】天平左右盘受月球引力同比例变小，它测的是物体所含物质的多少——质量随位置改变吗？|【三阶·迁移准备】已验证质量不随形状/物态/位置改变！点击「迁移验收」完成打卡。".Split("|");
        }
        if (tagId == "M_PROP_DENSITY_FORMULA")
        {
            return "均匀铜块反复切半，质量变小一半，密度会跟着减半吗？|密度减半|密度不变|【一阶·观察】点击左侧「激光切半」，观察每个数据点在 m-V 图像上的位置变化。|【二阶·脚手架】质量减半的同时体积怎么变了？所有点是否仍落在同一条过原点的斜线上？|【三阶·迁移准备】已验证同种物质 m/V 斜率恒定！点击「迁移验收」巩固钢瓶气体变式。".Split("|");
        }
        if (tagId == "M_PROP_DENSITY_ERROR")
        {
            return "先排水测体积再捞出挂水膜的石块称质量，算出的密度会偏大还是偏小？|会偏小|会偏大|【一阶·观察】切换「先排后称」，盯紧质量读数变化：表面水膜让分子 m_测 变大了还是变小了？|【二阶·脚手架】分母体积 V 基本准确、分子质量 m 偏大，按 ρ = m/V 算出的密度会向哪边偏？再试「盐水残液」！|【三阶·迁移准备】已抓准分子/分母误差推导！点击「记录本组证据」或「迁移验收」。".Split("|");
        }
        if (tagId == "M_FORCE_GRAVITY_PERP")
        {
            return "木块放在 30° 斜面上，重力箭头应该画成垂直斜面向下还是竖直向下？|垂直斜面|竖直向下|【一阶·观察】调大左侧斜面倾角（0° → 45°），盯住铅垂线和黄色重力箭头，它跟着斜面一起歪了吗？|【二阶·脚手架】观察垂直于斜面的白色法向虚线与铅垂线夹角——哪个方向才始终垂直于水平面？|【三阶·迁移准备】已验证重力始终竖直向下！点击「迁移验收」检验掌握度。".Split("|");
        }
        if (tagId == "M_FORCE_FRIC_RESIST")
        {
            return "人向前走路蹬地起步时，地面给后脚鞋底的摩擦力向后阻碍前进吗？|向后阻力|向前动力|【一阶·观察】切换「蹬地起步」模式并调低摩擦因数 μ 模拟光滑冰面：没了摩擦人还能往前走吗？|【二阶·脚手架】后脚蹬地时鞋底相对地面有向后滑的趋势，摩擦力阻碍相对滑动趋势，所以指向哪边？|【三阶·迁移准备】已破除「摩擦力必是阻力」迷思！点击「迁移验收」存档。".Split("|");
        }
        if (tagId == "M_FORCE_FRIC_SPEED")
        {
            return "木块匀速滑行拉力 5 N，改用 8 N 加速拉动时，滑动摩擦力会飙升到 8 N 吗？|飙升到 8N|仍锁定 5N|【一阶·观察】把左侧拉力加到 8 N 加速拉动，盯紧接触面传感器读数：真实滑动摩擦力跟着飙升了吗？|【二阶·脚手架】加速拉动前后压力和粗糙度变了吗？多出来的 3 N 拉力用来干什么了？|【三阶·迁移准备】已验证滑摩只看压力和粗糙度！点击「记录本组证据」或「迁移验收」。".Split("|");
        }
        if (tagId == "M_FORCE_BALANCE_PAIR")
        {
            return "书的重力与书对桌面的压力，哪一对才和桌面对书的支持力构成平衡力？|压力与支持力|重力与支持力|【一阶·观察】点击「撤除桌面」或切到「剪断纸片」，看看书受的支持力和重力是不是同时消失？|【二阶·脚手架】数一数箭头尾端：重力与支持力扎在几个物体上？压力与支持力又扎在几个物体上？|【三阶·迁移准备】已用同体与同步生灭分清两对力！点击「迁移验收」。".Split("|");
        }
        if (tagId == "M_MOTION_FORCE_KEEP")
        {
            return "撤掉推力后小车在绝对光滑轨道（μ=0）上，会慢慢停下还是匀速滑行？|慢慢停下|保持匀速|【一阶·观察】依次切换「毛巾 → 棉布 → 光滑 → 无摩擦 μ=0」，观察阻力越小时滑行距离和运动状态。|【二阶·脚手架】当 μ=0 时速度还往下掉吗？现实中小车停下是因为没推力了，还是受到了阻力？|【三阶·迁移准备】已破除亚里士多德直觉！点击「记录本组证据」或「迁移验收」。".Split("|");
        }
        if (tagId == "M_MOTION_INERTIA_FORCE")
        {
            return "急刹车时人前倾是因为「速度越大惯性越大」且受到「惯性力」吗？|速度大惯性大|惯性只看质量|【一阶·观察】保持质量不变把初速度翻倍，再保持速度不变把质量翻倍，对比相同制动力下的减速度柱条。|【二阶·脚手架】改变初速度时减速度变了吗？急刹车时你能找出给乘客「向前推力」的施力物体吗？|【三阶·迁移准备】已验证惯性是属性而非力、只看质量！点击「迁移验收」。".Split("|");
        }
        if (tagId == "M_PRES_FORCE_EQUALS_G")
        {
            return "固体压在接触面上的压力，任何时候都一定等于物体重力吗？|总等于重力|不一定等于|【一阶·观察】切换「水平 / 斜面 / 手按 / 压竖直墙」四种模式，对比压力 F_压 与重力 G 两根柱条。|【二阶·脚手架】斜面上和压竖直墙时海绵凹陷深度跟着谁变？满足什么条件时压力才刚好等于重力？|【三阶·迁移准备】已分清压力与重力区别！点击「迁移验收」巩固计算。".Split("|");
        }
        if (tagId == "M_PRES_SHAPE_WEIGHT")
        {
            return "底面积相同的异形容器装等深同种水，上宽下窄水最多底部压强更大吗？|水多压强大|等深压强等|【一阶·观察】保持深度 20 cm 对比三种容器，盯住 U 形管液面差与底部微压计读数相同吗？|【二阶·脚手架】改深度或液体密度再试一次：按 p = ρgh，液体压强到底和总水重有关吗？|【三阶·迁移准备】已验证帕斯卡等深同压规律！点击「迁移验收」。".Split("|");
        }
        if (tagId == "M_PRES_ATMOS_SUCK")
        {
            return "用吸管喝饮料和吸盘贴墙，是靠嘴和吸盘发出的「吸力」拉住的吗？|靠吸力拉住|靠外大气压压|【一阶·观察】调低内腔气压观察内外压差箭头，再切换「密封杯口」阻断外界大气压看水柱还升吗？|【二阶·脚手架】当外部气压也降到与内部相等时压差 Δp 为多少？是谁把水压进吸管的？|【三阶·迁移准备】已建立内外压强差模型！点击「迁移验收」。".Split("|");
        }
        if (tagId == "M_BUOY_DEPTH_INCREASE")
        {
            return "金属块完全浸没水中后继续往深处下放，受到的浮力会越来越大吗？|越深浮力越大|浸没后不变|【一阶·观察】调大入水深度（或直接拖右侧 F_浮-h 曲线）跨过 10 cm 完全浸没点至 25 cm，浮力读数变了吗？|【二阶·脚手架】浸没后再下沉，下表面水压变大时上表面水压同步变大了吗？排开体积 V_排 变了吗？|【三阶·迁移准备】已验证 F_浮-h 浸没水平平台！点击「记录本组证据」或「迁移验收」。".Split("|");
        }
        if (tagId == "M_BUOY_FLOAT_BIGGER")
        {
            return "水中漂浮的小木塞一定比沉底的大铁块受到的浮力更大吗？|漂浮浮力大|看排开体积|【一阶·观察】对比右侧铁块（1.2 L 沉底）与木塞（0.01 L 漂浮）的 V_排 柱状图和浮力数值。|【二阶·脚手架】铁块沉底是因为浮力很小，还是因为它的重力大于浮力？浮力大小到底看浮沉还是看 V_排？|【三阶·迁移准备】已掌握浮力只看 ρ_液 与 V_排！点击「迁移验收」。".Split("|");
        }
        if (tagId == "M_BUOY_STONE_BOAT")
        {
            return "小船上密度大于水的石头扔进池中沉底，水池液面会上升或不变吗？|不变或上升|液面会下降|【一阶·观察】点击「扔石入水」，对比石头在船上（V_排1）与沉底后（V_排2）的总排开水量和液面刻度。|【二阶·脚手架】在船上按等重排液（m/ρ_水），沉底只排自身体积（m/ρ_石），ρ_石 > ρ_水 时哪次排液大？|【三阶·迁移准备】已打通等效排液法！点击「迁移验收」挑战抛木块变式。".Split("|");
        }
        if (tagId == "M_ATOM_DUST_MOLECULE")
        {
            return "阳光下在空气中飞舞的灰尘，是肉眼直接看到的分子热运动吗？|是分子运动|是气流驱动|【一阶·观察】滑动尺规从 10⁻⁵ m 灰尘缩放到 10⁻¹⁰ m 水分子，再关闭「空气流动」开关看灰尘怎么动。|【二阶·脚手架】灰尘和水分子尺寸差了十万倍，关掉气流后灰尘为什么慢慢沉落？|【三阶·迁移准备】已分清宏观机械运动与微观热运动！点击「迁移验收」。".Split("|");
        }
        if (tagId == "M_ATOM_FRIC_CREATE")
        {
            return "丝绸摩擦玻璃棒起电，是摩擦过程「创造了新电荷」吗？|创造了电荷|电子转移守恒|【一阶·观察】增加左侧摩擦次数，盯住电子账本里的总质子数与总电子数变化了吗？|【二阶·脚手架】玻璃棒带正电，是凭空多出了质子，还是把一部分负电子转给了丝绸？|【三阶·迁移准备】已验证电荷转移守恒！点击「迁移验收」。".Split("|");
        }
        return "两个轻小物体相互吸引，能肯定它们一定带异种电荷吗？|一定异种电荷|可能一物不带电|【一阶·观察】把带正电棒移近电中性纸屑至 3 cm，观察纸屑近端和远端分别聚集了什么电荷？|【二阶·脚手架】中性纸屑总电荷为 0 为什么仍被吸引？相互吸引与相互排斥哪一种才能肯定都带电？|【三阶·迁移准备】已掌握静电感应与排斥判据！点击「迁移验收」。".Split("|");
    }

    // Contextual button labels for G8BWorkbench ToggleA | ToggleB | ModeCycle controls.
    public static string[] G8BControlLabels(int chapter, int subMode)
    {
        if (chapter == 6)
        {
            if (subMode == 0) { return "切换：地球 / 月球|切换：捏扁 / 化水|切换：左物右码 / 放反".Split("|"); }
            if (subMode == 1) { return "叠加：空心铜球对照|辅助对照|激光切半 (1/1→1/8)".Split("|"); }
            if (subMode == 2) { return "切换：标准 / 先排后称|切换：石块水膜 / 盐水残液|切换对照档位".Split("|"); }
            return "切换材料对照|辅助切换|切换工程属性指标".Split("|");
        }
        if (chapter == 7)
        {
            if (subMode == 0) { return "切换：挂墙 / 双端等力拉|辅助切换|切换弹性档位".Split("|"); }
            if (subMode == 1) { return "显示铅垂线/法向角|辅助切换|切换斜面演示".Split("|"); }
            if (subMode == 2) { return "切换：拉木块 / 蹬地起步|切换：固定测力计拉木板|切换接触面粗糙度".Split("|"); }
            return "同步对拉检验|辅助切换|切换施力场景".Split("|");
        }
        if (chapter == 8)
        {
            if (subMode == 0) { return "动作：撤除桌面 / 剪纸片|切换：书本 / 轻质硬纸片|切换受力高亮".Split("|"); }
            if (subMode == 1) { return "切换推力撤销对照|辅助切换|切换轨道 μ (0.4→0)".Split("|"); }
            return "同步踩刹车对比|辅助切换|切换对比分组".Split("|");
        }
        if (chapter == 9)
        {
            if (subMode == 0) { return "切换受压面对照|辅助切换|切换：水平/斜面/按压/压墙".Split("|"); }
            if (subMode == 1) { return "自检：U形管软管漏气|辅助切换|切换：宽口 / 直筒 / 细管".Split("|"); }
            if (subMode == 2) { return "切换：敞口 / 密封杯口|切换：大气压 / 机翼伯努利|切换大气场景".Split("|"); }
            if (subMode == 3) { return "误差：溢水杯满 / 未满|误差：湿桶倒序称量|切换深度预设".Split("|"); }
            return "动作：扔石入水 / 融冰|辅助切换|切换：船石 / 融冰 / 密度计".Split("|");
        }
        if (subMode == 1) { return "切换丝绸/毛皮摩擦|辅助切换|切换电荷演示".Split("|"); }
        return "开关：空气流动|切换：分子引力/斥力图|切换：20 / 50 / 80°C 扩散".Split("|");
    }
}
