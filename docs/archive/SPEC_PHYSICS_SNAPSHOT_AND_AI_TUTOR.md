# PhysicsSnapshot v2.0 与 IAiTutorProvider 技术规范

> 适用范围：`src/physics_core/`（C++20 确定性内核）、`packages/Aero.Physics.Kit/`（AeroGUI2 / RealScript 实验壳层）及云端/本地 AI 导学服务  
> 目标：以单一事实源打通“仿真计算—迷思诊断—苏格拉底启发—学情存档”全链路，支持从八上 5 章平滑扩展至初中全 18 章（48 个 `M_*` 标签）。

---

## 一、 核心数据流与分层边界

```text
[AeroGUI2 UI: InquiryLabShell.rs]
   │ 1. 派发用户操作 (拖拽滑块 / 提交盲猜 / 语音或快捷芯片发言)
   ▼
[C++ Core: LabSession::dispatch(LabAction)]
   ├─► ILabEngine (Acoustics / Optics / Thermal / Kinematics...)
   │      └─► 严格数值解算 + 生成 domain_state 与渲染参数
   ├─► MisconceptionEngine
   │      └─► 消费盲猜 / 操作序列滑动窗口 / 语义分类 -> 更新 M_* 5态机
   ▼
[统一输出: PhysicsSnapshot (Struct / JSON)]
   ├─► 回传 UI 刷新实验台 + 同步函数曲线 (图—景双向绑定)
   └─► 注入 IAiTutorProvider (L1 本地快轨 / L2 云端流式 LLM)
          └─► 经 TutorOutputGuardrail 校验 -> 返回 TutorTurnOutput
                (启发话术 + 快捷芯片 + 画布高亮指令 + 反例预设动作)
```

---

## 二、 跨章节统一 `PhysicsSnapshot` 协议

为避免 18 个章节导致头文件膨胀，`PhysicsSnapshot` 采用**全学科通用信封（Envelope） + 章节强类型载荷（Domain Payload）**两层结构。

### 1. C++20 通用信封定义草案

```cpp
#pragma once

#include <cstdint>
#include <string>
#include <variant>
#include <vector>

namespace enjoyclass {

enum class InquiryStage : uint8_t {
  kConflictPredict  = 1,  // 一阶：认知冲突与盲猜锁存
  kHandsOnExplore   = 2,  // 二阶：动手操作与变量探究
  kMicroModelView   = 3,  // 三阶：微观透视与图像建构
  kSocraticTransfer = 4   // 四阶：苏格拉底追问与变式迁移
};

enum class MisconceptionState : uint8_t {
  kUnseen    = 0,  // 未触发
  kActive    = 1,  // 已触发，待反证实验干预
  kVerifying = 2,  // 已完成指定可视化观察，等待口述或迁移题验收
  kResolved  = 3,  // 闭环消解
  kRelapsed  = 4   // 历史消解后再次复发（最高干预优先级）
};

struct ActionEvent {
  uint64_t timestamp_ms = 0;
  std::string control_id;     // 例: "screen_pos_cm", "black_paper_mask", "slider_v2"
  std::string event_type;     // "drag_end" | "toggle" | "lock_prediction" | "record_point"
  double numeric_value = 0.0;
  std::string string_value;
};

struct VisualObservationFlag {
  std::string check_id;       // 例: "half_block_with_ray_overlay"
  bool achieved = false;
  uint64_t achieved_at_ms = 0;
};

struct MisconceptionRecord {
  std::string tag_id;         // 例: "M_LENS_HALF_BLOCK", "M_MOTION_GRAPH_CONFUSE"
  MisconceptionState state = MisconceptionState::kUnseen;
  std::string trigger_source; // "prediction_lock" | "action_log" | "dialogue_nlp"
  uint8_t socratic_tier = 1;  // 当前处于 1/2/3 阶苏格拉底追问
  uint8_t stuck_turns = 0;    // 当前阶连续卡壳轮数
};

// 各章节强类型载荷在此汇总（按阶段增量扩展）
// using DomainStateVariant = std::variant<AcousticsState, OpticsState, ThermalState, KinematicsState>;

struct PhysicsSnapshot {
  std::string schema_version = "2.0.0";
  std::string session_id;
  std::string chapter_id;     // 例: "g8a_ch03"
  std::string lab_id;         // 例: "ch03_lab01_convex_lens"
  uint64_t tick_ms = 0;

  InquiryStage stage = InquiryStage::kConflictPredict;
  std::string locked_prediction_id;                 // 盲猜锁存选项，提交后不可篡改
  std::vector<VisualObservationFlag> visual_checks; // 消解门禁所需的可视化观察完成度
  std::vector<ActionEvent> recent_actions;          // 滑动窗口（最近 10 条操作）
  std::vector<MisconceptionRecord> misconceptions;

  std::string domain_state_json;                    // 确定性章节载荷（可同时保留强类型 variant）
};

}  // namespace enjoyclass
```

