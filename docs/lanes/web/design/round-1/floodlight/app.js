'use strict';

/* ---- small things ---- */
const D = window.DATA, $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const sgn = v => v > 0 ? '+' + v : v < 0 ? '\u2212' + -v : '0', num = v => String(v).replace(/\B(?=(\d{3})+(?!\d))/g, '\u202f');
const mmss = s => `${String(Math.floor(s / 60)).padStart(2, '0')}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
const ago = a => /min|h$|days$/.test(a) ? a + ' ago' : a, plural = (n, w, m) => `${n} ${n === 1 ? w : m || w + 's'}`;
const everyone = [...D.ladder, ...D.unranked], who = n => everyone.find(p => p.name === n);
const say = t => { $('#live').textContent = t; };

/* ---- drawing helpers ---- */
const R = Math.PI / 180, f1 = n => Math.round(n * 10) / 10;
// Smooth closed (or open) path through points; a third entry 1 marks a corner.
function smooth(pts, closed = true, k = .5) {
  const n = pts.length, at = i => closed ? pts[(i + n) % n] : pts[Math.max(0, Math.min(n - 1, i))];
  let d = `M${f1(pts[0][0])} ${f1(pts[0][1])}`;
  for (let i = 0; i < (closed ? n : n - 1); i++) {
    const p0 = at(i - 1), p1 = at(i), p2 = at(i + 1), p3 = at(i + 2), s = k / 3 * 2;
    const c1 = p1[2] ? [p1[0] + (p2[0] - p1[0]) * .3, p1[1] + (p2[1] - p1[1]) * .3] : [p1[0] + (p2[0] - p0[0]) * s / 2, p1[1] + (p2[1] - p0[1]) * s / 2];
    const c2 = p2[2] ? [p2[0] - (p2[0] - p1[0]) * .3, p2[1] - (p2[1] - p1[1]) * .3] : [p2[0] - (p3[0] - p1[0]) * s / 2, p2[1] - (p3[1] - p1[1]) * s / 2];
    d += `C${[...c1, ...c2, p2[0], p2[1]].map(f1).join(' ')}`;
  }
  return d + (closed ? 'Z' : '');
}
// One feather: a blade from (x,y) at angle a (degrees), bent by k. kind 0: tip cut on one side; 1: lancet.
function blade(x, y, a, L, w, k = 0, cut = .16, kind = 0) {
  const c = Math.cos(a * R), s = Math.sin(a * R);
  const P = (u, v) => { const b = v + k * u * u * L; return [x + (u * L) * c - b * s, y + (u * L) * s + b * c]; };
  const pr = kind ? [[0, .22], [.2, .43], [.45, .5], [.75, .3]] : [[0, .13], [.12, .3], [.34, .46], [.62, .5], [.85, .42]];
  const up = pr.map(([u, h]) => P(u, -h * w)), lo = pr.map(([u, h]) => P(u, h * w));
  const tip = [...P(1, kind ? 0 : -.12 * w), 1], cutp = kind ? null : [...P(1 - cut, .4 * w), 1];
  if (!kind) lo.pop();
  const end = kind ? [tip] : [tip, cutp];
  const whole = smooth([...up, ...end, ...lo.reverse()]);
  const mid = [0, .3, .6, .85].map(u => P(u, -.03 * w)).concat([tip]);
  const half = smooth([...mid, ...(kind ? [] : [cutp]), ...lo]);
  return { whole, half, mid: smooth(mid, false), tip: P(1, 0), root: [x, y] };
}
// A toe that ends in a hooked claw; q = 1 or -1 is the side it hooks to.
function toe(x, y, a, L, w, q = 1) {
  const c = Math.cos(a * R), s = Math.sin(a * R), P = (u, v, e) => [x + u * L * c - v * w * q * s, y + u * L * s + v * w * q * c, e];
  return { pad: smooth([P(0, -.5), P(.22, -.62), P(.44, -.5), P(.62, -.56), P(.72, -.3), P(.68, .16), P(.5, .3), P(.3, .3), P(0, .5)]),
    nail: smooth([P(.6, -.5), P(.76, -.5), P(.93, -.12), P(1, .62, 1), P(.84, .24), P(.64, .12)]) };
}

/* ---- tier emblems: one plate with the cut corner, a lamp at its foot, and 0, 1, 2, 3 or 5 beams ---- */
const TIERS = {
  unranked: { tw: 0.2, tc: 0.3, n: [], base: [118, 104, 122], dark: [38, 26, 40], hi: [176, 162, 178], arcs: 0 },
  bronze: { tw: 0.2, tc: 0.3, n: [[0, 80, 30]], base: [190, 104, 58], dark: [66, 24, 18], hi: [255, 190, 140], arcs: 1 },
  silver: { tw: 0.22, tc: 0.5, n: [[-17, 80, 25], [17, 80, 25]], base: [158, 172, 190], dark: [40, 44, 62], hi: [240, 246, 252], arcs: 2 },
  gold: { tw: 0.22, tc: 0.34, n: [[-31, 74, 23], [31, 74, 23], [0, 90, 25]], base: [236, 168, 40], dark: [92, 44, 6], hi: [255, 240, 170], arcs: 3 },
  platinum: { tw: 0.5, tc: 0.62, n: [[-50, 70, 21], [50, 70, 21], [-25, 90, 22], [25, 90, 22], [0, 108, 24]], base: [206, 222, 236], dark: [58, 52, 92], hi: [255, 255, 255], arcs: 4 },
};
const mix3 = (a, b, t) => a.map((v, i) => v + (b[i] - v) * Math.max(0, Math.min(1, t)));
const rgb = c => `rgb(${c.map(v => Math.round(Math.max(0, Math.min(255, v)))).join(',')})`;
const PLATE = [[5, 6], [77, 6], [95, 34], [95, 90], [50, 118], [5, 90]];
function inset(poly, d) {
  const n = poly.length, L = poly.map((p, i) => { const q = poly[(i + 1) % n], x = q[0] - p[0], y = q[1] - p[1], l = Math.hypot(x, y); return { n: [-y / l, x / l], c: (-y * p[0] + x * p[1]) / l + d }; });
  return L.map((b, i) => { const a = L[(i + n - 1) % n], D = a.n[0] * b.n[1] - a.n[1] * b.n[0]; return [(a.c * b.n[1] - b.c * a.n[1]) / D, (a.n[0] * b.c - b.n[0] * a.c) / D]; });
}
const pts = p => p.map(q => q.map(f1).join(' ')).join('L');
// Light on a facet with outward normal (nx,ny): a warm lamp up left, a cold one up right.
function lit(T, nx, ny, tilt = .75) {
  const w = Math.max(0, (nx * -.72 + ny * -.7) * tilt + (1 - tilt) * .55), c = Math.max(0, (nx * .84 + ny * -.54) * tilt + (1 - tilt) * .45);
  let k = mix3(T.dark, T.base, .22 + .85 * Math.max(w, c * .85));
  k = mix3(k, T.hi, Math.pow(Math.max(w, c * .9), 3) * .8);
  k = mix3(k, [255, 128, 84], w * w * T.tw); return mix3(k, [120, 220, 240], c * c * T.tc);
}
let gid = 0;
function emblemArt(t, small) {
  const T = TIERS[t], id = `em${t[0]}${gid++}`; let d = '', o = '';
  const lamp = [50, 97];
  if (small) {   // under 24 px: flat plate, the beams cut out of it
    const dark = 'var(--em-cut)', w = { 0: 0, 1: 26, 2: 23, 3: 17, 5: 11 }[T.n.length];
    o += t == 'unranked' ? `<path d="M${pts(inset(PLATE, 7))}Z" fill="none" stroke="var(--em-off)" stroke-width="13"/>`
      : `<path d="M${pts(PLATE)}Z" fill="var(--em-${t})"/>`;
    T.n.forEach(([a]) => { const c = Math.sin(a * R), s = -Math.cos(a * R), L = Math.abs(a) > 40 ? 58 : 72, x = lamp[0], y = lamp[1] - 2, p = [-s, c];
      o += `<path d="M${pts([[x, y], [x + c * L - p[0] * w / 2, y + s * L - p[1] * w / 2], [x + c * L + p[0] * w / 2, y + s * L + p[1] * w / 2]])}Z" fill="${dark}"/>`; });
    return o;
  }
  const grad = (a, b, p, q) => { const g = `${id}g${gid++}`; d += `<linearGradient id="${g}" gradientUnits="userSpaceOnUse" x1="${f1(p[0])}" y1="${f1(p[1])}" x2="${f1(q[0])}" y2="${f1(q[1])}"><stop offset="0" stop-color="${rgb(a)}"/><stop offset="1" stop-color="${rgb(b)}"/></linearGradient>`; return `url(#${g})`; };
  const ring = (A, B, sgn, tilt) => A.forEach((p, i) => {
    const q = A[(i + 1) % A.length], r = B[(i + 1) % A.length], s = B[i], x = q[0] - p[0], y = q[1] - p[1], l = Math.hypot(x, y), nx = sgn * y / l, ny = sgn * -x / l, c = lit(T, nx, ny, tilt);
    o += `<path d="M${pts([p, q, r, s])}Z" fill="${grad(mix3(c, T.hi, i % 2 ? .02 : .2), mix3(c, T.dark, i % 2 ? .28 : .12), p, q)}"/>`;
  });
  const A = PLATE, B = inset(A, 4.5), C = inset(A, 7.5), D = inset(A, 9);
  o += `<path d="M${pts(A)}Z" fill="${rgb(T.dark)}"/>`;
  ring(A, B, 1, .8); ring(B, C, -1, .9);
  // the glass field with the lamp's glow
  d += `<radialGradient id="${id}f" gradientUnits="userSpaceOnUse" cx="50" cy="97" r="86"><stop offset="0" stop-color="${rgb(mix3(T.dark, T.base, t == 'unranked' ? .1 : .75))}"/><stop offset=".4" stop-color="${rgb(mix3([24, 10, 26], T.dark, .9))}"/><stop offset="1" stop-color="rgb(20,9,22)"/></radialGradient><clipPath id="${id}c"><path d="M${pts(C)}Z"/></clipPath>`;
  o += `<path d="M${pts(C)}Z" fill="url(#${id}f)"/>`;
  for (let i = 0; i < T.arcs; i++) { const r = 26 + i * 17; o += `<circle cx="50" cy="97" r="${r}" fill="none" stroke="${rgb(T.base)}" stroke-width="${1.6 - i * .15}" stroke-opacity="${.62 - i * .1}" clip-path="url(#${id}c)"/>`; }
  if (t == 'unranked') o += `<path d="M50 90 L40 26 L60 26Z" fill="none" stroke="${rgb(T.base)}" stroke-width="1.6" stroke-dasharray="4 4"/>`;
  // beams: each a cut crystal, its left half lit warm, its right half lit cold
  T.n.forEach(([a, L, w]) => {
    const c = Math.sin(a * R), s = -Math.cos(a * R), P = (u, v) => [lamp[0] + c * u * L - s * v * w * -1 * -1, lamp[1] + s * u * L + c * v * w];
    const root = P(.1, 0), tip = P(1, 0), l1 = P(.8, -.5), r1 = P(.8, .5), l0 = P(.1, -.09), r0 = P(.1, .09), heart = P(.74, 0);
    const cl = lit(T, -c * .2 - .75, -.5, 1), cr = lit(T, .8 - c * .2, -.35, 1);
    const L0 = mix3(cl, T.hi, .25), R0 = mix3(cr, T.dark, .42);
    o += `<path d="M${pts([l0, l1, heart, root])}Z" fill="${grad(mix3(L0, T.dark, .55), L0, root, l1)}"/><path d="M${pts([r0, r1, heart, root])}Z" fill="${grad(mix3(R0, T.dark, .7), R0, root, r1)}"/>`
      + `<path d="M${pts([l1, tip, heart])}Z" fill="${rgb(mix3(L0, T.hi, .6))}"/><path d="M${pts([r1, tip, heart])}Z" fill="${rgb(mix3(cr, T.hi, .28))}"/>`
      + `<path d="M${pts([l0, l1, tip])}" fill="none" stroke="${rgb(T.hi)}" stroke-width=".9" stroke-opacity=".9"/><path d="M${pts([tip, r1, r0])}" fill="none" stroke="rgb(16,6,18)" stroke-width=".9" stroke-opacity=".7"/>`;
  });
  // the lamp: a small lens
  const on = t != 'unranked', K = on ? T.base : T.dark;
  o += `<circle cx="50" cy="97" r="11.5" fill="rgb(18,8,20)"/><circle cx="50" cy="97" r="10" fill="${grad(mix3(K, T.hi, .3), T.dark, [42, 88], [58, 106])}"/><circle cx="50" cy="97" r="7.4" fill="rgb(24,10,26)"/><circle cx="50" cy="97" r="6" fill="${on ? rgb(mix3(T.base, T.hi, .55)) : rgb(T.dark)}"/>`;
  if (on) o += `<circle cx="50" cy="97" r="3.4" fill="#fff"/><path d="M44.5 94.5A6 6 0 0 1 50 91" stroke="#fff" stroke-width="1.3" fill="none"/>`;
  else o += `<path d="M46.5 93.5l7 7M53.5 93.5l-7 7" stroke="${rgb(T.base)}" stroke-width="1.6"/>`;
  if (t == 'platinum') {
    d += `<clipPath id="${id}k"><path d="M${pts(A)}Z"/></clipPath><linearGradient id="${id}s"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset=".5" stop-color="#fff" stop-opacity=".85"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>`;
    o += `<g clip-path="url(#${id}k)"><path class="glint" d="M-40 -10h26l40 130h-26z" fill="url(#${id}s)"/></g>`;
  }
  return `<defs>${d}</defs>${o}`;
}

