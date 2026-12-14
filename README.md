# EnjoyClass — 基于 AeroGUI2 的初中物理 AI 研学课平台

**教材基准**：2024–2026 修订版苏科版初中物理（首期覆盖八年级上册第 1–5 章）  
**核心架构**：“确定性仿真引擎算事实，AI 大模型管启发”双核分离架构，基于 [AeroGUI2](https://github.com/smithw2055-rgb/AeroGUI2) 3.0 微内核构建。

## 架构概览

1. **C++17 确定性仿真与外设层（`src/physics_core/`，`/GR-` 无 RTTI）**
   - 物理求解器与迷思概念状态机（`MisconceptionEngine`）独立运行，输出结构化 JSON 状态快照（`PhysicsSnapshot`）。
   - 高频遥测通过 AeroGUI2 Track-B 零分配 ECS 直驱 `VisualWorld`，离散控制与状态快照通过 `UiDataBus` 通信。
   - 异步 `IAiTutorProvider` 接口支持流式 SSE 导学与超时/离线自动降级至本地三阶苏格拉底脚手架，确保不破坏 `0% CPU Idle Sleep`。
2. **RealScript 研学 UI 套件（`packages/Aero.Physics.Kit/`）**
   - 独立 `.aeropkg` 扩展包，零侵入 `Aero.UI.Core`（严守裁剪后 `<Window>` `.rsb < 6.5 MB` 红线）。
   - 提供统一“浅灰白实验台 + 深岩灰遥测栏 + 右侧 AI 导学面板”母版、四阶探究闭环容器与 `InteractiveChartElement` 图景双向绑定曲线控件。
3. **教学大纲与技术验证路线**
   - 完整 12 周分阶段研发计划见 [`docs/ROADMAP_G8_FALL.md`](docs/ROADMAP_G8_FALL.md)。

## 里程碑进度（八年级上册）

- [x] **M0 基建底座**：仓库初始化、CMake 构建体系、`Aero.Physics.Kit` 骨架、`PhysicsSnapshot` / `MisconceptionEngine` / `IAiTutorProvider` 核心接口与单元测试
- [x] **M1 核心闭环**：第 5 章《物体的运动》（`KinematicsEngine`、双图联动槽、100 m 极值赛道、参照物与追及沙箱）
- [x] **M2 光学与渲染压测**：第 2 章《光现象》& 第 3 章《光的折射 透镜》（`OpticsEngine` 覆盖平面镜/反射量角器/小孔/色散与凸透镜）
- [x] **M3 热学与粒子 ECS**：第 4 章《物态变化》（`ThermalPhaseEngine` 晶格熔化、套杯沸腾、白气放大镜）
- [x] **M4 声学与中台合龙**：第 1 章《声现象》（`AcousticsEngine`）、L1/L2 双轨 `HybridTutorRouter`、`IStudentProfileStore`、`EnjoyClassCApi` 与统一主壳 `EnjoyClass_Studio`
- [ ] **M5 虚实联动与多端交付**：跨学科真实传感器采集（麦克风实时 FFT、视频抽帧测速）与桌面/WASM 双端联调发布

## 快速构建（M0 物理核心库与单元测试）

```bash
cmake -S . -B build
cmake --build build --config Release
ctest --test-dir build --output-on-failure
```

如需与本地 `AeroGUI2` 引擎联编，配置 `-DAeroGUI2_DIR=<path-to-aerogui2-build>` 即可自动启用引擎桥接目标。