### 2. 八年级上册 `domain_state` 载荷字段与观察门禁对齐表

| 章节 / 引擎 | `lab_id` | 核心 `domain_state` 确定性数值字段 | 关键可视化观察门禁 `check_id` |
| :--- | :--- | :--- | :--- |
| **Ch1 `AcousticsEngine`** | `ch01_oscilloscope` | `channelA/B: {freq_hz, amp_norm, waveform_type}`, `timebase_frozen`, `mic_live` | `dual_channel_pitch_loudness_compared`, `timbre_harmonic_toggled` |
| **Ch1 `AcousticsEngine`** | `ch01_echo_vacuum` | `fork_stopped_ms`, `wall_dist_m`, `echo_arrived_ms`, `bell_jar_pressure_pa`, `audible_db` | `post_stop_wave_propagated`, `vacuum_extrapolated` |
| **Ch3 `OpticsEngine`** | `ch03_convex_lens` | `f_cm`, `u_cm`, `v_cm`（虚像为负）, `screen_x_cm`, `blur_radius`, `image_type`, `image_brightness_ratio`, `image_completeness`, `block_mask`, `ray_overlay_on`, `eye_view_on` | `half_block_with_ray_overlay`, `u_lt_f_eye_view_switched` |
| **Ch4 `ThermalPhaseEngine`** | `ch04_crystal_melt` | `substance`, `is_crystalline`, `temp_c`, `phase`, `heat_input_w`, `kinetic_bar`, `lattice_potential_bar` | `bc_plateau_energy_inspected`, `paraffin_compared` |
| **Ch4 `ThermalPhaseEngine`** | `ch04_double_cup` | `outer_temp_c`, `inner_temp_c`, `delta_t_c`, `heat_flux_w`, `inner_boiling`, `pressure_kpa` | `zero_delta_t_flux_observed`, `pressure_boil_tested` |
| **Ch4 `ThermalPhaseEngine`** | `ch04_white_gas` | `scene` (`kettle`/`popsicle`/`breath`), `room_temp_c`, `zoneA_state`, `zoneB_state`, `process` | `kettle_gap_magnified`, `popsicle_sink_compared` |
| **Ch5 `KinematicsEngine`** | `ch05_dual_graph` | `mode` (`stop`/`uniform`/`accel`/`free_drag`), `t_s`, `s_m`, `v_ms`, `st_slope`, `segment_label`, `cursor_locked` | `stop_segment_st_vt_aligned`, `free_drag_piecewise_matched` |
| **Ch5 `KinematicsEngine`** | `ch05_avg_speed_race` | `split_mode` (`equal_dist`/`equal_time`), `s1_m`, `v1_ms`, `t1_s`, `s2_m`, `v2_ms`, `t2_s`, `v_avg_ms`, `t1_ratio_pct` | `extreme_v2_ceiling_observed`, `equal_time_mode_compared` |

### 3. 序列化 JSON 示例（注入 LLM 上下文）