/* ---- the griffin: built from the same beams as the emblems ---- */
function griffinSVG(id = 'g') {
  let defs = '', out = '', n = 0;
  const lerp = (a, b, t) => a + (b - a) * t;
  // masks only as large as the part they shade: the picture has two hundred of them
  const boxOf = d => { const v = d.match(/-?[\d.]+/g).map(Number), X = v.filter((_, i) => !(i % 2)), Y = v.filter((_, i) => i % 2), a = Math.min(...X) - 3, b = Math.min(...Y) - 3; return `maskUnits="userSpaceOnUse" x="${f1(a)}" y="${f1(b)}" width="${f1(Math.max(...X) + 3 - a)}" height="${f1(Math.max(...Y) + 3 - b)}"`; };
  const bez = (p, t) => { const u = 1 - t; return [0, 1].map(i => u*u*u*p[0][i] + 3*u*u*t*p[1][i] + 3*u*t*t*p[2][i] + t*t*t*p[3][i]); };
  defs += [4, 7, 16].map((s, i) => `<filter id="${id}b${i}" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="${s}"/></filter>`).join('');
  // A body part: a dark mass, lit from both sides by crescents (the shape minus itself, moved and blurred).
  function part(d, o = {}) {
    const m = `${id}m${n++}`, box = boxOf(d), { w = 26, b = 2, wy = 10, s = 4, warm = 1, cold = 1, c = 'mass' } = o;
    const mk = (k, dx, dy, bl) => `<mask id="${m}${k}" ${box}><path d="${d}" fill="#fff"/><path d="${d}" fill="#000" transform="translate(${dx} ${dy})"${bl ? ` filter="url(#${id}b${b})"` : ''}/></mask>`;
    defs += mk('a', w, wy, 1) + mk('b', -w, wy, 1) + mk('c', s, s * .7) + mk('d', -s, s * .7);
    const L = (cl, k, op) => op ? `<path class="${cl}" d="${d}" mask="url(#${m}${k})" opacity="${f1(op * 10) / 10}"/>` : '';
    return `<path class="${c}" d="${d}"/>` + L('lw', 'a', .8 * warm) + L('lc', 'b', .75 * cold) + L('ew', 'c', warm) + L('ec', 'd', cold);
  }
  const small = { w: 9, b: 0, wy: 5, s: 2.6 };
  function wing(arm, side, layers, cl) {
    let g = '';
    layers.forEach((l, li) => {
      const fs = [];
      for (let i = 0; i < l.n; i++) {
        const u = i / (l.n - 1), [x, y] = bez(arm, lerp(l.t0, l.t1, Math.pow(u, l.bp || 1.5)));
        const L = lerp(l.L0, l.L1, Math.pow(u, l.lp || 1)) * (1 - .12 * Math.pow(1 - u, 5));
        fs.push([blade(x, y, lerp(l.a0, l.a1, Math.pow(u, l.pw || 1)), L, lerp(l.w0, l.w1, u), side * (l.k || .1), .12), u]);
      }
      fs.reverse().forEach(([b]) => {
        const q = `${id}f${n++}`;
        defs += `<linearGradient id="${q}" gradientUnits="userSpaceOnUse" x1="${f1(b.root[0])}" y1="${f1(b.root[1])}" x2="${f1(b.tip[0])}" y2="${f1(b.tip[1])}"><stop offset="${[.3, .25, .2][li]}" class="${cl}${li}a"/><stop offset=".72" class="${cl}${li}b"/><stop offset="1" class="${cl}${li}c"/></linearGradient>`;
        g += `<path d="${b.whole}" fill="url(#${q})"/><path class="fh" d="${b.half}"/><path class="fr ${cl}r" d="${b.mid}"/>`;
      });
    });
    return g;
  }
  // far wing: cold, rising to the right behind the head
  out += `<g class="far">` + wing([[720, 540], [800, 470], [872, 330], [862, 180]], 1, [
    { n: 15, t0: 1, t1: .05, a0: -84, a1: 40, L0: 372, L1: 200, w0: 46, w1: 66 },
    { n: 12, t0: 1, t1: .06, a0: -76, a1: 46, L0: 205, L1: 125, w0: 40, w1: 52 },
    { n: 11, t0: 1, t1: .05, a0: -68, a1: 52, L0: 104, L1: 74, w0: 32, w1: 40 }], 'c') + `</g>`;
  // tail
  out += part(smooth([[400, 905], [320, 958], [232, 954], [166, 892], [150, 806], [176, 730, 1], [190, 738, 1], [180, 806], [196, 872], [252, 924], [325, 920], [390, 860]]), { w: 9, b: 0, wy: 5, s: 3 });
  [[182, 750, -126, 100, 34, .22], [183, 752, -60, 92, 34, -.25], [183, 752, -95, 146, 40, .08]].forEach(b => out += part(blade(...b, .1, 1).whole, small));
  // far foreleg, raised to strike
  out += part(smooth([[762, 610], [840, 622], [900, 628], [936, 596], [968, 540], [992, 548], [986, 606], [960, 668], [912, 700], [840, 716], [762, 706]]), { w: 16, b: 1, s: 3 });
  const foot = l => l.map(t => { const o = toe(...t); return part(o.nail, { ...small, c: 'nail' }) + part(o.pad, small); }).join('');
  out += foot([[978, 556, 58, 74, 25, -1], [980, 556, -112, 88, 26, 1], [984, 556, -70, 104, 27, 1], [986, 562, -28, 100, 27, 1]]);
  // hindquarter: the far foot, then hip, thigh and the long lion's foot
  out += part(smooth([[560, 930], [640, 922], [706, 934], [730, 962], [718, 985], [520, 985], [500, 960]]), { w: 12, b: 1, s: 3, warm: .4 });
  const paw = (x, y) => [[0, 0, 34, 40], [26, 4, 30, 36], [50, 9, 26, 30]].map(([dx, dy, rx, ry]) => part(smooth([[x + dx, y + dy - ry], [x + dx + rx * .9, y + dy - ry * .5], [x + dx + rx, y + dy + 2], [x + dx + rx * .6, 985], [x + dx - rx, 985], [x + dx - rx * .8, y + dy - ry * .6]]), { ...small, warm: .6 })).join('');
  // torso and neck
  out += part(smooth([[706, 235], [676, 300], [652, 366], [612, 440], [552, 520], [480, 586], [430, 680], [500, 790], [610, 822], [712, 794], [782, 730], [824, 640], [840, 556], [826, 470], [806, 400], [808, 335], [800, 260]]), { w: 36, wy: 14 });
  out += part(smooth([[560, 566], [470, 596], [392, 656], [342, 742], [326, 838], [348, 922], [392, 972], [440, 986], [560, 986], [628, 986], [640, 966], [610, 938], [560, 930], [604, 890], [648, 820], [664, 742], [640, 660], [604, 600]]), { w: 40, wy: 20, cold: .7, warm: 1 });
  out += `<path class="fold" d="M452 668 C418 716 404 776 414 834"/>`;
  out += paw(596, 962);
  // near foreleg
  out += part(smooth([[640, 580], [636, 690], [650, 770], [676, 838], [696, 888], [699, 952], [729, 952], [734, 886], [756, 828], [796, 750], [822, 660], [820, 560]]), { w: 24, wy: 6, s: 3, b: 1 });
  [[664, 770, 66, 84, 28, .08], [756, 776, 112, 84, 28, -.08], [686, 792, 78, 88, 30, .03], [734, 796, 100, 86, 30, -.03], [710, 806, 89, 92, 30, 0]].forEach(b => out += part(blade(...b, .1, 1).whole, small));
  out += foot([[704, 948, 156, 66, 24, -1], [714, 944, 34, 92, 26, 1], [718, 942, 14, 122, 28, 1]]);
  // near wing: warm
  const arm = [[640, 560], [548, 520], [440, 400], [452, 214]];
  out += `<g class="near">` + wing(arm, -1, [
    { n: 17, t0: 1, t1: .04, a0: -94, a1: -230, L0: 432, L1: 215, w0: 52, w1: 78 },
    { n: 14, t0: 1, t1: .04, a0: -102, a1: -236, L0: 240, L1: 140, w0: 46, w1: 60 },
    { n: 13, t0: 1, t1: .02, a0: -112, a1: -242, L0: 122, L1: 86, w0: 36, w1: 46 }], 'w') + `</g>`;
  out += part(smooth([[446, 190, 1], [438, 236], [444, 330], [490, 440], [566, 524], [640, 590], [690, 600], [690, 540], [612, 498], [534, 418], [482, 318], [466, 236]]), { w: 10, b: 1, s: 3, wy: 4 });
  for (let i = 0; i < 15; i++) {
    const u = i / 14, [x, y] = bez(arm, 1 - u * .96), [x2, y2] = bez(arm, Math.max(0, 1 - u * .96 - .03)), a = Math.atan2(y - y2, x - x2) / R;
    const b = blade(x + 6 + u * 8, y + 14, a - 24, lerp(46, 78, u), lerp(17, 34, u), -.12, .1, 1);
    out += part(b.whole, { ...small, cold: .55 });
  }
  // hackles: lancets in rows, lit towards the two edges
  const rows = 9;
  for (let r = rows - 1; r >= 0; r--) {
    const t = r / (rows - 1), m = 5 + (r % 2), xl = lerp(694, 604, t) + 6, xr = lerp(802, 836, Math.min(1, t * 1.3)) - 6;
    for (let i = 0; i < m; i++) {
      const u = (i + (r % 2 ? 0 : .5) * .8) / (m - (r % 2 ? 1 : .2)), x = lerp(xl, xr, u), y = lerp(282, 596, t) + Math.sin(u * 3.14) * 20;
      const b = blade(x, y, lerp(124, 66, u) - t * 6, lerp(56, 100, t), lerp(24, 38, t), lerp(.12, -.12, u), .1, 1), e = Math.pow(Math.abs(u - .5) * 2, 1.4);
      out += `<path class="mass" d="${b.whole}"/><path class="${u < .5 ? 'lw' : 'lc'}" d="${b.half}" opacity="${f1((.1 + .75 * e) * 10) / 10}"/><path class="hr ${u < .5 ? 'wr' : 'cr'}" d="${b.mid}" opacity="${f1((.25 + .75 * e) * 10) / 10}"/>`;
    }
  }
  // far ear, head, beak, near ear
  out += part(smooth([[760, 190], [746, 126], [712, 74, 1], [706, 140], [708, 200], [724, 226]]), small);
  out += part(smooth([[676, 316, 1], [672, 262], [690, 208], [728, 172], [778, 158], [820, 170], [842, 196], [838, 240], [822, 284], [806, 340, 1], [788, 316], [772, 372, 1], [752, 326], [728, 366, 1], [714, 316], [690, 344, 1]]), { w: 24, wy: 12, b: 1, s: 4 });
  out += part(smooth([[812, 264, 1], [868, 263], [892, 276], [864, 292], [806, 294, 1]]), small);
  out += part(smooth([[828, 180, 1], [880, 182], [924, 208], [940, 258], [930, 300, 1], [908, 268], [874, 256], [818, 262, 1], [836, 222]]), { w: 14, b: 1, s: 3.5 });
  out += part(smooth([[770, 184], [738, 124], [664, 58, 1], [676, 126], [698, 188], [738, 226]]), { w: 12, b: 1, s: 3.5 });
  out += part(smooth([[752, 190], [726, 140], [686, 92, 1], [700, 146], [728, 198]]), { ...small, c: 'nail' });
  out += `<path class="eye" d="M786 215 L826 205 L833 216 Q818 231 800 227Z"/><path class="brow" d="M752 200 C780 196 812 186 846 178 C850 188 848 198 842 203 C820 205 802 210 786 219 C776 214 762 208 752 200Z"/><path class="nos" d="M862 208 q12 -5 18 4 q-10 4 -18 -4Z"/>`;
  return `<svg class="griffin-art" viewBox="60 -240 1130 1240" role="img" aria-label="A griffin sits between two beams of light, one foreleg raised to strike"><defs>${defs}</defs>${out}</svg>`;
}

