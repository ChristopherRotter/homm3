'use strict';
/* ---------- original artwork: chairs, emblems, the griffin ---------- */
const r1 = n => Math.round(n * 10) / 10;
/* A blade: the one form the artwork is made of. Two halves along a bent axis. */
function blade(bx, by, deg, len, w, bend = 0, o = {}) {
  const a = deg * Math.PI / 180, dx = Math.cos(a), dy = Math.sin(a), nx = -dy, ny = dx, N = 28;
  const root = o.root ?? .35, belly = o.belly ?? .6, L = [], M = [], R = [];
  for (let i = 0; i <= N; i++) {
    const t = i / N, off = bend * 4 * t * t * .5;
    const px = bx + dx * len * t + nx * off, py = by + dy * len * t + ny * off;
    const g = t < belly ? root + (1 - root) * Math.sin(t / belly * Math.PI / 2) : Math.pow(Math.cos((t - belly) / (1 - belly) * Math.PI / 2), o.tip ?? .75);
    const h = w / 2 * g, s = o.skew ?? 1;
    L.push([px - nx * h * s, py - ny * h * s]); M.push([px, py]); R.push([px + nx * h, py + ny * h]);
  }
  const d = (p, q) => 'M' + p.concat(q.slice().reverse()).map(v => r1(v[0]) + ' ' + r1(v[1])).join('L') + 'Z';
  return { l: d(L, M), r: d(M, R), all: d(L, R), tip: M[N] };
}
const path = (d, f, x = '') => `<path d="${d}" fill="${f}"${x}/>`;

