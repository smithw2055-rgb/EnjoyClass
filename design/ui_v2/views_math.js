// EnjoyClass Studio UI v2 — Shared TopBar + Views 01..05 (Math 5-Tab Flagship)

const ICONS = {
  gear: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>`,
  check: `<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>`,
  play: `<svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor"><polygon points="6 4 20 12 6 20 6 4"/></svg>`,
  mic: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 1a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V4a3 3 0 0 0-3-3z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2"/><line x1="12" y1="19" x2="12" y2="23"/></svg>`,
  cam: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M23 19a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4l2-3h6l2 3h4a2 2 0 0 1 2 2z"/><circle cx="12" cy="13" r="4"/></svg>`,
  crop: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M6.13 1L6 16a2 2 0 0 0 2 2h15"/><path d="M1 6.13L16 6a2 2 0 0 1 2 2v15"/></svg>`,
  img: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8.5" cy="8.5" r="1.5"/><polyline points="21 15 16 10 5 21"/></svg>`,
  pen: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 19l7-7 3 3-7 7-3-3z"/><path d="M18 13l-1.5-7.5L2 2l3.5 14.5L13 18l5-5z"/></svg>`,
  clip: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/><rect x="8" y="2" width="8" height="4" rx="1"/></svg>`,
  kbd: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="4" width="20" height="16" rx="2"/><path d="M6 8h.01M10 8h.01M14 8h.01M18 8h.01M6 12h.01M10 12h.01M14 12h.01M18 12h.01M8 16h8"/></svg>`,
  spark: `<svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor"><path d="M12 2l2.4 7.2L22 12l-7.6 2.8L12 22l-2.4-7.2L2 12l7.6-2.8z"/></svg>`,
  shield: `<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><polyline points="9 12 11 14 15 10"/></svg>`
};

function renderTopBar({ subject, chapter, section, activeTab, progressText, progressClass = "", theme = "" }) {
  const tabs = ["课前预习", "课堂与实验", "课后解惑", "错题本", "中考专项"];
  return `
  <header class="topbar">
    <div class="topbar-left">
      <div class="btn-back">← 首页</div>
      <div class="breadcrumb">
        <span class="sub">${subject}</span>
        <span class="sep">/</span>
        <span class="chap">${chapter}</span>
        <span class="sep">/</span>
        <span class="sec">${section}</span>
      </div>
    </div>
    <nav class="tab-bar-5">
      ${tabs.map((t, i) => `<div class="tab-pill ${i === activeTab ? "active " + theme : ""}">${t}</div>`).join("")}
    </nav>
    <div class="topbar-right">
      <div class="progress-pill ${progressClass}">${progressText}</div>
      <div class="top-icon-btn">${ICONS.gear} 设置</div>
      <div class="top-icon-btn">首页</div>
    </div>
  </header>`;
}

