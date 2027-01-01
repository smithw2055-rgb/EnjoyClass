module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import Aero.UI.Motion;
import RealScript.Math;

// Axis values are integer multiples of 0.001 in the displayed unit. The
// pointer, the reading, the ticks and the physics share this conversion.
public class BenchAxis
{
    public string Name;
    public string Unit;
    public int Low;
    public int Step;
    public int Count;
    public int Index;
    public BenchAxis(string name, string unitName, int low, int high, int increment, int initial)
    {
        Name = name;
        Unit = unitName;
        Low = low;
        Step = increment;
        Count = (high - low) / increment;
        Index = (initial - low) / increment;
    }
    public void Move(int n) { Index = n < 0 ? 0 : (n > Count ? Count : n); }
    public void Seek(float fraction) { Move((int)(Math.Clampf(fraction, 0.0f, 1.0f) * (float)Count + 0.5f)); }
    public float Value() { return (float)(Low + Index * Step) / 1000.0f; }
    public float X() { return 80.0f + 640.0f * (float)Index / (float)Count; }
    public static string Format(float v)
    {
        int n = (int)(Math.Absf(v) * 1000.0f + 0.5f);
        string str = (v < 0.0f && n > 0 ? "-" : "") + (n / 1000);
        if (n % 1000 == 0) { return str; }
        str = str + "." + ((n / 100) % 10);
        if (n % 100 != 0) { str = str + ((n / 10) % 10); }
        if (n % 10 != 0) { str = str + (n % 10); }
        return str;
    }
    public string Reading() { return Format(Value()) + " " + Unit; }
    public string Increment() { return Format((float)Step / 1000.0f) + " " + Unit; }
}

public class FreeBench : CustomDrawElement
{
    public MotionView Parts;
    public Action<int> Changed;
    public BenchAxis A;
    public BenchAxis B;
    public string Goal = "";
    public string Assumptions = "";
    public string Result = "";
    public string Evidence = "";
    public int Id = 0;
    public int Mode = 0;
    private string[] modes;
    private int drag = 0;
    private float carPosition = 25.0f;
    private float output = 0.0f;
    private float aux = 0.0f;
    private bool valid = true;
    private uint blue = 0u;
    private uint yellow = 0u;
    private uint white = 0u;
    private uint dim = 0u;
    public override string GetTypeName() { return "FreeBench"; }

    public void Start(int lab)
    {
        Id = lab;
        Mode = 0;
        drag = 0;
        carPosition = 25.0f;
        SyncBenchColors();
        if (Id == 100)
        {
            A = new BenchAxis("相对激励", "%", 0, 100000, 1000, 60000);
            B = new BenchAxis("罩内相对气压", "%", 0, 100000, 5000, 100000);
            modes = "音叉自由振动|按住叉臂|罩内电铃".Split("|");
            Goal = "保持激励，先用轻球比较音叉有无振动；再换钟罩电铃，只改变罩内气压。";
            Assumptions = "示意读数不代表实测分贝。排除漏气和经底座的固体传声；减压时电铃激励不变。";
        }
        if (Id == 102)
        {
            A = new BenchAxis("声源级", "dB", 40000, 100000, 1000, 80000);
            B = new BenchAxis("测点距离", "m", 1000, 16000, 100, 4000);
            modes = "基准|声源减振|隔声屏|耳罩".Split("|");
            Goal = "固定声源级，比较距离从 2 m 到 4 m 时的读数。再比较隔声屏与耳罩对声级计的影响。";
            Assumptions = "自由场点声源示例，声源级为 1 m 处读数。减振、屏障、耳罩分别假定衰减 6、10、15 dB，忽略反射和背景声。";
        }
        if (Id == 103)
        {
            A = new BenchAxis("频率", "Hz", 0, 100000, 1000, 10000);
            B = new BenchAxis("信号幅度", "%", 0, 100000, 1000, 60000);
            modes = "低频档|音频档|高频档|声呐测距".Split("|");
            Goal = "保持幅度不变，跨过 20 Hz 和 20 kHz。再把幅度降到零，观察波形。";
            Assumptions = "可点击试听按钮体验扫频输出（受扬声器硬件限制，20 Hz/20 kHz 边界以波形与分类读数为准）。";
        }
        if (Id == 104)
        {
            A = new BenchAxis("红通道", "%", 0, 100000, 1000, 100000);
            B = new BenchAxis("绿通道", "%", 0, 100000, 1000, 100000);
            modes = "蓝光关|蓝光开|单棱镜色散|第二棱镜复合|串联滤色".Split("|");
            Goal = "先只开绿光，再混入红光。比较白卡与红卡反射的颜色。";
            Assumptions = "理想 RGB 通道模型。蓝通道为 0 或 100%，红卡只反射红光。屏幕颜色仅作示意。";
        }
        if (Id == 106)
        {
            A = new BenchAxis("物距", "cm", 10000, 100000, 1000, 40000);
            B = new BenchAxis("镜后器具距离", "cm", 10000, 100000, 1000, 25000);
            modes = "替代物定位|光屏检验".Split("|");
            Goal = "固定物体，移动同高替代物直到重合。再换光屏并移到同一位置，检验能否接到像。";
            Assumptions = "薄玻璃板近似等效平面镜；图采用俯视示意。镜后虚像的位置由反射光反向延长得到。";
        }
        if (Id == 114)
        {
            A = new BenchAxis("变化幅度", "%", 0, 100000, 5000, 50000);
            B = new BenchAxis("同一观察时间", "min", 0, 30000, 1000, 10000);
            modes = "只改表面积|只改风速|只改温度".Split("|");
            Goal = "先预测哪盘损失更多。每次只改变一个因素，两盘经过相同时间后比较剩余水质量。";
            Assumptions = "两盘初始各 100 g；除所选因素外保持其他条件相同。线性质量损失仅用于控制变量示意，不用于预测真实蒸发量。";
        }
        if (Id == 108)
        {
            A = new BenchAxis("入射角", "°", 0, 90000, 100, 40000);
            B = new BenchAxis("介质折射率", "", 1000, 1600, 1, 1333);
            modes = "空气入介质|介质入空气".Split("|");
            Goal = "固定折射率，改变入射角。反向入射时，找一找折射光消失的边界。";
            Assumptions = "角度从法线量起。空气折射率取 1，按折射定律计算。90° 为沿界面的极限位置。";
        }
        if (Id == 109)
        {
            A = new BenchAxis("焦距大小", "cm", 5000, 30000, 100, 15000);
            B = new BenchAxis("入射半宽", "cm", 0, 5000, 100, 3000);
            modes = "凸透镜|凹透镜".Split("|");
            Goal = "固定光束宽度，比较焦距 10 cm 和 20 cm。换成凹透镜，找反向延长线交点。";
            Assumptions = "薄透镜近轴示意。光轴上每厘米 10 个逻辑像素，虚焦点用延长线标出。";
        }
        if (Id == 111)
        {
            A = new BenchAxis("眼球屈光力", "D", 35000, 50000, 100, 46000);
            B = new BenchAxis("矫正镜片", "D", -8000, 8000, 100, 0);
            modes = "看远处|看近处|照相机|投影仪|放大镜".Split("|");
            Goal = "调节矫正镜片，使焦点落在视网膜上。比较看远处和看近处需要的调整方向。";
            Assumptions = "简化眼球，视网膜距等效透镜 24 mm，近物距 25 cm。薄透镜紧贴，忽略调节，仅供教学。";
        }
        if (Id == 112)
        {
            A = new BenchAxis("探头波长", "nm", 300000, 900000, 1000, 850000);
            B = new BenchAxis("入射强度", "%", 0, 100000, 1000, 80000);
            modes = "红外探头|可见光探头|紫外探头".Split("|");
            Goal = "固定光强，沿光谱移动探头。切换探头，验证人眼看不见的区域是否也能被检测。";
            Assumptions = "采用理想矩形响应，约 380 至 780 nm 作为可见范围。色带分区与强度为示意。";
        }
        if (Id == 113)
        {
            A = new BenchAxis("样品温度", "°C", -10000, 70000, 500, 40000);
            B = new BenchAxis("浸入深度", "mm", -20000, 100000, 1000, 60000);
            modes = "校准|遮住示数".Split("|");
            Goal = "让感温泡悬在液体中，比较露出液面、正确浸没和触底。遮住示数后试读刻度。";
            Assumptions = "玻璃温度计模拟稳态示数。感温泡中心深度至少 10 mm 且小于 90 mm 才可读样品温度。负值表示在液面上方。";
        }
        if (Id == 115)
        {
            A = new BenchAxis("冷却时间", "s", 0, 120000, 1000, 20000);
            B = new BenchAxis("相对散热水平", "%", 50000, 100000, 5000, 100000);
            modes = "冰水模型|非晶材料模型".Split("|");
            Goal = "固定散热水平，在两种材料的温度曲线上采点。比较平台、固液共存和持续降温。";
            Assumptions = "固定净散热的理想示意；两种材料用统一起始温度。非晶材料曲线不代表某一指定材料实测。";
        }
        if (Id == 116)
        {
            A = new BenchAxis("冷台温度", "°C", -30000, 10000, 1000, -15000);
            B = new BenchAxis("观察时长", "min", 0, 20000, 1000, 10000);
            modes = "水蒸气|液态水|冰晶".Split("|");
            Goal = "在相同冷台温度下切换初态，判断霜与冻结水滴的区别。再观察干燥空气中的冰。";
            Assumptions = "理想条件对照。水蒸气组设霜点为 −5 °C，冰晶组用干燥空气。时间只控制示意进程，不预测实际相变速率。";
        }
        if (Id == 117)
        {
            A = new BenchAxis("地面气温", "°C", 10000, 40000, 500, 25000);
            B = new BenchAxis("上升高度", "m", 0, 5000000, 10000, 2000000);
            modes = "湿润|干燥".Split("|");
            Goal = "保持地面气温相同，抬升气团。比较两种湿度下云开始形成的高度。";
            Assumptions = "简化气团模型。初始温露差设 8 或 20 °C，未饱和时气温、露点每千米分别降 10、2 °C，饱和后气温每千米降 6 °C。";
        }
        if (Id == 118)
        {
            A = new BenchAxis("起点", "cm", 0, 5000, 10, 1300);
            B = new BenchAxis("物体长度", "cm", 1000, 10000, 10, 7220);
            modes = "校准|遮住结果|秒表：一次|秒表：十次".Split("|");
            Goal = "移动两端卡口，选非零起点。先读起点和终点，再用终点减起点，最后切回校准核对。";
            Assumptions = "主尺分度值 1 mm，估读到 0.1 mm。两端标线对应真实坐标。下方微调步长与主尺分度值分开。";
        }
        if (Id == 119)
        {
            A = new BenchAxis("前段速度", "m/s", 1000, 11000, 100, 2000);
            B = new BenchAxis("后段速度", "m/s", 1000, 11000, 100, 10000);
            modes = "不停留|停 10 s|停 30 s".Split("|");
            Goal = "前后各走 50 m，改变分段速度和停留时间。在轨道上拖动小车查看到达时刻。";
            Assumptions = "两段均做匀速运动。全程平均速度用总路程除以含停留的总时间。中点显示首次到达时刻。";
        }
        if (Id == 121)
        {
            A = new BenchAxis("乙车速度", "m/s", 0, 30000, 500, 25000);
            B = new BenchAxis("经过时间", "s", 0, 10000, 100, 5000);
            modes = "站台参照|甲车参照|乙车参照".Split("|");
            Goal = "甲车速度固定为 20 m/s，乙车设为 25 m/s。拖动时间，切换参照物，观察两车相距多远。";
            Assumptions = "同向直线运动，甲起初领先 50 m。参照物改变时，两车同一时刻的间距不变。";
        }
        Parts.Source = UsesOwnCanvas() ? "" : "lab" + Id + ".amob";
        Parts.Visibility = UsesOwnCanvas() ? Visibility.Hidden : Visibility.Visible;
        UpdateBench();
    }

