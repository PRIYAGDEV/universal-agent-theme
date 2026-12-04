window.__AGY_LAZY_BOOT__ = function(ctx, forceReplay = false) {
  const {
    BOOT_ASSETS,
    getState,
    resolveMediaUrl,
    sanitizeCssUrl,
    cdpReadAsset,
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

    const activePreset = String(st.themeName || 'Red Autumn Ronin');
    const bootStyleMode = String(st.bootStyle || 'glass');
    const customIntroUrl = st.bootCustomMedia ? resolveMediaUrl(st.bootCustomMedia) : '';
    const isCustomVideo = Boolean(customIntroUrl && /\.(mp4|webm|mov|m4v)(\?|$)/i.test(customIntroUrl));
    const posterUrl = sanitizeCssUrl(resolveMediaUrl(BOOT_ASSETS.starfieldBg || 'assets/red-autumn-ronin-poster.webp'));

    const bootStyle = document.createElement('style');
    bootStyle.id = 'agy-boot-styles';
    bootStyle.textContent = `
      #agy-boot-overlay {
        position: fixed;
        inset: 0;
        z-index: 2147483000;
        background: #070506;
        display: flex;
        align-items: center;
        justify-content: center;
        font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Inter, sans-serif;
        color: #f8fafc;
        overflow: hidden;
        opacity: 1;
        transition: opacity 0.55s cubic-bezier(0.22, 1, 0.36, 1), transform 0.55s cubic-bezier(0.22, 1, 0.36, 1);
        user-select: none;
      }
      #agy-boot-overlay.done {
        opacity: 0;
        transform: scale(1.025);
        pointer-events: none;
      }
      #agy-boot-overlay.done.instant { display: none; transition: none; transform: none; }

      .agy-boot-bg {
        position: absolute;
        inset: -24px;
        background: url("${posterUrl}") center center / cover no-repeat;
        filter: blur(22px) brightness(0.32) saturate(1.25);
        transform: scale(1.06);
        animation: agyBgDrift 2.6s cubic-bezier(0.22, 1, 0.36, 1) forwards;
        pointer-events: none;
      }
      @keyframes agyBgDrift {
        from { transform: scale(1.12); opacity: 0.2; }
        to { transform: scale(1.04); opacity: 1; }
      }

      .agy-boot-vignette {
        position: absolute;
        inset: 0;
        background: radial-gradient(circle at 50% 50%, rgba(18, 8, 10, 0.25) 0%, rgba(5, 4, 6, 0.88) 78%);
        pointer-events: none;
      }

      .agy-boot-card {
        position: relative;
        z-index: 2;
        display: flex;
        flex-direction: column;
        align-items: center;
        text-align: center;
        padding: 32px 48px;
        border-radius: 18px;
        background: rgba(12, 9, 11, 0.55);
        border: 1px solid rgba(255, 255, 255, 0.08);
        box-shadow: 0 24px 80px rgba(0, 0, 0, 0.65), inset 0 1px 0 rgba(255, 255, 255, 0.06);
        opacity: 0;
        transform: translateY(10px) scale(0.98);
        animation: agyCardIn 0.65s cubic-bezier(0.22, 1, 0.36, 1) 0.08s forwards;
      }
      @keyframes agyCardIn {
        to { opacity: 1; transform: translateY(0) scale(1); }
      }

      .agy-boot-brand {
        font-size: 11px;
        font-weight: 600;
        letter-spacing: 0.28em;
        text-transform: uppercase;
        color: rgba(252, 165, 165, 0.85);
        margin-bottom: 10px;
      }

      .agy-boot-title {
        font-size: 28px;
        font-weight: 600;
        letter-spacing: 0.06em;
        color: #ffffff;
        margin: 0;
        text-shadow: 0 2px 24px rgba(239, 68, 68, 0.35);
      }

      .agy-boot-line {
        width: 180px;
        height: 2px;
        margin-top: 18px;
        border-radius: 9999px;
        background: rgba(255, 255, 255, 0.1);
        overflow: hidden;
      }
      .agy-boot-line-fill {
        width: 0%;
        height: 100%;
        background: linear-gradient(90deg, #ef4444, #f59e0b);
        animation: agyLineFill 1.8s cubic-bezier(0.22, 1, 0.36, 1) 0.15s forwards;
      }
      @keyframes agyLineFill {
        to { width: 100%; }
      }

      .agy-boot-skip-pill {
        position: absolute;
        top: 20px;
        right: 24px;
        z-index: 3;
        background: rgba(255, 255, 255, 0.06);
        border: 1px solid rgba(255, 255, 255, 0.12);
        color: rgba(248, 250, 252, 0.65);
        padding: 5px 12px;
        border-radius: 9999px;
        font-size: 11px;
        letter-spacing: 0.08em;
        cursor: pointer;
        transition: background 0.15s ease, color 0.15s ease;
      }
      .agy-boot-skip-pill:hover {
        background: rgba(255, 255, 255, 0.14);
        color: #ffffff;
      }
      #agy-boot-overlay .agy-custom-intro-media {
        position: absolute;
        inset: 0;
        width: 100%;
        height: 100%;
        object-fit: cover;
        z-index: 1;
      }
      #agy-boot-overlay .agy-petals-canvas {
        position: absolute;
        inset: 0;
        width: 100%;
        height: 100%;
        pointer-events: none;
        z-index: 1;
      }
    `;
    document.head.appendChild(bootStyle);

    const overlay = document.createElement('div');
    overlay.id = 'agy-boot-overlay';
    if (bootStyleMode === 'custom' && customIntroUrl) {
      const mediaTag = isCustomVideo
        ? `<video class="agy-custom-intro-media" src="${customIntroUrl}" autoplay muted playsinline></video>`
        : `<img class="agy-custom-intro-media" src="${customIntroUrl}" alt="Opening Animation" />`;
      overlay.innerHTML = `
        ${mediaTag}
        <button class="agy-boot-skip-pill" id="agy-boot-skip" type="button">Skip</button>
      `;
    } else if (bootStyleMode === 'minimal') {
      overlay.innerHTML = `
        <div class="agy-boot-bg"></div>
        <div class="agy-boot-vignette"></div>
        <button class="agy-boot-skip-pill" id="agy-boot-skip" type="button">Skip</button>
      `;
    } else {
      overlay.innerHTML = `
        <div class="agy-boot-bg"></div>
        <div class="agy-boot-vignette"></div>
        ${bootStyleMode === 'petals' ? '<canvas class="agy-petals-canvas" id="agy-petals-canvas"></canvas>' : ''}
        <button class="agy-boot-skip-pill" id="agy-boot-skip" type="button">Skip</button>
        <div class="agy-boot-card">
          <div class="agy-boot-brand">Universal Agent Theme</div>
          <h1 class="agy-boot-title" id="agy-boot-title"></h1>
          <div class="agy-boot-line"><div class="agy-boot-line-fill"></div></div>
        </div>
      `;
    }
    document.body.appendChild(overlay);

    const petalsCanvas = overlay.querySelector('#agy-petals-canvas');
    let petalsRaf = null;
    if (petalsCanvas) {
      const c2d = petalsCanvas.getContext('2d');
      petalsCanvas.width = window.innerWidth;
      petalsCanvas.height = window.innerHeight;
      const pts = Array.from({ length: 34 }, () => ({
        x: Math.random() * petalsCanvas.width,
        y: Math.random() * petalsCanvas.height,
        vx: -0.5 - Math.random() * 0.9,
        vy: 0.6 + Math.random() * 1.1,
        r: 2.5 + Math.random() * 4,
        rot: Math.random() * Math.PI * 2,
        vr: (Math.random() - 0.5) * 0.04,
        c: Math.random() > 0.25 ? 'rgba(239,68,68,0.68)' : 'rgba(251,191,36,0.58)',
      }));
      const drawPetals = () => {
        if (!overlay.isConnected || overlay.classList.contains('done')) return;
        c2d.clearRect(0, 0, petalsCanvas.width, petalsCanvas.height);
        for (const p of pts) {
          p.x += p.vx; p.y += p.vy; p.rot += p.vr;
          if (p.y > petalsCanvas.height + 16 || p.x < -16) {
            p.x = Math.random() * petalsCanvas.width + 100; p.y = -12;
          }
          c2d.save();
          c2d.translate(p.x, p.y);
          c2d.rotate(p.rot);
          c2d.fillStyle = p.c;
          c2d.beginPath();
          c2d.ellipse(0, 0, p.r, p.r * 0.45, 0, 0, Math.PI * 2);
          c2d.fill();
          c2d.restore();
        }
        petalsRaf = requestAnimationFrame(drawPetals);
      };
      petalsRaf = requestAnimationFrame(drawPetals);
    }

    const titleEl = overlay.querySelector('#agy-boot-title');
    if (titleEl) titleEl.textContent = activePreset;
    const skipBtn = overlay.querySelector('#agy-boot-skip');

    // Warm cinematic chord (soft low-passed sine pad — no robotic TTS)
    function playWarmChord() {
      try {
        const AC = window.AudioContext || window.webkitAudioContext;
        if (!AC) return;
        const ac = new AC();
        if (ac.state === 'suspended') ac.resume().catch(() => {});
        const filter = ac.createBiquadFilter();
        filter.type = 'lowpass';
        filter.frequency.setValueAtTime(680, ac.currentTime);
        filter.connect(ac.destination);

        const freqs = [146.83, 220.00, 261.63, 329.63]; // D3, A3, C4, E4 (Dm9)
        freqs.forEach((f, idx) => {
          const osc = ac.createOscillator();
          const gain = ac.createGain();
          osc.type = 'sine';
          osc.frequency.setValueAtTime(f, ac.currentTime);
          const start = ac.currentTime + idx * 0.05;
          gain.gain.setValueAtTime(0.0001, start);
          gain.gain.linearRampToValueAtTime(0.025, start + 0.25);
          gain.gain.exponentialRampToValueAtTime(0.0001, start + 1.8);
          osc.connect(gain);
          gain.connect(filter);
          osc.start(start);
          osc.stop(start + 1.9);
        });
      } catch (e) {}
    }

    function finishBoot(instant = false) {
      clearBootTimers();
      if (petalsRaf) cancelAnimationFrame(petalsRaf);
      window.__AGY_BOOT_FINISHED__ = true;
      window.removeEventListener('keydown', onKey);
      stopBootAudio();
      if (instant) {
        overlay.classList.add('done', 'instant');
        scheduleRevealWhenReady(false);
        return;
      }
      overlay.classList.add('done');
      scheduleRevealWhenReady(false);
      window.__AGY_BOOT_TIMERS__.push(setTimeout(() => {
        overlay.style.display = 'none';
      }, 560));
    }

    function onKey(e) {
      if (e.key === 'Enter' || e.key === ' ' || e.key === 'Escape') {
        e.preventDefault();
        finishBoot(true);
      }
    }
    window.addEventListener('keydown', onKey);
    if (skipBtn) skipBtn.addEventListener('click', () => finishBoot(true));

    window.__AGY_BOOT_PLAYED__ = true;
    const customBootAudio = st.bootAudioUrl ? resolveMediaUrl(st.bootAudioUrl) : '';
    if (customBootAudio) {
      const startBootAudioSrc = (srcUrl) => {
        try {
          const a = new Audio(srcUrl);
          a.volume = Math.max(0, Math.min(1, (Number(st.bgAudioVol ?? 70) || 70) / 100));
          window.__AGY_BOOT_AUDIO__ = a;
          const bStart = Math.max(0, Number(st.bootAudioStart) || 0);
          const bEnd = Math.max(0, Number(st.bootAudioEnd) || 0);
          const runAudio = () => {
            if (bStart > 0) {
              const seek = () => { try { a.currentTime = bStart; } catch (e) {} };
              if (a.readyState >= 1) seek();
              else a.addEventListener('loadedmetadata', seek, { once: true });
            }
            if (bEnd > bStart) {
              a.addEventListener('timeupdate', () => {
                if (a.currentTime >= bEnd) { try { a.pause(); } catch (e) {} }
              });
            }
            a.play().catch(() => playWarmChord());
          };
          runAudio();
        } catch (e) {
          playWarmChord();
        }
      };
      const useCdpBoot = location.protocol !== 'http:' && location.protocol !== 'https:' && typeof cdpReadAsset === 'function' && /^https?:\/\/127\.0\.0\.1:\d+\//i.test(customBootAudio);
      if (useCdpBoot) {
        cdpReadAsset(customBootAudio).then((r) => startBootAudioSrc(r.blobUrl)).catch(() => playWarmChord());
      } else {
        startBootAudioSrc(customBootAudio);
      }
    } else {
      playWarmChord();
    }

    const durationMs = bootStyleMode === 'minimal' ? 1150 : (bootStyleMode === 'custom' && isCustomVideo ? 3600 : 2050);
    window.__AGY_BOOT_TIMERS__.push(setTimeout(() => {
      finishBoot(false);
    }, durationMs));
  }

  mountBootSequence(forceReplay);
};