// ============================================================================
// VIEW 01 — 数学「课前预习」现象探索微预习
// ============================================================================
function renderView01() {
  return `
  <div class="app-frame">
    ${renderTopBar({ subject: "数学(苏科版)", chapter: "八年级上 · 第五章", section: "5.2 一次函数图像与性质", activeTab: 0, progressText: "掌握度 68%" })}
    <div class="workspace">
      <!-- Left Syllabus Sidebar -->
      <aside class="sidebar" style="width:266px;">
        <div class="row-between" style="padding:0 4px;">
          <div>
            <div class="fs-14 fw-b">八上 · 同步预习目录</div>
            <div class="fs-11 c-mut">先玩现象 · 再锚概念 · 2题前测</div>
          </div>
          <span class="badge badge-cyan">5-10分</span>
        </div>
        <div style="height:1px;background:#1A334B;margin:2px 0;"></div>
        <div class="fs-11 fw-b c-mut" style="padding:2px 6px;">第四章 平面直角坐标系</div>
        <div class="nav-item"><span class="row"><span class="dot done"></span>4.1 位置与坐标</span><span class="fs-11 c-mint">已预习</span></div>
        <div class="nav-item"><span class="row"><span class="dot done"></span>4.2 轴对称与平移坐标</span><span class="fs-11 c-mint">已预习</span></div>
        <div class="fs-11 fw-b c-cyan" style="padding:8px 6px 2px;">第五章 一次函数</div>
        <div class="nav-item"><span class="row"><span class="dot done"></span>5.1 函数的概念与表示</span><span class="fs-11 c-mint">✓</span></div>
        <div class="nav-item active"><span class="row"><span class="dot curr"></span>5.2 一次函数图像性质</span><span class="badge badge-amber" style="padding:1px 6px;font-size:10px;">进行中</span></div>
        <div class="nav-item"><span class="row"><span class="dot"></span>5.3 待定系数法求解析式</span><span class="fs-11 c-dim">待开启</span></div>
        <div class="nav-item"><span class="row"><span class="dot"></span>5.4 函数与方程不等式</span><span class="fs-11 c-dim">待开启</span></div>
        <div class="nav-item"><span class="row"><span class="dot"></span>5.5 一次函数解决问题</span><span class="fs-11 c-dim">待开启</span></div>
        <div style="flex:1;"></div>
        <div class="card" style="padding:11px 12px;background:#0C2033;">
          <div class="row-between fs-12 fw-b" style="margin-bottom:6px;">
            <span class="c-sec">微预习进度</span><span class="c-cyan mono">2 / 3 步</span>
          </div>
          <div style="height:6px;background:#16314A;border-radius:3px;overflow:hidden;">
            <div style="width:68%;height:100%;background:linear-gradient(90deg,#438BFF,#38E2FF);"></div>
          </div>
          <div class="fs-11 c-mut" style="margin-top:6px;">已自动归档至 SQLite 本地学习档案</div>
        </div>
      </aside>

      <!-- Center DynamicMathCanvas -->
      <main class="center-stage">
        <div class="canvas-frame">
          <!-- Floating Intuition Prompt -->
          <div class="hud-chip" style="position:absolute;top:14px;left:14px;right:14px;display:flex;align-items:center;justify-content:space-between;gap:12px;z-index:5;">
            <div class="row" style="gap:10px;">
              <span class="badge badge-cyan">${ICONS.spark} 直觉猜想</span>
              <span class="fs-13 fw-b" style="color:#EFF9FF;">把斜率 <span class="mono c-cyan">k</span> 拖到负数（如 -1.5），直线会向哪边倾斜？</span>
            </div>
            <div class="row" style="gap:6px;">
              <div class="tool-btn" style="padding:4px 10px;font-size:11.5px;">A. 向右上方倾斜</div>
              <div class="tool-btn active" style="padding:4px 10px;font-size:11.5px;">B. 向右下方倾斜</div>
              <div class="tool-btn" style="padding:4px 10px;font-size:11.5px;">C. 保持水平不变</div>
            </div>
          </div>

          <!-- Top-right C++ Truth Badge -->
          <div style="position:absolute;top:72px;right:16px;display:flex;flex-direction:column;align-items:flex-end;gap:8px;z-index:4;">
            <div class="badge badge-mint">${ICONS.shield} C++ 动态求解核实时同步</div>
            <div class="hud-chip mono" style="padding:8px 12px;font-size:12px;line-height:1.6;">
              <div><span class="c-mut">解析式：</span><span class="c-cyan fw-b">y = 1.50x + 2.00</span></div>
              <div><span class="c-mut">y轴交点：</span><span style="color:#F0FAFF;">(0, 2.00)</span></div>
              <div><span class="c-mut">x轴交点：</span><span style="color:#F0FAFF;">(-1.33, 0)</span></div>
              <div><span class="c-mut">经过象限：</span><span class="c-amber">一、二、三</span></div>
            </div>
          </div>

          <!-- SVG Interactive Coordinate System -->
          <svg viewBox="0 0 880 720" width="100%" height="100%" style="display:block;">
            <defs>
              <pattern id="grid01" width="52" height="52" patternUnits="userSpaceOnUse">
                <path d="M 52 0 L 0 0 0 52" fill="none" stroke="rgba(74, 130, 178, 0.14)" stroke-width="1"/>
              </pattern>
              <linearGradient id="line01" x1="0" y1="1" x2="1" y2="0">
                <stop offset="0%" stop-color="#438BFF"/>
                <stop offset="50%" stop-color="#38E2FF"/>
                <stop offset="100%" stop-color="#2BE0B8"/>
              </linearGradient>
              <filter id="glow01" x="-20%" y="-20%" width="140%" height="140%">
                <feGaussianBlur stdDeviation="4.5" result="b"/>
                <feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge>
              </filter>
            </defs>
            <rect width="880" height="720" fill="url(#grid01)"/>
            <!-- Axes centered at (440, 416) unit = 52px -->
            <line x1="60" y1="416" x2="824" y2="416" stroke="#4D7BA0" stroke-width="2"/>
            <polygon points="824,416 812,410 812,422" fill="#5D92BD"/>
            <text x="830" y="421" fill="#A5D8F3" font-size="16" font-weight="700" font-style="italic">x</text>
            <line x1="440" y1="670" x2="440" y2="96" stroke="#4D7BA0" stroke-width="2"/>
            <polygon points="440,96 434,108 446,108" fill="#5D92BD"/>
            <text x="450" y="106" fill="#A5D8F3" font-size="16" font-weight="700" font-style="italic">y</text>
            <!-- Tick Labels -->
            ${[-5,-4,-3,-2,-1,1,2,3,4,5].map(n => `
              <line x1="${440 + n*52}" y1="411" x2="${440 + n*52}" y2="421" stroke="#5A86AA" stroke-width="1.5"/>
              <text x="${440 + n*52}" y="438" text-anchor="middle" fill="#6D94B4" font-size="12" font-family="Consolas">${n}</text>
            `).join("")}
            ${[-3,-2,-1,1,2,3,4,5].map(n => `
              <line x1="435" y1="${416 - n*52}" x2="445" y2="${416 - n*52}" stroke="#5A86AA" stroke-width="1.5"/>
              <text x="427" y="${416 - n*52 + 4}" text-anchor="end" fill="#6D94B4" font-size="12" font-family="Consolas">${n}</text>
            `).join("")}
            <text x="426" y="436" fill="#89B4D4" font-size="13" font-family="Consolas">O</text>

            <!-- Ghost comparison line (when k = -1.5, b = 2) -->
            <line x1="250" y1="12" x2="650" y2="612" stroke="rgba(255, 184, 77, 0.30)" stroke-width="2" stroke-dasharray="8 7"/>
            <text x="580" y="546" fill="rgba(255, 184, 77, 0.72)" font-size="12.5" font-family="Consolas">虚线参考：k = -1.5</text>

            <!-- Slope triangle Δx=2, Δy=3 between (0,2)=(440,312) and (2,5)=(544,156) -->
            <polygon points="440,312 544,312 544,156" fill="rgba(56, 226, 255, 0.10)" stroke="rgba(56, 226, 255, 0.50)" stroke-width="1.5" stroke-dasharray="5 4"/>
            <rect x="532" y="300" width="12" height="12" fill="none" stroke="#38E2FF" stroke-width="1.4"/>
            <text x="492" y="330" text-anchor="middle" fill="#A5D8F3" font-size="13" font-weight="700">Δx = +2</text>
            <text x="556" y="238" fill="#2BE0B8" font-size="13" font-weight="700">Δy = +3</text>
            <text x="556" y="256" fill="#7DEFD4" font-size="11.5">k = Δy/Δx = 1.50</text>

            <!-- Main line y = 1.5x + 2 : x=-3.5 -> y=-3.25 (258,585); x=3 -> y=6.5 (596,78) -->
            <line x1="210" y1="657" x2="606" y2="63" stroke="url(#line01)" stroke-width="4" stroke-linecap="round" filter="url(#glow01)"/>
            <rect x="132" y="514" width="146" height="28" rx="8" fill="#0B2235" stroke="#38E2FF" stroke-width="1.2"/>
            <text x="205" y="533" text-anchor="middle" fill="#E8FAFF" font-size="13.5" font-weight="700" font-family="Consolas">y = 1.5x + 2</text>

            <!-- x-intercept (-1.33, 0) = (370.7, 416) -->
            <circle cx="371" cy="416" r="6" fill="#0A1826" stroke="#FFB84D" stroke-width="2.5"/>
            <rect x="275" y="378" width="88" height="24" rx="6" fill="rgba(11,25,39,0.92)" stroke="rgba(255,184,77,0.55)"/>
            <text x="319" y="394" text-anchor="middle" fill="#FFD385" font-size="11.5" font-family="Consolas">(-4/3, 0)</text>

            <!-- Draggable P(2,5) -->
            <circle cx="544" cy="156" r="14" fill="rgba(43,224,184,0.18)"/>
            <circle cx="544" cy="156" r="7" fill="#2BE0B8" stroke="#F0FAFF" stroke-width="2"/>
            <rect x="562" y="143" width="108" height="26" rx="7" fill="rgba(9,32,34,0.94)" stroke="#2BE0B8" stroke-width="1.1"/>
            <text x="616" y="160" text-anchor="middle" fill="#7BF5D8" font-size="12" font-weight="700">P(2, 5) 拖动</text>

            <!-- Draggable y-intercept (0, 2) = (440, 312) -->
            <circle cx="440" cy="312" r="18" fill="rgba(56,226,255,0.18)"/>
            <circle cx="440" cy="312" r="8.5" fill="#38E2FF" stroke="#FFFFFF" stroke-width="2.5" filter="url(#glow01)"/>
            <rect x="330" y="297" width="98" height="26" rx="7" fill="#0E2C42" stroke="#38E2FF" stroke-width="1.3"/>
            <text x="379" y="314" text-anchor="middle" fill="#F0FAFF" font-size="12" font-weight="700">截距 (0, 2)</text>

            <!-- Subtle drag hint bottom-left -->
            <text x="24" y="698" fill="#6F94B4" font-size="12">提示：直接拖动蓝色截距点或点 P，观察斜率三角形 Δy/Δx 与解析式实时联动</text>
          </svg>
        </div>

        <!-- Bottom Continuous Sliders -->
        <div class="canvas-ctrl-bar">
          <div class="slider-row">
            <span class="slider-label">斜率 <span class="c-blue">k = 1.50</span></span>
            <div class="slider-track">
              <div class="slider-fill" style="width:69%;"></div>
              <div class="slider-thumb blue" style="left:69%;"></div>
            </div>
            <span class="fs-11 c-mut mono">[-4, 4]</span>
          </div>
          <div style="width:1px;height:24px;background:#203D58;"></div>
          <div class="slider-row">
            <span class="slider-label">截距 <span class="c-cyan">b = 2.00</span></span>
            <div class="slider-track">
              <div class="slider-fill" style="width:70%;"></div>
              <div class="slider-thumb" style="left:70%;"></div>
            </div>
            <span class="fs-11 c-mut mono">[-5, 5]</span>
          </div>
          <div class="btn-ghost" style="padding:5px 11px;font-size:11.5px;">重置默认</div>
        </div>
      </main>

      <!-- Right Concepts + Pre-Test + Listening Focus -->
      <aside class="right-pane" style="width:368px;">
        <div class="section-title">
          <span>3 个核心概念锚点</span>
          <span class="fs-11 c-mint">探索已解锁</span>
        </div>
        <div class="card" style="padding:10px 12px;border-left:3px solid #438BFF;">
          <div class="fs-12.5 fw-b" style="color:#E7F5FF;">1. 斜率 k 决定增减与倾斜</div>
          <div class="fs-11.5 c-sec" style="margin-top:3px;"><span class="mono">k &gt; 0</span> 时 y 随 x 增大而增大（↗）；<span class="mono">k &lt; 0</span> 时减小（↘）。</div>
        </div>
        <div class="card" style="padding:10px 12px;border-left:3px solid #38E2FF;">
          <div class="fs-12.5 fw-b" style="color:#E7F5FF;">2. 截距 b 决定 y 轴交点</div>
          <div class="fs-11.5 c-sec" style="margin-top:3px;">图像必过 <span class="mono">(0, b)</span>，平移 <span class="mono">b</span> 相当于直线整体上下平移。</div>
        </div>
        <div class="card" style="padding:10px 12px;border-left:3px solid #FF6B6B;">
          <div class="fs-12.5 fw-b" style="color:#FFE5E5;">3. k ≠ 0 定义红线（高频易错）</div>
          <div class="fs-11.5 c-sec" style="margin-top:3px;">当 <span class="mono">k = 0</span> 时退化为水平常函数 <span class="mono">y = b</span>，不是一次函数。</div>
        </div>

        <div class="section-title" style="margin-top:4px;">
          <span>快速前测诊断（2 题）</span>
          <span class="badge badge-mint">已答 1/2</span>
        </div>
        <div class="card card-mint" style="padding:10px 12px;">
          <div class="row-between fs-12 fw-b"><span style="color:#9EF7DF;">前测 1 · 已掌握</span><span class="c-mint">${ICONS.check}</span></div>
          <div class="fs-11.5" style="color:#D8F7F0;margin-top:4px;">直线 y = -2x + 3 经过第几象限？ → <b>一、二、四象限</b></div>
        </div>
        <div class="card" style="padding:10px 12px;border-color:rgba(255,184,77,0.52);">
          <div class="row-between fs-12 fw-b"><span class="c-amber">前测 2 · 待作答</span><span class="badge badge-amber" style="font-size:10px;">易错点</span></div>
          <div class="fs-11.5" style="color:#E5F2FC;margin-top:4px;">若 y = (m-2)x + 1 是一次函数，则 m 需满足：</div>
          <div class="row" style="margin-top:7px;gap:6px;">
            <div class="tool-btn" style="flex:1;justify-content:center;padding:4px;">m ≠ 0</div>
            <div class="tool-btn active" style="flex:1;justify-content:center;padding:4px;">m ≠ 2</div>
            <div class="tool-btn" style="flex:1;justify-content:center;padding:4px;">任意实数</div>
          </div>
        </div>

        <div style="flex:1;"></div>

        <!-- Amber Listening Focus Summary -->
        <div class="card card-amber" style="padding:12px 14px;">
          <div class="row-between" style="margin-bottom:6px;">
            <span class="fs-13 fw-b c-amber">★ 明天上课重点听什么</span>
            <span class="badge badge-amber" style="font-size:10px;">AI 自动提炼</span>
          </div>
          <div class="col" style="gap:5px;font-size:11.5px;color:#FFEAC2;">
            <div>• 老师讲“增减性证明”时，重点听 <b>Δy/Δx</b> 符号如何由 k 决定；</div>
            <div>• 留意含参题隐含条件：看到“一次函数”先圈出 <b>k ≠ 0</b>！</div>
          </div>
        </div>
        <div class="btn-primary" style="width:100%;">完成微预习 · 进入课堂与动态画板 →</div>
      </aside>
    </div>
  </div>`;
}

