/* Altitude: rating is height. Plain JavaScript, no framework. The data are ../data.js; nothing here invents a number. */
const D = window.DATA;
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const esc = v => String(v).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
const still = matchMedia('(prefers-reduced-motion: reduce)');
const num = n => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, '\u202f');
const WORDS = ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven', 'twelve'];
const word = (n, cap) => { const w = WORDS[n] ?? String(n); return cap ? w[0].toUpperCase() + w.slice(1) : w; };
const mmss = s => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
const signed = n => n > 0 ? '+' + n : n < 0 ? '\u2212' + -n : '\u00b10';
/* ---------- the griffin: blades (feathers) along bones, painted from the back forward ---------- */
const P = n => Math.round(n * 10) / 10;
const mix = (a, b, t) => a + (b - a) * t;
function spline(pts, closed, k = 0.5) { // Catmull-Rom through points, as cubic Béziers
  const n = pts.length, g = i => closed ? pts[(i + n) % n] : pts[Math.max(0, Math.min(n - 1, i))];
  let d = `M${P(pts[0][0])} ${P(pts[0][1])}`;
  for (let i = 0; i < (closed ? n : n - 1); i++) {
    const a = g(i - 1), b = g(i), c = g(i + 1), e = g(i + 2), f = k / 3;
    d += `C${P(b[0] + (c[0] - a[0]) * f)} ${P(b[1] + (c[1] - a[1]) * f)} ${P(c[0] - (e[0] - b[0]) * f)} ${P(c[1] - (e[1] - b[1]) * f)} ${P(c[0])} ${P(c[1])}`;
  }
  return d + (closed ? 'Z' : '');
}
// One blade: a centre line from (x,y) at angle a (degrees, y up), bent by `bend`; two vanes, the leading one narrow.
function blade(x, y, a, len, w, bend = 0, belly = 0.62) {
  const r = a * Math.PI / 180, dx = Math.cos(r), dy = -Math.sin(r), nx = -dy, ny = dx, L = [], R = [], C = [], N = 22;
  for (let i = 0; i <= N; i++) {
    const t = 1 - Math.pow(1 - i / N, 1.7), b = bend * len * t * t, cx = x + dx * len * t + nx * b, cy = y + dy * len * t + ny * b;
    const u = Math.min(1, t / belly), q = w * (0.3 + 0.7 * u * u * (3 - 2 * u)) * (t > belly ? Math.pow(1 - Math.pow((t - belly) / (1 - belly), 2.3), 0.62) : 1);
    C.push([cx, cy]); L.push([cx + nx * q * 0.64, cy + ny * q * 0.64]); R.push([cx - nx * q * 0.36, cy - ny * q * 0.36]);
  }
  const l = a => a.map(p => P(p[0]) + ' ' + P(p[1])).join('L');
  return { wide: `M${l(C)}L${l(L.reverse())}Z`, lead: `M${l(C)}L${l(R.reverse())}Z`, rib: 'M' + l(C.slice(0, N - 1)), x, y, tx: C[N][0], ty: C[N][1] };
}
let gid = 0;
// A row of blades: base points run along `line`, angle, length and width are interpolated from first to last.
function row(line, n, ang, len, wid, bend, cols, o = {}) {
  const at = t => { // point on the polyline
    const m = line.length - 1, i = Math.min(m - 1, Math.floor(t * m)), f = t * m - i;
    return [mix(line[i][0], line[i + 1][0], f), mix(line[i][1], line[i + 1][1], f)];
  };
  const cv = (a, t) => { const m = a.length - 1, i = Math.min(m - 1, Math.floor(t * m)), f = t * m - i, s = f; return mix(a[i], a[i + 1], s); };
  let out = '', defs = '';
  const idx = [...Array(n).keys()]; if (o.rev) idx.reverse();
  for (const i of idx) {
    const t = n === 1 ? 0 : i / (n - 1), [x, y] = at(t), b = blade(x, y, cv(ang, t), cv(len, t), cv(wid, t), cv(bend, t), o.belly), id = 'gf' + gid++;
    defs += `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${P(b.x)}" y1="${P(b.y)}" x2="${P(b.tx)}" y2="${P(b.ty)}">${cols.map((c, k) => `<stop offset="${c[1]}" stop-color="${c[0]}"/>`).join('')}</linearGradient>`;
    out += `<path d="${b.wide}" fill="url(#${id})"/><path d="${b.lead}" fill="url(#${id})"/><path d="${b.lead}" fill="${o.lead || '#fff'}" opacity="${o.leadA ?? 0.22}"/><path d="${b.rib}" fill="none" stroke="${o.rib || '#fff'}" stroke-width="${o.ribW || 1.2}" opacity="${o.ribA ?? 0.5}"/>`;
  }
  return `<defs>${defs}</defs>${out}`;
}
function griffin(night) {
  const c = night
    ? { ink: '#030707', deep: '#0b2023', umber: '#241612', rust: '#5c321e', apr: '#b56c38', bone: '#eed3a6', far: '#12302f', far2: '#4b665c', rim: '#ffe9bf', shade: '#061517' }
    : { ink: '#15110e', deep: '#16393a', umber: '#43231a', rust: '#93461d', apr: '#e18f4c', bone: '#fdebcb', far: '#4f7a75', far2: '#cdd6c2', rim: '#fff8e6', shade: '#123234' };
  const S = [748, 590], E = [676, 486], W = [744, 352], S2 = [818, 570], E2 = [806, 474], W2 = [890, 374];
  const shape = (pts, fill, x = '', k = 0.5) => `<path d="${spline(pts, true, k)}" fill="${fill}" ${x}/>`;
  const line = (pts, col, w, x = '') => `<path d="${spline(pts, false)}" fill="none" stroke="${col}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round" ${x}/>`;
  const lin = (id, x1, y1, x2, y2, st) => `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}">${st.map(s => `<stop offset="${s[0]}" stop-color="${s[1]}"${s[2] != null ? ` stop-opacity="${s[2]}"` : ''}/>`).join('')}</linearGradient>`;
  const barred = [[c.umber, 0], [c.rust, 0.34], [c.apr, 0.52], [c.rust, 0.57], [c.apr, 0.64], [c.apr, 0.7], [c.rust, 0.745], [c.apr, 0.8], [c.bone, 0.93], [c.bone, 1]];
  let s = `<defs>${lin('gb', 660, 580, 640, 742, [[0, c.apr], [0.28, c.rust], [0.7, c.umber], [1, c.deep]])}${lin('gl', 520, 620, 330, 850, [[0, c.apr], [0.35, c.rust], [0.8, c.umber], [1, c.deep]])}${lin('gf', 520, 660, 380, 800, [[0, c.umber], [1, c.deep]])}${lin('gbk', 1000, 490, 1040, 575, [[0, c.apr], [0.35, c.umber], [1, c.ink]])}${lin('gt', 850, 760, 960, 830, [[0, c.apr], [0.6, c.rust], [1, c.umber]])}${lin('gsh', 760, 600, 560, 420, [[0, c.shade, 0.75], [0.55, c.shade, 0.22], [1, c.shade, 0]])}</defs>`;
  const r = (...a) => { s += row(...a); };
  // far wing, seen through the air
  r([W2, E2, S2], 9, [150, 168, 182], [236, 206, 150], [40, 40, 36], [0.05, 0.03, 0], [[c.far, 0], [c.far2, 1]], { ribA: 0.22, leadA: 0.12 });
  r([[W2[0] - 6, W2[1] + 10], W2, [W2[0] + 10, W2[1] + 2]], 9, [146, 110, 62], [262, 300, 228], [41, 42, 29], [0.1, 0.12, 0.18], [[c.far, 0], [c.far2, 0.88], [c.far, 1]], { ribA: 0.3, leadA: 0.14 });
  r([[W2[0] + 6, W2[1] + 4], E2, S2], 10, [108, 155, 170], [120, 118, 90], [36, 36, 34], [0.08, 0.05, 0], [[c.far, 0], [c.far2, 1.1]], { ribA: 0.2, leadA: 0.1 });
  r([[W2[0] + 8, W2[1] + 2], E2, S2], 11, [100, 150, 168], [62, 62, 56], [28, 28, 28], [0.08, 0.05, 0], [[c.deep, -0.4], [c.far2, 1.3]], { ribA: 0.15, leadA: 0.1 });
  s += `<path d="M900 366C880 398 838 438 822 474C814 500 822 540 838 566C826 582 806 580 798 566C790 530 790 494 800 468C822 424 860 388 900 366Z" fill="${c.far}"/><path d="M900 366C880 398 838 438 822 474C814 500 822 540 838 566" stroke="${c.far2}" stroke-width="3" fill="none" opacity=".8"/>`;
  // tail: a whip with a tuft of blades
  s += line([[470, 640], [404, 634], [340, 656], [276, 672], [214, 650], [184, 596]], c.umber, 15) + line([[470, 637], [404, 631], [340, 653], [276, 669], [216, 647], [186, 598]], c.rust, 9) + line([[464, 632], [404, 627], [340, 649], [282, 664]], c.apr, 2.5, 'opacity=".8"');
  r([[190, 612], [185, 596], [185, 590]], 7, [186, 128, 78], [58, 128, 70], [17, 25, 17], [0.14, 0.06, -0.12], [[c.umber, 0], [c.rust, 0.45], [c.apr, 0.8], [c.bone, 1]], { ribA: 0.3 });
  // far legs, in shade
  s += shape([[560, 690], [512, 736], [452, 748], [408, 740], [392, 750], [362, 784], [330, 800], [322, 812], [334, 820], [368, 818], [396, 800], [424, 776], [500, 776], [566, 752], [612, 706]], 'url(#gf)');
  s += talon(890, 738, -12, 0.84, c.deep, c.deep, line, [[812, 694], [846, 730], [890, 738]]);
  // the body, one long line from nape to haunch, lit along the back
  s += shape([[884, 540], [820, 572], [742, 586], [640, 594], [548, 604], [486, 618], [456, 650], [462, 690], [510, 708], [580, 694], [640, 690], [704, 716], [780, 726], [826, 694], [862, 630], [892, 572]], 'url(#gb)');
  s += `<path d="${spline([[724, 604], [640, 612], [560, 622], [500, 640], [560, 634], [640, 628], [716, 624]], true)}" fill="${c.bone}" opacity=".3"/>`;
  for (const [d, o] of [[0, 0.5], [17, 0.36], [34, 0.24], [51, 0.15]]) s += line([[712 - d, 632 + d], [668 - d, 640 + d * 0.9], [622 - d * 0.7, 656 + d * 0.6], [590 - d * 0.4, 682 + d * 0.2]], c.apr, 2, `opacity="${o}"`);
  // haunch and near hind leg
  s += shape([[540, 612], [488, 616], [456, 644], [440, 690], [420, 728], [380, 748], [338, 744], [318, 750], [298, 782], [268, 812], [232, 826], [212, 838], [220, 850], [262, 852], [298, 842], [326, 812], [350, 784], [416, 790], [482, 780], [534, 750], [572, 702], [584, 650]], 'url(#gl)');
  s += `<path d="${spline([[552, 618], [496, 620], [462, 648], [446, 694], [426, 732], [462, 690], [474, 656], [504, 632]], true)}" fill="${c.bone}" opacity=".42"/>`;
  for (const [d, o] of [[0, 0.5], [14, 0.4], [28, 0.3], [42, 0.2]]) s += line([[556 - d * 0.2, 634 + d], [520 - d * 0.3, 648 + d], [494 - d * 0.2, 682 + d], [470 - d * 0.3, 726 + d * 0.5]], c.bone, 1.8, `opacity="${o}"`);
  s += shape([[580, 660], [560, 712], [516, 748], [452, 768], [380, 772], [420, 786], [484, 778], [534, 750], [570, 706]], c.ink, 'opacity=".3"');
  s += line([[436, 744], [384, 760], [342, 754]], c.apr, 2.5, 'opacity=".6"') + line([[232, 844], [240, 836], [254, 832]], c.ink, 2, 'opacity=".6"') + line([[250, 849], [260, 841], [274, 838]], c.ink, 2, 'opacity=".6"');
  // near foreleg: feathered to the knee, then a bird's
  s += talon(916, 796, -12, 1, 'url(#gt)', c.ink, line, [[812, 736], [864, 784], [916, 796]], c.bone);
  r([[768, 690], [806, 722], [838, 742]], 7, [288, 304, 322], [76, 70, 54], [32, 30, 24], [0.12, 0.12, 0.1], [[c.umber, 0], [c.rust, 0.5], [c.apr, 1]], { ribA: 0.25 });
  // breast, in five rows from the keel up, combed back by the wind
  r([[728, 694], [788, 706], [850, 676]], 9, [196, 212, 226], [74, 84, 72], [32, 34, 32], [-0.06, 0, 0.1], [[c.umber, 0], [c.rust, 0.7], [c.apr, 1.1]], { ribA: 0.2 });
  r([[732, 664], [796, 674], [866, 640]], 9, [198, 216, 230], [80, 86, 72], [32, 34, 30], [-0.06, 0, 0.1], [[c.umber, 0], [c.rust, 0.4], [c.apr, 1]], { ribA: 0.22 });
  r([[738, 630], [804, 638], [880, 604]], 10, [200, 218, 236], [82, 84, 68], [31, 33, 29], [-0.06, 0, 0.1], [[c.rust, 0], [c.apr, 0.7], [c.bone, 1.1]], { ribA: 0.24 });
  r([[752, 602], [818, 606], [898, 572]], 10, [202, 220, 240], [82, 82, 62], [29, 31, 27], [-0.08, 0, 0.1], [[c.rust, 0], [c.apr, 0.5], [c.bone, 1]], { ribA: 0.25 });
  r([[790, 576], [840, 576], [914, 550]], 10, [204, 220, 244], [80, 76, 52], [26, 28, 24], [-0.1, 0, 0.1], [[c.rust, -0.4], [c.apr, 0.3], [c.bone, 0.9]], { ribA: 0.25 });
  // neck and head
  s += shape([[866, 520], [902, 486], [950, 470], [990, 482], [1006, 506], [996, 538], [962, 556], [930, 580], [890, 590], [850, 576]], c.apr);
  r([[828, 556], [872, 556], [930, 552]], 9, [204, 218, 244], [80, 74, 48], [24, 25, 21], [-0.12, 0, 0.1], [[c.apr, -0.1], [c.bone, 0.8]], { ribA: 0.35, rib: c.rust });
  r([[848, 530], [892, 534], [952, 548]], 9, [198, 212, 240], [78, 70, 38], [22, 23, 18], [-0.14, 0, 0.1], [[c.apr, -0.3], [c.bone, 0.7]], { ribA: 0.35, rib: c.rust });
  r([[874, 506], [908, 514], [962, 544]], 8, [190, 204, 232], [74, 64, 30], [20, 21, 15], [-0.16, 0, 0.1], [[c.apr, -0.4], [c.bone, 0.6]], { ribA: 0.35, rib: c.rust });
  r([[908, 496], [922, 486]], 2, [168, 156], [72, 92], [19, 22], [-0.14, -0.18], [[c.umber, 0], [c.rust, 0.4], [c.bone, 1]], { ribA: 0.4 });
  s += shape([[896, 502], [926, 482], [962, 474], [992, 482], [1006, 500], [1002, 528], [980, 544], [948, 542], [916, 526]], c.bone);
  // beak
  s += `<path d="M978 546C992 548 1012 549 1030 554C1040 557 1042 562 1036 566C1020 570 996 566 982 556Z" fill="${c.umber}"/>`;
  s += `<path d="M986 484C1008 482 1036 490 1056 510C1070 525 1075 546 1070 570C1063 558 1052 551 1036 549C1014 547 994 552 974 547C984 530 990 504 986 484Z" fill="url(#gbk)"/><path d="M986 484C998 483 1010 485 1020 489C1008 502 1006 522 1012 547C998 548 986 550 974 547C988 530 992 504 986 484Z" fill="${c.apr}"/><path d="M1001 507l12 4" stroke="${c.ink}" stroke-width="4" stroke-linecap="round"/><path d="M1026 496C1044 503 1058 517 1064 536" stroke="${c.rim}" stroke-width="2.500" fill="none" stroke-linecap="round" opacity=".75"/>`;
  // eye under a straight brow
  s += `<path d="M918 512C936 516 950 524 972 526C962 532 942 530 918 512Z" fill="${c.rust}" opacity=".8"/><circle cx="966" cy="513" r="10" fill="${c.umber}"/><circle cx="966" cy="513" r="7.6" fill="${c.apr}"/><circle cx="968" cy="513" r="4.4" fill="${c.ink}"/><circle cx="970.500" cy="511" r="1.5" fill="#fff"/><path d="M936 496C956 494 976 500 992 510C976 508 956 506 936 496Z" fill="${c.umber}"/>`;
  // near wing: secondaries, primaries, three rows of coverts, the arm
  r([W, E, S], 12, [166, 178, 198], [338, 292, 176], [58, 56, 46], [0.04, 0.02, 0], barred, {});
  r([[W[0] - 8, W[1] + 12], W, [W[0] + 14, W[1] + 2]], 10, [164, 130, 84], [352, 384, 276], [58, 58, 38], [0.08, 0.12, 0.2], barred, {});
  r([[W[0] + 8, W[1] + 4], W, E, S], 16, [104, 146, 170, 190], [168, 192, 178, 128], [46, 50, 48, 42], [0.1, 0.06, 0.02, 0], [[c.umber, 0], [c.rust, 0.5], [c.apr, 0.9], [c.bone, 1.02]], {});
  r([[W[0] + 10, W[1] + 4], W, E, S], 18, [98, 142, 168, 190], [106, 122, 116, 94], [36, 38, 38, 36], [0.1, 0.06, 0.02, 0], [[c.umber, 0], [c.rust, 0.4], [c.apr, 1]], {});
  r([[W[0] + 12, W[1] + 4], [W[0] + 2, W[1] + 4], E, [S[0] + 6, S[1]]], 20, [92, 138, 166, 190], [62, 70, 72, 66], [28, 30, 30, 30], [0.1, 0.06, 0.02, 0], [[c.rust, 0], [c.apr, 0.5], [c.bone, 1]], {});
  r([[W[0] + 14, W[1] + 4], [W[0] + 6, W[1] + 10], [E[0] + 12, E[1]], [S[0] + 18, S[1] - 4]], 22, [84, 130, 164, 192], [30, 38, 42, 44], [20, 22, 23, 24], [0.1, 0.06, 0.02, 0], [[c.rust, 0], [c.bone, 1]], { ribA: 0.2 });
  r([[W[0] + 16, W[1] + 2], [W[0] + 6, W[1] + 30], [E[0] + 22, E[1]], [S[0] + 28, S[1] - 6]], 22, [96, 134, 162, 188], [30, 34, 36, 38], [17, 19, 20, 21], [0.1, 0.06, 0.02, 0], [[c.umber, 0], [c.rust, 0.5], [c.apr, 1]], { ribA: 0.2 });
  s += `<path d="M762 346C754 380 738 420 726 452C720 470 720 482 728 496C744 524 768 548 790 574C784 590 764 596 752 590C732 560 708 524 700 492C698 468 716 430 730 396C738 374 746 354 762 346Z" fill="${c.rust}"/><path d="M762 346C754 380 738 420 726 452C720 470 720 482 728 496C744 524 768 548 790 574" stroke="${c.rim}" stroke-width="4" fill="none" stroke-linecap="round" opacity=".85"/>`;
  return `<svg viewBox="0 0 1200 960" xmlns="http://www.w3.org/2000/svg" aria-hidden="true"><g transform="rotate(-9 640 560)">${s}</g></svg>`;
}
// A bird's foot: tarsus along `leg`, three toes forward, one back, each ending in a hook.
function talon(x, y, a, k, fill, claw, line, leg, hi) {
  let s = line(leg, fill, 17 * k) + (hi ? line(leg.map(p => [p[0] - 1, p[1] - 5]), hi, 3 * k, 'opacity=".6"') : '');
  for (const [d, l, h] of [[-26, 54, 1], [2, 62, 1], [30, 52, 1], [196, 36, -1]]) {
    const r = (a + d) * Math.PI / 180, ux = Math.cos(r), uy = Math.sin(r), px = -uy * h, py = ux * h, q = (t, o) => [x + (ux * l * t + px * o * l) * k, y + (uy * l * t + py * o * l) * k];
    s += line([q(0, 0), q(0.35, -0.1), q(0.72, 0)], fill, 10 * k) + `<path d="M${q(0.68, -0.11).map(P)}Q${q(1.12, -0.12).map(P)} ${q(1.16, 0.38).map(P)}Q${q(0.98, 0.1).map(P)} ${q(0.66, 0.1).map(P)}Z" fill="${claw}"/>`;
  }
  return s;
}
/* ---------- tier emblems: one lens on the axis, one more pair of blades per tier ---------- */
const TIERS = ['unranked', 'bronze', 'silver', 'gold', 'platinum'];
const METAL = {
  unranked: { d: '#5d6a66', m: '#9aa8a1', l: '#dfe6dd', sky: ['#7d8b86', '#b9c4bb', '#8b9892'] },
  bronze: { d: '#5a2c14', m: '#c0713d', l: '#f8cfa4', sky: ['#7b4527', '#c88453', '#f0c194'] },
  silver: { d: '#46524f', m: '#aebbb5', l: '#fbfdf6', sky: ['#3d4c4b', '#7f918b', '#dfe5d8'] },
  gold: { d: '#6d3d0a', m: '#e0a036', l: '#fff0b8', sky: ['#3a4a3c', '#c9772d', '#ffd486'] },
  platinum: { d: '#06282b', m: '#7cc4bb', l: '#f5fffb', sky: ['#020607', '#0b3a3e', '#7fd0c4'] }
};
let eid = 0;
function emblem(tier, size = 32, live = false) {
  const n = TIERS.indexOf(tier), m = METAL[tier], k = 'em' + eid++, small = size < 25, mid = size < 48;
  const lens = i => { const t = 5 + i * 1.25, b = 115 - i * 1.25, w = 31 - i; return `M60 ${t}C${60 + w * 0.62} ${t + 17} ${60 + w} ${t + 34} ${60 + w} 60C${60 + w} ${b - 34} ${60 + w * 0.62} ${b - 17} 60 ${b}C${60 - w * 0.62} ${b - 17} ${60 - w} ${b - 34} ${60 - w} 60C${60 - w} ${t + 34} ${60 - w * 0.62} ${t + 17} 60 ${t}Z`; };
  const lg = (id, st, x1 = 0, y1 = 0, x2 = 1, y2 = 1) => `<linearGradient id="${k}${id}" x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}">${st.map((c, i) => `<stop offset="${i / (st.length - 1)}" stop-color="${c}"/>`).join('')}</linearGradient>`;
  let defs = lg('r', [m.l, m.m, m.d, m.m, m.l], 0.1, 0, 0.9, 1) + lg('s', m.sky, 0, 0, 0, 1) + lg('w', [m.d, m.m, m.l], 0, 0.9, 1, 0.1) + `<clipPath id="${k}c"><path d="${lens(small ? 8 : 6)}"/></clipPath>`;
  // blades, lowest pair first; the higher ones stand steeper
  let wing = '';
  const B = [[18, 95, 8, 41, 13], [24, 84, 25, 47, 14], [28, 71, 43, 51, 14.5], [29, 56, 60, 52, 14]];
  for (let i = 0; i < n; i++) {
    const [dx, y, a, l, w] = B[i], b = blade(60 + dx - 8, y, a, l + 8, small ? w * 1.25 : w, -0.2, 0.58);
    wing += `<g${live && n === 4 ? ` class="em-blade" style="animation-delay:${i * 0.16}s"` : ''}><path d="${b.wide}" fill="url(#${k}w)" stroke="${m.d}" stroke-width="${small ? 3 : 1.4}" stroke-linejoin="round"/><path d="${b.lead}" fill="${m.l}" opacity="${small ? 0.35 : 0.75}"/>${mid ? '' : `<path d="${b.rib}" fill="none" stroke="${m.d}" stroke-width=".8" opacity=".6"/>`}</g>`;
  }
  wing = wing && `<g>${wing}</g><g transform="matrix(-1 0 0 1 120 0)">${wing}</g>`;
  // the view through the lens: the same mountain, standing higher every time
  let v = `<rect width="120" height="120" fill="url(#${k}s)"/>`;
  const top = [0, 74, 56, 42, 30][n];
  if (n === 0) v += small ? '' : `<g fill="#f3f6ee"><path d="M20 58C40 48 52 60 66 54S92 50 100 56V66C84 62 74 70 58 66S34 70 20 68Z" opacity=".5"/><path d="M20 78C38 70 54 82 70 76S96 74 100 78V90C84 84 70 92 54 88S30 92 20 90Z" opacity=".65"/></g>`;
  else {
    if (n === 3) v += `<circle cx="70" cy="50" r="${small ? 0 : 13}" fill="#fff3c4"/>${mid ? '' : [...Array(9)].map((_, i) => { const a = (-168 + i * 21) * Math.PI / 180; return `<path d="M${P(70 + Math.cos(a) * 17)} ${P(50 + Math.sin(a) * 17)}L${P(70 + Math.cos(a) * 30)} ${P(50 + Math.sin(a) * 30)}" stroke="#fff3c4" stroke-width="1.300" opacity=".8"/>`; }).join('')}`;
    if (n === 4 && !mid) v += `<g fill="#fff"><circle cx="46" cy="40" r="1"/><circle cx="76" cy="46" r="1.200"/><circle cx="50" cy="26" r=".8"/><circle cx="70" cy="30" r=".7"/><circle cx="42" cy="54" r=".7"/><circle cx="80" cy="60" r=".9"/></g><path d="M24 80C40 66 80 66 96 80" fill="none" stroke="#c9fff4" stroke-width="1.200" opacity=".9"/>`;
    v += `<path d="M${58} ${top}L${58 + (112 - top) * 0.62} 112H${58 - (112 - top) * 0.7}Z" fill="${m.d}"/><path d="M58 ${top}L${58 + (112 - top) * 0.62} 112H${64}L${54} ${top + (112 - top) * 0.62}L${61} ${top + (112 - top) * 0.36}Z" fill="${m.l}"/>`;
    if (!mid) v += `<path d="M58 ${top}L61 ${top + (112 - top) * 0.36}L54 ${top + (112 - top) * 0.62}L64 112H52L46 ${top + (112 - top) * 0.6}L55 ${top + (112 - top) * 0.3}Z" fill="${m.m}"/>`;
    if (n === 1 && !mid) v += `<path d="M20 90C40 82 56 94 74 88S100 86 104 90V104H20Z" fill="#f8d9b6" opacity=".6"/><path d="M20 62C40 57 60 66 80 60S100 60 104 62V67C86 65 72 71 56 68S34 69 20 68Z" fill="#f8d9b6" opacity=".45"/>`;
    if (n === 2 && !mid) v += `<path d="M20 86C34 76 44 88 58 82S84 80 104 86V112H20Z" fill="#f4f7ef" opacity=".85"/><path d="M20 98C40 90 56 100 76 94S100 94 104 98V116H20Z" fill="#9fb0a9" opacity=".7"/>`;
    if (n === 3 && !mid) v += `<path d="M20 96C38 88 56 98 74 92S98 92 104 96V116H20Z" fill="#ffe2a6" opacity=".75"/>`;
    if (n === 4 && !mid) v += `<path d="M20 100C38 93 56 102 74 97S98 96 104 100V116H20Z" fill="#a8e6da" opacity=".55"/>`;
  }
  let rim = `<path d="${lens(0)}${lens(small ? 9 : 6)}" fill-rule="evenodd" fill="url(#${k}r)" stroke="${m.d}" stroke-width="${small ? 2.5 : 1.2}"/>`;
  if (!mid) {
    rim += `<path d="${lens(6)}" fill="none" stroke="${m.d}" stroke-width="1"/><path d="${lens(3)}" fill="none" stroke="${m.d}" stroke-width=".7" opacity=".55" ${n ? '' : 'stroke-dasharray="3 3"'}/>`;
    for (let i = 0; i < n; i++) rim += `<path d="M${60 - 30.5} ${60 + (i - (n - 1) / 2) * 6}h6.500M${60 + 24} ${60 + (i - (n - 1) / 2) * 6}h6.500" stroke="${m.d}" stroke-width="1.600"/>`;
  }
  // the cover: one crescent of light on curved glass
  const gl = small ? '' : `<path d="M40 46C42 32 50 20 58 12C52 30 48 50 50 78C42 70 38 58 40 46Z" fill="#fff" opacity="${n === 4 ? 0.2 : 0.26}"/>`;
  if (n === 4) rim += `<g${live ? ' class="em-star"' : ''}><path d="M60 -9L63.500 3.500L76 7L63.500 10.500L60 23L56.500 10.500L44 7L56.500 3.500Z" fill="${m.l}" stroke="${m.d}" stroke-width="${small ? 2.5 : 1.2}" stroke-linejoin="round"/></g>`;
  const sweep = live && n === 4 ? `<g clip-path="url(#${k}c)"><path class="em-sweep" d="M-30 -10H-10L-40 130H-60Z" fill="#fff" opacity=".5"/></g>` : '';
  return `<svg class="emblem" width="${size}" height="${size}" viewBox="-2 -10 124 130" aria-hidden="true"><defs>${defs}</defs>${wing}<g clip-path="url(#${k}c)">${v}</g>${gl}${sweep}${rim}</svg>`;
}
/* ---------- marks: a seat is a window; somebody home, or not ---------- */
const WIN = 'M1 25V9.500C1 5.200 4.300 2 9 .8C13.700 2 17 5.200 17 9.500V25Z';
const SEAT = { free: 'free seat', taken: 'taken', closed: 'taken, name withheld', bot: 'taken by a bot', mine: 'kept for you' };
function seat(state, size = 24) {
  const inside = {
    free: '',
    taken: '<path d="M4 25C4 19.500 6 17.200 9 17.200S14 19.500 14 25Z" class="s-in"/><circle cx="9" cy="12.600" r="3.300" class="s-in"/>',
    closed: '<path d="M2 10.200H16M2 13.700H16M2 17.200H16M2 20.700H16" class="s-bl"/>',
    bot: '<path d="M3.500 14.500H7.200M10.800 14.500H14.500" class="s-bl s-w"/><circle cx="9" cy="14.500" r="1.900" class="s-in"/><path d="M5.200 20.500H12.800" class="s-bl"/>',
    mine: '<path d="M9 9.500V19.500M4 14.500H14" class="s-bl s-w"/>'
  }[state];
  return `<svg class="seat s-${state}" width="${P(size * 18 / 26)}" height="${size}" viewBox="0 0 18 26" role="img" aria-label="${SEAT[state]}"><path d="${WIN}" class="s-fr"/>${inside}</svg>`;
}
// a bot flies on instruments: the artificial horizon, held level
const botMark = (z = 17) => `<svg class="bot" width="${z}" height="${z}" viewBox="0 0 20 20" role="img" aria-label="bot"><circle cx="10" cy="10" r="8.600" fill="none" stroke="currentColor" stroke-width="1.500"/><path d="M3.800 10H7.200L8.400 12H11.600L12.800 10H16.200" fill="none" stroke="currentColor" stroke-width="1.700" stroke-linejoin="round" stroke-linecap="round"/><path d="M10 3.600V5.600M6.400 4.700L7.200 6.200M13.600 4.700L12.800 6.200" stroke="currentColor" stroke-width="1.200" stroke-linecap="round"/></svg>`;
// a windsock: full while the quirk is on, limp when it is off
const sock = on => `<svg class="sock" width="54" height="44" viewBox="0 0 54 44" aria-hidden="true"><path d="M8 3V42" stroke="currentColor" stroke-width="2.500" stroke-linecap="round"/>${on
  ? '<path d="M10 6L50 11C51 13 51 15 50 17L10 21C12 16 12 11 10 6Z" fill="var(--sock)"/><path d="M20 7.300C22 12 22 16 20 20L28 19.200C30 15 30 12 28 8.300ZM36 9.300C38 12.500 38 15.500 36 18.400L43 17.700C44.500 15 44.500 13 43 10.200Z" fill="#fff" opacity=".85"/>'
  : '<path d="M10 6C17 7 20 13 20 20L22 40C20 42 15 42 13 40L12 22C12 19 11 18 10 18Z" fill="var(--sock)"/><path d="M12 22L20.200 21L20.900 28L12.400 28.500ZM12.700 34.500L21.500 34L22 39L13 39.500Z" fill="#fff" opacity=".85"/>'}</svg>`;