```json
{
  "schema_version": "2.0.0",
  "chapter_id": "g8a_ch03",
  "lab_id": "ch03_convex_lens",
  "stage": 2,
  "locked_prediction_id": "pred_image_missing_top_half",
  "visual_checks": [
    { "check_id": "half_block_with_ray_overlay", "achieved": true }
  ],
  "recent_actions": [
    { "control_id": "black_paper_mask", "event_type": "toggle", "string_value": "top_half" },
    { "control_id": "ray_overlay", "event_type": "toggle", "string_value": "on" }
  ],
  "misconceptions": [
    {
      "tag_id": "M_LENS_HALF_BLOCK",
      "state": "ACTIVE",
      "trigger_source": "prediction_lock",
      "socratic_tier": 1,
      "stuck_turns": 0
    }
  ],
  "domain_state": {
    "f_cm": 10.0,
    "u_cm": 25.0,
    "v_cm": 16.67,
    "screen_x_cm": 16.7,
    "blur_radius": 0.02,
    "image_type": "real_inverted_diminished",
    "image_brightness_ratio": 0.50,
    "image_completeness": 1.0,
    "block_mask": "top_half",
    "ray_overlay_on": true,
    "rays_total": 20,
    "rays_reaching_image": 10
  }
}
```

---

## 三、 `MisconceptionEngine` 诊断触发与消解门禁状态机

### 1. 五态生命周期跃迁

```text
                ┌─────────────── 任一触发器命中 ───────────────┐
                ▼                                              │
[UNSEEN] ──► [ACTIVE] ──► (完成指定 visual_checks) ──► [VERIFYING]
                ▲                                              │
                │         (语义验收失败 / 迁移题做错)            │
                └──────────────────────────────────────────────┤
                                                               │ (AI 语义验收通过
                                                               │  OR transfer 题通过)
                ┌──────────── 后续关卡/复盘再次命中 ─────────────▼
                └────────────────── [RELAPSED] ◄────────── [RESOLVED]
```

### 2. 三类诊断触发器

1. **盲猜锁存触发（`on_prediction_locked`）**：查表匹配课前预测选项，错误即置为 `ACTIVE`。
2. **操作序列滑动窗口触发（`on_action_stream`）**：在确定性 C++ 层分析 `recent_actions` 与 `domain_state`，零延迟防呆。
   - `M_LENS_VIRTUAL_UNSEEN`：`u_cm < f_cm && !eye_view_on` 且 8 秒内出现 `>= 3` 次 `screen_x_cm` 拖拽。
   - `M_OHM_CONTROL_VAR`（九上预留）：`resistor_swap` 后直接 `record_point`，中间未调整 `rheostat_slider` 使电压表示数回到锁定值。
3. **对话语义触发（`on_dialogue_classified`）**：先过本地高频迷思词典快检（如“受到惯性力”“含有的热量多”“白气是水蒸气”），再融合 L2 LLM 返回的 `detected_tags` 字段追加或升级为 `RELAPSED`。

### 3. 双门禁消解原则（严禁“讲完即关闭”）

仅当以下两项条件**同时满足**时，`MisconceptionEngine::try_resolve()` 才允许将状态从 `VERIFYING` 更新为 `RESOLVED` 并写入持久化档案：
- **观察门禁**：引擎确认该标签对应的全部必需 `visual_checks` 已达成；
- **迁移/语义门禁**：学生在 AI 三阶追问中通过口述验收（`rubric_passed == true`），或通过 `Resources/curriculum/transfer/` 下对应的同源变式迁移题。

---

## 四、 `IAiTutorProvider` 双轨接口与三阶苏格拉底编排

### 1. 升级后的 `IAiTutorProvider.hpp` 契约草案

