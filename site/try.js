// The rest of the page, for the visitor to try. Nothing here is sent anywhere.
(() => {
  const one = (q, from = document) => from.querySelector(q);
  const all = (q, from = document) => [...from.querySelectorAll(q)];
  const rest = one(".rest");
  const say = rest.dataset;
  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  const en = document.documentElement.lang === "en";
  const pics = `${en ? "" : "../"}pics/`;
  const seen = (el, share, then) => new IntersectionObserver(([entry], watch) => {
    if (entry.isIntersecting) { watch.disconnect(); then(); }
  }, { threshold: share }).observe(el);

  // ---- systems: the chosen one stands on glowing coals
  const tabs = all("[role=tab]");
  const choose = (tab) => {
    for (const t of tabs) {
      t.setAttribute("aria-selected", t === tab);
      t.tabIndex = t === tab ? 0 : -1;
      document.getElementById(t.getAttribute("aria-controls")).hidden = t !== tab;
    }
  };
  tabs.forEach((tab, i) => {
    tab.addEventListener("click", () => choose(tab));
    tab.addEventListener("keydown", (event) => {
      const by = { ArrowRight: en ? 1 : -1, ArrowLeft: en ? -1 : 1 }[event.key];
      if (!by) return;
      event.preventDefault();
      const next = tabs[(i + by + tabs.length) % tabs.length];
      choose(next);
      next.focus();
    });
  });
  for (const link of all("[data-pick]")) link.addEventListener("click", () => choose(document.getElementById(`tab-${link.dataset.pick}`)));
  const agent = navigator.userAgent;
  const system = /Android|iPhone|iPad/.test(agent) ? null : ["Windows", "Mac OS X", "Linux"].find((name) => agent.includes(name))?.replace("Mac OS X", "macOS");
  const own = tabs.find((tab) => tab.dataset.system === system);
  if (own) {
    one(".mine", own).hidden = false;
    choose(own);
    if (one(".get:disabled", document.getElementById(own.getAttribute("aria-controls")))) { const small = one(".hero .small"); small.textContent = small.dataset.other; }
  }

  // ---- the screen
  const screen = one(".screen");
  const [note, peek, menu, big, boot] = [".note", ".peek", ".menu", ".big", ".boot"].map((q) => one(q, screen));
  const folders = all(".win button", screen);
  const on = { numbers: true, start: true, menu: true, updates: true };
  const running = () => !screen.classList.contains("off");
  const grow = (el, from) => {
    // Out of the place that was clicked, the way it opens in the program.
    const [a, b] = [from.getBoundingClientRect(), el.getBoundingClientRect()];
    const inside = (v, most) => Math.min(Math.max(v, 0), most);
    el.style.setProperty("--x", `${inside(a.x + a.width / 2 - b.x, b.width)}px`);
    el.style.setProperty("--y", `${inside(a.y + a.height / 2 - b.y, b.height)}px`);
  };
  const clear = () => {
    peek.hidden = menu.hidden = big.hidden = true;
    for (const f of folders) f.setAttribute("aria-pressed", false);
  };
  let about = folders[0];
  const openMenu = (folder, x, y) => {
    clear();
    about = folder;
    folder.setAttribute("aria-pressed", true);
    menu.hidden = false;
    const room = screen.getBoundingClientRect();
    menu.style.left = `${Math.min(Math.max(x - room.x, 8), room.width - menu.offsetWidth - 8)}px`;
    menu.style.top = `${Math.min(Math.max(y - room.y, 8), room.height - menu.offsetHeight - 8)}px`;
  };
  for (const folder of folders) {
    folder.setAttribute("aria-pressed", false);
    folder.addEventListener("click", () => {
      const was = folder.getAttribute("aria-pressed") === "true" && !peek.hidden;
      clear();
      if (was) return;
      folder.setAttribute("aria-pressed", true);
      if (!running()) { note.textContent = on.numbers ? say.start0 : say.numbers0; return; }
      const old = one("img", peek);
      const now = old.cloneNode();
      now.src = `${pics}panel-${en ? "en" : "ar"}-${folder.dataset.n}.webp`;
      now.height = folder.dataset.high;
      now.alt = one(`.files [data-src="${now.getAttribute("src")}"]`)?.dataset.alt ?? "";
      old.replaceWith(now);
      peek.hidden = false;
      grow(now, one(".count svg", folder));
    });
    folder.addEventListener("contextmenu", (event) => { event.preventDefault(); openMenu(folder, event.clientX, event.clientY); });
  }
  const [open, copy, reveal] = all("button", menu);
  for (const plain of [open, copy]) plain.addEventListener("click", clear);
  reveal.addEventListener("click", ({ isTrusted }) => {
    clear();
    one("img", big).src = `${pics}window-${en ? "en" : "ar"}-${about.dataset.n}.webp`;
    big.hidden = false;
    grow(big, about);
    if (isTrusted) big.focus({ preventScroll: true });
    note.textContent = say.big;
  });
  big.addEventListener("click", () => { clear(); note.textContent = say.hint; });
  document.addEventListener("pointerdown", (event) => { if (!menu.hidden && !menu.contains(event.target)) clear(); });
  document.addEventListener("keydown", (event) => { if (event.key === "Escape") clear(); });

  let timer = 0;
  const restart = () => {
    clear();
    clearTimeout(timer);
    boot.hidden = false;
    note.textContent = "";
    screen.classList.add("off");
    timer = setTimeout(() => {
      boot.hidden = true;
      requestAnimationFrame(() => requestAnimationFrame(() => screen.classList.toggle("off", !(on.numbers && on.start))));
      note.textContent = !on.numbers ? say.startx : on.start ? say.start1 : say.start0;
    }, calm.matches ? 300 : 1300);
  };
  one(".again", screen).addEventListener("click", restart);
  for (const key of all(".switches button")) key.addEventListener("click", () => {
    const name = key.dataset.key;
    on[name] = !on[name];
    key.setAttribute("aria-checked", on[name]);
    if (name === "start") return restart();
    clear();
    note.textContent = say[`${name}${+on[name]}`];
    if (name === "numbers") screen.classList.toggle("off", !on.numbers);
    if (name === "menu") {
      screen.classList.toggle("nomenu", !on.menu);
      const box = one(".count", folders[1]).getBoundingClientRect();
      openMenu(folders[1], box.x + 4, box.bottom + 2);
    }
    if (name === "updates") {
      const version = one(".tray bdi", screen);
      version.className = "";
      void version.offsetWidth;
      if (on.updates) version.className = "ping";
    }
  });

  // ---- signs: each opens its own files out of the mark on the folder
  const look = one(".look");
  const sheet = one(".sheet");
  const marks = all(".marks button");
  const sign = (n) => {
    const mark = marks[n];
    if (mark.getAttribute("aria-pressed") === "true") return;
    marks.forEach((m) => m.setAttribute("aria-pressed", m === mark));
    look.dataset.on = n;
    const old = one("img:last-of-type", sheet);
    const now = old.cloneNode();
    Object.assign(now, { src: mark.dataset.src, alt: mark.dataset.alt, height: mark.dataset.high, className: "new" });
    old.className = "old";
    sheet.append(now);
    grow(now, one(["button .plus", "button .fake", "button .count svg"][n], look));
    setTimeout(() => old.remove(), 300);
  };
  marks.forEach((mark, n) => mark.addEventListener("click", () => sign(n)));
  one(".win button", look).addEventListener("click", () => sign((+look.dataset.on + 1) % marks.length));
  look.dataset.on = 0;
  seen(look, 0.1, () => { for (const mark of marks) new Image().src = mark.dataset.src; });

  // ---- the count, as fast as it was measured: 842,000 files in two seconds
  const digits = one(".much bdi");
  const dots = all(".dots i");
  let race = 0;
  const show = (share) => {
    digits.textContent = Math.round(share * 842000).toLocaleString("en-US");
    dots.forEach((dot, i) => dot.classList.toggle("lit", i < share * dots.length));
  };
  const count = () => {
    cancelAnimationFrame(race);
    if (calm.matches) return show(1);
    const from = performance.now();
    const step = (time) => {
      const share = Math.min(1, Math.max(0, (time - from) / 2000));
      show(share);
      if (share < 1) race = requestAnimationFrame(step);
    };
    race = requestAnimationFrame(step);
  };
  show(calm.matches ? 1 : 0);
  one(".much button").addEventListener("click", count);
  seen(one(".speed"), 0.5, count);

  // ---- each fact lights its coal as it is reached, one after another
  all(".facts > div").forEach((fact, i) => seen(fact, 0.6, () => setTimeout(() => fact.classList.add("lit"), calm.matches ? 0 : 250 + (i % 6) * 220)));

  // ---- the three steps
  const stage = one(".stage");
  const hint = one(".note", stage);
  const steps = all(".start li button");
  const [file, into, more, run, blue, white, swap] = [".file", ".into", ".more", ".run", ".blue", ".white", ".swap"].map((q) => one(q, stage));
  // Windows has two different windows for this. The white one lets nobody through.
  const message = (isWhite) => {
    blue.hidden = isWhite;
    white.hidden = !isWhite;
    stage.classList.toggle("sac", isWhite);
    swap.textContent = isWhite ? say.toblue : say.towhite;
    hint.textContent = isWhite ? say.white : say.step2;
  };
  const go = (n) => {
    steps.forEach((step, i) => (i === n ? step.setAttribute("aria-current", "step") : step.removeAttribute("aria-current")));
    [1, 2, 3].forEach((i) => { one(`.s${i}`, stage).hidden = i !== n + 1; });
    file.style.cssText = "";
    into.classList.remove("full");
    one(".which", stage).hidden = run.hidden = true;
    more.hidden = false;
    message(false);
    swap.hidden = n !== 1;
    hint.textContent = say[`step${n + 1}`];
    stage.classList.toggle("off", n === 2);
    if (n === 2) setTimeout(() => stage.classList.remove("off"), 350);
  };
  steps.forEach((step, n) => step.addEventListener("click", () => go(n)));
  file.addEventListener("click", () => {
    const [a, b] = [file, into].map((el) => el.getBoundingClientRect());
    file.style.transform = `translate(${b.x - a.x}px, ${b.y - a.y}px) scale(.3)`;
    file.style.opacity = 0;
    into.classList.add("full");
    setTimeout(() => go(1), calm.matches ? 0 : 750);
  });
  more.addEventListener("click", ({ isTrusted }) => {
    more.hidden = true;
    one(".which", stage).hidden = run.hidden = false;
    if (isTrusted) run.focus({ preventScroll: true });
  });
  run.addEventListener("click", () => go(2));
  swap.addEventListener("click", () => message(white.hidden));
  for (const no of all(".shut, .dont, .okay", stage)) no.addEventListener("click", () => {
    go(0);
    hint.textContent = say.closed;
    file.focus({ preventScroll: true });
  });

  // ---- a hand shows what can be clicked: once in each part, and only until the
  // visitor clicks there. It never touches a link or a download.
  const nth = (q, n) => () => all(q)[n];
  const parts = [
    { box: ".hero", see: ".files", clicks: [1, 2, 0].map((n) => nth(".files button", n)), beat: ".files button:nth-of-type(2) .count svg" },
    { box: ".live", see: ".ages", clicks: [0, 5, 5].map((n) => nth(".ages button", n)), beat: ".ages button:nth-child(2)" },
    { box: ".board", see: ".pick", clicks: [1, 2, 0].map((n) => nth("[role=tab]", n)), beat: ".pick button:nth-child(2) .os" },
    { box: ".hot, .try", see: ".screen", clicks: [nth(".switches button", 0), nth(".switches button", 0), nth(".screen .win button", 1), nth(".screen .win button", 2)], beat: ".switches button i" },
    { box: ".signs", see: ".look", clicks: [1, 2, 0].map((n) => nth(".marks button", n)), beat: ".marks button:nth-child(2) .ico" },
    { box: ".start", see: ".stage", clicks: [() => file, () => more, () => run], beat: ".start li .ico" },
  ].map((part) => ({ ...part, box: one(part.see).closest(part.box), see: one(part.see), at: 0 }));
  const hand = document.createElement("div");
  hand.className = "hand";
  hand.setAttribute("aria-hidden", "true");
  hand.innerHTML = '<svg viewBox="0 0 24 24"><path d="M10 9.5V4a2 2 0 0 0-4 0v11l-1.17-1.18a2 2 0 0 0-2.83 2.82l3.6 3.6C7.1 21.14 8.7 22 11.5 22H14a8 8 0 0 0 8-8v-3a2 2 0 0 0-4 0v-1a2 2 0 0 0-4 0V9a2 2 0 0 0-4 0z"/><path d="M10 9.5V11M14 10v1M18 11v1"/></svg>';
  let held = 0;
  const wait = (ms) => new Promise((done) => setTimeout(done, ms));
  const hold = (ms) => { held = performance.now() + ms; hand.classList.remove("on"); };
  const partOf = (el) => parts.find((part) => part.box.contains(el));
  const aloud = (part) => {
    for (const el of all("[data-live]", part.box)) { el.setAttribute("aria-live", el.dataset.live); delete el.dataset.live; }
  };
  const leave = (part) => {
    part.at = Infinity;
    for (const el of all(".beat", part.box)) el.classList.remove("beat");
    aloud(part);
  };
  // A finger that scrolls only makes the hand wait. A click ends it in that part.
  document.addEventListener("pointerdown", () => hold(2500), true);
  for (const kind of ["click", "contextmenu"]) document.addEventListener(kind, (event) => {
    if (!event.isTrusted) return;
    hold(4000);
    const part = partOf(event.target);
    if (part) leave(part);
  }, true);
  document.addEventListener("keydown", () => hold(8000), true);
  // Free to be clicked: on the screen, and with nothing over it.
  const spot = (el) => {
    if (!el) return null;
    const box = el.getBoundingClientRect();
    const [x, y] = [box.x + box.width * (box.width > 160 ? (en ? 0.3 : 0.7) : 0.5), box.y + box.height * 0.55];
    return el.contains(document.elementFromPoint(x, y)) ? { x: x + scrollX, y: y + scrollY } : null;
  };
  const free = () => performance.now() > held && !document.hidden;
  (async () => {
    if (calm.matches) return;
    document.body.append(hand);
    await wait(1400);
    while (parts.some((part) => part.at < part.clicks.length)) {
      const part = parts.find((some) => some.at < some.clicks.length && spot(some.clicks[some.at]()));
      if (!part || !free()) { hand.classList.remove("on"); await wait(300); continue; }
      const target = part.clicks[part.at]();
      if (!part.at) for (const el of all("[aria-live]", part.box)) { el.dataset.live = el.getAttribute("aria-live"); el.setAttribute("aria-live", "off"); }
      const { x, y } = spot(target);
      const to = { x: x - 11, y: y - 3 };
      if (!hand.classList.contains("on")) {
        // It comes in from a little below, not from the last part.
        hand.style.transition = "none";
        hand.style.translate = `${Math.min(Math.max(to.x + (en ? 90 : -90), 0), document.documentElement.clientWidth - 40)}px ${to.y + 110}px`;
        void hand.offsetWidth;
        hand.style.transition = "";
      }
      hand.classList.add("on");
      hand.style.translate = `${to.x}px ${to.y}px`;
      await wait(950);
      if (!free() || part.at === Infinity || !spot(target)) continue;
      hand.classList.remove("press");
      void hand.offsetWidth;
      hand.classList.add("press");
      await wait(140);
      if (part.at === Infinity) continue;
      target.click();
      part.at++;
      await wait(1500);
      hand.classList.remove("press");
      if (part.at !== part.clicks.length) continue;
      // The hand is done here. A soft beat stays on something to click.
      hand.classList.remove("on");
      one(part.beat).classList.add("beat");
      aloud(part);
      await wait(700);
    }
  })();

  // ---- is it the real file? It is worked out in the browser.
  const check = one(".check");
  const answer = one("small", check);
  if (!globalThis.crypto?.subtle) check.hidden = true;
  one("input", check).addEventListener("change", async ({ target }) => {
    const chosen = target.files[0];
    if (!chosen) return;
    const before = answer.textContent;
    [answer.textContent, answer.className] = [say.busy, ""];
    try {
      const page = await fetch(check.dataset.sum, { cache: "no-store" });
      if (!page.ok) throw page.status;
      const want = (await page.text()).trim().slice(0, 64).toLowerCase();
      const got = [...new Uint8Array(await crypto.subtle.digest("SHA-256", await chosen.arrayBuffer()))].map((b) => b.toString(16).padStart(2, "0")).join("");
      [answer.textContent, answer.className] = got === want ? [say.same, "good"] : [say.other, "bad"];
    } catch {
      answer.textContent = before;
    }
    target.value = "";
  });
})();