/* ---- the hall: two beams of light, drawn once per frame at half size ---- */
const HALL = `#version 300 es
precision highp float;
uniform vec2 uR,uA,uB; uniform float uT,uDim,uDay,uSnap; out vec4 o;
float h(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
float fbm(vec2 p){return n(p)*.55+n(p*2.1+7.)*.3+n(p*4.3+3.)*.15;}
// intensity in x, position across the cone (-1..1) in y
vec2 beam(vec2 p,vec2 L,vec2 T,float ha,float seed){
  vec2 a=normalize(T-L),v=p-L;float d=length(v),t=atan(a.x*v.y-a.y*v.x,dot(a,v))/ha;
  float edge=smoothstep(1.12,.62,abs(t)),core=exp(-t*t*2.2);
  float shaft=.82+.36*n(vec2(t*5.+seed,uT*.05+seed))*(1.-abs(t)*.4);
  float haze=.62+.62*fbm(p*vec2(1.7,2.6)+vec2(uT*.018,-uT*.03)+seed);
  float fall=1./(1.+d*d*.55)+.07/(d*d+.012);
  return vec2(edge*(.42+.75*core)*shaft*haze*fall,t);
}
void main(){
  vec2 p=vec2(gl_FragCoord.x,uR.y-gl_FragCoord.y)/uR.y;float asp=uR.x/uR.y;
  float wide=smoothstep(.5,1.5,asp),ha=mix(.23,.2,wide);
  vec2 LA=vec2(asp*mix(-.04,.045,wide),mix(-.1,-.03,wide)),LB=vec2(asp-LA.x,LA.y);
  vec2 A=beam(p,LA,vec2(uA.x*asp,uA.y),ha,1.7),B=beam(p,LB,vec2(uB.x*asp,uB.y),ha,9.2);
  // the far stands: rows of people, seen only where a beam finds them
  float cx=(p.x/asp-.5),bow=p.y+cx*cx*.22-.06,rw=bow*bow*34.+bow*16.,ri=floor(rw);
  float mid=(-16.+sqrt(256.+136.*(ri+.5)))/68.,fq=mix(96.,46.,clamp(mid*1.3,0.,1.)),cell=p.x*fq+h(vec2(ri,3.))*9.,ci=floor(cell),r=h(vec2(ci,ri));
  vec2 q=vec2((fract(cell)-.5+(h(vec2(ci,ri+.5))-.5)*.55)/fq,bow-mid+(r-.5)*.006);
  float rad=mix(.0026,.0058,clamp(mid*1.3,0.,1.)),who=smoothstep(rad,rad*.35,length(q*vec2(1.,.85)))*step(.36,r)*(.25+.75*h(vec2(ri,ci)));
  float stands=smoothstep(.02,.12,bow)*smoothstep(.78,.4,bow);
  float flash=step(.996,h(vec2(ci,ri)+floor(uT*.7+r*5.)))*exp(-8.*fract(uT*.7+r*5.));
  vec3 coral=vec3(1.,.27,.13),amber=vec3(1.,.62,.24),ice=vec3(.7,.93,1.),teal=vec3(.06,.55,.58);
  vec3 wc=mix(amber,coral,smoothstep(-.7,.8,A.y)),cc=mix(teal,ice,smoothstep(-.8,.6,B.y));
  float w=A.x,c=B.x,x=w*c;
  vec3 night=vec3(.076,.03,.08)*(1.1-.5*p.y);
  night+=vec3(.05,.018,.05)*smoothstep(.95,.2,p.y)*(1.-abs(cx)*1.2);
  vec3 L=wc*w*1.5+cc*c*1.25+vec3(1.,.97,.93)*x*(3.4+uSnap*5.);
  L*=mix(1.,.93+.42*who,stands);
  night+=stands*who*(.02+.05*(w+c));
  night=night+(1.-exp(-L*1.05))*uDim;
  night+=stands*flash*vec3(.8,.85,1.)*.5*uDim*who;
  // the same hall in the afternoon: windows, and the beams as coloured shade
  vec3 day=vec3(.955,.915,.875);
  vec2 s=vec2(p.x/asp*5.2+p.y*1.5/ max(asp,.8)-.4,p.y);float col=fract(s.x)-.5,wi=floor(s.x);
  float win=smoothstep(.37,.33,abs(col))*smoothstep(1.02,.9,s.y+.05*wi)*smoothstep(-.1,.02,s.y);
  win*=1.-.55*smoothstep(.018,.006,abs(col))-.5*smoothstep(.012,.004,abs(fract(s.y*3.1)-.5));
  day=mix(day,vec3(1.,.985,.955),win*.85);
  vec3 ws=mix(vec3(1.,.83,.6),vec3(1.,.63,.5),smoothstep(-.7,.8,A.y)),cs=mix(vec3(.5,.79,.8),vec3(.7,.9,.95),smoothstep(-.8,.6,B.y));
  float dw=clamp(w*1.15,0.,1.)*uDim,dc=clamp(c*1.15,0.,1.)*uDim;
  day*=mix(vec3(1.),ws,dw)*mix(vec3(1.),cs,dc);day=mix(day,vec3(1.,.94,.93),clamp(x*1.7,0.,.72)*uDim);
  vec3 f=mix(night,day,uDay)+(h(gl_FragCoord.xy+fract(uT))-.5)/110.;
  o=vec4(f,1.);
}`;
const hall = { a: [.5, .36], b: [.5, .36], ta: [.5, .36], dim: 1, tdim: 1, day: 0, tday: 0, seek: 0, snap: 0, tsnap: 0 };
const still = matchMedia('(prefers-reduced-motion: reduce)');
function startHall() {
  const cv = $('#hall'), gl = cv.getContext('webgl2', { antialias: false, alpha: false, powerPreference: 'low-power' });
  if (!gl) { document.documentElement.classList.add('nogl'); return; }
  const mk = (t, s) => { const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x); if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(x)); return x; };
  const pr = gl.createProgram();
  gl.attachShader(pr, mk(gl.VERTEX_SHADER, '#version 300 es\nvoid main(){vec2 p=vec2(gl_VertexID%2*4-1,gl_VertexID/2*4-1);gl_Position=vec4(p,0,1);}'));
  gl.attachShader(pr, mk(gl.FRAGMENT_SHADER, HALL)); gl.linkProgram(pr); gl.useProgram(pr);
  const U = {}; ['uR', 'uA', 'uB', 'uT', 'uDim', 'uDay', 'uSnap'].forEach(k => U[k] = gl.getUniformLocation(pr, k));
  const size = () => { const k = Math.min(1, 1100 / Math.max(innerWidth, innerHeight)); cv.width = innerWidth * k; cv.height = innerHeight * k; gl.viewport(0, 0, cv.width, cv.height); };
  size(); let last = 0, dirty = 3; addEventListener('resize', () => { size(); dirty = 3; });
  hall.wake = () => { dirty = 3; };
  const draw = ms => {
    requestAnimationFrame(draw);
    if (document.hidden || ms - last < 32) return; if (still.matches && !dirty) return;
    const dt = Math.min(.4, (ms - last) / 1000); last = ms; if (dirty) dirty--;
    const k = still.matches ? 1 : 1 - Math.exp(-dt * 3.2), t = still.matches ? 4 : ms / 1000;
    const sway = still.matches ? 0 : 1, s = hall.seek * sway, go = (v, g) => v + (g - v) * k;
    const ga = [hall.ta[0] + sway * .012 * Math.sin(t * .23) + s * .2 * Math.sin(t * .9), hall.ta[1] + s * .16 * Math.sin(t * 1.3)];
    const gb = [hall.ta[0] + sway * .012 * Math.sin(t * .19 + 2) - s * .2 * Math.sin(t * .77 + 1), hall.ta[1] + s * .16 * Math.sin(t * 1.1 + 2)];
    for (const i of [0, 1]) { hall.a[i] = go(hall.a[i], ga[i]); hall.b[i] = go(hall.b[i], gb[i]); }
    hall.dim = go(hall.dim, hall.tdim); hall.day += (hall.tday - hall.day) * (still.matches ? 1 : 1 - Math.exp(-dt * 9)); hall.snap = go(hall.snap, hall.tsnap);
    gl.uniform2f(U.uR, cv.width, cv.height); gl.uniform2fv(U.uA, hall.a); gl.uniform2fv(U.uB, hall.b);
    gl.uniform1f(U.uT, t); gl.uniform1f(U.uDim, hall.dim); gl.uniform1f(U.uDay, hall.day); gl.uniform1f(U.uSnap, hall.snap);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  };
  requestAnimationFrame(draw);
}