const formText = { W: 'won', L: 'lost', D: 'drew' };
// five results as steps above, on or below the line; newest right
const formMark = f => `<svg class="form" width="62" height="22" viewBox="0 0 62 22" role="img" aria-label="Last five, newest last: ${f.map(r => formText[r]).join(', ')}"><path d="M0 11H62" class="f-l"/>${f.map((r, i) => { const x = 4 + i * 12; return r === 'W' ? `<path d="M${x} 9.500V2H${x + 6}V9.500Z" class="f-w"/>` : r === 'L' ? `<path d="M${x + 0.7} 12.500V19.300H${x + 5.300}V12.500" class="f-o"/>` : `<path d="M${x} 11H${x + 6}" class="f-d"/>`; }).join('')}</svg>`;
/* ---------- the air: one atmosphere from 0 to 2200, every view is a slice of it ---------- */
// Altitude, colour. Two worlds: night and day. Neighbouring stops 5 apart are inversions: the sharp tops of haze layers.
const AIR = {
  dark: [[0, '#120c09'], [60, '#1b120d'], [120, '#2a1a11'], [200, '#0b0807'], [330, '#1a110c'], [352, '#e59b59'], [368, '#c77c47'], [394, '#8a6244'], [428, '#515a4c'], [474, '#24443f'], [530, '#0f2b2d'], [600, '#1c2421'], [700, '#14302f'], [800, '#0d2629'], [900, '#071719'], [955, '#1a120e'],
    [1000, '#1a110c'], [1090, '#331e14'], [1170, '#54301d'], [1197, '#76482c'], [1202, '#1d2725'], [1330, '#303d39'], [1430, '#424d46'], [1497, '#545f57'], [1502, '#3b1e11'], [1590, '#623219'], [1690, '#794522'], [1770, '#835028'], [1797, '#96683a'], [1802, '#123335'], [1890, '#0e2b2d'], [1980, '#0a1f21'], [2040, '#06181a'], [2100, '#020607'], [2200, '#010203']],
  light: [[0, '#dccbb0'], [120, '#eadcc4'], [200, '#f3ead8'], [330, '#efe3cb'], [352, '#ffe3b5'], [372, '#fbdcae'], [400, '#efdfc0'], [432, '#d7dcc6'], [474, '#b4cdc1'], [530, '#8fb8b2'], [600, '#f3dcb8'], [660, '#f5ead6'], [760, '#e3e8da'], [840, '#b9d3c9'], [900, '#8fbcb6'], [955, '#e6cfae'],
    [1000, '#dca776'], [1090, '#e9c193'], [1197, '#fae7cd'], [1202, '#bccbc2'], [1330, '#d3ddd3'], [1430, '#e6ebe1'], [1497, '#fdfdf8'], [1502, '#eeb574'], [1590, '#f3cb93'], [1690, '#f8dfb4'], [1797, '#fdf4dd'], [1802, '#1e5d5f'], [1890, '#175256'], [1980, '#0e4145'], [2040, '#0a3438'], [2100, '#052226'], [2200, '#02161a']]
};
const hexLin = h => [1, 3, 5].map(i => { const c = parseInt(h.slice(i, i + 2), 16) / 255; return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; });
const linLab = ([r, g, b]) => { const l = Math.cbrt(0.41222 * r + 0.53633 * g + 0.05145 * b), m = Math.cbrt(0.2119 * r + 0.6807 * g + 0.1074 * b), s = Math.cbrt(0.0883 * r + 0.28172 * g + 0.62998 * b); return [0.21045 * l + 0.79362 * m - 0.00407 * s, 1.978 * l - 2.42859 * m + 0.45059 * s, 0.0259 * l + 0.78277 * m - 0.80868 * s]; };
const labLin = ([L, a, b]) => { const l = (L + 0.39634 * a + 0.2158 * b) ** 3, m = (L - 0.10556 * a - 0.06385 * b) ** 3, s = (L - 0.08948 * a - 1.29149 * b) ** 3; return [4.07674 * l - 3.30771 * m + 0.23097 * s, -1.26844 * l + 2.60976 * m - 0.34132 * s, -0.0042 * l - 0.70342 * m + 1.70761 * s]; };
const AIRLAB = Object.fromEntries(Object.entries(AIR).map(([k, v]) => [k, v.map(([h, c]) => [h, linLab(hexLin(c))])]));
function airAt(world, h) { // linear RGB at altitude h
  const s = AIRLAB[world]; let i = 0; while (i < s.length - 2 && s[i + 1][0] < h) i++;
  const f = Math.max(0, Math.min(1, (h - s[i][0]) / (s[i + 1][0] - s[i][0])));
  return labLin(s[i][1].map((v, k) => mix(v, s[i + 1][1][k], f))).map(v => Math.max(0, v));
}
const lum = c => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];

