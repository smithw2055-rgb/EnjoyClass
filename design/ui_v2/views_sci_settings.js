// EnjoyClass Studio UI v2 — Views 06..08 (Physics Sandbox, Chem Sandbox, Settings & Camera Modal)

// ============================================================================
// VIEW 06 — 物理自由沙盒实验台（Phase 2 预览：九年级电路 + 故障侦探）
// ============================================================================
function renderView06() {
  return `
  <div class="app-frame theme-physics">
    ${renderTopBar({ subject: "物理(苏科版)", chapter: "九年级上 · 欧姆定律", section: "自由沙盒实验台 · 电路故障侦探", activeTab: 1, progressText: "掌握度 64%" })}

    <!-- Guided vs Sandbox Sub-header -->
    <div class="sub-toolbar">
      <div class="toolbar-group">
        <div class="seg-mini">
          <div class="seg-mini-item">引导探究台 (同步门禁)</div>
          <div class="seg-mini-item active amber">⚡ 自由沙盒台 (自由搭接 + 故障注入)</div>
        </div>
        <span class="badge badge-cyan">Phase 2 预览</span>
      </div>
      <div class="toolbar-group">
        <span class="fs-11.5 c-mut">求解器：C++ Kirchhoff 节点电势求解核</span>
        <div class="tool-btn">重置电路</div>
        <div class="tool-btn active">电流动画：开</div>
      </div>
    </div>

    <div class="workspace">
      <!-- Left Component Rack + Fault Injector -->
      <aside class="sidebar" style="width:228px;gap:9px;">
        <div class="fs-12.5 fw-b c-cyan">器材库（拖入画布）</div>
        <div style="display:grid;grid-template-columns:1fr 1fr;gap:7px;">
          ${[
            ["电源 6V", "#FFB84D"],
            ["滑动变阻器", "#38E2FF"],
            ["定值电阻", "#7CB2FF"],
            ["小灯泡", "#FFD87D"],
            ["电流表 A", "#2BE0B8"],
            ["电压表 V", "#B26BFF"],
            ["单刀开关", "#9CEFFF"],
            ["导线节点", "#A5D8F3"]
          ].map(([name, col]) => `
            <div class="card" style="padding:8px 6px;text-align:center;background:#0C1F33;">
              <div style="width:16px;height:4px;background:${col};border-radius:2px;margin:0 auto 5px;"></div>
              <div class="fs-11 fw-b" style="color:#E6F6FF;">${name}</div>
            </div>
          `).join("")}
        </div>

        <div style="height:1px;background:#1F3A54;margin:4px 0;"></div>
        <div class="fs-12.5 fw-b c-amber">⚠ 故障注入器（侦探模式）</div>
        <div class="col" style="gap:6px;">
          <div class="btn-ghost" style="justify-content:space-between;font-size:12px;"><span>正常通电</span><span class="badge badge-mint" style="font-size:10px;">当前</span></div>
          <div class="btn-amber" style="justify-content:space-between;font-size:12px;padding:7px 12px;"><span>注入：小灯泡断路</span><span>⚡</span></div>
          <div class="btn-ghost" style="justify-content:space-between;font-size:12px;"><span>注入：电阻短路</span><span class="c-mut">•</span></div>
          <div class="btn-ghost" style="justify-content:space-between;font-size:12px;"><span>注入：滑变接触不良</span><span class="c-mut">•</span></div>
        </div>
        <div style="flex:1;"></div>
        <div class="card" style="padding:10px;background:#1B160B;border-color:rgba(255,184,77,0.45);">
          <div class="fs-11 c-amber fw-b">安全保护提示</div>
          <div class="fs-11" style="color:#FFE8BA;margin-top:3px;">电压表误串联或电源直接短路时，自动触发高危红警与原理解析。</div>
        </div>
      </aside>

      <!-- Center 2.5D Circuit Stage -->
      <main class="center-stage">
        <div class="canvas-frame">
          <!-- Top status pills -->
          <div style="position:absolute;top:14px;left:16px;right:16px;display:flex;justify-content:space-between;align-items:center;z-index:5;">
            <div class="row" style="gap:8px;">
              <span class="badge badge-mint">${ICONS.shield} 基尔霍夫方程收敛</span>
              <span class="badge badge-amber">电路状态：通路 · 额定安全</span>
            </div>
            <div class="hud-chip mono fs-12" style="padding:5px 11px;">电源 U = <b class="c-amber">6.00 V</b> ｜ 滑变 Rp = <b class="c-cyan">12.0 Ω</b></div>
          </div>

          <svg viewBox="0 0 880 680" width="100%" height="100%" style="display:block;">
            <defs>
              <pattern id="grid06" width="44" height="44" patternUnits="userSpaceOnUse">
                <path d="M 44 0 L 0 0 0 44" fill="none" stroke="rgba(56, 226, 255, 0.08)" stroke-width="1"/>
              </pattern>
              <filter id="glow06"><feGaussianBlur stdDeviation="4" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
              <radialGradient id="bulbGlow" cx="50%" cy="50%" r="50%">
                <stop offset="0%" stop-color="#FFEBA0" stop-opacity="0.95"/>
                <stop offset="35%" stop-color="#FFB84D" stop-opacity="0.45"/>
                <stop offset="100%" stop-color="#FFB84D" stop-opacity="0"/>
              </radialGradient>
            </defs>
            <rect width="880" height="680" fill="url(#grid06)"/>

            <!-- Glowing circuit loop wires (left-centered to keep right inset card 100% clear) -->
            <path d="M 118 500 L 118 180 L 574 180 L 574 500 Z" fill="none" stroke="#1E4B68" stroke-width="7" stroke-linejoin="round"/>
            <path d="M 118 500 L 118 180 L 574 180 L 574 500 Z" fill="none" stroke="#38E2FF" stroke-width="2.5" stroke-dasharray="10 14" filter="url(#glow06)"/>

            <!-- Voltmeter parallel branch over bulb -->
            <path d="M 218 180 L 218 320 L 392 320 L 392 180" fill="none" stroke="#533880" stroke-width="5"/>
            <path d="M 218 180 L 218 320 L 392 320 L 392 180" fill="none" stroke="#B26BFF" stroke-width="2" stroke-dasharray="6 8"/>

            <!-- Current arrows -->
            <polygon points="182,180 169,174 169,186" fill="#38E2FF"/>
            <polygon points="552,180 539,174 539,186" fill="#38E2FF"/>
            <polygon points="574,340 568,327 580,327" fill="#38E2FF"/>
            <polygon points="355,500 368,494 368,506" fill="#38E2FF"/>

            <!-- 2.5D Battery Pack (bottom left) -->
            <g transform="translate(178,468)">
              <rect x="0" y="0" width="110" height="64" rx="10" fill="#132A40" stroke="#FFB84D" stroke-width="2"/>
              <line x1="46" y1="16" x2="46" y2="48" stroke="#FFB84D" stroke-width="5"/>
              <line x1="62" y1="22" x2="62" y2="42" stroke="#9FC2DE" stroke-width="3"/>
              <text x="55" y="82" text-anchor="middle" fill="#FFD384" font-size="13" font-weight="700">电源 6.0 V</text>
              <text x="26" y="37" fill="#FFB84D" font-size="16" font-weight="800">+</text>
              <text x="74" y="37" fill="#90B4D0" font-size="18" font-weight="800">−</text>
            </g>

            <!-- Switch (bottom right) -->
            <g transform="translate(418,480)">
              <rect x="-10" y="-12" width="90" height="50" rx="8" fill="#0E2235" stroke="#284C6B"/>
              <circle cx="10" cy="20" r="6" fill="#38E2FF"/>
              <circle cx="62" cy="20" r="6" fill="#38E2FF"/>
              <line x1="10" y1="20" x2="62" y2="20" stroke="#2BE0B8" stroke-width="4" stroke-linecap="round"/>
              <text x="36" y="54" text-anchor="middle" fill="#7BF5D8" font-size="12.5" font-weight="700">开关 S (闭合)</text>
            </g>

            <!-- Glowing Light Bulb (top center-left) -->
            <g transform="translate(305,180)">
              <circle cx="0" cy="-8" r="62" fill="url(#bulbGlow)"/>
              <circle cx="0" cy="0" r="34" fill="#182C3E" stroke="#FFD07E" stroke-width="2.5"/>
              <path d="M -14 14 Q -8 -18 0 -6 Q 8 -18 14 14" fill="none" stroke="#FFE9A3" stroke-width="3" filter="url(#glow06)"/>
              <text x="0" y="-44" text-anchor="middle" fill="#FFE09E" font-size="13" font-weight="700">小灯泡 L (R=8.0Ω)</text>
            </g>

            <!-- Rheostat (top right) -->
            <g transform="translate(422,154)">
              <rect x="0" y="0" width="128" height="52" rx="9" fill="#112A42" stroke="#38E2FF" stroke-width="2"/>
              <line x1="14" y1="28" x2="114" y2="28" stroke="#6E99BA" stroke-width="6" stroke-linecap="round"/>
              <line x1="14" y1="28" x2="82" y2="28" stroke="#38E2FF" stroke-width="6" stroke-linecap="round"/>
              <polygon points="82,22 74,8 90,8" fill="#FFB84D"/>
              <text x="64" y="-12" text-anchor="middle" fill="#8BEFFF" font-size="12.5" font-weight="700">滑动变阻器 Rp = 12Ω</text>
            </g>

            <!-- Realistic Dial Ammeter A (left vertical wire) — label cleanly clear of needle -->
            <g transform="translate(118,340)">
              <circle cx="0" cy="0" r="54" fill="#0C2032" stroke="#2BE0B8" stroke-width="3" filter="url(#glow06)"/>
              <circle cx="0" cy="0" r="46" fill="#091826" stroke="#1E4B52" stroke-width="1.5"/>
              <path d="M -32 0 A 32 32 0 0 1 32 0" fill="none" stroke="#4D8A82" stroke-width="3"/>
              <line x1="0" y1="2" x2="-12" y2="-26" stroke="#FF7878" stroke-width="2.8" stroke-linecap="round"/>
              <circle cx="0" cy="2" r="4.5" fill="#EAF8FF"/>
              <text x="0" y="21" text-anchor="middle" fill="#2BE0B8" font-size="15" font-weight="800">A</text>
              <rect x="-32" y="26" width="64" height="19" rx="5" fill="#0B2E2B" stroke="#2BE0B8"/>
              <text x="0" y="39" text-anchor="middle" fill="#8FFAE0" font-size="11.5" font-weight="700" font-family="Consolas">0.30 A</text>
            </g>

            <!-- Realistic Dial Voltmeter V (parallel branch) — label cleanly clear of needle -->
            <g transform="translate(305,320)">
              <circle cx="0" cy="0" r="48" fill="#171630" stroke="#B26BFF" stroke-width="3" filter="url(#glow06)"/>
              <path d="M -28 -2 A 28 28 0 0 1 28 -2" fill="none" stroke="#7A5AA6" stroke-width="3"/>
              <line x1="0" y1="0" x2="10" y2="-22" stroke="#FFD07E" stroke-width="2.8" stroke-linecap="round"/>
              <circle cx="0" cy="0" r="4" fill="#FFF"/>
              <text x="0" y="18" text-anchor="middle" fill="#CF9DFF" font-size="14" font-weight="800">V</text>
              <rect x="-30" y="23" width="60" height="18" rx="5" fill="#26183E" stroke="#B26BFF"/>
              <text x="0" y="36" text-anchor="middle" fill="#E3C8FF" font-size="11" font-weight="700" font-family="Consolas">2.40 V</text>
            </g>

            <!-- Inset live P-R / I-U Curve (dedicated right space, zero wire overlap) -->
            <g transform="translate(612,265)">
              <rect x="0" y="0" width="246" height="156" rx="11" fill="rgba(9,23,36,0.94)" stroke="#244766"/>
              <text x="14" y="23" fill="#A5D8F3" font-size="11.5" font-weight="700">实时电功率曲线 P–Rp</text>
              <line x1="28" y1="128" x2="228" y2="128" stroke="#365D7E" stroke-width="1.5"/>
              <line x1="28" y1="38" x2="28" y2="128" stroke="#365D7E" stroke-width="1.5"/>
              <path d="M 32 114 Q 92 28 222 104" fill="none" stroke="#FFB84D" stroke-width="2.6"/>
              <circle cx="118" cy="62" r="5.5" fill="#38E2FF" stroke="#FFF" stroke-width="1.8"/>
              <text x="128" y="56" fill="#8BF0FF" font-size="10.5" font-family="Consolas">P最大 1.13W</text>
              <text x="166" y="146" fill="#6F94B4" font-size="10">滑变阻值 Rp (Ω)</text>
            </g>

            <!-- Bottom hint -->
            <text x="24" y="654" fill="#78A0C0" font-size="12">点击左栏「故障注入器」制造断路/短路，拖动右侧滑变滑块观察两表示数实时突变</text>
          </svg>
        </div>

        <div class="canvas-ctrl-bar">
          <div class="slider-row">
            <span class="slider-label">滑动变阻器 <span class="c-cyan">Rp = 12.0 Ω</span></span>
            <div class="slider-track"><div class="slider-fill" style="width:60%;"></div><div class="slider-thumb" style="left:60%;"></div></div>
            <span class="fs-11 c-mut mono">0–20 Ω</span>
          </div>
          <div class="slider-row" style="max-width:280px;">
            <span class="slider-label">电源 <span class="c-amber">6.0 V</span></span>
            <div class="slider-track"><div class="slider-fill amber" style="width:50%;"></div><div class="slider-thumb amber" style="left:50%;"></div></div>
          </div>
        </div>
      </main>

      <!-- Right Live Telemetry + Fault Detective -->
      <aside class="right-pane" style="width:342px;">
        <div class="section-title">
          <span>C++ 确定性真值面板</span>
          <span class="badge badge-mint">实时解算</span>
        </div>
        <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;">
          ${[
            ["总电阻 R总", "20.0 Ω", "#38E2FF"],
            ["回路电流 I", "0.30 A", "#2BE0B8"],
            ["灯泡电压 U灯", "2.40 V", "#CF9DFF"],
            ["灯泡功率 P灯", "0.72 W", "#FFB84D"]
          ].map(([k,v,c]) => `
            <div class="card" style="padding:10px 12px;">
              <div class="fs-11 c-mut">${k}</div>
              <div class="mono fs-18 fw-b" style="color:${c};margin-top:2px;">${v}</div>
            </div>
          `).join("")}
        </div>

        <div class="card" style="padding:11px 13px;border-color:rgba(255,184,77,0.52);">
          <div class="fs-12.5 fw-b c-amber" style="margin-bottom:6px;">${ICONS.spark} AI 故障侦探挑战</div>
          <div class="fs-12" style="color:#EAF6FF;line-height:1.6;">
            如果现在<b>电流表突然变为 0.00 A</b>，而<b>电压表飙升接近 6.00 V</b>，是哪一段发生了什么故障？<br/>
            <span class="c-sec fs-11.5">提示：把电压表红黑表笔想象成在检测谁“独享”了电源电压。</span>
          </div>
          <div class="col" style="gap:6px;margin-top:10px;">
            <div class="tool-btn">A. 小灯泡 L 短路</div>
            <div class="tool-btn active">B. 小灯泡 L 断路</div>
            <div class="tool-btn">C. 滑动变阻器断路</div>
          </div>
        </div>

        <div style="flex:1;"></div>
        <div class="card" style="padding:10px 12px;">
          <div class="fs-11.5 fw-b c-sec">公式动态锚点</div>
          <div class="mono fs-12" style="color:#D8F3FF;margin-top:4px;line-height:1.6;">
            I = U / (R_L + R_p) = 6 / 20 = 0.30 A<br/>
            P_L = I² · R_L = 0.09 × 8 = 0.72 W
          </div>
        </div>
        <div class="btn-primary" style="width:100%;">随机生成一道中考电路故障题</div>
      </aside>
    </div>
  </div>`;
}

