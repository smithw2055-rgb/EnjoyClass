# 几何核验操作与回归用例

在数学教练台打开相应课节或专题，按表中提示切换情形。前 11 行在证明框提交，后 6 行在原有填空框核验。

证明框按题目指定的三段格式填写。全等可用 `=` 或 `≌`，相似可用 `~` 或 `∽`，角可用 `@` 或 `∠`。条件之间用逗号，分段用分号。中点四边形和切线题按界面上的专用格式填写。当前核验指定证明步骤，不能批阅任意自然语言解法。

| 入口 | 应通过的输入 | 应退回的输入 |
| --- | --- | --- |
| MODEL-M01 · 情形一，推进姿态两次 | `AB=AE,AC=AC,@BAC=@EAC;ABC=AEC;SAS` | `AB=AE,AC=AC,@BAC=@EAC` |
| MODEL-M01 · 情形二 | `AB=AE,AD=AD,@BAD=@EAD;ABD=AED;SAS` | `AB=AE,AD=AD,@BAD=@EAD` |
| MODEL-M03 · 情形二 | `AH=XH,HP=HP,@AHP=@XHP;AHP=XHP;SAS` | `AH=XH,HP=HP,@AHP=@XHP` |
| MODEL-M10 · 情形二 | `EF//GH;EF=GH;AC+BD` | `EF//GH` |
| ZK-M02 · 情形二 | `@ODA=@CAD;OD//AC;OD⊥DE` | `@ODA=@CAD` |
| 1.3 · 夹角 | `AB=DE,AC=DF,@A=@D;ABC=DEF;SAS` | `AB=DE,AC=DF,@A=@D` |
| MODEL-M01 · 情形一 | `∠BDE=∠CDA，DE=DA，BD=CD；△BDE≌△CDA；SAS` | `∠BDE=∠CDA，DE=DA，BD=CD` |
| MODEL-M02 · 情形一 | `OA=OB,OC=OD,@AOC=@BOD;OAC=OBD;SAS` | `OA=OB,OC=OD,@AOC=@BOD` |
| MODEL-M02 · 情形二 | `@ADC=@CEB,@CAD=@BCE,AC=BC;ADC=CEB;AAS` | `@ADC=@CEB,@CAD=@BCE,AC=BC` |
| ZK-M04 · 射影定理 | `@ADC=@CDB,@ACD=@CBD;ADC~CDB;AA` | `@ADC=@CDB,@ACD=@CBD` |
| ZK-M08 · 情形二 | `OP/OB=OQ/OP,@POQ=@BOP;OPQ~OBP;SAS` | `OP/OB=OQ/OP,@POQ=@BOP` |
| 1.2 · 对应顺序 | `△ADE` | `SSA` |
| 1.3 · 直角三角形判定 | `HL` | `SSA` |
| 1.5 · 等腰三角形周长 | `17` | `SSA` |
| 3.1 · 直角三角形第三边 | `sqrt(7),5` | `SSA` |
| 8.3 · 平行四边形 | `DC∥BA` | `SSA` |
| 8.4 · 菱形 | `互相平分` | `SSA` |

## 复验

用 Release 构建 Studio 后，在仓库根目录运行以下命令。

```powershell
python -X utf8 tests/studio_geometry_regression.py
python -X utf8 tests/studio_capstone_matrix.py
```

第一项在临时副本里通过教练台提交各题的正反例，并检查原生判定回调和前端反馈。原生测试 `tests/math_validator_tests.cpp` 另检验顶点错序、条件重复、非夹角、判据错误与近似根式。

第二项依赖 Pillow。打开 `build/capstone-qa/index.html` 可逐题查看阶段、辅助、情形及两次动画采样的画面。MODEL-M01-fold 是同一专题的额外姿态测试。画面差异用于捕获静态或失效的交互，公式和推理仍需结合图形及原生用例核对。