const NOISE = `
float hs(ivec2 p){uint h=uint(p.x)*374761393u+uint(p.y)*668265263u;h=(h^(h>>13))*1274126177u;return float((h^(h>>16))&0xffffu)/65535.;}
float vn(vec2 p){ivec2 i=ivec2(floor(p));vec2 f=fract(p);f=f*f*f*(f*(f*6.-15.)+10.);return mix(mix(hs(i),hs(i+ivec2(1,0)),f.x),mix(hs(i+ivec2(0,1)),hs(i+ivec2(1,1)),f.x),f.y);}
float fbm(vec2 p,int o){float a=.5,s=0.,n=0.;for(int i=0;i<o;i++){s+=a*vn(p);n+=a;p=mat2(1.62,1.18,-1.18,1.62)*p+17.3;a*=.5;}return s/n;}
float fbx(vec2 p,int o){float a=.5,s=0.,n=0.;for(int i=0;i<o;i++){s+=a*vn(p);n+=a;p=p*vec2(2.03,1.9)+vec2(31.7,11.1);a*=.52;}return s/n;}
vec3 enc(vec3 c){c=max(c,0.);return mix(12.92*c,1.055*pow(c,vec3(1./2.4))-.055,step(.0031308,c));}`;
const SKY = `#version 300 es
precision highp float;precision highp int;precision highp sampler2D;
uniform sampler2D uAir;uniform vec2 uRes,uSize;uniform float uY0,uPx,uDay,uT,uSeed;uniform vec2 uK[8];uniform int uN;
uniform vec4 uGlow;uniform vec3 uGlowC;uniform vec3 uLimb;uniform vec2 uCalm;uniform float uCloud;out vec4 o;${NOISE}
vec3 air(float h){float x=clamp(h,0.,2199.)/2200.*2047.;int i=int(x);float f=fract(x);vec3 a=mix(texelFetch(uAir,ivec2(i,0),0).rgb,texelFetch(uAir,ivec2(i+1,0),0).rgb,f),b=mix(texelFetch(uAir,ivec2(i,1),0).rgb,texelFetch(uAir,ivec2(i+1,1),0).rgb,f);return mix(a,b,uDay);}
float alt(float y){for(int i=0;i<uN-1;i++)if(y<=uK[i+1].x||i==uN-2){float f=(y-uK[i].x)/(uK[i+1].x-uK[i].x);return mix(uK[i].y,uK[i+1].y,f);}return uK[0].y;}
float bump(float x,float a,float b,float s){return smoothstep(a-s,a+s,x)*(1.-smoothstep(b-s,b+s,x));}
void main(){
 vec2 p=vec2(gl_FragCoord.x*uPx,uY0+(uRes.y-gl_FragCoord.y)*uPx);float W=uSize.x;
 vec2 q=vec2(p.x+uT,p.y+uSeed);
 float w=fbx(vec2(q.x/460.,q.y/70.),5)-.5,w2=fbx(vec2(q.x/900.+4.,q.y/26.),4)-.5;
 float calm=1.-.66*bump(p.x,uCalm.x,uCalm.y,150.);
 float w3=fbm(vec2(q.x/150.+w*2.,q.y/46.),5)-.5;
 float py=p.y+(w*54.+w2*8.+w3*20.)*mix(.55,1.,calm),h=alt(py),hh=alt(p.y);
 vec3 c=air(h);
 
 // banks: thick in the silver, haze over the ground, thin ice in the gold
 float bank=fbx(vec2(q.x/520.+w*1.4,q.y/120.),6),thin=fbx(vec2(q.x/1300.+w*.8,q.y/34.),5);
 float silver=bump(hh,1205.,1490.,30.),bronze=bump(hh,1000.,1190.,40.),gold=bump(hh,1510.,1790.,40.),low=bump(hh,372.,520.,34.),morn=bump(hh,600.,900.,50.),floorfog=1.-smoothstep(985.,1012.,hh);floorfog*=smoothstep(940.,956.,hh);float shop=1.-smoothstep(110.,190.,hh);
 float d=silver*smoothstep(.36,.80,bank)*1.15+bronze*smoothstep(.4,.85,bank)*.7+floorfog*smoothstep(.3,.75,bank)*1.1+shop*smoothstep(.42,.85,bank)*.8+(gold*.75+low*.8+morn*.75)*smoothstep(.52,.86,thin);
 float edge=silver*smoothstep(.05,-.09,fbx(vec2(q.x/520.+w*1.4,(q.y-16.)/120.),6)-bank);
 vec3 lit=mix(mix(c*1.75+vec3(.02,.021,.018)+vec3(.022,.013,.007)*(floorfog+shop),c*1.6+vec3(.09,.035,.008),gold+low*.8),mix(vec3(1.),vec3(1.,.93,.8),gold+bronze),uDay);
 c=mix(c,lit,clamp(d*calm*uCloud*mix(.6,.5,uDay),0.,.85));
 c*=1.+(w*.35+w2*.12)*calm*mix(.55,.1,uDay);
 // the tops of the decks catch the light, and shreds of them hang above
 for(int i=0;i<3;i++){float t=i==0?1200.:i==1?1500.:1800.,ye=0.;float dh=(alt(py+1.)-h);if(dh>-.0001)break;ye=(t-h)/dh*-1.;
  if(abs(ye)<220.){float un=exp(-max(ye,0.)/(9.+30.*(w3+.5)))*step(0.,ye),ov=exp(-max(-ye,0.)/34.)*step(ye,0.)*smoothstep(.5,.8,fbx(vec2(q.x/300.,q.y/22.+float(i)*9.),4));
   vec3 k=i==1?vec3(1.,1.02,.92):vec3(1.,.72,.42);c+=(k*un*(i==1?.05:.10)+k*ov*.055)*(1.-uDay*.7)*mix(1.,.45,1.-calm);}}
 // one warm source
 vec2 g=(p-uGlow.xy)/uGlow.zw;float gl=exp(-dot(g,g)*1.6)*(1.+.35*w);c+=uGlowC*gl;
 // the limb: the edge of the air, seen from above it
 if(uLimb.y>0.){float dx=p.x-W*.44,y=p.y-uLimb.x-dx*dx/(2.*uLimb.z);
  vec3 s=mix(vec3(.0006,.0014,.0016),vec3(.0035,.028,.032),uDay);
  float side=exp(-pow(dx/(W*.62),2.)*1.3);
  c=mix(s,c,smoothstep(-6.,2.,y));
  c+=uLimb.y*(vec3(.75,.95,.8)*exp(-abs(y)/1.6)*.9+step(0.,y)*vec3(.05,.23,.2)*exp(-max(y,0.)/60.)*.75+step(0.,y)*vec3(.4,.5,.36)*exp(-max(y,0.)/11.)*.5+step(y,0.)*vec3(.06,.2,.18)*exp(min(y,0.)/9.)*.7)*side;}
 c+=(hs(ivec2(gl_FragCoord.xy)+ivec2(0,int(uY0)))-.5)*.0022*(1.+6.*lum0(c));
 o=vec4(enc(c),1.);}`.replace('void main(){', 'float lum0(vec3 c){return dot(c,vec3(.2126,.7152,.0722));}\nvoid main(){');

// The valley: ridges behind ridges, a lake, two shores. y is measured down from the top of the picture.
const LAND = `#version 300 es
precision highp float;precision highp int;
uniform vec2 uSize;uniform float uPx,uDay,uK,uFar,uNear,uHor;uniform vec3 uFarS,uNearS;out vec4 o;${NOISE}
float rid(float x,float s){float a=.5,v=0.,n=0.;for(int i=0;i<6;i++){v+=a*(1.-abs(2.*vn(vec2(x,s+float(i)*7.3))-1.));n+=a;x*=2.07;a*=.47;}return v/n;}
float shore(float x,vec3 s,float b){return b+(sin(x*s.x+s.y)*.6+sin(x*s.x*2.3+s.y*1.7)*.4)*s.z;}
// a conifer stand: is (x,y) inside one of the trees rooted on base(x)?
float fir(vec2 p,float base,float w,float s,float dens){float v=0.;for(int k=-1;k<=1;k++){float i=floor(p.x/w)+float(k);float r=hs(ivec2(int(i),int(s))),r2=hs(ivec2(int(i),int(s)+91));
  if(r2>dens*smoothstep(.3,.6,vn(vec2(i*w*.0045,s))))continue;float cx=(i+.5+(r-.5)*.7)*w,H=w*(1.5+2.1*r),t=(base-p.y)/H;if(t<-.2||t>1.)continue;
  float hw=w*(.05+.46*(1.-t)*(.62+.38*fract(-t*(5.+4.*r)+.2)));v=max(v,smoothstep(1.,-.4,(abs(p.x-cx)-hw)*uK));}return v;}
void main(){
 vec2 p=vec2(gl_FragCoord.x*uPx,uSize.y-gl_FragCoord.y*uPx);float k=uK,x=p.x/k,y=p.y;float aa=1.1;
 vec4 c=vec4(0.);float sun=uSize.x*.40;
 float near=exp(-pow((p.x-sun)/(uSize.x*.34),2.));
 vec3 glow=mix(vec3(.92,.37,.11),vec3(1.,.80,.50),uDay),haze=mix(mix(vec3(.085,.088,.066),vec3(.36,.17,.075),near*.85),mix(vec3(.72,.79,.70),vec3(.97,.86,.66),near),uDay),ink=mix(vec3(.004,.0085,.0088),vec3(.045,.13,.125),uDay),mid=mix(vec3(.020,.038,.036),vec3(.25,.42,.38),uDay);
 for(int i=0;i<4;i++){float f=float(i);
  float base=uHor+k*(22.+f*30.),amp=k*(205.-f*44.),fr=.0020+f*.0011;
  float r=pow(rid(x*fr+f*5.7+2.13,f*13.+3.),1.75);
  float top=base-amp*(r-.22)*mix(.62,1.2,smoothstep(0.,1.,vn(vec2(x*.0016+f*3.,f+9.))));
  float a=smoothstep(-aa,aa,y-top);
  if(i>=2)a=max(a,fir(vec2(x,y/k),top/k+2.,i==2?5.:8.,f*7.+3.,1.4));
  if(a<=0.)continue;
  float dep=f/3.,dy=max(y-top,0.)/k;vec3 col=mix(mix(haze,mid,.38+.12*f),mix(mid,ink,.6),dep*dep);
  // faces: spurs fall away from the crest to both sides; the side to the sun is lit
  float sd=p.x<sun?1.:-1.,wob=(fbm(vec2(x*.03,dy*.05+f*9.),3)-.5)*22.;
  float u=rid((x+dy*1.15*sd+wob)*fr*3.6+f*2.3,f+31.),v=rid((x-dy*.95*sd+wob)*fr*3.6+f*4.1,f+57.);
  float face=smoothstep(-.06,.10,u-v)*(.7+.3*smoothstep(.3,.7,fbm(vec2(x*.05,dy*.09),4)));
  col*=mix(.80,1.,face);
  col=mix(col,mix(glow,vec3(1.,.95,.84),uDay*.6),face*mix(.20,.42,uDay)*(.25+.75*near)*(1.-dep*.62)*exp(-dy/62.));
  col+=glow*exp(-dy/1.8)*.30*(1.-dep*.8)*(.2+.8*near)*(1.-uDay*.6);
  float fog=smoothstep(6.,150.-f*24.,dy+(fbx(vec2(x*.006+f*3.,dy*.03),4)-.5)*46.)*(.90-.10*f);
  col=mix(col,mix(haze*1.12,glow,.22*near*(1.-dep)),clamp(fog,0.,.92));
  c=mix(c,vec4(col,1.),a);}
 // the lake: the sky again, colder, broken by small wind; the sun's road down the middle
 float fs=shore(x,uFarS,uFar/k)*k;
 if(y>fs-1.){float dy=(y-fs)/k,t=clamp((y-fs)/(uNear-fs+k*40.),0.,1.);
  float rip=fbx(vec2(x*.010,dy*.42),5),rp=fbx(vec2(x*.0034,dy*.13+9.),4);
  float road=exp(-pow((p.x-sun)/(uSize.x*(.11+.13*t)),2.))*(.45+.9*smoothstep(.38,.66,rip));
  vec3 w=mix(mix(vec3(.040,.066,.060),haze,.55*(1.-t)),mix(haze,vec3(.46,.65,.60),.25+.6*t),uDay);
  w=mix(w,glow,clamp(road*mix(.62,.55,uDay)+.16*near*(1.-t),0.,.9));
  w=mix(w,mid*.8,.8*exp(-dy/12.)*(.6+.7*rip));
  w*=.70+.60*mix(rip,rp,.5);c=mix(c,vec4(w,1.),smoothstep(-1.,1.,y-fs));}
 // far shore
 float fb=fs-k*(3.+4.*vn(vec2(x*.015,4.)));
 float fa=max(smoothstep(-aa,aa,y-fb),fir(vec2(x,y/k),fb/k+1.,9.,21.,1.7))*(1.-smoothstep(-1.,1.5,y-fs-k*1.5));
 c=mix(c,vec4(mix(ink*1.5,mid,.10+.3*near*(1.-uDay)),1.),fa);
 // near shore
 float ns=shore(x,uNearS,uNear/k)*k,nb=ns-k*(2.2*vn(vec2(x*.5,3.))+3.*vn(vec2(x*.06,8.)));
 float far2=fir(vec2(x,y/k),nb/k+3.,19.,41.,.95),near2=fir(vec2(x+7.,y/k),nb/k+9.,31.,44.,.62);
 float na=max(smoothstep(-aa,aa,y-nb),max(far2,near2));
 vec3 gr=ink*mix(.95,1.,uDay);gr+=glow*exp(-max(0.,y-ns)/(k*3.))*.05*near*(1.-uDay);
 gr=mix(gr,mix(vec3(.0105,.0072,.0055),vec3(.895,.815,.685),uDay),smoothstep(k*mix(30.,66.,uDay),uSize.y-ns-k*mix(30.,16.,uDay),y-ns+(fbx(vec2(x*.004,y*.02/k+5.),5)-.5)*k*mix(80.,50.,uDay)));
 c=mix(c,vec4(gr,1.),na);
 float fade=1.-smoothstep(uSize.y-k*60.,uSize.y-2.,y);
 c.rgb+=(hs(ivec2(gl_FragCoord.xy))-.5)*.0035*(1.+5.*c.g);
 o=vec4(enc(c.rgb),1.)*c.a*fade;}`;

