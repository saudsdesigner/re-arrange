// The heaps of coals from the program, alive on the page. `HOLDS` has every file of
// a sample folder: [name, folder, size in KB, days since it changed, kind].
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
  const KINDS = ar ? ["صور", "فيديو", "صوت", "تصميم", "مستندات", "أكواد", "ملفات مضغوطة"] : ["Images", "Video", "Audio", "Design", "Documents", "Code", "Archives"];
  const TINTS = ["#4d8bce", "#ae5a2a", "#1a9883", "#c19438", "#b36681", "#72b06b", "#8368aa"];
  const HEAT = [["#ffedb8", "#ff9a45"], ["#ffd083", "#f5733a"], ["#ffa75c", "#dc4c3a"], ["#f47a4b", "#b0333f"], ["#b94a47", "#74273a"], ["#7a5058", "#4b313b"], ["#6d6469", "#45404a"]];

  const size = (kb) => {
    let unit = 0;
    let n = kb;
    while (n >= 1000 && unit < 2) { n /= 1024; unit++; }
    return `${n < 10 && unit ? n.toFixed(1) : Math.round(n)} ${["KB", "MB", "GB"][unit]}`;
  };
  const count = (n) => {
    if (!ar) return `${n} ${n === 1 ? "file" : "files"}`;
    if (n === 1) return "ملف واحد";
    if (n === 2) return "ملفان";
    const last = n % 100;
    return `${n} ${last >= 3 && last <= 10 ? "ملفات" : last >= 11 ? "ملفًا" : "ملف"}`;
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
  const all = sum(files);
  let picked = new Set();
  let kind = null;

  // ---- the words around the coals
  const make = (tag, text, name) => {
    const el = document.createElement(tag);
    if (text !== undefined) el.textContent = text;
    if (name) el.className = name;
    return el;
  };
  const heaps = NAMES.map(([long, short], age) => {
    const button = make("button");
    button.type = "button";
    const weight = make("bdi", size(sum(files.filter((f) => f.age === age))));
    button.append(make("span", long, "long"), make("span", short, "short"), weight);
    button.addEventListener("click", () => pick(picked.size === 1 && picked.has(age) ? [] : [age]));
    button.addEventListener("pointerenter", () => { hover = age; wake(); });
    button.addEventListener("pointerleave", () => { hover = null; wake(); });
    ages.append(button);
    return button;
  });
  old.addEventListener("click", () => pick(old.getAttribute("aria-pressed") === "true" ? [] : [5, 6]));

  function pick(some, of = kind) {
    picked = new Set(some);
    // A kind that is not in the heap would leave an empty list.
    kind = files.some((f) => f.kind === of && (!picked.size || picked.has(f.age))) ? of : null;
    tell();
    wake();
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
    list.replaceChildren(...shown.slice(0, 7).map((f, i) => {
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
    }));
  }

  // ---- the coals themselves
  const chance = (a, b, c) => {
    let x = Math.imul(a, 73856093) ^ Math.imul(b, 19349663) ^ Math.imul(c, 83492791) ^ 0x9e3779b9;
    x = Math.imul(x ^ (x >>> 15), 0x2c1b3c6d);
    x = Math.imul(x ^ (x >>> 12), 0x297a2d39);
    return ((x ^ (x >>> 15)) & 0xffff) / 65535;
  };
  const rgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
  const mix = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
  const css = (c, a = 1) => `rgb(${c.map(Math.round).join(" ")} / ${a})`;
  const heat = HEAT.map((pair) => pair.map(rgb));
  const LIVE = ["#fff4d2", "#ffae55"].map(rgb);

  // The same order as in the program: from the middle outwards and up, and each
  // coal rests on the two below it, so none ever moves for a later one.
  const STEEP = 1.25;
  // Fewer and larger coals where there is little room.
  const TOTAL = matchMedia("(max-width: 640px)").matches ? 90 : 200;
  const PLACES = (() => {
    const SIDE = 14;
    const places = [];
    let below = [];
    for (let row = 0; row < 20; row++) {
      const turns = [];
      for (let column = -SIDE; column <= SIDE; column++) {
        const i = column + SIDE;
        const x = column + 0.5 * (row % 2);
        const own = row * 0.866 + Math.abs(x) * STEEP + chance(places.length, 3, 9) * 1.5;
        const other = row % 2 ? i + 1 : i - 1;
        const turn = row ? Math.max(own, Math.max(below[i], below[other] ?? Infinity) + 0.01) : own;
        turns.push(turn);
        places.push({ turn, x, y: 0.46 + row * 0.866 });
      }
      below = turns;
    }
    return places.filter((p) => p.turn < Infinity).sort((a, b) => a.turn - b.turn);
  })();

  const coals = NAMES.map((_, age) => { const kb = sum(files.filter((f) => f.age === age)); return kb ? Math.max(1, Math.round((kb / all) * TOTAL)) : 0; });
  const lit = () => coals.map((_, age) => {
    if (kind === null) return 1;
    const here = files.filter((f) => f.age === age);
    return sum(here.filter((f) => f.kind === kind)) / (sum(here) || 1);
  });
  const now = { coals: coals.map(() => 0), strong: coals.map(() => 1), lit: coals.map(() => 1), warm: coals.map(() => 0), blow: 0 };
  let [seen, hover, running, last] = [false, null, false, 0];
  const at = { x: 0, y: 0, on: false };
  let sparks = [];
  const pen = canvas.getContext("2d");

  const slotOf = (age) => (ar ? AGES - 1 - age : age);
  // The heaps stand on the columns of the buttons under them, wherever those are.
  let room = { pad: 0, gap: 0, foot: 0, wide: 1 };
  const measure = () => {
    const style = getComputedStyle(ages);
    const [pad, gap] = [parseFloat(style.paddingLeft), parseFloat(style.columnGap)];
    room = { pad, gap, foot: ages.offsetHeight, wide: (canvas.clientWidth - 2 * pad - (AGES - 1) * gap) / AGES };
  };
  const middle = (age) => room.pad + slotOf(age) * (room.wide + room.gap) + room.wide / 2;

  function draw() {
    const { clientWidth: width, clientHeight: height } = canvas;
    const scale = Math.min(devicePixelRatio || 1, 2);
    if (canvas.width !== Math.round(width * scale) || canvas.height !== Math.round(height * scale)) {
      canvas.width = Math.round(width * scale);
      canvas.height = Math.round(height * scale);
    }
    pen.setTransform(scale, 0, 0, scale, 0, 0);
    pen.clearRect(0, 0, width, height);
    const { wide } = room;
    const floor = height - room.foot - 12;
    const tall = Math.sqrt(Math.max(...coals) * STEEP * 0.866) + 1.2;
    const across = Math.min((wide * 0.94 * STEEP) / (2 * tall), (floor - 18) / tall, 21);

    pen.globalCompositeOperation = "lighter";
    for (let age = 0; age < AGES; age++) {
      const warmth = Math.max(0, 1 - age / 4.6) * now.strong[age] * now.lit[age] * Math.min(1, now.coals[age] / 12) + now.warm[age] * 0.5;
      if (warmth < 0.01) continue;
      const reach = (wide + room.gap) * (0.7 + 0.5 * Math.min(1, now.coals[age] / 50));
      const glow = pen.createRadialGradient(middle(age), floor - across * 2, 0, middle(age), floor - across * 2, reach);
      glow.addColorStop(0, `rgb(255 84 20 / ${0.34 * warmth})`);
      glow.addColorStop(0.45, `rgb(214 52 24 / ${0.13 * warmth})`);
      glow.addColorStop(1, "rgb(160 30 30 / 0)");
      pen.fillStyle = glow;
      pen.fillRect(middle(age) - reach, 0, 2 * reach, height);
    }
    pen.globalCompositeOperation = "source-over";

    for (let age = 0; age < AGES; age++) {
      const x0 = middle(age);
      pen.fillStyle = `rgb(255 207 148 / ${0.1 + 0.16 * now.strong[age] + 0.3 * now.warm[age]})`;
      pen.fillRect(x0 - wide / 2, floor + 3, wide, 2);
      const lies = now.coals[age];
      const lying = PLACES.slice(0, Math.ceil(lies)).map((_, i) => i).sort((a, b) => PLACES[b].y - PLACES[a].y);
      for (const i of lying) {
        const come = Math.min(1, lies - i);
        const place = PLACES[i];
        const x = x0 + place.x * across;
        const y = floor - place.y * across - (1 - come) * 26;
        const lights = i < now.lit[age] * coals[age] + 0.01 ? 1 : 0.2;
        // The breath of the pointer brings even ash back to life.
        const breath = now.blow * Math.exp(-((x - at.x) ** 2 + (y - at.y) ** 2) / 2600);
        const alive = Math.min(1, breath + now.warm[age] * 0.22);
        const shade = 0.82 + 0.3 * chance(age, i, 5);
        const heart = mix(heat[age][0], LIVE[0], alive).map((v) => Math.min(255, v * shade));
        const crust = mix(heat[age][1], LIVE[1], alive * 0.9).map((v) => Math.min(255, v * shade));
        const strength = come * Math.max(now.strong[age] * (0.25 + 0.75 * lights), alive * 0.9);
        shape(x, y, across * 0.56, age, i, css(crust, strength));
        shape(x - across * 0.03, y - across * 0.06, across * 0.33, age, i + 500, css(heart, strength * 0.92));
      }
    }
    pen.globalCompositeOperation = "lighter";
    for (const s of sparks) {
      pen.fillStyle = `rgb(255 ${150 + 70 * s.life} 80 / ${s.life})`;
      pen.beginPath();
      pen.arc(s.x, s.y, 1.1 + s.life, 0, 7);
      pen.fill();
    }
    pen.globalCompositeOperation = "source-over";
  }

  function shape(x, y, radius, age, i, colour) {
    const turn = chance(age, i, 1) * 6.283;
    pen.fillStyle = colour;
    pen.beginPath();
    for (let k = 0; k < 7; k++) {
      const a = turn + ((k + 0.45 * (chance(age * 31 + k, i, 2) - 0.5)) * 6.283) / 7;
      const r = radius * (0.9 + 0.16 * chance(age * 17 + k, i, 3));
      pen.lineTo(x + Math.cos(a) * r, y + Math.sin(a) * r);
    }
    pen.fill();
  }

  function step(time) {
    const dt = Math.min(0.05, (time - last) / 1000 || 0.016);
    last = time;
    let moves = false;
    const ease = (from, to, pace, least) => {
      const next = calm.matches ? to : from + (to - from) * (1 - Math.exp(-dt / pace));
      if (Math.abs(to - next) <= least) return to;
      moves = true;
      return next;
    };
    const want = lit();
    for (let age = 0; age < AGES; age++) {
      now.coals[age] = ease(now.coals[age], seen ? coals[age] : 0, 0.32 + age * 0.05, 0.04);
      now.strong[age] = ease(now.strong[age], !picked.size || picked.has(age) ? 1 : 0.24, 0.09, 0.01);
      now.lit[age] = ease(now.lit[age], want[age], 0.12, 0.004);
      now.warm[age] = ease(now.warm[age], hover === age ? 1 : 0, 0.11, 0.01);
    }
    now.blow = ease(now.blow, at.on ? 1 : 0, 0.16, 0.01);
    sparks = sparks.filter((s) => {
      s.life -= dt * s.fade;
      s.x += (s.drift + Math.sin(s.life * 9 + s.drift) * 14) * dt;
      s.y -= s.rise * dt;
      return s.life > 0;
    });
    draw();
    running = moves || sparks.length > 0;
    if (running) requestAnimationFrame(step);
  }
  function wake() {
    if (running) return;
    running = true;
    last = performance.now();
    requestAnimationFrame(step);
  }

  const under = (event) => {
    const box = canvas.getBoundingClientRect();
    [at.x, at.y] = [event.clientX - box.x, event.clientY - box.y];
    const slot = Math.min(AGES - 1, Math.max(0, Math.floor((at.x - room.pad + room.gap / 2) / (room.wide + room.gap))));
    return ar ? AGES - 1 - slot : slot;
  };
  canvas.addEventListener("pointermove", (event) => {
    hover = under(event);
    at.on = event.pointerType === "mouse";
    wake();
  });
  canvas.addEventListener("pointerleave", () => { [hover, at.on] = [null, false]; wake(); });
  canvas.addEventListener("click", (event) => {
    const age = under(event);
    if (event.pointerType === "mouse") hover = age;
    if (!calm.matches) {
      for (let i = 0; i < 16 - age * 2; i++) sparks.push({ x: at.x + (Math.random() - 0.5) * 50, y: at.y, life: 1, fade: 0.7 + Math.random(), rise: 40 + Math.random() * 90, drift: (Math.random() - 0.5) * 60 });
    }
    pick(picked.size === 1 && picked.has(age) ? [] : [age]);
  });
  new ResizeObserver(() => { measure(); wake(); }).observe(canvas);
  new IntersectionObserver(([entry], watch) => {
    if (!entry.isIntersecting) return;
    seen = true;
    watch.disconnect();
    wake();
  }, { threshold: 0.35 }).observe(canvas);
  tell();
  measure();
})();
