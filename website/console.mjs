import "@material/web/ripple/ripple.js";
import "@material/web/button/outlined-button.js";

const shortcuts = Array.from(document.querySelectorAll(".nav a"));
const panels = shortcuts.map(el => document.getElementById(el.hash.slice(1)));
const translations = document.querySelectorAll(".translations a");
const playerButton = document.querySelector("[data-trailer-play]");
const trailer = document.querySelector("[data-trailer]");
const seek = trailer.querySelector("input");
const label = playerButton.querySelector("span");
const initial = label.textContent;
let intro;
function updateLabel(running) {
  label.textContent = running ? playerButton.dataset.pause : playerButton.dataset.play;
}
const tour = document.querySelector("[data-tour]");
tour?.addEventListener("click", event => {
  if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey || event.button) return;
  event.preventDefault();
  tour.querySelector("img").src = tour.href;
});
playerButton.hidden = false;
playerButton.addEventListener("click", async () => {
  if (intro) return updateLabel(intro.toggle());
  playerButton.disabled = true;
  try {
    const { start } = await import("./intro.mjs");
    if (trailer.closest("section").hidden) return;
    intro = start(trailer, seek, () => updateLabel(false));
    seek.hidden = false;
    updateLabel(intro.running);
  } catch {
    document.querySelector("[data-fallback]").hidden = false;
    playerButton.hidden = true;
  } finally {
    playerButton.disabled = false;
  }
});
function sync() {
  const hash = location.hash === "#launcher" ? "#installation" : location.hash;
  const active = Math.max(0, shortcuts.findIndex(el => el.hash === hash));
  shortcuts.forEach((el, i) => {
    if (i === active) el.setAttribute("aria-current", "location");
    else el.removeAttribute("aria-current");
    panels[i].hidden = i !== active;
  });
  for (const link of translations) link.hash = active ? shortcuts[active].hash : "";
  if (panels[active].id !== "media" && intro) {
    intro.dispose();
    intro = null;
    seek.hidden = true;
    label.textContent = initial;
  }
  panels[active].scrollTop = 0;
}
document.documentElement.classList.add("console");
sync();
window.addEventListener("hashchange", sync);
window.addEventListener("popstate", sync);

for (const link of document.querySelectorAll('a[href^="#"]')) {
  link.addEventListener("click", event => {
    if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey || event.button) return;
    event.preventDefault();
    if (link.hash === "#main") {
      document.querySelector("main > section:not([hidden])").focus({preventScroll:true});
      return;
    }
    if (location.hash !== link.hash) history.pushState(null, "", link.hash);
    sync();
    if (!shortcuts.includes(link)) {
      document.querySelector(".nav [aria-current]").focus({preventScroll:true});
    }
  });
}
for (const [index, el] of shortcuts.entries()) {
  el.addEventListener("keydown", event => {
    const step = {ArrowRight: 1, ArrowLeft: -1}[event.key];
    if (!step) return;
    event.preventDefault();
    const next = shortcuts[(index + step + shortcuts.length) % shortcuts.length];
    next.focus({preventScroll:true});
    next.click();
  });
}