// Loose shreds of cloud, drawn once and then only moved.
const SHRED = `#version 300 es
precision highp float;precision highp int;uniform vec2 uRes;uniform float uPx,uSeed;uniform vec3 uCol;uniform float uA;out vec4 o;${NOISE}
void main(){vec2 p=gl_FragCoord.xy*uPx,q=p/vec2(420.,64.)+uSeed;float w=fbx(q*.6+9.,4)-.5,n=fbx(q+vec2(w*1.6,w*.5),6);
 float v=gl_FragCoord.y/uRes.y,e=smoothstep(0.,.45,v)*(1.-smoothstep(.55,1.,v));float a=smoothstep(.44,.82,n)*e*uA;o=vec4(uCol*a,a);}`;

// Everybody's mist in one pass. It takes the thickest bank at a point, not the sum, so neighbours stay apart.
const MIST = `#version 300 es
precision highp float;precision highp int;uniform vec2 uRes;uniform float uPx,uAxis,uRight;uniform int uN,uH;uniform vec4 uP[32];uniform vec4 uC[32];uniform vec4 uHole[20];out vec4 o;${NOISE}
void main(){vec2 p=vec2(gl_FragCoord.x*uPx,(uRes.y-gl_FragCoord.y)*uPx);float w=fbm(p/vec2(70.,30.),4)-.5,f=fbx(p/vec2(130.,22.)+w*.8,5);
 float m=0.,sum=0.,ws=1e-6;vec3 c=vec3(0.);
 for(int i=0;i<uN;i++){vec4 q=uP[i];float dx=uAxis-p.x;bool loose=q.z<0.;float L=abs(q.z);if(loose)dx=(uC[i].w-p.x);float u=dx>0.||loose?abs(dx)/L:-dx/uRight;if(u>=1.)continue;
  float T=q.y*pow(1.-u*(loose?u:1.),loose?.5:1.12);float v=abs(p.y-q.x+w*q.y*.16)/max(T,1.);
  float d=smoothstep(1.03,.80,v)*.46+exp(-v*v*7.)*.54;d*=q.w*mix(1.,.30,smoothstep(0.,1.,u))*(loose?smoothstep(1.,.5,u)*smoothstep(1.1,.2,v):1.)*(.55+.9*f);
  sum+=d;m=max(m,d);float k=d*d*d;c+=uC[i].rgb*k;ws+=k;}
 c/=ws;
 float a=clamp(m+.10*(sum-m),0.,.9);
 // it parts around what is printed on it
 for(int i=0;i<uH;i++){vec4 h=uHole[i];vec2 q=max(abs(p-h.xy)-h.zw,0.);a*=1.-.92*exp(-dot(q,q)/320.);}
 o=vec4(c*a,a);}`;

// A curved cover: bends what lies behind it towards the rim, splits the light a little there.
const LENS = `#version 300 es
precision highp float;uniform sampler2D uSrc;uniform vec2 uRes;uniform float uIn,uDay;out vec4 o;
void main(){vec2 p=(gl_FragCoord.xy/uRes-.5)*2.;float r=length(p)*(1.+uIn);if(r>1.){o=vec4(0.);return;}
 float b=pow(r,5.)*.36;vec2 d=p*(1.-b-.05);vec3 c;for(int i=0;i<3;i++){float s=1.+(float(i)-1.)*.035*pow(r,3.);vec2 u=(d*s*.5+.5);c[i]=texture(uSrc,vec2(u.x,u.y))[i];}
 float f=pow(r,9.);c=mix(c,c*mix(vec3(.45,.6,.58),vec3(.72,.82,.78),uDay),.55+.2*r);c+=f*.10*vec3(.8,1.,.92)*(.6+.4*p.y);
 float a=smoothstep(1.,.992,r);o=vec4(c*a,a);}`;

const Air = (() => {
  const cv = document.createElement('canvas'), gl = cv.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: false, preserveDrawingBuffer: true });
  if (!gl) return null;
  const prog = fs => {
    const p = gl.createProgram();
    for (const [t, s] of [[gl.VERTEX_SHADER, '#version 300 es\nvoid main(){vec2 v=vec2(gl_VertexID==1?3.:-1.,gl_VertexID==2?3.:-1.);gl_Position=vec4(v,0.,1.);}'], [gl.FRAGMENT_SHADER, fs]]) {
      const h = gl.createShader(t); gl.shaderSource(h, s); gl.compileShader(h);
      if (!gl.getShaderParameter(h, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(h)); gl.attachShader(p, h);
    }
    gl.linkProgram(p); const u = {}; return { p, u: n => u[n] ?? (u[n] = gl.getUniformLocation(p, n)) };
  };
  const sky = prog(SKY), land = prog(LAND), lens = prog(LENS), shred = prog(SHRED), mist = prog(MIST);
  gl.bindVertexArray(gl.createVertexArray());
  const tex = gl.createTexture(), src = gl.createTexture(), data = new Float32Array(2048 * 2 * 4);
  ['dark', 'light'].forEach((w, r) => { for (let i = 0; i < 2048; i++) data.set([...airAt(w, i / 2047 * 2200), 1], (r * 2048 + i) * 4); });
  gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, 2048, 2, 0, gl.RGBA, gl.FLOAT, data);
  for (const p of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, p, gl.NEAREST);
  const size = (w, h) => { if (cv.width !== w || cv.height !== h) { cv.width = w; cv.height = h; } gl.viewport(0, 0, w, h); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT); };
  // o: width, knots [[y, altitude]…], day 0..1, glow, limb, calm column, cloud amount
  function drawSky(o, w, h, y0, px) {
    size(w, h); gl.useProgram(sky.p); const u = sky.u;
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, tex); gl.uniform1i(u('uAir'), 0);
    gl.uniform2f(u('uRes'), w, h); gl.uniform2f(u('uSize'), o.width, 1); gl.uniform1f(u('uY0'), y0); gl.uniform1f(u('uPx'), px);
    gl.uniform1f(u('uDay'), o.day); gl.uniform1f(u('uT'), o.t || 0); gl.uniform1f(u('uSeed'), o.seed || 0);
    const k = new Float32Array(16); o.knots.forEach((q, i) => k.set(q, i * 2)); gl.uniform2fv(u('uK'), k); gl.uniform1i(u('uN'), o.knots.length);
    gl.uniform4f(u('uGlow'), ...(o.glow || [0, -9999, 1, 1])); gl.uniform3f(u('uGlowC'), ...(o.glowC || [0, 0, 0]));
    gl.uniform3f(u('uLimb'), ...(o.limb || [0, 0, 1])); gl.uniform2f(u('uCalm'), ...(o.calm || [-999, -998])); gl.uniform1f(u('uCloud'), o.cloud ?? 1);
    gl.drawArrays(gl.TRIANGLES, 0, 3); return cv;
  }
  function drawLand(o, w, h, px) {
    size(w, h); gl.useProgram(land.p); const u = land.u;
    gl.uniform2f(u('uSize'), o.width, o.height); gl.uniform1f(u('uPx'), px); gl.uniform1f(u('uDay'), o.day); gl.uniform1f(u('uK'), o.k);
    gl.uniform1f(u('uHor'), o.hor); gl.uniform1f(u('uFar'), o.far); gl.uniform1f(u('uNear'), o.near); gl.uniform3f(u('uFarS'), ...o.farS); gl.uniform3f(u('uNearS'), ...o.nearS);
    gl.drawArrays(gl.TRIANGLES, 0, 3); return cv;
  }
  function drawLens(source, w, h, inset, day) {
    size(w, h); gl.useProgram(lens.p); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, src);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, source); gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    for (const [p, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, p, v);
    gl.uniform1i(lens.u('uSrc'), 0); gl.uniform2f(lens.u('uRes'), w, h); gl.uniform1f(lens.u('uIn'), inset); gl.uniform1f(lens.u('uDay'), day);
    gl.drawArrays(gl.TRIANGLES, 0, 3); return cv;
  }
  function drawShred(w, h, px, seed, col, a) {
    size(w, h); gl.useProgram(shred.p); const u = shred.u; gl.uniform2f(u('uRes'), w, h); gl.uniform1f(u('uPx'), px); gl.uniform1f(u('uSeed'), seed); gl.uniform3f(u('uCol'), ...col); gl.uniform1f(u('uA'), a);
    gl.drawArrays(gl.TRIANGLES, 0, 3); return cv;
  }
  function drawMist(w, h, px, axis, right, list, holes) { // [y, half height, length (negative: loose), strength, r, g, b, x]
    size(w, h); gl.useProgram(mist.p); const u = mist.u; gl.uniform2f(u('uRes'), w, h); gl.uniform1f(u('uPx'), px); gl.uniform1f(u('uAxis'), axis); gl.uniform1f(u('uRight'), right); gl.uniform1i(u('uN'), list.length);
    gl.uniform4fv(u('uP'), new Float32Array(list.flatMap(l => l.slice(0, 4)))); gl.uniform4fv(u('uC'), new Float32Array(list.flatMap(l => l.slice(4)))); gl.uniform1i(u('uH'), holes.length); if (holes.length) gl.uniform4fv(u('uHole'), new Float32Array(holes.flat()));
    gl.drawArrays(gl.TRIANGLES, 0, 3); return cv;
  }
  return { drawMist, drawShred, drawSky, drawLand, drawLens };
})();
const shoreAt = (x, k, s, b) => b + (Math.sin(x / k * s[0] + s[1]) * 0.6 + Math.sin(x / k * s[0] * 2.3 + s[1] * 1.7) * 0.4) * s[2] * k;
/* ---------- the lobby: the valley at dusk, tables as lit windows ---------- */
const span = m => m < 60 ? `${m} min` : `${Math.floor(m / 60)} h ${m % 60} min`;
const canJoin = t => t.state === 'waiting' && t.seats.some(s => !s.taken);
const isBot = n => D.ladder.some(p => p.name === n && p.bot);
const seatState = (s, t) => !s.taken ? 'free' : t.kind === 'ranked' && t.state === 'starting' ? 'closed' : s.name && isBot(s.name) ? 'bot' : 'taken';
const teamsOf = t => t.teams.map((_, i) => t.seats.filter(s => s.team === i));
const seatsRow = (t, z) => teamsOf(t).map(g => `<span class="team">${g.map(s => seat(seatState(s, t), z)).join('')}</span>`).join('');
const list = a => a.length < 2 ? a.join('') : a.slice(0, -1).join(', ') + ' and ' + a[a.length - 1];
const freeSeats = n => n === 1 ? 'a free seat' : `${word(n)} free seats`;
function who(t) {
  if (t.kind === 'ranked' && t.state === 'starting') return 'Player against Player. Names when it starts.';
  const names = g => { const n = g.filter(s => s.taken).map(s => s.name ? esc(s.name) : 'an unnamed player'), f = g.filter(s => !s.taken).length; return list([...n, ...(f ? [freeSeats(f)] : [])]); };
  const T = teamsOf(t);
  if (T.length > 2 && t.teams.every(n => n === 1)) { const k = t.seats.filter(s => s.taken && s.name).map(s => esc(s.name)), u = t.seats.filter(s => s.taken && !s.name).length, f = t.seats.filter(s => !s.taken).length; return list([...k, ...(u ? [u === 1 ? 'an unnamed player' : `${word(u)} unnamed players`] : []), ...(f ? [freeSeats(f)] : [])]); }
  return T.map(names).join(T.length === 2 ? ' against ' : '; ');
}
const ACT = { waiting: 'Join', running: 'Watch', starting: 'Watch', paused: 'Details' };
const stateText = t => ({ waiting: `Open for ${span(t.minutes)}`, running: `${span(t.minutes)}, ${t.spectators} watching`, starting: `Starts in <b data-count>${t.countdown_s} s</b>`, paused: `Paused after ${span(t.minutes)}` })[t.state];

// where each house stands: share of the width, near or far shore
const SITES = { 415: [0.085, 1], 414: [0.285, 1], 413: [0.485, 1], 411: [0.685, 1], 408: [0.875, 1], 410: [0.045, 0], 417: [0.185, 0], 412: [0.335, 0], 418: [0.445, 0], 416: [0.565, 0], 407: [0.705, 0], 409: [0.835, 0] };
const SHORES = { farS: [0.006, 1, 5], nearS: [0.0042, 2.2, 26] };
function valleyGeo(W) {
  if (W >= 1000) { const k = Math.min(1.3, Math.max(0.86, W / 1440)); return { k, hor: 208 * k, far: 366 * k, near: 456 * k, h: 456 * k + 200 }; }
  const k = W < 600 ? 0.64 : 0.8; return { k, hor: 150 * k, far: 292 * k, near: 376 * k, h: 376 * k + 120 };
}
function house(t, x, base, near, k, day) {
  const n = t.seats.length, ranked = t.kind === 'ranked', w = (near ? 11 : 6.6) * k * (k < 0.8 ? 1.15 : 1), h = w * 1.45, gap = w * 0.62;
  const cols = n > 4 ? n / 2 : n, rows = n > 4 ? 2 : 1, iw = cols * w + (cols - 1) * gap, bw = iw + w * (ranked ? 1.5 : 1.9), bh = rows * h + (rows - 1) * gap * 0.8 + h * (ranked ? 1.7 : 0.8);
  const top = base - bh, roof = ranked ? h * 1.75 : h * (0.85 + cols * 0.12), ov = w * (ranked ? 0.35 : 0.65);
  const body = day ? '#1c3f40' : near ? '#0a0e0d' : '#0a1312', rf = day ? '#12302f' : near ? '#050807' : '#070d0c', lit = t.state === 'paused' ? '#b9793f' : '#ffc873';
  let s = `<path d="M${P(x - bw / 2)} ${P(base + 6 * k)}V${P(top)}H${P(x + bw / 2)}V${P(base + 6 * k)}Z" fill="${body}"/>`;
  s += ranked
    ? `<path d="M${P(x - bw / 2 - ov)} ${P(top + 1)}L${P(x)} ${P(top - roof)}L${P(x + bw / 2 + ov)} ${P(top + 1)}Z" fill="${rf}"/><path d="M${P(x)} ${P(top - roof)}v${P(-h * 0.7)}" stroke="${rf}" stroke-width="${P(1.4 * k)}"/><path d="M${P(x)} ${P(top - roof - h * 0.7)}l${P(w * 1.3)} ${P(h * 0.2)}l${P(-w * 1.3)} ${P(h * 0.22)}Z" fill="${day ? '#a4541c' : '#e08d49'}"/>`
    : `<path d="M${P(x + bw * 0.22)} ${P(top - roof * 0.95)}h${P(w * 0.8)}v${P(roof)}h${P(-w * 0.8)}Z" fill="${rf}"/><path d="M${P(x - bw / 2 - ov)} ${P(top + 1)}L${P(x - bw * 0.3)} ${P(top - roof)}H${P(x + bw * 0.3)}L${P(x + bw / 2 + ov)} ${P(top + 1)}Z" fill="${rf}"/>`;
  s += `<path d="M${P(x - bw / 2 - ov)} ${P(top + 1)}L${ranked ? P(x) : P(x - bw * 0.3)} ${P(top - roof)}${ranked ? '' : `H${P(x + bw * 0.3)}`}" fill="none" stroke="${day ? '#fff1d2' : '#d98b50'}" stroke-width="${P(1.1 * k)}" opacity=".55"/>`;
  let glow = '', win = '';
  t.seats.forEach((q, i) => {
    const c = i % cols, r = Math.floor(i / cols), wx = x - iw / 2 + c * (w + gap), wy = top + h * (ranked ? 0.35 : 0.42) + r * (h + gap * 0.8), arch = `M${P(wx)} ${P(wy + h)}V${P(wy + h * 0.34)}Q${P(wx)} ${P(wy + h * 0.1)} ${P(wx + w / 2)} ${P(wy)}Q${P(wx + w)} ${P(wy + h * 0.1)} ${P(wx + w)} ${P(wy + h * 0.34)}V${P(wy + h)}Z`;
    if (q.taken) { glow += `<circle cx="${P(wx + w / 2)}" cy="${P(wy + h / 2)}" r="${P(w * (near ? 2.8 : 3.2))}" fill="url(#lampglow)"/>`; win += `<path d="${arch}" fill="${lit}"/>`;
      if (!near) win += `<rect x="${P(wx + w * 0.1)}" y="${P(base + 7 * k)}" width="${P(w * 0.8)}" height="${P(46 * k)}" fill="url(#lampwater)"/>`;
    } else win += `<path d="${arch}" fill="${day ? '#0b2526' : '#030505'}" stroke="${lit}" stroke-width="${P(Math.max(0.9, 1.2 * k))}" stroke-dasharray="${P(2.6 * k)} ${P(1.8 * k)}" opacity=".95"/>`;
  });
  return { svg: `<g class="house" data-t="${t.id}">${s}<g class="h-glow">${glow}</g><g${t.state === 'starting' ? ' class="h-start"' : ''}>${win}</g></g>`, box: [x - bw / 2 - ov, top - roof, bw + 2 * ov, bh + roof + 8 * k] };
}

