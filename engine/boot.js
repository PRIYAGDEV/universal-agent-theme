window.__AGY_LAZY_BOOT__ = function(ctx, forceReplay = false) {
  const {
    BOOT_ASSETS,
    getState,
    resolveMediaUrl,
    clearBootTimers,
    stopBootAudio,
    teardownBootOverlay,
    scheduleRevealWhenReady,
  } = ctx;

  function mountBootSequence(forceReplay = false) {
    const st = getState();
    if (!forceReplay && (!st.bootIntro || window.__AGY_BOOT_PLAYED__)) {
      return;
    }
    teardownBootOverlay();

    const voiceUrls = {
      1: resolveMediaUrl(BOOT_ASSETS.voice1 || 'assets/voice/boot_1.mp3'),
      2: resolveMediaUrl(BOOT_ASSETS.voice2 || 'assets/voice/boot_2.mp3'),
      3: resolveMediaUrl(BOOT_ASSETS.voice3 || 'assets/voice/boot_3.mp3'),
      4: resolveMediaUrl(BOOT_ASSETS.voice4 || 'assets/voice/boot_4.mp3'),
    };
    const activePreset = String(st.themeName || 'Red Autumn Ronin');

    const bootStyle = document.createElement('style');
    bootStyle.id = 'agy-boot-styles';
    bootStyle.textContent = `
      #agy-boot-overlay {
        position: fixed;
        inset: 0;
        z-index: 2147483000;
        background: radial-gradient(circle at 50% 45%, #1c090d 0%, #090507 62%, #030203 100%);
        display: flex;
        flex-direction: column;
        justify-content: space-between;
        padding: 24px 32px;
        font-family: ui-monospace, 'JetBrains Mono', 'Cascadia Mono', Consolas, monospace;
        color: #f8fafc;
        overflow: hidden;
        opacity: 1;
        transition: opacity 0.6s cubic-bezier(0.22, 1, 0.36, 1);
        user-select: none;
      }
      #agy-boot-overlay.done { opacity: 0; pointer-events: none; }
      #agy-boot-overlay.done.instant { display: none; transition: none; }

      #agy-boot-canvas {
        position: absolute;
        inset: 0;
        width: 100%;
        height: 100%;
        pointer-events: none;
        z-index: 1;
      }

      .agy-ronin-header, .agy-ronin-footer {
        position: relative;
        z-index: 3;
        display: flex;
        align-items: center;
        justify-content: space-between;
        font-size: 11px;
        letter-spacing: 0.18em;
        color: rgba(248, 250, 252, 0.65);
      }

      .agy-ronin-skip {
        background: rgba(239, 68, 68, 0.12);
        border: 1px solid rgba(239, 68, 68, 0.35);
        color: #fca5a5;
        padding: 5px 12px;
        border-radius: 9999px;
        font-size: 11px;
        letter-spacing: 0.14em;
        cursor: pointer;
        transition: background 0.2s ease, transform 0.15s ease;
      }
      .agy-ronin-skip:hover {
        background: rgba(239, 68, 68, 0.28);
        transform: translateY(-1px);
      }

      .agy-ronin-center {
        position: relative;
        z-index: 3;
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        text-align: center;
        gap: 14px;
      }

      .agy-enso-wrap {
        position: relative;
        width: 168px;
        height: 168px;
        display: flex;
        align-items: center;
        justify-content: center;
      }
      .agy-enso-svg {
        position: absolute;
        inset: 0;
        width: 100%;
        height: 100%;
        transform: rotate(-110deg);
      }
      .agy-enso-ring {
        fill: none;
        stroke: url(#agyRoninGrad);
        stroke-width: 5.5;
        stroke-linecap: round;
        stroke-dasharray: 460;
        stroke-dashoffset: 460;
        animation: agyEnsoDraw 1.35s cubic-bezier(0.22, 1, 0.36, 1) forwards;
      }
      @keyframes agyEnsoDraw {
        to { stroke-dashoffset: 48; }
      }

      .agy-slash-line {
        position: absolute;
        width: 190px;
        height: 2px;
        background: linear-gradient(90deg, transparent, #ef4444, #fbbf24, transparent);
        transform: rotate(-24deg) scaleX(0);
        opacity: 0;
        animation: agySlash 0.75s cubic-bezier(0.16, 1, 0.3, 1) 0.35s forwards;
      }
      @keyframes agySlash {
        0% { transform: rotate(-24deg) scaleX(0); opacity: 0; }
        35% { opacity: 1; }
        100% { transform: rotate(-24deg) scaleX(1.1); opacity: 0.85; }
      }

      .agy-ronin-kicker {
        font-size: 11px;
        letter-spacing: 0.32em;
        color: #fca5a5;
        opacity: 0;
        transform: translateY(6px);
        animation: agyFadeUp 0.6s ease 0.25s forwards;
      }
      .agy-ronin-title {
        font-size: 26px;
        font-weight: 700;
        letter-spacing: 0.16em;
        color: #ffffff;
        text-shadow: 0 0 28px rgba(239, 68, 68, 0.45);
        opacity: 0;
        transform: translateY(8px);
        animation: agyFadeUp 0.65s ease 0.45s forwards;
      }
      .agy-ronin-preset {
        font-size: 12px;
        letter-spacing: 0.22em;
        color: #fbbf24;
        opacity: 0;
        transform: translateY(6px);
        animation: agyFadeUp 0.65s ease 0.7s forwards;
      }
      .agy-ronin-status {
        margin-top: 6px;
        font-size: 11px;
        letter-spacing: 0.2em;
        color: rgba(248, 250, 252, 0.6);
        min-height: 16px;
      }
      @keyframes agyFadeUp {
        to { opacity: 1; transform: translateY(0); }
      }

      .agy-ronin-bar-track {
        width: 220px;
        height: 2px;
        background: rgba(255, 255, 255, 0.1);
        border-radius: 9999px;
        overflow: hidden;
      }
      .agy-ronin-bar-fill {
        width: 0%;
        height: 100%;
        background: linear-gradient(90deg, #ef4444, #f59e0b);
        transition: width 0.55s cubic-bezier(0.22, 1, 0.36, 1);
      }
    `;
    document.head.appendChild(bootStyle);

    const overlay = document.createElement('div');
    overlay.id = 'agy-boot-overlay';
    overlay.innerHTML = `
      <canvas id="agy-boot-canvas"></canvas>
      <header class="agy-ronin-header">
        <span>UNIVERSAL AGENT THEME</span>
        <button class="agy-ronin-skip" id="agy-boot-skip" type="button">SKIP ▸</button>
      </header>
      <main class="agy-ronin-center">
        <div class="agy-enso-wrap">
          <svg class="agy-enso-svg" viewBox="0 0 180 180">
            <defs>
              <linearGradient id="agyRoninGrad" x1="0%" y1="0%" x2="100%" y2="100%">
                <stop offset="0%" stop-color="#ef4444" />
                <stop offset="55%" stop-color="#f97316" />
                <stop offset="100%" stop-color="#fbbf24" />
              </linearGradient>
            </defs>
            <circle class="agy-enso-ring" cx="90" cy="90" r="72" />
          </svg>
          <div class="agy-slash-line"></div>
        </div>
        <div class="agy-ronin-kicker">INITIALIZING VISUAL ENGINE</div>
        <div class="agy-ronin-title">RED AUTUMN RONIN</div>
        <div class="agy-ronin-preset" id="agy-boot-preset-label"></div>
        <div class="agy-ronin-status" id="agy-boot-status">LOADING MEDIA STREAM...</div>
      </main>
      <footer class="agy-ronin-footer">
        <span id="agy-boot-step">STAGE 01 / 03</span>
        <div class="agy-ronin-bar-track"><div class="agy-ronin-bar-fill" id="agy-boot-bar"></div></div>
        <span>PRESS ENTER / SPACE</span>
      </footer>
    `;
    document.body.appendChild(overlay);

    const presetEl = overlay.querySelector('#agy-boot-preset-label');
    if (presetEl) presetEl.textContent = `ACTIVE PRESET · ${activePreset.toUpperCase()}`;
    const statusEl = overlay.querySelector('#agy-boot-status');
    const stepEl = overlay.querySelector('#agy-boot-step');
    const barEl = overlay.querySelector('#agy-boot-bar');
    const skipBtn = overlay.querySelector('#agy-boot-skip');
    const canvas = overlay.querySelector('#agy-boot-canvas');

    // Procedural Japanese pentatonic chime (D minor pentatonic: D4, F4, A4, C5, E5)
    let audioCtx = null;
    function playPentatonicNote(freq, delaySec = 0, duration = 0.75, gainPeak = 0.045) {
      try {
        const AC = window.AudioContext || window.webkitAudioContext;
        if (!AC) return;
        if (!audioCtx) audioCtx = new AC();
        if (audioCtx.state === 'suspended') audioCtx.resume().catch(() => {});
        const now = audioCtx.currentTime + delaySec;
        const osc = audioCtx.createOscillator();
        const gain = audioCtx.createGain();
        osc.type = 'triangle';
        osc.frequency.setValueAtTime(freq, now);
        gain.gain.setValueAtTime(0.0001, now);
        gain.gain.exponentialRampToValueAtTime(gainPeak, now + 0.03);
        gain.gain.exponentialRampToValueAtTime(0.0001, now + duration);
        osc.connect(gain);
        gain.connect(audioCtx.destination);
        osc.start(now);
        osc.stop(now + duration + 0.05);
      } catch (e) {}
    }

    function playVoice(step) {
      stopBootAudio();
      const url = voiceUrls[step];
      if (!url) return;
      try {
        const a = new Audio(url);
        a.volume = 0.48;
        window.__AGY_BOOT_AUDIO__ = a;
        a.play().catch(() => {});
      } catch (e) {}
    }

    // Drifting crimson autumn leaves & ember sparks canvas
    let rafId = null;
    if (canvas) {
      const c2d = canvas.getContext('2d');
      const resize = () => {
        canvas.width = window.innerWidth;
        canvas.height = window.innerHeight;
      };
      resize();
      const particles = Array.from({ length: 42 }, () => ({
        x: Math.random() * canvas.width,
        y: Math.random() * canvas.height,
        vx: -0.6 - Math.random() * 1.1,
        vy: 0.7 + Math.random() * 1.3,
        size: 3 + Math.random() * 5,
        rot: Math.random() * Math.PI * 2,
        vrot: (Math.random() - 0.5) * 0.05,
        color: Math.random() > 0.25 ? 'rgba(239, 68, 68, 0.72)' : 'rgba(251, 191, 36, 0.65)',
      }));
      const draw = () => {
        if (!overlay.isConnected || overlay.classList.contains('done')) return;
        c2d.clearRect(0, 0, canvas.width, canvas.height);
        for (const p of particles) {
          p.x += p.vx;
          p.y += p.vy;
          p.rot += p.vrot;
          if (p.y > canvas.height + 20 || p.x < -20) {
            p.x = Math.random() * canvas.width + 120;
            p.y = -15;
          }
          c2d.save();
          c2d.translate(p.x, p.y);
          c2d.rotate(p.rot);
          c2d.fillStyle = p.color;
          c2d.beginPath();
          c2d.ellipse(0, 0, p.size, p.size * 0.45, 0, 0, Math.PI * 2);
          c2d.fill();
          c2d.restore();
        }
        rafId = requestAnimationFrame(draw);
      };
      rafId = requestAnimationFrame(draw);
    }

    function finishBoot(instant = false) {
      clearBootTimers();
      if (rafId) cancelAnimationFrame(rafId);
      window.__AGY_BOOT_FINISHED__ = true;
      window.removeEventListener('keydown', onKey);
      if (instant) {
        stopBootAudio();
        overlay.classList.add('done', 'instant');
        scheduleRevealWhenReady(false);
        return;
      }
      overlay.classList.add('done');
      scheduleRevealWhenReady(false);
      window.__AGY_BOOT_TIMERS__.push(setTimeout(() => {
        overlay.style.display = 'none';
      }, 620));
    }

    function onKey(e) {
      if (e.key === 'Enter' || e.key === ' ' || e.key === 'Escape') {
        e.preventDefault();
        finishBoot(true);
      }
    }
    window.addEventListener('keydown', onKey);
    if (skipBtn) skipBtn.addEventListener('click', () => finishBoot(true));

    // 3-beat cinematic sequence (~3.2s total)
    window.__AGY_BOOT_PLAYED__ = true;
    playPentatonicNote(293.66, 0.0, 0.9, 0.05);  // D4
    playPentatonicNote(440.00, 0.16, 0.9, 0.045); // A4
    playPentatonicNote(523.25, 0.34, 1.0, 0.04);  // C5
    if (barEl) barEl.style.width = '35%';
    playVoice(1);

    window.__AGY_BOOT_TIMERS__.push(setTimeout(() => {
      if (statusEl) statusEl.textContent = 'SYNCHRONIZING IDES, TERMINALS & WEB UI...';
      if (stepEl) stepEl.textContent = 'STAGE 02 / 03';
      if (barEl) barEl.style.width = '72%';
      playPentatonicNote(659.25, 0.0, 0.85, 0.04); // E5
      playVoice(2);
    }, 1150));

    window.__AGY_BOOT_TIMERS__.push(setTimeout(() => {
      if (statusEl) statusEl.textContent = 'WORKSPACE READY';
      if (stepEl) stepEl.textContent = 'STAGE 03 / 03';
      if (barEl) barEl.style.width = '100%';
      playPentatonicNote(587.33, 0.0, 1.0, 0.045); // D5
      playVoice(4);
    }, 2250));

    window.__AGY_BOOT_TIMERS__.push(setTimeout(() => {
      finishBoot(false);
    }, 3350));
  }

  mountBootSequence(forceReplay);
};
