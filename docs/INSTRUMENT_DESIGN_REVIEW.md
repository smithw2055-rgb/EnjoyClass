# EnjoyClass 实验器具视觉对照

基准：design/01–05 的实验区原图。对齐器具轮廓、可辨认的材质、受光方向和接触关系；不把效果图里的数据、仪表刻度或示意案例直接写入物理模型。图像只是参考，实机继续使用 AMOB 矢量器具和随模型更新的绘制层。

| 章节 | 实机精修 | 效果图与实机的边界 |
|---|---|---|
| 声现象 | 木质共鸣箱开口、动态音叉和波前、玻璃罩中的金属声源；自由实验台的扬声器、声级计和示波器外壳 | 玻璃罩用作材质剖面，不新增真空抽气或压力表功能 |
| 光现象 | 透明测角盘、带支架的光源和亮芯光束、平面镜底座、蜡烛、小孔挡板、光屏；补齐 RGB 光盒和折射槽 | 法线、入射与反射角、小孔和实像仍由原模型驱动 |
| 折射与透镜 | 厚玻璃透镜、金属夹座、投影屏、暖色烛焰；自由实验台的凸/凹透镜分别用矢量轮廓，眼球及光谱台统一材质 | 不新增光学像差、镜头散焦或真实透射光照；可见光外仍保持暗带 |
| 物态变化 | 保留已精修的水浴烧杯、内管、温度计、支架、酒精灯和放大镜；补齐套杯沸腾、壶嘴、冷凝水滴、温度探针、冷台外观 | 温度、相态、供热开关和镀层/水滴示意均不改成硬编码效果图读数 |
| 物体的运动 | 轨道金属压条、木质底座、光电门外观、车体倒角、橡胶车轮；自由实验台刻度尺、光电门及双列车 | 主场景仍对应水平直线运动模型，未把参考图中的斜坡或专用计时器冒充为可用功能 |

## 复现

构建 Release 的 enjoyclass_studio。运行：
- python tests/studio_instrument_design.py build/instrument-design-release
- python tests/studio_instrument_design.py build/instrument-design-release --baseline build/instrument-design-baseline （若有改动前的实机截图）
- python tests/studio_instruments.py
- python tests/studio_thermal_quality.py

第一项通过临时副本启动 1520×900 D3D11，在 5 个主章节、4 个附属场景、13 个自由实验和 1 个额外凹透镜状态截取实机画面。对照图量化有超过 8/255 通道差异的像素数，以抓到未更新的包装；这不是“与设计像素完全匹配”的分数。水浴不要求人为改动，保留独立的烧杯边缘、恒温、势能和熄灯回归。

## 实验室器具形态复核

- 水浴：铁架台分别夹住温度计和试管，温度计球泡在样品内、与管底有间隙；平底烧杯落在丝网上，三脚架独立承重。套杯也给内管加独立夹持，不把内管画成悬浮件。参考 [Nuffield Chemistry 实验图](https://assets.ctfassets.net/pc40tpn1u6ef/file-14159/e7edfba2627108a548acff6bb92583f6/8379-Revised_Nuffield_Chemistry_Experiment_Sheet_s_II.pdf#page=43) 的装配关系，不照搬介质、温度或热源。
- 声学：钟罩使用有直壁的圆筒、密封底盘、接管和带击锤的电铃，不再画作悬空圆球。只作为结构示意，不模拟抽气或把主声波绑定到压力。参考 [爱荷华大学 Bell in a Vacuum](https://instructional-resources.physics.uiowa.edu/3b3030-bell-vacuum)。
- 光学：透镜装在带压圈的夹座上，光屏有独立板框、压片和滑座；保留原光轴与拖拽读数，不移动成像计算平面。参考 [多伦多大学光学器具表](https://practicals.physics.utoronto.ca/practicals/document/26/) 与 [Eisco 光具座](https://www.eiscolabs.com/products/ph0653)。
- 运动：把单头指示柱改为有净空的叉形光电门，发射端朝向接收端，低矮实验车配遮光片。示意光束不新增计时事件；原轨道位置和运动方程不变。参考 [PASCO 光电门与挡光片](https://www.pasco.com/products/guides/photogates)。
- 实机检查：热学回归另查球泡必须出现在样品附近而非试管上段或管底。同时保留杯壁边缘、恒温、势能和熄灯断言。