// ============================================================================
// VIEW 02 — 数学「课堂与动态画板」手拉手全等旋转 + 四阶证明教练
// ============================================================================
function renderView02() {
  return `
  <div class="app-frame">
    ${renderTopBar({ subject: "数学(苏科版)", chapter: "八年级上 · 第一章", section: "1.3 全等三角形 · 手拉手模型", activeTab: 1, progressText: "掌握度 72%" })}
    <div class="workspace">
      <!-- Slim Chapter Drawer -->
      <aside class="sidebar" style="width:196px;">
        <div class="row-between" style="padding:0 4px;">
          <span class="fs-13 fw-b">第一章 目录</span>
          <span class="fs-11 c-mut">6 节</span>
        </div>
        <div style="height:1px;background:#1A334B;"></div>
        <div class="nav-item"><span class="row"><span class="dot done"></span>1.1 全等图形</span></div>
        <div class="nav-item"><span class="row"><span class="dot done"></span>1.2 全等判定条件</span></div>
        <div class="nav-item active"><span class="row"><span class="dot curr"></span>1.3 手拉手全等</span></div>
        <div class="nav-item"><span class="row"><span class="dot done"></span>1.4 三角形一线三等</span></div>
        <div class="nav-item"><span class="row"><span class="dot"></span>1.5 倍长中线模型</span></div>
        <div class="nav-item"><span class="row"><span class="dot warn"></span>1.6 章节硬门禁</span></div>
        <div style="flex:1;"></div>
        <div class="card" style="padding:10px;">
          <div class="fs-11 fw-b c-cyan" style="margin-bottom:4px;">当前模型特征</div>
          <div class="fs-11 c-sec" style="line-height:1.5;">双等边共顶点 A，旋转不改变边长与夹角，拉手线 BD ≌ CE 恒成立。</div>
        </div>
      </aside>

      <!-- Expansive DynamicMathCanvas -->
      <main class="center-stage">
        <div class="canvas-frame">
          <!-- Floating Measurement HUD -->
          <div style="position:absolute;top:14px;left:16px;display:flex;flex-direction:column;gap:8px;z-index:5;">
            <div class="row" style="gap:8px;">
              <div class="hud-chip" style="padding:7px 12px;">
                <span class="fs-11 c-mut">实时度量：</span>
                <span class="mono fs-13 fw-b c-cyan">BD = CE = 5.40</span>
                <span style="color:#365874;margin:0 8px;">|</span>
                <span class="mono fs-13 fw-b c-amber">∠BFC = 60.0°</span>
              </div>
              <div class="badge badge-mint" style="padding:6px 11px;font-size:11.5px;">${ICONS.shield} C++真值引擎校验通过</div>
            </div>
            <div class="fs-11 c-mut" style="padding-left:4px;">模型：手拉手全等旋转模型 · 拖动旋转角 θ 或动点 P(t) 观察不变性</div>
          </div>

          <!-- Legend top-right -->
          <div class="hud-chip" style="position:absolute;top:14px;right:16px;padding:8px 12px;font-size:11.5px;display:flex;flex-direction:column;gap:4px;">
            <div class="row"><span style="width:14px;height:3px;background:#38E2FF;display:inline-block;border-radius:2px;"></span><span>原等边 △ABC</span></div>
            <div class="row"><span style="width:14px;height:3px;background:#438BFF;display:inline-block;border-radius:2px;"></span><span>旋转等边 △ADE (θ=42°)</span></div>
            <div class="row"><span style="width:14px;height:0;border-top:2px dashed #FFB84D;display:inline-block;"></span><span>辅助拉手线 BD / CE</span></div>
          </div>

          <!-- Hand-in-Hand Equilateral Triangles SVG -->
          <svg viewBox="0 0 920 710" width="100%" height="100%" style="display:block;">
            <defs>
              <pattern id="grid02" width="46" height="46" patternUnits="userSpaceOnUse">
                <path d="M 46 0 L 0 0 0 46" fill="none" stroke="rgba(68, 120, 168, 0.11)" stroke-width="1"/>
              </pattern>
              <filter id="glow02" x="-25%" y="-25%" width="150%" height="150%">
                <feGaussianBlur stdDeviation="4" result="b"/>
                <feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge>
              </filter>
            </defs>
            <rect width="920" height="710" fill="url(#grid02)"/>

            <!-- EXACT hand-in-hand equilateral triangles sharing A(360, 290)
                 △ABC (side 230): B(245, 489.2), C(475, 489.2)
                 △ADE (side 160, exact ∠BAD = ∠CAE = 102°): D(512.2, 339.4), E(478.9, 182.9)
                 EXACT intersection F = BD ∩ CE = (476.8, 359.3), exact ∠BFC = 60.0° -->
            <circle cx="360" cy="290" r="160" fill="none" stroke="rgba(67,139,255,0.22)" stroke-width="1.5" stroke-dasharray="6 6"/>
            <path d="M 463 412 A 160 160 0 0 0 519 272" fill="none" stroke="#2BE0B8" stroke-width="2.5" stroke-dasharray="7 5" opacity="0.8"/>

            <!-- Triangle ABC (Cyan) -->
            <polygon points="360,290 245,489.2 475,489.2" fill="rgba(56,226,255,0.11)" stroke="#38E2FF" stroke-width="2.8" filter="url(#glow02)"/>
            <!-- Triangle ADE (Electric Blue) -->
            <polygon points="360,290 512.2,339.4 478.9,182.9" fill="rgba(67,139,255,0.15)" stroke="#5A9EFF" stroke-width="2.8" filter="url(#glow02)"/>

            <!-- Auxiliary lines BD and CE (Dashed Amber) -->
            <line x1="245" y1="489.2" x2="512.2" y2="339.4" stroke="#FFB84D" stroke-width="2.8" stroke-dasharray="9 6" filter="url(#glow02)"/>
            <line x1="475" y1="489.2" x2="478.9" y2="182.9" stroke="#FFB84D" stroke-width="2.8" stroke-dasharray="9 6" filter="url(#glow02)"/>

            <!-- Highlight congruent triangle △ABD softly -->
            <polygon points="360,290 245,489.2 512.2,339.4" fill="rgba(255,184,77,0.06)" stroke="none"/>

            <!-- Angle arc at EXACT F(476.8, 359.3) for ∠BFC = 60° -->
            <path d="M 450 374 A 31 31 0 0 0 476.4 390" fill="rgba(255,184,77,0.28)" stroke="#FFB84D" stroke-width="2"/>
            <rect x="336" y="388" width="90" height="24" rx="6" fill="rgba(42,30,14,0.95)" stroke="#FFB84D" stroke-width="1.2"/>
            <text x="381" y="404" text-anchor="middle" fill="#FFE0A3" font-size="12" font-weight="700">∠BFC = 60°</text>
            <line x1="426" y1="398" x2="462" y2="381" stroke="#FFB84D" stroke-width="1.2" stroke-dasharray="3 2"/>

            <!-- Rotation angle arc θ=42° between AC and AD, clean pill offset clear of CE -->
            <path d="M 392 346 A 65 65 0 0 0 422 310" fill="rgba(56,226,255,0.20)" stroke="#38E2FF" stroke-width="1.8"/>
            <rect x="404" y="320" width="60" height="22" rx="5" fill="rgba(10,32,50,0.95)" stroke="#38E2FF" stroke-width="1.1"/>
            <text x="434" y="335" text-anchor="middle" fill="#9CEFFF" font-size="11.5" font-weight="700">θ = 42°</text>

            <!-- 60° tick mark on △ABC at A -->
            <path d="M 343 319 A 34 34 0 0 0 377 319" fill="none" stroke="#38E2FF" stroke-width="1.5"/>
            <text x="360" y="340" text-anchor="middle" fill="#7CE9FF" font-size="11">60°</text>

            <!-- Clean non-overlapping segment labels -->
            <rect x="292" y="422" width="76" height="22" rx="5" fill="rgba(11,26,41,0.92)" stroke="rgba(255,184,77,0.45)"/>
            <text x="330" y="437" text-anchor="middle" fill="#FFD384" font-size="11.5" font-weight="700">BD = 5.40</text>
            <rect x="492" y="424" width="76" height="22" rx="5" fill="rgba(11,26,41,0.92)" stroke="rgba(255,184,77,0.45)"/>
            <text x="530" y="439" text-anchor="middle" fill="#FFD384" font-size="11.5" font-weight="700">CE = 5.40</text>

            <!-- Moving Point P(t) along BD -->
            <circle cx="320" cy="447" r="14" fill="rgba(43,224,184,0.20)"/>
            <circle cx="320" cy="447" r="6" fill="#2BE0B8" stroke="#FFFFFF" stroke-width="2"/>
            <rect x="282" y="463" width="68" height="21" rx="6" fill="#0B2A2B" stroke="#2BE0B8"/>
            <text x="316" y="478" text-anchor="middle" fill="#8FFAE0" font-size="11" font-weight="700">P(t) 拖动</text>

            <!-- All Vertices A, B, C, D, E, F crisply labeled -->
            ${[
              [360, 290, "A", 0, -18, "#38E2FF"],
              [245, 489.2, "B", -18, 18, "#38E2FF"],
              [475, 489.2, "C", 18, 18, "#38E2FF"],
              [512.2, 339.4, "D", 18, 4, "#6EA8FF"],
              [478.9, 182.9, "E", 16, -8, "#6EA8FF"],
              [476.8, 359.3, "F", 16, -12, "#FFB84D"]
            ].map(([x,y,lbl,dx,dy,col]) => `
              <circle cx="${x}" cy="${y}" r="6.5" fill="#091A2B" stroke="${col}" stroke-width="2.6"/>
              <text x="${x+dx}" y="${y+dy}" text-anchor="middle" fill="#F2FBFF" font-size="16" font-weight="800" font-family="Cambria Math, Consolas">${lbl}</text>
            `).join("")}

            <!-- Mini formula anchor bottom-left -->
            <rect x="20" y="638" width="330" height="50" rx="10" fill="rgba(10,25,40,0.9)" stroke="#244766"/>
            <text x="36" y="659" fill="#9FD3F0" font-size="11.5" font-weight="700">核心结论（旋转手拉手不变性）</text>
            <text x="36" y="677" fill="#E8FAFF" font-size="12.5" font-family="Consolas">△ABD ≌ △ACE (SAS) ⇒ BD = CE，∠BFC = 60°</text>
          </svg>
        </div>

        <!-- Bottom Controls: θ scrubber + Aux Steps -->
        <div class="canvas-ctrl-bar">
          <div class="tool-btn active" style="border-radius:50%;width:34px;height:34px;padding:0;justify-content:center;">${ICONS.play}</div>
          <div class="slider-row">
            <span class="slider-label">旋转角 <span class="c-cyan">θ = 42°</span></span>
            <div class="slider-track">
              <div class="slider-fill" style="width:35%;"></div>
              <div class="slider-thumb" style="left:35%;"></div>
            </div>
            <span class="fs-11 c-mut mono">0°–120°</span>
          </div>
          <div style="width:1px;height:24px;background:#203D58;"></div>
          <div class="row" style="gap:6px;">
            <span class="fs-12 c-mut">辅助线：</span>
            <div class="seg-mini">
              <div class="seg-mini-item">1/3 连BD</div>
              <div class="seg-mini-item">2/3 连CE</div>
              <div class="seg-mini-item active">3/3 显交角F</div>
            </div>
          </div>
        </div>
      </main>

      <!-- Right 4-Stage Problem Coach -->
      <aside class="right-pane" style="width:386px;">
        <div class="section-title">
          <span>四阶解题教练</span>
          <span class="badge badge-blue">几何证明校验核</span>
        </div>

        <!-- 4-stage indicator -->
        <div class="row" style="gap:4px;">
          ${["① 审题", "② 策略", "③ 证明", "④ 复盘"].map((s, i) => `
            <div style="flex:1;text-align:center;padding:6px 4px;border-radius:8px;font-size:11.5px;font-weight:700;
              ${i < 2 ? "background:rgba(43,224,184,0.14);border:1px solid rgba(43,224,184,0.45);color:#75F5D5;"
              : i === 2 ? "background:#14506B;border:1px solid #38E2FF;color:#F2FCFF;box-shadow:0 0 10px rgba(56,226,255,0.22);"
              : "background:#0B1C2E;border:1px solid #1E3954;color:#6E90AE;"}">${s}</div>
          `).join("")}
        </div>

        <div class="card" style="padding:10px 12px;">
          <div class="fs-12 fw-b c-sec" style="margin-bottom:4px;">题目目标</div>
          <div class="fs-12" style="color:#ECF8FF;line-height:1.55;">
            如图，△ABC 与 △ADE 均为等边三角形，共顶点 A。求证：<span class="mono c-cyan">BD = CE</span>，并求出 <span class="mono c-amber">∠BFC</span> 的度数。
          </div>
        </div>

        <!-- Structured Proof Editor -->
        <div class="col" style="flex:1;gap:8px;min-height:0;">
          <div class="row-between">
            <span class="fs-12 fw-b c-sec">规范证明书写区</span>
            <span class="badge badge-mint" style="font-size:10px;">对应顶点自动检查</span>
          </div>
          <div style="flex:1;background:#081522;border:1px solid #244766;border-radius:10px;padding:12px;font-family:var(--font-math);font-size:13px;line-height:1.85;color:#E8F7FF;">
            <div class="c-cyan fw-b">证明：</div>
            <div><span class="c-amber">∵</span> △ABC 和 △ADE 是等边三角形</div>
            <div><span class="c-amber">∴</span> AB = AC，AD = AE，∠BAC = ∠DAE = 60°</div>
            <div><span class="c-amber">∴</span> ∠BAC + ∠CAD = ∠DAE + ∠CAD</div>
            <div>即 <span class="c-mint">∠BAD = ∠CAE</span></div>
            <div style="background:rgba(56,226,255,0.09);border-left:2px solid #38E2FF;padding:2px 8px;border-radius:4px;margin-top:4px;">
              在 △ABD 与 △ACE 中，由 <span class="c-cyan fw-b">SAS</span> 得 △ABD <span class="c-cyan fw-b">≌</span> △ACE<span style="color:#38E2FF;">|</span>
            </div>
            <div style="margin-top:4px;"><span class="c-amber">∴</span> BD = CE（全等三角形对应边相等）</div>
          </div>

          <!-- Symbol Keypad -->
          <div class="card" style="padding:8px 10px;">
            <div class="fs-11 c-mut" style="margin-bottom:6px;">数学符号快捷键盘</div>
            <div style="display:grid;grid-template-columns:repeat(7,1fr);gap:5px;">
              ${["△","≌","∥","⊥","∠","∵","∴","°","√","≥","≤","≠","⇒","AB"].map(sym => `
                <div style="background:#10273E;border:1px solid #244766;border-radius:6px;text-align:center;padding:5px 0;font-family:var(--font-math);font-size:13px;font-weight:700;color:#DDF3FF;">${sym}</div>
              `).join("")}
            </div>
          </div>
        </div>

        <div class="card card-mint" style="padding:9px 12px;">
          <div class="fs-11.5 c-mint fw-b">${ICONS.check} 顶点顺序检查：△ABD ≌ △ACE 严格对应 ✓</div>
        </div>
        <div class="row" style="gap:8px;">
          <div class="btn-ghost" style="flex:1;">看一步提示</div>
          <div class="btn-primary" style="flex:2;">校验当前证明并进入复盘</div>
        </div>
      </aside>
    </div>
  </div>`;
}

