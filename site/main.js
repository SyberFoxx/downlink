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

  /* ── el fondo ─────────────────────────────────────────────────
     Un campo de corriente: cientos de estelas finas que caen siguiendo un ruido
     suave, con un sesgo hacia abajo. Es el caudal del producto hecho atmósfera,
     y por eso se mueve despacio. Sigue a los diez temas, se pausa al ocultar la
     pestaña y con `prefers-reduced-motion` queda en un fotograma quieto. */

  (function field() {
    var canvas = document.getElementById("field");
    if (!canvas || !canvas.getContext) return;

    var ctx = canvas.getContext("2d");
    if (!ctx) return;

    var TRAIL = 30; /* puntos por estela */
    var SPACING = 6; /* px entre puntos */
    var SCALE = 480; /* tamaño de las corrientes, en px */
    var SPEED = 38; /* px/s de base */
    var DENSITY = 470; /* partículas por millón de px² */
    var MAX = 560;
    var ACCENT = 0.035; /* proporción de estelas en el acento del tema */

    var dpr = 1;
    var W = 0;
    var H = 0;
    var parts = [];
    var t = 0;
    var last = 0;
    var ink = "243,244,246";
    var accent = "124,58,237";
    var weak = 1; /* en temas claros las líneas se bajan: si no, parecen rayones */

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
      accent = rgb(cs.getPropertyValue("--accent")) || accent;
      var bg = rgb(cs.getPropertyValue("--canvas")) || "3,7,18";
      var parts = bg.split(",");
      var lum =
        (0.2126 * Number(parts[0]) +
          0.7152 * Number(parts[1]) +
          0.0722 * Number(parts[2])) /
        255;
      weak = lum > 0.5 ? 0.62 : 1;
    }

    /* Ruido de valor con interpolación suave: barato y suficiente para que las
       corrientes se lean como corrientes y no como ruido. */
    function hash(i, j) {
      var n = i * 374761393 + j * 668265263;
      n = (n ^ (n >> 13)) * 1274126177;
      return ((n ^ (n >> 16)) & 0xffff) / 65535;
    }

    function smooth(a, b, x) {
      var f = x * x * (3 - 2 * x);
      return a + (b - a) * f;
    }

    function noise(x, y) {
      var xi = Math.floor(x);
      var yi = Math.floor(y);
      var xf = x - xi;
      var yf = y - yi;
      var a = hash(xi, yi);
      var b = hash(xi + 1, yi);
      var c = hash(xi, yi + 1);
      var d = hash(xi + 1, yi + 1);
      return smooth(smooth(a, b, xf), smooth(c, d, xf), yf);
    }

    /* Ángulo del campo: medio giro hacia abajo, con la corriente inclinándolo. */
    function angleAt(x, y) {
      var n = noise(x / SCALE + t * 0.05, y / SCALE - t * 0.035);
      return Math.PI * 0.5 + (n - 0.5) * 2.3;
    }

    function seed(p, fromTop) {
      p.x = Math.random() * (W + 80) - 40;
      p.y = fromTop ? -60 - Math.random() * 120 : Math.random() * H;
      /* Dos planos: la mayoría lentas y tenues al fondo, unas pocas cercanas
         y algo más presentes. Es lo que da profundidad sin subir la densidad. */
      var near = Math.random() < 0.3;
      p.v = (0.55 + Math.random() * 1.1) * (near ? 1.4 : 0.62);
      p.a = (0.045 + Math.random() * 0.11) * (near ? 1.3 : 0.8);
      p.acc = Math.random() < ACCENT;
      /* Largo variable: unas estelas cortas y otras largas dan profundidad. */
      p.len = 12 + Math.round(Math.random() * 22);
      p.pace = 0;
      p.hist = [];
      p.age = 0;
    }

    function populate() {
      var want = Math.min(MAX, Math.round(((W * H) / 1e6) * DENSITY));
      while (parts.length > want) parts.pop();
      while (parts.length < want) {
        var p = {};
        seed(p, false);
        parts.push(p);
      }
      for (var i = 0; i < parts.length; i++) {
        if (parts[i].x > W + 40 || parts[i].y > H + 40) seed(parts[i], false);
      }
    }

    function resize() {
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      W = window.innerWidth;
      H = window.innerHeight;
      canvas.width = Math.round(W * dpr);
      canvas.height = Math.round(H * dpr);
      canvas.style.width = W + "px";
      canvas.style.height = H + "px";
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.lineCap = "round";
      ctx.lineJoin = "round";
      ctx.lineWidth = 1;
      populate();
      if (reduce) {
        for (var k = 0; k < 90; k++) advance(16.7);
        render();
      }
    }

    function advance(dt) {
      var d = dt / 1000;
      for (var i = 0; i < parts.length; i++) {
        var p = parts[i];
        var ang = angleAt(p.x, p.y);
        var dx = Math.cos(ang) * SPEED * p.v * d;
        var dy = Math.sin(ang) * SPEED * p.v * d;
        p.x += dx;
        p.y += dy;
        p.age += dt;

        p.pace += Math.sqrt(dx * dx + dy * dy);
        if (p.pace >= SPACING || !p.hist.length) {
          p.pace = 0;
          p.hist.push(p.x, p.y);
          if (p.hist.length > p.len * 2) p.hist.splice(0, 2);
        }

        if (p.y > H + 60 || p.x < -80 || p.x > W + 80) seed(p, true);
      }
    }

    function render() {
      ctx.clearRect(0, 0, W, H);

      /* Un trazo por grupo de opacidad: cientos de estelas y una sola llamada
         de dibujo por nivel, en vez de una por partícula. */
      var groups = {};
      for (var i = 0; i < parts.length; i++) {
        var p = parts[i];
        if (p.hist.length < 4) continue;
        var level = Math.round(p.a * 40);
        var key = (p.acc ? "a" : "i") + level;
        (groups[key] || (groups[key] = [])).push(p);
      }

      for (var g in groups) {
        var isAccent = g.charAt(0) === "a";
        var alpha = (Number(g.slice(1)) / 40) * weak;
        if (isAccent) alpha *= 2;
        ctx.strokeStyle =
          "rgba(" + (isAccent ? accent : ink) + "," + alpha.toFixed(3) + ")";
        ctx.beginPath();
        var list = groups[g];
        for (var j = 0; j < list.length; j++) {
          var h = list[j].hist;
          ctx.moveTo(h[0], h[1]);
          for (var k = 2; k < h.length; k += 2) {
            var px = h[k - 2];
            var py = h[k - 1];
            ctx.quadraticCurveTo(px, py, (px + h[k]) / 2, (py + h[k + 1]) / 2);
          }
          ctx.lineTo(list[j].x, list[j].y);
        }
        ctx.stroke();
      }
    }

    function frame(now) {
      if (!last) last = now;
      var dt = Math.min(now - last, 60);
      last = now;
      t += dt / 1000;
      advance(dt);
      render();
      window.requestAnimationFrame(frame);
    }

    /* El fondo es del hero: al entrar en el documento se retira hasta un 40%
       para no pelear con el texto de las secciones. */
    var fade = 1;
    var intro = reduce ? 1 : 0;

    function apply() {
      canvas.style.opacity = (intro * fade).toFixed(3);
    }

    function onScroll() {
      var y = window.scrollY || window.pageYOffset || 0;
      var k = Math.min(1, y / (H * 1.05));
      fade = 1 - 0.6 * k;
      apply();
    }

    readColors();
    resize();
    repaintFlow = function () {
      readColors();
      if (reduce) render();
    };

    window.addEventListener("resize", resize);
    window.addEventListener("scroll", onScroll, { passive: true });

    if (reduce) {
      render();
      apply();
    } else {
      canvas.style.transition = "opacity 900ms ease-out";
      canvas.style.opacity = "0";
      window.setTimeout(function () {
        intro = 1;
        apply();
      }, 80);
      window.setTimeout(function () {
        canvas.style.transition = "none";
      }, 1200);
      window.requestAnimationFrame(frame);
    }

    document.addEventListener("visibilitychange", function () {
      last = 0;
    });
  })();
})();
