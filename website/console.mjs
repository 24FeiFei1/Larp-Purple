import "@material/web/ripple/ripple.js";
import "@material/web/button/outlined-button.js";

const shortcuts = Array.from(document.querySelectorAll(".nav a"));
const panels = shortcuts.map(el => document.getElementById(el.hash.slice(1)));
const translations = document.querySelectorAll(".translations a");
const playerButton = document.querySelector("[data-trailer-play]");
const trailer = playerButton?.parentElement;
const tour = document.querySelector("[data-tour]");
tour?.addEventListener("click", event => {
  if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey || event.button) return;
  event.preventDefault();
  tour.querySelector("img").src = tour.href;
});
if (playerButton) {
  playerButton.hidden = false;
  playerButton.addEventListener("click", () => {
    const player = document.createElement("iframe");
    player.title = playerButton.dataset.title;
    player.src = "https://www.youtube-nocookie.com/embed/VQRLujxTm3c";
    player.allowFullscreen = true;
    player.referrerPolicy = "strict-origin-when-cross-origin";
    trailer.replaceChildren(player);
    player.focus({ preventScroll: true });
  });
}
function sync() {
  const hash = location.hash === "#launcher" ? "#installation" : location.hash;
  const active = Math.max(0, shortcuts.findIndex(el => el.hash === hash));
  shortcuts.forEach((el, i) => {
    if (i === active) el.setAttribute("aria-current", "location");
    else el.removeAttribute("aria-current");
    panels[i].hidden = i !== active;
  });
  for (const link of translations) link.hash = active ? shortcuts[active].hash : "";
  if (panels[active].id !== "media" && trailer?.querySelector("iframe")) {
    trailer.replaceChildren(playerButton);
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