const Q = { on: false, t0: 0, ladder: 'open-field', found: null, timer: 0 };
const qSecs = () => Q.on ? (Date.now() - Q.t0) / 1000 : 0;
const qWindow = s => 100 + 50 * Math.floor(s / 30);
const LADDERS = D.ladders, ladderOf = id => LADDERS.find(l => l.id === id);
function dialFace() { // engraved once; the moving parts carry ids
  const A = d => d / 600 * 142 - 90, pt = (d, r) => { const a = A(d) * Math.PI / 180; return P(Math.cos(a) * r) + ' ' + P(Math.sin(a) * r); };
  let t = '', n = '';
  for (let d = -600; d <= 600; d += 25) t += `M${pt(d, 134)}L${pt(d, d % 100 === 0 ? 119 : d % 50 === 0 ? 125 : 129)}`;
  for (const d of [-600, -400, -200, 0, 200, 400, 600]) { const a = A(d) * Math.PI / 180; n += `<text data-d="${Math.abs(d)}" x="${P(Math.cos(a) * 104)}" y="${P(Math.sin(a) * 104 + 4)}">${d ? signed(d) : 'you'}</text>`; }
  let s = ''; for (let i = 0; i < 60; i++) { const a = (i * 6 - 90) * Math.PI / 180, r = i % 15 === 0 ? 69 : i % 5 === 0 ? 72 : 75; s += `M${P(Math.cos(a) * 78)} ${P(Math.sin(a) * 78)}L${P(Math.cos(a) * r)} ${P(Math.sin(a) * r)}`; }
  return `<svg class="dial-face" viewBox="-160 -160 320 320" aria-hidden="true">
<defs><radialGradient id="dg1" cx=".5" cy=".46" r=".52"><stop offset="0" stop-color="var(--dial)" stop-opacity=".78"/><stop offset=".55" stop-color="var(--dial)" stop-opacity=".60"/><stop offset=".9" stop-color="var(--dial)" stop-opacity=".30"/><stop offset="1" stop-color="var(--dial)" stop-opacity=".5"/></radialGradient>
<linearGradient id="dg2" x1=".15" y1="0" x2=".85" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".95"/><stop offset=".3" stop-color="#fff" stop-opacity=".22"/><stop offset=".62" stop-color="#ffcf97" stop-opacity=".25"/><stop offset="1" stop-color="#ffe1b8" stop-opacity=".9"/></linearGradient>
<linearGradient id="dg3" x1=".2" y1="0" x2=".5" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".42"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient></defs>
<circle r="148" fill="url(#dg1)"/>
<path id="q-wedge" class="d-wedge"/><path id="q-e1" class="d-edge"/><path id="q-e2" class="d-edge"/>
<path d="${t}" class="d-tick"/><g class="d-num">${n}</g><path d="${s}" class="d-sec"/><path id="q-arc" class="d-arc"/>
<path d="M-126 -52C-112 -98 -66 -132 -14 -138C24 -142 60 -134 86 -116C40 -124 -4 -120 -44 -100C-84 -80 -110 -58 -126 -52Z" fill="url(#dg3)"/>
<path d="M112 84C92 112 62 130 28 138C60 122 88 104 112 84Z" fill="#ffe1b8" opacity=".3"/>
<circle r="147" fill="none" stroke="url(#dg2)" stroke-width="2"/><circle r="142.500" fill="none" stroke="var(--dial)" stroke-width="5" opacity=".35"/><circle r="139.500" fill="none" stroke="url(#dg2)" stroke-width=".8" opacity=".7"/>
</svg>`;
}
const lobby = {
  id: 'lobby', label: 'Lobby', band: [200, 520], theme: 'dark', filter: 'all', only: false,
  html(W) {
    const open = D.tables.filter(canJoin), geo = this.geo = valleyGeo(W), day = isDay() ? 1 : 0;
    let glowDefs = `<radialGradient id="lampglow"><stop offset="0" stop-color="#ffb45c" stop-opacity="${day ? 0.35 : 0.62}"/><stop offset=".4" stop-color="#ff9a44" stop-opacity="${day ? 0.12 : 0.2}"/><stop offset="1" stop-color="#ff8a34" stop-opacity="0"/></radialGradient><linearGradient id="lampwater" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffc06a" stop-opacity=".75"/><stop offset="1" stop-color="#ffb45c" stop-opacity="0"/></linearGradient>`;
    let svg = '', spots = '';
    for (const near of [0, 1]) for (const t of D.tables) {
      const [f, sh] = SITES[t.id]; if (sh !== near) continue;
      const x = f * (W >= 1100 ? W - 110 : W), base = shoreAt(x, geo.k, near ? SHORES.nearS : SHORES.farS, near ? geo.near : geo.far) + (near ? 7 : -1) * geo.k, o = house(t, x, base, near, geo.k, day);
      svg += o.svg; const free = t.seats.filter(s => !s.taken).length;
      spots += `<button class="spot${near ? ' near' : ''}" data-t="${t.id}" style="left:${P(o.box[0] - 6)}px;top:${P(o.box[1] - 6)}px;width:${P(o.box[2] + 12)}px;height:${P(o.box[3] + 12)}px" aria-label="Table ${t.id}, ${esc(t.name)}: show in the list"><span class="spot-tag">${near ? W >= 1000 ? `<b>${esc(t.name)}</b>${free} of ${t.seats.length} seats free` : `${free} free` : `<b>${esc(t.name)}</b>`}</span></button>`;
    }
    return `<section class="hero" aria-labelledby="l-h"${W >= 1000 ? ` style="height:${P(geo.h + 232)}px"` : ''}>
  <div class="hero-say"><h1 id="l-h">${word(D.tables.length, 1)} tables are lit, ${word(open.length)} have a free seat.</h1>
  <p class="lead">${D.server.online} people are at ${esc(D.server.name)}. Take a chair in one of the houses, or queue for a ranked battle against somebody of about your height.</p></div>
  <div class="queue" id="queue" aria-label="Ranked queue"></div>
  <div class="valley" style="height:${P(geo.h)}px"><svg class="houses" width="${W}" height="${P(geo.h)}" aria-hidden="true"><defs>${glowDefs}</defs>${svg}</svg>${spots}</div>
</section>
<section class="tables wrap" aria-labelledby="t-h">
  <div class="t-head"><h2 id="t-h">Tables</h2><div class="picks" role="group" aria-label="Format"></div><label class="check"><input type="checkbox" id="only"${this.only ? ' checked' : ''}><span class="tick" aria-hidden="true"></span>Only with a free seat</label></div>
  <div id="t-list"></div>
</section>
<section class="wrap below">
  <div class="news"><h2>News</h2>${D.news.map((n, i) => `<article class="${i ? '' : 'first'}"><p class="when">${esc(n.date)}, ${esc(n.type)}</p><h3>${esc(n.title)}</h3><p>${esc(n.text)}</p>${n.changes.length ? `<ul>${n.changes.map(c => `<li><b>${esc(c[0])}</b> ${esc(c[1])}</li>`).join('')}</ul>` : ''}</article>`).join('')}</div>
  <div class="valleys"><h2>Other valleys</h2><p class="when">Servers this one knows. You are in the first.</p>${D.servers.map(s => `<article><h3>${esc(s.name)}</h3><p>${s.online} online, ${s.games} games. Protocol ${s.protocol}${s.protocol !== D.server.protocol ? `; this server speaks ${D.server.protocol}` : ''}.</p><p class="mono">${esc(s.address)}<br>key ${esc(s.key)}</p><p>${s.here ? 'You are here.' : esc(s.vouched[0].toUpperCase() + s.vouched.slice(1)) + '.'}</p></article>`).join('')}</div>
</section>${footer()}`;
  },
  mount(el) {
    const F = ['all', ...new Set(D.tables.map(t => t.format))];
    $('.picks', el).innerHTML = F.map(f => `<button class="pick" aria-pressed="${f === this.filter}" data-f="${esc(f)}">${f === 'all' ? 'All' : esc(f)}</button>`).join('');
    this.rows(el); this.queue();
    el.onclick = e => {
      const f = e.target.closest('[data-f]'), s = e.target.closest('.spot'), a = e.target.closest('[data-act]');
      if (f) { this.filter = f.dataset.f; $$('.pick', el).forEach(b => b.setAttribute('aria-pressed', b === f)); this.rows(el); }
      if (s) { if (!$(`#t${s.dataset.t}`)) { this.filter = 'all'; this.only = $('#only').checked = false; this.mount(el); } const r = $(`#t${s.dataset.t}`); r.scrollIntoView({ behavior: still.matches ? 'auto' : 'smooth', block: 'center' }); $('button', r).focus({ preventScroll: true }); r.classList.remove('ping'); void r.offsetWidth; r.classList.add('ping'); }
      if (a) handOver(D.tables.find(t => t.id === +a.dataset.act));
    };
    $('#only').onchange = e => { this.only = e.target.checked; this.rows(el); };
    const hot = on => e => { const r = e.target.closest?.('[data-row]'); if (r) $$(`.house[data-t="${r.dataset.row}"],.spot[data-t="${r.dataset.row}"]`, el).forEach(h => h.classList.toggle('hot', on)); };
    const L = $('#t-list'); L.onmouseover = hot(true); L.onmouseout = hot(false); L.onfocusin = hot(true); L.onfocusout = hot(false);
    clearInterval(this.cd); let c = 12; this.cd = setInterval(() => { c--; const b = $('[data-count]'); if (!b || c < 0) return clearInterval(this.cd); b.textContent = c ? c + ' s' : 'a moment'; }, 1000);
  },
  rows(el) {
    const order = { waiting: 0, starting: 1, running: 2, paused: 3 };
    const T = D.tables.filter(t => (this.filter === 'all' || t.format === this.filter) && (!this.only || canJoin(t))).sort((a, b) => order[a.state] - order[b.state] || b.id - a.id);
    const G = { waiting: 'Waiting for players', starting: 'About to start', running: 'Being played', paused: 'Paused' }; let last = '', h = '';
    for (const t of T) { if (t.state !== last) { h += `<h3 class="t-group">${G[last = t.state]}</h3>`; }
      h += `<article class="trow" id="t${t.id}" data-row="${t.id}"><div class="t-seats${t.teams.length > 3 ? ' solo' : ''}">${seatsRow(t, t.seats.length > 6 ? 24 : 28)}</div><div class="t-name"><h4>${esc(t.name)}</h4><p>${who(t)}</p></div><div class="t-what"><p>${t.kind === 'ranked' ? 'Ranked' : 'Casual'}, ${esc(t.format === 'Free for all' ? 'free for all' : t.format)}</p><p>${esc(t.where.replace(' · ', ', '))}</p></div><div class="t-rules"><p>${stateText(t)}</p><p class="mono">${esc(t.rules)}</p></div><button class="act${t.state === 'waiting' ? ' go' : ''}" data-act="${t.id}">${ACT[t.state]}<span class="sr">: ${esc(t.name)}</span></button></article>`; }
    $('#t-list').innerHTML = h || `<p class="empty">No table fits. ${this.only ? 'Every seat of this format is taken' : 'Nobody plays this format right now'}; the client can lay a new one.</p>`;
  },
  queue() {
    const box = $('#queue'); if (!box) return; const l = ladderOf(Q.ladder);
    box.dataset.state = Q.found ? 'found' : Q.on ? 'on' : 'off';
    box.innerHTML = `<div class="q-side"><h2>Ranked queue</h2>${Q.on
      ? `<div class="q-status" aria-live="polite"><p><b>${esc(l.name)}</b>, ${esc(l.format)}</p><p id="q-say"></p></div>`
      : `<div class="q-pick" role="group" aria-label="Ladder">${LADDERS.filter(x => x.live).map(x => `<button class="pick" aria-pressed="${x.id === Q.ladder}" data-q="${x.id}">${esc(x.name)} <span>${x.waiting} waiting</span></button>`).join('')}</div><p class="q-note">Looks 100 points either way, then 50 more every 30 seconds.</p>`}</div>
  <div class="dial"><canvas id="lens" aria-hidden="true"></canvas>${dialFace()}<div class="d-read"><span class="d-time" id="q-time" role="timer">0:00</span><span class="d-win" id="q-win"></span></div></div>
  <div class="q-go">${Q.found ? '<button class="primary" id="q-start">Start the game</button>' : Q.on ? '<button class="quiet" id="q-leave">Leave the queue</button>' : `<button class="primary" id="q-join">Queue for ${esc(l.name)}</button>`}</div>`;
    box.onclick = e => {
      const p = e.target.closest('[data-q]');
      if (p) { Q.ladder = p.dataset.q; this.queue(); $(`[data-q="${Q.ladder}"]`).focus(); }
      if (e.target.id === 'q-join') { Object.assign(Q, { on: true, t0: Date.now(), found: null }); this.queue(); $('#q-leave').focus(); }
      if (e.target.id === 'q-leave') { Object.assign(Q, { on: false, found: null }); this.queue(); $('#q-join').focus(); }
      if (e.target.id === 'q-skip') { Q.t0 -= 30000; tickQueue(); }
      if (e.target.id === 'q-start') handOver({ id: null, name: l.name, kind: 'ranked', format: '1v1', teams: [1, 1], state: 'found', where: l.format, rules: l.rules, seats: [{ team: 0, taken: true, name: null }, { team: 1, taken: true, name: null }] });
    };
    tickQueue(); paintLens();
  },
  air(W) {
    const v = $('.valley'), y = v.offsetTop + v.offsetParent.offsetTop, g = this.geo, H = y + g.hor, day = isDay();
    this.land = { y, g };
    return { knots: [[0, 545], [Math.max(60, H - 300 * g.k), 474], [H - 128 * g.k, 428], [H - 84 * g.k, 396], [H - 20, 356], [H + 40, 345], [H + 400, 262], [H + 4000, 240]], glow: [W * 0.4, H - 10, W * 0.36, 160 * g.k], glowC: day ? [0.10, 0.06, 0] : [0.27, 0.105, 0.025], shreds: [[y + g.far - 60 * g.k, 150 * g.k, day ? 0.6 : 0.13]], cloud: 1, land: true };
  }
};
function tickQueue() {
  const s = qSecs(), w = qWindow(s), pt = (d, r) => { const a = (d / 600 * 142 - 90) * Math.PI / 180; return P(Math.cos(a) * r) + ' ' + P(Math.sin(a) * r); };
  const bar = $('#bar-queue'); if (bar) bar.textContent = Q.found ? 'Opponent found' : Q.on ? `Queued ${mmss(s)}` : '';
  if (Q.on && !Q.found && s >= 72) { Q.found = Date.now(); lobby.queue(); return; }
  if (!$('#q-time')) return;
  const c = Math.min(w, 600), big = c / 600 * 142 * 2 > 180 ? 1 : 0;
  $('#q-wedge').setAttribute('d', `M${pt(-c, 134)}A134 134 0 ${big} 1 ${pt(c, 134)}L${pt(c, 84)}A84 84 0 ${big} 0 ${pt(-c, 84)}Z`);
  $('#q-e1').setAttribute('d', `M${pt(-c, 138)}L${pt(-c, 84)}`); $('#q-e2').setAttribute('d', `M${pt(c, 138)}L${pt(c, 84)}`); for (const t of $$('.d-num text')) t.classList.toggle('hit', +t.dataset.d > 0 && Math.abs(t.dataset.d - c) < 70);
  const l = ladderOf(Q.ladder);
  if (Q.found) {
    const left = Math.max(0, l.accept_s - (Date.now() - Q.found) / 1000);
    $('#q-time').textContent = mmss(Math.ceil(left)); $('#q-win').textContent = 'to accept';
    $('#q-say').innerHTML = 'Somebody sat down opposite. A player or a bot; names appear when the game starts.';
    arc(left / l.accept_s); if (!left) { Object.assign(Q, { on: false, found: null }); lobby.queue(); }
  } else {
    $('#q-time').textContent = mmss(s); $('#q-win').textContent = Q.on ? `within ${w} points` : 'Not queued';
    arc(Q.on ? s % 60 / 60 : 0);
    const say = $('#q-say'); if (say) { const k = `${w}${s >= l.bot_after_s}`; if (say.dataset.k !== k) { say.dataset.k = k; say.innerHTML = `Looking within <b>${w}</b> points of you.<br><span id="q-next"></span><br>${s >= l.bot_after_s ? 'A bot may take the seat now.' : `After ${l.bot_after_s} s a bot may take the seat.`}<br><button class="link" id="q-skip">Prototype: skip 30 s</button>`; }
      $('#q-next').textContent = `${w + 50} in ${Math.ceil(30 - s % 30)} s.`; }
  }
  function arc(f) { const a = (f * 359.9 - 90) * Math.PI / 180; $('#q-arc').setAttribute('d', f > 0.002 ? `M0 -78A78 78 0 ${f > 0.5 ? 1 : 0} 1 ${P(Math.cos(a) * 78)} ${P(Math.sin(a) * 78)}L${P(Math.cos(a) * 60)} ${P(Math.sin(a) * 60)}` : ''); }
}
setInterval(() => (Q.on || Q.found) && tickQueue(), 250);

