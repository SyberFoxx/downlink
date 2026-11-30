/* Downlink — comportamiento de la landing.
   Todo es progresivo: sin este archivo la página se lee entera, la cola muestra
   un estado fijo y la instalación trae el comando de Debian ya puesto. */

(function () {
  "use strict";

  var root = document.documentElement;

  /* La traza de fondo y el resto de la página se avisan por estos dos ganchos:
     la cola pica cuando termina un trabajo y un cambio de tema repinta los
     colores de la traza. */
  var pulseFlow = null;
  var repaintFlow = null;

  /* ── temas ─────────────────────────────────────────────────────
     Los colores viven en styles.css (son los de `src/lib/themes.ts`); acá solo
     se cambia `data-theme` y se pinta la muestra de cada botón. */

  var KEY = "downlink-landing-theme";

  var CHIPS = {
    "downlink-dark": { canvas: "#030712", surface: "#111827", accent: "#7c3aed" },
    "downlink-light": { canvas: "#eef0f3", surface: "#ffffff", accent: "#7c3aed" },
    "catppuccin-mocha": { canvas: "#11111b", surface: "#1e1e2e", accent: "#cba6f7" },
    "catppuccin-latte": { canvas: "#e6e9ef", surface: "#ffffff", accent: "#8839ef" },
    nord: { canvas: "#2e3440", surface: "#3b4252", accent: "#88c0d0" },
    dracula: { canvas: "#1e1f29", surface: "#282a36", accent: "#bd93f9" },
    "gruvbox-dark": { canvas: "#1d2021", surface: "#282828", accent: "#d65d0e" },
    "tokyo-night": { canvas: "#16161e", surface: "#1f2335", accent: "#7aa2f7" },
    "rose-pine": { canvas: "#191724", surface: "#1f1d2e", accent: "#c4a7e7" },
    "solarized-light": { canvas: "#eee8d5", surface: "#fdf6e3", accent: "#268bd2" },
  };

  var swatches = Array.prototype.slice.call(
    document.querySelectorAll("[data-apply]"),
  );

  function paintChips() {
    swatches.forEach(function (btn) {
      var c = CHIPS[btn.getAttribute("data-apply")];
      if (!c) return;
      var dots = btn.querySelectorAll(".sw-chips i");
      if (dots.length < 3) return;
      dots[0].style.background = c.canvas;
      dots[1].style.background = c.surface;
      dots[2].style.background = c.accent;
    });
  }

  var themeColor = document.querySelector('meta[name="theme-color"]');

  function applyTheme(id, remember) {
    if (!CHIPS[id]) return;
    root.setAttribute("data-theme", id);
    /* La barra del navegador en móvil toma el color del tema elegido. */
    if (themeColor) themeColor.setAttribute("content", CHIPS[id].canvas);
    swatches.forEach(function (btn) {
      btn.setAttribute(
        "aria-pressed",
        btn.getAttribute("data-apply") === id ? "true" : "false",
      );
    });
    if (remember) {
      try {
        localStorage.setItem(KEY, id);
      } catch (e) {
        /* Sin almacenamiento el tema vale para esta visita. */
      }
    }
    if (repaintFlow) repaintFlow();
  }

  paintChips();

  var saved = null;
  try {
    saved = localStorage.getItem(KEY);
  } catch (e) {
    saved = null;
  }
  if (saved && CHIPS[saved]) applyTheme(saved, false);

  swatches.forEach(function (btn) {
    btn.addEventListener("click", function () {
      applyTheme(btn.getAttribute("data-apply"), true);
    });
  });

  /* ── la cola ───────────────────────────────────────────────────
     Reproduce lo que hace la app: avanza el trabajo activo, lo marca terminado
     y arranca el siguiente de la cola. Respeta `prefers-reduced-motion` (queda
     quieta) y no corre con la pestaña oculta. */

  var reduce =
    window.matchMedia &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  var ICON = {
    downloading:
      '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="3">' +
      '<circle class="spinner-track" cx="12" cy="12" r="10"></circle>' +
      '<path class="spinner-head" fill="currentColor" stroke="none" d="M4 12a8 8 0 0 1 8-8v3a5 5 0 0 0-5 5H4z"></path></svg>',
    done:
      '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2.5">' +
      '<path stroke-linecap="round" stroke-linejoin="round" d="m4.5 12.75 6 6 9-13.5"></path></svg>',
    queued:
      '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.75">' +
      '<circle cx="12" cy="12" r="9"></circle>' +
      '<path stroke-linecap="round" d="M12 7v5l3 2"></path></svg>',
    paused:
      '<svg viewBox="0 0 24 24" aria-hidden="true" fill="currentColor">' +
      '<rect x="6" y="5" width="4" height="14" rx="1"></rect>' +
      '<rect x="14" y="5" width="4" height="14" rx="1"></rect></svg>',
  };

  function formatBytes(bytes) {
    if (!bytes || bytes <= 0) return "--";
    var units = ["B", "KiB", "MiB", "GiB", "TiB"];
    var value = bytes;
    var i = 0;
    while (value >= 1024 && i < units.length - 1) {
      value /= 1024;
      i++;
    }
    return value.toFixed(i === 0 ? 0 : 1) + " " + units[i];
  }

  function formatEta(seconds) {
    if (seconds == null || seconds < 0 || !isFinite(seconds)) return "--:--";
    var total = Math.floor(seconds);
    var h = Math.floor(total / 3600);
    var m = Math.floor((total % 3600) / 60);
    var s = total % 60;
    if (h > 0) return h + "h " + m + "m";
    if (m > 0) return m + "m " + s + "s";
    return s + "s";
  }

  var rows = Array.prototype.slice.call(document.querySelectorAll(".row"));
  var counter = document.querySelector("[data-count]");

  var jobs = rows.map(function (row) {
    return {
      row: row,
      state: row.getAttribute("data-state"),
      total: Number(row.getAttribute("data-total") || 0),
      done: Number(row.getAttribute("data-done") || 0),
      speed: Number(row.getAttribute("data-speed") || 0),
      path: row.getAttribute("data-path") || "",
      start: {
        state: row.getAttribute("data-state"),
        done: Number(row.getAttribute("data-done") || 0),
      },
    };
  });

  function parts(job) {
    return {
      icon: job.row.querySelector(".row-icon"),
      meta: job.row.querySelector(".row-meta"),
      bar: job.row.querySelector(".row-bar"),
    };
  }

  function ensureBar(job) {
    var p = parts(job);
    if (p.bar) return p.bar.querySelector("span");
    var bar = document.createElement("div");
    bar.className = "row-bar";
    bar.setAttribute("aria-hidden", "true");
    var fill = document.createElement("span");
    fill.style.width = "0%";
    bar.appendChild(fill);
    job.row.appendChild(bar);
    return fill;
  }

  function dropBar(job) {
    var bar = job.row.querySelector(".row-bar");
    if (bar) bar.remove();
  }

  function setState(job, state) {
    job.state = state;
    job.row.setAttribute("data-state", state);
    var p = parts(job);
    if (p.icon && ICON[state]) p.icon.innerHTML = ICON[state];

    if (state === "downloading") {
      if (p.meta) p.meta.className = "row-meta";
      ensureBar(job);
    } else if (state === "done") {
      if (p.meta) {
        p.meta.className = "row-meta path";
        p.meta.textContent = job.path;
      }
      dropBar(job);
      if (pulseFlow) pulseFlow();
    } else if (state === "queued") {
      if (p.meta) {
        p.meta.className = "row-meta";
        p.meta.textContent = "En cola";
      }
      dropBar(job);
    }
    count();
  }

  function count() {
    if (!counter) return;
    var active = 0;
    var finished = 0;
    jobs.forEach(function (job) {
      if (job.state === "downloading") active++;
      if (job.state === "done") finished++;
    });
    var bits = [];
    if (active > 0) bits.push(active + (active === 1 ? " activa" : " activas"));
    if (finished > 0)
      bits.push(finished + (finished === 1 ? " terminada" : " terminadas"));
    counter.textContent = bits.length ? bits.join(" · ") : "En espera";
  }

  function paint(job) {
    var p = parts(job);
    var pct = job.total > 0 ? Math.min((job.done / job.total) * 100, 100) : 0;
    var remaining = job.speed > 0 ? (job.total - job.done) / job.speed : null;

    if (p.meta) {
      p.meta.innerHTML =
        '<span class="pct">' +
        pct.toFixed(1) +
        "%</span> · " +
        '<span class="got">' +
        formatBytes(job.done) +
        " de " +
        formatBytes(job.total) +
        "</span> · " +
        '<span class="spd">' +
        formatBytes(job.speed) +
        "/s</span> · ETA " +
        '<span class="eta">' +
        formatEta(remaining) +
        "</span>";
    }

    var bar = parts(job).bar;
    if (bar) {
      var fill = bar.querySelector("span");
      if (fill) fill.style.width = pct.toFixed(1) + "%";
    }

    var signal = document.querySelector("[data-signal]");
    if (signal) {
      signal.textContent =
        formatBytes(job.speed) +
        "/s · " +
        pct.toFixed(1) +
        "% · ETA " +
        formatEta(remaining);
    }
  }

  function tick() {
    if (document.hidden) return;

    var active = null;
    for (var i = 0; i < jobs.length; i++) {
      if (jobs[i].state === "downloading") {
        active = jobs[i];
        break;
      }
    }

    if (active) {
      active.done += active.speed * 0.9;
      if (active.done >= active.total) {
        active.done = active.total;
        paint(active);
        setState(active, "done");
      } else {
        paint(active);
      }
      return;
    }

    /* Sin trabajo activo: arranca el siguiente de la cola, o vuelve al inicio
       para que la página nunca quede congelada a mitad de una demostración. */
    var next = null;
    for (var j = 0; j < jobs.length; j++) {
      if (jobs[j].state === "queued") {
        next = jobs[j];
        break;
      }
    }

    if (next) {
      next.done = 0;
      next.speed = Number(next.row.getAttribute("data-speed") || 3600000);
      setState(next, "downloading");
      paint(next);
      return;
    }

    var allDone = jobs.every(function (job) {
      return job.state === "done" || job.state === "paused";
    });
    if (allDone) {
      jobs.forEach(function (job) {
        job.done = job.start.done;
        setState(job, job.start.state);
        if (job.state === "downloading") paint(job);
      });
    }
  }

  if (!reduce && jobs.length) {
    jobs.forEach(function (job) {
      if (job.state === "downloading") paint(job);
    });
    count();
    window.setInterval(tick, 900);
  }

  /* ── instalación ───────────────────────────────────────────────
     Cada pestaña escribe el comando real del README. Sin JS queda Debian. */

  var INSTALL = {
    deb: {
      cmd: "sudo apt install ./Downlink_*_amd64.deb",
      note: "Download the .deb from Releases, then run this where it landed.",
    },
    fedora: {
      cmd: "sudo dnf install ./Downlink-*.x86_64.rpm",
      note: "Download the .rpm from Releases, then run this where it landed.",
    },
    suse: {
      cmd: "sudo zypper install ./Downlink-*.x86_64.rpm",
      note: "Download the .rpm from Releases, then run this where it landed.",
    },
    arch: {
      cmd:
        "sudo pacman -S --needed fuse2\n" +
        "chmod +x Downlink_*_amd64.AppImage\n" +
        "./Downlink_*_amd64.AppImage",
      note: "Arch uses the AppImage; FUSE 2 comes from your package manager.",
    },
    appimage: {
      cmd: "chmod +x Downlink_*_amd64.AppImage\n./Downlink_*_amd64.AppImage",
      note: "Needs glibc 2.35 or newer. Without FUSE 2, add --appimage-extract-and-run.",
    },
    windows: {
      cmd: "Download Downlink_1.0.1_x64_en-US.msi\nor Downlink_1.0.1_x64-setup.exe",
      note: "Install it and open it. yt-dlp and ffmpeg arrive on first launch.",
    },
    android: {
      cmd: "Download the arm64 APK\nInstall it — allow unknown sources once",
      note: "yt-dlp, ffmpeg, ffprobe, Python and QuickJS are inside the APK.",
    },
  };

  var tabs = Array.prototype.slice.call(
    document.querySelectorAll("[data-target]"),
  );
  var cmdEl = document.querySelector("[data-cmd]");
  var noteEl = document.querySelector("[data-cmd-note]");
  var copyBtn = document.querySelector("[data-copy]");

  function selectTab(id) {
    var item = INSTALL[id];
    if (!item) return;
    tabs.forEach(function (tab) {
      tab.setAttribute(
        "aria-pressed",
        tab.getAttribute("data-target") === id ? "true" : "false",
      );
    });
    if (cmdEl) cmdEl.textContent = item.cmd;
    if (noteEl) noteEl.textContent = item.note;
    if (copyBtn) {
      var label = copyBtn.querySelector("span");
      if (label) label.textContent = "Copy";
      copyBtn.classList.remove("copied");
    }
  }

  tabs.forEach(function (tab, index) {
    tab.addEventListener("click", function () {
      selectTab(tab.getAttribute("data-target"));
    });
    tab.addEventListener("keydown", function (event) {
      var step = event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
      if (!step) return;
      event.preventDefault();
      var next = tabs[(index + step + tabs.length) % tabs.length];
      next.focus();
      selectTab(next.getAttribute("data-target"));
    });
  });

  /* ── copiar ────────────────────────────────────────────────── */

  if (copyBtn && cmdEl) {
    copyBtn.addEventListener("click", function () {
      var text = cmdEl.textContent || "";
      var done = function () {
        var label = copyBtn.querySelector("span");
        if (label) label.textContent = "Copied";
        copyBtn.classList.add("copied");
        window.setTimeout(function () {
          if (label) label.textContent = "Copy";
          copyBtn.classList.remove("copied");
        }, 1600);
      };

      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text).then(done, fallback);
      } else {
        fallback();
      }

      function fallback() {
        var area = document.createElement("textarea");
        area.value = text;
        area.setAttribute("readonly", "");
        area.style.position = "fixed";
        area.style.opacity = "0";
        document.body.appendChild(area);
        area.select();
        try {
          document.execCommand("copy");
          done();
        } catch (e) {
          /* Sin portapapeles: el comando sigue visible para copiarlo a mano. */
        }
        area.remove();
      }
    });
  }

  /* ── la franja de caudal ───────────────────────────────────────
     La cola dibujada como una línea de instrumento, dentro de su franja. No es
     una textura de fondo: es el mismo dato de la ventana, y por eso pica cuando
     un trabajo termina. Respeta `prefers-reduced-motion` (un fotograma quieto). */

  (function flow() {
    var canvas = document.getElementById("flow");
    if (!canvas || !canvas.getContext) return;

    var ctx = canvas.getContext("2d");
    if (!ctx) return;

    var STEP = 9; /* px entre puntos */
    var PERIOD = 110; /* ms que tarda en entrar un punto */
    var AMPL = 70; /* px de amplitud, con compresión suave en los extremos */
    var MID = 0.35; /* caudal de reposo */
    var ALPHA = 0.24; /* opacidad de la línea */

    var dpr = 1;
    var W = 0;
    var H = 0;
    var base = 0;
    var series = [];
    var frac = 0;
    var last = 0;
    var spike = 0;
    var vel = 0;
    var ink = "243,244,246";

    function rgb(value) {
      var v = (value || "").trim();
      if (v.charAt(0) !== "#") return null;
      if (v.length === 4) v = "#" + v[1] + v[1] + v[2] + v[2] + v[3] + v[3];
      return (
        parseInt(v.slice(1, 3), 16) +
        "," +
        parseInt(v.slice(3, 5), 16) +
        "," +
        parseInt(v.slice(5, 7), 16)
      );
    }

    function readColors() {
      var cs = getComputedStyle(root);
      ink = rgb(cs.getPropertyValue("--ink")) || ink;
      if (reduce) render();
    }

    function next() {
      if (spike > 0) {
        spike--;
        vel += 0.02;
        return 0.78;
      }
      var v = series.length ? series[series.length - 1] : MID;
      vel += (Math.random() - 0.5) * 0.02;
      vel *= 0.93;
      v += vel;
      v += (MID - v) * 0.02;
      return Math.max(0.04, Math.min(0.95, v));
    }

    /* `tanh` comprime los extremos en vez de recortarlos: un pico se acerca al
       borde de la franja sin chocar contra él y sin aplanarse. */
    function yAt(value) {
      return base - Math.tanh((value - MID) * 2.2) * AMPL;
    }

    function resize() {
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      var rect = canvas.getBoundingClientRect();
      W = Math.max(1, Math.round(rect.width));
      H = Math.max(1, Math.round(rect.height));
      canvas.width = Math.round(W * dpr);
      canvas.height = Math.round(H * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      base = H * 0.5;
      var count = Math.ceil(W / STEP) + 3;
      while (series.length < count) series.unshift(next());
      if (series.length > count) series = series.slice(series.length - count);
      if (reduce) render();
    }

    function render() {
      ctx.clearRect(0, 0, W, H);
      var n = series.length;
      if (!n) return;

      var shift = frac * STEP;
      var x0 = 0;
      var y0 = yAt(series[0]);

      /* Eje tenue: convierte la onda en un gráfico y no en un adorno. */
      ctx.strokeStyle = "rgba(" + ink + ",0.05)";
      ctx.beginPath();
      ctx.moveTo(0, base + 0.5);
      ctx.lineTo(W, base + 0.5);
      ctx.stroke();

      /* Curva por puntos medios: con puntos cada 9 px, la recta se nota. */
      ctx.beginPath();
      ctx.moveTo(x0, y0);
      for (var i = 1; i < n; i++) {
        var x1 = i * STEP - shift;
        var y1 = yAt(series[i]);
        ctx.quadraticCurveTo(x0, y0, (x0 + x1) / 2, (y0 + y1) / 2);
        x0 = x1;
        y0 = y1;
      }
      ctx.lineTo(x0, y0);

      /* Área bajo la curva: da cuerpo a la franja sin una segunda capa. */
      var g = ctx.createLinearGradient(0, base - AMPL, 0, H);
      g.addColorStop(0, "rgba(" + ink + ",0.06)");
      g.addColorStop(1, "rgba(" + ink + ",0)");
      ctx.fillStyle = g;
      ctx.lineTo(W + STEP, H);
      ctx.lineTo(0, H);
      ctx.closePath();
      ctx.fill();

      ctx.lineWidth = 1;
      ctx.lineJoin = "round";
      ctx.lineCap = "round";
      ctx.strokeStyle = "rgba(" + ink + "," + ALPHA + ")";
      ctx.stroke();
    }

    function frame(now) {
      if (!last) last = now;
      var dt = Math.min(now - last, 120);
      last = now;
      frac += dt / PERIOD;
      while (frac >= 1) {
        frac -= 1;
        series.shift();
        series.push(next());
      }
      render();
      window.requestAnimationFrame(frame);
    }

    readColors();
    resize();

    pulseFlow = function () {
      spike = 10;
    };
    repaintFlow = readColors;

    window.addEventListener("resize", resize);
    if (reduce) render();
    else window.requestAnimationFrame(frame);

    document.addEventListener("visibilitychange", function () {
      last = 0;
    });
  })();
})();