// ============================================================================
// VIEW 07 — 化学自由沙盒实验台（Phase 3 预览：宏微符三重表征 + 安全拦截）
// ============================================================================
function renderView07() {
  return `
  <div class="app-frame theme-chem">
    ${renderTopBar({ subject: "化学(沪教版)", chapter: "九年级下 · 酸碱盐", section: "自由沙盒实验台 · 中和反应", activeTab: 1, progressText: "掌握度 82%", progressClass: "chem", theme: "chem" })}

    <div class="sub-toolbar">
      <div class="toolbar-group">
        <div class="seg-mini">
          <div class="seg-mini-item">引导探究台 (同步门禁)</div>
          <div class="seg-mini-item active chem">⚗ 自由沙盒台 (试剂库 + 宏微符联动)</div>
        </div>
        <span class="badge badge-violet">Phase 3 预览</span>
      </div>
      <div class="toolbar-group">
        <span class="fs-11.5 c-mut">SubstanceRegistry (60 物质) · ReactionMatcher (32 反应)</span>
        <div class="tool-btn">清空烧杯</div>
      </div>
    </div>

    <div class="workspace">
      <!-- Left Reagent Rack -->
      <aside class="sidebar" style="width:228px;gap:8px;">
        <div class="fs-12.5 fw-b c-violet">试剂架（点击滴加）</div>
        ${[
          ["稀盐酸", "HCl", "#38E2FF"],
          ["氢氧化钠", "NaOH", "#B26BFF"],
          ["硫酸铜溶液", "CuSO₄", "#438BFF"],
          ["锌粒 (固体)", "Zn", "#A5C0D6"],
          ["酚酞指示剂", "指示剂", "#FF7AC3"],
          ["浓硫酸 (高危)", "H₂SO₄", "#FF6B6B"]
        ].map(([name, f, col]) => `
          <div class="card" style="padding:9px 11px;display:flex;align-items:center;justify-content:space-between;background:#10172D;border-color:${name.includes("高危")?"rgba(255,107,107,0.5)":"#2A2D4F"};">
            <div class="row" style="gap:8px;">
              <span style="width:10px;height:18px;border-radius:3px;background:${col};display:inline-block;opacity:0.9;"></span>
              <div>
                <div class="fs-12 fw-b" style="color:#F0EDFF;">${name}</div>
                <div class="mono fs-10.5 c-mut">${f}</div>
              </div>
            </div>
            <span class="fs-11 c-sec">+ 滴加</span>
          </div>
        `).join("")}

        <div style="height:1px;background:#26294A;margin:4px 0;"></div>
        <div class="row-between card" style="padding:9px 11px;">
          <span class="fs-12 fw-b">🔥 酒精灯加热</span>
          <span class="badge badge-amber" style="font-size:10px;">关</span>
        </div>
        <div style="flex:1;"></div>
        <div class="card" style="padding:10px;background:#181028;border-color:rgba(178,107,255,0.45);">
          <div class="fs-11 c-violet fw-b">安全科普保护已开启</div>
          <div class="fs-11 c-sec" style="margin-top:3px;">误操作（如向浓硫酸倒水）将弹出原理科普而非崩溃拦截。</div>
        </div>
      </aside>

      <!-- Center 2.5D Lab + Safety Toast + MicroLens + SymbolicBar -->
      <main class="center-stage">
        <div class="canvas-frame chem">
          <!-- Safety Science Warning Toast -->
          <div style="position:absolute;top:14px;left:50%;transform:translateX(-50%);background:rgba(58,22,26,0.94);border:1px solid rgba(255,107,107,0.78);border-radius:12px;padding:8px 16px;display:flex;align-items:center;gap:10px;box-shadow:0 8px 28px rgba(255,80,80,0.22);z-index:8;white-space:nowrap;">
            <span class="fs-13 fw-b c-coral">⚠ 安全科普拦截：浓硫酸稀释切勿将水倒入酸中！</span>
            <span class="badge badge-coral" style="font-size:10.5px;">点击查看暴沸放热原理</span>
          </div>

          <svg viewBox="0 0 880 620" width="100%" height="100%" style="display:block;">
            <defs>
              <linearGradient id="liqGrad" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stop-color="#FF78C4" stop-opacity="0.72"/>
                <stop offset="55%" stop-color="#E27BE8" stop-opacity="0.48"/>
                <stop offset="100%" stop-color="#7FD7F2" stop-opacity="0.34"/>
              </linearGradient>
              <filter id="glow07"><feGaussianBlur stdDeviation="5" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
              <radialGradient id="lensBg" cx="45%" cy="40%" r="58%">
                <stop offset="0%" stop-color="#281F4A"/>
                <stop offset="100%" stop-color="#0C1328"/>
              </radialGradient>
            </defs>

            <!-- Lab bench shelf -->
            <rect x="60" y="510" width="760" height="14" rx="7" fill="#1B213A" stroke="#363B63"/>

            <!-- Burette above beaker -->
            <g transform="translate(275,78)">
              <rect x="-12" y="0" width="24" height="175" rx="4" fill="rgba(160,220,255,0.12)" stroke="#8AD7F5" stroke-width="2"/>
              <rect x="-8" y="38" width="16" height="118" fill="rgba(56,226,255,0.35)"/>
              <polygon points="-10,175 10,175 2,210 -2,210" fill="rgba(160,220,255,0.18)" stroke="#8AD7F5" stroke-width="1.8"/>
              <text x="26" y="88" fill="#82E8FF" font-size="12.5" font-weight="700">稀盐酸 HCl</text>
              <text x="26" y="106" fill="#78A0C0" font-size="11">已滴加 16.5 mL</text>
              <!-- Falling drop -->
              <circle cx="0" cy="236" r="5" fill="#52E5FF" filter="url(#glow07)"/>
              <circle cx="0" cy="264" r="3.5" fill="#52E5FF" opacity="0.7"/>
            </g>

            <!-- 2.5D Beaker with pink->clear neutralization liquid -->
            <g transform="translate(275,410)">
              <path d="M -98 -105 L -98 82 Q -98 100 -80 100 L 80 100 Q 98 100 98 82 L 98 -105" fill="rgba(170,210,255,0.08)" stroke="#A5D8F3" stroke-width="3"/>
              <path d="M -95 -28 L -95 82 Q -95 97 -80 97 L 80 97 Q 95 97 95 82 L 95 -28 Z" fill="url(#liqGrad)"/>
              <ellipse cx="0" cy="-28" rx="95" ry="11" fill="rgba(255,148,214,0.45)" stroke="#FF9FD8" stroke-width="1.5"/>
              <!-- Graduations -->
              ${[-10,20,50,80].map(y => `<line x1="-90" y1="${y}" x2="-74" y2="${y}" stroke="rgba(200,235,255,0.45)" stroke-width="1.5"/>`).join("")}
              <!-- Micro bubbles -->
              <circle cx="-30" cy="40" r="4" fill="rgba(255,255,255,0.45)"/>
              <circle cx="24" cy="18" r="3" fill="rgba(255,255,255,0.5)"/>
              <circle cx="5" cy="60" r="5" fill="rgba(255,255,255,0.35)"/>
              <text x="0" y="130" text-anchor="middle" fill="#DDF0FF" font-size="13" font-weight="700">宏观表征：浅粉红色逐渐变浅（接近中性）</text>
            </g>

            <!-- Connector line from beaker to MicroLens -->
            <line x1="362" y1="420" x2="495" y2="295" stroke="#B26BFF" stroke-width="2" stroke-dasharray="6 5"/>
            <circle cx="362" cy="420" r="14" fill="none" stroke="#B26BFF" stroke-width="2"/>

            <!-- Floating Circular MicroLens -->
            <g transform="translate(625,275)">
              <circle cx="0" cy="0" r="138" fill="url(#lensBg)" stroke="#B26BFF" stroke-width="3.5" filter="url(#glow07)"/>
              <circle cx="0" cy="0" r="129" fill="none" stroke="rgba(43,224,184,0.35)" stroke-width="1.5" stroke-dasharray="8 6"/>
              <text x="0" y="-150" text-anchor="middle" fill="#DDB8FF" font-size="13" font-weight="800">微观粒子放大镜 (MicroLens)</text>

              <!-- Glowing ions with spacious zero-overlap positions -->
              ${[
                [-62,-48,"H⁺","#38E2FF",20],
                [12,-54,"OH⁻","#FF7AC3",22],
                [72,-12,"Na⁺","#FFB84D",20],
                [-66,28,"Cl⁻","#2BE0B8",21],
                [6,16,"H₂O","#A5D8F3",23],
                [56,60,"H₂O","#A5D8F3",21]
              ].map(([x,y,lbl,col,r]) => `
                <circle cx="${x}" cy="${y}" r="${r}" fill="rgba(255,255,255,0.06)" stroke="${col}" stroke-width="2.4"/>
                <text x="${x}" y="${y+5}" text-anchor="middle" fill="${col}" font-size="12.5" font-weight="800" font-family="Consolas">${lbl}</text>
              `).join("")}
              <!-- Collision spark cleanly between H⁺ and OH⁻ -->
              <path d="M -34 -50 L -25 -54 L -28 -44" fill="none" stroke="#FFE69A" stroke-width="2"/>
              <text x="0" y="102" text-anchor="middle" fill="#7BF5D8" font-size="11.5" font-weight="700">实质：H⁺ + OH⁻ → H₂O</text>
            </g>
          </svg>
        </div>

        <!-- Bottom Glowing SymbolicBar -->
        <div class="card" style="background:linear-gradient(90deg,rgba(45,26,76,0.92),rgba(18,58,64,0.92));border-color:rgba(178,107,255,0.62);padding:12px 18px;display:flex;align-items:center;justify-content:space-between;">
          <div class="row" style="gap:14px;">
            <span class="badge badge-violet">符号表征栏</span>
            <span class="mono fs-18 fw-b" style="color:#F6EEFF;letter-spacing:0.6px;">HCl + NaOH  =  NaCl + H₂O</span>
          </div>
          <span class="badge badge-mint">${ICONS.check} 自动配平 · 放热反应</span>
        </div>
      </main>

      <!-- Right Live pH Curve & Telemetry -->
      <aside class="right-pane" style="width:342px;">
        <div class="section-title">
          <span>实时 pH 与温度遥测</span>
          <span class="badge badge-mint">C++ 化学核</span>
        </div>
        <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;">
          <div class="card" style="padding:10px 12px;">
            <div class="fs-11 c-mut">当前溶液 pH</div>
            <div class="mono fs-18 fw-b c-violet">8.4</div>
          </div>
          <div class="card" style="padding:10px 12px;">
            <div class="fs-11 c-mut">溶液温度 T</div>
            <div class="mono fs-18 fw-b c-amber">27.6 °C</div>
          </div>
        </div>

        <!-- pH Curve SVG -->
        <div class="card" style="padding:12px;">
          <div class="row-between fs-12 fw-b c-sec" style="margin-bottom:6px;">
            <span>中和滴定曲线 (pH – V)</span>
            <span class="fs-11 c-mint mono">等当点 20mL</span>
          </div>
          <svg viewBox="0 0 300 175" width="100%" height="165">
            <line x1="36" y1="148" x2="286" y2="148" stroke="#364C6D" stroke-width="1.5"/>
            <line x1="36" y1="14" x2="36" y2="148" stroke="#364C6D" stroke-width="1.5"/>
            <line x1="36" y1="81" x2="286" y2="81" stroke="rgba(43,224,184,0.45)" stroke-dasharray="5 4"/>
            <text x="30" y="24" text-anchor="end" fill="#829DB8" font-size="10">14</text>
            <text x="30" y="85" text-anchor="end" fill="#68F0CE" font-size="10">7</text>
            <text x="30" y="148" text-anchor="end" fill="#829DB8" font-size="10">0</text>
            <path d="M 40 28 C 110 30, 142 36, 154 81 C 166 126, 198 134, 282 138" fill="none" stroke="#B26BFF" stroke-width="3"/>
            <circle cx="144" cy="65" r="6" fill="#38E2FF" stroke="#FFF" stroke-width="2"/>
            <text x="155" y="60" fill="#8CEBFF" font-size="10.5" font-weight="700">当前 16.5mL</text>
            <circle cx="154" cy="81" r="4.5" fill="#2BE0B8"/>
            <text x="160" y="165" text-anchor="middle" fill="#7D98B5" font-size="10">滴加稀盐酸体积 V (mL)</text>
          </svg>
        </div>

        <div class="card" style="padding:12px;border-color:rgba(178,107,255,0.48);">
          <div class="fs-12.5 fw-b c-violet" style="margin-bottom:5px;">${ICONS.spark} AI 启发追问</div>
          <div class="fs-12" style="color:#F1ECFF;line-height:1.6;">
            当酚酞刚好变成无色时，溶液一定是中性（pH=7）吗？如果再多滴 2 滴稀盐酸，微观放大镜里<b>哪一种离子</b>会明显增多？
          </div>
          <div class="row" style="gap:6px;margin-top:8px;">
            <div class="tool-btn" style="font-size:11px;padding:4px 9px;">Na⁺ 增多</div>
            <div class="tool-btn active" style="font-size:11px;padding:4px 9px;">H⁺ 增多</div>
            <div class="tool-btn" style="font-size:11px;padding:4px 9px;">OH⁻ 增多</div>
          </div>
        </div>
        <div style="flex:1;"></div>
        <div class="btn-primary" style="width:100%;background:linear-gradient(135deg,#B26BFF,#2BE0B8);color:#090F1E;">生成江苏中考化学探究题</div>
      </aside>
    </div>
  </div>`;
}