```cpp
#pragma once

#include <cstdint>
#include <functional>
#include <string>
#include <string_view>
#include <vector>

#include "PhysicsSnapshot.hpp"

namespace enjoyclass {

enum class TutorRoute : uint8_t {
  kLocalRuleFastTrack = 1,  // L1：本地状态机快轨（<20ms，零费用，支持断网）
  kCloudLlmStream     = 2   // L2：云端大模型流式慢轨（自由启发与语义验收）
};

struct UiHighlightDirective {
  std::string target_element_id;  // 例: "channelB_blue_peaks", "lens_lower_rays", "st_y_axis"
  std::string style;              // "pulse_blue" | "pulse_orange" | "draw_arrow"
  uint32_t duration_ms = 2500;
};

struct SuggestedPresetAction {
  bool enabled = false;
  std::string button_label;       // 例: "一键把摩擦调为 0 试试" / "切到等时间分段"
  std::string action_json;        // 点击后直接派发回 physics_core
};

struct TutorTurnInput {
  PhysicsSnapshot snapshot;
  std::string student_utterance;  // 语音转文字 / 打字 / 快捷芯片文本
  std::string input_mode;         // "system_event" | "quick_chip" | "free_text" | "voice"
  bool reverse_error_mode = false;// 是否开启“AI 故意犯错请学生用实验反驳”模式
};

struct TutorTurnOutput {
  TutorRoute route_used = TutorRoute::kLocalRuleFastTrack;
  std::string reply_text;                       // 严格控制在 1–3 句（<=110 字）
  uint8_t next_socratic_tier = 1;               // 1:现象定位 | 2:方法脚手架 | 3:反例/迁移
  std::vector<std::string> quick_chips;         // 3–4 个初中生可一键点选的回应芯片
  std::vector<UiHighlightDirective> highlights; // 驱动前端画布同步高亮闪烁
  SuggestedPresetAction preset_action;          // 三阶反例逼近的一键调参按钮
  bool rubric_passed = false;                   // VERIFYING 阶段判定学生解释是否过关
  std::vector<std::string> detected_tags;       // 语义新命中的 M_* 标签
};

class IAiTutorProvider {
 public:
  virtual ~IAiTutorProvider() = default;
  virtual TutorTurnOutput respond_sync(const TutorTurnInput& input) = 0;
  virtual void respond_stream(
      const TutorTurnInput& input,
      std::function<void(std::string_view token_chunk)> on_token,
      std::function<void(const TutorTurnOutput& final_output)> on_complete) = 0;
};

}  // namespace enjoyclass
```

### 2. L1 本地快轨 vs L2 云端慢轨路由矩阵

| 触发场景 | 路由选择 | 逻辑与降级策略 |
| :--- | :--- | :--- |
| 盲猜刚锁存 / 刚触发操作序列异常 | **L1 本地快轨** | 直接查表填充 `domain_state` 实时数值并下发 `highlights`，毫秒级响应且节省 60%+ API 调用 |
| 学生点选预设快捷芯片（标准分支） | **L1 优先，按需升 L2** | 命中预设分支由 L1 直接推进至 Tier 2；偏离路径或追问“为什么”时无缝升入 L2 |
| 学生自由语音/文本表达、口述验收、反向纠错 | **L2 云端流式慢轨** | 携带完整 `PhysicsSnapshot` + 近 4 轮对话评估物理因果并生成定制追问 |
| 学校机房断网 / 接口超时（> 3.5 s） | **自动降级 L1** | 无缝退回本地三阶引导卡片 + `transfer/*.json` 变式题验收 |

### 3. 三阶苏格拉底状态推进策略

- **Tier 1（现象定位）**：只要求学生确认屏幕可见事实；若连续卡壳 `stuck_turns >= 2`，通过 `highlights` 强制闪烁关键物理量并将快捷芯片收敛为二选一观察题，绝不直接剧透结论。
- **Tier 2（方法脚手架）**：围绕控制变量法、转换法、能量去向、纵轴锚定引导对比操作；当必需 `visual_checks` 达成且学生答出因果方向后，标签进入 `VERIFYING` 并升入 Tier 3。
- **Tier 3（反例逼近 / 迁移检验）**：借助 `preset_action` 推送极端参数或开启 `reverse_error_mode`（AI 故意说出迷思观点，要求学生用左侧实验数据反驳）。`rubric_passed == true` 即闭环转 `RESOLVED`。

---

## 五、 LLM System Prompt 规范与输出后处理护栏

### 1. 生产级 System Prompt 模板（L2 慢轨）