// ============================================================================
// VIEW 03 — 数学「课后解惑」多模态采集 + 双模式 AI 教练
// ============================================================================
function renderView03() {
  return `
  <div class="app-frame">
    ${renderTopBar({ subject: "数学(苏科版)", chapter: "课后解惑", section: "校外作业拍照拆解 · 动态图解验证", activeTab: 2, progressText: "掌握度 68%" })}

    <!-- Full-width Capture Toolbar -->
    <div class="sub-toolbar">
      <div class="toolbar-group">
        <div class="tool-btn">${ICONS.clip} Ctrl+V 贴图</div>
        <div class="tool-btn">${ICONS.crop} 框选截屏</div>
        <div class="tool-btn">${ICONS.img} 本地选图</div>
        <div class="tool-btn active">${ICONS.cam} 高拍仪拍照</div>
        <div class="tool-btn">${ICONS.pen} 手写草稿板</div>
        <div class="tool-btn">${ICONS.kbd} 符号键盘</div>
      </div>
      <div class="toolbar-group">
        <span class="fs-11 c-mut">已接入 Windows 原生采集宿主</span>
        <div class="tool-btn voice-cta">${ICONS.mic} 按住说话 (语音)</div>
      </div>
    </div>

    <div class="workspace">
      <!-- Left 55% Interactive Visual Viewport -->
      <div style="width:55%;padding:12px 14px;display:flex;flex-direction:column;gap:10px;min-height:0;">
        <div class="row-between">
          <div class="seg-mini">
            <div class="seg-mini-item">题目原图</div>
            <div class="seg-mini-item active">动态图解验证</div>
            <div class="seg-mini-item">手写草稿板</div>
          </div>
          <div class="row" style="gap:8px;">
            <span class="badge badge-mint">${ICONS.shield} DSL 已通过 C++ 硬校验重算</span>
            <span class="badge badge-cyan">自由点可拖</span>
          </div>
        </div>

        <div class="canvas-frame">
          <!-- Cropped white-paper worksheet photo inset -->
          <div style="position:absolute;top:14px;left:14px;width:214px;background:#F4F6F9;color:#1A2633;border-radius:10px;padding:9px 10px;border:2px solid rgba(56,226,255,0.75);box-shadow:0 12px 30px rgba(0,0,0,0.55);z-index:6;">
            <div class="row-between" style="margin-bottom:4px;">
              <span style="font-size:10px;font-weight:800;color:#0E6385;">高拍仪原题缩略图</span>
              <span style="font-size:9.5px;color:#4E657A;">纸面增强</span>
            </div>
            <div style="font-size:10.5px;line-height:1.4;font-weight:600;">
              18.（苏州模拟）等边△ABC内有一点P，PA=3，PB=4，PC=5，求∠APB度数。
            </div>
            <svg viewBox="0 0 180 54" width="100%" height="52" style="margin-top:4px;background:#FFFFFF;border-radius:5px;border:1px solid #D3DCE6;">
              <polygon points="90,6 42,48 138,48" fill="none" stroke="#223040" stroke-width="1.6"/>
              <circle cx="80" cy="31" r="2.2" fill="#0E6385"/>
              <line x1="90" y1="6" x2="80" y2="31" stroke="#223040" stroke-width="1.1"/>
              <line x1="42" y1="48" x2="80" y2="31" stroke="#223040" stroke-width="1.1"/>
              <line x1="138" y1="48" x2="80" y2="31" stroke="#223040" stroke-width="1.1"/>
            </svg>
          </div>

          <!-- Top-right readout -->
          <div class="hud-chip mono" style="position:absolute;top:14px;right:14px;font-size:12px;line-height:1.55;">
            <div><span class="c-mut">PA = </span><span class="c-cyan fw-b">3.00</span>  <span class="c-mut">PP' = </span><span class="c-blue fw-b">4.00</span></div>
            <div><span class="c-mut">AP' = PC = </span><span class="c-mint fw-b">5.00</span></div>
            <div class="c-amber fw-b">∠APB = 90° + 60° = 150°</div>
          </div>

          <!-- Reconstructed EXACT 3-4-5 Dynamic Geometry SVG -->
          <svg viewBox="0 0 780 650" width="100%" height="100%" style="display:block;">
            <defs>
              <pattern id="grid03" width="44" height="44" patternUnits="userSpaceOnUse">
                <path d="M 44 0 L 0 0 0 44" fill="none" stroke="rgba(68, 120, 168, 0.12)" stroke-width="1"/>
              </pattern>
              <filter id="glow03" x="-25%" y="-25%" width="150%" height="150%">
                <feGaussianBlur stdDeviation="4" result="b"/>
                <feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge>
              </filter>
            </defs>
            <rect width="780" height="650" fill="url(#grid03)"/>

            <!-- EXACT 3-4-5 & Equilateral △ABC coordinates (1 unit = 44px, shifted down/right for breathing room):
                 P = (400, 345)
                 A = (400, 213) [AP = 132 = 3*44]
                 P' = (224, 345) [PP' = 176 = 4*44; AP' = 220 = 5*44 EXACT]
                 B = (312, 497.4) [equilateral △BPP' side 176]
                 C = (602.3, 431.4) [exact rotate A around B by 60° CW; PC = 220.0 = 5*44 EXACT] -->
            <polygon points="400,213 312,497.4 602.3,431.4" fill="rgba(56,226,255,0.09)" stroke="#38E2FF" stroke-width="2.8" filter="url(#glow03)"/>

            <!-- Rotation locus arc P -> P' around B (radius 176) -->
            <path d="M 400 345 A 176 176 0 0 0 224 345" fill="none" stroke="#2BE0B8" stroke-width="2.2" stroke-dasharray="7 5"/>

            <!-- Auxiliary rotated triangle △BAP' (dashed amber) -->
            <polygon points="312,497.4 224,345 400,213" fill="rgba(255,184,77,0.09)" stroke="#FFB84D" stroke-width="2.2" stroke-dasharray="8 5"/>
            <!-- Equilateral △BPP' base PP' -->
            <line x1="224" y1="345" x2="400" y2="345" stroke="#FFB84D" stroke-width="2.4" stroke-dasharray="8 5"/>

            <!-- Inner segments PA=3, PB=4, PC=5 -->
            <line x1="400" y1="213" x2="400" y2="345" stroke="#38E2FF" stroke-width="2.6"/>
            <line x1="312" y1="497.4" x2="400" y2="345" stroke="#5A9EFF" stroke-width="2.6"/>
            <line x1="602.3" y1="431.4" x2="400" y2="345" stroke="#2BE0B8" stroke-width="2.6"/>

            <!-- EXACT Right angle mark at P (∠APP' = 90°) -->
            <rect x="383" y="328" width="17" height="17" fill="rgba(43,224,184,0.16)" stroke="#2BE0B8" stroke-width="2.2"/>
            <!-- 60° angle arc at P for ∠BPP' -->
            <path d="M 368 345 A 32 32 0 0 0 384 373" fill="rgba(255,184,77,0.22)" stroke="#FFB84D" stroke-width="1.8"/>
            <rect x="333" y="362" width="32" height="17" rx="4" fill="rgba(24,19,11,0.92)" stroke="rgba(255,184,77,0.45)" stroke-width="0.8"/>
            <text x="349" y="374" text-anchor="middle" fill="#FFD88A" font-size="11" font-weight="700">60°</text>

            <!-- Clear non-overlapping callout card for Pythagoras proof -->
            <rect x="34" y="420" width="194" height="58" rx="9" fill="rgba(40,28,12,0.94)" stroke="#FFB84D" stroke-width="1.2"/>
            <text x="48" y="442" fill="#FFE0A3" font-size="12" font-weight="700">勾股逆定理：3² + 4² = 5²</text>
            <text x="48" y="463" fill="#7BF5D8" font-size="12" font-weight="700">⇒ ∠APP' = 90°（直角在 P）</text>
            <line x1="184" y1="420" x2="380" y2="338" stroke="rgba(255,184,77,0.55)" stroke-width="1.2" stroke-dasharray="4 3"/>

            <!-- Crisp Segment labels -->
            <text x="415" y="284" fill="#82EFFF" font-size="13.5" font-weight="700">PA=3</text>
            <text x="304" y="336" text-anchor="middle" fill="#FFD88A" font-size="12.5" font-weight="700">PP'=4</text>
            <text x="292" y="266" fill="#FFD88A" font-size="12.5" font-weight="700" transform="rotate(-37 292 266)">AP'=5</text>
            <text x="366" y="429" fill="#8DBAFF" font-size="13" font-weight="700">PB=4</text>
            <text x="506" y="378" fill="#7BF5D8" font-size="13" font-weight="700">PC=5</text>

            <!-- Draggable P -->
            <circle cx="400" cy="345" r="15" fill="rgba(56,226,255,0.22)"/>
            <circle cx="400" cy="345" r="7" fill="#38E2FF" stroke="#FFFFFF" stroke-width="2.4" filter="url(#glow03)"/>
            <text x="424" y="340" fill="#F0FAFF" font-size="14" font-weight="800">P(t)</text>

            <!-- Vertices -->
            ${[
              [400,213,"A",0,-16,"#38E2FF"],
              [312,497.4,"B",0,22,"#38E2FF"],
              [602.3,431.4,"C",18,12,"#38E2FF"],
              [224,345,"P'",-22,4,"#FFB84D"]
            ].map(([x,y,l,dx,dy,c]) => `
              <circle cx="${x}" cy="${y}" r="6" fill="#091A2B" stroke="${c}" stroke-width="2.5"/>
              <text x="${x+dx}" y="${y+dy}" text-anchor="middle" fill="#F2FBFF" font-size="16" font-weight="800" font-family="Cambria Math">${l}</text>
            `).join("")}

            <text x="24" y="624" fill="#7CA1C2" font-size="12">AI 声明式 DSL 已按 3:4:5 精确比例重算 · ∠APB = ∠APP'(90°) + ∠BPP'(60°) = 150°</text>
          </svg>
        </div>

        <div class="canvas-ctrl-bar" style="padding:8px 14px;">
          <div class="slider-row">
            <span class="slider-label">旋转动画 <span class="c-amber">60° / 60°</span></span>
            <div class="slider-track">
              <div class="slider-fill amber" style="width:100%;"></div>
              <div class="slider-thumb amber" style="left:100%;"></div>
            </div>
          </div>
          <div class="btn-ghost" style="padding:5px 10px;font-size:11.5px;">隐藏辅助线</div>
          <div class="btn-ghost" style="padding:5px 10px;font-size:11.5px;">重放构造</div>
        </div>
      </div>

      <!-- Right 45% Streaming Dual-Mode AI Coach -->
      <aside class="right-pane" style="width:45%;padding:14px 16px;">
        <div class="row-between">
          <div class="seg-mini">
            <div class="seg-mini-item active">${ICONS.spark} 启发教练模式</div>
            <div class="seg-mini-item">⚡ 考前速通模式</div>
          </div>
          <span class="badge badge-violet">L2b 视觉推理 · C++真值护栏</span>
        </div>

        <!-- Chat Bubbles -->
        <div class="col" style="flex:1;gap:12px;padding:6px 2px;overflow:hidden;">
          <!-- Student Bubble -->
          <div style="align-self:flex-end;max-width:86%;background:#134160;border:1px solid #2C6F99;border-radius:14px 14px 4px 14px;padding:10px 14px;">
            <div class="fs-11 c-sec" style="margin-bottom:3px;">你 · 来自高拍仪拍照</div>
            <div class="fs-12.5" style="color:#F2FAFF;">这道题三条线段 3、4、5 分散在 △ABC 里，凑不到同一个三角形，我卡住了不知道怎么添辅助线。</div>
          </div>

          <!-- AI Coach Turn 1 -->
          <div class="card" style="max-width:94%;border-color:#265378;border-radius:4px 14px 14px 14px;padding:12px 14px;">
            <div class="row-between" style="margin-bottom:6px;">
              <span class="fs-11.5 fw-b c-cyan">${ICONS.spark} AI 启发教练 · 第 1 阶突破口</span>
              <span class="badge badge-mint" style="font-size:10px;">未剧透答案</span>
            </div>
            <div class="fs-12.5" style="color:#E7F6FF;line-height:1.6;">
              你的观察非常准！<b>3、4、5 明显符合勾股数特征</b>，目标就是把它们“搬”进同一个三角形。<br/>
              试着看左边画板：△ABC 是等边三角形，<b>如果我们把 △BPC 绕顶点 B 逆时针旋转 60°</b>，让 C 落到 A 上，点 P 落到新的点 <span class="mono c-amber">P'</span>，你会发现：
            </div>
            <div class="row" style="margin-top:8px;padding:8px 10px;background:rgba(56,226,255,0.08);border-radius:8px;border:1px solid rgba(56,226,255,0.28);font-size:12px;">
              <span class="c-cyan fw-b">动手验证：</span>拖动左边画板的滑块从 0° 到 60°，观察 <b>△BPP'</b> 是什么三角形？
            </div>
          </div>

          <!-- Student Reply -->
          <div style="align-self:flex-end;max-width:86%;background:#134160;border:1px solid #2C6F99;border-radius:14px 14px 4px 14px;padding:9px 14px;">
            <div class="fs-12.5" style="color:#F2FAFF;">BP = BP' 且夹角 60°，所以 △BPP' 是等边三角形，PP' = 4！</div>
          </div>

          <!-- AI Coach Turn 2 -->
          <div class="card card-mint" style="max-width:94%;border-radius:4px 14px 14px 14px;padding:12px 14px;">
            <div class="fs-11.5 fw-b c-mint" style="margin-bottom:5px;">${ICONS.check} 太棒了！第 2 阶衔接</div>
            <div class="fs-12.5" style="color:#E4FAF4;line-height:1.58;">
              现在在 △APP' 中三边刚好是 <b>3、4、5</b>！所以直角在点 P，你能用 ∠APP'(90°) + ∠BPP'(60°) 算出 ∠APB 吗？
            </div>
            <div class="row" style="margin-top:8px;gap:6px;">
              <div class="tool-btn" style="font-size:11.5px;padding:4px 10px;">给我看辅助线</div>
              <div class="tool-btn" style="font-size:11.5px;padding:4px 10px;">再出一道同类旋转题</div>
              <div class="tool-btn" style="font-size:11.5px;padding:4px 10px;border-color:rgba(255,184,77,0.6);color:#FFD893;">切换速通看解析</div>
            </div>
          </div>
        </div>

        <!-- Footer Input + Add to Mistake Book CTA -->
        <div class="row" style="gap:8px;">
          <div style="flex:1;background:#081522;border:1px solid #264B6B;border-radius:10px;padding:10px 14px;color:#7D9EBC;font-size:12.5px;">输入你的想法或追问（支持粘贴截图 / 语音）...</div>
          <div class="btn-primary" style="padding:10px 16px;">发送</div>
        </div>
        <div class="row-between">
          <span class="fs-11 c-mut">关联知识点：八上全等旋转 · 九上勾股综合</span>
          <div class="btn-amber">+ 一键收入错题本（自动排 1/3/7/15 天巩固）</div>
        </div>
      </aside>
    </div>
  </div>`;
}