// ============================================================================
// VIEW 08 — 全局设置与高拍仪直拍裁剪弹窗（三层 AI 路由 + SQLite 本地档案）
// ============================================================================
function renderView08() {
  return `
  <div class="app-frame">
    <!-- Dimmed Studio Background behind modal -->
    <div style="position:absolute;inset:0;opacity:0.26;filter:blur(4px);pointer-events:none;">
      ${renderTopBar({ subject: "数学(苏科版)", chapter: "八年级下", section: "一次函数图像与性质", activeTab: 2, progressText: "掌握度 68%" })}
      <div style="display:flex;height:844px;">
        <div style="width:260px;background:#0B1927;"></div>
        <div style="flex:1;background:#07131E;"></div>
      </div>
    </div>
    <div style="position:absolute;inset:0;background:rgba(4,12,20,0.72);backdrop-filter:blur(8px);display:flex;align-items:center;justify-content:center;padding:24px;">
      <!-- Centered Modal 1220x772 -->
      <div style="width:1220px;height:772px;background:linear-gradient(180deg,#0D1E2E 0%,#091624 100%);border:1px solid #2C567A;border-radius:16px;box-shadow:0 30px 90px rgba(0,0,0,0.82),0 0 0 1px rgba(56,226,255,0.12);display:flex;flex-direction:column;overflow:hidden;">
        <!-- Modal Header -->
        <div class="row-between" style="height:60px;padding:0 22px;border-bottom:1px solid #1E3A54;background:#0A1826;">
          <div class="row" style="gap:10px;">
            <span class="badge badge-cyan" style="padding:5px 9px;">${ICONS.gear} 系统设置</span>
            <span class="fs-16 fw-b" style="color:#F2FCFF;">三层 AI 模型路由 · 多模态采集与本地 SQLite 档案</span>
          </div>
          <div class="row" style="gap:10px;">
            <span class="badge badge-mint">${ICONS.shield} 零云端后台 · 密钥仅存本机</span>
            <div class="top-icon-btn" style="padding:5px 12px;">✕ 关闭</div>
          </div>
        </div>

        <!-- Modal Body -->
        <div style="flex:1;display:flex;min-height:0;">
          <!-- Left Settings Nav -->
          <aside class="sidebar" style="width:210px;padding:16px 12px;gap:8px;">
            <div class="nav-item active">AI 模型路由</div>
            <div class="nav-item">摄像头与高拍仪</div>
            <div class="nav-item">语音与手写草稿</div>
            <div class="nav-item">SQLite 本地档案</div>
            <div class="nav-item">快捷键与外观</div>
            <div style="flex:1;"></div>
            <div class="card card-mint" style="padding:10px 11px;">
              <div class="fs-11 fw-b c-mint">本地档案状态</div>
              <div class="mono fs-10.5" style="color:#D8F7F0;margin-top:4px;line-height:1.5;">
                enjoyclass_v2.db<br/>WAL 模式已启用<br/>已迁移 7 份旧档案
              </div>
            </div>
          </aside>

          <!-- Right Two-Column Detail Pane -->
          <div style="flex:1;display:grid;grid-template-columns:1.35fr 0.95fr;gap:16px;padding:18px 20px;min-height:0;">
            <!-- Column 1: 3-Tier AI Routing -->
            <div class="col" style="gap:12px;">
              <!-- L1 -->
              <div class="card card-mint" style="padding:12px 14px;">
                <div class="row-between">
                  <div class="row" style="gap:8px;">
                    <span class="badge badge-mint">L1 本地内核</span>
                    <span class="fs-13 fw-b" style="color:#EFFCF8;">C++ 确定性规则与真值护栏</span>
                  </div>
                  <span class="fs-11.5 c-mint fw-b">● 内置就绪 · 离线可用 · ¥0</span>
                </div>
                <div class="fs-11.5 c-sec" style="margin-top:5px;">承接同步实验/动态画板校验、高频提示与断网兜底，响应 &lt; 20 ms。</div>
              </div>

              <!-- L2a -->
              <div class="card" style="padding:13px 14px;border-color:#265278;">
                <div class="row-between" style="margin-bottom:8px;">
                  <div class="row" style="gap:8px;">
                    <span class="badge badge-blue">L2a 快速模型</span>
                    <span class="fs-13 fw-b">日常预习 · 轻提示 · 语音转写</span>
                  </div>
                  <div class="btn-ghost" style="padding:4px 10px;font-size:11px;border-color:rgba(43,224,184,0.55);color:#75F5D5;">测试连通性 ✓</div>
                </div>
                <div style="display:grid;grid-template-columns:1.4fr 1fr;gap:8px;font-size:11.5px;">
                  <div><div class="c-mut fs-10.5" style="margin-bottom:3px;">API Base URL (OpenAI 兼容)</div><div style="background:#081522;border:1px solid #244766;border-radius:7px;padding:6px 10px;" class="mono c-sec">https://api.deepseek.com/v1</div></div>
                  <div><div class="c-mut fs-10.5" style="margin-bottom:3px;">模型名称</div><div style="background:#081522;border:1px solid #244766;border-radius:7px;padding:6px 10px;" class="mono c-cyan">deepseek-chat</div></div>
                </div>
                <div style="margin-top:7px;"><div class="c-mut fs-10.5" style="margin-bottom:3px;">API Key（本机加密存储）</div><div style="background:#081522;border:1px solid #244766;border-radius:7px;padding:6px 10px;" class="mono c-mut">sk-••••••••••••••••••••••••a8f2</div></div>
              </div>

              <!-- L2b -->
              <div class="card card-selected" style="padding:13px 14px;">
                <div class="row-between" style="margin-bottom:8px;">
                  <div class="row" style="gap:8px;">
                    <span class="badge badge-violet">L2b 强推理 / 视觉 VLM</span>
                    <span class="fs-13 fw-b">拍照识图 · 动态DSL · 压轴拆解</span>
                  </div>
                  <div class="seg-mini">
                    <div class="seg-mini-item active" style="padding:3px 8px;font-size:10.5px;">OpenAI 兼容</div>
                    <div class="seg-mini-item" style="padding:3px 8px;font-size:10.5px;">Gemini 原生</div>
                  </div>
                </div>
                <div style="display:grid;grid-template-columns:1.4fr 1fr;gap:8px;font-size:11.5px;">
                  <div><div class="c-mut fs-10.5" style="margin-bottom:3px;">Endpoint</div><div style="background:#081522;border:1px solid #2F6088;border-radius:7px;padding:6px 10px;" class="mono c-sec">https://dashscope.aliyuncs.com/...</div></div>
                  <div><div class="c-mut fs-10.5" style="margin-bottom:3px;">视觉模型</div><div style="background:#081522;border:1px solid #2F6088;border-radius:7px;padding:6px 10px;" class="mono c-violet">qwen-vl-max</div></div>
                </div>
                <!-- Monthly Usage Mini Chart -->
                <div class="row-between" style="margin-top:10px;padding:8px 10px;background:#081624;border-radius:8px;border:1px solid #1E3B57;">
                  <div>
                    <div class="fs-11 c-mut">本月用量统计</div>
                    <div class="fs-13 fw-b" style="color:#F0FAFF;">调用 <span class="c-cyan mono">42</span> 次 · 预计费用 <span class="c-amber mono">¥1.80</span></div>
                  </div>
                  <svg viewBox="0 0 120 34" width="120" height="34">
                    ${[8,14,10,22,18,28,20,16].map((h,i) => `<rect x="${i*14+4}" y="${32-h}" width="9" height="${h}" rx="2" fill="${i===5?"#38E2FF":"#265878"}"/>`).join("")}
                  </svg>
                </div>
              </div>

              <!-- Default Mode Toggle -->
              <div class="card row-between" style="padding:11px 14px;">
                <div>
                  <div class="fs-12.5 fw-b">默认课后解惑辅导模式</div>
                  <div class="fs-11 c-mut">仍可在解惑页面顶部随时一键切换</div>
                </div>
                <div class="seg-mini">
                  <div class="seg-mini-item active">启发教练模式</div>
                  <div class="seg-mini-item">考前速通模式</div>
                </div>
              </div>
            </div>

            <!-- Column 2: Inset Document Camera / Live Crop Preview -->
            <div class="card" style="display:flex;flex-direction:column;gap:10px;padding:14px;background:#091724;">
              <div class="row-between">
                <span class="fs-13 fw-b c-cyan">${ICONS.cam} 高拍仪 / 摄像头直拍预览</span>
                <span class="badge badge-mint" style="font-size:10px;">USB-DocCam 就绪</span>
              </div>

              <!-- Live Paper Crop Area -->
              <div style="flex:1;position:relative;border-radius:10px;overflow:hidden;border:1px solid #2A4E6E;background:#1A232D;display:flex;align-items:center;justify-content:center;padding:18px;">
                <!-- Simulated worksheet photo -->
                <div style="width:100%;height:100%;background:linear-gradient(155deg,#FAFBFD 0%,#E8EEF5 100%);border-radius:6px;padding:18px 16px;color:#1A2734;position:relative;box-shadow:0 8px 24px rgba(0,0,0,0.45);">
                  <div style="font-size:10px;color:#5D7489;margin-bottom:6px;font-weight:700;">2026 江苏省苏州市初二期末数学压轴 · 拍摄画面</div>
                  <div style="font-size:12.5px;line-height:1.65;font-weight:600;">
                    24.（10分）如图，在平面直角坐标系中，一次函数 y = kx + b 的图像经过点 A(0, 4) 与 B(3, 0)...
                  </div>
                  <svg viewBox="0 0 260 155" width="100%" height="150" style="margin-top:8px;">
                    <!-- True 3:4 aspect ratio (unit = 22px): O(66, 122), A(0,4)=(66,34), B(3,0)=(132,122) -->
                    <line x1="22" y1="122" x2="245" y2="122" stroke="#223040" stroke-width="1.6"/>
                    <line x1="66" y1="142" x2="66" y2="10" stroke="#223040" stroke-width="1.6"/>
                    <line x1="48" y1="10" x2="152" y2="148" stroke="#182430" stroke-width="2.2"/>
                    <circle cx="66" cy="34" r="3.8" fill="#0B5F7A"/>
                    <text x="76" y="34" font-size="11" fill="#182430" font-weight="700">A(0,4)</text>
                    <circle cx="132" cy="122" r="3.8" fill="#0B5F7A"/>
                    <text x="144" y="114" font-size="11" fill="#182430" font-weight="700">B(3,0)</text>
                    <text x="53" y="136" font-size="10.5" fill="#4B6278">O</text>
                  </svg>

                  <!-- Cyan crop frame & handles -->
                  <div style="position:absolute;inset:12px;border:2px solid #38E2FF;border-radius:4px;box-shadow:0 0 0 9999px rgba(7,19,30,0.30),0 0 12px rgba(56,226,255,0.45);">
                    <div style="position:absolute;top:-5px;left:-5px;width:12px;height:12px;background:#38E2FF;border-radius:2px;"></div>
                    <div style="position:absolute;top:-5px;right:-5px;width:12px;height:12px;background:#38E2FF;border-radius:2px;"></div>
                    <div style="position:absolute;bottom:-5px;left:-5px;width:12px;height:12px;background:#38E2FF;border-radius:2px;"></div>
                    <div style="position:absolute;bottom:-5px;right:-5px;width:12px;height:12px;background:#38E2FF;border-radius:2px;"></div>
                  </div>
                </div>
              </div>

              <div class="row" style="gap:6px;">
                <div class="tool-btn" style="flex:1;justify-content:center;font-size:11.5px;">↻ 旋转 90°</div>
                <div class="tool-btn active" style="flex:1.4;justify-content:center;font-size:11.5px;">纸面去阴影增强：开</div>
              </div>
              <div class="btn-primary" style="width:100%;">确认裁剪并送入 L2b 识图</div>
            </div>
          </div>
        </div>

        <!-- Modal Footer -->
        <div class="row-between" style="height:56px;padding:0 22px;border-top:1px solid #1E3A54;background:#0A1826;">
          <span class="fs-11.5 c-mut">配置写入 SQLite app_settings 表，重启自动生效 · 仅当前用户本机可读写</span>
          <div class="row" style="gap:10px;">
            <div class="btn-ghost">取消</div>
            <div class="btn-primary">保存全部设置</div>
          </div>
        </div>
      </div>
    </div>
  </div>`;
}