/* ---------- handing over to the native client ---------- */
function handOver(t) {
  const d = $('#hand'), act = t.state === 'found' ? 'start' : ACT[t.state].toLowerCase(), free = t.seats.findIndex(s => !s.taken);
  const text = {
    join: 'The game runs in your client, not in the browser. This link opens it, and it takes the free seat. The page stays here and shows the table fill.',
    watch: 'Watching happens in your client, too. This link opens it at the table; you see what a spectator may see, and nobody hears you.',
    start: 'Your client opens at the battle. Until it arrives, both seats stay unnamed.',
    details: 'Nothing to do here until the two of them come back. The table keeps its state; so, presumably, do they.'
  }[act];
  const go = { join: 'Open the client and sit down', watch: 'Open the client and watch', start: 'Open the client' }[act];
  d.innerHTML = `<form method="dialog"><h2>${esc(t.name)}</h2><p class="h-sub">${t.id ? `Table ${t.id}. ` : ''}${t.kind === 'ranked' ? 'Ranked' : 'Casual'}, ${esc(t.where.replace(' · ', ', '))}.</p>
  <div class="h-seats">${teamsOf(t).map(g => `<span class="team">${g.map(s => { const i = t.seats.indexOf(s), st = t.state === 'found' ? 'closed' : seatState(s, t); return `<span class="h-seat" data-i="${i}">${seat(st, 46)}<span>${s.taken ? (st === 'closed' ? 'Player' : s.name ? esc(s.name) : 'unnamed') : 'free'}</span></span>`; }).join('')}</span>`).join('')}</div>
  <p id="h-text">${text}</p><p class="mono">${esc(D.server.address)}${t.id ? `, table ${t.id}` : ''}, rules ${esc(t.rules)}</p>
  <div class="h-go">${go ? `<button type="button" class="primary" id="h-open">${go}</button>` : ''}<button class="quiet" value="close">${go ? 'Stay here' : 'Close'}</button></div></form>`;
  d.showModal();
  const o = $('#h-open'); if (o) o.onclick = () => {
    $('#h-text').innerHTML = act === 'join' ? 'Waiting for your client. The seat is marked as yours as soon as it answers. If nothing opens, the client is not installed on this machine.' : 'Waiting for your client. If nothing opens, it is not installed on this machine.';
    o.remove(); $('.h-go .quiet', d).textContent = 'Close';
    if (act === 'join') { const s = $(`.h-seat[data-i="${free}"]`, d); s.innerHTML = seat('mine', 46) + '<span>yours, soon</span>'; s.classList.add('soon'); }
  };
}
/* ---------- the ladder: an ascent. An anchor is exact, a row may give way a little ---------- */
const BANDS = D.bands.slice().sort((a, b) => b.low - a.low); // platinum first
// Pool adjacent violators: rows keep their order and their gaps and stay as near to their anchors as they can.
function settle(items) { // {y, h, fixed}
  const blocks = []; let off = 0;
  items.forEach((it, i) => {
    off += i ? (items[i - 1].h + it.h) / 2 : 0; const w = it.fixed ? 1e6 : 1; let b = { s: (it.y - off) * w, w, n: 1 }; it.off = off;
    while (blocks.length && blocks[blocks.length - 1].s / blocks[blocks.length - 1].w > b.s / b.w) { const a = blocks.pop(); b = { s: a.s + b.s, w: a.w + b.w, n: a.n + b.n }; }
    blocks.push(b);
  });
  let k = 0; for (const b of blocks) for (let j = 0; j < b.n; j++, k++) items[k].at = b.s / b.w + items[k].off;
}
const pct = p => Math.round(p.wins / p.games * 100);
const ladder = {
  id: 'ladder', label: 'Ladder', band: [1000, 2100], theme: 'dark', cur: 'open-field', open: null,
  geo(W, top, full) {
    const wide = W >= 1240, mid = W >= 860, S = full ? (mid ? 2.5 : 2.6) : 1.05, y62 = top + (mid ? 34 : 26);
    const g = { wide, mid, S, axis: wide ? Math.round(Math.min(470, Math.max(340, W * 0.285))) : mid ? 150 : 48, limb: y62, y: h => y62 + (2064 - h) * S };
    g.row = g.axis + (wide ? 84 : mid ? 70 : 40); g.right = wide ? Math.min(W - 176, g.row + 830) : W - (W >= 1100 ? 176 : W >= 700 ? 56 : 24); return g;
  },
  html() {
    const l = ladderOf(this.cur), top = D.tables.find(t => t.kind === 'ranked' && t.name === l.name && t.state === 'running');
    return `<section class="ascent" aria-labelledby="a-h"><div class="a-head" data-ink="light"><div><h1 id="a-h">${esc(l.name)}</h1>
  <p class="lead">${l.live ? `${esc(l.format)}, season ${l.season}. ${l.players} players, ${l.waiting || 'none'} waiting. Height is rating; the mist around it is the ±, how unsure we are.` : `${esc(l.format)}. Not open yet.`}</p>
  <p class="mono">rules ${esc(l.rules)}${l.hash ? `, ${esc(l.hash)}` : ''}</p></div>
  <div class="a-side"><div class="a-pick" role="group" aria-label="Ladder">${LADDERS.map(x => `<button class="pick" aria-pressed="${x.id === this.cur}" data-l="${x.id}">${esc(x.name)}<span>${x.live ? `${esc(x.format)}, ${x.players} players` : `${esc(x.format)}, not open yet`}</span></button>`).join('')}</div>
  ${top ? `<p class="a-top"><b>On the top table now:</b> ${who(top)}, ${esc(top.where.replace(/^battle · /, 'on ').replace(' · ', ', '))}, ${top.spectators} watching. <button class="link" data-watch="${top.id}">Watch</button></p>` : ''}</div></div>
  <div class="climb" id="climb"></div></section>`;
  },
  mount(el, W) {
    const full = this.cur === 'open-field', climb = $('#climb'), top = climb.offsetTop + climb.offsetParent.offsetTop, g = this.g = this.geo(W, top, full), day = isDay(), l = ladderOf(this.cur);
    const Y = h => g.y(h) - top, ink = h => h > 1800 || !day ? 'light' : 'dark', P1 = full ? D.ladder : [], y0 = Y(1000);
    const px = full ? (g.mid ? [0, 108, 88, 76, 58] : [0, 88, 78, 72, 66]) : [];
    // rows and thresholds share one column; the thresholds do not move
    const items = [...P1.map(p => ({ p, y: Y(p.rating), h: px[Math.min(4, p.rank)] })), ...BANDS.map(b => ({ b, y: Y(b.low), h: g.wide ? 50 : g.mid ? 98 : 88, fixed: 1 }))].sort((a, b) => a.y - b.y || (a.b ? 1 : -1));
    settle(items);
    // axis: ticks and numerals
    let tick = '', nums = '';
    for (let h = 1000; h <= 2060; h += g.S > 2 ? 10 : 25) { const y = P(Y(h)); tick += `<path d="M${g.axis - 7} ${y}h${h % 100 === 0 ? 14 : h % 50 === 0 ? 9 : 5}" data-ink="${ink(h)}"/>`; if (h % 100 === 0 && !BANDS.some(b => b.low === h)) nums += `<span class="a-num" data-ink="${ink(h)}" style="top:${y}px;right:calc(100% - ${g.axis - (g.mid ? 18 : 16)}px)">${h}</span>`; }
    // mist: everybody gets the same amount; a doubtful one has it spread over more height
    let bank = []; let mist = `<defs>${[['p', '#cdeee4'], ['g', '#ffdcae'], ['s', '#e6eee2'], ['dp', '#fff'], ['dg', '#fffdf6'], ['ds', '#fff']].map(([n, c]) => `<linearGradient id="mg${n}"><stop offset="0" stop-color="${c}" stop-opacity="0"/><stop offset=".35" stop-color="${c}" stop-opacity=".34"/><stop offset=".8" stop-color="${c}"/><stop offset="1" stop-color="${c}" stop-opacity=".25"/></linearGradient>`).join('')}</defs>`, wires = '', rows = '';
    const lens = (cx, cy, L, R, d) => `M${P(cx - L)} ${P(cy)}C${P(cx - L * 0.55)} ${P(cy - d * 0.42)} ${P(cx - L * 0.22)} ${P(cy - d)} ${P(cx)} ${P(cy - d)}S${P(cx + R * 0.75)} ${P(cy - d * 0.45)} ${P(cx + R)} ${P(cy)}C${P(cx + R * 0.75)} ${P(cy + d * 0.45)} ${P(cx + R * 0.4)} ${P(cy + d)} ${P(cx)} ${P(cy + d)}S${P(cx - L * 0.55)} ${P(cy + d * 0.42)} ${P(cx - L)} ${P(cy)}Z`;
    for (const it of items) if (it.p) {
      const p = it.p, y = it.y, at = it.at, k = Math.min(1, Math.sqrt(31 / p.deviation)), L = (g.wide ? g.axis * 0.86 : g.mid ? 120 : 44) * (g.mid ? (31 / p.deviation) ** 0.72 : 1), R = g.mid ? 40 + 30 * k : 50, i = ink(p.rating), big = p.rank < 4;
      mist += `<g class="mist" data-r="${p.rank}" style="--m:${P(k * 100) / 100};--b:${P(p.deviation * g.S * 0.07 + 3)}px;fill:url(#mg${i === 'light' ? '' : 'd'}${p.rating < 1500 ? 's' : p.rating > 1800 ? 'p' : 'g'});--c:${i === 'light' ? (p.rating < 1500 ? '#dfe8dc' : p.rating > 1800 ? '#bfe3d8' : '#ffd9a8') : (p.rating < 1500 ? '#fff' : '#fffaf0')}"><path d="${lens(g.axis, y, L, R, p.deviation * g.S)}" class="m-out"/><path d="${lens(g.axis, y, L * 1.06, R * 0.8, p.deviation * g.S * 0.5)}" class="m-in"/></g>`;
      const tone = i === 'light' ? (p.rating < 1500 ? [0.88, 0.94, 0.87] : p.rating > 1800 ? [0.72, 0.92, 0.86] : [1, 0.82, 0.60]) : p.rating < 1500 ? [0.44, 0.58, 0.55] : [1, 1, 0.97];
      bank.push([y, p.deviation * g.S, L, (i === 'light' ? 0.56 : p.rating < 1500 ? 0.55 : 0.95) * Math.max(0.42, k), ...tone, 0]);
      wires += `<g class="wire" data-r="${p.rank}" data-ink="${i}"><path d="M${g.axis + 8} ${P(y)}h${g.mid ? 16 : 7}C${P(g.axis + (g.mid ? 48 : 24))} ${P(y)} ${P(g.row - (g.mid ? 34 : 20))} ${P(at)} ${g.row - (g.mid ? 12 : 6)} ${P(at)}"/><circle cx="${g.axis + 8}" cy="${P(y)}" r="${big ? 3.4 : 2.6}"/></g>`;
      rows += `<button class="prow${big ? ` r${p.rank}` : ''}" data-r="${p.rank}" data-ink="${i}" aria-expanded="false" style="top:${P(at)}px;left:${g.row}px;width:${g.right - g.row}px">
<span class="p-alt">${emblem(p.tier, big ? (g.mid ? [0, 58, 46, 38][p.rank] : 34) : g.mid ? 30 : 26, p.rank === 1)}<b>${p.rating}</b><i>±${p.deviation}</i></span>
<span class="p-who"><span class="p-l1"><span class="p-rank">${p.rank}</span><span class="p-name">${esc(p.name)}</span>${p.bot ? botMark(big ? 22 : 17) : ''}${p.move ? `<span class="p-move" aria-label="${p.move < 0 ? 'up' : 'down'} ${Math.abs(p.move)}">${p.move < 0 ? '↑' : '↓'}${Math.abs(p.move)}</span>` : ''}</span><span class="p-rec">${num(p.wins)} won, ${p.losses} lost of ${num(p.games)}</span></span>
${formMark(p.form)}<span class="p-last">${signed(p.last.change)}<span>${esc(p.last.age === 'yesterday' ? p.last.age : p.last.age + ' ago')}</span></span></button>`;
    }
    let stations = ''; for (const b of BANDS) {
      const y = Y(b.low), z = g.wide ? 124 : g.mid ? 96 : 60, above = b.low === 1800 || !day ? 'light' : 'dark';
      stations += `<div class="station" style="top:${P(y)}px;left:${g.axis}px">${emblem(b.tier, z, b.tier === 'platinum')}</div><div class="s-name" data-ink="${above}" style="top:${P(y - (g.wide ? 14 : 18))}px;${g.wide ? `right:calc(100% - ${g.axis - 66}px)` : `left:${g.axis + (g.mid ? 62 : 38)}px`}"><b>${b.tier[0].toUpperCase() + b.tier.slice(1)}</b> <span>from ${b.low}</span></div>`;
    }
    // the unranked: a height, but no anchor and no line
    let fog = '';
    if (full && g.wide) for (const p of D.unranked) { const y = Y(p.rating), i = ink(p.rating), lx = g.axis * 0.40; bank.push([y, p.deviation * g.S, -lx * 0.98, i === 'light' ? 0.15 : 0.42, 1, 0.94, 0.84, lx]); fog += `<button class="loose-name" data-u="${esc(p.name)}" data-ink="${i}" style="left:40px;top:${P(y + (p.rating < 1250 ? 78 : -4))}px"><b>${esc(p.name)}</b><span>about ${p.rating} ±${p.deviation}, no rank</span></button>`; }
    const lowest = P1[P1.length - 1], end = y0 + (full ? 70 : 60), H = full ? end + (g.mid ? 420 : 560) : end + 200;
    const say = full ? '' : `<div class="a-say" data-ink="${ink(1700)}" style="top:${P(Y(1800) + 40)}px;left:${g.row}px;width:${g.right - g.row}px"><h2>${l.live ? 'The air is here, the standings are not.' : 'Nobody up here yet.'}</h2><p>${l.live ? `${word(l.players, 1)} players are rated on ${esc(l.name)}. This prototype only carries the standings of Open Field, and inventing seventeen heights would be cheating.`.replace('seventeen', word(l.players)) : `${esc(l.name)} rates whole games, ${esc(l.format.split(' ')[0])}. It opens when whole games are rated; the thresholds are the same, and so is the air.`}</p></div>`;
    const ground = full ? `<div class="a-empty" data-ink="${ink(1100)}" style="top:${P(Y(1112))}px;left:${g.row}px;width:${g.right - g.row}px">${lowest.rating >= 1200 ? 'Nobody with a rank stands below 1200 at the moment.' : ''}</div>
<section class="fog" data-ink="${ink(1000)}" style="top:${P(end)}px;left:${g.row}px;width:${g.right - g.row}px" aria-labelledby="f-h"><h2 id="f-h">In the fog</h2><p>A rank needs a deviation of ${D.threshold} or less. These two have a rating nobody would put money on yet.</p>${D.unranked.map(p => `<button class="prow flat" data-u="${esc(p.name)}"><span class="p-alt">${emblem('unranked', 30)}<b>${p.rating}</b><i>±${p.deviation}</i></span><span class="p-who"><span class="p-l1"><span class="p-rank">–</span><span class="p-name">${esc(p.name)}</span></span><span class="p-rec">${p.wins} won, ${p.losses} lost of ${p.games}</span></span>${formMark(p.form)}<span class="p-last">${signed(p.last.change)}<span>${esc(p.last.age === 'yesterday' ? p.last.age : p.last.age + ' ago')}</span></span></button>`).join('')}<p class="mono">An arrow is the last change of rank: ↑1 is one place up. Last five: above the line won, below lost, on it drawn, newest right.</p></section>` : '';
    climb.style.height = P(H) + 'px';
    this.bank = bank; climb.innerHTML = `<canvas id="mist" aria-hidden="true"></canvas><svg class="mists" width="${W}" height="${P(H)}" aria-hidden="true">${mist}</svg><div class="tube" style="left:${g.axis - 11}px;top:${P(Y(2060))}px;height:${P(y0 - Y(2060) + 30)}px"></div><svg class="wires" width="${W}" height="${P(H)}" aria-hidden="true"><g class="ticks">${tick}</g>${wires}<g id="brace"></g></svg>${nums}${full ? `<div class="cap" data-ink="light" style="top:${P(items[0].at - (g.mid ? 62 : 0))}px;left:${g.row}px;width:${g.right - g.row}px"><span>Last five</span><span>Last change</span></div>` : ''}${stations}${say}${rows}${fog}${ground}<div id="card" class="card" hidden></div>`;
    const holes = []; for (let h = 1100; h <= 2000; h += 100) if (!BANDS.some(b => b.low === h) && ink(h) === 'light') holes.push(g.mid ? [g.axis - 36, Y(h), 22, 4] : [g.axis - 30, Y(h), 14, 3]);
    if (g.wide) { for (const b of BANDS) if (!day || b.low === 1800) holes.push([g.axis - 160, Y(b.low) - 42, 90, 24]); for (const p of D.unranked) if (ink(p.rating) === 'light') holes.push([120, Y(p.rating) + (p.rating < 1250 ? 78 : -4), 74, 18]); }
    const mc = $('#mist'), mw = Math.ceil((g.axis + 70) / 1.5), mh = Math.ceil(H / 1.5);
    if (Air && bank.length) { mc.width = mw; mc.height = mh; mc.style.cssText = `width:${mw * 1.5}px;height:${mh * 1.5}px`; mc.getContext('2d').drawImage(Air.drawMist(mw, mh, 1.5, g.axis, g.mid ? 64 : 38, bank, holes), 0, 0); } else climb.classList.add('nogl');
    el.onclick = e => {
      const r = e.target.closest('[data-r],[data-u]'), s = e.target.closest('[data-l]'), w = e.target.closest('[data-watch]');
      if (e.target.closest('#c-close')) { const k = this.open; this.show(null); $(`.prow[data-r="${k}"],.prow[data-u="${k}"]`)?.focus(); return; }
      if (s) { this.cur = s.dataset.l; this.open = null; redraw(); $(`[data-l="${this.cur}"]`).focus({ preventScroll: true }); }
      else if (w) handOver(D.tables.find(t => t.id === +w.dataset.watch));
      else if (r && r.tagName === 'BUTTON') { const k = r.dataset.r || r.dataset.u; this.show(this.open === k ? null : k); if (this.open && g.wide) { const b = $('#climb .card').getBoundingClientRect(), d = b.bottom - innerHeight + 16; if (d > 0) scrollBy({ top: d, behavior: still.matches ? 'auto' : 'smooth' }); } }
    };
    const hov = on => e => { const r = e.target.closest?.('.prow[data-r]'); if (r) { climb.classList.toggle('dim', on); $$(`[data-r="${r.dataset.r}"]`, climb).forEach(x => x.classList.toggle('hot', on)); } };
    climb.onmouseover = hov(true); climb.onmouseout = hov(false); climb.onfocusin = hov(true); climb.onfocusout = hov(false);
    this.top = top; if (this.open === null && full && g.wide) this.open = '1'; if (full && this.open) this.show(this.open);
  },
  show(k) {
    this.open = k ?? ''; const c = $('#card'), g = this.g, p = k && (D.ladder.find(x => String(x.rank) === k) || D.unranked.find(x => x.name === k));
    $$('.prow').forEach(b => b.setAttribute('aria-expanded', String((b.dataset.r || b.dataset.u) === k)));
    $$('.mist').forEach(m => m.classList.toggle('open', !!k && m.dataset.r === k));
    if (!p) { c.hidden = true; $('#brace').innerHTML = ''; return; }
    const Y = h => g.y(h) - this.top, y = Y(p.rating), hi = p.rating + p.deviation, lo = p.rating - p.deviation, ink = p.rating > 1800 || !isDay() ? 'light' : 'dark';
    $('#brace').innerHTML = p.rank ? `<path data-ink="${ink}" d="M${g.axis - 9} ${P(Y(hi))}H${g.axis - 16}V${P(Y(lo))}H${g.axis - 9}"/>` : '';
    // a barograph: the last ten ratings on a printed sheet
    const v = p.trend, a = Math.floor((Math.min(...v) - 6) / 25) * 25, b = Math.ceil((Math.max(...v) + 6) / 25) * 25, BW = 268, BH = 104, X = i => 40 + i * (BW - 58) / 9, Z = r => 8 + (b - r) / (b - a) * (BH - 16);
    let grid = ''; for (let r = a; r <= b; r += b - a > 75 ? 50 : 25) grid += `<path d="M38 ${P(Z(r))}H${BW - 8}"/><text x="32" y="${P(Z(r) + 4)}">${r}</text>`;
    const pts = v.map((r, i) => `${P(X(i))} ${P(Z(r))}`);
    c.innerHTML = `<div class="c-head">${emblem(p.tier, 60, true)}<div><h3>${esc(p.name)}${p.bot ? botMark(18) : ''}</h3><p>${p.rank ? `Rank ${p.rank}, ${p.tier}` : 'No rank yet'}</p></div><button id="c-close" class="x" aria-label="Close"><svg width="14" height="14" viewBox="0 0 14 14"><path d="M2 2L12 12M12 2L2 12" stroke="currentColor" stroke-width="1.800" stroke-linecap="round"/></svg></button></div>
<p class="c-alt"><b>${p.rating}</b> <span>±${p.deviation}, so between ${lo} and ${hi}</span></p>
<svg class="baro" viewBox="0 0 ${BW} ${BH}" role="img" aria-label="Rating over the last ten games: ${v.join(', ')}"><g class="b-grid">${grid}</g><path class="b-area" d="M${X(0)} ${BH - 4}L${pts.join('L')}L${P(X(9))} ${BH - 4}Z"/><path class="b-line" d="M${pts.join('L')}"/><circle cx="${P(X(9))}" cy="${P(Z(v[9]))}" r="4" class="b-dot"/></svg><p class="c-cap">Last ten games, newest right</p>
<p>${num(p.games)} games: ${num(p.wins)} won, ${num(p.losses)} lost, ${p.draws} drawn. That is ${pct(p)} % won of ${num(p.games)}.</p>
<p>Plays ${esc(p.faction)} most: ${p.share} % of ${num(p.games)} games.</p>
<p>Last: ${{ W: 'beat', L: 'lost to', D: 'drew with' }[p.last.result]} ${esc(p.last.opponent)}, ${esc(p.last.age === 'yesterday' ? p.last.age : p.last.age + ' ago')}, ${signed(p.last.change)}.</p><p class="mono">${esc(ladderOf(this.cur).rules)}</p>`;
    c.hidden = false; c.dataset.sheet = g.wide ? 'no' : 'yes';
    if (g.wide) { const h = c.offsetHeight, max = $('#climb').offsetHeight - h - 30, t = Math.max(6, Math.min(max, y - (p.rank === 1 ? 24 : 92))); c.style.cssText = `left:36px;width:${g.axis - 36 - 72}px;top:${P(t)}px;--stem:${P(y - t)}px`; c.classList.toggle('stem', !!p.rank); } else c.style.cssText = '';
  },
  air(W, H) {
    const g = this.g, day = isDay(); this.stars = g.limb;
    return { knots: [[0, 2200], [g.limb, 2064], [g.y(1000), 1000], [Math.max(g.y(1000) + 300, H), day ? 955 : 985]], calm: g.wide ? [g.axis + 60, g.right] : [g.axis + 10, W - 10], glow: this.cur === 'open-field' ? [g.wide ? g.axis * 0.42 : -20, g.y(1636), g.wide ? g.axis * 0.8 : 70, 330] : null, glowC: day ? [0.04, 0.015, 0] : [0.20, 0.076, 0.015], shreds: this.cur === 'open-field' ? [[g.y(1470), 420, day ? 0.5 : 0.10], [g.y(1010), 460, day ? 0.42 : 0.10]] : [], limb: [g.limb, 1, Math.max(1500, W * W / 400)], cloud: 1 };
  }
};
/* ---------- the wiki: a bright high-pressure morning ---------- */
const KIND = { wiki: 'Wiki', vcmi: 'VCMI', observation: 'Observation' };
const footer = () => `<footer class="foot wrap"><p>${esc(D.server.name)} runs a free rules engine. It is not affiliated with the game’s owner, and none of its artwork comes from the game.</p><p>${esc(D.note)}</p><p class="mono">server key ${esc(D.server.key)}, protocol ${D.server.protocol}</p></footer>`;
const wiki = {
  id: 'griffin', label: 'Wiki', band: [600, 900], theme: 'light',
  html(W) {
    const g = D.wiki.griffin, r = D.wiki.royal_griffin, q = D.wiki.quirk, wide = W >= 1000;
    const S = [['Attack', g.attack, r.attack], ['Defense', g.defense, r.defense], ['Damage', g.damage.join('–'), r.damage.join('–')], ['Hit points', g.hit_points, r.hit_points], ['Speed', g.speed, r.speed], ['Growth', g.growth, r.growth], ['Gold', g.cost.gold, r.cost.gold], ['Fight value', g.fight_value, r.fight_value], ['AI value', g.ai_value, r.ai_value]];
    const up = ([, a, b]) => typeof a === 'number' ? b / a - 1 : 0;
    // how far the upgrade lifts each number: every Griffin stands on the same line
    const chart = `<div class="lift" role="img" aria-label="Griffin and Royal Griffin: ${S.map(s => `${s[0]} ${s[1]} and ${s[2]}`).join('; ')}">
<span class="l-axis" style="bottom:var(--b0)"><b>${esc(g.name)}</b></span>${[0.25, 0.5].map(k => `<span class="l-rule" style="bottom:calc(var(--b0) + ${88 + k * 230}px)"><i>+${k * 100} %</i></span>`).join('')}<span class="l-rule zero" style="bottom:calc(var(--b0) + 88px)"><b>${esc(r.name)}</b></span>
<div class="l-cols">${S.map(s => { const u = up(s), same = String(s[1]) === String(s[2]); return `<div class="l-col${same ? ' same' : ''}"><span class="l-royal" style="bottom:calc(var(--b0) + ${P(88 + u * 230)}px)">${s[2]}</span>${same ? '' : `<span class="l-stem" style="bottom:calc(var(--b0) + 50px);height:${P(38 + u * 230)}px"></span>`}<span class="l-base">${s[1]}</span><span class="l-name">${s[0]}</span></div>`; }).join('')}</div></div>`;
    const table = `<table class="stats"><thead><tr><th></th><th>${esc(g.name)}</th><th>${esc(r.name)}</th></tr></thead><tbody>${S.map(s => `<tr class="${String(s[1]) === String(s[2]) ? 'same' : ''}"><th>${s[0]}</th><td>${s[1]}</td><td>${s[2]}</td></tr>`).join('')}</tbody></table>`;
    const cut = t => { const i = t.search(/(?<!i\.e)[.;:] /); return [t.slice(0, i + 1).replace(/[;:]$/, '.'), t.slice(i + 2)]; };
    const rules = D.wiki.rules.map((x, i) => { const [a, b] = cut(x.summary); return `<details class="rule"${i ? '' : ' open'}><summary><span class="r-id">${esc(x.id)}</span><span class="r-t"><b>${esc(x.title)}</b><span>${esc(a)}</span></span><span class="r-st">${esc(x.status)}, ${x.sources.length} sources</span></summary><div class="r-body"><p class="r-text">${esc(b[0].toUpperCase() + b.slice(1))}</p><ul class="r-src">${x.sources.map(s => `<li><b>${KIND[s.kind] || esc(s.kind)}</b>, confidence ${esc(s.confidence)}<br>${s.url ? `<a href="${esc(s.url)}" rel="noreferrer">${esc(s.ref)}</a>` : esc(s.ref)}</li>`).join('')}</ul>${x.quirks.length ? `<p class="r-q">Quirks: ${x.quirks.map(k => k === q.id ? `<a href="#griffin" data-to="quirk">${esc(k)}, below</a>` : esc(k)).join(', ')}</p>` : ''}</div></details>`; }).join('');
    const total = Object.values(D.rule_counts).reduce((a, b) => a + b, 0), counts = Object.entries(D.rule_counts);
    return `<article class="wiki"><header class="w-hero"><div class="w-art">${griffin(!isDay())}</div>
<div class="w-say"><h1>${esc(g.name)}</h1><p class="lead">${esc(g.faction[0].toUpperCase() + g.faction.slice(1))}, level ${g.level}. Two hexes long, flies, alive. Upgrades to the ${esc(r.name)}.</p><p class="w-text">${esc(D.wiki.griffin_text)}</p>
<dl class="w-ret"><div><dt>${esc(g.name)}</dt><dd><b>${1 + g.abilities[0].count}</b> retaliations a round</dd></div><div><dt>${esc(r.name)}</dt><dd><b>∞</b> as many as it is asked for</dd></div></dl></div></header>
<section class="wrap" aria-labelledby="n-h"><h2 id="n-h">What the upgrade lifts</h2><p class="note">Both stages under <span class="mono">base:faithful</span>. ${wide ? `The higher a number floats, the more the ${esc(r.name)} gains; ` : 'What the upgrade changes is set in bold; '}${word(S.filter(x => String(x[1]) === String(x[2])).length)} of ${word(S.length)} do not move.</p>${wide ? chart : table}</section>
<section class="wrap" aria-labelledby="r-h"><h2 id="r-h">The rules behind them</h2>${rules}</section>
<section class="wrap w-two"><div class="quirk" id="quirk"><h2>${esc(q.title)}</h2><p class="q-id"><span class="mono">${esc(q.id)}</span>, a known quirk of the original, ${esc(q.stance)}</p><p>${esc(q.text)}</p>
<div class="q-prof"><div>${sock(q.faithful)}<p><span class="mono">base:faithful</span><br><b>${q.faithful ? 'on' : 'off'}</b>, as in the original</p></div><div>${sock(q.strict_fixed)}<p><span class="mono">base:strict-fixed</span><br><b>${q.strict_fixed ? 'on' : 'off'}</b>, luck as printed</p></div></div><p class="mono">${esc(q.flag)}</p></div>
<div class="mod"><h2>For modders</h2><p>A creature is data. This override gives the ${esc(g.name)} five more hit points and one retaliation more.</p><div class="code"><pre><code>${esc(D.wiki.override)}</code></pre><button class="link" id="copy">Copy</button></div></div></section>
<section class="strata-s" aria-labelledby="s-h"><div class="wrap"><h2 id="s-h">What the library stands on</h2><p class="note">${num(total)} rules, each with an id, a source and a test. A layer is as thick as its area${counts.some(([, n]) => n * 0.42 < 12) ? `, except the last: ${counts[counts.length - 1][1]} rules are thinner than their name` : ''}.</p></div><div class="strata">${counts.map(([k, n], i) => `<div style="height:${Math.max(26, n * 0.42)}px;--i:${i}"><span>${esc(k === 'rmg' ? 'random maps' : k)}</span><b>${n}</b></div>`).join('')}</div></section></article>${footer()}`;
  },
  mount(el) {
    el.onclick = async e => {
      if (e.target.id === 'copy') { try { await navigator.clipboard.writeText(D.wiki.override); } catch { const s = getSelection(); s.selectAllChildren($('.code code')); } e.target.textContent = 'Copied'; setTimeout(() => e.target.textContent = 'Copy', 1600); }
      const t = e.target.closest('[data-to]'); if (t) { e.preventDefault(); $('#' + t.dataset.to).scrollIntoView({ behavior: still.matches ? 'auto' : 'smooth', block: 'center' }); }
    };
  },
  air(W, H) { const day = isDay(); return { knots: [[0, 905], [520, 800], [1000, 730], [Math.max(1400, H), 640]], glow: [W * 0.9, 120, W * 0.42, 420], glowC: day ? [0.20, 0.17, 0.10] : [0.035, 0.05, 0.038], cloud: 0.8, shreds: [[380, 420, day ? 0.55 : 0.07]] }; }
};