/* ---- marks ---- */
const HEAD = 'M8 60V47c0-7 5-11 11-12l6-1h7l15 12v14z';   // shoulders; the right one carries the cut corner
const icon = (name, cl = '') => `<svg class="ic ${cl}" viewBox="0 0 24 24" aria-hidden="true"><path d="${{
  play: 'M7 4.5v15l12-7.5z', pause: 'M6 5h4.2v14H6zM13.8 5H18v14h-4.2z', up: 'M12 6l7 11H5z', down: 'M12 18L5 7h14z', same: 'M5 10.4h14v3.2H5z',
  seat: 'M6 3h2.4v9.5h7.2V8.6H18V21h-2.4v-5H8.4v5H6z', clock: 'M12 3a9 9 0 1 0 .01 0zm1.2 9.8L17 15l-1.2 2-5-3.1V7h2.4z',
  out: 'M5 5h7v2.4H7.4v9.2h9.2V12H19v7H5zM13.6 4H20v6.400h-2.400V8.100l-6.200 6.200-1.700-1.700 6.200-6.200h-2.300z', tick: 'M4.500 12.500l2-2 3.500 3.500 7.500-8 2 2-9.500 10z', more: 'M5 8.500l2-2 5 5 5-5 2 2-7 7.200z',
}[name]}"/></svg>`;
const mark = (bot, cl = '') => `<svg class="mark ${cl}" viewBox="0 0 56 60" aria-hidden="true">${bot
  ? `<path class="mk" d="M16 5h18l7 7v18H16z"/><path class="ms" d="M20.500 14.500h16v5.500h-16z"/><path class="mk" d="M25 1h3v5h-3z"/><path class="mk" d="${HEAD}"/><path class="ms" d="M17 46h9v3h-9zM17 52h9v3h-9z"/>`
  : `<circle class="mk" cx="28" cy="18" r="12.500"/><path class="mk" d="${HEAD}"/>`}</svg>`;
const chair = `<svg class="chair" viewBox="0 0 56 60" aria-hidden="true"><path d="M15 4h26v25H15zM19.500 8.500v16h17v-16zM12 33h32v7H12zM13.500 40H18v18h-4.500zM38 40h4.500v18H38z" fill-rule="evenodd"/></svg>`;
const emblem = (t, h, cl = '') => `<svg class="em ${cl}" viewBox="0 0 100 124" width="${Math.round(h * 100 / 124 * 10) / 10}" height="${h}" role="img" aria-label="${t}"><use href="#em-${t}${h < 24 ? '-s' : ''}"/></svg>`;
const botTag = `<span class="bot">${mark(true)}<span>bot</span></span>`;
const side = (i, n) => n < 2 ? 0 : i / (n - 1);                    // 0 is the attacker's light, 1 the defender's
const hue = (i, n) => { const c = f1(side(i, n) * 10) / 10; return `--c:${c};--m:${f1((1 - Math.abs(2 * c - 1)) * 10) / 10}`; };
const formMarks = f => `<span class="form" role="img" aria-label="Last five, newest last: ${f.join(' ')}">${f.map(x => `<i class="f${x}">${x}</i>`).join('')}</span>`;
const delta = v => `<span class="dl ${v > 0 ? 'pos' : v < 0 ? 'neg' : ''}">${icon(v > 0 ? 'up' : v < 0 ? 'down' : 'same')}${sgn(v)}</span>`;

/* ---- state ---- */
const S = { view: 'lobby', theme: 'auto', format: 'all', joinable: false, pick: 'open-field', ladder: 'open-field', open: null, held: {}, sort: 0,
  q: { on: false, t0: 0, found: 0, ladder: null } };
const ladderOf = id => D.ladders.find(l => l.id === id);
const seatName = (t, s) => s.name ? esc(s.name) : 'Player';

/* ---- lobby ---- */
const joinable = t => t.state === 'waiting' && t.kind === 'casual' && t.seats.some(s => !s.taken);
const formats = [...new Set(D.tables.map(t => t.format))].sort((a, b) => a.length - b.length || a.localeCompare(b));
const featured = D.tables.filter(t => t.state === 'running' && t.kind === 'ranked').sort((a, b) => b.spectators - a.spectators)[0];
const next = D.tables.find(t => t.state === 'starting');