// ============================================================================
// VIEW 04 — 数学「错题本」遗忘曲线 + 双门禁真懂销号
// ============================================================================
function renderView04() {
  const ebbinghaus = (done, curr) => `
    <div style="display:flex;align-items:center;gap:4px;margin-top:8px;">
      ${["1天", "3天", "7天", "15天"].map((lbl, i) => `
        <div style="flex:1;display:flex;flex-direction:column;gap:3px;">
          <div style="height:5px;border-radius:3px;background:${i < done ? "#2BE0B8" : i === curr ? "#FFB84D" : "#1C354D"};${i === curr ? "box-shadow:0 0 8px rgba(255,184,77,0.6);" : ""}"></div>
          <span style="font-size:10px;text-align:center;color:${i < done ? "#68F0CE" : i === curr ? "#FFD280" : "#5F809F"};font-weight:${i === curr ? "700" : "500"};">${lbl}${i < done ? " ✓" : i === curr ? " ●" : ""}</span>
        </div>
      `).join("")}
    </div>`;

  return `
  <div class="app-frame">
    ${renderTopBar({ subject: "数学(苏科版)", chapter: "错题本", section: "遗忘曲线 · 双门禁真懂销号", activeTab: 3, progressText: "今日待巩固 4", progressClass: "amber" })}
    <div class="workspace">
      <!-- Left Mistake Queue (396px) -->
      <aside class="sidebar" style="width:400px;gap:10px;">
        <div class="row" style="flex-wrap:wrap;gap:6px;">
          <span class="badge badge-amber" style="padding:5px 10px;font-size:11.5px;">今日到期 4</span>
          <span class="tool-btn" style="padding:4px 9px;font-size:11.5px;">全部 18</span>
          <span class="tool-btn" style="padding:4px 9px;font-size:11.5px;">校外拍照</span>
          <span class="tool-btn" style="padding:4px 9px;font-size:11.5px;">内置错题</span>
          <span class="tool-btn" style="padding:4px 9px;font-size:11.5px;">按迷思</span>
        </div>

        <div class="card card-selected" style="padding:12px 13px;">
          <div class="row-between">
            <div class="row" style="gap:6px;">
              <span class="badge badge-violet" style="font-size:10px;">校外拍照</span>
              <span class="badge badge-coral" style="font-size:10px;">M-GEO-05 SSA误判</span>
            </div>
            <span class="fs-11 c-amber fw-b">到期 · 3天</span>
          </div>
          <div class="fs-13 fw-b" style="margin-top:6px;color:#F2FCFF;">全等三角形判定条件漏检（边边角陷阱）</div>
          <div class="fs-11 c-mut" style="margin-top:2px;">来源：苏州模拟卷第 14 题 · 2026-12-27 录入</div>
          ${ebbinghaus(1, 1)}
        </div>

        <div class="card" style="padding:12px 13px;">
          <div class="row-between">
            <div class="row" style="gap:6px;">
              <span class="badge badge-blue" style="font-size:10px;">同步错题</span>
              <span class="badge badge-amber" style="font-size:10px;">M-LIN-02 忽略k≠0</span>
            </div>
            <span class="fs-11 c-amber fw-b">到期 · 1天</span>
          </div>
          <div class="fs-13 fw-b" style="margin-top:6px;">一次函数含参求取值范围</div>
          <div class="fs-11 c-mut" style="margin-top:2px;">来源：八上 5.2 随堂检测</div>
          ${ebbinghaus(0, 0)}
        </div>

        <div class="card" style="padding:12px 13px;">
          <div class="row-between">
            <div class="row" style="gap:6px;">
              <span class="badge badge-violet" style="font-size:10px;">校外拍照</span>
              <span class="badge badge-amber" style="font-size:10px;">M-PYT-03 分类漏解</span>
            </div>
            <span class="fs-11 c-amber fw-b">到期 · 7天</span>
          </div>
          <div class="fs-13 fw-b" style="margin-top:6px;">等腰三角形勾股翻折求高</div>
          <div class="fs-11 c-mut" style="margin-top:2px;">来源：校内周末练习</div>
          ${ebbinghaus(2, 2)}
        </div>

        <div class="card" style="padding:12px 13px;">
          <div class="row-between">
            <div class="row" style="gap:6px;">
              <span class="badge badge-blue" style="font-size:10px;">同步错题</span>
              <span class="badge badge-coral" style="font-size:10px;">M-INV-01 面积符号</span>
            </div>
            <span class="fs-11 c-amber fw-b">到期 · 3天</span>
          </div>
          <div class="fs-13 fw-b" style="margin-top:6px;">反比例函数 k 的几何意义（第二象限负号）</div>
          <div class="fs-11 c-mut" style="margin-top:2px;">来源：八下 10.2 迁移验收</div>
          ${ebbinghaus(1, 1)}
        </div>
      </aside>

      <!-- Right Dual-Gate Clearance Bench -->
      <main class="center-stage" style="padding:16px 20px;gap:14px;">
        <div class="row-between">
          <div>
            <div class="fs-18 fw-b" style="color:#EFF9FF;">双门禁真懂销号台</div>
            <div class="fs-12 c-mut">必须同时通过「同源变式题」+「反例画板/思路自述」才能推进下一遗忘周期</div>
          </div>
          <span class="badge badge-amber" style="padding:6px 12px;font-size:12px;">当前周期：第 3 天复习</span>
        </div>

        <!-- Original Mistake Diagnosis Banner -->
        <div class="card" style="display:flex;align-items:center;gap:14px;padding:12px 14px;border-color:#2C587E;">
          <div style="width:168px;background:#F3F6FA;border-radius:8px;padding:8px 10px;color:#1D2B38;font-size:10.5px;line-height:1.4;border:1.5px solid #38E2FF;flex-shrink:0;">
            <b>原错题：</b>AB=6, BC=4, ∠A=35°，能否确定△ABC全等？<br/>
            <span style="color:#C93D3D;font-weight:700;">原答：能 (误用 SSA)</span>
          </div>
          <div style="flex:1;">
            <div class="row" style="gap:8px;margin-bottom:4px;">
              <span class="badge badge-coral">迷思诊断 M-GEO-05</span>
              <span class="fs-12 c-sec">已归因至：苏科八上 · 第一章 1.2 判定条件</span>
            </div>
            <div class="fs-13" style="color:#EAF6FF;line-height:1.5;">
              误将<b>“两边及其中一边的对角（SSA）”</b>当作全等判定依据。当对边小于邻边时，圆弧与射线会有<b>两个不同交点</b>，可构成锐角/钝角两个完全不全等的三角形。
            </div>
          </div>
        </div>

        <!-- Two Gates Side-by-Side -->
        <div style="flex:1;display:grid;grid-template-columns:1fr 1fr;gap:14px;min-height:0;">
          <!-- GATE 1 -->
          <div class="card card-mint" style="display:flex;flex-direction:column;gap:12px;padding:16px;">
            <div class="row-between">
              <div class="fs-14 fw-b c-mint">门禁一：同源变式题</div>
              <span class="badge badge-mint">${ICONS.shield} C++真值校验通过 ✓</span>
            </div>
            <div class="fs-12.5" style="color:#E7FAF5;line-height:1.6;">
              <b>[参数化变式]</b> 已知 △ABC 中，<span class="mono c-cyan">AB = 8 cm</span>，<span class="mono c-cyan">∠A = 30°</span>，若要使满足条件的 △ABC <b>有两个不同解（不全等）</b>，对边 <span class="mono c-amber">BC</span> 的取值范围是：
            </div>
            <div class="card" style="background:#071A1D;border-color:rgba(43,224,184,0.35);padding:12px;display:flex;align-items:center;justify-content:center;">
              <svg viewBox="0 0 360 155" width="100%" height="150">
                <!-- EXACT symmetric SSA counter-example:
                     A(40,128), ∠A=30°, AB=140 -> B(161.2, 58), altitude foot H(161.2, 128), BH=70.
                     Circle centered at B radius r=90 -> dx=sqrt(90^2-70^2)=56.57 -> C1(104.7, 128), C2(217.8, 128) -->
                <line x1="25" y1="128" x2="340" y2="128" stroke="#53869A" stroke-width="2"/>
                <line x1="40" y1="128" x2="215" y2="27" stroke="#38E2FF" stroke-width="2.6"/>
                <line x1="161.2" y1="58" x2="161.2" y2="128" stroke="rgba(165,216,243,0.45)" stroke-width="1.2" stroke-dasharray="4 3"/>
                <rect x="161.2" y="119" width="9" height="9" fill="none" stroke="rgba(165,216,243,0.55)" stroke-width="1.1"/>
                <path d="M 88.6 112 A 90 90 0 0 0 233.8 112" fill="none" stroke="rgba(255,184,77,0.62)" stroke-width="1.9" stroke-dasharray="5 4"/>
                <line x1="161.2" y1="58" x2="104.7" y2="128" stroke="#FF6B6B" stroke-width="2.3"/>
                <line x1="161.2" y1="58" x2="217.8" y2="128" stroke="#2BE0B8" stroke-width="2.3"/>
                <circle cx="161.2" cy="58" r="5" fill="#38E2FF"/>
                <text x="155" y="45" text-anchor="middle" fill="#EAF8FF" font-size="13" font-weight="700">B</text>
                <text x="28" y="144" fill="#EAF8FF" font-size="13" font-weight="700">A</text>
                <text x="74" y="119" fill="#A5D8F3" font-size="11.5">30°</text>
                <text x="78" y="84" fill="#7CE9FF" font-size="11.5">AB=8</text>
                <text x="161" y="145" text-anchor="middle" fill="#8FB3D0" font-size="10.5">H</text>
                <circle cx="104.7" cy="128" r="4.5" fill="#FF6B6B"/>
                <circle cx="217.8" cy="128" r="4.5" fill="#2BE0B8"/>
                <text x="104.7" y="145" text-anchor="middle" fill="#FF9C9C" font-size="11.5">C₁</text>
                <text x="217.8" y="145" text-anchor="middle" fill="#7AF5D8" font-size="11.5">C₂</text>
              </svg>
            </div>
            <div class="col" style="gap:6px;">
              <div class="fs-11.5 c-sec">你的作答（已由 AlgebraicEquivChecker 校验）：</div>
              <div style="background:#061719;border:1.5px solid #2BE0B8;border-radius:9px;padding:10px 14px;display:flex;align-items:center;justify-content:space-between;">
                <span class="mono fs-14 fw-b" style="color:#8BFCE0;">4 &lt; BC &lt; 8</span>
                <span class="badge badge-mint">精确等价 ✓</span>
              </div>
              <div class="fs-11 c-mut">说明：垂线段 BH = 8·sin30° = 4，小于邻边 8 时必有两交点。</div>
            </div>
          </div>

          <!-- GATE 2 -->
          <div class="card" style="display:flex;flex-direction:column;gap:12px;padding:16px;border-color:rgba(56,226,255,0.52);">
            <div class="row-between">
              <div class="fs-14 fw-b c-cyan">门禁二：关键思路自述 / 画板反例</div>
              <span class="badge badge-mint">已核验 ✓</span>
            </div>
            <div class="card" style="background:#081625;padding:10px 12px;border-color:#234666;">
              <div class="fs-11.5 fw-b c-sec" style="margin-bottom:6px;">互动反例自检清单</div>
              <div class="col" style="gap:6px;font-size:12px;">
                <div class="row" style="color:#7BF5D8;">${ICONS.check} 已在画板拖出钝角 △ABC₁ 与锐角 △ABC₂ 两个反例</div>
                <div class="row" style="color:#7BF5D8;">${ICONS.check} 确认仅当 HL（直角边斜边）或对边 ≥ 邻边时才唯一</div>
              </div>
            </div>
            <div class="col" style="flex:1;gap:6px;">
              <div class="fs-12 fw-b c-sec">用一句话写出这道题的防错口诀：</div>
              <div style="flex:1;background:#081522;border:1px solid #2A577C;border-radius:9px;padding:11px 13px;font-size:12.5px;color:#EAF7FF;line-height:1.6;">
                看到两边和一角，先看角是不是夹角；如果不是夹角（SSA），立刻画圆弧检查有没有两个交点，不能直接写全等。<span style="color:#38E2FF;">|</span>
              </div>
            </div>
            <div class="row-between fs-11 c-mut">
              <span>AI 语义核验：已命中核心条件（夹角 / 圆弧双解 / HL）</span>
              <span class="c-mint fw-b">已达标</span>
            </div>
          </div>
        </div>

        <!-- Action Footer -->
        <div class="canvas-ctrl-bar" style="justify-content:space-between;">
          <div class="fs-12 c-sec">双门禁进度：<b class="c-mint">门禁一 ✓</b> · <b class="c-mint">门禁二 ✓</b>（通过后自动更新下次复习日期）</div>
          <div class="row" style="gap:10px;">
            <div class="btn-ghost">暂未掌握 · 降级重排明日</div>
            <div class="btn-mint">通过双门禁 · 推进至第 7 天复习 →</div>
          </div>
        </div>
      </main>
    </div>
  </div>`;
}

