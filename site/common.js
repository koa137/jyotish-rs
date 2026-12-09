// Shared by every page: the phone menu, the starfield, and the download
// buttons (each with its VirusTotal badge) wherever the page has them.

// Phone menu: ☰ opens the links; picking one (or tapping elsewhere) closes it.
(() => {
  const nav = document.querySelector("nav");
  const btn = nav.querySelector(".menu-btn");
  const set = (open) => { nav.classList.toggle("open", open); btn.setAttribute("aria-expanded", String(open)); };
  btn.addEventListener("click", (e) => { e.stopPropagation(); set(!nav.classList.contains("open")); });
  nav.querySelectorAll(".navlinks a").forEach((a) => a.addEventListener("click", () => set(false)));
  document.addEventListener("click", (e) => { if (!nav.contains(e.target)) set(false); });
  addEventListener("keydown", (e) => { if (e.key === "Escape") set(false); });
})();

// Twinkling starfield, drifting gently against the scroll.
(() => {
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const cv = document.getElementById("stars"), ctx = cv.getContext("2d");
  let stars = [], dpr = 1;
  const size = () => {
    dpr = Math.min(devicePixelRatio || 1, 2);
    cv.width = innerWidth * dpr; cv.height = innerHeight * dpr;
    stars = Array.from({ length: Math.round((innerWidth * innerHeight) / 5200) }, () => ({
      x: Math.random(), y: Math.random(), r: Math.random() * 1.1 + 0.35,
      tw: 0.4 + Math.random() * 1.6, ph: Math.random() * 6.28, depth: 0.02 + Math.random() * 0.08,
      warm: Math.random() < 0.12,
    }));
  };
  const draw = (t) => {
    ctx.clearRect(0, 0, cv.width, cv.height);
    for (const s of stars) {
      const y = (((s.y * cv.height - scrollY * dpr * s.depth) % cv.height) + cv.height) % cv.height;
      const a = still ? 0.55 : 0.25 + 0.6 * (0.5 + 0.5 * Math.sin((t / 1000) * s.tw + s.ph));
      ctx.fillStyle = s.warm ? `rgba(240,194,123,${a})` : `rgba(220,214,255,${a})`;
      ctx.beginPath(); ctx.arc(s.x * cv.width, y, s.r * dpr, 0, 6.283); ctx.fill();
    }
    if (!still) requestAnimationFrame(draw);
  };
  size(); addEventListener("resize", size); requestAnimationFrame(draw);
  if (still) addEventListener("scroll", () => requestAnimationFrame(draw), { passive: true });
})();

// Download buttons: the visitor's OS first and highlighted, linked straight
// to the latest release's installers (else to the release page).
(() => {
  const btns = { mac: document.querySelector('.dl[data-os="mac"]'), win: document.querySelector('.dl[data-os="win"]') };
  if (!btns.mac || !btns.win) return;
  const ua = navigator.userAgent;
  // iPadOS reports itself as a Mac; touch tells them apart.
  const phone = /iPhone|iPad|iPod|Android/.test(ua) || (/Mac/.test(ua) && navigator.maxTouchPoints > 1);
  const os = phone ? null : /Mac/.test(ua) ? "mac" : /Windows/.test(ua) ? "win" : null;
  // On a phone or tablet: say it's a desktop app, and offer to send the link on.
  const note = document.getElementById("mobile-note");
  if (phone && note) {
    note.hidden = false;
    const share = note.querySelector("button");
    const url = location.origin + location.pathname;
    share.addEventListener("click", async () => {
      try {
        if (navigator.share) await navigator.share({ title: "jyotish-rs", text: "Download jyotish-rs for macOS or Windows", url });
        else {
          await navigator.clipboard.writeText(url);
          share.textContent = "Link copied";
        }
      } catch {
        /* the share sheet was dismissed */
      }
    });
    if (!navigator.share) share.textContent = "Copy link";
  }
  if (os) {
    btns[os].classList.add("primary");
    const item = btns[os].closest(".dl-item");
    item.parentNode.prepend(item);
  }
  fetch("https://api.github.com/repos/koa137/jyotish-rs-releases/releases/latest")
    .then((r) => (r.ok ? r.json() : Promise.reject(r.status)))
    .then((rel) => {
      const find = (re) => rel.assets.find((a) => re.test(a.name))?.browser_download_url;
      const mac = find(/\.dmg$/), win = find(/-setup\.exe$/);
      if (mac) btns.mac.href = mac;
      if (win) btns.win.href = win;
      // Under each button, its installer's VirusTotal report (found by the
      // SHA-256 GitHub publishes) and the result the release workflow
      // wrote into the notes ("N of M engines flagged it").
      const shield = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><path d="M9 12l2 2 4-4"/></svg>';
      const badge = (re, id) => {
        const asset = rel.assets.find((a) => re.test(a.name));
        const sha = asset?.digest?.replace(/^sha256:/, "");
        if (!sha) return;
        const el = document.getElementById(id);
        el.href = "https://www.virustotal.com/gui/file/" + sha;
        const m = new RegExp(sha + "\\)\\s*\\|\\s*(\\d+) of (\\d+) engines").exec(rel.body || "");
        if (!m) {
          el.classList.add("plain");
          el.innerHTML = shield + "Scanned on VirusTotal";
        } else if (m[1] === "0") {
          el.innerHTML = shield + "Clean on VirusTotal · <b>0/" + m[2] + "</b>";
          el.title = "No antivirus engine on VirusTotal flagged this installer. Click for the report.";
        } else {
          el.classList.add("warn");
          el.innerHTML = shield + "<b>" + m[1] + "/" + m[2] + "</b> flagged on VirusTotal";
          el.title = "Unsigned installers are sometimes flagged by a few engines. Click for the full report.";
        }
        el.hidden = false;
      };
      badge(/\.dmg$/, "vt-mac");
      badge(/-setup\.exe$/, "vt-win");
      document.getElementById("dl-version").textContent = "Version " + rel.tag_name.replace(/^v/, "");
    })
    .catch(() => {});
})();
