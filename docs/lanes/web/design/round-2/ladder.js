/* Height is a rating. The mast is one shaft of light with the scale on it; a player is a lamp on the mast, and the lamp's
   beam opens to the ±: at the wall it covers exactly the ratings the hall still thinks possible. The ladder, a player's
   history, a bot's lineage, the tiers and a closed season are all the same mast. */
'use strict';
{
const D = H.D, { $, $$, esc, num, icon } = H, F = v => +v.toFixed(1), BANDS = [...D.bands].reverse(), TOP = BANDS[0].low + 350, START = D.start.rating, NEW = H.rating(START, D.start.deviation);   // platinum first; the hall's operator sets the bands and the start
/* The lowest tier has no floor: a scale that shows it puts its emblem on the scale's own foot. */
const footOf = R => Math.floor((Math.min(BANDS.at(-2).low - 120, ...R.map(p => p.rating)) - 40) / 50) * 50, bandsTo = lo => BANDS.map((b, i) => i === BANDS.length - 1 ? { ...b, low: lo } : b), within = (lo, hi) => BANDS.filter(b => b.low > lo && b.low < hi), reach = i => !i ? `${BANDS[0].low} and up` : i === BANDS.length - 1 ? `below ${BANDS[i - 1].low}` : `${BANDS[i].low} to ${BANDS[i - 1].low - 1}`;
const link = n => '#player/' + encodeURIComponent(n), day = D.stats.ladders['open-field'].attacker;
const count = n => ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven', 'twelve'][n] ?? num(n);

/* ---- the scale ---- */
/* Pool adjacent violators: items keep their order and stay as near to their heights as their sizes let them. {y, up, down, fixed} */
function settle(items) {
  const blocks = []; let off = 0;
  items.forEach((it, i) => {
    if (i) off += items[i - 1].down + it.up; const w = it.fixed ? 1e6 : 1; let b = { s: (it.y - off) * w, w, n: 1 }; it.off = off;
    while (blocks.length && blocks.at(-1).s / blocks.at(-1).w > b.s / b.w) { const a = blocks.pop(); b = { s: a.s + b.s, w: a.w + b.w, n: a.n + b.n }; }
    blocks.push(b);
  });
  let k = 0; for (const b of blocks) for (let j = 0; j < b.n; j++, k++) items[k].at = b.s / b.w + items[k].off;
}
/* Rating to height, S px a point. A stretch longer than `fold` with nobody and nothing on it is folded: its middle takes 30 px. */
function scale(marks, { hi, lo, S, y0, fold = 1e9 }) {
  const m = [...new Set([hi, ...marks, lo])].filter(r => r <= hi && r >= lo).sort((a, b) => b - a), K = [[hi, y0]], folds = [];
  for (let i = 1; i < m.length; i++) {
    const a = m[i - 1], b = m[i], y = K.at(-1)[1];
    if (a - b > fold) { const k = 34; K.push([a - k, y + k * S], [b + k, y + k * S + 30], [b, y + 2 * k * S + 30]); folds.push({ y: y + k * S + 15, n: a - b, a, b }); } else K.push([b, y + (a - b) * S]);
  }
  const y = r => { if (r >= hi) return y0 - (r - hi) * S; for (let i = 1; i < K.length; i++) if (r >= K[i][0]) { const [a, ya] = K[i - 1], [b, yb] = K[i]; return ya + (a - r) / (a - b) * (yb - ya); } return K.at(-1)[1] + (lo - r) * S; };
  return { y, folds, foot: K.at(-1)[1], folded: r => folds.some(f => r < f.a - 34 && r > f.b + 34) };
}

/* ---- the mast ---- */
const DEFS = `<filter id="la-soft" x="-5%" y="-5%" width="110%" height="110%"><feGaussianBlur stdDeviation="7 7"/></filter><linearGradient id="la-shaft"><stop offset="0" class="la-s0" stop-opacity="0"/><stop offset=".34" class="la-s0" stop-opacity=".5"/><stop offset=".5" class="la-s1" stop-opacity=".95"/><stop offset=".66" class="la-s2" stop-opacity=".5"/><stop offset="1" class="la-s2" stop-opacity="0"/></linearGradient>
  <radialGradient id="la-halo"><stop offset="0" class="la-c0" stop-opacity=".85"/><stop offset=".3" class="la-c1" stop-opacity=".34"/><stop offset="1" class="la-c2" stop-opacity="0"/></radialGradient>`;
/* A lamp's beam. Every lamp has the same light: a sure one throws it far and narrow, a doubtful one spreads it over the heights
   it might have and gets nowhere. Lit (.hot), it reaches the wall and marks the ratings it covers. */
const cone = (ax, L, y, r, d, g, m = 7) => {
  const k = Math.min(1, (31 / d) ** .8), l = L * k, fan = l => Array.from({ length: m }, (_, i) => c(1 - i * .84 / (m - 1), l, +((2.1 + i * .3 * 6 / m) / m).toFixed(3))).join(''), c = (f, l, o) => `<path d="M${ax} ${F(y(r))}L${F(ax - l)} ${F(y(r + d * f))}V${F(y(r - d * f))}Z" opacity="${o}"/>`, G = (id, l) => `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${ax}" y1="0" x2="${F(ax - l)}" y2="0"><stop offset="0" class="la-c0"/><stop offset=".25" class="la-c1" stop-opacity=".72"/><stop offset=".7" class="la-c2" stop-opacity=".34"/><stop offset="1" class="la-c2" stop-opacity="0"/></linearGradient>`;
  return `<defs>${G(g, l)}${G(g + 'h', L * 1.5)}</defs><g class="la-cone" style="--k:${k.toFixed(2)}" fill="url(#${g})">${fan(l)}</g><g class="la-cone full${m > 9 ? ' soft' : ''}" fill="url(#${g}h)">${fan(L)}</g>`;
};
const lamp = (x, y, r, bot, cl = '') => `<g class="la-lamp ${cl}" transform="translate(${F(x)} ${F(y)})"><circle class="hal" r="${r * 4.2}"/><polygon points="${H.hexPts(0, 0, r)}"/>${bot ? `<path d="M${-r * .48} ${-r * .18}h${r * .96}v${r * .36}h${-r * .96}z"/>` : ''}<circle class="hit" r="${Math.max(13, r + 5)}"/></g>`;
/* o: ax the mast's x, L the beams' length, sc the scale, h the height, W the width, lamps [{n, r, d, bot, size, tag}], rungs [{low, tier}], x0/x1 how far a rung reaches, nums: the scale's numerals */
let uid = 0;
function mast(o) {
  const { ax, L, sc, h, W, lamps, y0 = 0, foot = sc.foot + 14, wall = ax - L } = o, id = 'la' + ++uid, y = sc.y; let s = '', t = '';
  for (let r = Math.ceil(o.lo / 50) * 50; r <= TOP && y(r) > y0 + 8; r += 50) if (!sc.folded(r)) { const big = r % 100 === 0; t += `<path d="M${wall} ${F(y(r))}h${big ? -9 : -5}"/>`; if (big && o.nums && !(o.rungs || []).some(b => b.low === r || r - b.low === 100 && y(b.low) - y(r) < 84)) s += `<text x="${wall - 14}" y="${F(y(r) + 4.5)}">${r}</text>`; }
  const cut = sc.folds.map(f => `<g class="la-fold"><path class="gap" d="M${ax - 20} ${F(f.y + 9)}L${ax + 20} ${F(f.y - 1)}V${F(f.y - 9)}L${ax - 20} ${F(f.y + 1)}z"/><path d="M${ax - 15} ${F(f.y + 8)}L${ax + 15} ${F(f.y - 0)}M${ax - 15} ${F(f.y)}L${ax + 15} ${F(f.y - 8)}"/>${o.nums ? `<text x="${ax - 22}" y="${F(f.y + 4.5)}">${f.n} points, nobody</text>` : o.fx ? `<text class="la-fs" x="${o.fx}" y="${F(f.y + 1)}">${f.n} points, nobody</text>` : ''}</g>`).join('');
  return `<svg class="la-mast" width="${W}" height="${F(h)}" aria-hidden="true"><defs>${DEFS}    <linearGradient id="${id}m" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="${F(Math.min(.5, 90 / h) * 100)}%" stop-color="#fff"/><stop offset="${F(Math.max(.5, 1 - 60 / h) * 100)}%" stop-color="#fff"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient><clipPath id="${id}t"><rect y="2" width="${W}" height="${F(h)}"/></clipPath><mask id="${id}k" maskUnits="userSpaceOnUse" x="0" y="0" width="${W}" height="${F(h)}"><rect y="${y0}" width="${W}" height="${F(foot - y0)}" fill="url(#${id}m)"/></mask></defs>
    ${(o.rungs || []).map(b => `<path class="la-rung t-${b.tier}" d="M${o.x0} ${F(y(b.low))}H${o.x1}"/>`).join('')}
    <g clip-path="url(#${id}t)">${lamps.map((p, i) => p.d ? `<g data-n="${esc(p.n)}">${cone(ax, L, y, p.r, p.d, id + 'c' + i, o.even ? 16 : 7)}</g>` : '').join('')}</g>
    <g mask="url(#${id}k)"><rect class="la-glow" x="${ax - 26}" y="${y0}" width="52" height="${F(foot - y0)}"/><rect class="la-core" x="${ax - 1.75}" y="${y0}" width="3.5" height="${F(foot - y0)}"/>${o.nums ? `<g class="la-ticks"><path d="M${wall} ${y0}V${F(foot)}"/>${t}</g>` : ''}</g>${cut}
    <g class="la-wires"></g>${s ? `<g class="la-nums">${s}</g>` : ''}
    ${lamps.map(p => `<g class="la-at" data-n="${esc(p.n)}">${lamp(ax, y(p.r), p.size, p.bot, p.cl)}${p.d && o.nums ? `<g class="la-ends"><path d="M${wall - 1} ${F(Math.max(2, y(p.r + p.d)))}V${F(y(p.r - p.d))}"/><text x="${wall + 7}" y="${F(Math.max(2, y(p.r + p.d)) + 5)}">${p.r + p.d}</text><text x="${wall + 7}" y="${F(y(p.r - p.d) + 5)}">${p.r - p.d}</text></g>` : ''}</g>`).reverse().join('')}</svg>`;
}
const wire = (x, y, x2, y2, n = '', f = .42) => `<path data-n="${esc(n)}" d="M${F(x)} ${F(y)}h${F((x2 - x) * .12)}C${F(x + (x2 - x) * f)} ${F(y)} ${F(x2 - (x2 - x) * f)} ${F(y2)} ${F(x2)} ${F(y2)}"/>`;
const station = (b, y, z, n, x = 0) => `<div class="la-st" style="left:${x}px;top:${F(y - z * 1.08)}px">${H.emblem(b.tier, z, true)}<p><b class="tight">${H.cap(b.tier)}</b><span class="num">${b.tier === BANDS.at(-1).tier ? reach(BANDS.length - 1) : `from ${b.low}`}</span>${n == null ? '' : `<span>${n ? H.plural(n, 'player') : 'nobody'}</span>`}</p></div>`;

/* ---- one player in words: the panel beside the ladder, and the opened row ---- */
const RES = { W: 'Beat', L: 'Lost to', D: 'Drew with' };
const resets = h => h.reduce((a, x, i) => (i && x[2] - h[i - 1][2] > 60 && a.push(i), a), []);
const ms = d => Date.parse(d), dayOf = d => H.date(d).replace(/ 20\d\d$/, '');
/* The log and the opponents of a sample player can hold more games than he has played: never print those. */
const logOf = p => p.log.slice(0, Math.min(p.log.length, p.games));
function opponentsOf(p) {
  const all = Object.values(D.standings).reduce((n, s) => n + (s?.find(q => q.name === p.name)?.games || 0), p.games);
  if (p.opponents.reduce((n, o) => n + o[2], 0) <= all) return [p.opponents, false];
  const m = {}; for (const g of logOf(p)) { const o = m[g.opponent] ??= [g.opponent, 0, 0]; o[2]++; if (g.result === 'W') o[1]++; } return [Object.values(m).sort((a, b) => b[2] - a[2] || b[1] - a[1]).slice(0, 5), true];
}
function spark(p, w, h) {
  const H0 = p.history, a = ms(H0[0][0]), b = ms(H0.at(-1)[0]), v = H0.map(x => x[1]), lo = Math.min(...v) - 12, hi = Math.max(...v) + 12, X = d => F(4 + (ms(d) - a) / (b - a) * (w - 12)), Y = r => F(6 + (hi - r) / (hi - lo) * (h - 12)), pk = p.rank && p.peak, cut = resets(H0)[0];
  return `<svg class="la-spark" viewBox="0 0 ${w} ${h}" role="img" aria-label="Rating since ${H.date(H0[0][0])}: from ${v[0]} to ${p.rating}">${cut ? `<path class="cut" d="M${X(H0[cut][0])} 0V${h}"/>` : ''}<polyline points="${H0.map(x => X(x[0]) + ',' + Y(x[1])).join(' ')}"/>${pk ? `<polygon class="pk" points="${H.hexPts(X(pk[0]), Y(pk[1]), 5)}"/>` : ''}<polygon points="${H.hexPts(X(H0.at(-1)[0]), Y(p.rating), 5)}"/></svg>`;
}
const side = (p, k) => { const [w, n] = p.sides[k]; return `${w} of ${num(n)} won${n ? `, ${H.pct(w, n).replace(' ', '\u00a0')}` : ''}`; };
function facts(p, l) {
  const full = H.who(p.name), home = l.id === 'open-field', last = p.last, g = full && logOf(full).find(x => x.ladder === l.name && x.opponent === last.opponent);
  const more = home ? `<div><dt>Attacking</dt><dd>${side(p, 'attack')}</dd></div><div><dt>Defending</dt><dd>${side(p, 'defend')}</dd></div>${p.rank ? `<div><dt>Peak</dt><dd><span class="num">${p.peak[1]}</span> on ${H.date(p.peak[0])}</dd></div>` : ''}`
    : full ? `<div><dt>Open Field</dt><dd>${full.rank ? `Rank ${full.rank}, ` : 'No rank, '}${H.rating(full.rating, full.deviation)}</dd></div>` : '';
  return `${home ? `<figure class="la-fig">${spark(p, 292, 84)}</figure>` : ''}
    <dl class="la-dl"><div><dt>Record</dt><dd>${num(p.wins)} won, ${num(p.losses)} lost${p.draws ? `, ${p.draws} drawn` : ''} of ${H.plural(p.games, 'game')}</dd></div>${more}
    <div><dt>Last game</dt><dd>${RES[last.result]} ${H.name(last.opponent)}, ${H.delta(last.change)}, ${H.ago(last.age)}${g ? `. <a href="#replay/${g.id}">Replay</a>` : ''}</dd></div></dl>
    <a class="btn" href="${link(p.name)}">${esc(p.name)}'s page</a>`;
}
const span = p => p.deviation > D.threshold ? `Ranked from \u00b1${D.threshold} down, so not yet.` : `So most likely between ${p.rating - p.deviation} and ${p.rating + p.deviation}.`;
const panel = (p, l, x) => `${x ? `<button class="la-x" aria-label="Close">${icon('x')}</button>` : ''}<div class="la-who">${H.emblem(p.tier, 78, true)}<div><p class="fine">${p.rank ? `Rank ${p.rank}` : 'No rank'}, ${p.tier}</p><h2>${H.name(p.name, false)}</h2></div></div>
  <p class="la-big num">${p.rating}<span class="dev">\u00b1${p.deviation}</span></p><p class="fine">${span(p)}</p>${facts(p, l)}`;

/* ---- the ladder ---- */
const beam = d => `<i class="la-beam" style="--l:${Math.min(1, (31 / d) ** .8).toFixed(3)};--h:${F(H.clamp(d / 4.5, 5, 20))}px"></i>`;
const row = (p, i) => `<li class="la-row${p.rank < 4 ? ' r' + p.rank : ''}" data-n="${esc(p.name)}"><div class="la-r">${beam(p.deviation)}<span class="rk num">${p.rank ?? ''}</span>${H.move(p.move)}<button class="nm" aria-expanded="false">${H.name(p.name, false)}</button><span class="rt num">${p.rating}</span><span class="pm num">\u00b1${p.deviation}</span>${H.emblem(p.tier, 16, true)}${H.form(p.form)}<span class="ch">${H.delta(p.last.change)}</span><span class="age">${H.ago(p.last.age)}</span>${icon('more', 'mo')}</div></li>`;
const HEADS = '<p class="la-r la-heads" aria-hidden="true"><span class="rk"></span><span class="mv"></span><span></span><span class="rt">Rating</span><span class="pm">\u00b1</span><span class="em"></span><span class="form">Last five</span><span class="ch">Last game</span><span class="age"></span><span></span></p>';
const geo = W => W >= 1240 ? { k: 'wide', ax: 306, L: 112, z: 104, row: 358, right: W - 326 } : W >= 660 ? { k: 'mid', ax: 244, L: 62, z: 90, row: 296, right: W } : { k: 'small', ax: 24, L: 22, z: 60, row: 58, right: W };

H.screen('ladder', {
  title: a => (H.ladder(a) || D.ladders[0]).name, theme: 'dark', light: { at: [.2, .5], dim: .5, cold: { at: [.88, .55], dim: .8 } }, lightPhone: { at: [.1, .62], dim: .46 },
  html(arg) {
    const l = H.ladder(arg) || D.ladders[0], all = l.live ? H.standings(l.id) : [], R = all.filter(p => p.rank), U = all.filter(p => !p.rank);
    const seg = D.ladders.map(x => `<a href="#ladder${x.id === 'open-field' ? '' : '/' + x.id}"${x === l ? ' aria-current="page"' : ''}>${esc(x.name)}${x.live ? '' : '<small><span class="la-w">not open yet</span><span class="la-n" aria-hidden="true">later</span></small>'}</a>`).join('');
    const facts = l.live ? `${esc(l.format)}, season ${l.season}. ${H.cap(count(R.length))} ranked${U.length ? `, ${count(U.length)} not yet` : ''}; ${l.waiting ? count(l.waiting) : 'nobody'} waiting in the queue.` : `${esc(l.format)}. Not open yet.`;
    return `<div class="page top la-page"><header class="la-head"><div class="la-v"><h1${l.name.length > 12 ? ' class="la-long"' : ''}>${esc(l.name)}</h1><p class="lead">${facts}</p></div>
      <div class="la-act la-v">${l.live ? `<a class="btn go" href="#queue">Queue for ${esc(l.name)}</a>` : '<button class="btn go" disabled>Not open yet</button>'}<p><a href="#tiers">What the emblems mean</a><a href="#season/2">Closed seasons</a></p><p class="la-rules">Rules <code>${esc(l.rules)}</code>${l.hash ? `, <code>${esc(l.hash)}</code>` : ''}</p></div>
      <nav class="seg la-seg" aria-label="Ladders">${seg}</nav></header>
      <section class="la-stage ${l.live ? 'true' : 'dark'}" aria-label="Standings of ${esc(l.name)}"><div class="la-pole"></div>${l.live ? `<div class="la-list"><p class="la-key">The longer and narrower the beam under a name, the surer the rating.</p>${HEADS}<ol>${R.map(row).join('')}</ol></div><aside class="la-side" aria-live="polite"></aside>`
      : `<div class="la-list la-none"><h2>The mast is up. The lamps are still in the box.</h2><p>${esc(l.name)} will rate whole games, ${esc(l.format.split(' ')[0])}: map, towns, heroes and every battle on the way. Nobody stands here because nobody can, so there is nobody to be impressed by.</p>
        <dl class="la-dl"><div><dt>Will rate</dt><dd>${esc(l.format)}, rules <code>${esc(l.rules)}</code></dd></div><div><dt>Tiers</dt><dd>The four of the other ladders, at the same heights</dd></div><div><dt>Starts at</dt><dd>${NEW} for everybody, ranked from \u00b1${D.threshold}</dd></div><div><dt>Opens</dt><dd>When the hall can host a rated whole game. There is no date, so none is given.</dd></div></dl>
        <p>Until then whole games are played unrated, and the hall keeps no opinion on them.</p><a class="btn" href="#lobby">To the tables</a></div>`}</section>
      ${U.length ? `<section class="la-un"><h2>Not on the mast yet</h2><p>A rank needs \u00b1${D.threshold} or less. The hall has a number for ${U.length === 1 ? 'this one' : 'these ' + count(U.length)} and does not believe it yet.</p><div class="la-list"><ol>${U.map(row).join('')}</ol></div></section>` : ''}</div>${H.foot()}`;
  },
  ready(main, arg) {
    const l = H.ladder(arg) || D.ladders[0], all = l.live ? H.standings(l.id) : [], R = all.filter(p => p.rank), page = $('.la-page', main), stage = $('.la-stage', main), pole = $('.la-pole', main), list = $('.la-list', stage), side = $('.la-side', main), of = n => all.find(p => p.name === n);
    const rows = $$('.la-row', stage), hi = R.length ? R[0].rating : BANDS[0].low + 160, low = R.length ? footOf(R) : BANDS.at(-2).low - 200; let g, sc, sel = null, W = 0;
    const rungs = bandsTo(low).map(x => ({ ...x, n: R.filter(p => p.tier === x.tier).length }));
    const lamps = () => R.map(p => ({ n: p.name, r: p.rating, d: p.deviation, bot: p.bot, size: g.k === 'small' ? (p.rank < 2 ? 9 : 5.5) : p.rank === 1 ? 13 : p.rank < 4 ? 9 : 7, cl: p.rank === 1 ? 'first' : p.rank < 4 ? 'high' : '' }));
    const common = () => ({ lo: low, ax: g.ax, L: g.L, lamps: lamps(), nums: g.k !== 'small' });
    function draw() {
      W = stage.clientWidth; g = geo(W); stage.dataset.k = page.dataset.k = g.k; stage.style.setProperty('--row', g.row + 'px'); stage.style.setProperty('--right', W - g.right + 'px');
      if (!l.live) { // the whole scale in one window, and nobody on it
        const h = H.clamp(innerHeight - (g.k === 'small' ? 120 : 136), 520, 880), y0 = g.k === 'small' ? 34 : 46, z = g.z; sc = scale([], { hi, lo: low, S: (h - y0 - 34) / (hi - low), y0 });
        pole.style.height = h + 'px'; pole.innerHTML = mast({ ...common(), sc, h, W: g.row, foot: h - 16, rungs, x0: g.k === 'small' ? 4 : 0, x1: g.ax + (g.k === 'small' ? 20 : 34) }) + (g.k === 'small' ? '' : rungs.map(x => station(x, sc.y(x.low), z, null)).join(''));
      } else {
        const big = g.k === 'small' ? [0, 66, 58, 54, 48] : [0, 92, 78, 70, 56], S = g.k === 'small' ? 1.9 : 1.92; let y0 = g.k === 'small' ? 118 : H.clamp(R[0].deviation * S * .72, 86, 124), items;
        const lay = () => { sc = scale([...R.flatMap(p => g.k === 'small' ? p.rating : [p.rating + p.deviation, p.rating, p.rating - p.deviation]), ...rungs.map(x => x.low)], { hi: Math.max(hi, rungs[0].low), lo: low, S, y0, fold: 125 }); items = [...R.map((p, i) => ({ p, el: rows[i], y: sc.y(p.rating), up: big[Math.min(4, p.rank)] / 2, down: big[Math.min(4, p.rank)] / 2 })), ...rungs.map(x => ({ x, y: sc.y(x.low), fixed: 1, up: g.k === 'small' ? 72 : 9, down: g.k === 'small' ? 8 : 9 }))].sort((a, c) => a.y - c.y || (a.x ? 1 : -1)); settle(items); };
        // Nobody in the highest tier: its emblem still needs its height.
        lay(); const bare = items[0].x, need = g.k === 'small' ? bare ? 184 : 118 : bare ? 126 : 86; if (items[0].at < need) { y0 += need - items[0].at; lay(); } const h = sc.foot + 70; stage.style.height = h + 'px';
        for (const it of items) if (it.p) it.el.style.top = F(it.at) + 'px';
        pole.innerHTML = mast({ ...common(), sc, h, W: g.right, fx: g.row, rungs, x0: g.k === 'small' ? g.row : 0, x1: g.right }) + rungs.map(x => station(x, sc.y(x.low), g.z, x.n, g.k === 'small' ? g.row : 0)).join('');
        $('.la-wires', pole).innerHTML = items.filter(it => it.p).map(it => wire(g.ax + 12, it.y, g.row - 8, it.at, it.p.name)).join('');
        list.style.setProperty('--top', F(items[0].at - (bare && g.k === 'small' ? 66 : 0)) + 'px');
      }
      if (l.live) H.light({ on: $('.la-lamp.first', pole) }); mark();
    }
    let hot = null;
    function mark() { const at = hot || sel; page.classList.toggle('la-dim', !!at); $$('[data-n]', page).forEach(e => { e.classList.toggle('hot', e.dataset.n === at); if (e.matches('.la-row')) { const on = e.dataset.n === sel; e.classList.toggle('sel', on); $('.nm', e).setAttribute('aria-expanded', on); } }); }
    function open(n, by) {
      const was = sel; sel = n === sel && by !== 'first' && g.k !== 'wide' ? null : n; $$('.la-in', page).forEach(e => e.remove());
      const li = sel && $$('.la-row', page).find(e => e.dataset.n === sel), p = sel && of(sel);
      if (li?.closest('.la-un')) { if (side) { side.hidden = !side.innerHTML || g.k !== 'wide'; } if (li) { li.insertAdjacentHTML('beforeend', `<div class="la-in">${facts(p, l)}</div>`); } }
      else if (side) {
        const sheet = g.k !== 'wide'; side.hidden = !sel; side.className = 'la-side glass ' + (sheet ? 'soft sheet' : 'cut'); side.dataset.bend = 60; if (sel) side.innerHTML = panel(p, l, sheet); H.glass(page);
        if (!sel && was && by === 'close') $$('.la-row', page).find(e => e.dataset.n === was)?.querySelector('.nm').focus();
      }
      mark();
    }
    const el = page, over = e => { const n = e.target.closest?.('[data-n]')?.dataset.n || null; if (n !== hot) { hot = n; mark(); } };
    el.addEventListener('click', e => {
      if (e.target.closest('.la-x')) return open(null, 'close'); if (e.target.closest('a,.la-in')) return;
      const n = e.target.closest('[data-n]')?.dataset.n; if (!n) return; open(n);
    });
    el.addEventListener('pointerover', over); el.addEventListener('pointerleave', () => { hot = null; mark(); });
    el.addEventListener('focusin', over); el.addEventListener('focusout', () => { hot = null; mark(); });
    const key = e => { if (e.key === 'Escape' && sel && side?.classList.contains('sheet')) open(null, 'close'); }; addEventListener('keydown', key);
    draw(); if (side) { side.hidden = true; if (g.k === 'wide') open(R[0].name, 'first'); }
    const ro = new ResizeObserver(() => { if (stage.clientWidth === W) return; const k = g.k; draw(); if (side && k !== g.k) { sel = null; open(g.k === 'wide' ? R[0].name : null, 'first'); } }); ro.observe(stage);
    return () => { ro.disconnect(); removeEventListener('keydown', key); };
  },
});

/* ---- a player ---- */
const share = (a, n) => `<span class="num">${n ? Math.round(a / n * 100) : 0}</span>&nbsp;%`;
/* Games as hexagons, one each: filled is won. An army stands in ranks behind its front line, a tally in one row. */
const army = (won, n, most, w, right, c) => { // `most`: the larger of the two armies sets the scale of both
  const small = innerWidth < 760, high = small ? 118 : 200; let r = small ? 15 : 20, rows = 6; const cols = (k = most) => Math.ceil(k / rows) + .5; while (r > 3 && cols() * r * S3 > w) { r -= .25; rows = Math.max(3, Math.floor((high - r) / (1.5 * r))); } if (small) while (rows > 3 && Math.ceil(most / (rows - 1)) * r * S3 + r <= w) rows--;
  const mid = Math.ceil(rows / 2) - 1, order = Array.from({ length: rows }, (_, i) => mid + (i % 2 ? 1 : -1) * Math.ceil(i / 2)).map(y => (y + rows) % rows), h = 1.5 * r * (rows - 1) + 2 * r + 2, at = i => { const row = order[i % rows], x = (Math.floor(i / rows) + .5 + (row % 2 ? .5 : 0)) * r * S3; return H.hexPts(right ? x + 1 : w - 1 - x, 1 + r + row * 1.5 * r, r * .86); };
  return `<svg class="la-army ${c}" width="${w}" height="${F(h)}" aria-hidden="true"><defs><linearGradient id="la-g${c}" gradientUnits="userSpaceOnUse" x1="${right ? 0 : w}" x2="${right ? cols(n) * r * S3 : w - cols(n) * r * S3}"><stop offset="0" class="f0"/><stop offset="1" class="f1"/></linearGradient></defs><g fill="url(#la-g${c})">${Array.from({ length: n }, (_, i) => `<polygon${i < won ? '' : ' class="not"'} points="${at(i)}"/>`).join('')}</g></svg>`;
};
const S3 = Math.sqrt(3), tally = (won, n) => { const r = 7; return `<svg class="la-tally" viewBox="0 0 ${F(n * r * S3 + 2)} ${2 * r + 2}" style="max-width:${F(n * r * S3 + 2)}px" aria-hidden="true">${Array.from({ length: n }, (_, i) => `<polygon${i < won ? '' : ' class="not"'} points="${H.hexPts(1 + (i + .5) * r * S3, r + 1, r * .84)}"/>`).join('')}</svg>`; };
/* The history on the mast's own scale: the past runs from the left into the mast, where the player's lamp stands today. The ± is
   the light around the line. */
function chart(box, p, q) {
  const all = [p, q].filter(Boolean), W = box.clientWidth, small = W < 620, h = small ? 420 : 500, mr = small ? 92 : 132, T = small ? 54 : 34, Bt = 34, ax = W - mr, x0 = small ? 2 : 6;
  const v = all.flatMap(z => z.history.map(x => x[1])), pad = Math.max(46, (330 - Math.max(...v) + Math.min(...v)) / 2, p.deviation > 100 ? p.deviation * 1.08 : 0), top = Math.max(...v) + pad, line0 = BANDS.find(b => b.low < top).low, hiR = Math.max(top, line0 + (top - Math.min(...v) + pad) * .09), loV = Math.min(...v) - pad, band = BANDS.find(b => b.low <= loV + 40), loR = band && loV - band.low < 90 ? band.low - 14 : loV;
  const sc = scale([], { hi: hiR, lo: loR, S: (h - T - Bt) / (hiR - loR), y0: T }), y = sc.y, a = Math.min(...all.map(z => ms(z.history[0][0]))), b = ms(D.today), X = d => x0 + (ms(d) - a) / (b - a) * (ax - x0), rungs = BANDS.filter(r => r.low > loR && r.low < hiR);
  const line = z => z.history.map((e, i) => `${i ? 'L' : 'M'}${F(X(e[0]))} ${F(y(e[1]))}`).join(''), haze = (z, f) => `M${z.history.map(e => `${F(X(e[0]))} ${F(y(e[1] + e[2] * f))}`).join('L')}L${[...z.history].reverse().map(e => `${F(X(e[0]))} ${F(y(e[1] - e[2] * f))}`).join('L')}Z`;
  let grid = '', months = ''; for (let r = Math.ceil(loR / 100) * 100; r < hiR; r += 100) if (!rungs.some(k => k.low === r)) grid += `<path d="M${x0} ${F(y(r))}H${ax}"/><text x="${ax + 18}" y="${F(y(r) + 4.5)}">${r}</text>`;
  for (let d = new Date(a); d <= b; d.setUTCDate(d.getUTCDate() + 1)) if (d.getUTCDate() === 1 || (d.getUTCDate() === 15 && !small) || +d === a) { const x = x0 + (d - a) / (b - a) * (ax - x0), iso = d.toISOString().slice(0, 10), near = (d.getUTCDate() !== 1 && +d !== a) || x > ax - 70 || (+d !== a && x < 110); if (x < ax - 60 && !(+d !== a && x < 110)) months += `<path d="M${F(x)} ${h - Bt}v6"/><text x="${F(x)}" y="${h - 9}"${+d === a ? ' class="s"' : ''}>${dayOf(iso)}</text>`; }
  const cut = resets(p.history)[0], cx = cut && X(p.history[cut][0]), pk = p.rank && p.peak, px = pk && X(pk[0]), py = pk && y(pk[1]), left = pk && px > ax - 190;
  box.innerHTML = `<svg class="la-chart" width="${W}" height="${h}" aria-hidden="true"><defs>${DEFS}<clipPath id="la-cp"><rect x="0" y="${T - 14}" width="${ax}" height="${h - T - Bt + 14}"/></clipPath></defs>
    <g class="grid">${grid}</g><g class="time">${months}<path d="M0 ${h - Bt}H${ax}"/></g>
    ${rungs.map(r => `<path class="la-rung t-${r.tier}" d="M0 ${F(y(r.low))}H${W}"/>`).join('')}
    <g clip-path="url(#la-cp)">${q ? `<path class="haze two" d="${haze(q, 1)}"/>` : ''}<path class="haze" d="${haze(p, 1)}"/><path class="haze" d="${haze(p, .5)}"/></g>
    ${cut ? `<path class="reset" d="M${F(cx)} ${T - 14}V${h - Bt}"/><text class="note" x="${F(cx - 8)}" y="${small ? T - 22 : T - 2}" text-anchor="end">season 3, \u00b1 back to 350</text>` : ''}
    ${q ? `<path class="ln two" d="${line(q)}"/>` : ''}<path class="ln" d="${line(p)}"/>
    ${pk && pk[0] !== D.today ? `<g class="peak"><polygon points="${H.hexPts(px, py, 6)}"/><text x="${F(left ? px - 4 : px)}" y="${F(py - 14)}" text-anchor="${px > ax - 60 ? 'end' : 'middle'}">peak ${pk[1]}</text></g>` : ''}
    <rect class="la-glow" x="${ax - 22}" y="${T - 26}" width="44" height="${h - T - Bt + 26}"/><rect class="la-core" x="${ax - 1.75}" y="${T - 26}" width="3.5" height="${h - T - Bt + 26}"/>
    ${q ? lamp(ax, y(q.rating), 8, q.bot, 'two') : ''}${lamp(ax, y(p.rating), 11, p.bot, 'first')}
    <g class="cur" hidden><path class="v"/><path class="b"/><polygon class="p2"/><polygon class="p1"/></g></svg>
    ${rungs.map(r => { const z = small ? 34 : 54; return `<div class="la-edge" style="left:${ax + (small ? 24 : 18)}px;top:${F(y(r.low) - z * 1.08)}px">${H.emblem(r.tier, z, true)}<span class="num">${r.low}</span></div>`; }).join('')}`;
  const near = (z, t) => z.history.reduce((m, e) => Math.abs(ms(e[0]) - t) < Math.abs(ms(m[0]) - t) ? e : m);
  return { ax, at(i) { // the read-out: the day, the rating, the ±
    const e = p.history[i], g = $('.cur', box), f = q && near(q, ms(e[0])); g.removeAttribute('hidden'); const x = X(e[0]), lim = r => F(H.clamp(y(r), T - 14, h - Bt));
    $('.v', g).setAttribute('d', `M${F(x)} ${T - 14}V${h - Bt}`); $('.b', g).setAttribute('d', `M${F(x)} ${lim(e[1] + e[2])}V${lim(e[1] - e[2])}`); $('.p1', g).setAttribute('points', H.hexPts(x, y(e[1]), 7)); $('.p2', g).setAttribute('points', f ? H.hexPts(X(f[0]), y(f[1]), 6) : '');
    return [e, f];
  }, off() { $('.cur', box).setAttribute('hidden', ''); }, find: px => p.history.reduce((m, e, i) => Math.abs(X(e[0]) - px) < Math.abs(X(p.history[m][0]) - px) ? i : m, 0) };
}
const SIDE = { attack: 'attacked', defend: 'defended' }, OUT = { W: 'Won', L: 'Lost', D: 'Drawn' };
const lineage = p => `<section class="la-sec"><h2>Lineage</h2><p class="dim la-p">One program, four times. A checkpoint is the state of its weights on one day; the hall keeps those that were better than the last one kept.</p><div class="la-stage la-line"><div class="la-pole"></div><ol>${[...D.lineage].reverse().map(c => `<li data-n="${esc(c.name)}"><h3>${H.name(c.name)}</h3><p>${c.name === p.name ? 'this page' : esc(c.note)}</p><p class="fine">${H.date(c.date)}${c.name === p.name || H.who(c.name) ? (c.name === p.name ? '' : `, still plays: rank ${H.who(c.name).rank}`) : ', retired'}</p><span class="num">${c.rating}</span></li>`).join('')}</ol></div></section>`;

H.screen('player', {
  title: a => a, theme: 'dark', light: { at: [.09, .5], dim: .6, cold: { at: [.8, .3], dim: .7 } }, lightPhone: { at: [.2, .24], dim: .5 },
  html(arg) {
    const p = H.who(arg), old = D.lineage.find(c => c.name === arg);
    if (!p) return `<div class="page top la-page la-gone"><h1>${esc(arg)}</h1><p class="lead">${old ? `A retired checkpoint of ckpt-41, ${old.rating} on ${H.date(old.date)}, who ${esc(old.note)}. It no longer plays, so it has no page of its own.` : 'Nobody of this name has sat down in this hall. Names are exact here, down to the full stop.'}</p><div class="acts"><a class="btn" href="${old ? link('ckpt-41') : '#ladder'}">${old ? 'Its successor' : 'To the ladder'}</a></div></div>${H.foot()}`;
    const lin = p.bot && D.lineage.some(c => c.name === p.name), log = logOf(p), [opp, short] = opponentsOf(p), n = p.sides.attack[1] + p.sides.defend[1], ends = p.ends.filter(e => e[1]), en = ends.reduce((a, e) => a + e[1], 0);
    const others = H.everyone.filter(q => q !== p), fact = [p.rank ? `Rank ${p.rank} of ${D.ladder.length} on Open Field${p.move ? `, ${p.move < 0 ? 'up' : 'down'} ${Math.abs(p.move)}` : ''}` : `No rank: ranked from \u00b1${D.threshold} down`,
      p.bot ? `${H.mark(true)} A bot${lin && p.name === 'ckpt-41' ? ', its weights frozen on 22 December' : p.name === 'random' ? ', and it picks its moves by lot' : ''}` : 'A person, as far as the hall can tell', `Here since ${H.date(p.since)}`, `${H.plural(p.games, 'game')}: ${num(p.wins)} won, ${num(p.losses)} lost, ${p.draws} drawn`];
    const on = D.ladders.map(l => [l, l.live && H.standings(l.id)?.find(q => q.name === p.name)]), off = on.filter(([, s]) => !s).map(([l]) => l), said = L => L.map(l => esc(l.name)).join(' and ');
    const stand = on.filter(([, s]) => s).map(([l, s]) => `<li>${H.emblem(s.tier, 104, true)}<div><h3><a class="pl" href="#ladder${l.id === 'open-field' ? '' : '/' + l.id}">${esc(l.name)}</a></h3><p class="la-r2 num">${s.rating}<span class="dev">\u00b1${s.deviation}</span></p><p>${s.rank ? `Rank ${s.rank}` : 'No rank yet'}, ${H.plural(s.games, 'game')}</p><p class="dim">${num(s.wins)} won, ${num(s.losses)} lost, ${s.draws} drawn</p>${H.form(s.form)}</div></li>`).join('');
    const idle = off.filter(l => l.live), later = off.filter(l => !l.live), rest = [idle.length ? `Has not played ${said(idle)}.` : '', later.length ? `${said(later)} ${later.length > 1 ? 'are' : 'is'} not open yet.` : ''].filter(Boolean).join(' ');
    const sides = [['attack', 'Attacking'], ['defend', 'Defending']].map(([k, t]) => { const [w, m] = p.sides[k]; return `<div class="la-half ${k}"><p><b>${share(w, m)}</b><span>${t}, ${num(w)} of ${H.plural(m, 'game')} won</span></p><div class="la-field" data-side="${k}"></div></div>`; }).join('');
    const HOW = ends.map(([t, k], i) => `<b class="num">${num(k)}</b> ${i ? '' : 'ended with '}${{ 'army wiped out': 'an army wiped out', retreat: 'a retreat', surrender: 'a surrender', 'clock ran out': 'the clock running out' }[t] || t}`), how = HOW.length > 1 ? HOW.slice(0, -1).join(', ') + ' and ' + HOW.at(-1) : HOW[0];
    return `<div class="page top la-page la-player"><h1 class="la-name"><span class="la-v">${esc(p.name)}</span></h1>
      <div class="la-open"><div class="la-id la-v">${H.emblem(p.tier, 160, true)}<p class="la-huge num">${p.rating}<span class="dev">\u00b1${p.deviation}</span></p><ul>${fact.map(f => `<li>${f}</li>`).join('')}</ul></div>
      <figure class="la-hist"><figcaption><output class="la-read"></output><label class="la-cmp"><span>Compare with</span><select id="la-cmp"><option value="">nobody</option>${others.map(q => `<option>${esc(q.name)}</option>`).join('')}</select></label></figcaption><div class="la-box" tabindex="0" role="slider" aria-label="Rating on Open Field by day" aria-orientation="horizontal" aria-valuemin="0" aria-valuemax="${p.history.length - 1}"></div></figure></div>
      ${lin ? lineage(p) : ''}
      <section class="la-sec"><h2>On the ladders</h2><ul class="la-stands">${stand}${rest ? `<li class="la-rest">${rest}</li>` : ''}</ul></section>
      <section class="la-sec"><h2>Every game on Open Field</h2><div class="la-face">${sides}</div><p class="la-how">One hexagon is one game; the filled ones were won. ${how ? `Of ${num(en)}, ${how}.` : ''}</p><p class="fine">On all of Open Field the attacker wins ${H.pct(...day)} of ${num(day[1])} decided games, so the seat is worth a little by itself.</p></section>
      <div class="la-cols">      <section class="la-sec la-games"><h2>Last games</h2><div class="la-flt"><div class="seg" role="group" aria-label="Ladder" data-f="ladder">${['', ...new Set(log.map(g => g.ladder))].map(x => `<button data-v="${esc(x)}" aria-pressed="${!x}">${esc(x || 'All ladders')}</button>`).join('')}</div><div class="seg" role="group" aria-label="Result" data-f="result">${['', 'W', 'L', 'D'].map(x => `<button data-v="${x}" aria-pressed="${!x}">${x ? OUT[x] : 'All results'}</button>`).join('')}</div></div>
        <table class="la-t"><thead><tr><th>Date</th><th>Against</th><th class="wide">Ladder</th><th class="wide">Side</th><th class="r wide">Rounds</th><th>Result</th><th class="r">Change</th><th><span class="vh">Replay</span></th></tr></thead><tbody id="la-log"></tbody></table><p class="fine la-cnt"></p></section>
      <section class="la-sec"><h2>Met most often</h2><ul class="la-met">${opp.map(([o, w, m]) => `<li><p>${H.name(o)}<span><b class="num">${w}</b> of <b class="num">${m}</b> won</span></p>${tally(w, m)}</li>`).join('')}</ul><p class="fine">${short ? `From the last ${H.plural(log.length, 'game')}.` : 'All ladders together.'}</p></section></div></div>${H.foot()}`;
  },
  ready(main, arg) {
    const p = H.who(arg); if (!p) return; const nm = $('.la-name', main), box = $('.la-box', main), out = $('.la-read', main), sel = $('#la-cmp', main); let C, q = null, i = p.history.length - 1, w = 0;
    const fit = () => { const s = nm.firstElementChild; s.style.fontSize = '100px'; const z = Math.min(nm.clientWidth / s.offsetWidth * 100, innerWidth < 760 ? 76 : 148); s.style.fontSize = F(z * .995) + 'px'; };
    const read = (on) => { let e, f; if (on) [e, f] = C.at(i); else { C.off(); e = p.history.at(-1); f = q && q.history.at(-1); } const t = `<b>${dayOf(e[0])}</b> <span class="k1">${q ? esc(p.name) + ' ' : ''}${H.rating(e[1], e[2])}</span>${f ? ` <span class="k2">${esc(q.name)} ${H.rating(f[1], f[2])}</span>` : ''}`; out.innerHTML = t; box.setAttribute('aria-valuenow', i); box.setAttribute('aria-valuetext', out.textContent); };
    const draw = () => { w = box.clientWidth; C = chart(box, p, q); read(document.activeElement === box); $$('.la-field', main).forEach(f => { const k = f.dataset.side, [a, n] = p.sides[k]; f.innerHTML = army(a, n, Math.max(p.sides.attack[1], p.sides.defend[1]), Math.floor(f.clientWidth), k === 'defend' || innerWidth < 760, k === 'attack' ? 'warm' : 'cold'); }); };
    fit(); draw(); document.fonts?.ready.then(() => nm.isConnected && fit());
    box.addEventListener('pointermove', e => { i = C.find(e.clientX - box.getBoundingClientRect().left); read(true); }); box.addEventListener('pointerleave', () => { if (document.activeElement !== box) i = p.history.length - 1; read(document.activeElement === box); });
    box.addEventListener('focus', () => read(true)); box.addEventListener('blur', () => { i = p.history.length - 1; read(false); });
    box.addEventListener('keydown', e => { const n = p.history.length - 1, to = { ArrowLeft: i - 1, ArrowDown: i - 1, ArrowRight: i + 1, ArrowUp: i + 1, PageDown: i - 7, PageUp: i + 7, Home: 0, End: n }[e.key]; if (to == null) return; e.preventDefault(); i = H.clamp(to, 0, n); read(true); });
    sel.addEventListener('change', () => { q = sel.value ? H.who(sel.value) : null; draw(); H.say(q ? `${q.name}, ${q.rating}, is on the chart` : 'Nobody to compare with'); });
    const F0 = { ladder: '', result: '' }, log = logOf(p), body = $('#la-log', main), list = say => {
      const r = log.filter(g => (!F0.ladder || g.ladder === F0.ladder) && (!F0.result || g.result === F0.result));
      body.innerHTML = r.map(g => `<tr><td class="num d">${dayOf(g.date).replace(/ (\w{3})\w*/, ' $1')}</td><th scope="row">${H.name(g.opponent)}</th><td class="wide">${esc(g.ladder)}</td><td class="wide">${SIDE[g.side]}</td><td class="r num wide">${g.rounds}</td><td><b class="o${g.result}">${OUT[g.result]}</b><span class="dim end">, ${esc(g.end)}</span></td><td class="r">${H.delta(g.change)}</td><td class="r"><a href="#replay/${g.id}">Replay<span class="vh"> ${g.id}</span></a></td></tr>`).join('') || `<tr><td colspan="8" class="dim">${F0.result === 'L' ? 'No loss among them. It will come.' : F0.result === 'D' ? `No draw among them. Open Field has had ${D.stats.ladders['open-field'].draws} in ${num(D.stats.ladders['open-field'].games)} games.` : 'None of the last games fits.'}</td></tr>`;
      $('.la-cnt', main).textContent = `${H.plural(r.length, 'game')} of the last ${log.length}.`; if (say) H.say($('.la-cnt', main).textContent);
    };
    list(); $('.la-flt', main).addEventListener('click', e => { const b = e.target.closest('button'); if (!b) return; F0[b.parentNode.dataset.f] = b.dataset.v; $$('button', b.parentNode).forEach(x => x.setAttribute('aria-pressed', x === b)); list(true); });
    const ls = $('.la-line', main); function line() { // the checkpoints as lamps on the same mast
      if (!ls) return; const small = ls.clientWidth < 660, ax = small ? 24 : 306, L = small ? 22 : 112, X = small ? 62 : 372, c = [...D.lineage].reverse(), S = small ? 1.45 : 1.5, lo = c.at(-1).rating - 28, sc = scale([], { hi: c[0].rating, lo, S, y0: 70 }), li = $$('li', ls), it = c.map((e, k) => ({ y: sc.y(e.rating), up: 44, down: 44, li: li[k], e }));
      settle(it); const hh = sc.foot + 46, rungs = within(lo + 20, c[0].rating); ls.style.height = hh + 'px'; ls.style.setProperty('--row', X + 'px'); it.forEach(o => o.li.style.top = F(o.at) + 'px');
      $('.la-pole', ls).innerHTML = mast({ ax, L, sc, h: hh, W: ls.clientWidth, lo, nums: !small, rungs, x0: small ? ax - 14 : 0, x1: ax + 34, lamps: c.map(e => ({ n: e.name, r: e.rating, d: H.who(e.name)?.deviation || 34, bot: true, size: e.name === p.name ? 13 : 8, cl: e.name === p.name ? 'first' : '' })) }) + (small ? '' : rungs.map(r => station(r, sc.y(r.low), 90, null)).join('')); $('.la-wires', ls).innerHTML = it.map(o => wire(ax + 12, o.y, X - 8, o.at, o.e.name)).join('');
    }
    line(); const ro = new ResizeObserver(() => { if (box.clientWidth !== w) { fit(); draw(); line(); } }); ro.observe(box); if (innerWidth >= 760) H.light({ on: $('.la-id .em', main) });
    return () => ro.disconnect();
  },
});

/* ---- what the emblems mean ---- */
const SAY = { platinum: 'Three steps, and something standing on them. It is the only tier with nothing above it, which its members mention.', gold: 'Three steps. Whoever stands here beats most of the hall, and has a list of the exceptions.', silver: 'Two steps. The largest part of the evening is played here.', bronze: 'One step, and no floor below it. A bad week ends here, and a good month begins.' };
const starts = BANDS.find(b => START >= b.low); SAY[starts.tier] += START === starts.low ? ' Everybody starts exactly on this line, and nobody is given the emblem for that.' : ' Everybody starts at this height, and nobody is given the emblem for that.';
H.screen('tiers', {
  title: () => 'The tiers', theme: 'dark', light: { at: [.28, .5], dim: .45, cold: { at: [.86, .5], dim: .8 } }, lightPhone: { at: [.1, .6], dim: .46 },
  html() {
    const n = t => D.ladder.filter(p => p.tier === t).length, quick = [...D.ladder].map(p => [p, p.history.find(h => h[2] <= D.threshold)]).filter(x => x[1]).map(([p, h]) => [p, Math.round((ms(h[0]) - ms(p.history[0][0])) / 864e5)]).sort((a, b) => a[1] - b[1]), slow = quick.at(-1), wick = H.who('Wick');
    return `<div class="page top la-page"><div class="la-v"><h1>The tiers</h1><p class="lead la-tl">An emblem is a height on the mast and nothing else: no points to collect, no promotion games. Cross the line and it changes, in either direction.</p></div>
      <section class="la-stage la-tiers la-dim"><div class="la-pole"></div><ol>${BANDS.map((b, i) => `<li>${H.emblem(b.tier, 150, true)}<div><h2>${H.cap(b.tier)}</h2><p class="num la-band">${reach(i)}</p><p>${SAY[b.tier]}</p><p class="dim">${n(b.tier) ? `${H.plural(n(b.tier), 'player')} of Open Field` : 'Nobody on Open Field at the moment'}</p></div></li>`).join('')}</ol></section>
      <section class="la-new"><div>${H.emblem('unranked', 150, true)}</div><div><h2>Unranked</h2><p class="num la-band">\u00b1 above ${D.threshold}, at any height</p><p>A newcomer gets a rating before the first game, because the arithmetic needs one: ${NEW}. The first number is a guess, the same for everybody; the second says how bad the guess may be, and \u00b1350 means \u201canything from beginner to champion\u201d.</p>
        <p>Every game narrows it, a surprising result moves the rating further than an expected one, and at \u00b1${D.threshold} the hall is willing to put the name on the mast. That took ${esc(quick[0][0].name)} ${quick[0][1] ? H.plural(quick[0][1], 'day') : 'less than a day'} and ${esc(slow[0].name)} ${count(slow[1])} days. ${wick.name}, at \u00b1${wick.deviation}, is still at it. A new season sets everybody's \u00b1 back to 350 and leaves the rating where it was.</p><p class="dim">${H.cap(count(D.unranked.length))} of Open Field's ${D.ladder.length + D.unranked.length} players have no rank.</p></div></section>
      <p class="la-own"><b>The bands and the start are this hall's own.</b> Its operator sets both. Another hall may start you elsewhere, so a rating means something only here.</p><div class="acts"><a class="btn" href="#ladder">See who stands where</a></div></div>${H.foot()}`;
  },
  ready(main) {
    const st = $('.la-tiers', main), pole = $('.la-pole', st), li = $$('li', st); let W = 0;
    const draw = () => {
      W = st.clientWidth; const wide = W >= 1000, small = W < 660, ax = small ? 24 : wide ? 470 : 250, X = small ? 58 : ax + 74, S = small ? .92 : 1, z = small ? 92 : 150, low = footOf(D.ladder), rungs = bandsTo(low), sc = scale([], { hi: BANDS[0].low + 100, lo: low, S, y0: z * 1.08 + 30 }), h = sc.foot + 60;
      st.style.height = h + 'px'; st.style.setProperty('--row', X + 'px'); li.forEach((e, i) => { e.style.top = F(sc.y(rungs[i].low)) + 'px'; const m = $('.em', e); m.setAttribute('width', z); m.setAttribute('height', Math.round(z * 1.08)); });
      const L = small ? 22 : wide ? 330 : 170, lamps = [{ n: 'start', r: START, d: D.start.deviation, size: small ? 9 : 13, cl: 'first' }, ...D.ladder.map(p => ({ n: p.name, r: p.rating, size: 4.5, bot: 0, cl: 'dot' }))];
      pole.innerHTML = mast({ ax, L, sc, h, W, lo: low, nums: !small, rungs, x0: small ? X : ax - L, x1: W, lamps, even: 1 }) + (small ? '' : `<div class="la-first" style="top:${F(sc.y(START - 300) + 10)}px;left:${ax - 200}px;width:172px"><b class="tight">A newcomer</b><span>${NEW}:</span><span>somewhere in this light</span></div>`);
      $$('[data-n="start"]', pole).forEach(e => e.classList.add('hot')); if (W >= 660) H.light({ on: $('.la-lamp.first', pole) });
    }; draw(); const ro = new ResizeObserver(() => st.clientWidth !== W && draw()); ro.observe(st); return () => ro.disconnect();
  },
});

/* ---- a closed season ---- */
H.screen('season', {
  title: a => `Season ${D.seasons.find(s => s.number === +a)?.number || D.seasons[0].number}`, theme: 'dark', light: { at: [.2, .55], dim: .5, cold: { at: [.88, .5], dim: .8 } }, lightPhone: { at: [.1, .5], dim: .46 },
  html(arg) {
    const s = D.seasons.find(x => x.number === +arg) || D.seasons[0], l = D.ladders.find(x => x.name === s.ladder), why = D.rulesets.find(r => r.hash === s.hash), all = [...D.seasons].sort((a, b) => a.number - b.number), days = Math.round((ms(s.end) - ms(s.start)) / 864e5) + 1;
    const now = n => { const p = H.who(n), c = D.lineage.find(x => x.name === n); return p ? `Now rank ${p.rank}, ${H.rating(p.rating, p.deviation)}` : c ? 'Since retired, succeeded by <a class="pl" href="' + link('ckpt-41') + '">ckpt-41</a>' : 'No longer here'; };
    return `<div class="page top la-page"><header class="la-head"><div class="la-v"><h1>Season ${s.number}</h1><p class="lead">${esc(s.ladder)}, ${H.date(s.start).replace(/ 20\d\d$/, '')} to ${H.date(s.end, true)}. Closed.</p></div>
      <nav class="seg la-seg" aria-label="Seasons of ${esc(s.ladder)}">${all.map(x => `<a href="#season/${x.number}"${x === s ? ' aria-current="page"' : ''}>Season ${x.number}</a>`).join('')}<a href="#ladder">Season ${l.season}<small>running</small></a></nav></header>
      <section class="la-stage la-top" aria-label="The final top three"><div class="la-pole"></div><ol>${s.top.map(([n, r, d], i) => `<li class="la-p${i + 1}" data-n="${esc(n)}"><span class="num rk">${i + 1}</span><div><h2>${H.name(n)}</h2><p class="dim">${now(n)}</p></div><p class="num rt">${r}<span class="dev">\u00b1${d}</span></p></li>`).join('')}</ol></section>
      <aside class="la-shut"><p class="la-note">${esc(s.note)}</p><dl class="la-dl"><div><dt>Ran</dt><dd>${H.date(s.start).replace(/ 20\d\d$/, '')} to ${H.date(s.end, true)}, ${days} days</dd></div><div><dt>Games</dt><dd><span class="num">${num(s.games)}</span>, ${(s.games / days).toFixed(0)} a day</dd></div><div><dt>Players</dt><dd><span class="num">${s.players}</span></dd></div><div><dt>Rules</dt><dd><code>${s.hash}</code>${why ? `<br>${esc(why.what)}` : ''}</dd></div></dl>
        <p class="fine">Final heights. A closed season is not recalculated, not even when a rule it was played under turns out to have been wrong.</p><a class="btn" href="#replays">Replays</a></aside></div>${H.foot()}`;
  },
  ready(main, arg) {
    const s = D.seasons.find(x => x.number === +arg) || D.seasons[0], st = $('.la-top', main), pole = $('.la-pole', st), li = $$('li', st), shut = $('.la-shut', main); let W = 0;
    const draw = () => {
      W = st.clientWidth; const g = geo(W), w = g.k === 'wide'; shut.className = 'la-shut' + (w ? ' la-side glass cut' : ''); w ? st.append(shut) : st.after(shut); st.style.setProperty('--right', W - g.right + 'px'); const small = g.k === 'small', S = small ? 2.6 : 3, hi = s.top[0][1], rung = BANDS.find(b => b.low && b.low <= s.top[2][1]) || BANDS.at(-2), lo = Math.min(rung.low, s.top[2][1] - 20) - 14, up = small ? [36, 32, 30] : [58, 48, 44]; let sc, it, y0 = small ? 60 : 100;
      const lay = () => { sc = scale([], { hi, lo, S, y0 }); it = [...s.top.map(([n, r], i) => ({ n, y: sc.y(r), up: up[i], down: up[i], el: li[i] })), { y: sc.y(rung.low), fixed: 1, up: small ? 72 : 10, down: small ? 6 : 10 }].sort((a, b) => a.y - b.y); settle(it); };
      lay(); if (it[0].at < up[0] + 4) { y0 += up[0] + 4 - it[0].at; lay(); } const end = Math.max(sc.foot + 50, it.at(-1).at + 60);
      st.style.height = end + 'px'; st.style.setProperty('--row', g.row + 'px'); it.forEach(o => o.el && (o.el.style.top = F(o.at) + 'px'));
      pole.innerHTML = mast({ ax: g.ax, L: g.L, sc, h: end, foot: end, W, lo, nums: !small, rungs: [rung], x0: small ? g.row : 0, x1: g.right, lamps: s.top.map(([n, r, d], i) => ({ n, r, d, bot: /^ckpt/.test(n), size: small ? [9, 7, 6][i] : [12, 8, 8][i], cl: i ? 'high' : 'first' })) }) + station(rung, sc.y(rung.low), small ? 60 : 104, null, small ? g.row : 0);
      $('.la-wires', pole).innerHTML = it.filter(o => o.el).map(o => wire(g.ax + 12, o.y, g.row - 8, o.at, o.n)).join(''); if (!small) H.light({ on: $('.la-lamp.first', pole) });
    }; draw(); const ro = new ResizeObserver(() => st.clientWidth !== W && draw()); ro.observe(st);
    const over = e => { const n = e.target.closest('[data-n]')?.dataset.n; st.classList.toggle('la-dim', !!n); $$('[data-n]', st).forEach(x => x.classList.toggle('hot', x.dataset.n === n)); }; st.addEventListener('pointerover', over); st.addEventListener('pointerleave', () => { st.classList.remove('la-dim'); $$('.hot', st).forEach(x => x.classList.remove('hot')); });
    return () => ro.disconnect();
  },
});
}
