# EnjoyClass 八年级上册初中物理 AI 研学课研发规划（M0–M5）

**教材基准**：2024–2026 修订版苏科版初中物理（八年级上册 第 1–5 章）  
**引擎基线**：AeroGUI2 3.0 微内核架构（`/GR-` 无 RTTI、`<Window>` `.rsb < 6.5 MB`、`0% CPU Idle Sleep`）

## 1. 核心架构原则

- **确定性仿真引擎算事实，AI 大模型管启发**：所有物理方程、曲线采样、光线求交、热力学相变平台与声学频谱计算均在 C++17 `SimDeterministic` 层完成，并以 `<= 512B` 结构化 JSON 快照写入 `UiDataBus` 供 AI 导学使用，杜绝大模型物理幻觉。
- **独立 `.aeropkg` 扩展**：所有研学 UI 控件（`InteractiveChartElement`、`InquiryLabShell` 等）归口于 `packages/Aero.Physics.Kit/`，严禁反向耦合 `Aero.UI.Core`，确保不膨胀基础窗口体量。
- **弱网与离线兜底**：每个迷思标签内置三阶本地确定性苏格拉底脚手架（现象定位 → 控制变量/方法提示 → 反例逼近），云端大模型超时（> 2.5 s）或离线时无缝降级。

## 2. 分阶段技术验证路线（12 周）

研发验证顺序按**技术风险递增（外设后置）**排列，最终交付按教材第 1–5 章标准目录组装。

| 阶段 | 周期 | 对应八上章节与模块 | 核心验证的技术方案 | 里程碑验收标准（Go / No-Go） |
| :--- | :--- | :--- | :--- | :--- |
| **M0 基建底座** | 第 1–2 周 | 全章通用母版 | `Aero.Physics.Kit` 骨架、`UiDataBus` 快照协议、`MisconceptionEngine`（14 标签）、`IAiTutorProvider` 异步与离线降级 | 无 RTTI 单测全绿；流式输出不阻塞 60fps；空闲态 CPU 回到 0%；`<Window>` `.rsb < 6.5 MB` |
| **M1 核心闭环** | 第 3–4 周 | **第 5 章《物体的运动》**（双图联动槽、100 m 极值赛道、参照物与追及沙箱） | 运动学求解 + `InteractiveChartElement` 图景双向绑定（`s-t` / `v-t`）+ 迷思自动触发与消解闭环 | 拖拽曲线拐点小车 0 延迟回放；完整跑通 `UNSEEN -> ACTIVE -> RESOLVED` 闭环 |
| **M2 光学压测** | 第 5–6 周 | **第 2 章《光现象》** & **第 3 章《光的折射 透镜》** | 2D 光路射线求交、20 条半透明光束批处理、`BlurEffect` 连续散焦模糊、16 MB PathMask 缓存压测 | 连续拖拽蜡烛/光屏/黑纸稳定 60fps；焦点内外自动切换实像/虚像视角；无显存泄漏 |
| **M3 热学与 ECS** | 第 7–8 周 | **第 4 章《物态变化》**（晶体熔化、套杯沸腾、白气放大镜、碘锤水浴） | 分段热力学状态机（$\Delta T=0$ 热流归零、气压-沸点方程）、Track-B 零分配 ECS 粒子场 + Rive 仪器动画 | 500+ 粒子 + 实时 `T-t` 曲线同屏 60fps 且托管堆 0 额外 GC 峰值 |
| **M4 声学 DSP** | 第 9–10 周 | **第 1 章《声现象》**（双通道示波器、340 m 长管赛跑、停振回声 & 真空罩） | 扩展 `IAudioProvider` 支持实时 PCM 合成（变频调幅谐波）、麦克风采集（WASAPI/WebAudio）+ C++ Radix-2 FFT | 收音到示波器延迟 `< 40 ms`；基频 FFT 误差 `< ±2 Hz`；真空罩抽气音量与粒子稀疏度同步 |
| **M5 虚实联动** | 第 11–12 周 | 跨学科微实验（第 1 章 AR 玻璃瓶调音、第 5 章视频抽帧测速）+ 总装打包 | `RenderDevice::UpdateTextureRegion` 动态帧纹理流、短视频质心追踪散点导出、分章 `.aeropkg` 懒加载与 WASM 端验证 | 3 秒短视频自动抽帧生成 `v-t` 散点对比理想直线；Win32 与 WebAssembly 双端核心一致 |

## 3. 八年级上册高频迷思标签清单（14 项）

- **第 1 章《声现象》**：`M_SOUND_PITCH_LOUDNESS`、`M_SOUND_SPEED_LOUDNESS`、`M_SOUND_STOP_VIBRATION`
- **第 2 章《光现象》**：`M_OPT_MIRROR_SIZE`、`M_OPT_REFLECT_ANGLE`、`M_OPT_SHADOW_IMAGE`
- **第 3 章《光的折射 透镜》**：`M_LENS_HALF_BLOCK`、`M_LENS_VIRTUAL_UNSEEN`、`M_OPT_REFRACT_ALWAYS_NORMAL`
- **第 4 章《物态变化》**：`M_PHASE_WHITE_GAS`、`M_PHASE_TEMP_RISE`、`M_PHASE_BOIL_AT_100`
- **第 5 章《物体的运动》**：`M_MOTION_AVG_SPEED`、`M_MOTION_GRAPH_CONFUSE`