function faceoff() {
  const t = featured, P = t.seats.map(s => who(s.name));
  const half = (p, i) => `<div class="slab-half ${i ? 'cold' : 'warm'} glass"><div class="in">
      <p class="role">${i ? 'Defends' : 'Attacks'}</p><p class="mega" data-fit="${i ? 'r' : 'l'}"><span>${esc(p.name)}</span></p>
      <div class="who">${emblem(p.tier, 84)}<p><b class="num">${p.rating}</b> <span class="num pm">±${p.deviation}</span><br><span class="sub">Open Field, ${plural(p.games, 'game')}</span></p></div></div></div>`;
  const [w, r] = t.where.split(', ');
  return `<section class="face" aria-label="On the big table"><i class="gap"></i>${half(P[0], 0)}${half(P[1], 1)}
    <div class="bug cut"><p class="b1">${esc(t.name)}<br><span>table ${t.id}</span></p><p class="b2">${esc(r[0].toUpperCase() + r.slice(1))}</p><p class="b3">${esc(w.replace('siege · ', ''))}, ${t.minutes} min in<br>${t.spectators} watching</p>
    <button class="btn quiet" data-watch="${t.id}">${icon('play')}Watch</button></div></section>`;
}

function queuePanel() {
  const q = S.q, l = ladderOf(q.ladder || S.pick);
  if (q.gone) return `<div class="qrow"><div><h2>Your game is in the client</h2><p class="fine">${esc(ladderOf(q.gone).name)}. It joins the running tables below once both sides have sat down.</p></div></div><div class="qact"><button class="btn" data-act="leave">Queue again</button></div>`;
  if (!q.on) return `<h2>Ranked queue</h2>
    <div class="picks" role="radiogroup" aria-label="Ladder">${D.ladders.filter(x => x.live).map(x => `<button role="radio" class="pick" aria-checked="${x.id === S.pick}" tabindex="${x.id === S.pick ? 0 : -1}" data-pick="${x.id}"><b>${esc(x.name)}</b><span>${x.waiting ? `${x.waiting} waiting` : 'nobody waiting'}</span></button>`).join('')}</div>
    <button class="btn go" data-act="queue">Queue for ${esc(l.name)}</button>
    <p class="fine">${esc(l.format)}, <code>${esc(l.rules)}</code>. A match gives you ${l.accept_s} s to say yes. After ${l.bot_after_s} s without one, a bot takes the other seat. Nobody sees a name before the game starts.</p>`;
  if (!q.found) return `<div class="qrow"><div><h2>Queued for ${esc(l.name)}</h2><p class="fine" id="q-line"></p></div><p class="timer num" id="q-time" role="timer">00:00</p></div>
    <div class="until" aria-hidden="true"><i id="q-bar"></i></div>
    <div class="qact"><button class="btn quiet" data-act="leave">Leave the queue</button><button class="lnk" data-act="skip">Prototype: skip the wait</button></div>`;
  return `<div class="qrow"><div><h2>Your table is ready</h2><p class="fine">${esc(l.name)}. Names, factions and tiers appear when the game starts.</p></div><p class="timer num" id="q-time" role="timer">00:${l.accept_s}</p></div>
    <div class="qact"><button class="btn go" data-act="start">Start the game</button><button class="btn quiet" data-act="leave">Decline</button><div class="versus">${mark(false, 'warm')}<b>You</b><span class="slit"></span><b>Player</b>${mark(false, 'cold')}</div></div>`;
}
const nextPanel = () => `<p class="b1">Next up</p><p class="nx">${esc(next.name)}, table ${next.id}</p>
  <div class="versus sm">${mark(false, 'warm')}<b>Player</b><span class="slit"></span><b>Player</b>${mark(false, 'cold')}</div>
  <p class="cd"><b class="num" id="next-cd">${next.countdown_s}</b><span>seconds to the start. ${esc(next.where.replace('battle · ', 'Battle on '))}. Names appear then.</span></p>`;

function lineup(t) {
  const n = t.teams.length; let k = 0;
  const seats = t.teams.map((c, ti) => `<ol class="team" style="${hue(ti, n)};flex:${c}">${Array.from({ length: c }, () => {
    const i = k++, s = t.seats[i], held = S.held[t.id] === i;
    if (held) return `<li class="slot held">${mark(false)}<span>You, soon</span></li>`;
    if (s.taken) { const p = who(s.name); return `<li class="slot">${mark(p && p.bot)}<span>${seatName(t, s)}</span></li>`; }
    return `<li class="slot open"><button data-join="${t.id}" data-seat="${i}" aria-label="Join ${esc(t.name)}, seat ${i + 1}">${chair}<span>Join</span></button></li>`;
  }).join('')}</ol>`).join('');
  const open = t.seats.filter(s => !s.taken).length;
  return `<article class="lineup cut rim s${t.seats.length}" style="flex-grow:${t.seats.length};--n:${t.seats.length}"><header><h3>${esc(t.name)}</h3><p>${esc(t.format)}, ${esc(t.where)}<br><code>${esc(t.rules)}</code>, waiting for ${t.minutes} min</p></header>
    <div class="slots">${seats}</div><p class="fill">${S.held[t.id] !== undefined ? 'Your seat is held. It fills when your client sits down.' : `${plural(open, 'open seat')} of ${t.seats.length}`}</p></article>`;
}
function strip(t) {
  const n = t.teams.length; let k = 0;
  const sides = t.teams.map((c, ti) => `<div class="sd" style="${hue(ti, n)}">${Array.from({ length: c }, () => {
    const s = t.seats[k++], p = t.kind === 'ranked' && who(s.name);
    return `<p class="${s.name ? '' : 'anon'}">${p ? emblem(p.tier, 40) : ''}<span>${seatName(t, s)}</span>${p && p.bot ? mark(true) : ''}</p>`;
  }).join('')}</div>`).join('');
  const [a, ...b] = t.where.split(', '), paused = t.state === 'paused';
  return `<article class="strip s${t.state} n${n} k${Math.max(...t.teams)}"><div class="nfo"><h3>${esc(t.name)}</h3><p>${t.kind === 'ranked' ? 'Ranked' : 'Casual'} ${esc(t.format)}, table ${t.id}<br><code>${esc(t.rules)}</code></p></div>
    <div class="sides">${sides}</div>
    <div class="now"><p>${icon(paused ? 'pause' : 'play')}<b>${esc((b.length ? b.join(', ') : a.split(' · ')[1] || a))}</b><br>${esc(a.includes(' · ') && b.length ? a.replace(' · ', ', ') : a.split(' · ')[0])}${t.spectators !== null ? `<br>${t.spectators} watching` : ''}</p>
    ${paused ? '' : `<button class="btn quiet" data-watch="${t.id}" aria-label="Watch ${esc(t.name)}">Watch</button>`}</div></article>`;
}
function tablesPart() {
  const ok = t => (S.format === 'all' || t.format === S.format) && (!S.joinable || joinable(t));
  const wait = D.tables.filter(t => t.state === 'waiting' && ok(t)), run = D.tables.filter(t => ['running', 'paused'].includes(t.state) && t !== featured && ok(t));
  const seats = wait.reduce((a, t) => a + t.seats.filter(s => !s.taken).length, 0);
  return `${wait.length ? `<div class="hd"><h2>Open seats</h2><p>${plural(wait.length, 'table')} ${wait.length === 1 ? 'is' : 'are'} short of ${plural(seats, 'player')}.</p></div><div class="lineups">${wait.map(lineup).join('')}</div>` : ''}
    ${run.length ? `<div class="hd"><h2>On now</h2><p>${S.format === 'all' || featured.format === S.format ? `Siege, table ${featured.id}, is on the big table above.` : ''}</p></div><div class="strips">${run.map(strip).join('')}</div>` : ''}
    ${wait.length + run.length ? '' : `<div class="none"><p class="mega2">No ${S.format === 'all' ? '' : esc(S.format)} table${S.joinable ? ' with a free chair' : ''}.</p><p>Somebody has to be first. It might as well be you.</p><button class="btn" data-act="create">Create a table</button></div>`}`;
}
const filters = () => `<div class="filters"><div class="seg" role="group" aria-label="Format">${['all', ...formats].map(f => `<button aria-pressed="${S.format === f}" data-format="${esc(f)}">${f === 'all' ? 'All formats' : esc(f)}</button>`).join('')}</div>
  <button class="sw" role="switch" aria-checked="${S.joinable}" data-act="joinable"><i></i>Only what I can join</button><button class="btn mk-t" data-act="create">Create a table</button></div>`;

function lobby() {
  const [a, ...rest] = D.news, day = d => new Date(d + 'T12:00').toLocaleDateString('en-GB', { day: 'numeric', month: 'long' });
  return `<h1 class="vh">Lobby of ${esc(D.server.name)}</h1>${faceoff()}
  <div class="under"><section class="queue glass cut" id="queue" aria-label="Ranked queue">${queuePanel()}</section><section class="next glass cut" aria-label="Next up">${nextPanel()}</section></div>
  <section class="tables page">${filters()}<div id="tables">${tablesPart()}</div></section>
  <section class="page news"><div class="hd"><h2>News</h2></div><div class="nw">
    <article class="lead cut rim"><p class="when">${day(a.date)}, ${esc(a.type)}</p><h3>${esc(a.title)}</h3><p>${esc(a.text)}</p><dl>${a.changes.map(([k, v]) => `<div><dt>${esc(k)}</dt><dd>${esc(v)}</dd></div>`).join('')}</dl></article>
    <div>${rest.map(n => `<article class="cut rim"><p class="when">${day(n.date)}, ${esc(n.type)}</p><h3>${esc(n.title)}</h3><p>${esc(n.text)}</p></article>`).join('')}</div></div></section>
  <section class="page halls"><div class="hd"><h2>Other halls</h2><p>Each server keeps its own ladders. A rating does not travel.</p></div>
    ${D.servers.map(s => `<div class="hall"><h3>${esc(s.name)}${s.here ? ' <span>you are here</span>' : ''}</h3><p><b class="num">${s.online}</b> online</p><p><b class="num">${s.games}</b> games</p><p>Protocol <b class="num">${s.protocol}</b>${s.protocol !== D.server.protocol ? `, this hall speaks ${D.server.protocol}` : ''}</p><p class="key">${esc(s.key)}<br><span>${esc(s.vouched)}</span></p></div>`).join('')}
  </section>${foot()}`;
}
const foot = () => `<p class="page foot">${esc(D.note)} Not affiliated with the owner of the game.</p>`;