function griffinSVG(c) {
  const out = [], defs = `<defs>
  <linearGradient id="gq" gradientUnits="userSpaceOnUse" x1="430" y1="520" x2="330" y2="20"><stop offset="0" stop-color="${c.rose}"/><stop offset=".45" stop-color="${c.persimmon}"/><stop offset="1" stop-color="${c.butter}"/></linearGradient>
  <linearGradient id="gs" gradientUnits="userSpaceOnUse" x1="470" y1="500" x2="60" y2="420"><stop offset="0" stop-color="${c.rose}"/><stop offset=".5" stop-color="${c.persimmon}"/><stop offset="1" stop-color="${c.butter}"/></linearGradient>
  <linearGradient id="gb" gradientUnits="userSpaceOnUse" x1="640" y1="170" x2="740" y2="280"><stop offset="0" stop-color="${c.butter}"/><stop offset="1" stop-color="${c.persimmon}"/></linearGradient></defs>`;
  const f = (b, li, dk) => out.push(path(b.all, dk), path(b.l, li));
  const { d1, d2, d3, d4, butter, persimmon, line } = c;

  // tail
  out.push(path('M214 908C96 930 20 850 52 764C74 706 116 690 100 634L121 628C146 700 104 730 84 778C62 836 116 886 214 868Z', d1));
  [[-158, 96], [-126, 128], [-92, 150], [-58, 128], [-28, 92]].forEach(([a, l], i) => f(blade(110, 650, a, l * .92, 36, i < 2 ? -8 : i > 2 ? 8 : 0), i % 2 ? persimmon : butter, d2));

  // far foreleg, raised: thigh, banded shank, open talons
  out.push(path('M640 540C720 540 790 590 822 640L800 700C740 716 690 700 640 680Z', d1));
  [[14, 176, 640, 580], [24, 178, 636, 610], [34, 170, 630, 640]].forEach(([a, l, x, y]) => f(blade(x, y, a, l, 46, -8, { tip: .6 }), d3, d2));
  out.push(path('M786 640L872 566L900 596L816 690C800 690 786 664 786 640Z', d1));
  out.push(path('M816 634L830 622L856 650L842 663ZM840 613L853 602L877 627L865 640Z', butter));
  [[-74, 92, 14], [-30, 104, 16], [14, 96, 18], [112, 70, -14]].forEach(([a, l, b]) => f(blade(886, 580, a, l, 32, b, { tip: 1.2, belly: .35, root: .8 }), butter, d2));

  // body
  out.push(path('M470 300C400 420 330 520 250 610C170 700 150 800 176 900L200 944H476C486 920 470 896 440 890L560 800L600 720L668 640C726 560 716 470 672 400L640 300Z', d1));
  // flank: reeding that follows the ribs
  [[128, 250, 420, 520], [122, 262, 452, 548], [116, 262, 484, 576], [109, 246, 514, 606], [101, 214, 540, 640]].forEach(([a, l, x, y]) => f(blade(x, y, a, l, 26, 22, { tip: 1, belly: .5, root: .3 }), d3, d2));

  // wing: long feathers, two rows of coverts
  const prim = [[-178, 330, 392, 456], [-168, 380, 380, 424], [-158, 426, 372, 392], [-148, 466, 366, 360], [-138, 498, 362, 332], [-128, 520, 362, 308], [-118, 530, 366, 288], [-108, 526, 374, 274], [-98, 508, 388, 266], [-88, 474, 406, 264]];
  prim.forEach(([a, l, x, y], i) => f(blade(x, y, a, l * .94, 66, -14 + i * 2.6, { tip: .55, belly: .76, root: .5 }), i < 4 ? 'url(#gs)' : 'url(#gq)', d2));
  const cov = [[-188, 210, 416, 490], [-175, 232, 404, 450], [-161, 246, 396, 410], [-147, 252, 392, 374], [-133, 254, 392, 342], [-119, 248, 398, 316], [-105, 236, 410, 298], [-91, 210, 428, 288]];
  cov.forEach(([a, l, x, y], i) => f(blade(x, y, a, l * .9, 62, -6, { tip: .5, belly: .74, root: .55 }), d4, d1));
  [[-192, 128, 450, 508], [-173, 140, 438, 464], [-153, 144, 432, 422], [-133, 142, 434, 382], [-113, 134, 444, 350], [-93, 118, 460, 330]].forEach(([a, l, x, y]) => f(blade(x, y, a, l * .92, 56, -4, { tip: .5, belly: .7, root: .6 }), butter, d2));
  out.push(path('M560 560C500 560 456 520 452 440C450 380 470 330 506 296C500 360 520 420 566 452C600 480 600 540 560 560Z', d3));

  // haunch
  out.push(path('M196 944C150 860 176 740 262 700C350 664 430 720 424 806C420 862 380 890 330 896H440C478 896 496 918 488 944Z', d2));
  out.push(path('M232 900C196 830 226 750 292 734C352 722 392 766 380 818C370 860 330 872 300 866C340 856 356 826 344 800C330 770 290 772 268 800C246 830 250 868 270 900Z', d4));
  [[462, 0], [430, 0], [398, 0]].forEach(([x]) => f(blade(x, 906, 62, 46, 20, -6, { tip: 1, root: .8 }), butter, d1));

  // near foreleg: feathered thigh, banded shank, planted talons
  out.push(path('M552 640C532 704 552 768 576 800L584 900H636L642 800C672 740 684 690 668 640Z', d2));
  [[82, 178, 578], [90, 200, 610], [98, 178, 642]].forEach(([a, l, x]) => f(blade(x, 636, a, l, 48, 0, { tip: .6 }), d4, d3));
  out.push(path('M582 834H639L637 848H583ZM583 862H637L636 876H584ZM584 890H636L635 902H585Z', butter));
  [[6, 118, 622, 12], [24, 100, 612, 10], [46, 66, 602, 6]].forEach(([a, l, x, b]) => f(blade(x, 908, a, l, 34, b, { tip: 1.2, belly: .35, root: .8 }), butter, d1));
  f(blade(598, 908, 156, 62, 28, -8, { tip: 1.2, belly: .35, root: .8 }), butter, d1);

  // chest: rows of breast feathers
  const rows = [[662, 600, 5], [676, 556, 5], [682, 510, 5], [674, 464, 5], [660, 420, 4], [644, 378, 4]];
  rows.forEach(([x, y, n], j) => { for (let i = n - 1; i >= 0; i--) f(blade(x - i * 32, y - i * 6, 98 + i * 9, 74, 38, 0, { tip: .55, belly: .5, root: .7 }), (i + j) % 2 ? d3 : d4, d2); });

  // neck hackles
  [[122, 214, 492, 214], [113, 226, 520, 224], [104, 224, 548, 238], [96, 206, 578, 250], [88, 178, 608, 262], [80, 138, 636, 272]].forEach(([a, l, x, y], i) => f(blade(x, y, a, l, 48, 8, { tip: .7, belly: .5, root: .7 }), i % 2 ? d4 : butter, d2));

  // ears: laid back
  f(blade(524, 200, -142, 176, 46, 12, { tip: 1 }), d4, d1);
  f(blade(556, 176, -132, 172, 50, 12, { tip: 1 }), butter, d2);
  // head: a flat crown that runs into the bill
  out.push(path('M484 250C486 182 532 138 598 130C640 126 672 138 690 168L684 262L646 304C592 314 524 306 484 250Z', d2));
  out.push(path('M510 226C520 170 570 142 622 142C654 142 674 152 684 172L672 196C620 178 560 184 532 252Z', d4));
  out.push(path('M560 262C592 246 624 246 652 262L640 296C608 300 580 290 560 262Z', d3));
  // bill: long, deep, hooked
  out.push(path('M676 168C730 160 782 178 796 232C804 268 796 306 778 342C774 306 756 286 726 278C700 272 668 272 642 262C664 240 664 196 676 168Z', 'url(#gb)'));
  out.push(path('M676 168C664 196 664 240 642 262L672 268C692 240 690 200 706 166Z', butter));
  out.push(path('M644 274C680 282 712 282 734 292C722 308 698 316 648 302Z', persimmon));
  out.push(path('M778 342C774 306 756 286 726 278C700 272 668 272 642 262L610 252C660 264 700 258 734 264C766 270 784 298 778 342Z', d1));
  out.push(path('M716 206L744 214L720 220Z', d1));
  // eye under a heavy brow
  out.push(path('M598 204L656 214C652 236 630 242 614 234C604 228 599 216 598 204Z', butter));
  out.push(`<circle cx="632" cy="220" r="9.5" fill="${d1}"/>`);
  out.push(path('M556 178C600 176 640 186 676 208L670 218C640 212 610 206 584 208C570 202 560 190 556 178Z', d1));
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="-60 -260 1060 1230" width="1060" height="1230">${defs}${out.join('')}</svg>`;
}

/* The chair: a seat at a table, drawn as the letter it looks like. dir -1 faces left. */
function chair(kind = 'taken', dir = 1, cls = '') {
  const body = 'M4 2H14V34H26C33 34 36 37 36 44V70H26V46C26 44 25 43 23 43H14V70H4Z';
  const head = kind === 'free' ? '' : kind === 'bot' ? '<path d="M17 10H36V29H17ZM20 17V21.5H33V17Z" fill-rule="evenodd"/>' : '<circle cx="26.5" cy="20" r="9"/>';
  const b = kind === 'free' ? `<path d="${body}" fill="none" stroke="currentColor" stroke-width="2" stroke-dasharray="4 3"/>` : `<path d="${body}"/>`;
  return `<svg class="chair ${kind} ${cls}" viewBox="0 0 40 72" aria-hidden="true" fill="currentColor"><g${dir < 0 ? ' transform="matrix(-1 0 0 1 40 0)"' : ''}>${b}${head}</g></svg>`;
}

/* The emblem: a pane of five ribs, stepped at the top, cut to a point at the foot.
   In it opens a fan of cut-glass shards: none, one, three, five, seven. The seventh does not fit the frame. */
const METAL = {
  unranked: { line: '#8C9A90', lo: '#2A3B33', mid: '#3C5046', hi: '#8C9A90', b1: '', b2: '' },
  bronze: { line: '#D0905F', lo: '#32170D', mid: '#66341B', hi: '#A5633A', b0: '#FFD9B8', b1: '#E3A06F', b2: '#9A5530' },
  silver: { line: '#C9D5D5', lo: '#222D31', mid: '#4A5B62', hi: '#8A9DA3', b0: '#FFFFFF', b1: '#DDE7E7', b2: '#93A5AA' },
  gold: { line: '#F6CB4B', lo: '#453000', mid: '#805A05', hi: '#CC9513', b0: '#FFF8D6', b1: '#FFE07A', b2: '#D99E17' },
  platinum: { line: '#F2FFFB', lo: '#07403E', mid: '#247A73', hi: '#8FDCCF', b0: '#FFFFFF', b1: '#F4FFFC', b2: '#9FE0D4' }
};
const RIBS = [[8, 22, 74, 82], [20.8, 13, 82, 90], [33.6, 4, 90, 90], [46.4, 13, 90, 82], [59.2, 22, 82, 74]];
const PANE = 'M8 22H20.8V13H33.6V4H46.4V13H59.2V22H72V74L40 95L8 74Z';
let emblemId = 0;
function shard(cx, cy, deg, len, half, cut = .76) {
  const a = deg * Math.PI / 180, at = (r, da) => [r1(cx + Math.cos(a + da) * r), r1(cy + Math.sin(a + da) * r)].join(' ');
  const h = half * Math.PI / 180, B = at(len * .1, 0), T = at(len, 0), S = at(len * .62, 0);
  return { l: `M${B}L${at(len * cut, -h)}L${T}Z`, r: `M${B}L${at(len * cut, h)}L${T}Z`, k: `M${S}L${at(len * cut, -h)}L${T}Z`, all: `M${B}L${at(len * cut, -h)}L${T}L${at(len * cut, h)}Z` };
}
function emblemSVG(tier, size = 64, o = {}) {
  const m = METAL[tier], id = 'e' + (o.id ?? emblemId++), small = size <= 22, W = 12.8, ink = o.line || 'currentColor';
  const rib = ([x, t, l, r], i) => i === 2 ? `M${x} ${t}H${x + W}V${l}L${x + W / 2} 95L${x} ${l}Z` : `M${x} ${t}H${x + W}V${r}L${x} ${l}Z`;
  let g = `<linearGradient id="${id}r" x1="0" x2="1" y1="0" y2="0"><stop offset="0" stop-color="${m.lo}"/><stop offset=".28" stop-color="${m.hi}"/><stop offset=".4" stop-color="${m.mid}"/><stop offset="1" stop-color="${m.lo}"/></linearGradient>`, s = '';
  if (tier === 'unranked') {
    s = `<path d="${PANE}" fill="none" stroke="${ink}" stroke-width="${small ? 7 : size < 48 ? 4.4 : 2.4}"/>`;
    if (!small) s += `<path d="M20.8 22V82M33.6 13V90.6M46.4 13V90.6M59.2 22V82" stroke="${ink}" stroke-width="${size < 48 ? 2.4 : 1.5}" stroke-dasharray="${size < 48 ? '5 6' : '2.5 4'}" fill="none"/>`;
  } else {
    const n = { bronze: 1, silver: 3, gold: 5, platinum: 7 }[tier];
    s += `<path d="${PANE}" fill="none" stroke="${m.lo}" stroke-width="${small ? 8 : 5}"/>`;
    s += small ? `<path d="${PANE}" fill="${m.mid}"/>` : RIBS.map((q, i) => `<path d="${rib(q, i)}" fill="url(#${id}r)"/>`).join('');
    if (tier === 'platinum' && !small) {
      g += `<radialGradient id="${id}f" gradientUnits="userSpaceOnUse" cx="40" cy="92" r="74"><stop offset="0" stop-color="#FFE3A8"/><stop offset=".24" stop-color="#FF7A4A"/><stop offset=".58" stop-color="#EE4F72" stop-opacity=".72"/><stop offset="1" stop-color="#EE4F72" stop-opacity="0"/></radialGradient><clipPath id="${id}c"><path d="${PANE}"/></clipPath>`;
      s += `<path d="${PANE}" fill="url(#${id}f)" class="ember"/>`;
    }
    if (!small) s += `<path d="${PANE}" fill="none" stroke="${m.line}" stroke-width="2"/>`;
    const step = { 1: 0, 3: small ? 27 : 25, 5: small ? 23 : 20, 7: small ? 17 : 16 }[n], half = { 1: small ? 13 : 11, 3: small ? 11 : 10.4, 5: small ? 8.4 : 8.8, 7: small ? 6 : 7.1 }[n];
    const lens = { 1: [68], 3: [70, 52], 5: [73, 63, 45], 7: [96, 80, 62, 45] }[n];
    [...Array(n).keys()].map(i => i - (n - 1) / 2).sort((a, b) => Math.abs(b) - Math.abs(a)).forEach(k => {
      const b = shard(40, 91, -90 + k * step, lens[Math.abs(k)] * (small && n < 7 ? 1.06 : 1), half);
      s += small ? path(b.all, m.b1) : (n === 7 ? `<path d="${b.all}" fill="none" stroke="${m.lo}" stroke-width="1.3"/>` : '') + path(b.r, m.b2) + path(b.l, m.b1) + path(b.k, m.b0);
    });
    if (small) s += `<path d="${PANE}" fill="none" stroke="${m.line}" stroke-width="4"/>`;
    if (tier === 'platinum' && o.live) s += `<g clip-path="url(#${id}c)"><path class="sheen" d="M-30 -10H-14L-36 110H-52Z" fill="#fff" opacity=".6"/></g>`;
  }
  return `<svg xmlns="http://www.w3.org/2000/svg" class="emblem ${tier}" viewBox="3 -7 74 106" width="${r1(size * 74 / 106)}" height="${size}" ${o.label ? `role="img" aria-label="${o.label}"` : 'aria-hidden="true"'}><defs>${g}</defs>${s}</svg>`;
}

/* ---------- data and small helpers ---------- */
const D = window.DATA, $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const esc = v => String(v).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const cap = s => s[0].toUpperCase() + s.slice(1), num = n => String(n).replace(/\B(?=(\d{3})+$)/g, '\u202f'), sgn = n => n > 0 ? '+' + n : n < 0 ? '\u2212' + -n : '\u00b10';
const COUNT = ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight'];
const BOTS = new Set(D.ladder.concat(D.unranked).filter(p => p.bot).map(p => p.name));
const word = (t, cls = '', tag = 'h2') => `<${tag} class="word ${cls}" style="--n:${t.length}"><span><i></i>${esc(t)}</span></${tag}>`;
/* Things that only live behind the sheet. On a page printed without it they stand in the margin. */
const behind = (inner, cls = '') => `<div class="behind ${cls}" aria-hidden="true">${inner}</div>`;
const sign = t => `<div class="word sign" aria-hidden="true"><span><i></i>${t}</span></div>`;
const reduceMotion = matchMedia('(prefers-reduced-motion: reduce)'), narrow = matchMedia('(max-width: 820px)');
const solid = matchMedia('(prefers-reduced-transparency: reduce)').matches;
const S = { view: 'lobby', theme: 'auto', format: 'All', free: false, ladder: 'open-field', open: new Set(), slip: null, handed: new Set(), queue: null, profile: 'faithful' };
const VIEWS = { lobby: ['LOBBY', 2.37, 'dark'], ladder: ['LADDER', 2.89, 'dark'], griffin: ['GRIFFIN', 2.86, 'light'], kit: ['KIT', 1.7, 'dark'] };

/* ---------- lobby ---------- */
const GROUPS = [
  ['JOIN', t => t.state === 'waiting', n => `${cap(COUNT[n])} table${n > 1 ? 's have' : ' has'} a free seat.`],
  ['WATCH', t => t.state === 'running', () => 'Under way. Watching opens the client, too.'],
  ['STARTING', t => t.state === 'starting', () => 'Names, factions and tiers stay behind the glass until the game starts.'],
  ['PAUSED', t => t.state === 'paused', () => 'Both players agreed to stop. Both players remember it that way.']
];
function figure(t) {
  let i = 0; const n = t.teams.length, ffa = t.teams.every(x => x === 1) && n > 2;
  const sides = t.teams.map((c, k) => { const s = t.seats.slice(i, i + c); i += c; return '<span class="side">' + s.map((q, j) => {
    const left = ffa ? k >= n / 2 : n === 3 ? (k === 2 || (k === 1 && j === 1)) : k === n - 1;
    return chair(!q.taken ? 'free' : BOTS.has(q.name) ? 'bot' : 'taken', left ? -1 : 1, q.taken && !q.name ? 'fluted' : ''); }).join('') + '</span>'; });
  const taken = t.seats.filter(q => q.taken).length;
  return `<div class="figure n${t.seats.length}" role="img" aria-label="${esc(t.format)}: ${taken} of ${t.seats.length} seats taken">${sides.join(ffa ? '' : '<span class="v">v</span>')}</div>`;
}
const seatName = q => !q.taken ? '<span class="open">a free seat</span>' : q.name ? esc(q.name) + (BOTS.has(q.name) ? ' <span class="quiet">(bot)</span>' : '') : '<span class="fluted text">Player</span>';
const list = a => a.length < 2 ? a.join('') : a.slice(0, -1).join(', ') + ' and ' + a.at(-1);
function who(t) {
  if (t.teams.every(x => x === 1) && t.teams.length > 2) { const f = t.seats.filter(q => !q.taken).length; return list(t.seats.filter(q => q.taken).map(seatName).concat(f ? `<span class="open">${COUNT[f]} free seats</span>` : [])); }
  let i = 0; return t.teams.map(c => { const s = t.seats.slice(i, i + c); i += c; return list(s.map(seatName)); }).join('<span class="v">v</span>');
}
function slip(id, kind) {
  const on = S.slip === id, done = S.handed.has(id), addr = `<code>${esc(D.server.address)}</code>`;
  const what = kind === 'new' ? 'A new table' : `Table ${id}`;
  const body = done ? `<p class="lead">Handed over.</p><p>If nothing opened, the client is not installed. ${kind === 'watch' ? 'The game goes on without you, politely.' : 'Once you sit down, the seat turns solid on this page.'}</p>`
    : `<p class="lead">${what} opens in the game client.</p><p>This page only holds the door: the browser passes ${kind === 'new' ? 'your request' : 'the table number'} and ${addr} to the client installed on this computer. ${kind === 'watch' ? 'You get a chair at the wall.' : 'Then you can watch the table fill from here.'}</p>`;
  return `<div class="hand${on ? ' open' : ''}" id="slip-${id}"><div><div class="slip">${body}<div class="acts">${done ? '' : `<button class="press" data-hand="${id}">Open the client</button>`}<button class="press" data-slip="${id}">${done ? 'Close' : 'Not now'}</button></div></div></div></div>`;
}
function entry(t) {
  const ranked = t.kind === 'ranked', named = t.seats.every(q => q.name);
  const h = ranked && named ? who(t) : esc(t.name), w = ranked && named ? `${esc(t.name)}, ranked` : ranked ? `Ranked: ${who(t)}` : who(t);
  const facts = [esc(t.where), `<code>${esc(t.rules)}</code>`, t.minutes && t.state !== 'paused' ? (t.state === 'waiting' ? `open for ${t.minutes} min` : `${t.minutes} min in`) : '', t.spectators ? `${t.spectators} watching` : '', `table ${t.id}`].filter(Boolean).map(x => `<span>${x}</span>`).join(' · ');
  const act = t.state === 'waiting' ? `<button class="press round" data-slip="${t.id}" aria-expanded="${S.slip === t.id}" aria-controls="slip-${t.id}">Join<span class="vh"> ${esc(t.name)}</span></button>`
    : t.state === 'running' ? `<button class="press round" data-slip="${t.id}" aria-expanded="${S.slip === t.id}" aria-controls="slip-${t.id}">Watch<span class="vh"> table ${t.id}</span></button>`
    : t.state === 'starting' ? `<p class="tick" data-tick="${t.countdown_s}">${t.countdown_s}<small>seconds</small></p>` : '<span></span>';
  return `<article class="entry">${figure(t)}<div><h3>${h}</h3><p class="who">${w}</p><p class="facts">${facts}</p></div>${act}${t.state === 'waiting' || t.state === 'running' ? slip(t.id, t.state === 'running' ? 'watch' : 'join') : ''}</article>`;
}
function groups() {
  const hit = D.tables.filter(t => (S.format === 'All' || t.format === S.format) && (!S.free || t.state === 'waiting'));
  const pair = { JOIN: ['taken', 'free'], WATCH: ['taken', 'taken'], STARTING: ['taken', 'taken'], PAUSED: ['free', 'free'] };
  const html = GROUPS.map(([w, f, say]) => { const ts = hit.filter(f); if (!ts.length) return '';
    return `<section class="group${w === 'JOIN' ? '' : ' run'}"><div class="head">${word(w)}<div class="aside"><p>${say(ts.length)}</p>${w === 'JOIN' ? '<button class="press" data-slip="new" aria-controls="slip-new">Create a table</button>' : ''}</div></div>${w === 'JOIN' ? slip('new', 'new') : ''}${behind(pair[w].map((k, i) => chair(k, i ? -1 : 1)).join(''))}${ts.map(entry).join('')}</section>`; }).join('');
  return html || `<p class="empty" style="margin-top:50px">No ${S.format === 'All' ? 'table' : esc(S.format) + ' table'}${S.free ? ' has a free seat' : ''}. The hall is patient.</p>`;
}
const ladderOf = id => D.ladders.find(l => l.id === id);
function queueHTML() {
  const L = ladderOf(S.ladder), q = S.queue;
  if (!q) return `<div><div class="picks" role="group" aria-label="Ranked ladder">${D.ladders.filter(l => l.live).map(l => `<button data-pick="${l.id}" aria-pressed="${l.id === L.id}">${esc(l.name)}</button>`).join('')}</div>
    <p class="say">Ranked, ${esc(L.format)}, season ${L.season}. ${L.waiting ? `${cap(COUNT[L.waiting])} ${L.waiting > 1 ? 'players are' : 'player is'} waiting.` : 'Nobody is waiting.'} After ${L.bot_after_s} seconds without an opponent a bot sits down. Rules: <code>${esc(L.rules)}</code></p></div>
    <button class="dial" data-queue="start">Find<br>a game</button>`;
  const R = 50, C = 2 * Math.PI * R, ring = `<svg viewBox="-53 -53 106 106" aria-hidden="true"><circle r="${R}"/><circle r="${R}" id="ring" stroke-dasharray="${C}" stroke-dashoffset="${C}"/></svg>`;
  const duel = `<div class="duel">${chair('taken')}<span class="v">v</span>${chair(q.found ? (q.bot ? 'bot' : 'taken') : 'free', -1, q.found && !q.bot ? 'fluted' : '')}</div>`;
  if (!q.found) return `<div>${duel}<p class="say big">Waiting for an opponent</p><p class="say">${esc(L.name)}, ${esc(L.format)}, <code>${esc(L.rules)}</code>. A bot sits down at 1:00 if nobody else does. You may leave until then; nobody will know.</p><button class="press" data-queue="stop" style="margin-top:18px">Leave the queue</button></div>
    <div class="dial" role="timer" aria-label="Time in the queue">${ring}<div><span class="clock" id="clock">0:00</span><small>of ${L.bot_after_s} seconds</small></div></div>`;
  if (q.started) return `<div>${duel}<p class="say big">The client takes it from here</p><p class="say">Table opened on <code>${esc(D.server.address)}</code>. The result comes back to this page, the excuses do not.</p><button class="press" data-queue="stop" style="margin-top:18px">Back to the hall</button></div><span></span>`;
  return `<div>${duel}<p class="say big">${q.bot ? 'A bot sits down' : 'Somebody sits down'}</p><p class="say">${q.bot ? 'It has nowhere else to be.' : 'Who it is stays behind the glass until the game starts.'} Start within <span id="clock" class="mono">${L.accept_s}</span> seconds, or the seat goes back to the queue.</p><button class="press" data-queue="stop" style="margin-top:18px">Decline</button></div>
    <button class="dial" data-queue="go">${ring}<span>Start<br>the game</span></button>`;
}
function lobby() {
  const formats = ['All', ...new Set(D.tables.map(t => t.format))];
  return `${word('LOBBY', 'giant', 'h1')}<section class="queue" id="queue" aria-label="Ranked queue">${queueHTML()}</section>
  <div class="filters" role="group" aria-label="Tables shown">${formats.map(f => `<button data-format="${esc(f)}" aria-pressed="${f === S.format}">${esc(f === 'All' ? 'All tables' : f)}</button>`).join('')}<label><input type="checkbox" id="free"${S.free ? ' checked' : ''}><i></i>Only with a free seat</label></div>
  <div id="groups">${groups()}</div>
  <section class="group"><div class="head">${word('NOTES')}</div>${sign('¶')}<ul class="notes">${D.news.map(n => `<li><p class="quiet" style="margin:0">${cap(esc(n.type))}<br><time class="mono">${esc(n.date)}</time></p><div><h3>${esc(n.title)}</h3><p>${esc(n.text)}</p>${n.changes.length ? `<dl>${n.changes.map(c => `<div><dt>${cap(esc(c[0]))}</dt><dd>${esc(c[1])}</dd></div>`).join('')}</dl>` : ''}</div></li>`).join('')}</ul></section>`;
}

/* ---------- ladder ---------- */
const atTable = p => D.tables.find(t => t.state === 'running' && t.kind === 'ranked' && t.seats.some(q => q.name === p.name));
const pct = p => Math.round(p.wins / p.games * 100);
function chart(p, w) {
  const h = 176, l = 4, r = 92, t = 16, b = 14, ys = p.trend, lo = Math.min(...ys, p.rating - p.deviation), hi = Math.max(...ys, p.rating + p.deviation);
  const x = i => l + i * (w - l - r) / (ys.length - 1), y = v => t + (hi - v) / (hi - lo) * (h - t - b), e = x(ys.length - 1);
  const marks = D.bands.filter(k => k.low > lo && k.low < hi).map(k => `<path d="M0 ${r1(y(k.low))}H${w - r + 10}" stroke="var(--quiet)" stroke-width="1" stroke-dasharray="2 5"/><text x="0" y="${r1(y(k.low) - 6)}">${k.tier} from ${k.low}</text>`).join('');
  return `<svg width="${w}" height="${h}" role="img" aria-label="Rating over the last ten entries, from ${ys[0]} to ${p.rating}">${marks}<path d="M${ys.map((v, i) => r1(x(i)) + ' ' + r1(y(v))).join('L')}" fill="none" stroke="var(--accent)" stroke-width="3.5" stroke-linejoin="miter"/>
  <path d="M${r1(e)} ${r1(y(p.rating + p.deviation))}V${r1(y(p.rating - p.deviation))}M${r1(e - 7)} ${r1(y(p.rating + p.deviation))}h14M${r1(e - 7)} ${r1(y(p.rating - p.deviation))}h14" stroke="var(--ink)" stroke-width="1.5" fill="none"/><rect x="${r1(e - 6)}" y="${r1(y(p.rating) - 6)}" width="12" height="12" fill="var(--accent)"/>
  <text x="${r1(e + 16)}" y="${r1(y(p.rating + p.deviation) + 5)}">${p.rating + p.deviation}</text><text class="now" x="${r1(e + 16)}" y="${r1(y(p.rating) + 5)}">${p.rating}</text><text x="${r1(e + 16)}" y="${r1(y(p.rating - p.deviation) + 5)}">${p.rating - p.deviation}</text></svg>`;
}
function fold(p) {
  const L = ladderOf(S.ladder), verb = { W: 'Beat', L: 'Lost to', D: 'Drew with' }[p.last.result], on = atTable(p);
  return `<div class="fold"><figure><div class="chart"></div><figcaption>The last ten ratings. The bar is the ±${p.deviation} around today's.</figcaption></figure>
  <ul><li><b>${p.wins} won, ${p.losses} lost, ${p.draws} drawn.</b> ${pct(p)} % of ${num(p.games)} games won.</li>
  <li>${verb} <b>${esc(p.last.opponent)}</b>, ${esc(p.last.age)}${/^yesterday$/.test(p.last.age) ? '' : ' ago'}: ${sgn(p.last.change)}. Last five, newest right: <span class="form">${p.form.join('')}</span></li>
  <li><b>${esc(p.faction)}</b> in ${p.share} % of ${num(p.games)} games.</li>
  <li>${p.tier === 'unranked' ? `Unranked while the deviation is above ${D.threshold}.` : `${cap(p.tier)}, rank ${p.rank}${p.move ? `, ${p.move < 0 ? 'up' : 'down'} ${Math.abs(p.move)}` : ', unmoved'}.`} Rules: <code>${esc(L.rules)}</code>, season ${L.season}.</li>${on ? `<li>Playing now at table ${on.id}, with ${on.spectators} watching. <a href="#lobby">See the table</a></li>` : ''}</ul></div>`;
}
function row(p) {
  const top = p.rank && p.rank <= 3, open = S.open.has(p.name), mv = p.move ? `<small>${p.move < 0 ? 'up' : 'down'} ${Math.abs(p.move)}</small>` : '';
  const say = top ? `±${p.deviation}. ${num(p.wins)} won of ${num(p.games)} games, ${esc(p.faction)} in ${p.share} % of them.${atTable(p) ? ` Playing now at table ${atTable(p).id}.` : ''}` : `${num(p.games)} games, ${pct(p)} % won<br>last one ${sgn(p.last.change)}`;
  return `<li class="row ${top ? 'poster p' + p.rank : ''}${open ? ' open' : ''}" data-row="${esc(p.name)}">${top ? `<div class="word nth" aria-hidden="true"><span><i></i>${p.rank}</span></div>` : ''}<button class="rowbtn" aria-expanded="${open}"><span class="rk">${p.rank ?? '–'}${mv}</span><span class="nm${p.name.length > 12 ? ' long' : ''}">${esc(p.name)}${p.bot ? `<span class="bot">${chair('bot')}bot</span>` : ''}</span>${top ? '' : `<span class="say2">${say}</span>`}<span class="rt">${p.rating}</span><span class="dv">±${p.deviation}</span>${top ? `<span class="say2">${say}</span>` : ''}<span class="vh">${cap(p.tier)}</span></button><div class="em" aria-hidden="true">${emblemSVG(p.tier, 160, { live: true })}</div><div class="more"><div>${fold(p)}</div></div></li>`;
}
const TIERSAY = { gold: 'From 1500 to 1799. The part of the ladder where everybody is about to be platinum.', silver: 'From 1200 to 1499.', bronze: 'From 1000 to 1199.', unranked: `Deviation above ${D.threshold}: the server has an opinion, but would not bet on it.` };
function ladder() {
  const L = ladderOf(S.ladder);
  const picks = `<div class="picks ladders" role="group" aria-label="Ladder">${D.ladders.map(l => `<button data-pick="${l.id}" aria-pressed="${l.id === L.id}" class="${l.live ? '' : 'shut'}"><span${l.live || l.id === L.id ? '' : ' class="fluted text"'}>${esc(l.name)}</span>${l.live ? '' : '<span class="vh">, not open yet</span>'}</button>`).join('')}</div>`;
  let body;
  if (!L.live) body = `<p class="under">${cap(esc(L.format))}, <code>${esc(L.rules)}</code>. Not open yet.</p><p class="shutname fluted" aria-hidden="true">${esc(L.name)}</p><p class="intro" style="max-width:26em">Ladders rate single battles today. This one will rate whole games, and those take longer to finish than to argue about. It stays behind the glass until it opens.</p>`;
  else {
    const facts = `<p class="under">${cap(esc(L.format))}, season ${L.season}. ${L.players} players, ${COUNT[L.waiting]} waiting. Rules: <code>${esc(L.rules)}</code>, hash <code>${esc(L.hash)}</code></p>`;
    if (L.id === 'open-field') {
      const by = t => D.ladder.filter(p => p.rank > 3 && p.tier === t);
      const tier = (t, ps) => `<section class="group tier"><div class="head">${word(t.toUpperCase())}<div class="aside"><p>${TIERSAY[t]}</p></div></div>${behind(emblemSVG(t, 300, { line: 'currentColor' }))}${ps.length ? `<ol>${ps.map(row).join('')}</ol>` : '<div class="empty"><p>Nobody. Either everyone is better than this, or the unranked are being polite.</p></div>'}</section>`;
      body = `${facts}<div class="rows"><ol>${D.ladder.slice(0, 3).map(row).join('')}${by('platinum').map(row).join('')}</ol>${tier('gold', by('gold'))}${tier('silver', by('silver'))}${tier('bronze', by('bronze'))}${tier('unranked', D.unranked)}</div>`;
    } else {
      const ts = D.tables.filter(t => t.kind === 'ranked' && t.name === L.name);
      body = `${facts}<p class="figure-big">${L.players}</p><p class="intro" style="max-width:26em">players have a rating here. This prototype carries the standings of Open Field only, so the ${L.players} stay a number.</p>${ts.length ? `<section class="group"><div class="head">${word('NOW')}<div class="aside"><p>On this ladder at the moment.</p></div></div>${ts.map(entry).join('')}</section>` : ''}`;
    }
  }
  return word('LADDER', 'giant', 'h1') + picks + body;
}

/* ---------- wiki ---------- */
const BEAST = { light: { d1: '#0B2219', d2: '#143A2B', d3: '#23563F', d4: '#4C8568', butter: '#FFDDA0', persimmon: '#F2562B', rose: '#D93E63' }, dark: { d1: '#12382A', d2: '#1C4D3A', d3: '#2F6E54', d4: '#78B094', butter: '#FFDDA0', persimmon: '#F2562B', rose: '#D93E63' } };
const SRC = { wiki: 'Wiki', vcmi: 'VCMI', observation: 'Observation' };
function griffin() {
  const w = D.wiki, g = w.griffin, r = w.royal_griffin, q = w.quirk;
  const rows = [['Attack', u => u.attack], ['Defense', u => u.defense], ['Damage', u => u.damage.join('–')], ['Hit points', u => u.hit_points], ['Speed', u => u.speed], ['Growth a week', u => u.growth], ['Cost', u => u.cost.gold, 'gold'], ['Fight value', u => u.fight_value], ['AI value', u => u.ai_value]];
  const total = Object.values(D.rule_counts).reduce((a, b) => a + b, 0);
  return `${word('GRIFFIN', 'giant', 'h1')}<div class="beast" id="beast" role="img" aria-label="A seated griffin, wing raised, one talon lifted">${griffinSVG(BEAST[theme()])}</div><div class="beastroom"></div>
  <section class="first"><p class="intro">${esc(w.griffin_text)}</p><p class="quiet" style="margin-top:14px">${cap(esc(g.faction))}, level ${g.level}. Two hexes wide, flies, and is alive, which matters to some spells. Numbers from <code>base:faithful</code>.</p>
  <table class="stats"><thead><tr><th scope="col"><span class="vh">Value</span></th><th scope="col">${esc(g.name)}</th><th scope="col">${esc(r.name)}</th></tr></thead><tbody>${rows.map(([n, f, u]) => `<tr><th scope="row">${n}</th><td>${f(g)}${u ? `<small>${u}</small>` : ''}</td><td class="${String(f(g)) === String(f(r)) ? '' : 'up'}">${f(r)}${u ? `<small>${u}</small>` : ''}</td></tr>`).join('')}</tbody></table></section>
  <section class="able"><div><h3>Two retaliations a round</h3><p>The Griffin has one more than everybody else. <code>extra_retaliations, count = ${g.abilities[0].count}</code></p></div><div><h3>Any number of retaliations</h3><p>The Royal Griffin answers every attack as long as it lives. <code>unlimited_retaliations</code></p></div></section>
  <section class="group"><div class="head">${word('RULES')}<div class="aside"><p>Three of the project's ${num(total)} rules make this page true.</p></div></div>${sign('§')}${w.rules.map(u => { const cut = u.summary.search(/[.;] (?=[A-Z]|unl)/), first = cut > 0 ? u.summary.slice(0, cut + 1).replace(/;$/, '.') : u.summary;
    return `<article class="rule"><p class="id">${esc(u.id)}</p><div><h3>${esc(u.title)}</h3><p>${esc(first)}</p><p class="quiet">${cap(esc(u.status))}. ${cap(COUNT[u.sources.length])} sources.${u.quirks.length ? ' Quirk: ' + u.quirks.map(k => k === q.id ? `<a href="#griffin" data-jump="quirk">${esc(k)}</a>` : `<code>${esc(k)}</code>`).join(', ') + '.' : ''}</p>
    <details><summary>Full text and sources</summary><p>${esc(u.summary)}</p><ul class="src">${u.sources.map(s => `<li><span>${SRC[s.kind] || esc(s.kind)},<br>${esc(s.confidence)}</span><div>${esc(s.ref)}${s.url ? ` <a href="${esc(s.url)}" rel="noreferrer">Open the source</a>` : ''}</div></li>`).join('')}</ul></details></div></article>`; }).join('')}</section>
  <section class="group" id="quirk"><div class="head">${word('QUIRK')}<div class="aside"><p><code>${esc(q.id)}</code>, ${esc(q.stance)}</p></div></div>${sign('≠')}<div class="quirk"><div><h3>${esc(q.title)}</h3><p>${esc(q.text)}</p><p style="margin-top:12px">This page has no hero on it, so it concerns every Griffin above.</p></div><div id="profile">${profile()}</div></div></section>
  <section class="group"><div class="head">${word('MODS')}</div>${sign('[[')}<div class="mods"><p style="max-width:40em">A creature is data. This override gives the Griffin 30 hit points and a third retaliation; the ruleset gets a new hash, so nobody can call it the original.</p><pre class="code" tabindex="0"><code>${esc(w.override)}</code></pre><button class="press" data-copy>Copy the override</button></div></section>`;
}
function profile() {
  const q = D.wiki.quirk, on = S.profile === 'faithful' ? q.faithful : q.strict_fixed;
  return `<div class="line" role="group" aria-label="Profile" style="gap:4px;margin-left:-14px">${[['faithful', 'base:faithful'], ['strict', 'base:strict-fixed']].map(([k, n]) => `<button class="pick2" data-profile="${k}" aria-pressed="${S.profile === k}"><code>${n}</code></button>`).join('')}</div><p class="verdict">${on ? 'The quirk is on: no hero, no luck, whatever the card says.' : 'The quirk is off: luck works for whoever has some.'}</p><p><code>${esc(q.flag)} = ${on}</code></p>`;
}

/* ---------- kit ---------- */
function kit() {
  const T = [['unranked', `deviation above ${D.threshold}`, 'no shard yet'], ['bronze', 'from 1000', 'one shard'], ['silver', 'from 1200', 'three'], ['gold', 'from 1500', 'five'], ['platinum', 'from 1800', 'seven; the frame gives up']];
  const g = c => `<div class="${c}">${T.map(([t, a, b]) => `<div class="tierrow"><div><h3>${cap(t)}</h3><p>${a}<br>${b}</p></div><div class="sizes">${[16, 32, 64, 160].map(s => emblemSVG(t, s, { live: true, label: s === 160 ? t : '' })).join('')}</div></div>`).join('')}</div>`;
  const btn = `<div class="line"><button class="press main">Find a game</button><button class="press">Create a table</button><button class="press round">Join</button></div><p style="margin-top:20px">A <a href="#kit">link</a> is accent and underlined. What is chosen is inverted, never coloured:</p><div class="picks" style="margin-top:10px"><button aria-pressed="true">Open Field</button><button aria-pressed="false">Siege</button></div>`;
  return `${word('KIT', 'giant', 'h1')}<div class="parade" aria-hidden="true">${T.map(([t]) => emblemSVG(t, 240, { live: true })).join('')}</div><section class="grounds">${g('on-dark')}${g('on-light')}</section>
  <section class="kit2 group">${behind(chair('taken') + chair('bot', -1))}<div><h2>Buttons</h2>${btn}</div><div><h2>A panel</h2><div class="panel"><p class="lead">Table 415 opens in the game client.</p><p style="margin-top:8px">A slip of paper, put between two lines of the programme. Square, and always the colour the page is not.</p></div></div>
  <div><h2>The seat</h2><p style="margin-bottom:22px;max-width:30em">A chair looks like an h, so it is one. Sides face each other across a v.</p><div class="chips"><div>${chair('free')}<p>Free</p></div><div>${chair('taken')}<p>Taken, by whom is in the text</p></div><div>${chair('taken', 1, 'fluted')}<p>Taken, name withheld</p></div><div>${chair('bot')}<p>A bot, with a visor</p></div></div></div>
  <div><h2>Corners</h2><p class="lead">Paper and glass are cut square; only what a finger presses is round.</p><h2 style="margin-top:36px">Glass</h2><p>Reeded glass stands in front of what is not settled: withheld names, ladders that are not open, a tier until you look at it. The section you are in is the polished stripe in the sheet.</p></div></section>
  <section class="spec group">${sign('Aa')}<h2 class="kitl" style="margin-top:60px">Narrow shouts, wide speaks</h2>
  <div><p>Archivo 62 %, 800<br>names, ratings, titles</p><span class="cond" style="font-size:clamp(60px,8vw,150px);font-weight:800;line-height:.86">Quillon 2014</span></div><div><p>Archivo 86 to 118 %<br>sentences that lead</p><span class="lead">Everyone else gets one retaliation and has to make it count.</span></div><div><p>IBM Plex Sans<br>everything you read</p><span>Ratings carry over, certainty does not: every deviation is back at 350.</span></div><div><p>JetBrains Mono<br>ids, hashes, deviations</p><code>BAT-RET-003 · ±48 · ${esc(D.ladders[0].hash)}</code></div></section>
  <section class="ends"><p>Best at: a hall you recognise from across the room, where a name and a number are the event and the glass means “not yet known”.</p><p>It costs: space. A screen shows six players instead of twenty, the sheet takes a quarter of the desktop, and the glass needs WebGL.</p></section>`;
}

/* ---------- frame of the page ---------- */
const theme = () => S.theme === 'auto' ? VIEWS[S.view][2] : S.theme;
function imprint() {
  $('#imprint').innerHTML = `<div><strong>${esc(D.server.name)}</strong><p class="quiet">${D.server.online} online, ${D.server.games} games<br><span class="addr">Protocol ${D.server.protocol}</span></p></div><div class="themes" role="group" aria-label="Theme">${['auto', 'dark', 'light'].map(t => `<button data-theme-to="${t}" aria-pressed="${S.theme === t}">${cap(t)}</button>`).join('')}</div>`;
}
function colophon() {
  $('#colophon').innerHTML = `<div class="servers">${D.servers.map(s => `<div><h3>${esc(s.name)}</h3><p>${s.here ? 'You are here. ' : cap(esc(s.vouched)) + '. '}${s.online} online, ${s.games} games, protocol ${s.protocol}.<br><code>${esc(s.address)}</code><br>Server key <code>${esc(s.key)}</code></p></div>`).join('')}</div><p class="fine">${esc(D.note)} A fan project under GPL-2.0-or-later, not affiliated with the owner of Heroes of Might and Magic and not trying to look like it.</p>`;
}
function render(keep) {
  document.documentElement.dataset.view = S.view; document.documentElement.dataset.theme = theme();
  $('#view').innerHTML = ({ lobby, ladder, griffin, kit })[S.view]();
  $$('.spine a').forEach(a => a.dataset.to === S.view ? a.setAttribute('aria-current', 'page') : a.removeAttribute('aria-current'));
  imprint(); if (!keep) scrollTo(0, 0); layout(); charts(); if (S.queue) tick();
}
function charts() { $$('.row.open').forEach(r => { const p = D.ladder.concat(D.unranked).find(x => x.name === r.dataset.row), c = $('.chart', r); c.innerHTML = chart(p, Math.max(240, Math.floor(c.clientWidth))); }); }
window.setTheme = t => { S.theme = ['dark', 'light'].includes(t) ? t : 'auto'; if (S.view === 'griffin') render(true); else { document.documentElement.dataset.theme = theme(); imprint(); layout(); } };
function route() { const v = location.hash.slice(1); S.view = VIEWS[v] ? v : 'lobby'; S.slip = null; render(); }

/* ---------- interaction ---------- */
function refresh(id, html) { const el = $(id); if (el) { el.innerHTML = html; layout(); } }
function tick() {
  const q = S.queue; if (!q) return; const L = ladderOf(S.ladder), s = (Date.now() - q.at) / 1000, ring = $('#ring'), clock = $('#clock');
  const set = f => ring && ring.setAttribute('stroke-dashoffset', 2 * Math.PI * 50 * (1 - Math.min(1, f)));
  if (q.started) return;
  if (!q.found) { if (clock) clock.textContent = Math.floor(s / 60) + ':' + String(Math.floor(s % 60)).padStart(2, '0'); set(s / L.bot_after_s);
    if (s >= (L.waiting ? 14 : L.bot_after_s)) { S.queue = { at: Date.now(), found: true, bot: !L.waiting }; refresh('#queue', queueHTML()); } }
  else { const left = Math.ceil(L.accept_s - s); if (clock) clock.textContent = Math.max(0, left); set(1 - s / L.accept_s); if (left <= 0) { S.queue = null; refresh('#queue', queueHTML()); } }
}
setInterval(tick, 250);
setInterval(() => $$('.tick').forEach(e => { let n = +e.dataset.tick; if (n > 0) { n--; e.dataset.tick = n; e.firstChild.nodeValue = n; if (!n) $('small', e).textContent = 'starting'; } }), 1000);
document.addEventListener('click', e => {
  const b = e.target.closest('button, a[data-jump]'); if (!b) return; const d = b.dataset;
  if (d.themeTo) { setTheme(d.themeTo); $(`[data-theme-to="${d.themeTo}"]`)?.focus({ preventScroll: true }); }
  else if (d.pick) { S.ladder = d.pick; if (S.view === 'lobby') refresh('#queue', queueHTML()); else render(true); $(`[data-pick="${d.pick}"]`)?.focus({ preventScroll: true }); }
  else if (d.format) { S.format = d.format; $$('[data-format]').forEach(x => x.setAttribute('aria-pressed', x === b)); refresh('#groups', groups()); }
  else if (d.queue) { S.queue = d.queue === 'start' ? { at: Date.now() } : d.queue === 'go' ? { ...S.queue, started: true } : null; refresh('#queue', queueHTML()); tick(); $('#queue button')?.focus({ preventScroll: true }); }
  else if (d.slip) { const id = d.slip === 'new' ? 'new' : +d.slip, was = S.slip === id; $$('.hand').forEach(h => h.classList.toggle('open', !was && h.id === 'slip-' + id)); $$('[data-slip][aria-expanded]').forEach(x => x.setAttribute('aria-expanded', !was && x.dataset.slip === d.slip)); S.slip = was ? null : id; settle(); }
  else if (d.hand) { const id = d.hand === 'new' ? 'new' : +d.hand; S.handed.add(id); const h = $('#slip-' + id), t = D.tables.find(x => x.id === id); h.outerHTML = slip(id, id === 'new' ? 'new' : t.state === 'running' ? 'watch' : 'join'); $('#slip-' + id + ' button').focus({ preventScroll: true }); }
  else if (b.classList.contains('rowbtn')) { const r = b.closest('.row'), n = r.dataset.row, on = !S.open.has(n); on ? S.open.add(n) : S.open.delete(n); r.style.setProperty('--rowh', b.offsetHeight + 'px'); r.classList.toggle('open', on); b.setAttribute('aria-expanded', on); if (on) charts(); settle(); }
  else if (d.profile) { S.profile = d.profile; $('#profile').innerHTML = profile(); $(`[data-profile="${d.profile}"]`).focus({ preventScroll: true }); }
  else if (d.jump) { e.preventDefault(); $('#' + d.jump).scrollIntoView({ behavior: reduceMotion.matches ? 'auto' : 'smooth' }); }
  else if ('copy' in d) { navigator.clipboard?.writeText(D.wiki.override).catch(() => {}); b.textContent = 'Copied'; setTimeout(() => b.textContent = 'Copy the override', 1600); }
});
document.addEventListener('change', e => { if (e.target.id === 'free') { S.free = e.target.checked; refresh('#groups', groups()); } });

/* ---------- reeded glass ---------- */
const FRAG = `#version 300 es
precision highp float; out vec4 o;
uniform vec2 uC, uG, uPtr; uniform vec4 uA, uB; uniform vec3 uMilk, uB0, uB1;
uniform float uR, uPad, uP, uK, uT, uMode, uLay, uTop, uBs, uH, uDay;
uniform sampler2D uS, uN;
const vec3 EMBER = vec3(.46,.07,.12), PERS = vec3(.93,.27,.13), ROSE = vec3(.95,.33,.45), ORNG = vec3(1.,.52,.30), BUTT = vec3(1.,.84,.56);
vec3 fire(vec2 q) {
  float t = uT * .05;
  float a = sin(q.x * 6. + q.y * 2.6 + t * 2. + sin(q.y * 5. - t * 1.7) * 1.2);
  float b = sin(q.x * 17. - q.y * 4. - t * 3. + a);
  float s = q.y + a * .13 + b * .045;
  vec3 c = mix(EMBER, PERS, smoothstep(-.16, .12, s));
  c = mix(c, ROSE, smoothstep(.14, .40, s));
  c = mix(c, ORNG, smoothstep(.42, .62, s));
  return mix(c, BUTT, smoothstep(.60, .96, s));
}
float box(vec2 p, vec4 r) { return min(min(p.x - r.x, r.z - p.x), min(p.y - r.y, r.w - p.y)); }
void main() {
  vec2 p = vec2(gl_FragCoord.x, uC.y * uR - gl_FragCoord.y) / uR;
  if (p.x > uG.x || p.y > uG.y || p.y < uTop) { o = vec4(0.); return; }
  float n = floor(p.x / uP), u = (p.x / uP - n) * 2. - 1., c = (n + .5) * uP;
  float da = box(p, uA), db = box(p, uB);
  float pol = max(smoothstep(-.6, .6, da), smoothstep(-.6, .6, db) * uBs), on = 1. - pol;
  float lens = u * (.62 + .38 * u * u), bend = lens * uP * .5 * uK + uPtr.x * 9.;
  float m = clamp((p.y - uMilk.x) / (uMilk.y - uMilk.x), 0., 1.) * uMilk.z;
  float edge = uLay > .5 ? uG.y - p.y : (uMode > .5 ? p.x : uG.x - p.x), ew = uMode > .5 ? 4. : 11.;
  float cut = 1. - smoothstep(ew - .8, ew + .2, edge);
  bend += cut * (uLay > .5 ? 0. : -26. * (1. - edge / ew));
  float x0 = mix(p.x, c + bend, on);
  vec3 base;
  if (uMode < .5) { vec2 q = vec2(x0, p.y) / uH; if (uLay > .5) q.y = 1. - q.y * .95; base = fire(q); }
  else base = mix(uB0, uB1, p.y / uC.y);
  float sz = mix(uK * .9, 40., m), lod = mix(0., 3.6, m);
  vec2 sc = vec2(1. / (uC.x + 2. * uPad), 1. / uC.y);
  vec4 acc = vec4(0.); vec3 al = vec3(0.);
  for (int j = 0; j < 4; j++) {
    float of = (float(j) - 1.5) * .25 * sz + uPad;
    vec4 r = textureLod(uS, vec2(p.x + (x0 - p.x) * 1.07 + of, p.y) * sc, lod);
    vec4 g = textureLod(uS, vec2(x0 + of, p.y) * sc, lod);
    vec4 b = textureLod(uS, vec2(p.x + (x0 - p.x) * .93 + of, p.y) * sc, lod);
    acc.rgb += vec3(r.r, g.g, b.b) * .25; al += vec3(r.a, g.a, b.a) * .25;
  }
  vec3 col = base * (1. - al) + acc.rgb;
  if (uMode < .5) {
    col = mix(col, vec3(1., .82, .58), m * .72);
    col = mix(col, vec3(1., .93, .80), pol * .58);
    float ink = texture(uN, vec2(p.x + (x0 - p.x) * .14 * on + uPad, p.y) * sc).a;
    col = mix(col, vec3(.030, .085, .062), ink);
  }
  float lx = -.42 + uPtr.x * .34, amt = on * (1. - .66 * m);
  float shade = smoothstep(.62, 1., abs(u)), dark = uMode > .5 ? .34 : .40;
  col *= 1. - amt * shade * dark; col *= 1. - amt * .10 * u;
  float hl = exp(-pow((u - lx) / .10, 2.)), h2 = exp(-pow((u - .66) / .06, 2.));
  col += amt * (hl * (uMode > .5 ? .13 : .20) + h2 * .07) * mix(vec3(1.), vec3(1., .95, .85), 1. - uMode) * mix(1., .8, uDay);
  if (uMode < .5) { float ln = exp(-da * da / 1.6) + exp(-db * db / 1.6) * uBs; col = mix(col, vec3(1., .97, .9), min(.75, ln * .75)); }
  vec3 bottle = mix(vec3(.12, .36, .26), vec3(.72, .93, .82), pow(clamp(1. - edge / ew, 0., 1.), 1.6)); 
  float line = exp(-pow((edge - ew + .8) / .9, 2.));
  col = mix(col, mix(bottle, col, .25), cut * .92); col = mix(col, vec3(1., .98, .93), line * .8);
  col += (fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453) - .5) / 110.;
  o = vec4(clamp(col, 0., 1.), 1.);
}`;
function Glass(canvas, pad) {
  const gl = canvas.getContext('webgl2', { premultipliedAlpha: true, antialias: false }); if (!gl) return null;
  const sh = (t, s) => { const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x); if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(x)); return x; };
  const pr = gl.createProgram(); gl.attachShader(pr, sh(gl.VERTEX_SHADER, '#version 300 es\nvoid main(){vec2 p=vec2(gl_VertexID%2,gl_VertexID/2)*4.-1.;gl_Position=vec4(p,0.,1.);}')); gl.attachShader(pr, sh(gl.FRAGMENT_SHADER, FRAG)); gl.linkProgram(pr); gl.useProgram(pr);
  const loc = {}, U = (k, ...v) => { loc[k] ??= gl.getUniformLocation(pr, k); gl['uniform' + v.length + 'f'](loc[k], ...v); };
  const layer = unit => { const cv = document.createElement('canvas'), tex = gl.createTexture(); gl.activeTexture(gl.TEXTURE0 + unit); gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, unit ? gl.LINEAR : gl.LINEAR_MIPMAP_LINEAR);
    return { ctx: cv.getContext('2d'), begin() { const g = G; cv.width = Math.round((g.w + 2 * pad) * g.r); cv.height = Math.round(g.h * g.r); this.ctx.setTransform(g.r, 0, 0, g.r, pad * g.r, 0); return this.ctx; },
      end() { gl.activeTexture(gl.TEXTURE0 + unit); gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, cv); if (!unit) gl.generateMipmap(gl.TEXTURE_2D); } }; };
  const G = { w: 1, h: 1, r: 1, gl, U, size(w, h) { this.w = w; this.h = h; this.r = Math.min(2, devicePixelRatio || 1); canvas.width = Math.round(w * this.r); canvas.height = Math.round(h * this.r); },
    draw() { gl.viewport(0, 0, canvas.width, canvas.height); U('uC', this.w, this.h); U('uR', canvas.width / this.w); U('uPad', pad); gl.uniform1i(gl.getUniformLocation(pr, 'uS'), 0); gl.uniform1i(gl.getUniformLocation(pr, 'uN'), 1); gl.drawArrays(gl.TRIANGLES, 0, 3); } };
  G.scene = layer(0); G.nav = layer(1); return G;
}
let sheet = null, strip = null;
try { if (!solid) { sheet = Glass($('#sheet'), 90); strip = Glass($('#strip'), 60); } } catch (e) { console.error(e); sheet = null; }
if (!sheet) document.documentElement.classList.add('noglass');
const img = svg => { const i = new Image(); i.onload = () => { dirty = true; }; i.src = 'data:image/svg+xml,' + encodeURIComponent(svg); return i; };
const beasts = {}, medals = {}; let dirty = true, words = [], things = [], beast = null, lay = 0;
const root = document.documentElement, M = { px: 0, py: 0, tx: 0, ty: 0, A: null, At: null, B: [0, 0, 0, 0], bs: 0, bt: 0 };
const css = v => getComputedStyle(root).getPropertyValue(v).trim();

function layout() {
  const N = narrow.matches, vw = root.clientWidth;
  if (N) { const [, em] = VIEWS[S.view], f = Math.min((vw - 26) / em, 200), c = f * .687 * 1.3, top = 104; lay = Math.round(top + c * .56);
    const b = document.body.style; b.setProperty('--gf', f + 'px'); b.setProperty('--gtop', top + 'px'); b.setProperty('--lay', lay + 'px');
    if (S.view === 'griffin') b.setProperty('--beasth', Math.round(vw * 1.03) + 'px'); }
  const bs = $('#beast');
  if (bs) { const gw = $('.word.giant').getBoundingClientRect(), t = gw.top + scrollY, h = gw.height, m = $('#main').getBoundingClientRect();
    if (N) { const w = vw * 1.02; Object.assign(bs.style, { width: w + 'px', height: w * 1230 / 1060 + 'px', left: -vw * .035 + 'px', top: t + h * .52 + 'px' }); }
    else { const w = vw * .5; Object.assign(bs.style, { width: w + 'px', height: w * 1230 / 1060 + 'px', left: -m.left - vw * .008 + 'px', top: t + h * .60 + 'px' }); } }
  if (sheet) { const H = N ? lay : innerHeight, W = N ? vw : Math.round($('#sheet').getBoundingClientRect().width); if (sheet.w !== W || sheet.h !== H) sheet.size(W, H); }
  if (strip && S.view === 'ladder') { const r = $('#strip').getBoundingClientRect(); if (strip.w !== r.width || strip.h !== r.height) strip.size(r.width, r.height); }
  $$('.row').forEach(r => r.style.setProperty('--rowh', $('.rowbtn', r).offsetHeight + 'px'));
  measure(); navLayer(); dirty = true; kick();
}
function measure() {
  words = $$(".word > span").filter(s => s.offsetParent).map(s => { const i = $('i', s).getBoundingClientRect(); return { t: s.textContent, x: i.left, y: i.bottom + scrollY, f: parseFloat(getComputedStyle(s).fontSize), sy: +getComputedStyle(s).getPropertyValue("--sy") || 1.3 }; });
  things = narrow.matches ? [] : $$('.behind svg').map(e => { const r = e.getBoundingClientRect(), key = e.outerHTML.length + (e.getAttribute('class') || '') + e.innerHTML.slice(0, 90), k = key + theme();
    medals[k] ??= img(e.outerHTML.replace('<svg', `<svg xmlns="http://www.w3.org/2000/svg" color="#FFEFC9" ${e.classList.contains('chair') ? 'width="240" height="432"' : ''}`).replace(/xmlns="[^"]+" (?=color)/, m => m).replace(/( xmlns="[^"]+")(.*?) xmlns="[^"]+"/, '$1$2')); return { im: medals[k], x: r.left, y: r.top + scrollY, w: r.width, h: r.height }; });
  const b = $('#beast'); beast = b ? b.getBoundingClientRect() : null; if (beast) beast = { x: beast.left, y: beast.top + scrollY, w: beast.width, h: beast.height };
}
const type = (c, w, f) => { c.font = `${w} ${f}px Archivo`; c.fontStretch = 'extra-condensed'; c.textBaseline = 'alphabetic'; };
function navLayer() {
  if (!sheet) return; const c = sheet.nav.begin(); c.fillStyle = '#000';
  $$('.spine a').forEach(a => { const i = $('i', a).getBoundingClientRect(); type(c, 700, parseFloat(getComputedStyle(a).fontSize)); c.fillText(a.textContent, i.left, i.bottom); });
  sheet.nav.end(); const cur = $('.spine a[aria-current]'); if (cur) { M.At = rectOf(cur); M.A ??= M.At.slice(); }
}
const rectOf = a => { const r = a.getBoundingClientRect(); return narrow.matches ? [r.left, -9, r.right, r.bottom + (narrow.matches ? 0 : 0)] : [-9, r.top, sheet.w + 9, r.bottom]; };
function drawSheet(t) {
  const N = narrow.matches, y0 = scrollY, H = sheet.h;
  if (dirty || y0 !== M.sy) { M.sy = y0; const c = sheet.scene.begin();
    words.forEach(w => { const y = w.y - y0; if (y < -20 || y - w.f > H) return; c.save(); c.translate(w.x, y); c.scale(1, w.sy); type(c, 800, w.f); const g = c.createLinearGradient(0, -w.f * .7, 0, 0); g.addColorStop(0, '#FFF6DF'); g.addColorStop(1, '#FFE3AE'); c.fillStyle = g; c.fillText(w.t, 0, 0); c.restore(); });
    things.forEach(b => { const y = b.y - y0; if (y > H || y + b.h < 0 || !b.im.naturalWidth) return; c.drawImage(b.im, b.x, y, b.w, b.h); });
    if (beast) { const th = theme(), im = beasts[th] ??= img(griffinSVG(BEAST[th])); if (im.complete && im.naturalWidth) c.drawImage(im, beast.x, beast.y - y0, beast.w, beast.h); }
    sheet.scene.end(); }
  const nt = N ? 0 : links0(), U = sheet.U, gh = N ? Math.max(56, lay - y0) : H, p = N ? sheet.w / Math.round(sheet.w / 17) : sheet.w / Math.round(sheet.w / 25);
  U('uMode', 0); U('uLay', N ? 1 : 0); U('uG', sheet.w, gh); U('uTop', 0); U('uP', p); U('uK', N ? 2.1 : 2.15); U('uT', t); U('uH', N ? lay : H); U('uDay', theme() === 'light' ? 1 : 0);
  U('uPtr', M.px, M.py); U('uA', ...M.A || [0, 0, 0, 0]); U('uB', ...M.B); U('uBs', M.bs); if (N) U('uMilk', 92, 56, 1.16); else U('uMilk', nt - 130, nt + 6, 1);
  U('uB0', 0, 0, 0); U('uB1', 0, 0, 0); sheet.draw();
}
const links0 = () => $('.spine a').getBoundingClientRect().top;
const rgb = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16) / 255);
function drawStrip(t) {
  const rows = $('.rows'), day = theme() === 'light', U = strip.U; const r = rows ? rows.getBoundingClientRect() : { top: 1e5, bottom: 1e5 };
  const c = strip.scene.begin(), left = innerWidth && $('#strip').getBoundingClientRect().left;
  if (rows) $$('.em .emblem', rows).forEach(e => { const b = e.getBoundingClientRect(); if (b.bottom < -10 || b.top > strip.h + 10) return; const k = e.classList[1], key = k + (day ? 'L' : 'D'), im = medals[key] ??= img(emblemSVG(k, 320, { id: 'x' + key, line: day ? '#4E6257' : '#A3B5A8' })); if (im.complete && im.naturalWidth) c.drawImage(im, b.left - left, b.top, b.width, b.height); });
  strip.scene.end();
  U('uMode', 1); U('uLay', 0); U('uG', strip.w, Math.min(strip.h, r.bottom)); U('uTop', Math.max(0, r.top)); U('uP', strip.w / Math.round(strip.w / 10.4)); U('uK', 2); U('uT', t); U('uH', strip.h); U('uDay', day ? 1 : 0); U('uPtr', M.px * .6, M.py); U('uA', -99, -99, -98, -98); U('uB', -99, -99, -98, -98); U('uBs', 0); U('uMilk', 1e6, 1e6 + 1, 0);
  U('uB0', ...rgb(day ? '#F3D9C0' : '#17392C')); U('uB1', ...rgb(day ? '#F7E6C8' : '#3A2A20')); strip.draw();
}
let last = 0, until = 0;
function settle() { until = performance.now() + 700; setTimeout(() => { measure(); dirty = true; }, 420); kick(); }
function kick() { until = Math.max(until, performance.now() + 120); }
function frame(now) {
  requestAnimationFrame(frame); if (!sheet) return;
  const calm = reduceMotion.matches; if (calm && !dirty && scrollY === M.sy && now > until) return; if (!calm && now - last < 24) return; last = now;
  if (now < until) { measure(); dirty = true; }
  const e = calm ? 1 : .12; M.px += (M.tx - M.px) * e; M.bs += (M.bt - M.bs) * (calm ? 1 : .22); if (M.A && M.At) M.A = M.A.map((v, i) => Math.abs(M.At[i] - v) < .3 ? M.At[i] : v + (M.At[i] - v) * (calm ? 1 : .2));
  const t = calm ? 4 : now / 1000; drawSheet(t); if (strip && S.view === 'ladder') drawStrip(t); dirty = false;
}
$$('.spine a').forEach(a => { a.prepend(document.createElement('i')); const on = () => { if (sheet && !a.hasAttribute('aria-current')) { M.B = rectOf(a); M.bt = 1; kick(); } }, off = () => { M.bt = 0; kick(); }; a.addEventListener('pointerenter', on); a.addEventListener('focus', on); a.addEventListener('pointerleave', off); a.addEventListener('blur', off); });
if (!reduceMotion.matches) addEventListener('pointermove', e => { M.tx = (e.clientX / innerWidth) * 2 - 1; }, { passive: true });
document.addEventListener('pointerover', e => { if (e.target.closest?.('.row')) kick(); });
addEventListener('scroll', () => { dirty = true; }, { passive: true });
let rz; addEventListener('resize', () => { clearTimeout(rz); rz = setTimeout(() => { layout(); charts(); }, 60); });
addEventListener('hashchange', route);

/* the same glass for small things: an SVG displacement whose map is one flute, repeated */
(() => { const W = 1600, P = 9, c = document.createElement('canvas'); c.width = W; c.height = 1; const x = c.getContext('2d'); for (let i = 0; i < W; i++) { x.fillStyle = `rgb(${Math.round((i % P) / (P - 1) * 255)},128,0)`; x.fillRect(i, 0, 1, 1); }
  const f = (id, k, amp) => `<filter id="${id}" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB" primitiveUnits="userSpaceOnUse"><feImage href="${c.toDataURL()}" x="0" y="0" width="${W * k}" height="400" preserveAspectRatio="none" result="m"/><feDisplacementMap in="SourceGraphic" in2="m" scale="${amp * k}" xChannelSelector="R" yChannelSelector="G"/></filter>`;
  $('#filters').innerHTML = f('flute', .8, 9) + f('flute-text', .62, 3.6) + f('flute-big', 2.6, 6); })();

colophon(); route(); requestAnimationFrame(frame);
document.fonts.load('800 100px Archivo').then(() => document.fonts.ready).then(() => { layout(); charts(); });
