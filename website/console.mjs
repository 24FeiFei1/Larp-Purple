import "@material/web/ripple/ripple.js";
import "@material/web/button/outlined-button.js";

const shortcuts = Array.from(document.querySelectorAll(".nav a"));
function select(active) {
  for (const el of shortcuts) {
    if (el === active) el.setAttribute("aria-current", "location");
    else el.removeAttribute("aria-current");
  }
}
function sync() {
  select(shortcuts.find(el => el.hash === location.hash) || shortcuts[0]);
}
sync();
window.addEventListener("hashchange", sync);
for (const [index, el] of shortcuts.entries()) {
  el.addEventListener("keydown", event => {
    const step = {ArrowRight: 1, ArrowLeft: -1}[event.key];
    if (!step) return;
    event.preventDefault();
    shortcuts[(index + step + shortcuts.length) % shortcuts.length].focus();
  });
}