/* ---- ladder ---- */
const LO = 1000, HI = 2140, X = r => Math.max(0, Math.min(100, (r - LO) / (HI - LO) * 100));
function trend(p, W = 560, H = 190) {
  const t = p.trend, lo = Math.min(...t, p.rating - p.deviation) - 6, hi = Math.max(...t, p.rating + p.deviation) + 6, x = i => 46 + i * (W - 130) / (t.length - 1), y = v => 12 + (hi - v) / (hi - lo) * (H - 24);
  const line = t.map((v, i) => `${f1(x(i))} ${f1(y(v))}`).join('L'), xe = x(t.length - 1), b = D.bands.filter(b => b.low > lo && b.low < hi);
  return `<svg class="trend" viewBox="0 0 ${W} ${H}" role="img" aria-label="The last ten ratings: ${t.join(', ')}">
    ${b.map(b => `<path class="tick" d="M46 ${f1(y(b.low))}H${W - 84}"/><text x="40" y="${f1(y(b.low) + 4)}" text-anchor="end">${b.low}</text>`).join('')}
    <path class="fan" d="M46 ${f1(y(t[0]))}L${line}L${f1(xe)} ${H - 2}L46 ${H - 2}Z"/><path class="pmx" d="M${f1(xe)} ${f1(y(p.rating + p.deviation))}V${f1(y(p.rating - p.deviation))}"/>
    <path class="ln" d="M${line}"/><circle class="pt" cx="${f1(xe)}" cy="${f1(y(p.rating))}" r="5"/>
    <text x="${f1(xe + 12)}" y="${f1(y(p.rating + p.deviation) + 9)}">+${p.deviation}</text><text class="big" x="${f1(xe + 12)}" y="${f1(y(p.rating) + 5)}">${p.rating}</text><text x="${f1(xe + 12)}" y="${f1(y(p.rating - p.deviation) - 1)}">\u2212${p.deviation}</text></svg>`;
}
const verb = { W: 'beat', L: 'lost to', D: 'drew with' };
function details(p) {
  const at = D.tables.find(t => t.state === 'running' && t.seats.some(s => s.name === p.name)), pc = v => (v / p.games * 100).toFixed(v / p.games < .1 ? 1 : 0);
  return `<div class="more"><div>${trend(p)}<p class="cap">The last ten ratings. The bar at the end is the ±.</p></div>
    <div class="rec"><p class="wld" role="img" aria-label="${p.wins} won, ${p.draws} drawn, ${p.losses} lost"><i style="flex:${p.wins}"></i><i style="flex:${p.draws}"></i><i style="flex:${p.losses}"></i></p>
      <p><b class="num">${num(p.wins)}</b> won, <b class="num">${p.draws}</b> drawn, <b class="num">${p.losses}</b> lost: ${pc(p.wins)}% won of ${num(p.games)} games under <code>${esc(ladderOf(S.ladder).rules)}</code>.</p>
      <p>Plays ${esc(p.faction)} in ${p.share}% of ${num(p.games)} games.</p>
      <p>Last: ${verb[p.last.result]} ${esc(p.last.opponent)}, ${esc(ago(p.last.age))}, ${sgn(p.last.change)}.</p>
      ${p.rank ? `<p>${p.move ? `${p.move < 0 ? 'Up' : 'Down'} ${plural(Math.abs(p.move), 'place')} since the last count.` : 'Same place as at the last count.'}</p>` : `<p>Needs a ± of ${D.threshold} or less to be ranked.</p>`}
      ${at ? `<button class="btn quiet" data-watch="${at.id}">${icon('play')}Watch: ${esc(at.name)}, table ${at.id}</button>` : ''}</div></div>`;
}
function row(p) {
  const id = p.name, on = S.open === id, wide = p.rank < 10;
  return `<li class="row ${p.rank ? '' : 'un'} ${on ? 'on' : ''}" style="--a:${f1(X(p.rating - p.deviation))}%;--b:${f1(X(p.rating + p.deviation))}%"><button class="lt" aria-expanded="${on}" data-row="${esc(id)}">
    <span class="throw" aria-hidden="true"></span><span class="rk ${wide ? '' : 'duo'}">${p.rank ? `<span class="vh">Rank </span>${p.rank}` : '<span class="vh">Not ranked</span>'}</span><span class="es">${emblem(p.tier, 66)}</span>
    <span class="nm"><b>${esc(p.name)}</b><span>${p.bot ? botTag : ''}${esc(p.faction)}, ${num(p.games)} games</span></span>${formMarks(p.form)}
    <span class="rt num"><b>${p.rating}</b><i>±${p.deviation}</i>${delta(p.delta)}</span></button>${on ? details(p) : ''}</li>`;
}
function slab(p) {
  return `<li class="tower t${p.rank} glass cut"><button data-row="${esc(p.name)}" aria-expanded="${S.open === p.name}"><span class="giant" aria-hidden="true">${p.rank}</span><span class="vh">Rank ${p.rank}</span>
    <span class="tw">${emblem(p.tier, p.rank === 1 ? 148 : 116)}<b class="tn" data-fit="l"><span>${esc(p.name)}</span></b><span class="tr num"><b>${p.rating}</b><i>±${p.deviation}</i></span>
    <span class="ts">${p.bot ? botTag : ''}${esc(p.faction)}, ${num(p.games)} games ${delta(p.delta)}</span></span></button></li>`;
}
function standings(l) {
  if (l.id === 'open-field') {
    const top = D.ladder.slice(0, 3), o = top.find(p => p.name === S.open), bands = D.bands.filter(b => b.low > LO);
    const lines = bands.map((b, i) => `--b${i}:${f1(X(b.low))}%`).join(';');
    return `<ol class="towers">${top.map(slab).join('')}</ol><div id="topmore">${o ? `<div class="row on lone">${details(o)}</div>` : ''}</div>
      <div class="scale" aria-hidden="true">${bands.map(b => `<span style="--x:${f1(X(b.low))}%"><b class="num">${b.low}</b> ${b.tier}</span>`).join('')}</div>
      <div class="rows" style="${lines}"><ol start="4">${D.ladder.slice(3).map(row).join('')}</ol></div>
      <p class="how">The light on a row reaches as far as its rating. It fades over the ±: the softer the end, the less is known.</p>
      <div class="hd"><h2>Rated, not ranked</h2><p>The ± is above ${D.threshold}. More games bring it down.</p></div><div class="rows" style="${lines}"><ol>${D.unranked.map(row).join('')}</ol></div>`;
  }
  const running = D.tables.filter(t => t.kind === 'ranked' && t.name === l.name && t.state === 'running');
  if (l.live) return `<div class="empty"><p class="mega2">${l.players} players, not one of them in this prototype.</p><p>The sample data has standings for Open Field only. ${esc(l.name)} is live on the server: season ${l.season}, ${l.waiting ? `${l.waiting} waiting` : 'nobody waiting'}.</p></div>
      ${running.length ? `<div class="hd"><h2>On now</h2></div><div class="strips">${running.map(strip).join('')}</div>` : ''}`;
  const like = D.tables.filter(t => t.kind === 'casual' && t.where.startsWith('whole game') && t.format === (l.id === 'whole-2v2' ? '2v2' : '1v1'));
  return `<ol class="towers dark" aria-hidden="true">${[1, 2, 3].map(i => `<li class="tower t${i} glass cut"><span class="giant">${i}</span><span class="tw">${emblem('unranked', i === 1 ? 148 : 116)}<b class="tn" data-fit="l"><span>Nobody yet</span></b></span></li>`).join('')}</ol>
    <div class="empty"><p class="mega2">Not open yet.</p><p>${esc(l.format)} under <code>${esc(l.rules)}</code>. The slabs are ready, the ratings are not. Whole games are casual for now.</p></div>
    ${like.length ? `<div class="hd"><h2>The casual version</h2></div>${like.some(t => t.state === 'waiting') ? `<div class="lineups">${like.filter(t => t.state === 'waiting').map(lineup).join('')}</div>` : ''}<div class="strips">${like.filter(t => t.state !== 'waiting').map(strip).join('')}</div>` : ''}`;
}
function ladder() {
  const l = ladderOf(S.ladder), busy = S.q.on;
  return `<section class="page lad"><div class="lh"><div class="title glass cut"><h1>${esc(l.name)}</h1><p>${l.live ? `Season ${l.season}, ${esc(l.format)}, ${plural(l.players, 'player')}. ` : `${esc(l.format)}. `}Rules <code>${esc(l.rules)}</code>${l.hash ? `, hash <code>${esc(l.hash)}</code>` : ''}</p></div>
    ${l.live ? `<button class="btn go" data-act="queue-here">${busy ? 'To the queue' : `Queue for ${esc(l.name)}`}</button>` : ''}</div>
    <div class="seg lads" role="group" aria-label="Ladder">${D.ladders.map(x => `<button aria-pressed="${x.id === l.id}" data-ladder="${x.id}">${esc(x.name)}${x.live ? '' : '<span>not open yet</span>'}</button>`).join('')}</div>
    <div id="standings">${standings(l)}</div></section>${foot()}`;
}