// ============================================================================
// VIEW 05 — 数学「中考专项」江苏 13 市压轴模型（胡不归 + 联动函数曲线）
// ============================================================================
function renderView05() {
  return `
  <div class="app-frame">
    ${renderTopBar({ subject: "数学(苏科版)", chapter: "中考专项", section: "ZK-M02 胡不归最值模型", activeTab: 4, progressText: "压轴已攻克 5/8", progressClass: "amber" })}
    <div class="workspace">
      <!-- Left Region + Difficulty + Model Cards -->
      <aside class="sidebar" style="width:276px;gap:10px;">
        <div class="fs-12 fw-b c-sec">江苏地市考向筛选</div>
        <div style="display:flex;flex-wrap:wrap;gap:5px;">
          ${["全江苏","南京","苏州","无锡","常州","南通"].map((c,i) => `
            <span class="${i===0?"badge badge-cyan":"tool-btn"}" style="padding:3px 9px;font-size:11px;">${c}</span>
          `).join("")}
        </div>
        <div class="seg-mini" style="width:100%;">
          <div class="seg-mini-item" style="flex:1;text-align:center;">基础</div>
          <div class="seg-mini-item" style="flex:1;text-align:center;">中档</div>
          <div class="seg-mini-item active amber" style="flex:1;text-align:center;">压轴</div>
        </div>

        <div class="fs-11 fw-b c-mut" style="margin-top:2px;">高频几何与函数压轴专题</div>
        ${[
          ["ZK-M01", "将军饮马 · 轴对称最值", "已掌握", "mint", false],
          ["ZK-M02", "胡不归 · 加权线段最值", "训练中", "amber", true],
          ["ZK-M03", "瓜豆原理 · 动点轨迹", "待突破", "blue", false],
          ["ZK-M04", "半角旋转 · 截长补短", "已掌握", "mint", false],
          ["ZK-M05", "二次函数 · 铅垂高面积", "待突破", "blue", false]
        ].map(([id, title, status, tone, sel]) => `
          <div class="card ${sel ? "card-selected" : ""}" style="padding:10px 12px;">
            <div class="row-between">
              <span class="mono fs-11 fw-b ${sel?"c-cyan":"c-mut"}">${id}</span>
              <span class="badge badge-${tone}" style="font-size:10px;">${status}</span>
            </div>
            <div class="fs-12.5 fw-b" style="margin-top:4px;color:${sel?"#F4FCFF":"#C5DFF2"};">${title}</div>
          </div>
        `).join("")}
        <div style="flex:1;"></div>
        <div class="card" style="padding:10px 12px;background:#0D1E2E;">
          <div class="fs-11 c-amber fw-b">江苏近五年出现频率</div>
          <div class="fs-11 c-sec" style="margin-top:3px;">南京/苏州/无锡/常州填空压轴高频考点，常与 30°、45° 或锐角三角函数结合。</div>
        </div>
      </aside>

      <!-- Center Hu Bu Gui Dynamic Stage + Linked Curve -->
      <main class="center-stage">
        <div class="canvas-frame" style="flex:1.55;">
          <div style="position:absolute;top:12px;left:16px;right:16px;display:flex;align-items:center;justify-content:space-between;z-index:5;">
            <div class="hud-chip row" style="gap:10px;padding:7px 12px;">
              <span class="badge badge-amber">胡不归最值</span>
              <span class="mono fs-13 fw-b" style="color:#F0FAFF;">当前 t=0.50：AP + <span class="c-amber">0.50</span>·BP = <span class="c-cyan">7.06</span></span>
            </div>
            <span class="badge badge-mint">${ICONS.shield} 最小值 6.84 (t* = 0.62)</span>
          </div>

          <svg viewBox="0 0 840 460" width="100%" height="100%" style="display:block;">
            <defs>
              <pattern id="grid05" width="42" height="42" patternUnits="userSpaceOnUse">
                <path d="M 42 0 L 0 0 0 42" fill="none" stroke="rgba(68, 120, 168, 0.11)" stroke-width="1"/>
              </pattern>
              <filter id="glow05"><feGaussianBlur stdDeviation="3.5" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
            </defs>
            <rect width="840" height="460" fill="url(#grid05)"/>

            <!-- Horizontal line l (path of P): y = 240 -->
            <line x1="80" y1="240" x2="770" y2="240" stroke="#4F7DA4" stroke-width="2.5"/>
            <text x="748" y="228" fill="#89B4D6" font-size="14" font-style="italic">直线 l</text>

            <!-- Fixed B(640, 240), 30° auxiliary ray downward-left from B -->
            <line x1="640" y1="240" x2="210" y2="488" stroke="rgba(255,184,77,0.58)" stroke-width="2" stroke-dasharray="8 6"/>
            <path d="M 575 240 A 65 65 0 0 0 584 272" fill="rgba(255,184,77,0.20)" stroke="#FFB84D" stroke-width="1.8"/>
            <text x="548" y="264" fill="#FFD385" font-size="12.5" font-weight="700">30°</text>
            <rect x="520" y="346" width="182" height="24" rx="6" fill="rgba(38,26,12,0.92)" stroke="rgba(255,184,77,0.5)"/>
            <text x="611" y="362" text-anchor="middle" fill="#FFD385" font-size="11.5" font-weight="700">构造射线：sin30° = 0.50</text>
            <line x1="560" y1="346" x2="536" y2="300" stroke="rgba(255,184,77,0.45)" stroke-width="1.2" stroke-dasharray="3 3"/>

            <!-- Moving P(445, 240), Fixed A(250, 105) -->
            <!-- Exact perpendicular from P(445,240) to 30° ray:
                 d = 195, proj = 195*cos30°=168.9 -> H = (493.8, 324.4) -->
            <line x1="250" y1="105" x2="445" y2="240" stroke="#38E2FF" stroke-width="3" filter="url(#glow05)"/>
            <line x1="445" y1="240" x2="640" y2="240" stroke="#438BFF" stroke-width="3"/>
            <line x1="445" y1="240" x2="493.8" y2="324.4" stroke="#2BE0B8" stroke-width="2.8" stroke-dasharray="6 4" filter="url(#glow05)"/>
            <rect x="483" y="312" width="11" height="11" transform="rotate(60 483 312)" fill="none" stroke="#2BE0B8" stroke-width="1.8"/>

            <!-- EXACT optimal perpendicular from A(250,105) to 30° ray -> H* = (406, 375), crosses l at P* = (328, 240) -->
            <line x1="250" y1="105" x2="406" y2="375" stroke="rgba(43,224,184,0.45)" stroke-width="2" stroke-dasharray="5 5"/>
            <rect x="396" y="362" width="11" height="11" transform="rotate(60 396 362)" fill="none" stroke="rgba(43,224,184,0.75)" stroke-width="1.6"/>
            <circle cx="406" cy="375" r="4.5" fill="#0B2235" stroke="#2BE0B8" stroke-width="2"/>
            <text x="418" y="392" fill="#7BF5D8" font-size="11.5" font-weight="700">H*</text>
            <circle cx="328" cy="240" r="5" fill="#0D2638" stroke="#2BE0B8" stroke-width="2"/>
            <text x="328" y="260" text-anchor="middle" fill="#7BF5D8" font-size="11.5">最优 P*</text>

            <!-- Labels -->
            <text x="345" y="160" fill="#7DEEFF" font-size="13" font-weight="700">AP</text>
            <text x="545" y="226" fill="#8AB9FF" font-size="13" font-weight="700">BP</text>
            <text x="485" y="286" fill="#7BF5D8" font-size="12.5" font-weight="700">PH = ½·BP</text>

            <!-- Points -->
            <circle cx="445" cy="240" r="14" fill="rgba(56,226,255,0.20)"/>
            <circle cx="445" cy="240" r="7" fill="#38E2FF" stroke="#FFFFFF" stroke-width="2.4"/>
            <text x="445" y="220" text-anchor="middle" fill="#F4FCFF" font-size="14" font-weight="800">P(t)</text>

            <circle cx="250" cy="105" r="6.5" fill="#0B2235" stroke="#38E2FF" stroke-width="2.5"/>
            <text x="235" y="96" fill="#F4FCFF" font-size="15" font-weight="800">A</text>

            <circle cx="640" cy="240" r="6.5" fill="#0B2235" stroke="#438BFF" stroke-width="2.5"/>
            <text x="652" y="258" fill="#F4FCFF" font-size="15" font-weight="800">B</text>

            <circle cx="494" cy="324" r="5.5" fill="#0B2235" stroke="#2BE0B8" stroke-width="2.4"/>
            <text x="510" y="340" fill="#8EFBE0" font-size="14" font-weight="800">H</text>

            <!-- Formula badge -->
            <rect x="20" y="394" width="230" height="48" rx="9" fill="rgba(10,25,40,0.9)" stroke="#244766"/>
            <text x="34" y="414" fill="#9ED1EE" font-size="11">化折为直等效变换</text>
            <text x="34" y="432" fill="#E9FAFF" font-size="12.5" font-family="Consolas">AP + ½·BP = AP + PH ≥ AH_min</text>
          </svg>
        </div>

        <!-- Bottom Linked Function Chart -->
        <div class="card" style="flex:0.8;padding:10px 14px;display:flex;flex-direction:column;gap:4px;">
          <div class="row-between">
            <span class="fs-12 fw-b c-sec">联动函数曲线：总加权路径 <span class="mono c-cyan">f(t) = AP + 0.50·BP</span> 随动点位置 t 变化</span>
            <span class="fs-11 mono c-amber">谷底极小值点 t* = 0.62 → min = 6.84</span>
          </div>
          <svg viewBox="0 0 820 150" width="100%" height="130" style="display:block;">
            <defs>
              <linearGradient id="area05" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stop-color="rgba(56,226,255,0.28)"/>
                <stop offset="100%" stop-color="rgba(56,226,255,0.0)"/>
              </linearGradient>
            </defs>
            <line x1="48" y1="122" x2="790" y2="122" stroke="#2D4F6E" stroke-width="1.5"/>
            <line x1="48" y1="12" x2="48" y2="122" stroke="#2D4F6E" stroke-width="1.5"/>
            <line x1="48" y1="45" x2="790" y2="45" stroke="rgba(74,130,178,0.14)" stroke-dasharray="4 4"/>
            <line x1="48" y1="84" x2="790" y2="84" stroke="rgba(74,130,178,0.14)" stroke-dasharray="4 4"/>
            <text x="40" y="49" text-anchor="end" fill="#6E92B0" font-size="11" font-family="Consolas">9.0</text>
            <text x="40" y="88" text-anchor="end" fill="#6E92B0" font-size="11" font-family="Consolas">7.5</text>
            <text x="40" y="124" text-anchor="end" fill="#6E92B0" font-size="11" font-family="Consolas">6.0</text>
            <!-- Curve dipping to minimum at x=505 (t=0.62) -->
            <path d="M 55 28 C 190 50, 360 105, 505 103 C 620 102, 710 62, 785 26 L 785 122 L 55 122 Z" fill="url(#area05)"/>
            <path d="M 55 28 C 190 50, 360 105, 505 103 C 620 102, 710 62, 785 26" fill="none" stroke="#38E2FF" stroke-width="2.8"/>
            <!-- Current P marker -->
            <line x1="420" y1="16" x2="420" y2="122" stroke="rgba(56,226,255,0.45)" stroke-dasharray="4 3"/>
            <circle cx="420" cy="96" r="5.5" fill="#38E2FF" stroke="#FFF" stroke-width="1.8"/>
            <text x="420" y="139" text-anchor="middle" fill="#82EBFF" font-size="11" font-family="Consolas">当前 t=0.50</text>
            <!-- Minimum marker -->
            <circle cx="505" cy="103" r="7" fill="#FFB84D" stroke="#FFF" stroke-width="2"/>
            <rect x="478" y="64" width="110" height="22" rx="6" fill="#36250E" stroke="#FFB84D"/>
            <text x="533" y="79" text-anchor="middle" fill="#FFE0A3" font-size="11" font-weight="700">最小值 6.84</text>
          </svg>
        </div>

        <div class="canvas-ctrl-bar" style="padding:8px 14px;">
          <div class="slider-row">
            <span class="slider-label">系数 <span class="c-amber">k = sin30° = 0.50</span></span>
            <div class="slider-track"><div class="slider-fill amber" style="width:50%;"></div><div class="slider-thumb amber" style="left:50%;"></div></div>
          </div>
          <div class="slider-row">
            <span class="slider-label">动点 <span class="c-cyan">t = 0.50</span></span>
            <div class="slider-track"><div class="slider-fill" style="width:50%;"></div><div class="slider-thumb" style="left:50%;"></div></div>
          </div>
        </div>
      </main>

      <!-- Right 4-Stage Zhongkao Breakdown -->
      <aside class="right-pane" style="width:348px;">
        <div class="row-between">
          <span class="badge badge-amber">江苏中考压轴同源</span>
          <span class="mono fs-12 c-sec">用时 04:18</span>
        </div>
        <div class="fs-15 fw-b" style="color:#F2FCFF;">四步拆解「胡不归」压轴通法</div>
        <div class="card" style="padding:10px 12px;border-left:3px solid #38E2FF;">
          <div class="fs-12 fw-b c-cyan">① 识别标志：PA + k·PB (0 &lt; k &lt; 1)</div>
          <div class="fs-11.5 c-sec" style="margin-top:3px;">带系数线段在定直线上滑动，直接折线无法求最值。</div>
        </div>
        <div class="card" style="padding:10px 12px;border-left:3px solid #FFB84D;">
          <div class="fs-12 fw-b c-amber">② 构造辅助角：sin α = k</div>
          <div class="fs-11.5 c-sec" style="margin-top:3px;">过定点 B 作射线与直线 l 夹角 α，作 PH ⊥ 射线，得 PH = k·PB。</div>
        </div>
        <div class="card" style="padding:10px 12px;border-left:3px solid #2BE0B8;">
          <div class="fs-12 fw-b c-mint">③ 垂线段最短</div>
          <div class="fs-11.5 c-sec" style="margin-top:3px;">AP + PH 转化为定点 A 到射线的距离，过 A 作垂线交 l 于最优 P*。</div>
        </div>
        <div class="card" style="padding:10px 12px;border-left:3px solid #B26BFF;">
          <div class="fs-12 fw-b c-violet">④ 边界校验</div>
          <div class="fs-11.5 c-sec" style="margin-top:3px;">检查垂足是否落在线段/射线上，防止出现“伪最优解”。</div>
        </div>
        <div style="flex:1;"></div>
        <div class="btn-amber" style="width:100%;">生成同源压轴变式（改 k=√2/2）</div>
        <div class="btn-primary" style="width:100%;">提交本题答案并记录战绩</div>
      </aside>
    </div>
  </div>`;
}