/* ---------- the kit ---------- */
const kit = {
  id: 'kit', label: 'Kit', band: [0, 120], theme: 'dark',
  html(W) {
    const set = ground => `<div class="k-ground" data-ink="${ground}"><div class="k-big">${TIERS.map((t, i) => `<span class="k-em" style="--i:${i}">${emblem(t, 160, true)}<b>${t}</b></span>`).join('')}</div><div class="k-small">${[64, 32, 16].map(z => `<div class="k-line">${TIERS.map(t => `<span class="k-em">${emblem(t, z)}</span>`).join('')}<i>${z} px</i></div>`).join('')}</div></div>`;
    const seats = [['free', 'free'], ['taken', 'mossback'], ['closed', 'Player'], ['bot', 'ckpt-41'], ['mine', 'yours, soon']];
    return `<article class="kit"><header class="wrap"><h1>Altitude</h1><p class="lead">Rating is height. The site is one atmosphere from 0 to 2 200, and every page is a slice of it: the workshop at the bottom, the lobby in the valley, the library in the morning air, the ladder up to where the air ends.</p></header>
<section class="k-emblems" aria-label="Tier emblems">${set('light')}${set('dark')}</section>
<section class="wrap k-three"><div><h2>Emblems</h2><p>One lens, threaded on the axis. Each tier adds one pair of blades and the same mountain stands higher in the glass: haze, cloud, sun, stars. Count the blades and you do not need the colour.</p></div>
<div><h2>Radius</h2><p>Instruments are round, because a needle turns in them; what is printed on the air has no box at all; a card is a thin pane laid on top and has one small radius, because glass with a sharp corner cuts.</p></div></section>
<section class="wrap k-parts"><div><h2>Buttons and links</h2><div class="k-btn"><button class="primary">Queue for Open Field</button><button class="quiet">Leave the queue</button><button class="act go">Join</button><button class="act">Watch</button><button class="link">Skip 30 s</button></div><div class="k-btn"><button class="pick" aria-pressed="true">Open Field</button><button class="pick" aria-pressed="false">Siege</button><button class="pick" aria-pressed="false" disabled>Alliance, not open yet</button></div><p class="note">The accent is the paint on an instrument’s hands: it glows at night and is dark green by day. It marks links, focus, chart lines and the one primary action.</p></div>
<div><h2>A seat</h2><div class="k-seats">${seats.map(([s, n]) => `<span class="k-seat">${seat(s, 58)}<span>${esc(n)}</span></span>`).join('')}</div><p class="note">A seat is a window: dark when free, lit when somebody is home, with the blind down where names wait for the start. A bot flies on instruments ${botMark(17)}.</p></div>
<div><h2>A card</h2><div class="card k-card"><h3>Six chairs, one crown</h3><p>Free for all, casual, 144×144 with islands. Three free seats.</p><p class="mono">sod:strict-fixed</p></div><p class="note">Clear, thin, curved at the edge. Glass is only on instruments: the axis, the queue’s dial, this card, the altimeter.</p></div>
<div><h2>Type</h2><p class="k-type1">Platinum from 1800</p><p class="k-type2">Ivory Gambit</p><p>Archivo, light and wide for altitudes, medium for names. IBM Plex Sans for text. <span class="mono">JetBrains Mono 0123456789</span> for data.</p></div></section>
<section class="wrap k-end"><p class="k-type1">Best at making a ladder a place: who is above whom, by how much, and how sure we are, in one picture.</p><p>It costs a drawn sky per view and theme, a page that is tall by design, and care with text on moving light: every zone has its own ink, and it must be measured, not guessed.</p></section></article>${footer()}`;
  },
  mount() {}, air(W, H) { const day = isDay(); return { knots: [[0, 330], [420, 200], [H + 200, 60]].map(k => day ? k : [k[0], k[1] === 330 ? 320 : k[1]]), glow: [W * 0.2, 60, W * 0.5, 240], glowC: day ? [0.05, 0.03, 0] : [0.05, 0.02, 0.006], cloud: 0.6 }; }
};
/* ---------- the frame: theme, routes, the picture behind, the altimeter, travel ---------- */
const VIEWS = { lobby, ladder, griffin: wiki, kit }, DPR = Math.min(2, window.devicePixelRatio || 1);
let view = null, theme = 'auto', sky = null, seq = 0;
const isDay = () => (theme === 'auto' ? view.theme : theme) === 'light';
const altAt = (k, y) => { for (let i = 0; i < k.length - 1; i++) if (y <= k[i + 1][0] || i === k.length - 2) return mix(k[i][1], k[i + 1][1], (y - k[i][0]) / (k[i + 1][0] - k[i][0])); };
const pageW = () => document.documentElement.clientWidth;

