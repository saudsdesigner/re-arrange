// The halo of the program, alive on the page: the same embers, arcs and beads as
// in the window (app/src/halo.rs). `HOLDS` has every file of a sample folder:
// [name, folder, size in KB, days since it changed, kind].
(() => {
  const ar = document.documentElement.lang === "ar";
  const live = document.querySelector(".live");
  const [canvas, ages, kinds, list, told, old] = [".bed canvas", ".ages", ".kinds", ".list ul", ".told", ".old"].map((q) => live.querySelector(q));
  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  const DAYS = [7, 31, 92, 183, 366, 731];
  const AGES = 7;
  const NAMES = ar
    ? [["هذا الأسبوع", "أسبوع"], ["هذا الشهر", "شهر"], ["3 أشهر", "3 أشهر"], ["6 أشهر", "6 أشهر"], ["سنة", "سنة"], ["سنتان", "سنتان"], ["أقدم", "أقدم"]]
    : [["This week", "Week"], ["This month", "Month"], ["3 months", "3 mo"], ["6 months", "6 mo"], ["A year", "1 yr"], ["2 years", "2 yrs"], ["Older", "Older"]];
  const KINDS = ar ? ["صور", "فيديو", "صوت", "تصميم وخطوط", "مستندات", "أكواد", "ملفات مضغوطة"] : ["Images", "Video", "Audio", "Design & fonts", "Documents", "Code", "Archives"];
  const TINTS = ["#ff8f55", "#d43f69", "#9b6fd8", "#ffc46b", "#a9489a", "#f0b394", "#ef5a46"];
  const HEAT = ["#ffc46b", "#ffa15a", "#f0774c", "#d25049", "#9c4050", "#76525c", "#655c63"];
  const [INK, BRIGHT, DIM, IDLE, ASH] = ["#f6e9e2", "#fff1e4", "#b7959c", "#ff8f55", "#b9a7b0"];

  const size = (kb) => {
    let unit = 0;
    let n = kb;
    while (n >= 1000 && unit < 2) { n /= 1024; unit++; }
    return `${n < 10 && unit ? n.toFixed(1) : Math.round(n)} ${["KB", "MB", "GB"][unit]}`;
  };
  const number = (n) => n.toLocaleString("en-US");
  const count = (n) => {
    if (!ar) return `${number(n)} ${n === 1 ? "file" : "files"}`;
    if (n === 1) return "ملف واحد";
    if (n === 2) return "ملفان";
    const last = n % 100;
    return `${number(n)} ${last >= 3 && last <= 10 ? "ملفات" : last >= 11 ? "ملفًا" : "ملف"}`;
  };
  // The word under the number in the middle.
  const noun = (n) => {
    if (!ar) return n === 1 ? "file" : "files";
    if (n === 2) return "ملفين";
    const last = n % 100;
    return n === 0 || (last >= 3 && last <= 10) ? "ملفات" : "ملف";
  };
  const ago = (days) => {
    const [n, unit] = days < 30 ? [days, 0] : days < 365 ? [Math.floor(days / 30.5), 1] : [Math.floor(days / 365), 2];
    if (days === 0) return ar ? "اليوم" : "today";
    if (days === 1) return ar ? "أمس" : "yesterday";
    if (!ar) return `${n} ${["day", "month", "year"][unit]}${n === 1 ? "" : "s"} ago`;
    if (n === 1) return ["", "قبل شهر", "قبل سنة"][unit];
    if (n === 2) return ["قبل يومين", "قبل شهرين", "قبل سنتين"][unit];
    return `قبل ${n} ${n <= 10 ? ["أيام", "أشهر", "سنوات"][unit] : ["يومًا", "شهرًا", "سنة"][unit]}`;
  };
  const ageOf = (days) => { const i = DAYS.findIndex((d) => days < d); return i < 0 ? AGES - 1 : i; };

  const files = HOLDS.files.map(([name, folder, kb, days, kind]) => ({ name, folder: HOLDS.folders[folder], kb, days, kind, age: ageOf(days) }));
  const sum = (some) => some.reduce((all, f) => all + f.kb, 0);
  let picked = new Set();
  let kind = null;
  let rows = [];

  // ---- the words around the ring
  const make = (tag, text, name) => {
    const el = document.createElement(tag);
    if (text !== undefined) el.textContent = text;
    if (name) el.className = name;
    return el;
  };
  const heap = NAMES.map((_, age) => sum(files.filter((f) => f.age === age)));
  const heaps = NAMES.map(([long, short], age) => {
    const button = make("button");
    button.type = "button";
    button.style.setProperty("--heat", HEAT[age]);
    // A thread of embers, as long as this age is beside the heaviest one.
    button.style.setProperty("--part", heap[age] ? Math.max(0.06, heap[age] / Math.max(...heap)) : 0);
    const weight = make("bdi", size(heap[age]));
    button.append(make("span", long, "long"), make("span", short, "short"), weight);
    button.addEventListener("click", () => pick(picked.size === 1 && picked.has(age) ? [] : [age]));
    ages.append(button);
    return button;
  });
  old.addEventListener("click", () => pick(old.getAttribute("aria-pressed") === "true" ? [] : [5, 6]));

  function pick(some, of = kind) {
    picked = new Set(some);
    // A kind that has nothing in these ages would leave an empty list.
    kind = files.some((f) => f.kind === of && (!picked.size || picked.has(f.age))) ? of : null;
    tell();
    aim();
  }

  function tell() {
    const near = files.filter((f) => !picked.size || picked.has(f.age));
    const shown = near.filter((f) => kind === null || f.kind === kind);
    heaps.forEach((heap, age) => heap.setAttribute("aria-pressed", picked.has(age)));
    old.setAttribute("aria-pressed", picked.size === 2);

    const parts = KINDS.map((name, k) => ({ name, k, some: near.filter((f) => f.kind === k) })).filter((part) => part.some.length);
    parts.forEach((part) => { part.kb = sum(part.some); });
    parts.sort((a, b) => b.kb - a.kb);
    kinds.replaceChildren(...parts.map(({ name, k, some, kb }) => {
      const button = make("button");
      button.type = "button";
      button.setAttribute("aria-pressed", kind === k);
      const bar = make("i");
      bar.style.cssText = `background:${TINTS[k]};width:${Math.max(1, (kb / parts[0].kb) * 100)}%`;
      button.append(make("span", name), make("small", some.length), make("bdi", size(kb)), bar);
      button.addEventListener("click", () => pick(picked, kind === k ? null : k));
      return button;
    }));

    told.textContent = `${count(shown.length)}${ar ? "، " : ", "}`;
    told.append(make("bdi", size(sum(shown))));
    rows = shown.slice(0, 8).map((f, i) => {
      const row = make("li");
      row.style.setProperty("--i", i);
      const end = make("span", f.name.split(".").pop().toUpperCase().slice(0, 4), "end");
      end.style.background = TINTS[f.kind];
      const name = make("span", undefined, "file");
      // The line keeps the direction of the page, whatever language the name is in.
      const line = make("span");
      line.append(make("bdi", f.name.replace(/\.[^.]+$/, "")));
      name.append(line, make("small", f.folder));
      const weight = make("span", undefined, "kb");
      weight.append(make("bdi", size(f.kb)));
      row.append(end, name, make("small", ago(f.days), "ago"), weight);
      return row;
    });
    list.replaceChildren(...rows);
  }

  // ---- what the halo is asked to show
  const TAU = Math.PI * 2;
  const TOP = -TAU / 4;
  const GAP = 0.07;
  const LEAST = 0.085;
  const SETTLE = 1.1;

  function sceneNow() {
    const asked = (f) => !picked.size || picked.has(f.age);
    const all = KINDS.map((_, k) => {
      const of = files.filter((f) => f.kind === k);
      const some = of.filter(asked);
      return { kind: k, n: of.length, kb: sum(of), files: some.length, size: sum(some) };
    }).filter((a) => a.n).sort((a, b) => b.kb - a.kb || b.n - a.n);
    const bytes = all.reduce((t, a) => t + a.kb, 0);
    const part = (a) => Math.max(a.kb / bytes, LEAST);
    const whole = all.reduce((t, a) => t + part(a), 0);
    const gap = all.length > 1 ? GAP : 0;
    let at = TOP;
    const arcs = all.map((a) => {
      const share = part(a) / whole;
      const arc = { ...a, share, from: at + gap / 2, sweep: share * TAU - gap, kept: !picked.size ? 1 : a.size / a.kb };
      at += share * TAU;
      return arc;
    });
    const beads = kind === null ? [] : files.filter((f) => f.kind === kind && asked(f)).slice(0, 8);
    return {
      arcs,
      beads,
      chosen: kind,
      old: picked.size === 2 && picked.has(5) && picked.has(6),
      picking: picked.size > 0,
      files: all.reduce((t, a) => t + a.files, 0),
      size: all.reduce((t, a) => t + a.size, 0),
    };
  }

  // ---- the embers, the same ones every time
  const phone = matchMedia("(max-width: 640px)").matches;
  const EMBERS = phone ? 600 : 1000;
  let seed = 11;
  const chance = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const embers = Array.from({ length: EMBERS }, (_, i) => ({
    place: (i + 0.5) / EMBERS,
    start: chance(),
    across: (chance() + chance() + chance() - 1.5) / 1.5,
    weight: chance(),
    phase: chance() * TAU,
    speed: 0.006 + chance() * 0.012,
    lag: 0.07 + chance() * 0.2,
    rank: chance(),
    along: 0, x: 0, y: 0, light: 0, wide: 0, color: IDLE,
  }));
  const hot = KINDS.map(() => 0);
  let scene = sceneNow();
  let over = null;
  let [time, since, shownCount] = [0, 0, 0];

  const toldArc = () => {
    const k = scene.chosen ?? (over?.kind ?? null);
    return k === null ? undefined : scene.arcs.find((a) => a.kind === k);
  };
  const goal = () => toldArc()?.files ?? scene.files;

  function advance(dt, jump) {
    const ease = (t) => (jump ? 1 : 1 - Math.exp(-dt / t));
    const to = goal();
    shownCount += (to - shownCount) * ease(0.1);
    if (Math.abs(to - shownCount) < 0.6) shownCount = to;
    hot.forEach((h, k) => { hot[k] = h + ((scene.chosen === null && over?.kind === k ? 1 : 0) - h) * ease(0.11); });
    const pointed = scene.chosen === null ? over?.kind ?? null : null;
    let [a, passed] = [0, 0];
    for (const e of embers) {
      while (a + 1 < scene.arcs.length && e.place > passed + scene.arcs[a].share) passed += scene.arcs[a++].share;
      const along = (e.start + time * e.speed) % 1;
      const cameRound = along < e.along;
      e.along = along;
      // Faint at both ends of its arc, so that it can start over unseen.
      const ends = Math.min(1, Math.min(along, 1 - along) * 9);
      let far = 1 + e.across * 0.16 + Math.sin(time * 0.9 + e.phase) * 0.014;
      let light = 0.34 + e.weight * 0.5;
      let wide = (5 + e.weight ** 3 * 19) / 215;
      const here = scene.arcs[a];
      let turn = here.from + along * here.sweep;
      let color = TINTS[here.kind];
      light *= ends;
      far += hot[here.kind] * 0.065;
      light *= 1 + hot[here.kind] * 0.55;
      wide *= 1 + hot[here.kind] * 0.18;
      if (pointed !== null && pointed !== here.kind) light *= 0.42;
      if (scene.chosen === here.kind) {
        turn = TOP + ((e.place - passed) / here.share + time * e.speed * 0.5) * TAU;
        far = 1 + e.across * 0.074;
        light = 0.2 + e.weight * 0.34;
        wide *= 0.8;
      } else if (scene.chosen !== null) {
        far = 1.9 + e.weight * 0.4;
        light = 0;
      } else if (scene.old && e.rank < here.kept) {
        far = 1.27 + e.across * 0.04;
        color = ASH;
        light = 0.55 * ends;
        wide *= 0.82;
      } else if (scene.old) light *= 0.24;
      else if (scene.picking && e.rank >= here.kept) light *= 0.14;
      const [x, y] = [Math.cos(turn) * far, Math.sin(turn) * far];
      const near = ease(e.lag);
      if (cameRound && since >= SETTLE) [e.x, e.y, e.light] = [x, y, 0];
      else {
        e.x += (x - e.x) * near;
        e.y += (y - e.y) * near;
        e.light += (light - e.light) * near;
      }
      e.wide = wide;
      e.color = color;
    }
  }

  // ---- where everything stands
  const pen = canvas.getContext("2d");
  let [width, height] = [1, 1];
  const layout = () => {
    const narrow = width < 560;
    const r = narrow ? Math.min(width * 0.36, height * 0.38) : Math.min(230, Math.max(60, Math.min((width / 2 - 74) / 1.55, (height / 2 - 22) / 1.47)));
    return { x: width / 2, y: height / 2, r, narrow };
  };
  const at = (l, turn, wide, tall) => ({ x: l.x + Math.cos(turn) * wide, y: l.y + Math.sin(turn) * tall });

  // The names of the kinds, moved apart where their arcs are short and close.
  function names(l) {
    if (l.narrow) return [];
    let wide = Math.max(l.r * 1.55, l.r + 80);
    let tall = Math.max(l.r * 1.36, l.r + 30);
    if (scene.old) [wide, tall] = [wide * 1.1, tall * 1.08];
    const all = scene.arcs.filter((a) => a.files).map((a) => ({ arc: a, ...at(l, a.from + a.sweep / 2, wide, tall) }));
    for (const right of [false, true]) {
      const side = all.filter((n) => (n.x >= l.x) === right).sort((a, b) => a.y - b.y);
      for (let i = 1; i < side.length; i++) {
        const [above, below] = [side[i - 1], side[i]];
        if (below.y - above.y < 38 && Math.abs(below.x - above.x) < 110) below.y = above.y + 38;
      }
    }
    return all;
  }
  const bead = (l, i) => {
    const turn = TOP + (i / Math.max(1, scene.beads.length)) * TAU;
    return { turn, ...at(l, turn, l.r, l.r), size: (8 + 16 * Math.sqrt(scene.beads[i].kb / scene.beads[0].kb)) * Math.min(1.1, Math.max(0.6, l.r / 215)) };
  };
  function under(l, x, y) {
    const far = Math.hypot(x - l.x, y - l.y);
    if (scene.chosen !== null) {
      const i = scene.beads.findIndex((_, i) => { const b = bead(l, i); return Math.hypot(b.x - x, b.y - y) < b.size + 10; });
      if (i >= 0) return { bead: i };
      return far < l.r * 0.62 ? { centre: true } : null;
    }
    const named = names(l).find((n) => Math.abs(x - n.x) < 62 && Math.abs(y - n.y) < 20);
    if (named) return { kind: named.arc.kind };
    if (far < l.r * 0.72 || far > l.r * 1.22) return null;
    const turn = (((Math.atan2(y - l.y, x - l.x) - TOP) % TAU) + TAU) % TAU;
    const arc = scene.arcs.filter((a) => a.files).find((a) => { const from = a.from - GAP / 2 - TOP; return turn >= from && turn < from + a.share * TAU; });
    return arc ? { kind: arc.kind } : null;
  }

  // ---- drawing
  const circle = (x, y, r) => { pen.moveTo(x + r, y); pen.arc(x, y, r, 0, TAU); };
  const fill = (x, y, r, colour, alpha = 1) => {
    pen.globalAlpha = alpha;
    pen.fillStyle = colour;
    pen.beginPath();
    circle(x, y, r);
    pen.fill();
    pen.globalAlpha = 1;
  };
  const write = (words, x, y, px, colour, bold, alpha = 1) => {
    pen.globalAlpha = alpha;
    pen.fillStyle = colour;
    pen.font = `${bold ? 600 : 400} ${px}px Plex, "Segoe UI", sans-serif`;
    // Numbers read from the left, and a name takes the way of its first letter.
    pen.direction = /^[^A-Za-z\d]*[\u0600-\u06ff]/.test(words) ? "rtl" : "ltr";
    pen.fillText(words, x, y);
    pen.globalAlpha = 1;
  };
  const short = (words, most) => (words.length > most ? `${words.slice(0, most - 1)}…` : words);
  const lift = (hex) => `rgb(${[1, 3, 5].map((i) => { const v = parseInt(hex.slice(i, i + 2), 16); return Math.round(v + (255 - v) * 0.34); }).join(" ")})`;
  const lifted = new Map([...TINTS, IDLE, ASH].map((c) => [c, lift(c)]));

  // Embers of one colour and brightness are filled together, as one shape.
  function drawEmbers(l) {
    const lots = new Map();
    for (const e of embers) {
      const light = Math.min(1, e.light * 1.45);
      if (light < 0.03) continue;
      const level = Math.ceil(light * 5);
      const key = `${level}${e.color}`;
      let lot = lots.get(key);
      if (!lot) lots.set(key, (lot = { level, color: e.color, parts: [[], [], []] }));
      const [x, y, wide] = [l.x + e.x * l.r, l.y + e.y * l.r, e.wide * l.r];
      if (wide > 8) lot.parts[0].push(x, y, wide * 0.44);
      if (wide > 4.5) lot.parts[1].push(x, y, wide * 0.26);
      lot.parts[2].push(x, y, Math.max(0.9, wide * 0.14));
    }
    for (const { level, color, parts } of [...lots.values()].sort((a, b) => a.level - b.level)) {
      const light = level / 5;
      const shades = [[color, 0.11], [color, 0.3], [lifted.get(color), 0.95]];
      parts.forEach((part, n) => {
        if (!part.length) return;
        pen.globalAlpha = light * shades[n][1];
        pen.fillStyle = shades[n][0];
        pen.beginPath();
        for (let i = 0; i < part.length; i += 3) circle(part[i], part[i + 1], part[i + 2]);
        pen.fill();
      });
    }
    pen.globalAlpha = 1;
  }

  function draw() {
    const scale = Math.min(devicePixelRatio || 1, 2);
    [width, height] = [canvas.clientWidth, canvas.clientHeight];
    if (canvas.width !== Math.round(width * scale) || canvas.height !== Math.round(height * scale)) {
      canvas.width = Math.round(width * scale);
      canvas.height = Math.round(height * scale);
    }
    pen.setTransform(scale, 0, 0, scale, 0, 0);
    pen.clearRect(0, 0, width, height);
    pen.textAlign = "center";
    pen.textBaseline = "middle";
    const l = layout();
    const arc = toldArc();
    pen.strokeStyle = arc ? TINTS[arc.kind] : IDLE;
    for (const [wide, light] of [[0.84, 4], [0.6, 4], [0.4, 5], [0.22, 6]]) {
      pen.globalAlpha = light / 255;
      pen.lineWidth = l.r * wide;
      pen.beginPath();
      pen.arc(l.x, l.y, l.r, 0, TAU);
      pen.stroke();
    }
    pen.globalAlpha = 1;
    drawEmbers(l);
    if (scene.chosen === null) {
      for (const n of names(l)) {
        const on = over?.kind === n.arc.kind;
        const faint = over?.kind !== undefined && !on ? 0.45 : 1;
        write(KINDS[n.arc.kind], n.x, n.y - 9, on ? 16 : 14.5, on ? TINTS[n.arc.kind] : BRIGHT, true, faint);
        write(`${number(n.arc.files)} · ${size(n.arc.size)}`, n.x, n.y + 10, 12, DIM, false, faint);
      }
    } else drawBeads(l);
    middle(l);
  }

  function drawBeads(l) {
    const colour = TINTS[scene.chosen];
    scene.beads.forEach((f, i) => {
      const on = over?.bead === i;
      const b = bead(l, i);
      const r = b.size * (on ? 1.2 : 1);
      for (const [grow, light] of [[2.3, 0.07], [1.7, 0.12], [1.3, 0.2]]) fill(b.x, b.y, r * grow, colour, light);
      fill(b.x, b.y, r, on ? BRIGHT : colour);
      fill(b.x - r * 0.3, b.y - r * 0.3, r * 0.26, "#fff", 0.4);
      if (l.narrow) return;
      const out = l.r * 1.4;
      const place = at(l, b.turn, out * 1.12, out);
      write(short(f.name, 18), place.x, place.y - 8, 13, on ? BRIGHT : INK, true);
      write(size(f.kb), place.x, place.y + 10, 11.5, DIM, false);
    });
  }

  function middle(l) {
    const small = (part, least) => Math.max(l.r * part, least);
    const down = (part) => l.y + l.r * part;
    const f = over?.bead === undefined ? undefined : scene.beads[over.bead];
    if (f) {
      const room = Math.floor(l.r / 8);
      write(short(f.name, Math.max(14, room)), l.x, down(-0.12), small(0.11, 14), INK, true);
      write(size(f.kb), l.x, down(0.09), small(0.16, 18), TINTS[scene.chosen], true);
      write(short(f.folder, Math.max(20, room)), l.x, down(0.3), small(0.072, 12), DIM, false);
      return;
    }
    const arc = toldArc();
    write(number(Math.round(shownCount)), l.x, down(-0.07), small(0.46, 32), BRIGHT, true);
    write(arc ? KINDS[arc.kind] : noun(goal()), l.x, down(0.26), small(0.095, 13), arc ? TINTS[arc.kind] : DIM, true);
    write(size(arc ? arc.size : scene.size), l.x, down(0.42), small(0.08, 12), DIM, false);
  }

  // ---- it drifts while it can be seen, and rests a while after the last touch
  let [seen, inView, running, last, rest, drawn] = [false, false, false, 0, 0, 0];
  function step(now) {
    const dt = Math.min(0.05, (now - last) / 1000 || 0.016);
    const settling = since < SETTLE;
    // Half the frames are enough for embers that only drift.
    if (settling || now - drawn > 30) {
      const passed = settling ? dt : Math.min(0.05, (now - drawn) / 1000);
      time += passed;
      since += passed;
      advance(passed, false);
      draw();
      drawn = now;
    }
    last = now;
    running = inView && (since < SETTLE || now < rest);
    if (running) requestAnimationFrame(step);
  }
  function wake() {
    if (!seen) return;
    if (calm.matches) {
      advance(0, true);
      since = SETTLE;
      draw();
      return;
    }
    rest = performance.now() + 10000;
    if (running || !inView) return;
    running = true;
    last = drawn = performance.now();
    requestAnimationFrame(step);
  }
  function aim() {
    scene = sceneNow();
    since = 0;
    wake();
  }
  const point = (spot) => {
    if (JSON.stringify(spot) === JSON.stringify(over)) return;
    over = spot;
    since = 0;
    canvas.style.cursor = spot ? "pointer" : "";
    wake();
  };
  const spotOf = (event) => {
    const box = canvas.getBoundingClientRect();
    return under(layout(), event.clientX - box.x, event.clientY - box.y);
  };
  canvas.addEventListener("pointermove", (event) => { if (event.pointerType === "mouse") point(spotOf(event)); else wake(); });
  canvas.addEventListener("pointerleave", () => point(null));
  canvas.addEventListener("click", (event) => {
    const spot = spotOf(event);
    if (!spot) return;
    if (spot.bead !== undefined) {
      rows.forEach((row, i) => row.classList.toggle("on", i === spot.bead));
      return;
    }
    over = null;
    pick(picked, spot.centre || kind === spot.kind ? null : spot.kind);
  });
  new ResizeObserver(() => { if (seen) { draw(); wake(); } }).observe(canvas);
  new IntersectionObserver(([entry]) => {
    inView = entry.isIntersecting;
    if (!inView) return;
    seen = true;
    wake();
  }, { threshold: 0.2 }).observe(canvas);
  document.fonts?.ready.then(() => { if (seen) draw(); });
  tell();
})();