    private void SyncBenchColors()
    {
        blue = PhysicsThemeTokens.CobaltPrimary();
        yellow = PhysicsThemeTokens.AmberAccent();
        white = PhysicsThemeTokens.AxisInk();
        dim = PhysicsThemeTokens.SlateMuted();
    }

    public bool NeedsBackdrop() { return false; }
    private bool UsesOwnCanvas()
    {
        return true;
    }
    public string ModeName() { return modes[Mode]; }
    public void Cycle()
    {
        bool ownCanvas = UsesOwnCanvas();
        Mode = (Mode + 1) % modes.Length;
        if (Id == 103)
        {
            if (Mode == 0) { A = new BenchAxis("频率", "Hz", 0, 100000, 1000, 10000); }
            if (Mode == 1) { A = new BenchAxis("频率", "Hz", 0, 20000000, 1000, 1000000); }
            if (Mode == 2) { A = new BenchAxis("频率", "Hz", 20000000, 60000000, 1000, 40000000); }
        }
        if (Id == 103)
        {
            B = Mode == 3 ? new BenchAxis("水中声速", "m/s", 1400000, 1600000, 10000, 1500000) : new BenchAxis("信号幅度", "%", 0, 100000, 1000, 60000);
            if (Mode == 3) { A = new BenchAxis("目标单程距离", "m", 10000, 3000000, 10000, 750000); }
            Goal = Mode == 3 ? "固定水中声速，改变目标距离。用测得的往返时间除以二，再乘声速求单程距离。" : "保持幅度不变，跨过 20 Hz 和 20 kHz。再把幅度降到零，观察波形。";
            Assumptions = Mode == 3 ? "静止点目标，声速均匀，忽略设备延时与多次反射。" : "可点击试听按钮体验扫频输出（受扬声器硬件限制，20 Hz/20 kHz 边界以波形与分类读数为准）。";
        }
        if (Id == 104)
        {
            if (Mode < 2)
            {
                A = new BenchAxis("红通道", "%", 0, 100000, 1000, 100000);
                B = new BenchAxis("绿通道", "%", 0, 100000, 1000, 100000);
                Goal = "先只开绿光，再混入红光。比较白卡与红卡反射的颜色。";
                Assumptions = "理想 RGB 通道。蓝通道为 0 或 100%，红卡只反射红光。";
            }
            else if (Mode < 4)
            {
                A = new BenchAxis("入射白光", "%", 0, 100000, 5000, 100000);
                B = new BenchAxis("观察波长", "nm", 400000, 700000, 1000, 550000);
                Goal = "观察白光分出色带时，比较红光与紫光偏折大小；再换反向棱镜，观察复合。";
                Assumptions = "示意采用红、紫偏折 37.2° 和 41.8°，中间波段作插值；非指定玻璃的实测。";
            }
            else
            {
                A = new BenchAxis("第一片：0 红 1 绿 2 蓝", "", 0, 2000, 1000, 0);
                B = new BenchAxis("第二片：0 红 1 绿 2 蓝", "", 0, 2000, 1000, 2000);
                Goal = "保持白光入射。对比同色与异色滤片，交换顺序后再验证。";
                Assumptions = "理想滤片只透对应的单个颜色通道。忽略滤片漏光和吸收损耗。";
            }
        }
        if (Id == 111)
        {
            A = Mode < 2 ? new BenchAxis("眼球屈光力", "D", 35000, 50000, 100, 46000) : new BenchAxis("物距", "cm", 2000, 40000, 500, Mode == 2 ? 30000 : (Mode == 3 ? 15000 : 6000));
            B = Mode < 2 ? new BenchAxis("矫正镜片", "D", -8000, 8000, 100, 0) : new BenchAxis("光屏距", "cm", 5000, 50000, 500, 15000);
            Goal = Mode < 2 ? "调节矫正镜片，使焦点落到视网膜。" : "改变物距，并移动光屏找清晰像。比较能否投屏及放大倍率。";
            Assumptions = Mode < 2 ? "简化眼球，视网膜距等效透镜 24 mm。" : "近轴薄透镜，焦距 10 cm；屏距接近实像距离才合焦。";
        }
        if (Id == 118)
        {
            Goal = Mode < 2 ? "移动两端卡口，先估读两端再求差。" : "固定基准周期，对比测一次和连续测十次，再改变起止反应差重复测量。";
            Assumptions = Mode < 2 ? "主尺分度值 1 mm，估读到 0.1 mm。" : "示意秒表；起止反应差影响总读数，且未考虑每次摆动自身波动。";
            if (Mode < 2)
            {
                A = new BenchAxis("起点", "cm", 0, 5000, 10, 1300);
                B = new BenchAxis("物体长度", "cm", 1000, 10000, 10, 7220);
            }
            else
            {
                A = new BenchAxis("基准周期", "s", 700, 2300, 50, 1600);
                B = new BenchAxis("起止反应差", "s", -300, 300, 10, 100);
            }
        }
        SyncBenchColors();
        if (ownCanvas != UsesOwnCanvas())
        {
            Parts.Source = UsesOwnCanvas() ? "" : "lab" + Id + ".amob";
        }
        Parts.Visibility = UsesOwnCanvas() ? Visibility.Hidden : Visibility.Visible;
        UpdateBench();
    }
    public void Nudge(int axis, int direction)
    {
        if (!AxisActive(axis)) { return; }
        if (axis == 1) { A.Move(A.Index + direction); }
        else { B.Move(B.Index + direction); }
        UpdateBench();
    }
    public void Seek(int axis, float fraction)
    {
        if (!AxisActive(axis)) { return; }
        if (axis == 1) { A.Seek(fraction); }
        if (axis == 2) { B.Seek(fraction); }
        UpdateBench();
    }
    public bool AxisActive(int axis) { return Id != 100 || axis != 2 || Mode == 2; }
    public bool Hidden(int axis)
    {
        return Mode == 1 && ((Id == 113 && axis == 1) || (Id == 118 && axis == 2));
    }
    public bool EvidenceReady()
    {
        return valid && !Hidden(1) && !Hidden(2)
            && (Id != 106 || Math.Absf(A.Value() - B.Value()) < 0.5f)
            && (Id != 114 || (A.Index > 0 && B.Index > 0));
    }
    public int ConditionKey()
    {
        if (!EvidenceReady()) { return 0; }
        if (Id == 118) { return Mode >= 2 ? Mode - 1 : 0; }
        return Mode + 1;
    }
    public string Summary()
    {
        return ModeName() + "   " + A.Reading() + (AxisActive(2) ? "  /  " + B.Reading() : "") + "    " + Result;
    }
    private string F(float v) { return BenchAxis.Format(v); }
    private string Round2(float v)
    {
        return F((float)((int)(Math.Absf(v) * 100.0f + 0.5f)) * (v < 0.0f ? -0.01f : 0.01f));
    }
    // Inverse sine in degrees; sine is monotone on the incident quadrant.
    private float Degrees(float sine)
    {
        float lo = 0.0f;
        float hi = 90.0f;
        int i = 0;
        while (i < 22)
        {
            float mid = (lo + hi) * 0.5f;
            if (Math.Sinf(mid * 0.01745329252f) < sine) { lo = mid; } else { hi = mid; }
            i = i + 1;
        }
        return lo;
    }
    private float SpreadingLoss(float distance)
    {
        float d = distance;
        float loss = 0.0f;
        while (d >= 2.0f) { d = d * 0.5f; loss = loss + 6.0205999f; }
        float z = (d - 1.0f) / (d + 1.0f);
        float term = z;
        int n = 1;
        while (n <= 13)
        {
            loss = loss + 17.371779f * term / (float)n;
            term = term * z * z;
            n = n + 2;
        }
        return loss;
    }
    private void UpdateBench()
    {
        float a = A.Value();
        float b = B.Value();
        output = 0.0f;
        aux = 0.0f;
        valid = true;
        Parts.SetNodeTarget("HandleA", A.X(), 350.0f);
        Parts.SetNodeTarget("IndexA", A.X(), 350.0f);
        Parts.SetNodeTarget("HandleB", B.X(), 430.0f);
        Parts.SetNodeTarget("IndexB", B.X(), 430.0f);
        if (Id == 100)
        {
            bool bell = Mode == 2;
            Parts.SetNodeTarget("ForkRig", bell ? -1500.0f : 0.0f, 0.0f);
            Parts.SetNodeTarget("BellRig", bell ? 0.0f : -1500.0f, 0.0f);
            Parts.SetNodeTarget("HandleB", bell ? B.X() : -1500.0f, 430.0f);
            Parts.SetNodeTarget("IndexB", bell ? B.X() : -1500.0f, 430.0f);
            aux = Mode == 1 ? 0.0f : a;
            output = bell ? aux * b / 100.0f : aux;
            Result = bell ? (output <= 0.0f ? "罩外接收信号为零（示意）" : "罩外仍可接收")
                          : (aux > 0.0f ? "轻球被弹开" : "轻球不被弹开");
            Evidence = bell ? "对照罩内振动和罩外接收两条示意读数；调气压时不要同时改激励。"
                            : "对照轻球和声源示意信号；按住叉臂使声源停振，已发出的声波仍可继续传播。";
        }
        if (Id == 102)
        {
            output = a - SpreadingLoss(b) - (Mode == 1 ? 6.0f : (Mode == 2 ? 10.0f : 0.0f));
            aux = 240.0f + 30.0f * (b - 1.0f);
            Parts.SetNodeTarget("Slide", aux, 256.0f);
            Result = Round2(output) + " dB";
            Evidence = "测点声级   " + Result + "。耳侧估计值 " + Round2(output - (Mode == 3 ? 15.0f : 0.0f)) + " dB。距离加倍，几何扩散约降低 6 dB。";
        }
        if (Id == 103 && Mode == 3)
        {
            output = 2.0f * a / b;
            Result = "往返时间  " + Round2(output) + " s";
            Evidence = "回波经过两倍单程距离。由 " + Round2(output) + " s 估算时，请用总路程除以 2。";
        }
        if (Id == 103 && Mode < 3)
        {
            output = Mode == 0 ? 100.0f : (Mode == 1 ? 1.0f : 0.5f);
            aux = a * output / 1000.0f;
            Parts.SetNodeTarget("Slide", 707.0f, 93.0f + (float)Mode * 65.0f);
            Result = a == 0.0f || b == 0.0f ? "无振动" : (a < 20.0f ? "次声" : (a > 20000.0f ? "超声" : "可听频段"));
            Evidence = "观察窗 " + F(output) + " ms。 " + (a == 0.0f || b == 0.0f ? "此时没有振动波形。" : "窗口内共 " + F(aux) + " 个周期，周期约 " + F(1000.0f / a) + " ms。");
        }
        if (Id == 104 && Mode >= 2)
        {
            if (Mode == 4)
            {
                string channel = a == 0.0f ? "红光" : (a == 1.0f ? "绿光" : "蓝光");
                Result = a == b ? "末端仍有" + channel : "末端无光";
                Evidence = "第一片后只余" + channel + "。第二片只透自己的颜色，串联不是色光叠加。";
            }
            else
            {
                output = 41.8f - (b - 400.0f) * 4.6f / 300.0f;
                Result = a == 0.0f ? "无入射光" : (Mode == 2 ? "展开色带" : "色带重合为白光");
                Evidence = "同一玻璃中紫光偏折比红光大；" + F(b) + " nm 示意偏折 " + Round2(output) + "°。";
            }
        }
        if (Id == 104 && Mode < 2)
        {
            Parts.SetNodeTarget("Slide", 245.0f + 2.0f * a, 250.0f);
            Result = "RGB  " + F(a) + " / " + F(b) + " / " + (Mode == 1 ? "100" : "0");
            Evidence = "白卡反射各入射通道。红卡只保留 " + F(a) + "% 的红通道，绿光和蓝光被吸收。";
        }
        if (Id == 106)
        {
            output = Math.Absf(a - b);
            bool same = output < 0.5f;
            Result = Mode == 0 ? (same ? "替代物与像重合" : "替代物未重合") : "光屏上无像";
            Evidence = Mode == 0 ? "物距 " + F(a) + " cm；重合时替代物距离等于像距。当前偏差 " + F(output) + " cm。"
                                  : (same ? "光屏已在虚像位置，仍接不到像。观察者在镜前仍能看见虚像。" : "先将光屏放到与物距相同的镜后位置，再记录检验。");
        }
        if (Id == 114)
        {
            output = 100.0f - b * 0.4f;
            aux = output - a * b * (Mode == 0 ? 0.004f : (Mode == 1 ? 0.003f : 0.005f));
            Result = "剩余质量  对照 " + Round2(output) + " g  /  实验 " + Round2(aux) + " g";
            Evidence = "实验盘比对照盘多损失 " + Round2(output - aux) + " g。时间为零或条件相同只能作基线，不能作为差异证据。";
        }
        if (Id == 108)
        {
            float rad = a * 0.01745329252f;
            float sine = Math.Sinf(rad) * (Mode == 0 ? 1.0f / b : b);
            valid = sine <= 1.0f && a < 90.0f;
            output = valid ? Degrees(sine) : 0.0f;
            Parts.SetNodeTarget("Slide", 400.0f - 140.0f * Math.Sinf(rad), 151.0f - 140.0f * Math.Cosf(rad));
            Result = a == 90.0f ? "掠射极限" : (valid ? "折射角  " + Round2(output) + "°" : "全反射");
            Evidence = "入射角 " + F(a) + "°。 " + (Mode == 1 && b > 1.0f ? "临界角约 " + Round2(Degrees(1.0f / b)) + "°。超过临界角后不再有折射光。" : "两侧折射率与各自角度正弦的乘积相等。");
        }
        if (Id == 109)
        {
            output = 350.0f + (Mode == 0 ? 10.0f : -10.0f) * a;
            Parts.SetNodeTarget("Slide", output, 269.0f);
            Parts.SetNodeTarget("ConvexGlass", Mode == 0 ? 350.0f : -1200.0f, 138.0f);
            Parts.SetNodeTarget("ConcaveGlass", Mode == 1 ? 350.0f : -1200.0f, 138.0f);
            Result = (Mode == 0 ? "实焦点  +" : "虚焦点  −") + F(a) + " cm";
            Evidence = b == 0.0f ? "只有轴上光线，不能据此定位焦点。金色刻线标出理论位置。" : (Mode == 0 ? "会聚位置由焦距决定。改变光束宽度，焦点不动。" : "折射光发散，反向延长线交在入射侧虚焦点。");
        }
        if (Id == 111 && Mode >= 2)
        {
            output = Math.Absf(a - 10.0f) < 0.01f ? 0.0f : 10.0f * a / (a - 10.0f);
            Result = a < 10.0f ? "正立放大虚像；光屏接不到" : (a == 10.0f ? "焦点处无有限像" : (Math.Absf(output - b) < 0.6f ? "光屏合焦" : "光屏未合焦"));
            Evidence = a == 10.0f ? "出射光近似平行。" : "像距 " + Round2(output) + " cm；放大倍率 " + Round2(Math.Absf(output) / a) + " 倍。负像距标记虚像。";
        }
        if (Id == 111 && Mode < 2)
        {
            float power = a + b - (Mode == 0 ? 0.0f : 4.0f);
            output = 1000.0f / power;
            aux = 370.0f + output * 9.7f;
            Parts.SetNodeTarget("Slide", aux, 269.0f);
            Result = Math.Absf(output - 24.0f) < 0.05f ? "近似合焦" : (output < 24.0f ? "焦点在视网膜前" : "焦点在视网膜后");
            Evidence = "像距 " + Round2(output) + " mm，视网膜在 24 mm 处。偏差小于 0.05 mm 记作近似合焦。负镜片发散，正镜片会聚。";
        }
        if (Id == 112)
        {
            int band = a < 380.0f ? 2 : (a > 780.0f ? 0 : 1);
            output = band == Mode ? b : 0.0f;
            Parts.SetNodeTarget("Slide", 100.0f + a - 300.0f, 230.0f);
            Result = "响应  " + F(output) + "%";
            Evidence = (band == 2 ? "紫外区。" : (band == 0 ? "红外区。" : "可见区。")) + "只有探头匹配且有入射光时才会产生响应。";
        }

        if (Id == 113)
        {
            valid = b >= 10.0f && b < 90.0f;
            Parts.SetNodeTarget("Probe", 245.0f, 153.0f + b);
            float level = -132.0f + (70.0f - a) * 1.5f;
            int i = 0;
            while (i < 12)
            {
                float center = level - 5.0f - (float)i * 10.0f;
                Parts.SetNodeTarget("Cover" + i, 0.0f, center < -137.0f ? -137.0f : center);
                i = i + 1;
            }
            Parts.SetNodeTarget("Meniscus", 0.0f, level);
            Result = !valid ? "读数无效" : (Mode == 1 ? "请读液柱" : F(a) + " °C");
            Evidence = b < 10.0f ? "感温泡没有完全浸没。液柱仅作示意，不能报告样品温度。" : (b >= 90.0f ? "感温泡触底，向上移动。" : "已浸没且未碰底。每大格 10 °C，每小格 2.5 °C，平视液柱上端。");
        }
        if (Id == 115)
        {
            float t = a * b / 100.0f;
            output = Mode == 1 ? 20.0f - 0.31f * t : (t < 30.0f ? 20.0f - t / 1.5f : (t <= 80.0f ? 0.0f : -(t - 80.0f) * 0.45f));
            Result = "温度 " + Round2(output) + " °C";
            Evidence = Mode == 1 ? "冷却模型未出现固定凝固平台。" : (t < 30.0f ? "液体降温。" : (t <= 80.0f ? "固液共存；凝固持续放热，温度不变。" : "完全凝固后，固体继续降温。"));
        }
        if (Id == 116)
        {
            bool change = Mode == 0 ? a < -5.0f : (Mode == 1 ? a < 0.0f : a != 0.0f);
            output = change ? b / 20.0f : 0.0f;
            Parts.SetNodeTarget("Slide", 245.0f + a * 2.0f, 124.0f);
            if (Mode == 0 && a > 0.0f) { change = false; }
            Result = b == 0.0f ? "观察起点" : (!change ? "未显示相变" : (Mode == 0 ? "凝华 · 放热" : (Mode == 1 ? "凝固 · 放热" : (a < 0.0f ? "升华 · 吸热" : "熔化 · 吸热"))));
            Evidence = Mode == 0 ? "潮湿气体接触低于霜点的冷面，直接形成冰晶。" : (Mode == 1 ? "水滴在冷台上结冰，起点是液态。" : "干燥空气中，冰可在零下直接变成水蒸气。高于 0 °C 时示意熔化。");
        }
        if (Id == 117)
        {
            float baseHeight = Mode == 0 ? 1000.0f : 2500.0f;
            output = a - b * 0.01f;
            if (b > baseHeight) { output = output + (b - baseHeight) * 0.004f; }
            valid = b >= baseHeight;
            Parts.SetNodeTarget("Slide", 291.0f, 208.0f - b * 0.028f);
            Result = "气团  " + Round2(output) + " °C";
            Evidence = "估算云底 " + F(baseHeight) + " m。 " + (valid ? "达到饱和，可形成云滴或冰晶。形成云不一定会降水。" : "尚未饱和。地表水蒸发吸热，水蒸气随气团上升。");
        }
        if (Id == 118 && Mode >= 2)
        {
            float count = Mode == 2 ? 1.0f : 10.0f;
            output = count * a + b;
            aux = output / count;
            Result = "秒表示数 " + F(output) + " s；估计周期 " + F(aux) + " s";
            Evidence = "相同反应差下，总时间除以次数；每周期偏差 " + F(Math.Absf(aux - a)) + " s。换一个反应差重复计时。";
            Parts.SetNodeTarget("Slide", -1500.0f, 106.0f);
            Parts.SetNodeTarget("End", -1500.0f, 106.0f);
        }
        if (Id == 118 && Mode < 2)
        {
            output = a + b;
            Parts.SetNodeTarget("Slide", 100.0f + a * 40.0f, 106.0f);
            Parts.SetNodeTarget("End", 100.0f + output * 40.0f, 106.0f);
            Result = Mode == 1 ? "请读尺" : "长度  " + Round2(b) + " cm";
            Evidence = Mode == 1 ? "读出两端位置，相减后切回校准档。请注意估读位。" : "末刻度 " + Round2(output) + " cm 减初刻度 " + Round2(a) + " cm。移动起点不改变物长。";
        }
        if (Id == 119)
        {
            float waitSec = Mode == 0 ? 0.0f : (Mode == 1 ? 10.0f : 30.0f);
            output = 50.0f / a + 50.0f / b + waitSec;
            aux = carPosition <= 50.0f ? carPosition / a : 50.0f / a + waitSec + (carPosition - 50.0f) / b;
            Parts.SetNodeTarget("Slide", 80.0f + 6.4f * carPosition, 201.0f);
            Result = "平均  " + Round2(100.0f / output) + " m/s";
            Evidence = "总时间 " + Round2(output) + " s。小车到 " + F(carPosition) + " m 处用时 " + Round2(aux) + " s。总路程固定为 100 m。";
        }
        if (Id == 121)
        {
            float frameV = Mode == 0 ? 0.0f : (Mode == 1 ? 20.0f : a);
            float offset = Mode == 1 ? 50.0f : 0.0f;
            output = 50.0f - offset + (20.0f - frameV) * b;
            aux = (a - frameV) * b - offset;
            Parts.SetNodeTarget("TrainA", 370.0f + output * 1.1f, 120.0f);
            Parts.SetNodeTarget("TrainB", 370.0f + aux * 1.1f, 236.0f);
            Result = "间距  " + Round2(Math.Absf(output - aux)) + " m";
            Evidence = "相对所选参照物，甲的位置 " + Round2(output) + " m，乙的位置 " + Round2(aux) + " m。向右为正。 " + (a > 20.0f ? "追上时刻 " + Round2(50.0f / (a - 20.0f)) + " s。" : "乙不能追上甲。");
        }
        InvalidateDraw();
        var callback = Changed;
        if (callback != null) { callback(Id); }
    }