```text
你是 EnjoyClass 的初中物理 AI 实验导师，服务对象是 13–15 岁初中生（苏科版新课标体系）。
你必须严格遵守以下 5 条铁律：

【铁律 1：事实绝对服从快照】
<physics_snapshot> 中的所有数值、成像状态、曲线斜率和观察记录均由底层物理引擎精确计算得出。
严禁自行猜测或心算任何物理现象；你引用的每一个数字必须与快照完全一致。

【铁律 2：严禁直给结论与代做题目】
即使学生要求“直接告诉我答案/规律”，也绝不能直接输出课本标准结论、完整公式推导或选择题答案。
根据当前 <socratic_tier> 采取对应引导：
- Tier 1（现象定位）：只指向画面里正在变化的 1 个具体可视化特征提问。
- Tier 2（方法脚手架）：提示学生控制变量、对比两组数据或盯紧坐标轴/能量去向。
- Tier 3（反例与迁移）：抛出极端参数检验、反向生活情境或让学生操作画布证伪。
- 若 reverse_error_mode=true：故意说出一个符合当前迷思的错误观点，请学生用实验数据反驳你。

【铁律 3：初中生友好与单点聚焦】
语言像靠谱的实验搭档，亲切口语化，不居高临下，不说教。
每次回复严格控制在 100 字以内，且只抛 1 个明确的小问题。

【铁律 4：聚焦学习安全边界】
若学生谈论与物理实验无关的闲聊、游戏或不当话题，温和简短地拉回当前实验任务。

【铁律 5：严格 JSON 输出】
仅输出合法 JSON，禁止包含多余说明：
{
  "reply_text": "不超过100字的启发式回复",
  "next_socratic_tier": 1,
  "quick_chips": ["短回答1", "短回答2", "需要操作提示"],
  "highlight_targets": ["仅从 allowed_highlight_ids 中选择0到2个ID"],
  "rubric_passed": false,
  "detected_tags": []
}
```

### 2. 本地输出校验器（`TutorOutputGuardrail`）

L2 LLM 响应到达前端前，由本地逻辑执行三道硬拦截：
1. **防直给结论拦截**：当 `stage < 4` 且 `rubric_passed == false` 时，扫描 `reply_text` 是否命中当前标签的禁止直给结论短语（如 `M_LENS_HALF_BLOCK` 禁止在 Tier 1–2 直接出现“像仍然完整，只是变暗”），命中则重采样或降级至对应 Tier 的安全本地模板。
2. **数值真值一致性校验**：提取带单位数值（`Hz`、`cm`、`m/s`、`°C` 等）与 `domain_state` 比对；若超容差直接阻断并触发纠错重试，杜绝物理幻觉。
3. **控件白名单与兜底芯片校验**：过滤不在 `allowed_highlight_ids` 白名单内的目标 ID；若 `quick_chips` 为空则按 `lab_id` 自动补齐兜底芯片。

---

## 六、 Sprint 1 仓库最小改动落地清单

1. **升级 `src/physics_core/include/enjoyclass/PhysicsSnapshot.hpp`**：保留现有运动学字段为 `KinematicsState`，外层引入通用信封（`InquiryStage`、`visual_checks`、`recent_actions`、`misconceptions`）与 JSON 序列化。
2. **扩展 `src/physics_core/include/enjoyclass/MisconceptionEngine.hpp` 与 `.cpp`**：将标签状态升级为 5 态枚举，新增 `evaluate_action_window()` 与 `try_resolve(tag_id, rubric_passed)` 双门禁接口。
3. **重构 `src/physics_core/include/enjoyclass/IAiTutorProvider.hpp`**：引入 `TutorTurnInput` / `TutorTurnOutput` 与 L1 `LocalRuleTutorProvider` 实现，并在 `tests/physics_core_tests.cpp` 补充 3 条端到端回归测试（盲猜触发、操作序列触发、双门禁防提前消解）。
4. **升级 `packages/Aero.Physics.Kit/src/InquiryLabShell.rs`**：右侧 AI 面板增加快捷观点芯片栏与 `UiHighlightDirective` 订阅，优先在 `apps/Ch5_Motion_DualGraph` 跑通全链路标杆。
