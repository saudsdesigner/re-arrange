// A click on a folder opens its panel out of the little ring beside its name.
const panel = document.querySelector(".panel");
const folders = [...document.querySelectorAll(".files button")];
for (const folder of folders) {
  const next = new Image();
  addEventListener("load", () => { next.src = folder.dataset.src; }, { once: true });
  folder.addEventListener("click", ({ isTrusted }) => {
    if (folder.getAttribute("aria-pressed") === "true") return;
    for (const f of folders) f.setAttribute("aria-pressed", f === folder);
    const ring = folder.querySelector(".count svg").getBoundingClientRect();
    const room = panel.getBoundingClientRect();
    const old = panel.querySelector("img:last-of-type");
    const now = old.cloneNode();
    now.src = folder.dataset.src;
    now.alt = folder.dataset.alt;
    now.width = 698;
    now.height = folder.dataset.high;
    now.style.setProperty("--x", `${Math.min(Math.max(ring.x + ring.width / 2 - room.x, 0), room.width)}px`);
    now.style.setProperty("--y", `${Math.min(Math.max(ring.y + ring.height / 2 - room.y, 0), room.height)}px`);
    now.className = "new";
    old.className = "old";
    panel.append(now);
    setTimeout(() => old.remove(), 300);
    // On a phone the panel lies under the list: bring it into view, but only for the visitor. The page's own hand must not move the page.
    if (isTrusted && matchMedia("(max-width: 760px)").matches) panel.scrollIntoView({ block: "center", behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
  });
}