/* ---- wiki ---- */
const flagWord = { two_hex: 'take two hexes', flying: 'fly', alive: 'are alive' };
const srcWord = { wiki: 'Wiki', vcmi: 'VCMI', observation: 'Observed' };
function griffin() {
  const w = D.wiki, a = w.griffin, b = w.royal_griffin, q = w.quirk;
  const T = [['Attack', 'attack'], ['Defence', 'defense'], ['Damage', 'damage'], ['Hit points', 'hit_points'], ['Speed', 'speed'], ['Growth a week', 'growth'], ['Gold', 'cost'], ['Fight value', 'fight_value'], ['AI value', 'ai_value']];
  const v = (c, k) => k === 'cost' ? c.cost.gold : k === 'damage' ? c.damage.join('\u2013') : c[k];
  const total = Object.values(D.rule_counts).reduce((x, y) => x + y, 0);
  return `<article class="wiki"><header class="hero"><div class="pic">${griffinSVG('gr')}</div><div class="ttl"><h1><span data-fit="l">${esc(a.name)}</span></h1>
      <div class="l3 glass cut"><p class="l3a">${esc(w.griffin_text)}</p><p class="l3b">Castle, level ${a.level}. Upgrades to ${esc(b.name)}.</p></div></div></header>
    <section class="page tape"><div class="tp"><h2 class="ta">${esc(a.name)}</h2><p>The tale of the tape,<br><code>base:faithful</code></p><h2 class="tb">${esc(b.name)}</h2></div>
      <dl>${T.map(([l, k]) => { const x = v(a, k), y = v(b, k), d = String(x) !== String(y), m = Math.max(parseInt(x), parseInt(y)); return `<div class="${d ? 'df' : ''}" style="--l:${f1(parseInt(x) / m * 100)}%;--r:${f1(parseInt(y) / m * 100)}%"><dd class="num">${x}</dd><dt>${l}</dt><dd class="num">${y}</dd></div>`; }).join('')}
        <div class="df wd"><dd>twice a round</dd><dt>Strikes back</dt><dd>every time</dd></div></dl>
      <p class="how">Heavy numbers changed with the upgrade. Both ${a.flags.map(f => flagWord[f]).join(', ').replace(/, ([^,]*)$/, ' and $1')}.</p></section>
    <section class="page rules"><div class="hd"><h2>The rules behind it</h2></div>
      ${w.rules.map(r => { const m = r.summary.match(/^(.*?[.;:]) (.*)$/s) || [0, r.summary, '']; return `<article class="rule"><p class="rid"><b>${esc(r.id)}</b><span>${icon('tick')}${esc(r.status)}</span></p><div><h3>${esc(r.title)}</h3><p>${esc(r.summary)}</p>
        <details><summary>${icon('more')}${plural(r.sources.length, 'source')}</summary><ul>${r.sources.map(s => `<li><b>${srcWord[s.kind] || esc(s.kind)}</b><span>${esc(s.ref)}${s.url ? ` <a href="${esc(s.url)}" rel="noreferrer">Open the page</a>` : ''}</span><em>${esc(s.confidence)} confidence</em></li>`).join('')}</ul></details>
        ${r.quirks.length ? `<p class="qk">Quirk ${r.quirks.map(x => x === q.id ? `<a href="#griffin" data-to="quirk">${esc(x)}</a>` : `<b>${esc(x)}</b>`).join(', ')}</p>` : ''}</div></article>`; }).join('')}</section>
    <section class="page two"><article class="quirk cut rim" id="quirk" tabindex="-1"><p class="when">Quirk ${esc(q.id)}, ${esc(q.stance)}</p><h2>${esc(q.title)}</h2><p>${esc(q.text)}</p><code>${esc(q.flag)}</code>
        <dl><div class="${q.faithful ? 'y' : ''}"><dt>base:faithful</dt><dd>${q.faithful ? 'on' : 'off'}</dd></div><div class="${q.strict_fixed ? 'y' : ''}"><dt>base:strict-fixed</dt><dd>${q.strict_fixed ? 'on' : 'off'}</dd></div></dl></article>
      <article class="mod"><h2>For modders</h2><p>A tougher Griffin, in one file. The ruleset it makes gets a hash of its own.</p><pre tabindex="0"><code>${esc(w.override)}</code></pre><button class="btn" data-act="copy">Copy the override</button></article></section>
    <section class="page shelf"><p><b>${num(total)} rules on the shelf.</b> ${Object.entries(D.rule_counts).map(([k, n]) => `${k} ${n}`).join(', ')}.</p></section>${foot()}</article>`;
}

/* ---- kit ---- */
function kit() {
  const set = Object.keys(TIERS), chips = [['Taken', false, 'mossback', ''], ['Before the start', false, 'Player', 'anon'], ['Bot', true, 'ckpt-7', ''], ['Yours, client opening', false, 'You, soon', 'held']];
  return `<section class="page kit"><div class="title glass cut"><h1>Floodlight</h1></div><div class="kg">
    <section class="ems"><h2>Tier emblems</h2><p>One plate, one lamp at its foot. The tier is the number of beams it throws: none, one, two, three, five. Platinum's leave the plate.</p>
      ${['dark', 'light'].map(g => `<div class="ground" data-theme="${g}"><div class="big">${set.map(t => `<figure>${emblem(t, 160)}<figcaption>${t}</figcaption></figure>`).join('')}</div><div class="szs">${[64, 32, 16].map(s => `<div class="sz">${set.map(t => emblem(t, s)).join('')}<span class="num">${s} px</span></div>`).join('')}</div></div>`).join('')}</section>
    <section class="btns"><h2>Buttons</h2><div class="bl2"><button class="btn go">Queue for Siege</button><button class="btn">Create a table</button><button class="btn quiet">Leave the queue</button><button class="btn" disabled>Not open yet</button><a href="#griffin">A link to the Griffin</a></div>
      <div class="seg" role="group" aria-label="Sample filter">${['1v1', '2v2', '3v3'].map((x, i) => `<button aria-pressed="${!i}" data-demo>${x}</button>`).join('')}</div><button class="sw" role="switch" aria-checked="true" data-demo><i></i>Only what I can join</button></section>
    <section class="seats"><h2>A seat and its states</h2><ol class="team" style="--c:0;--m:0">${chips.map(([l, b, n, c]) => `<li><div class="slot ${c}">${mark(b)}<span>${n}</span></div><p>${l}</p></li>`).join('')}<li><div class="slot open"><button data-join="413" data-seat="1" aria-label="Join, sample">${chair}<span>Join</span></button></div><p>Open</p></li></ol></section>
    <section class="panel glass cut"><h2>A panel</h2><p>Smoked glass over the beams. The edge takes its colour from where it hangs: vermilion on the left, white where the beams cross, ice on the right.</p><p class="num pn">1846 <span>±62</span></p></section>
    <section class="shape"><h2>The corners</h2><p>What announces has its top right corner cut, always 32 degrees off the vertical; what holds data is square; what you press is round.</p><div class="shp" aria-hidden="true"><i class="cut">announces</i><i>holds data</i><i class="rnd">you press it</i></div></section>
    <section class="verdict"><h2>Best at, and the price</h2><p>Best at making a result feel like an event: a match, a rank and a creature all stand in the same light. It costs a WebGL canvas behind every page, and glass dark enough to read by, so the beams stay in the gaps.</p></section>
  </div></section>${foot()}`;
}

/* ---- the bar and the ticker ---- */
const NAV = [['lobby', 'Lobby'], ['ladder', 'Ladders'], ['griffin', 'Wiki'], ['kit', 'Kit']];
function bar() {
  const w = a => /min/.test(a) ? parseInt(a) : / h/.test(a) ? parseInt(a) * 60 : a === 'yesterday' ? 1440 : parseInt(a) * 1440;
  const it = [...everyone].sort((a, b) => w(a.last.age) - w(b.last.age)).map(p => `<li><b>${esc(p.name)}</b> ${verb[p.last.result]} <b>${esc(p.last.opponent)}</b> <span class="num">${sgn(p.last.change)}</span> <em>${esc(ago(p.last.age))}</em></li>`).join('');
  $('#bar').innerHTML = `<a class="ident" href="#lobby"><svg viewBox="0 0 48 40" aria-hidden="true"><path class="ia" d="M2 2h9l31 36H26z"/><path class="ib" d="M46 2h-9L6 38h16z"/></svg><span>${esc(D.server.name)}</span></a>
    <nav aria-label="Sections">${NAV.map(([h, n]) => `<a href="#${h}">${n}</a>`).join('')}</nav>
    <div class="qchip" id="qchip" hidden></div>
    <div class="tk"><div class="tick" role="region" aria-label="Latest results"><div class="run"><ul>${it}</ul><ul aria-hidden="true">${it}</ul></div></div>
    <button class="rb" data-act="tick" aria-label="Pause the ticker">${icon('pause')}</button><button class="thc" data-act="theme"></button></div>
    <div class="th" role="group" aria-label="Theme">${['auto', 'dark', 'light'].map(t => `<button data-theme-set="${t}">${t[0].toUpperCase() + t.slice(1)}</button>`).join('')}</div>`;
}

/* ---- dialogs ---- */
const dlg = $('#dlg');
const close = `<button class="btn quiet" data-act="close">Not now</button>`;
function ask(html) { dlg.innerHTML = `<div class="dg cut rim">${html}</div>`; if (!dlg.open) dlg.showModal(); }
const link = (t, seat) => `${D.server.address}, table ${t}${seat === undefined ? '' : `, seat ${seat + 1}`}`;
const keyLine = `<p class="fine">This hall's key is <code>${esc(D.server.key)}</code>. The client shows the key it reaches. If the two differ, leave.</p>`;
function handover(id, seat, verbing = 'Join') {
  const t = D.tables.find(t => t.id === id), w = verbing === 'Watch';
  ask(`<h2 id="dlg-t">${w ? 'Watch' : 'Your seat at'} ${esc(t.name)}</h2><p>${w ? 'The table is shown in the client, not here.' : 'The game is played in the client, not here.'} This button hands ${w ? 'the table' : 'your seat'} over to it; ${w ? 'this page stays open.' : 'this page then shows the table fill.'}</p>
    <p class="addr"><code>${esc(link(t.id, seat))}</code></p>${keyLine}
    <div class="qact"><button class="btn go" data-hand="${t.id}" data-seat="${seat ?? ''}">Open the client</button>${close}</div><p class="fine">Prototype: no client opens. ${w ? '' : 'The seat is marked as held.'}</p>`);
}

