import { delegateEvents as Pt, template as k, insert as d, createComponent as M, setAttribute as a, effect as Y, style as Ct, memo as Lt, mergeProps as Mt, className as Ot } from "solid-js/web";
import { Show as et, For as E } from "solid-js";
// Local extension of vedic-astrology-chart-solid 1.2.3 (MIT): preserve the
// true planet longitude for display while choosing its house from real cusps.
import { houseFromCusps } from "../lib/houses";
const $t = [
  "Aries",
  "Taurus",
  "Gemini",
  "Cancer",
  "Leo",
  "Virgo",
  "Libra",
  "Scorpio",
  "Sagittarius",
  "Capricorn",
  "Aquarius",
  "Pisces"
], kt = [
  "Ashwini",
  "Bharani",
  "Krittika",
  "Rohini",
  "Mrigashira",
  "Ardra",
  "Punarvasu",
  "Pushya",
  "Ashlesha",
  "Magha",
  "Purva Phalguni",
  "Uttara Phalguni",
  "Hasta",
  "Chitra",
  "Swati",
  "Vishakha",
  "Anuradha",
  "Jyeshtha",
  "Moola",
  "Purva Ashadha",
  "Uttara Ashadha",
  "Shravana",
  "Dhanishta",
  "Shatabhisha",
  "Purva Bhadrapada",
  "Uttara Bhadrapada",
  "Revati"
];
function Ht(t) {
  const s = Math.floor(t / 30);
  return $t[s] || $t[0];
}
function le(t, s) {
  let i = Math.floor((t - s + 360) / 30) + 1;
  return i > 12 && (i -= 12), i < 1 && (i += 12), i;
}
function se(t) {
  const s = Math.floor(t / 13.333333);
  return kt[s] || kt[0];
}
function dt(t) {
  for (; t < 0; ) t += 360;
  for (; t >= 360; ) t -= 360;
  return t;
}
const lt = (t) => {
  const s = {}, i = {};
  return Object.entries(t).forEach(([f, r]) => {
    typeof r == "number" ? (s[f] = r, i[f] = !1) : (s[f] = r.position, i[f] = r.isRetrograde || !1);
  }), { positions: s, retrogradeInfo: i };
};
function Rt(t, s, i = !1, f = !1, r = s, cusps) {
  const { positions: l } = lt(t), n = [], V = Math.floor(s / 30) * 30;
  for (let m = 1; m <= 12; m++) {
    const J = dt(V + (m - 1) * 30);
    n.push({
      number: m,
      sign: Ht(J),
      planets: []
    });
  }
  return Object.entries(l).forEach(([m, J]) => {
    if (J === void 0) return;
    let W = J;
    m === "Ketu" && !i && (W = dt(l.Rahu + 180));
    let h;
    if (cusps) {
      h = (houseFromCusps(W, cusps) - houseFromCusps(s, cusps) + 12) % 12 + 1;
    } else if (f) {
      const u = (v) => Math.floor(dt(v - r + 15) / 30);
      h = (u(W) - u(s) + 12) % 12 + 1;
    } else {
      const u = Math.floor(W / 30) * 30, v = Math.floor(V / 30);
      h = (Math.floor(u / 30) - v + 12) % 12 + 1;
    }
    const I = n.find((u) => u.number === h);
    I && I.planets.push(m);
  }), n;
}
function Dt(t) {
  return {
    Sun: "☉",
    Moon: "☽",
    Mars: "♂",
    Mercury: "☿",
    Jupiter: "♃",
    Venus: "♀",
    Saturn: "♄",
    Rahu: "☊",
    Ketu: "☋",
    Uranus: "♅",
    Neptune: "♆",
    Pluto: "♇"
  }[t] || t.substring(0, 1);
}
function _t(t) {
  return {
    Sun: "Su",
    Moon: "Mo",
    Mars: "Ma",
    Mercury: "Me",
    Jupiter: "Ju",
    Venus: "Ve",
    Saturn: "Sa",
    Rahu: "Ra",
    Ketu: "Ke",
    Uranus: "Ur",
    Neptune: "Ne",
    Pluto: "Pl"
  }[t] || t.substring(0, 1);
}
const ht = (t, s, i, f = !0) => {
  const r = s === "symbols" ? Dt(t) : _t(t);
  if (!i || !f)
    return r;
  const { retrogradeInfo: l } = lt(i);
  return l[t], r;
};
function Kt(t) {
  const s = t % 30, i = Math.floor(s), f = Math.floor((s - i) * 60);
  return f >= 60 ? `${i + 1}°00'` : `${i}°${f.toString().padStart(2, "0")}'`;
}
const gt = (t, s, i = !1, f = !0) => {
  const { positions: r, retrogradeInfo: l } = lt(s);
  let n = r[t];
  t === "Ketu" && !i && (n = dt(r.Rahu + 180));
  const V = Kt(n), m = l[t];
  return f && m ? `${V}` : V;
}, vt = (t) => {
  const s = Math.floor(t % 30), i = Math.floor((t % 30 - s) * 60);
  return `${s}°${i.toString().padStart(2, "0")}'`;
}, ft = (t) => {
  const s = [
    "Ari",
    "Tau",
    "Gem",
    "Can",
    "Leo",
    "Vir",
    "Lib",
    "Sco",
    "Sag",
    "Cap",
    "Aqu",
    "Pis"
  ], i = Math.floor(t / 30);
  return s[i] || "Ari";
};
var Bt = /* @__PURE__ */ k("<svg class=vedic-chart-svg><rect fill=none class=chart-border></rect><g class=chart-lines><g class=diamond-lines><line></line><line></line><line></line><line></line></g><g class=diagonal-lines><line></line><line>"), Tt = /* @__PURE__ */ k("<svg><text text-anchor=middle class=house-label></svg>", !1, !0, !1), Yt = /* @__PURE__ */ k("<svg><g></svg>", !1, !0, !1), Ft = /* @__PURE__ */ k("<svg><text text-anchor=start><tspan class=planet-symbol></tspan><tspan class=planet-details> <!> </svg>", !1, !0, !1), zt = /* @__PURE__ */ k("<svg><tspan class=planet-details> </svg>", !1, !0, !1), Vt = /* @__PURE__ */ k("<svg><text text-anchor=middle><tspan></svg>", !1, !0, !1), Wt = /* @__PURE__ */ k("<svg><text text-anchor=start class=ascendant-text><tspan>ASC</tspan><tspan class=planet-details> <!> </svg>", !1, !0, !1);
let ot;
function It(t, s) {
  return ot === void 0 && (ot = typeof document < "u" ? document.createElement("canvas").getContext("2d") : null), ot ? (ot.font = s, ot.measureText(t).width) : t.length * 7;
}
const jt = "bold 12px Arial, sans-serif", Nt = "10px Arial, sans-serif", At = (t, s) => It(t, jt) + It(s, Nt), Ut = (t) => {
  const s = () => Rt(
    t.planets,
    t.ascendant,
    t.allowKetuOverride || !1,
    t.bhavaChalit || !1,
    // Fix Bhava Chalit cusps to the natal ascendant so rotating the lagna
    // renumbers houses without moving planets between physical bhavas.
    t.lagnaMarker ?? t.ascendant,
    t.houseCusps
  ), i = (c) => {
    const {
      positions: y
    } = lt(t.planets);
    return c === "Ketu" && !t.allowKetuOverride ? ((y.Rahu ?? 0) + 180) % 360 : y[c] ?? 0;
  }, f = (c) => Ht(i(c)), r = () => (t.width || 600) / 2, l = () => (t.height || 600) / 2, n = () => Math.min(t.width || 600, t.height || 600), V = () => Math.floor(t.ascendant / 30) + 1, m = (c) => (V() - 1 + c - 1) % 12 + 1, J = () => [
    // 1st house
    {
      num: 1,
      x: r(),
      y: l() - n() * 0.025,
      // was 0.02
      label: m(1).toString()
    },
    // 2nd house
    {
      num: 2,
      x: r() - n() * 0.25,
      // was 0.2
      y: l() - n() * 0.275,
      // was 0.22
      label: m(2).toString()
    },
    // 3rd house
    {
      num: 3,
      x: r() - n() * 0.2875,
      // was 0.23
      y: l() - n() * 0.24,
      // was 0.192
      label: m(3).toString()
    },
    // 4th house
    {
      num: 4,
      x: r() - n() * 0.0375,
      // was 0.03
      y: l() + n() * 0.01,
      // was 0.008
      label: m(4).toString()
    },
    // 5th house
    {
      num: 5,
      x: r() - n() * 0.2875,
      // was 0.23
      y: l() + n() * 0.2625,
      // was 0.21
      label: m(5).toString()
    },
    // 6th house
    {
      num: 6,
      x: r() - n() * 0.25,
      // was 0.2
      y: l() + n() * 0.3,
      // was 0.24
      label: m(6).toString()
    },
    // 7th house
    {
      num: 7,
      x: r(),
      y: l() + n() * 0.05,
      // was 0.04
      label: m(7).toString()
    },
    // 8th house
    {
      num: 8,
      x: r() + n() * 0.25,
      // was 0.2
      y: l() + n() * 0.3,
      // was 0.24
      label: m(8).toString()
    },
    // 9th house
    {
      num: 9,
      x: r() + n() * 0.2875,
      // was 0.23
      y: l() + n() * 0.2625,
      // was 0.21
      label: m(9).toString()
    },
    // 10th house
    {
      num: 10,
      x: r() + n() * 0.0375,
      // was 0.03
      y: l() + n() * 0.01,
      // was 0.008
      label: m(10).toString()
    },
    // 11th house
    {
      num: 11,
      x: r() + n() * 0.2875,
      // was 0.23
      y: l() - n() * 0.24,
      // was 0.192
      label: m(11).toString()
    },
    // 12th house
    {
      num: 12,
      x: r() + n() * 0.25,
      // was 0.2
      y: l() - n() * 0.275,
      // was 0.22
      label: m(12).toString()
    }
  ], W = () => [
    // 1st house
    {
      num: 1,
      x: r(),
      y: l() - n() * 0.25
    },
    // was 0.2
    // 2nd house
    {
      num: 2,
      x: r() - n() * 0.25,
      y: l() - n() * 0.3875
    },
    // was 0.31
    // 3rd house
    {
      num: 3,
      x: r() - n() * 0.4,
      y: l() - n() * 0.24
    },
    // was 0.32, 0.192
    // 4th house
    {
      num: 4,
      x: r() - n() * 0.25,
      y: l() + n() * 0.01
    },
    // was 0.2, 0.008
    // 5th house
    {
      num: 5,
      x: r() - n() * 0.4,
      y: l() + n() * 0.2625
    },
    // was 0.32, 0.21
    // 6th house
    {
      num: 6,
      x: r() - n() * 0.25,
      y: l() + n() * 0.4
    },
    // was 0.2, 0.32
    // 7th house
    {
      num: 7,
      x: r(),
      y: l() + n() * 0.2625
    },
    // was 0.21
    // 8th house
    {
      num: 8,
      x: r() + n() * 0.25,
      y: l() + n() * 0.4
    },
    // was 0.2, 0.32
    // 9th house
    {
      num: 9,
      x: r() + n() * 0.4,
      y: l() + n() * 0.2625
    },
    // was 0.32, 0.21
    // 10th house
    {
      num: 10,
      x: r() + n() * 0.25,
      y: l() + n() * 0.01
    },
    // was 0.2, 0.008
    // 11th house
    {
      num: 11,
      x: r() + n() * 0.4,
      y: l() - n() * 0.24
    },
    // was 0.32, 0.192
    // 12th house
    {
      num: 12,
      x: r() + n() * 0.25,
      y: l() - n() * 0.3875
    }
    // was 0.2, 0.31
  ], h = () => t.lagnaMarker ?? t.ascendant, I = (c) => Math.floor((c % 360 + 360) % 360 / 30), u = (c) => (I(c) - I(t.ascendant) + 12) % 12 + 1, v = (c) => (t.customMarkers ?? []).filter((y) => u(y.position) === c), o = () => t.houseCusps ? (houseFromCusps(h(), t.houseCusps) - houseFromCusps(t.ascendant, t.houseCusps) + 12) % 12 + 1 : (I(h()) - I(t.ascendant) + 12) % 12 + 1, P = (c) => ht(c, t.planetDisplayMode || "symbols", t.planets, t.showRetrograde ?? !0), F = (c) => ` ${f(c).substring(0, 3)} ${gt(c, t.planets, t.allowKetuOverride || !1, t.showRetrograde ?? !0)}`, B = (c) => {
    const y = W().find((w) => w.num === c.number);
    if (!y) return 0;
    let $ = 0;
    for (const w of c.planets)
      $ = Math.max($, At(P(w), F(w)));
    if (c.number === o()) {
      const w = ` ${ft(h())} ${vt(h())}`;
      $ = Math.max($, At("ASC", w));
    }
    const O = n(), g = O * 0.015, S = r() - O * 0.5 + g, x = r() + O * 0.5 - g;
    return Math.min(Math.max(y.x - $ / 2, S), x - $);
  };
  return (() => {
    var c = Bt(), y = c.firstChild, $ = y.nextSibling, O = $.firstChild, g = O.firstChild, S = g.nextSibling, x = S.nextSibling, w = x.nextSibling, D = O.nextSibling, j = D.firstChild, X = j.nextSibling;
    return d(c, M(et, {
      get when() {
        return t.showHouseLabels ?? !0;
      },
      get children() {
        return M(E, {
          get each() {
            return J();
          },
          children: ({
            x: e,
            y: b,
            label: C
          }) => (() => {
            var A = Tt();
            return A.$$contextmenu = (L) => {
              if (!t.onSelectLagna) return;
              L.preventDefault();
              const G = (h() % 30 + 30) % 30;
              t.onSelectLagna((parseInt(C, 10) - 1) * 30 + G);
            }, a(A, "x", e), a(A, "y", b), d(A, C), Y((L) => Ct(A, t.onSelectLagna ? {
              cursor: "context-menu"
            } : void 0, L)), A;
          })()
        });
      }
    }), null), d(c, M(E, {
      get each() {
        return s();
      },
      children: (e) => {
        const b = W().find((K) => K.num === e.number), C = e.number === o(), A = v(e.number), L = 18, G = e.planets.length + (C ? 1 : 0), Z = () => ((b == null ? void 0 : b.y) ?? 0) - (G - 1) * L / 2, _ = () => (b == null ? void 0 : b.x) ?? r(), nt = () => e.planets.length > 0 || C ? Z() - L : (b == null ? void 0 : b.y) ?? l();
        return M(et, {
          get when() {
            return b && (e.planets.length > 0 || A.length > 0);
          },
          get children() {
            var K = Yt();
            return d(K, M(E, {
              get each() {
                return e.planets;
              },
              children: (H, N) => {
                const {
                  positions: z,
                  retrogradeInfo: at
                } = lt(t.planets), R = at[H], Q = ["planet-text", `planet-${H.toLowerCase()}`, R ? "retrograde" : ""].filter(Boolean).join(" "), p = B(e), tt = () => {
                  const T = C ? N() + 1 : N();
                  return Z() + T * L;
                };
                return (() => {
                  var T = Ft(), st = T.firstChild, rt = st.nextSibling, ct = rt.firstChild, it = ct.nextSibling;
                  return it.nextSibling, T.$$contextmenu = (U) => {
                    const q = z[H];
                    !t.onSelectLagna || q === void 0 || (U.preventDefault(), t.onSelectLagna(q));
                  }, a(T, "x", p), a(T, "class", Q), d(st, () => ht(H, t.planetDisplayMode || "symbols", t.planets, t.showRetrograde ?? !0)), d(rt, () => f(H).substring(0, 3), it), d(rt, () => gt(H, t.planets, t.allowKetuOverride || !1, t.showRetrograde ?? !0), null), Y((U) => {
                    var q = tt(), ut = t.onSelectLagna ? {
                      cursor: "context-menu"
                    } : void 0;
                    return q !== U.e && a(T, "y", U.e = q), U.t = Ct(T, ut, U.t), U;
                  }, {
                    e: void 0,
                    t: void 0
                  }), T;
                })();
              }
            }), null), d(K, M(E, {
              each: A,
              children: (H, N) => (() => {
                var z = Vt(), at = z.firstChild;
                return d(at, () => H.label), d(z, M(et, {
                  get when() {
                    return H.details;
                  },
                  get children() {
                    var R = zt();
                    return R.firstChild, d(R, () => H.details, null), R;
                  }
                }), null), Y((R) => {
                  var Q = _() + (N() - (A.length - 1) / 2) * 24, p = nt(), tt = `custom-marker-text ${H.className ?? ""}`.trim();
                  return Q !== R.e && a(z, "x", R.e = Q), p !== R.t && a(z, "y", R.t = p), tt !== R.a && a(z, "class", R.a = tt), R;
                }, {
                  e: void 0,
                  t: void 0,
                  a: void 0
                }), z;
              })()
            }), null), K;
          }
        });
      }
    }), null), d(c, M(et, {
      get when() {
        const e = s().find((C) => C.number === o()), b = W().find((C) => C.num === o());
        return e && b;
      },
      get children() {
        return (() => {
          const e = s().find((_) => _.number === o()), b = W().find((_) => _.num === o()), L = (e.planets.length + 1 - 1) * 18, G = b.y - L / 2, Z = B(e);
          return (() => {
            var _ = Wt(), nt = _.firstChild, K = nt.nextSibling, H = K.firstChild, N = H.nextSibling;
            return N.nextSibling, a(_, "x", Z), a(_, "y", G), d(K, () => ft(h()), N), d(K, () => vt(h()), null), _;
          })();
        })();
      }
    }), null), Y((e) => {
      var b = t.width || 600, C = t.height || 600, A = `0 0 ${t.width || 600} ${t.height || 600}`, L = r() - n() * 0.5, G = l() - n() * 0.5, Z = n() * 1, _ = n() * 1, nt = r() - n() * 0.5, K = l(), H = r(), N = l() - n() * 0.5, z = r(), at = l() - n() * 0.5, R = r() + n() * 0.5, Q = l(), p = r() + n() * 0.5, tt = l(), T = r(), st = l() + n() * 0.5, rt = r(), ct = l() + n() * 0.5, it = r() - n() * 0.5, U = l(), q = r() - n() * 0.5, ut = l() - n() * 0.5, mt = r() + n() * 0.5, xt = l() + n() * 0.5, bt = r() - n() * 0.5, St = l() + n() * 0.5, yt = r() + n() * 0.5, wt = l() - n() * 0.5;
      return b !== e.e && a(c, "width", e.e = b), C !== e.t && a(c, "height", e.t = C), A !== e.a && a(c, "viewBox", e.a = A), L !== e.o && a(y, "x", e.o = L), G !== e.i && a(y, "y", e.i = G), Z !== e.n && a(y, "width", e.n = Z), _ !== e.s && a(y, "height", e.s = _), nt !== e.h && a(g, "x1", e.h = nt), K !== e.r && a(g, "y1", e.r = K), H !== e.d && a(g, "x2", e.d = H), N !== e.l && a(g, "y2", e.l = N), z !== e.u && a(S, "x1", e.u = z), at !== e.c && a(S, "y1", e.c = at), R !== e.w && a(S, "x2", e.w = R), Q !== e.m && a(S, "y2", e.m = Q), p !== e.f && a(x, "x1", e.f = p), tt !== e.y && a(x, "y1", e.y = tt), T !== e.g && a(x, "x2", e.g = T), st !== e.p && a(x, "y2", e.p = st), rt !== e.b && a(w, "x1", e.b = rt), ct !== e.T && a(w, "y1", e.T = ct), it !== e.A && a(w, "x2", e.A = it), U !== e.O && a(w, "y2", e.O = U), q !== e.I && a(j, "x1", e.I = q), ut !== e.S && a(j, "y1", e.S = ut), mt !== e.W && a(j, "x2", e.W = mt), xt !== e.C && a(j, "y2", e.C = xt), bt !== e.B && a(X, "x1", e.B = bt), St !== e.v && a(X, "y1", e.v = St), yt !== e.k && a(X, "x2", e.k = yt), wt !== e.x && a(X, "y2", e.x = wt), e;
    }, {
      e: void 0,
      t: void 0,
      a: void 0,
      o: void 0,
      i: void 0,
      n: void 0,
      s: void 0,
      h: void 0,
      r: void 0,
      d: void 0,
      l: void 0,
      u: void 0,
      c: void 0,
      w: void 0,
      m: void 0,
      f: void 0,
      y: void 0,
      g: void 0,
      p: void 0,
      b: void 0,
      T: void 0,
      A: void 0,
      O: void 0,
      I: void 0,
      S: void 0,
      W: void 0,
      C: void 0,
      B: void 0,
      v: void 0,
      k: void 0,
      x: void 0
    }), c;
  })();
};
Pt(["contextmenu"]);
var Xt = /* @__PURE__ */ k("<svg class=vedic-chart-svg><g class=chart-lines>"), Et = /* @__PURE__ */ k("<svg><line x1=0></svg>", !1, !0, !1), Jt = /* @__PURE__ */ k("<svg><line y1=0></svg>", !1, !0, !1), Gt = /* @__PURE__ */ k("<svg><text text-anchor=middle class=house-label></svg>", !1, !0, !1), qt = /* @__PURE__ */ k("<svg><g></svg>", !1, !0, !1), Zt = /* @__PURE__ */ k("<svg><text text-anchor=middle><tspan class=planet-symbol></tspan><tspan class=planet-details> <!> </svg>", !1, !0, !1), Qt = /* @__PURE__ */ k("<svg><tspan class=planet-details> </svg>", !1, !0, !1), pt = /* @__PURE__ */ k("<svg><text text-anchor=middle><tspan></svg>", !1, !0, !1), te = /* @__PURE__ */ k("<svg><text text-anchor=middle class=ascendant-text><tspan>ASC</tspan><tspan class=planet-details> <!> </svg>", !1, !0, !1);
const ee = (t) => {
  const s = () => Rt(t.planets, t.ascendant, t.allowKetuOverride || !1, t.bhavaChalit || !1, t.lagnaMarker ?? t.ascendant, t.houseCusps), i = () => (t.width || 600) / 4, f = () => (t.height || 600) / 4, r = () => Math.floor(t.ascendant / 30) + 1, l = (h) => (r() - 1 + h - 1) % 12 + 1, n = (h) => ({
    1: {
      row: 3,
      col: 3
    },
    // Bottom-right corner (1st house/Ascendant)
    2: {
      row: 3,
      col: 2
    },
    // Left adjacent to 1st house
    3: {
      row: 3,
      col: 1
    },
    // Continue left
    4: {
      row: 3,
      col: 0
    },
    // Bottom-left corner
    5: {
      row: 2,
      col: 0
    },
    // Left column, up from 4th
    6: {
      row: 1,
      col: 0
    },
    // Continue up left column
    7: {
      row: 0,
      col: 0
    },
    // Top-left corner
    8: {
      row: 0,
      col: 1
    },
    // Top row, right from 7th
    9: {
      row: 0,
      col: 2
    },
    // Continue right top row
    10: {
      row: 0,
      col: 3
    },
    // Top-right corner
    11: {
      row: 1,
      col: 3
    },
    // Right column, down from 10th
    12: {
      row: 2,
      col: 3
    }
    // Continue down right column, adjacent up from 1st
  })[h] || {
    row: 3,
    col: 3
  }, V = (h, I) => ({
    x: I * i() + i() / 2,
    y: h * f() + f() / 2
  }), m = (h) => Math.floor((h % 360 + 360) % 360 / 30), J = (h) => (m(h) - r() + 1 + 12) % 12 + 1, W = (h) => (t.customMarkers ?? []).filter((I) => J(I.position) === h), ascHouse = () => t.houseCusps ? (houseFromCusps(t.lagnaMarker ?? t.ascendant, t.houseCusps) - houseFromCusps(t.ascendant, t.houseCusps) + 12) % 12 + 1 : 1;
  return (() => {
    var h = Xt(), I = h.firstChild;
    return d(I, M(E, {
      each: [0, 1, 2, 3, 4],
      children: (u) => (() => {
        var v = Et();
        return Y((o) => {
          var P = u * f(), F = t.width || 600, B = u * f();
          return P !== o.e && a(v, "y1", o.e = P), F !== o.t && a(v, "x2", o.t = F), B !== o.a && a(v, "y2", o.a = B), o;
        }, {
          e: void 0,
          t: void 0,
          a: void 0
        }), v;
      })()
    }), null), d(I, M(E, {
      each: [0, 1, 2, 3, 4],
      children: (u) => (() => {
        var v = Jt();
        return Y((o) => {
          var P = u * i(), F = u * i(), B = t.height || 600;
          return P !== o.e && a(v, "x1", o.e = P), F !== o.t && a(v, "x2", o.t = F), B !== o.a && a(v, "y2", o.a = B), o;
        }, {
          e: void 0,
          t: void 0,
          a: void 0
        }), v;
      })()
    }), null), d(h, M(E, {
      get each() {
        return s();
      },
      children: (u) => {
        const v = n(u.number), o = V(v.row, v.col), P = u.number === 1, F = W(u.number), B = u.planets.length + (P ? 1 : 0), c = 18, y = o.y - (B - 1) * c / 2, $ = u.planets.length > 0 || P ? y - c : o.y;
        return (() => {
          var O = qt();
          return d(O, M(et, {
            get when() {
              return t.showHouseLabels ?? !0;
            },
            get children() {
              var g = Gt();
              return d(g, () => l(u.number)), Y((S) => {
                var x = o.x - i() * 0.3, w = o.y - f() * 0.3;
                return x !== S.e && a(g, "x", S.e = x), w !== S.t && a(g, "y", S.t = w), S;
              }, {
                e: void 0,
                t: void 0
              }), g;
            }
          }), null), d(O, M(E, {
            get each() {
              return u.planets;
            },
            children: (g, S) => {
              const {
                retrogradeInfo: x
              } = lt(t.planets), w = x[g], D = ["planet-text", `planet-${g.toLowerCase()}`, w ? "retrograde" : ""].filter(Boolean).join(" "), j = o.x, X = () => {
                const e = P ? S() + 1 : S();
                return y + e * c;
              };
              return (() => {
                var e = Zt(), b = e.firstChild, C = b.nextSibling, A = C.firstChild, L = A.nextSibling;
                return L.nextSibling, a(e, "x", j), a(e, "class", D), d(b, () => ht(g, t.planetDisplayMode || "symbols", t.planets, t.showRetrograde ?? !0)), d(C, () => { const p = lt(t.planets).positions; return ft(g === "Ketu" && !t.allowKetuOverride ? dt(p.Rahu + 180) : p[g]); }, L), d(C, () => gt(g, t.planets, t.allowKetuOverride || !1, t.showRetrograde ?? !0), null), Y(() => a(e, "y", X())), e;
              })();
            }
          }), null), d(O, M(E, {
            each: F,
            children: (g, S) => (() => {
              var x = pt(), w = x.firstChild;
              return a(x, "y", $), d(w, () => g.label), d(x, M(et, {
                get when() {
                  return g.details;
                },
                get children() {
                  var D = Qt();
                  return D.firstChild, d(D, () => g.details, null), D;
                }
              }), null), Y((D) => {
                var j = o.x + (S() - (F.length - 1) / 2) * 24, X = `custom-marker-text ${g.className ?? ""}`.trim();
                return j !== D.e && a(x, "x", D.e = j), X !== D.t && a(x, "class", D.t = X), D;
              }, {
                e: void 0,
                t: void 0
              }), x;
            })()
          }), null), O;
        })();
      }
    }), null), d(h, M(et, {
      get when() {
        return s().find((v) => v.number === ascHouse());
      },
      get children() {
        return (() => {
          const u = s().find(($) => $.number === ascHouse()), v = n(ascHouse()), o = V(v.row, v.col), B = (u.planets.length + 1 - 1) * 18, y = o.y - B / 2;
          return (() => {
            var $ = te(), O = $.firstChild, g = O.nextSibling, S = g.firstChild, x = S.nextSibling;
            return x.nextSibling, a($, "y", y), d(g, () => ft(t.lagnaMarker ?? t.ascendant), x), d(g, () => vt(t.lagnaMarker ?? t.ascendant), null), Y(() => a($, "x", o.x)), $;
          })();
        })();
      }
    }), null), Y((u) => {
      var v = t.width || 600, o = t.height || 600, P = `0 0 ${t.width || 600} ${t.height || 600}`;
      return v !== u.e && a(h, "width", u.e = v), o !== u.t && a(h, "height", u.t = o), P !== u.a && a(h, "viewBox", u.a = P), u;
    }, {
      e: void 0,
      t: void 0,
      a: void 0
    }), h;
  })();
};
var ne = /* @__PURE__ */ k("<div>");
const ie = (t) => {
  const s = () => ({
    planets: t.planets,
    ascendant: t.ascendant,
    ayanamsa: t.ayanamsa,
    width: t.width || 600,
    height: t.height || 600,
    showHouseLabels: t.showHouseLabels ?? !0,
    planetDisplayMode: t.planetDisplayMode || "symbols",
    allowKetuOverride: t.allowKetuOverride || !1,
    showRetrograde: t.showRetrograde ?? !0,
    onSelectLagna: t.onSelectLagna,
    lagnaMarker: t.lagnaMarker,
    bhavaChalit: t.bhavaChalit,
    houseCusps: t.houseCusps,
    customMarkers: t.customMarkers
  });
  return (() => {
    var i = ne();
    return d(i, (() => {
      var f = Lt(() => (t.style || "north") === "north");
      return () => f() ? M(Ut, Mt(s)) : M(ee, Mt(s));
    })()), Y(() => Ot(i, `vedic-chart ${t.theme || ""}`)), i;
  })();
}, oe = {
  planets: {
    Sun: 95.5,
    Moon: 145.2,
    Mars: { position: 310.7, isRetrograde: !0 },
    // Retrograde Mars
    Mercury: { position: 108.8, isRetrograde: !0 },
    // Retrograde Mercury
    Jupiter: 85.2,
    Venus: 200.3,
    Saturn: { position: 270.5, isRetrograde: !0 },
    // Retrograde Saturn
    Rahu: 42.3,
    Ketu: 222.3,
    Uranus: 300,
    // Optional outer planets
    Neptune: 320,
    Pluto: 340
  },
  ascendant: 236.1,
  // Sidereal ascendant
  ayanamsa: 24.12
  // Lahiri ayanamsa
}, ce = `
.vedic-chart {
  display: inline-block;
  font-family: Arial, sans-serif;
}

.vedic-chart svg {
  background-color: #ffffff;
  border-radius: 4px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
}

.vedic-chart .house-label {
  font-size: calc(12px * var(--vedic-font-scale, 1));
  fill: #666666;
  font-weight: bold;
  user-select: none;
}

.vedic-chart .planet-text {
  font-size: calc(14px * var(--vedic-font-scale, 1));
  font-weight: bold;
  user-select: none;
}

.vedic-chart .planet-details {
  font-size: calc(12px * var(--vedic-font-scale, 1));
  font-weight: normal;
  fill: #666666;
}

.vedic-chart .planet-sun { fill: #FF0000; }
.vedic-chart .planet-moon { fill: #000000; }
.vedic-chart .planet-mars { fill: #CC0000; }
.vedic-chart .planet-mercury { fill: #008000; }
.vedic-chart .planet-jupiter { fill: #FF8C00; }
.vedic-chart .planet-venus { fill: #FF69B4; }
.vedic-chart .planet-saturn { fill: #4B0082; }
.vedic-chart .planet-rahu { fill: #800080; }
.vedic-chart .planet-ketu { fill: #8B4513; }

.vedic-chart .custom-marker-text {
  font-size: calc(9px * var(--vedic-font-scale, 1));
  font-weight: normal;
  fill: #888888;
  user-select: none;
}
`;
export {
  kt as NAKSHATRAS,
  Ut as NorthIndianChart,
  ee as SouthIndianChart,
  ie as VedicChart,
  $t as ZODIAC_SIGNS,
  Rt as calculateHouses,
  ce as defaultStyles,
  le as degreeToHouse,
  se as degreeToNakshatra,
  Ht as degreeToSign,
  Kt as formatDegree,
  gt as getPlanetDegree,
  ht as getPlanetDisplay,
  _t as getPlanetName,
  Dt as getPlanetSymbol,
  dt as normalizeDegree,
  lt as normalizePlanetaryPositions,
  oe as sampleChartData
};