    private void DragAt(float x, float y)
    {
        if (drag == 1 || drag == 2) { Seek(drag, (x - 80.0f) / 640.0f); return; }
        if (Id == 102) { B.Seek((x - 240.0f) / 450.0f); }
        if (Id == 104 && Mode < 2) { A.Seek((x - 245.0f) / 200.0f); }
        if (Id == 108)
        {
            float dx = Math.Absf(x - 400.0f);
            float dy = 151.0f - y;
            float r = Math.Sqrtf(dx * dx + dy * dy);
            if (r > 5.0f) { A.Seek(dy < 0.0f ? 1.0f : Degrees(dx / r) / 90.0f); }
        }
        if (Id == 109) { A.Seek((Math.Absf(x - 350.0f) - 50.0f) / 250.0f); }
        if (Id == 111 && Mode < 2 && x > 370.0f)
        {
            float correction = 9700.0f / (x - 370.0f) - A.Value() + (Mode == 0 ? 0.0f : 4.0f);
            B.Seek((correction + 8.0f) / 16.0f);
        }
        if (Id == 112) { A.Seek((x - 100.0f) / 600.0f); }
        if (Id == 113) { B.Seek((y - 133.0f) / 120.0f); }
        if (Id == 116) { A.Seek((x - 185.0f) / 80.0f); }
        if (Id == 117) { B.Seek((208.0f - y) / 140.0f); }
        if (Id == 118 && Mode < 2)
        {
            if (drag == 3) { A.Seek((x - 100.0f) / 200.0f); }
            else { B.Seek(((x - 100.0f) / 40.0f - A.Value() - 1.0f) / 9.0f); }
        }
        if (Id == 119) { carPosition = (float)((int)(Math.Clampf((x - 80.0f) / 6.4f, 0.0f, 100.0f) * 10.0f + 0.5f)) / 10.0f; }
        if (Id == 121) { B.Seek((x - 80.0f) / 640.0f); }
        if (Id == 103 && Mode < 3) { B.Seek(Math.Absf(y - 148.0f) / 72.0f); }
        UpdateBench();
    }
    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        float x = e.X - this.LayoutX;
        float y = e.Y - this.LayoutY;
        drag = y >= 391.0f ? 2 : (y >= 310.0f ? 1 : 3);
        if (Id == 118 && Mode < 2 && drag == 3 && x > 100.0f + 40.0f * (A.Value() + B.Value() * 0.5f)) { drag = 4; }
        this.CaptureMouse();
        DragAt(x, y);
        e.Handled = true;
    }
    public override void OnMouseMove(MouseEventArgs e)
    {
        if (drag == 0) { return; }
        DragAt(e.X - this.LayoutX, e.Y - this.LayoutY);
        e.Handled = true;
    }
    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        drag = 0;
        this.ReleaseMouseCapture();
        e.Handled = true;
    }

    private void Label(DrawingContext dc, string text, float x, float y, uint color)
    {
        dc.DrawText(text, x, y, 300.0f, 20.0f, "Droid Sans Fallback", 13.0f, color);
    }
    private void DrawAxis(DrawingContext dc, BenchAxis axis, float y, uint color, int key)
    {
        float trackX = 80.0f;
        float trackW = 640.0f;
        // Clean warm-paper slider plate rendered ONLY for active axes (no empty dead 2nd rack!)
        dc.FillRoundedRect(58.0f, y - 38.0f, 684.0f, 70.0f, 9.0f, 9.0f, ParseUtil.ParseColor("#F2FEFDFB"));
        dc.StrokeRoundedRect(58.0f, y - 38.0f, 684.0f, 70.0f, 9.0f, 9.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
        Label(dc, axis.Name + "    " + (Hidden(key) ? "读数已遮挡" : axis.Reading()), 76.0f, y - 31.0f, color);
        dc.DrawText("步长 " + axis.Increment(), 560.0f, y - 30.0f, 162.0f, 18.0f, "Droid Sans Fallback", 11.5f, dim, HorizontalAlignment.Right, VerticalAlignment.Top);
        // Track groove + filled bar
        dc.FillRoundedRect(trackX, y - 3.0f, trackW, 6.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFE4DDD0"));
        float fx = Math.Clampf(axis.X() - trackX, 0.0f, trackW);
        if (fx > 2.0f) { dc.FillRoundedRect(trackX, y - 3.0f, fx, 6.0f, 3.0f, 3.0f, color); }
        int i = 0;
        while (i <= 50)
        {
            float x = trackX + 12.8f * (float)i;
            dc.DrawLine(x, y + 6.0f, x, y + (i % 5 == 0 ? 15.0f : 10.0f), i % 5 == 0 ? white : dim, i % 5 == 0 ? 1.2f : 0.8f);
            if (i % 5 == 0)
            {
                float value = (float)axis.Low / 1000.0f + (float)(axis.Count * axis.Step) * (float)i / 50000.0f;
                Label(dc, F(value), x - 11.0f, y + 16.0f, white);
            }
            i = i + 1;
        }
        // Tactile thumb knob
        dc.FillEllipse(axis.X(), y, 10.0f, 10.0f, ParseUtil.ParseColor("#331D9CB5"));
        dc.FillEllipse(axis.X(), y, 6.5f, 6.5f, color);
        dc.FillEllipse(axis.X(), y, 2.8f, 2.8f, ParseUtil.ParseColor("#FFFFFFFF"));
    }
    private void Ray(DrawingContext dc, float x, float y, float u, float v, uint color)
    {
        dc.DrawLine(x, y, u, v, color, 2.0f);
        float dx = u - x;
        float dy = v - y;
        float d = Math.Sqrtf(dx * dx + dy * dy);
        if (d < 20.0f) { return; }
        float cx = x + dx * 0.54f;
        float cy = y + dy * 0.54f;
        dx = dx / d;
        dy = dy / d;
        dc.DrawLine(cx, cy, cx - 8.0f * dx + 4.0f * dy, cy - 8.0f * dy - 4.0f * dx, color, 2.0f);
        dc.DrawLine(cx, cy, cx - 8.0f * dx - 4.0f * dy, cy - 8.0f * dy + 4.0f * dx, color, 2.0f);
    }
    public override void OnRender(DrawingContext dc)
    {
        if (A == null || B == null) { return; }
        SyncBenchColors();
        float bw = this.ActualWidth > 200.0f ? this.ActualWidth : 800.0f;
        float bh = this.ActualHeight > 200.0f ? this.ActualHeight : 480.0f;
        Wireframe3DApparatus.DrawStudioBench3D(dc, 0.0f, 0.0f, bw, bh, 296.0f);
        float a = A.Value();
        float b = B.Value();
        DrawAxis(dc, A, 350.0f, blue, 1);
        if (AxisActive(2)) { DrawAxis(dc, B, 430.0f, yellow, 2); }
        if (Id == 115)
        {
            dc.DrawLine(125.0f, 205.0f, 665.0f, 205.0f, dim, 1.0f);
            dc.DrawLine(125.0f, 59.0f, 125.0f, 278.0f, dim, 1.0f);
            dc.DrawLine(120.0f, 125.0f, 125.0f, 125.0f, dim, 1.0f);
            dc.DrawLine(120.0f, 265.0f, 125.0f, 265.0f, dim, 1.0f);
            dc.DrawText("+20", 88.0f, 117.0f, 32.0f, 16.0f, "Droid Sans Fallback", 11.0f, dim);
            dc.DrawText("0 °C", 86.0f, 196.0f, 34.0f, 16.0f, "Droid Sans Fallback", 11.0f, white);
            dc.DrawText("-15", 88.0f, 257.0f, 32.0f, 16.0f, "Droid Sans Fallback", 11.0f, dim);
            float x = 125.0f;
            float y = 125.0f;
            int i = 1;
            while (i <= 120)
            {
                float t = (float)i * b / 100.0f;
                float v = Mode == 1 ? 20.0f - 0.31f * t : (t < 30.0f ? 20.0f - t / 1.5f : (t <= 80.0f ? 0.0f : -(t - 80.0f) * 0.45f));
                float x2 = 125.0f + 4.5f * (float)i;
                float y2 = 205.0f - 4.0f * v;
                dc.DrawLine(x, y, x2, y2, blue, 2.0f);
                x = x2; y = y2; i = i + 1;
            }
            dc.FillEllipse(125.0f + 4.5f * a, 205.0f - 4.0f * output, 5.0f, 5.0f, yellow);
            Label(dc, "温度 / °C", 126.0f, 40.0f, white);
            Label(dc, "时间 / s", 622.0f, 286.0f, white);
        }
        if (Id == 103 && Mode == 3)
        {
            Ray(dc, 155.0f, 115.0f, 620.0f, 115.0f, blue);
            Ray(dc, 620.0f, 169.0f, 155.0f, 169.0f, yellow);
            Label(dc, "发射信号", 270.0f, 86.0f, blue);
            Label(dc, "收到回波  " + Round2(output) + " s", 270.0f, 180.0f, yellow);
        }
        if (Id == 111 && Mode >= 2)
        {
            dc.DrawLine(100.0f, 152.0f, 705.0f, 152.0f, dim, 1.0f);
            dc.DrawLine(400.0f, 70.0f, 400.0f, 220.0f, blue, 4.0f);
            float obj = 400.0f - 5.0f * a;
            float screen = 400.0f + 5.0f * b;
            dc.DrawLine(obj, 115.0f, obj, 152.0f, yellow, 3.0f);
            dc.DrawLine(screen, 105.0f, screen, 215.0f, white, 3.0f);
            Label(dc, Result, 286.0f, 240.0f, yellow);
        }
        if (Id == 104 && Mode >= 2)
        {
            if (Mode == 4)
            {
                uint filtered = ParseUtil.ParseColor(a == 0.0f ? "#FFFF655F" : (a == 1.0f ? "#FF62DF91" : "#FF56ADFF"));
                Ray(dc, 125.0f, 136.0f, 305.0f, 136.0f, white);
                Ray(dc, 305.0f, 136.0f, 510.0f, 136.0f, filtered);
                if (a == b) { Ray(dc, 510.0f, 136.0f, 690.0f, 136.0f, filtered); }
                dc.DrawLine(305.0f, 94.0f, 305.0f, 179.0f, dim, 4.0f);
                dc.DrawLine(510.0f, 94.0f, 510.0f, 179.0f, dim, 4.0f);
                Label(dc, "滤片一", 276.0f, 185.0f, white);
                Label(dc, "滤片二", 484.0f, 185.0f, white);
            }
            else
            {
                dc.DrawPath("M 0 100 L 49 0 L 100 100 Z", 260.0f, 83.0f, 112.0f, 123.0f,
                    ParseUtil.ParseColor("#265CCCEE"), 0u, 0.0f);
                dc.DrawLine(260.0f, 206.0f, 315.0f, 83.0f, white, 2.0f);
                dc.DrawLine(315.0f, 83.0f, 372.0f, 206.0f, white, 2.0f);
                dc.DrawLine(372.0f, 206.0f, 260.0f, 206.0f, white, 2.0f);
                if (a > 0.0f)
                {
                    Ray(dc, 105.0f, 155.0f, 283.0f, 155.0f, white);
                    dc.DrawLine(283.0f, 155.0f, 348.0f, 155.0f, ParseUtil.ParseColor("#BBFFFFFF"), 2.0f);
                    if (Mode == 3)
                    {
                        // Draw inverted second prism (base up at y=144, apex down at y=236)
                        dc.DrawPath("M 0 0 L 100 0 L 50 100 Z", 574.0f, 144.0f, 88.0f, 92.0f,
                            ParseUtil.ParseColor("#335CCCEE"), ParseUtil.ParseColor("#AA9AE8FF"), 1.6f);
                    }
                    int i = 0;
                    while (i < 5)
                    {
                        string col = i == 0 ? "#FFFF655F" : (i == 1 ? "#FFFFC162" : (i == 2 ? "#FF62DF91" : (i == 3 ? "#FF56ADFF" : "#FFB988FF")));
                        float endpoint = 163.0f + 14.0f * (float)i;
                        dc.DrawLine(348.0f, 155.0f, 600.0f, endpoint, ParseUtil.ParseColor(col), 3.0f);
                        if (Mode == 3)
                        {
                            // Inverted prism bends ALL rays upward (violet more than red) to re-emerge parallel
                            float exitY = 158.0f + 2.5f * (float)i;
                            dc.DrawLine(600.0f, endpoint, 646.0f, exitY, ParseUtil.ParseColor(col), 2.2f);
                        }
                        i = i + 1;
                    }
                    float probeY = 163.0f + (700.0f - b) * 56.0f / 300.0f;
                    dc.DrawLine(348.0f, 155.0f, 600.0f, probeY, white, 1.4f);
                    dc.FillEllipse(600.0f, probeY, 4.5f, 4.5f, yellow);
                    Label(dc, F(b) + " nm   偏折 " + Round2(output) + "°", 468.0f, 92.0f, yellow);
                    if (Mode == 3)
                    {
                        Ray(dc, 646.0f, 163.0f, 742.0f, 163.0f, white);
                        Label(dc, "复合成平行白光", 648.0f, 134.0f, white);
                    }
                }
            }
        }
        if (Id == 106)
        {
            float objectX = 400.0f - a * 2.6f;
            float imageX = 400.0f + a * 2.6f;
            float toolX = 400.0f + b * 2.6f;
            Wireframe3DApparatus.DrawWirePlane3D(dc, 396.0f, 266.0f, 404.0f, 266.0f, 198.0f, 22.0f, -12.0f,
                ParseUtil.ParseColor("#385CA8D4"), blue);
            dc.DrawLine(130.0f, 200.0f, 675.0f, 200.0f, dim, 1.0f);
            Wireframe3DApparatus.DrawWireCylinder3D(dc, objectX, 152.0f, 7.5f, 3.0f, 46.0f, 0.0f, 0u,
                ParseUtil.ParseColor("#FFF4E4CA"), yellow, Wireframe3DApparatus.HiddenInk());
            Wireframe3DApparatus.DrawFlame3D(dc, objectX, 149.0f, 0.58f, ParseUtil.ParseColor("#FFEFA038"), ParseUtil.ParseColor("#FFFFF3B0"), 0.0f);
            Wireframe3DApparatus.DrawDashed(dc, imageX, 142.0f, imageX, 196.0f, dim, 2.2f, 6.0f);
            Wireframe3DApparatus.DrawWirePlane3D(dc, toolX - 3.0f, 204.0f, toolX + 3.0f, 204.0f, 74.0f, 12.0f, -7.0f,
                ParseUtil.ParseColor("#66FEFDFB"), white);
            Label(dc, "玻璃板", 374.0f, 40.0f, blue);
            Label(dc, "物体", objectX - 12.0f, 219.0f, yellow);
            Label(dc, Mode == 0 ? "替代物" : "光屏", toolX - 10.0f, 100.0f, white);
            Label(dc, "虚像位置", imageX - 22.0f, 219.0f, dim);
        }
        if (Id == 114)
        {
            float tilt = Math.Clampf((aux - output) * 0.12f, -10.0f, 10.0f);
            float rider = Math.Clampf(aux / 100.0f, 0.0f, 1.0f);
            Wireframe3DApparatus.DrawBalance3D(dc, 402.0f, 272.0f, 0.96f, tilt,
                "对照盘 " + Round2(output) + " g", "实验盘 " + Round2(aux) + " g", true, rider);
            float rad = tilt * 0.01745329252f;
            float lPanX = 402.0f - Math.Cosf(rad) * 104.0f * 0.96f;
            float lPanY = (272.0f - 22.0f * 0.96f - 98.0f * 0.96f - Math.Sinf(rad) * 104.0f * 0.96f) - 22.0f * 0.96f;
            float rPanX = 402.0f + Math.Cosf(rad) * 104.0f * 0.96f;
            float rPanY = (272.0f - 22.0f * 0.96f - 98.0f * 0.96f + Math.Sinf(rad) * 104.0f * 0.96f) - 22.0f * 0.96f;
            float bh = Math.Clampf(14.0f + output * 0.08f, 14.0f, 34.0f);
            Wireframe3DApparatus.DrawWireBox3D(dc, lPanX - 18.0f, lPanY - bh, 36.0f, bh, 12.0f,
                ParseUtil.ParseColor("#66157A8E"), ParseUtil.ParseColor("#44157A8E"), ParseUtil.ParseColor("#880E5868"),
                blue, Wireframe3DApparatus.HiddenInk());
            Wireframe3DApparatus.DrawWeight3D(dc, rPanX, rPanY - 1.0f, 24.0f, Math.Clampf(14.0f + aux * 0.08f, 14.0f, 34.0f),
                Round2(aux) + "g", Wireframe3DApparatus.Ink());
        }
        if (Id == 118 && Mode >= 2)
        {
            Wireframe3DApparatus.DrawWireBox3D(dc, 391.0f, 52.0f, 18.0f, 14.0f, 8.0f,
                Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(),
                Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
            dc.FillEllipse(400.0f, 115.0f, 50.0f, 50.0f, Wireframe3DApparatus.MetalSide());
            dc.FillEllipse(400.0f, 115.0f, 45.0f, 45.0f, ParseUtil.ParseColor("#FFFEFDFB"));
            dc.StrokeEllipse(400.0f, 115.0f, 45.0f, 45.0f, blue, 1.8f);
            float theta = output * 0.10471976f;
            dc.DrawLine(400.0f, 115.0f, 400.0f + Math.Sinf(theta) * 36.0f, 115.0f - Math.Cosf(theta) * 36.0f, yellow, 3.0f);
            dc.FillEllipse(400.0f, 115.0f, 4.0f, 4.0f, Wireframe3DApparatus.Ink());
            Label(dc, "秒表   " + F(output) + " s", 330.0f, 178.0f, white);
            Label(dc, "平均每次   " + F(aux) + " s", 330.0f, 204.0f, yellow);
        }
        if (Id == 100)
        {
            bool bell = Mode == 2;
            if (!bell)
            {
                // 3D Wireframe tuning fork + resonance box + retort stand + ping-pong ball
                Wireframe3DApparatus.DrawWireBox3D(dc, 256.0f, 208.0f, 118.0f, 52.0f, 26.0f,
                    ParseUtil.ParseColor("#FFF4E7D3"), ParseUtil.ParseColor("#FFEAD9BE"), ParseUtil.ParseColor("#FFD8C3A3"),
                    Wireframe3DApparatus.Amber(), Wireframe3DApparatus.HiddenInk());
                dc.FillEllipse(314.0f, 234.0f, 14.0f, 10.0f, ParseUtil.ParseColor("#33242A30"));
                Wireframe3DApparatus.DrawWireCylinder3D(dc, 315.0f, 174.0f, 5.0f, 2.0f, 34.0f, 0.0f, 0u,
                    Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
                Wireframe3DApparatus.DrawWireBox3D(dc, 291.0f, 164.0f, 48.0f, 10.0f, 6.0f,
                    Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(),
                    Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
                Wireframe3DApparatus.DrawWireBox3D(dc, 291.0f, 68.0f, 9.0f, 96.0f, 6.0f,
                    Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(),
                    Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
                Wireframe3DApparatus.DrawWireBox3D(dc, 330.0f, 68.0f, 9.0f, 96.0f, 6.0f,
                    Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(),
                    Wireframe3DApparatus.Ink(), Wireframe3DApparatus.HiddenInk());
                Wireframe3DApparatus.DrawRetortStand3D(dc, 476.0f, 272.0f, 52.0f, 62.0f, 399.0f);
                float bx = 399.0f + aux * 0.42f;
                float by = 148.0f - aux * 0.14f;
                dc.DrawLine(399.0f, 62.0f, bx, by, Wireframe3DApparatus.Ink(), 1.3f);
                Wireframe3DApparatus.DrawWireSphere3D(dc, bx, by, 11.0f, ParseUtil.ParseColor("#FFFBE6C8"), yellow, Wireframe3DApparatus.HiddenInk());
                if (Mode == 1)
                {
                    Wireframe3DApparatus.DrawWireBox3D(dc, 326.0f, 118.0f, 18.0f, 18.0f, 8.0f,
                        ParseUtil.ParseColor("#99EFA038"), yellow, yellow, yellow, Wireframe3DApparatus.HiddenInk());
                    Label(dc, "夹住叉臂", 354.0f, 118.0f, yellow);
                }
                Label(dc, "轻球只用来指示叉臂是否振动", 226.0f, 21.0f, white);
            }
            else
            {
                Wireframe3DApparatus.DrawGlassJar3D(dc, 258.0f, 68.0f, 176.0f, 200.0f, 0.0f, 0u, blue, false, false, true);
                Wireframe3DApparatus.DrawWireBox3D(dc, 308.0f, 226.0f, 76.0f, 14.0f, 10.0f,
                    ParseUtil.ParseColor("#FFFBE6C8"), ParseUtil.ParseColor("#FFF7DCAA"), ParseUtil.ParseColor("#FFE4C58D"),
                    yellow, Wireframe3DApparatus.HiddenInk());
                Wireframe3DApparatus.DrawWireSphere3D(dc, 346.0f, 184.0f, 22.0f,
                    ParseUtil.ParseColor("#44FFB65E"), yellow, Wireframe3DApparatus.HiddenInk());
                dc.DrawLine(434.0f, 256.0f, 504.0f, 256.0f, Wireframe3DApparatus.Ink(), 4.0f);
                Label(dc, "固定电铃激励，只调罩内气压", 226.0f, 21.0f, white);
                Label(dc, "抽气口", 448.0f, 232.0f, white);
            }
            dc.FillRoundedRect(560.0f, 92.0f, 204.0f, 118.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#F2FEFDFB"));
            dc.StrokeRoundedRect(560.0f, 92.0f, 204.0f, 118.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
            Label(dc, bell ? "罩内振动" : "叉臂振动", 576.0f, 108.0f, white);
            Label(dc, bell ? "罩外接收" : "接收信号", 576.0f, 158.0f, white);
            dc.FillRoundedRect(576.0f, 132.0f, 168.0f, 10.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFE4DDD0"));
            dc.FillRoundedRect(576.0f, 182.0f, 168.0f, 10.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFE4DDD0"));
            if (aux > 0.0f) { dc.FillRoundedRect(576.0f, 132.0f, 1.68f * aux, 10.0f, 4.0f, 4.0f, blue); }
            if (output > 0.0f) { dc.FillRoundedRect(576.0f, 182.0f, 1.68f * output, 10.0f, 4.0f, 4.0f, yellow); }
        }
        if (Id == 102)
        {
            float span = aux - 186.0f;
            float last = 169.0f;
            int i = 1;
            while (i <= 160)
            {
                float u = (float)i / 160.0f;
                float amp = Mode == 1 ? 0.50f : (Mode == 2 && 169.0f + span * u > 207.0f ? 0.316f : 1.0f);
                float v = 169.0f + (a - 25.0f) * 0.42f * amp * Math.Sinf(u * 37.699f) / (1.0f + u * b);
                dc.DrawLine(169.0f + span * (float)(i - 1) / 160.0f, last, 169.0f + span * u, v, blue, 1.5f);
                last = v;
                i = i + 1;
            }
            if (Mode == 1)
            {
                dc.FillRoundedRect(52.0f, 243.0f, 108.0f, 10.0f, 2.0f, 2.0f, yellow);
                Label(dc, "减振垫", 82.0f, 263.0f, yellow);
            }
            if (Mode == 2)
            {
                dc.FillRoundedRect(192.0f, 76.0f, 16.0f, 172.0f, 3.0f, 3.0f, dim);
                Label(dc, "隔声屏", 176.0f, 49.0f, yellow);
            }
            if (Mode == 3)
            {
                Label(dc, "耳罩只衰减耳侧；测点不变", 339.0f, 48.0f, yellow);
            }
            Label(dc, Round2(output), aux - 20.0f, 146.0f, ParseUtil.ParseColor("#FF0D2628"));
            Label(dc, "测点 " + F(b) + " m", aux - 33.0f, 48.0f, white);
            Label(dc, "声级示意    ·    拖动测点改变距离", 282.0f, 12.0f, white);
        }
        if (Id == 103 && Mode < 3)
        {
            int i = 0;
            while (i <= 10)
            {
                float x = 258.0f + (float)i * 40.0f;
                dc.DrawLine(x, 72.0f, x, 224.0f, PhysicsThemeTokens.GridLine(), 1.0f);
                i = i + 1;
            }
            dc.DrawLine(258.0f, 148.0f, 658.0f, 148.0f, dim, 1.0f);
            float old = 148.0f;
            i = 1;
            while (i <= 400)
            {
                float y = 148.0f - b * 0.72f * Math.Sinf(6.2831853f * aux * (float)i / 400.0f);
                dc.DrawLine(257.0f + (float)i, old, 258.0f + (float)i, y, blue, 1.6f);
                old = y;
                i = i + 1;
            }
            Label(dc, "0 ms", 260.0f, 239.0f, white);
            Label(dc, F(output) + " ms", 604.0f, 239.0f, white);
            Label(dc, "时域波形    ·    上下拖动改变幅度", 265.0f, 11.0f, blue);
        }
        if (Id == 104 && Mode < 2)
        {
            uint red = (uint)((int)(a * 2.55f + 0.5f));
            uint green = (uint)((int)(b * 2.55f + 0.5f));
            uint mix = ParseUtil.PackArgb(255u, red, green, Mode == 1 ? 255u : 0u);
            if (red > 0u) { dc.DrawLine(216.0f, 90.0f, 343.0f, 150.0f, ParseUtil.ParseColor("#FFFF7469"), 1.0f + a * 0.08f); }
            if (green > 0u) { dc.DrawLine(216.0f, 150.0f, 343.0f, 150.0f, ParseUtil.ParseColor("#FF65E892"), 1.0f + b * 0.08f); }
            if (Mode == 1) { dc.DrawLine(216.0f, 210.0f, 343.0f, 150.0f, blue, 9.0f); }
            dc.DrawLine(343.0f, 150.0f, 475.0f, 150.0f, mix, 18.0f);
            dc.FillEllipse(343.0f, 150.0f, 31.0f, 31.0f, mix);
            dc.FillRoundedRect(507.0f, 90.0f, 92.0f, 120.0f, 2.0f, 2.0f, mix);
            dc.FillRoundedRect(628.0f, 90.0f, 92.0f, 120.0f, 2.0f, 2.0f, ParseUtil.PackArgb(255u, red, 0u, 0u));
            Label(dc, "白卡", 537.0f, 218.0f, white);
            Label(dc, "红卡", 658.0f, 218.0f, white);
            Label(dc, "混合色光", 315.0f, 89.0f, white);
        }
        if (Id == 108)
        {
            dc.DrawLine(400.0f, 21.0f, 400.0f, 282.0f, dim, 1.0f);
            float r = a * 0.01745329252f;
            float theta = (valid ? output : a) * 0.01745329252f;
            Ray(dc, 400.0f - 130.0f * Math.Sinf(r), 151.0f - 130.0f * Math.Cosf(r), 400.0f, 151.0f, yellow);
            if (a < 90.0f) { Ray(dc, 400.0f, 151.0f, 400.0f + 118.0f * Math.Sinf(theta), 151.0f + (valid ? 118.0f : -118.0f) * Math.Cosf(theta), blue); }
            int i = 0;
            while (i <= 180)
            {
                float t = (float)i * 0.01745329252f;
                Label(dc, "" + (i > 90 ? 180 - i : i), 394.0f + 96.0f * Math.Sinf(t), 143.0f - 96.0f * Math.Cosf(t), white);
                i = i + 30;
            }
            Label(dc, Mode == 0 ? "空气   n = 1" : "介质   n = " + F(b), 42.0f, 70.0f, white);
            Label(dc, Mode == 1 ? "空气   n = 1" : "介质   n = " + F(b), 42.0f, 207.0f, white);
            Label(dc, "入射角  " + F(a) + "°", 587.0f, 86.0f, yellow);
            Label(dc, Result, 587.0f, 197.0f, blue);
        }
        if (Id == 109 || (Id == 111 && Mode < 2))
        {
            float lens = Id == 109 ? 350.0f : 370.0f;
            float focus = Id == 109 ? output : aux;
            dc.DrawLine(156.0f, 138.0f, 766.0f, 138.0f, dim, 1.0f);
            int i = -1;
            while (i <= 1)
            {
                float y = 138.0f + (float)i * (Id == 109 ? 10.0f * b : 35.0f);
                float src = Id == 111 && Mode == 1 ? 138.0f + (y - 138.0f) * 0.91f : y;
                Ray(dc, 148.0f, src, lens, y, yellow);
                if (focus > lens) { Ray(dc, lens, y, focus, 138.0f, blue); }
                else
                {
                    dc.DrawLine(lens, y, focus, 138.0f, dim, 1.0f);
                    Ray(dc, lens, y, lens + (lens - focus), 2.0f * y - 138.0f, blue);
                }
                i = i + 1;
            }
            if (Id == 109)
            {
                int mark = -30;
                while (mark <= 30)
                {
                    float x = 350.0f + (float)mark * 10.0f;
                    dc.DrawLine(x, 264.0f, x, mark % 5 == 0 ? 275.0f : 269.0f, PhysicsThemeTokens.BenchBackground(), 1.0f);
                    if (mark % 5 == 0) { Label(dc, "" + mark, x - 7.0f, 280.0f, white); }
                    mark = mark + 1;
                }
                Label(dc, "cm", 689.0f, 279.0f, white);
            }
            else
            {
                if (b < 0.0f)
                {
                    // Concave (diverging) corrective lens for myopia
                    dc.DrawPath("M 0 0 L 100 0 C 66 36 66 64 100 100 L 0 100 C 34 64 34 36 0 0 Z",
                        298.0f, 67.0f, 24.0f, 140.0f, ParseUtil.ParseColor("#905CCCEE"), blue, 1.6f);
                }
                else
                {
                    dc.FillEllipse(310.0f, 137.0f, 5.0f + Math.Absf(b), 70.0f, ParseUtil.ParseColor("#905CCCEE"));
                }
                Label(dc, "视网膜", 580.0f, 81.0f, white);
                Label(dc, "矫正镜片 " + F(b) + " D", 247.0f, 34.0f, white);
            }
            dc.FillEllipse(focus, 138.0f, 4.5f, 4.5f, yellow);
            Label(dc, "F", focus - 4.0f, 149.0f, yellow);
        }

        if (Id == 112)
        {
            int i = 0;
            while (i <= 60)
            {
                float x = 100.0f + 10.0f * (float)i;
                dc.DrawLine(x, 127.0f, x, i % 10 == 0 ? 114.0f : 121.0f, white, 1.0f);
                if (i % 10 == 0) { Label(dc, "" + (300 + i * 10), x - 12.0f, 92.0f, white); }
                i = i + 1;
            }
            Label(dc, "紫外", 119.0f, 150.0f, white);
            Label(dc, "红外", 621.0f, 150.0f, white);
            Label(dc, "波长 / nm", 89.0f, 32.0f, white);
            dc.DrawLine(400.0f, 42.0f, 700.0f, 42.0f, dim, 7.0f);
            if (output > 0.0f) { dc.DrawLine(400.0f, 42.0f, 400.0f + output * 3.0f, 42.0f, blue, 7.0f); }
            Label(dc, Result, 264.0f, 32.0f, blue);
        }
        if (Id == 113)
        {
            int i = -10;
            while (i <= 70)
            {
                float y = 153.0f + b - 132.0f + (70.0f - (float)i) * 1.5f;
                if (y >= 0.0f) { Label(dc, "" + i, 274.0f, y - 8.0f, white); }
                i = i + 20;
            }
            Label(dc, "样品温度   ·   °C", 497.0f, 111.0f, dim);
            Label(dc, Result, 497.0f, 142.0f, valid ? blue : yellow);
            Label(dc, "浸入深度    " + F(b) + " mm", 497.0f, 174.0f, white);
        }
        if (Id == 116)
        {
            Label(dc, "冷台    " + F(a) + " °C", 493.0f, 116.0f, white);
            Label(dc, Result, 493.0f, 149.0f, yellow);
            Label(dc, "相变示意    " + F(b) + " min", 493.0f, 177.0f, dim);
            int i = 0;
            while (i < 15)
            {
                float x = 191.0f + (float)(i % 5) * 26.0f;
                float y = 102.0f - (float)(i / 5) * 22.0f;
                bool changed = (float)i < output * 15.0f;
                bool crystal = Mode == 2 ? !changed : changed;
                if (crystal)
                {
                    int q = 0;
                    while (q < 3)
                    {
                        float t = (float)q * 1.04719755f;
                        float dx = 9.0f * Math.Cosf(t);
                        float dy = 9.0f * Math.Sinf(t);
                        dc.DrawLine(x - dx, y - dy, x + dx, y + dy, white, 1.7f);
                        q = q + 1;
                    }
                }
                else if (Mode == 1 || (Mode == 2 && a > 0.0f)) { dc.FillEllipse(x, y, 6.0f, 5.0f, blue); }
                else { dc.FillEllipse(x, y - 17.0f, 2.0f, 2.0f, dim); }
                i = i + 1;
            }
        }
        if (Id == 117)
        {
            float cloudY = Mode == 0 ? 180.0f : 138.0f;
            dc.DrawLine(71.0f, cloudY, 453.0f, cloudY, white, 1.0f);
            if (valid)
            {
                dc.FillEllipse(201.0f, cloudY - 18.0f, 56.0f, 17.0f, white);
                dc.FillEllipse(194.0f, cloudY - 32.0f, 25.0f, 20.0f, white);
                dc.FillEllipse(220.0f, cloudY - 25.0f, 27.0f, 22.0f, white);
            }
            int i = 0;
            while (i <= 5)
            {
                float y = 208.0f - 28.0f * (float)i;
                dc.DrawLine(383.0f, y, 396.0f, y, white, 1.0f);
                Label(dc, "" + (i * 1000) + " m", 402.0f, y - 9.0f, white);
                i = i + 1;
            }
            Label(dc, "上升 " + F(b) + " m", 553.0f, 103.0f, white);
            Label(dc, Result, 553.0f, 141.0f, blue);
            Label(dc, valid ? "已到达凝结高度" : "未饱和", 553.0f, 177.0f, yellow);
        }
        if (Id == 118 && Mode < 2)
        {
            uint rulerInk = ParseUtil.ParseColor("#FF1F252B");
            int i = 0;
            while (i <= 150)
            {
                float x = 100.0f + (float)i * 4.0f;
                float len = i % 10 == 0 ? 27.0f : (i % 5 == 0 ? 18.0f : 10.0f);
                dc.DrawLine(x, 140.0f, x, 140.0f + len, rulerInk, 1.0f);
                if (i % 10 == 0) { Label(dc, "" + i / 10, x - 5.0f, 174.0f, rulerInk); }
                i = i + 1;
            }
            dc.DrawLine(100.0f + 40.0f * a, 110.0f, 100.0f + 40.0f * output, 110.0f, yellow, 18.0f);
            dc.DrawLine(100.0f + 40.0f * a, 104.0f, 100.0f + 40.0f * output, 104.0f, white, 2.0f);
            Label(dc, "cm     最小分度 1 mm", 103.0f, 205.0f, rulerInk);
            Label(dc, "拖动左卡口平移物体，右卡口改变长度", 245.0f, 15.0f, white);
        }
        if (Id == 119)
        {
            Label(dc, ModeName(), 368.0f, 65.0f, white);
            if (Mode != 0) { dc.DrawLine(400.0f, 90.0f, 400.0f, 124.0f, yellow, 2.0f); }
            Label(dc, "前段  " + Round2(50.0f / a) + " s", 182.0f, 65.0f, blue);
            Label(dc, "后段  " + Round2(50.0f / b) + " s", 505.0f, 65.0f, yellow);
            Label(dc, "0 m", 68.0f, 228.0f, white);
            Label(dc, "50 m", 382.0f, 228.0f, white);
            Label(dc, "100 m", 699.0f, 228.0f, white);
            Label(dc, "拖动轨道上的小车    ·    " + F(carPosition) + " m", 282.0f, 267.0f, blue);
        }
        if (Id == 121)
        {
            Label(dc, "甲车   20 m/s", 32.0f, 12.0f, blue);
            Label(dc, "乙车   " + F(a) + " m/s", 32.0f, 139.0f, yellow);
            int i = -250;
            while (i <= 300)
            {
                float x = 370.0f + 1.1f * (float)i;
                dc.DrawLine(x, 243.0f, x, 252.0f, white, 1.0f);
                Label(dc, "" + i, x - 8.0f, 256.0f, white);
                i = i + 50;
            }
            dc.DrawLine(370.0f, 43.0f, 370.0f, 246.0f, dim, 1.0f);
            Label(dc, "位置 / m", 690.0f, 277.0f, dim);
        }
    }
}