/* ---- rendering ---- */
const VIEWS = { lobby, ladder, griffin, kit }, CROSS = { lobby: [.5, .33], ladder: [.5, .43], griffin: [.66, .42], kit: [.5, .6] };
const DEFAULT = { lobby: 'dark', ladder: 'dark', griffin: 'light', kit: 'dark' };
function fit(root = document) {
  $$('[data-fit]', root).forEach(e => { const s = e.firstElementChild || e; e.style.setProperty('--f', 1); const k = e.clientWidth / s.scrollWidth; e.style.setProperty('--f', Math.min(1, k * .995)); });
}
function applyTheme() {
  const t = S.theme === 'auto' ? DEFAULT[S.view] : S.theme, r = document.documentElement;
  r.dataset.theme = t; hall.tday = t === 'light' ? 1 : 0; $$('[data-theme-set]').forEach(b => b.setAttribute('aria-pressed', b.dataset.themeSet === S.theme)); $('.thc').textContent = `Theme: ${S.theme}`; hall.wake?.();
}
window.setTheme = t => { if (['auto', 'dark', 'light'].includes(t)) { S.theme = t; applyTheme(); } };
function render() {
  document.documentElement.dataset.view = S.view; $('#view').innerHTML = VIEWS[S.view](); document.title = `${NAV.find(n => n[0] === S.view)[1]}, ${D.server.name}`;
  $$('#bar nav a').forEach(a => a.getAttribute('href') === '#' + S.view ? a.setAttribute('aria-current', 'page') : a.removeAttribute('aria-current'));
  hall.full = S.view === 'griffin' ? .86 : 1; hall.ta = innerWidth < 700 && S.view === 'griffin' ? [.5, .4] : CROSS[S.view]; applyTheme(); fit(); light(); paintQueue();
}
function route(first) {
  const h = location.hash.slice(1), v = VIEWS[h] ? h : 'lobby'; if (v === S.view && !first) return;
  S.view = v; render(); scrollTo(0, 0); if (!first) $('#view').focus({ preventScroll: true });
}
// The house lights: the beams are full at the top of a page and step back where there is much to read.
function light() { hall.tdim = (hall.full || 1) * Math.max(innerWidth < 700 ? .28 : .44, 1 - Math.max(0, scrollY - innerHeight * .25) / (innerHeight * .8)); hall.wake?.(); }

/* ---- the queue ---- */
function paintQueue() {
  const q = S.q, l = q.on && ladderOf(q.ladder), chip = $('#qchip'), now = performance.now();
  hall.seek = q.on && !q.found ? 1 : 0; hall.tsnap = q.found ? 1 : 0;
  if (!q.on) { chip.hidden = true; return; }
  let txt, s = (now - q.t0) / 1000;
  if (!q.found) {
    if (s >= l.bot_after_s) return found(true);
    txt = mmss(s); const left = Math.ceil(l.bot_after_s - s), e = $('#q-line');
    if (e) { e.textContent = `${l.waiting ? `${l.waiting} waiting with you.` : 'Nobody else is waiting.'} A bot takes the other seat in ${left} s.`; $('#q-bar').style.transform = `scaleX(${s / l.bot_after_s})`; }
  } else {
    const left = l.accept_s - (now - q.found) / 1000; if (left <= 0) { leave(); say('Time ran out. You left the queue.'); return; }
    txt = mmss(Math.ceil(left));
  }
  const t = $('#q-time'); if (t) t.textContent = txt;
  chip.hidden = S.view === 'lobby'; if (!chip.hidden) chip.innerHTML = `<a href="#lobby">${q.found ? 'Table ready' : 'In queue'} <b class="num">${txt}</b></a>`;
}
const redrawQueue = () => { const e = $('#queue'); if (e) { e.innerHTML = queuePanel(); e.classList.toggle('waiting', S.q.on && !S.q.found); e.classList.toggle('found', !!S.q.found); } paintQueue(); };
function start(id) { S.q = { on: true, t0: performance.now(), found: 0, ladder: id }; redrawQueue(); say(`In the queue for ${ladderOf(id).name}.`); }
function found() { S.q.found = performance.now(); redrawQueue(); say('Your table is ready. Start the game within 30 seconds.'); }
function leave() { S.q = { on: false }; redrawQueue(); }
setInterval(paintQueue, 250);
const t0 = performance.now(); setInterval(() => { const e = $('#next-cd'); if (e) e.textContent = Math.max(0, next.countdown_s - Math.floor((performance.now() - t0) / 1000) % (next.countdown_s + 3)); }, 500);

/* ---- events ---- */
function openRow(name) {
  const was = S.open; S.open = was === name ? null : name; const y = scrollY; $('#standings').innerHTML = standings(ladderOf(S.ladder)); fit($('#standings')); scrollTo(0, y);
  $(`[data-row="${CSS.escape(name)}"]`)?.focus({ preventScroll: true });
}
const acts = {
  queue: () => start(S.pick), leave, skip: () => found(), close: () => dlg.close(),
  'queue-here': () => { if (!S.q.on) { S.pick = S.ladder; start(S.ladder); } location.hash = '#lobby'; },
  start: () => ask(`<h2 id="dlg-t">Over to the client</h2><p>The battle is played there. Your seat is confirmed; the other name appears when the game starts.</p><p class="addr"><code>${esc(D.server.address)}, ${esc(ladderOf(S.q.ladder).name)}</code></p>${keyLine}<div class="qact"><button class="btn go" data-act="started">Open the client</button>${close}</div><p class="fine">Prototype: no client opens.</p>`),
  started: () => { const l = S.q.ladder; dlg.close(); S.q = { on: false, gone: l }; redrawQueue(); say('Handed over to the client.'); },
  create: () => ask(`<h2 id="dlg-t">Create a table</h2><p>Map, format and rules are set in the client; it knows what you have installed. The table then appears here, with its open seats.</p><p class="addr"><code>${esc(D.server.address)}, new table</code></p>${keyLine}<div class="qact"><button class="btn go" data-act="close">Open the client</button>${close}</div><p class="fine">Prototype: no client opens.</p>`),
  joinable: b => { S.joinable = !S.joinable; b.setAttribute('aria-checked', S.joinable); $('#tables').innerHTML = tablesPart(); },
  theme: () => window.setTheme({ auto: 'dark', dark: 'light', light: 'auto' }[S.theme]),
  tick: b => { const p = $('.tick').classList.toggle('stop'); b.innerHTML = icon(p ? 'play' : 'pause'); b.setAttribute('aria-label', p ? 'Run the ticker' : 'Pause the ticker'); },
  copy: async b => { try { await navigator.clipboard.writeText(D.wiki.override); b.textContent = 'Copied'; } catch { b.textContent = 'Select it by hand'; } setTimeout(() => b.textContent = 'Copy the override', 1800); },
};
document.addEventListener('click', e => {
  const b = e.target.closest('button,a'); if (!b) { if (e.target === dlg) dlg.close(); return; } const d = b.dataset;
  if (d.act) acts[d.act](b);
  else if (d.pick) { S.pick = d.pick; redrawQueue(); $(`[data-pick="${d.pick}"]`).focus(); }
  else if (d.format) { S.format = d.format; $$('[data-format]').forEach(x => x.setAttribute('aria-pressed', x === b)); $('#tables').innerHTML = tablesPart(); }
  else if (d.ladder) { S.ladder = d.ladder; S.open = null; render(); $(`[data-ladder="${d.ladder}"]`).focus({ preventScroll: true }); }
  else if (d.row) openRow(d.row);
  else if (d.join) handover(+d.join, +d.seat);
  else if (d.watch) handover(+d.watch, undefined, 'Watch');
  else if (d.hand) { dlg.close(); if (d.seat !== '') { S.held[d.hand] = +d.seat; if ($('#tables')) $('#tables').innerHTML = tablesPart(); say('Your seat is held until the client sits down.'); } }
  else if (d.themeSet) window.setTheme(d.themeSet);
  else if (d.to) { e.preventDefault(); const t = $('#' + d.to); t.scrollIntoView({ behavior: still.matches ? 'auto' : 'smooth', block: 'center' }); t.focus({ preventScroll: true }); }
  else if ('demo' in d) b.hasAttribute('aria-checked') ? b.setAttribute('aria-checked', b.getAttribute('aria-checked') !== 'true') : $$('[data-demo]', b.parentNode).forEach(x => x.setAttribute('aria-pressed', x === b));
});
document.addEventListener('keydown', e => {
  const r = e.target.closest?.('[data-pick]'), k = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key]; if (!r || !k) return;
  e.preventDefault(); const all = $$('[data-pick]'); all[(all.indexOf(r) + k + all.length) % all.length].click();
});
$('#symbols').innerHTML = Object.keys(TIERS).map(t => `<symbol id="em-${t}" viewBox="0 0 100 124" overflow="visible">${emblemArt(t)}</symbol><symbol id="em-${t}-s" viewBox="0 0 100 124" overflow="visible">${emblemArt(t, true)}</symbol>`).join('');
addEventListener('hashchange', () => route()); addEventListener('resize', () => fit()); addEventListener('scroll', light, { passive: true });
document.fonts?.ready.then(() => fit()); document.fonts?.addEventListener?.('loadingdone', () => fit());
bar(); route(true); Object.assign(hall, { a: [...hall.ta], b: [...hall.ta], day: hall.tday }); startHall();
