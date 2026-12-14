//! Hidden easter egg: typing "matrix" drops katakana rain behind the page.

use dioxus::prelude::*;

const SCRIPT: &str = r##"
(() => {
  if (window.__matrixEgg) return;

  let canvas = document.getElementById("matrix-rain");
  if (!canvas) return;
  window.__matrixEgg = true;

  const glyphs = "アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲン0123456789";
  const word = "matrix";
  const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
  const rowsPerSecond = 40;
  const trailTau = 0.28;
  let ctx = canvas.getContext("2d");
  let columns = 0;
  let drops = [];
  let font = 16;
  let frame = 0;
  let last = 0;
  let typed = "";
  let on = false;
  let clearTimer = 0;

  function size() {
    const ratio = Math.min(window.devicePixelRatio || 1, 1.5);
    canvas.width = Math.floor(window.innerWidth * ratio);
    canvas.height = Math.floor(window.innerHeight * ratio);
    canvas.style.width = window.innerWidth + "px";
    canvas.style.height = window.innerHeight + "px";
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    font = window.innerWidth < 640 ? 14 : 16;
    ctx.font = font + "px ui-monospace, SFMono-Regular, Menlo, monospace";
    columns = Math.ceil(window.innerWidth / font);
    // Spread the trails across the viewport so the first frame already looks
    // like rain instead of waiting for the columns to fall into view.
    drops = Array.from({ length: columns }, () => Math.random() * window.innerHeight / font);
  }

  function paint(dt) {
    const fade = 1 - Math.exp(-dt / trailTau);
    ctx.fillStyle = "rgba(17, 16, 14, " + fade.toFixed(3) + ")";
    ctx.fillRect(0, 0, window.innerWidth, window.innerHeight);
    for (let column = 0; column < columns; column++) {
      const glyph = glyphs[(Math.random() * glyphs.length) | 0];
      const x = column * font;
      const y = drops[column] * font;
      ctx.fillStyle = Math.random() < 0.04 ? "#d6fff0" : "#3ecf8e";
      ctx.fillText(glyph, x, y);
      drops[column] = y > window.innerHeight && Math.random() > 0.975
        ? 0
        : drops[column] + rowsPerSecond * dt;
    }
  }

  function animate(now) {
    const dt = last ? Math.min((now - last) / 1000, 0.1) : 1 / 60;
    last = now;
    paint(dt);
    frame = requestAnimationFrame(animate);
  }

  function stop() {
    if (!on) return;
    on = false;
    cancelAnimationFrame(frame);
    frame = 0;
    canvas.classList.remove("is-on");
    window.clearTimeout(clearTimer);
    clearTimer = window.setTimeout(() => {
      ctx.clearRect(0, 0, window.innerWidth, window.innerHeight);
    }, 400);
  }

  function start() {
    if (on) return;
    // Hot reload can replace the canvas node; rebind before drawing.
    if (!canvas.isConnected) {
      canvas = document.getElementById("matrix-rain");
      if (!canvas) return;
      ctx = canvas.getContext("2d");
    }
    on = true;
    window.clearTimeout(clearTimer);
    size();
    last = 0;
    canvas.classList.add("is-on");
    if (reduceMotion.matches) {
      paint(1 / 60);
    } else {
      frame = requestAnimationFrame(animate);
    }
  }

  window.addEventListener("resize", () => {
    if (!on) return;
    size();
    if (reduceMotion.matches) paint(1 / 60);
  });

  document.addEventListener("visibilitychange", () => {
    if (!on || reduceMotion.matches) return;
    if (document.hidden) {
      cancelAnimationFrame(frame);
      frame = 0;
    } else if (!frame) {
      last = 0;
      frame = requestAnimationFrame(animate);
    }
  });

  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      typed = "";
      stop();
      return;
    }
    if (event.ctrlKey || event.metaKey || event.altKey) {
      typed = "";
      return;
    }
    if (event.target && event.target.closest &&
        event.target.closest("input, textarea, select, [contenteditable]")) {
      typed = "";
      return;
    }
    if (event.key.length !== 1) {
      typed = "";
      return;
    }
    typed = (typed + event.key.toLowerCase()).slice(-word.length);
    if (typed !== word) return;
    typed = "";
    on ? stop() : start();
  }, { passive: true });
})();
"##;

/// Invisible canvas plus a global key listener. The rain animates on its own
/// canvas, so toggling it never re-renders the app tree.
#[component]
pub fn MatrixEasterEgg() -> Element {
    use_effect(move || {
        let _ = document::eval(SCRIPT);
    });

    rsx! {
        canvas {
            id: "matrix-rain",
            class: "matrix-rain",
            aria_hidden: "true",
        }
    }
}