function build() { // the view's contents, then the air behind them
  const W = pageW(), main = $('#view'), day = isDay();
  document.documentElement.dataset.theme = day ? 'light' : 'dark'; document.documentElement.dataset.view = view.id;
  main.innerHTML = view.html(W); view.mount(main, W);
  $$('.bar a[data-v]').forEach(a => a.dataset.v === view.id ? a.setAttribute('aria-current', 'page') : a.removeAttribute('aria-current'));
  $$('#alt-links a').forEach(a => a.dataset.v === view.id ? a.setAttribute('aria-current', 'page') : a.removeAttribute('aria-current'));
  document.title = `${view.label}, ${D.server.name}`;
  paint(); gauge();
}
function paint() {
  const W = pageW(), H = Math.ceil($('#page').offsetHeight), day = isDay(), box = $('#air');
  sky = Object.assign(view.air(W, H), { width: W, day: day ? 1 : 0 });
  const end = altAt(sky.knots, H), css = c => `rgb(${c.map(v => Math.round(255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055))).join(' ')})`;
  document.body.style.backgroundColor = css(airAt(day ? 'light' : 'dark', end));
  if (!Air) { // no WebGL2: the same air as a plain gradient
    const st = []; for (let i = 0; i <= 60; i++) st.push(`${css(airAt(day ? 'light' : 'dark', altAt(sky.knots, H * i / 60)))} ${P(i / 60 * 100)}%`); box.style.background = `linear-gradient(${st.join(',')})`; return;
  }
  const px = W > 800 ? 2 : 1.25, c = $('#sky'), w = Math.ceil(W / px), h = Math.ceil(H / px), x = c.getContext('2d'); c.width = w; c.height = h; c.style.height = h * px + 'px'; c.style.width = w * px + 'px';
  for (let y = 0; y < h; y += 1024) { const th = Math.min(1024, h - y); x.drawImage(Air.drawSky(sky, w, th, y * px, px), 0, y); }
  const sb = $('#shreds'); sb.innerHTML = '';
  (sky.shreds || []).forEach(([y, sh, a], i) => { const s = document.createElement('canvas'), sw = Math.ceil(W * 1.25 / 2), hh = Math.ceil(sh / 2); s.width = sw; s.height = hh; s.getContext('2d').drawImage(Air.drawShred(sw, hh, 2, 3.7 + i * 5.3, day ? [1, 0.985, 0.94] : [1, 0.9, 0.76], a), 0, 0); s.style.cssText = `top:${y}px;width:${sw * 2}px;height:${sh}px;animation-delay:${-i * 40}s`; sb.append(s); });
  const l = $('#land'); l.hidden = !sky.land;
  if (sky.land) { const { y, g } = view.land, lw = Math.round(W * (W < 800 ? DPR : 1)), s = lw / W, lh = Math.round(g.h * s); l.width = lw; l.height = lh; l.style.cssText = `top:${y}px;width:${W}px;height:${g.h}px`; l.getContext('2d').drawImage(Air.drawLand({ width: W, height: g.h, day: sky.day, k: g.k, hor: g.hor, far: g.far, near: g.near, ...SHORES }, lw, lh, 1 / s), 0, 0); }
  const st = $('#stars'), sh = view.stars && view === ladder ? view.stars + 260 : 0; st.width = sh ? W * DPR : 1; st.height = sh ? sh * DPR : 1; st.style.cssText = `width:${W}px;height:${sh || 1}px`;
  if (sh) { // sparse, uneven, a few warm; they thin out below the limb
    const s = st.getContext('2d'); s.scale(DPR, DPR); let r = 7; const rnd = () => (r = r * 16807 % 2147483647) / 2147483647;
    for (let i = 0; i < W * view.stars / 1500; i++) { const X = rnd() * W, Yy = rnd() * view.stars * 1.05, dx = X - W * 0.44, lim = view.stars + dx * dx / (2 * sky.limb[2]), m = rnd() ** 5, a = (0.18 + 0.8 * m) * Math.min(1, Math.max(0, (lim - Yy - 8) / 50)) * (day ? 0.35 : 1); if (a <= 0) continue; s.fillStyle = `rgba(${rnd() > 0.8 ? '255,221,180' : '226,246,238'},${a})`; s.beginPath(); s.arc(X, Yy, 0.45 + m * 0.9, 0, 7); s.fill(); }
  }
  paintLens();
}
function paintLens() { // the dial's cover bends the piece of valley behind it
  const c = $('#lens'); if (!c || !Air || view !== lobby || !sky || !sky.land || !lobby.land) return;
  const box = c.parentElement.getBoundingClientRect(), W = pageW(), px = parseFloat($('#sky').style.width) / $('#sky').width, x = box.left, y = box.top + scrollY, z = Math.round(box.width);
  const s = document.createElement('canvas'); s.width = s.height = z; const g = s.getContext('2d'), l = $('#land');
  g.drawImage($('#sky'), x / px, y / px, z / px, z / px, 0, 0, z, z); const k = l.width / W; g.drawImage(l, x * k, (y - view.land.y) * k, z * k, z * k, 0, 0, z, z);
  c.width = c.height = z * DPR; c.getContext('2d').drawImage(Air.drawLens(s, z * DPR, z * DPR, 160 / 148 - 1, sky.day), 0, 0);
}

/* the altimeter: the same scale for the whole site */
const TOP = 2200;
function altimeter() {
  const y = h => P((TOP - h) / TOP * 1000); let t = '', n = '';
  for (let h = 0; h <= TOP; h += 50) t += `<path d="M0 ${y(h)}h${h % 500 === 0 ? 20 : h % 100 === 0 ? 13 : 7}"/>`;
  for (let h = 500; h <= 2000; h += 500) n += `<span style="top:${y(h) / 10}%">${h}</span>`;
  $('#alt-scale').innerHTML = `<svg viewBox="0 0 48 1000" preserveAspectRatio="none" aria-hidden="true">${t}</svg>${n}`;
  $('#alt-links').innerHTML = Object.entries(VIEWS).sort((a, b) => b[1].band[0] - a[1].band[0]).map(([id, v]) => `<a href="#${id}" data-v="${id}" style="top:${y((v.band[0] + v.band[1]) / 2) / 10}%"><i style="height:${(v.band[1] - v.band[0]) / TOP * 100}cqh"></i><span>${v.label}</span></a>`).join('');
}
function here() { // the height at the middle of the window
  if (view === ladder) return Math.max(1000, Math.min(2100, altAt(sky.knots, scrollY + innerHeight / 2)));
  const m = document.documentElement.scrollHeight - innerHeight; return mix(view.band[1], view.band[0], m > 0 ? Math.min(1, scrollY / m) : 0.5);
}
let shown = null;
function gauge(h = here()) {
  shown = h; gaugeMark(h);
  const r = $('#altimeter').getBoundingClientRect(), k = isDay() ? 'light' : 'dark';
  for (const a of $$('#alt-links a')) { // printed on the air, so the ink follows what is behind it
    const y = r.top + parseFloat(a.style.top) / 100 * r.height + scrollY, v = view === lobby && view.land; let L = lum(airAt(k, altAt(sky.knots, y)));
    if (v && y > v.y + v.g.hor - 60) L = y < v.y + v.g.near - 10 ? (k === 'light' ? 0.6 : 0.05) : y < v.y + v.g.near + 90 ? 0.1 : L;
    a.dataset.ink = L > 0.2 ? 'dark' : 'light';
  }
}

/* travel: the camera goes through the air in between */
function go(id, instant) {
  const to = VIEWS[id] || lobby, from = view, C = document.body.classList; if (to === from) { if (C.contains('travelling')) { seq++; C.remove('travelling'); gauge(); } return; } const me = ++seq;
  if (instant || !from || still.matches || !Air) { view = to; scrollTo(0, 0); build(); return; }
  const h0 = shown, d0 = isDay() ? 1 : 0; view = to; const d1 = isDay() ? 1 : 0, h1 = to.band[1] - (to === ladder ? 60 : 0); view = from;
  const c = $('#travel'), x = c.getContext('2d'), w = Math.ceil(innerWidth / 3), h = Math.ceil(innerHeight / 3), T = 620 + Math.min(700, Math.abs(h1 - h0) * 0.55), k = 0.34; c.width = w; c.height = h;
  const frame = f => { const e = f < 0.5 ? 4 * f ** 3 : 1 - (-2 * f + 2) ** 3 / 2, H = mix(h0, h1, e), top = H + innerHeight / 2 * k; x.drawImage(Air.drawSky({ width: innerWidth, day: mix(d0, d1, e), knots: [[0, top], [innerHeight, top - innerHeight * k]], seed: -top / k, cloud: 1.2 }, w, h, 0, 3), 0, 0); gaugeMark(H); };
  document.body.classList.add('travelling'); frame(0); let t0 = null;
  const step = t => { if (me !== seq) return; t0 ??= t; const f = Math.min(1, (t - t0) / T); frame(f); if (f < 1) return requestAnimationFrame(step); view = to; scrollTo(0, 0); build(); document.body.classList.remove('travelling'); document.body.classList.add('arriving'); $('#view').focus({ preventScroll: true }); setTimeout(() => document.body.classList.remove('arriving'), 900); };
  requestAnimationFrame(step);
}
const gaugeMark = h => { const m = $('#alt-mark'); m.style.top = (TOP - h) / TOP * 100 + '%'; m.firstElementChild.textContent = Math.round(h); for (const s of $$('#alt-scale span')) s.style.opacity = Math.abs(+s.textContent - h) < 62 ? 0 : 1; };
function redraw() { const y = scrollY; build(); scrollTo(0, y); gauge(); }

window.setTheme = t => {
  theme = ['auto', 'dark', 'light'].includes(t) ? t : 'auto';
  $$('#theme button').forEach(b => b.setAttribute('aria-pressed', String(b.dataset.t === theme))); if (view) redraw();
};
(function boot() {
  $('#who').textContent = D.server.name; altimeter();
  const g = document.createElement('canvas'); g.width = g.height = 160; const x = g.getContext('2d'), im = x.createImageData(160, 160); let r = 11;
  for (let i = 0; i < im.data.length; i += 4) { r = r * 16807 % 2147483647; const v = r / 2147483647; im.data[i] = im.data[i + 1] = im.data[i + 2] = v > 0.5 ? 255 : 0; im.data[i + 3] = Math.abs(v - 0.5) * 15; } x.putImageData(im, 0, 0); $('#grain').style.backgroundImage = `url(${g.toDataURL()})`;
  $('#theme').onclick = e => e.target.dataset.t && setTheme(e.target.dataset.t);
  setTheme('auto'); go(location.hash.slice(1) || 'lobby', true);
  addEventListener('hashchange', () => go(location.hash.slice(1) || 'lobby'));
  addEventListener('scroll', () => gauge(), { passive: true });
  addEventListener('keydown', e => { if (e.key === 'Escape' && view === ladder && !$('#hand').open && $('#card') && !$('#card').hidden) $('#c-close').click(); });
  let w = pageW(), h = 0, tm; const again = () => { clearTimeout(tm); tm = setTimeout(() => { if (pageW() !== w) { w = pageW(); redraw(); } else if (Math.abs($('#page').offsetHeight - h) > 2) { paint(); gauge(); } h = $('#page').offsetHeight; }, 140); };
  addEventListener('resize', again); new ResizeObserver(again).observe($('#page')); h = $('#page').offsetHeight;
  document.fonts?.ready.then(() => { redraw(); h = $('#page').offsetHeight; });
})();
