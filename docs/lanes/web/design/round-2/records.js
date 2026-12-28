/* The records: a ladder's numbers, the faction matrix, the archive of replays and one replay. A band asks one question; its headline
   is the answer, computed from the data, and one figure stands beside it. Every figure can be walked through with the arrow keys. */
{
const { D, $, $$, esc, num, plural, clamp } = H, S = D.stats;
const NB = '\u00a0', pc = p => Math.round(p * 100) + NB + '%', of100 = p => `${Math.round(p * 100)} of 100`, sum = a => a.reduce((x, y) => x + y, 0), mean = a => sum(a) / a.length;
const st = { ladder: 'open-field', pick: null, faction: 'Castle', f: { ladder: 'all', name: '', now: false } };
const tabs = on => `<nav class="seg re-tabs" aria-label="Records"><a href="#stats"${on === 'stats' ? ' aria-current="page"' : ''}>Numbers</a><a href="#replays"${on === 'replays' ? ' aria-current="page"' : on ? '' : ' aria-current="true"'}>Replays</a></nav>`;
const table = (cap, head, rows) => `<table class="re-t"><caption>${cap}</caption><thead><tr>${head.map(h => `<th scope="col">${h}</th>`).join('')}</tr></thead><tbody>${rows.map(r => `<tr>${r.map((c, i) => i ? `<td>${c}</td>` : `<th scope="row">${c}</th>`).join('')}</tr>`).join('')}</tbody></table>`;

/* A figure to walk through. The plot is a slider over n places: the pointer or the arrow keys choose one, the marks with its
   data-i light up and the line .re-say says what stands there. Without a choice it shows `home`, or its first text. */
function walk(fig, n, say, { home = -1, points = false } = {}) {
  const plot = $('.re-plot', fig), out = $('.re-say', fig), rest = out.innerHTML; let at = null;
  const set = i => { if (i === at) return; at = i; fig.classList.toggle('walked', i >= 0 && i !== home); $$('[data-i]', fig).forEach(e => e.classList.toggle('on', +e.dataset.i === i));
    out.innerHTML = i < 0 ? rest : say(i); plot.style.setProperty('--at', i < 0 ? 0 : i); plot.setAttribute('aria-valuenow', Math.max(i, 0)); plot.setAttribute('aria-valuetext', out.textContent.replace(/\s+/g, ' ')); };
  const near = e => { const r = plot.getBoundingClientRect(), x = (e.clientX - r.left) / r.width; return clamp(points ? Math.round(x * (n - 1)) : Math.floor(x * n), 0, n - 1); };
  plot.tabIndex = 0; plot.setAttribute('role', 'slider'); plot.setAttribute('aria-valuemin', 0); plot.setAttribute('aria-valuemax', n - 1);
  plot.addEventListener('pointermove', e => set(near(e))); plot.addEventListener('pointerdown', e => set(near(e)));
  plot.addEventListener('pointerleave', e => { if (e.pointerType === 'mouse' && document.activeElement !== plot) set(home); });
  plot.addEventListener('focus', () => at < 0 && set(0)); plot.addEventListener('blur', () => set(home));
  plot.addEventListener('keydown', e => { const k = { ArrowLeft: at - 1, ArrowDown: at - 1, ArrowRight: at + 1, ArrowUp: at + 1, Home: 0, End: n - 1 }[e.key]; if (k === undefined) return; e.preventDefault(); set(clamp(k, 0, n - 1)); });
  set(home);
}

/* ---- what the numbers say ---- */
const live = D.ladders.filter(l => S.ladders[l.id]);
/* A share with the range the true one lies in, nineteen times in twenty. */
const share = (w, n) => { const p = w / n, m = 1.96 * Math.sqrt(p * (1 - p) / n); return { p, m, lo: p - m, hi: p + m, sure: Math.abs(p - .5) > m }; };
function side(l, id) {
  const [w, n] = l.attacker, s = share(w, n), who = s.p > .5 ? 'attacker' : 'defender', q = Math.max(s.p, 1 - s.p);
  return { ...s, w, n, h: !s.sure ? 'Too close to call.' : `${q < .55 ? 'A little' : 'Yes'}. The ${who} wins ${of100(q)}.`,
    t: `${plural(l.draws, 'draw')} left out. ${s.sure ? 'With this many games' : `With only ${n} games`} the attacker's true share lies between ${(s.lo * 100).toFixed(1)} and ${(s.hi * 100).toFixed(1)}${NB}%, nineteen times in twenty.${s.sure ? id === 'siege' && s.p < .5 ? ' The walls are doing their job.' : '' : ' Even is in there too.'}` };
}
function better(l) {
  const f = l.favourite.map(([gap, e, w, n]) => ({ gap: gap.replace('-', ' to '), e: e / 100, w: Math.min(w, n), n })), N = sum(f.map(x => x.n)), W = sum(f.map(x => x.w)), E = Math.round(sum(f.map(x => x.n * x.e)));
  const sd = Math.sqrt(sum(f.map(x => x.n * x.e * (1 - x.e)))), z = (W - E) / sd, less = z < 0 ? 'less' : 'more', d = Math.abs(W - E);
  const far = f.reduce((a, x) => Math.abs(x.w / x.n - x.e) > Math.abs(a.w / a.n - a.e) ? x : a), off = Math.round(Math.abs(far.w / far.n - far.e) * 100);
  return { f, N, far: `Furthest off: ${far.gap} points apart, by ${off < 1 ? 'less than a point' : plural(off, 'point')} in 100 over ${plural(far.n, 'game')}.`, h: N < S.threshold ? `Yes, as far as ${N} games can tell.` : Math.abs(z) < 1 ? 'Yes, and as often as the rating says.' : `Yes, ${Math.abs(z) < 2 ? 'if a shade' : 'but'} ${less} often than the rating says.`,
    t: `The higher rating won ${num(W)} of ${num(N)} games. It had promised ${num(E)}. ${d ? `Luck alone moves that number by ${Math.round(sd * 2)} either way, so ${Math.abs(z) < 2 ? 'the rating passes as honest' : 'the rating is off'}.` : 'A rating does not get more honest than that.'}` };
}
/* The bins in hundredths (largest remainder), and the narrowest run of them that holds half of all battles. */
function length(l) {
  const bins = Object.entries(l.rounds).map(([k, v]) => ({ k: k.replace('-', ' to '), v, x: v / l.games * 100 })); bins.forEach(b => b.c = Math.floor(b.x));
  [...bins].sort((a, b) => (b.x - b.c) - (a.x - a.c)).slice(0, 100 - sum(bins.map(b => b.c))).forEach(b => b.c++);
  let best = null; for (let w = 1; w <= bins.length && !best; w++) for (let i = 0; i + w <= bins.length; i++) { const s = sum(bins.slice(i, i + w).map(b => b.c)); if (s >= 50 && (!best || s > best.s)) best = { i, w, s }; }
  const lo = Object.keys(l.rounds)[best.i].split('-')[0], hi = Object.keys(l.rounds)[best.i + best.w - 1].split('-').pop(), late = sum(bins.slice(5).map(b => b.c));
  let run = 0; const med = bins.find(b => (run += b.v) >= l.games / 2).k;
  return { bins, best, med, h: `${best.s} of 100 end between round ${lo} and round ${hi}.`, t: `One hexagon is one battle in a hundred. ${late ? `${late} of them ${late === 1 ? 'goes' : 'go'} past round 15; nobody has reported being bored.` : 'None goes past round 15.'}` };
}
function ends(l) {
  const e = Object.entries(l.ends).map(([k, v]) => ({ k: { 'army wiped out': 'One army is gone', retreat: 'Somebody retreats', surrender: 'Somebody surrenders', 'clock ran out': 'The clock runs out' }[k] || H.cap(k), v })), [a, r, s, c] = e.map(x => x.v);
  return { e, h: `${of100(a / l.games)} are fought to the last creature.`, t: `Of the ${num(l.games - a)} that were not, ${num(r)} ran, ${num(s)} paid to leave, and ${plural(c, 'battle')} ${c === 1 ? 'was' : 'were'} ended by the clock.` };
}

/* ---- the bands of one ladder ---- */
const text = (id, q, a) => `<div class="re-txt"><p class="re-q tight" id="q-${id}">${q}</p><h2>${a.h}</h2><p class="re-why">${a.t}</p></div>`;
/* The floor of the hall under the two lamps: cells, seen only near the line where they meet. */
const FIELD = `<svg class="re-field" aria-hidden="true"><defs><pattern id="re-cells" width="${(34 * Math.sqrt(3)).toFixed(3)}" height="102" patternUnits="userSpaceOnUse"><path d="M29.445 0V17L0 34V68L29.445 85V102M29.445 17L58.890 34V68L29.445 85" fill="none" stroke="#fff" stroke-width="1.400"/></pattern></defs><rect width="100%" height="100%" fill="url(#re-cells)"/></svg>`;
const sideFig = (a, from) => `<div class="re-side" style="--re-s:${(from * 100).toFixed(2)}%" data-s="${(a.p * 100).toFixed(2)}%">
  <div class="re-half w"><p><b>${pc(a.p)}</b><span>Attacker, ${num(a.w)} won</span></p></div><div class="re-half c"><p><b>${pc(1 - a.p)}</b><span>Defender, ${num(a.n - a.w)} won</span></p></div>${FIELD}<i class="re-seam"></i><i class="re-aim" style="left:${a.p * 100}%"></i></div>
  <div class="re-rule" aria-hidden="true"><i class="re-mid"></i><i class="re-range"${a.p < .5 ? ' data-l' : ''} style="left:${a.lo * 100}%;width:${(a.hi - a.lo) * 100}%"><span>the true share lies in here</span></i><span class="re-even"${a.p < .5 ? ' data-r' : ''}>even</span></div>`;
const betterFig = b => `<div class="re-plot re-stairs" aria-label="Win rate of the higher rating, by rating gap">${[[100, 100], [50, 75], [0, 50]].map(([y, v]) => `<span class="re-y" style="bottom:${y}%"><b>${v}${NB}%</b></span>`).join('')}
  ${b.f.map((x, i) => { const y = v => clamp((v - .5) * 200, 0, 100).toFixed(1); return `<div class="re-step" data-i="${i}" style="--y:${y(x.w / x.n)}%;--e:${y(x.e)}%"><i class="re-col"></i><i class="re-exp"></i><p style="bottom:${Math.max(y(x.w / x.n), y(x.e))}%"><b>${pc(x.w / x.n)}</b></p></div>`; }).join('')}</div>
  <ol class="re-x" style="--n:5" aria-hidden="true">${b.f.map(x => `<li>${x.gap}<span>${num(x.n)}<em> games</em></span></li>`).join('')}</ol><p class="re-key"><span><i class="re-dash"></i>what the rating expects; the floor is a coin toss</span><span>Points between the ratings</span></p>`;
function lengthFig(a) {
  const n = 7, per = innerWidth < 760 ? 3 : 4, r = 10, w = r * Math.sqrt(3), slot = w * (per + 1.15), rows = Math.max(...a.bins.map(b => Math.ceil(b.c / per))), ht = r * (.5 + 1.5 * rows) + 1; let g = '';
  a.bins.forEach((b, i) => { let s = ''; const lit = i >= a.best.i && i < a.best.i + a.best.w; for (let k = 0; k < b.c; k++) { const row = Math.floor(k / per), last = b.c - row * per, j = last < per ? [1, 2, 0][k % per] : k % per; s += `<polygon points="${H.hexPts(i * slot + w * (.83 + j + row % 2 / 2), ht - r - row * r * 1.5, r * .93)}"/>`; }
    g += `<g data-i="${i}" class="${lit ? 'lit' : ''}">${s}</g>`; });
  return `<div class="re-plot re-hexes" aria-label="Length of a battle in rounds"><svg viewBox="0 0 ${(slot * n).toFixed(1)} ${ht.toFixed(1)}" aria-hidden="true">${g}</svg></div>
  <ol class="re-x re-floor" style="--n:7" aria-hidden="true">${a.bins.map((b, i) => `<li data-i="${i}" class="${i >= a.best.i && i < a.best.i + a.best.w ? 'lit' : ''}"><b>${b.k}</b><span>${num(b.v)}<em> games</em></span></li>`).join('')}</ol>`;
}
const endsFig = (a, l) => `<ol class="re-ends">${a.e.map(x => `<li style="--w:${(x.v / l.games * 100).toFixed(1)}%"><b>${pc(x.v / l.games)}</b><span class="re-lab">${x.k}</span><span class="fine num">${num(x.v)}</span><i></i></li>`).join('')}</ol>`;
let was = .5;
function bands() {
  const l = S.ladders[st.ladder], s = side(l, st.ladder), b = better(l), n = length(l), e = ends(l);
  return `<section class="re-one" aria-labelledby="q-side">${sideFig(s, was)}<div class="page re-under">${text('side', 'Does the side matter?', s)}</div></section>
  <section class="page re-two re-walk-b" aria-labelledby="q-better">${text('better', 'Does the better player win?', b)}<div>${betterFig(b)}<p class="re-say">${b.far}</p></div></section>
  <section class="page re-wide re-walk-l" aria-labelledby="q-long">${text('long', 'How long is a battle?', n)}<div>${lengthFig(n)}<p class="re-say">Rounds, left to right. The battle in the middle of the list took ${n.med}.</p></div></section>
  <section class="page re-two flip" aria-labelledby="q-end">${text('end', 'How does it end?', e)}${endsFig(e, l)}</section>
  <details class="page re-det"><summary>The four figures as tables</summary><div>${table('Who won', ['Side', 'Won', 'Share'], [['Attacker', num(s.w), pc(s.p)], ['Defender', num(s.n - s.w), pc(1 - s.p)], ['Drawn', num(l.draws), '']])}
    ${table('The higher rating', ['Points apart', 'Won', 'Games', 'Share', 'Expected'], b.f.map(x => [x.gap, num(x.w), num(x.n), pc(x.w / x.n), pc(x.e)]))}${table('Rounds', ['Rounds', 'Games', 'Share'], n.bins.map(x => [x.k, num(x.v), pc(x.v / l.games)]))}${table('The end', ['How', 'Games', 'Share'], e.e.map(x => [x.k, num(x.v), pc(x.v / l.games)]))}</div></details>`;
}
const proof = l => `<span><b class="num">${num(l.games)}</b> games</span> <span class="re-rs"><code>${esc(l.rules)}</code> <code>${esc(l.hash)}</code></span> <span>updated ${esc(S.updated)}</span>`;
const thin = l => l.games < S.threshold ? `Fewer than ${S.threshold}, so read what follows as a rumour.` : '';

/* ---- 28 days ---- */
const WD = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'], wd = iso => new Date(iso + 'T12:00').getDay();
const KIND = [['People against people', 'between people'], ['People against a bot', 'against a bot'], ['Bots among themselves', 'among bots']];
function days() {
  const d = S.days, close = D.seasons.find(s => s.ladder === 'Open Field').end, from = d.findIndex(x => x[0] > close), avg = (k, f) => Math.round(mean(d.filter(f).map(x => x[k]))), before = (x, i) => i < from, after = (x, i) => i >= from, we = x => [0, 6].includes(wd(x[0])), wk = x => !we(x);
  const a = avg(1, before), b = avg(1, after), c = avg(3, before), e = avg(3, after), week = avg(1, we) > avg(1, wk) * 1.25 && avg(3, we) < avg(3, wk) * 1.15, top = Math.max(...d.flatMap(x => x.slice(1)));
  const h = b > a * 1.7 ? 'The new season brought the people. The bots were here anyway.' : b > a * 1.2 ? 'The new season helped.' : 'The new season changed little.';
  return `<section class="page re-wide re-walk-d" aria-labelledby="q-days">${text('days', 'Who plays when?', { h, t: `Before season ${D.seasons[0].number + 1} opened, people met people ${a} times a day; since then, ${b} times. Bots among themselves went from ${c} to ${e}.${week ? ' People also keep weekends. Bots do not.' : ''}` })}
    <div class="re-days"><div class="re-plot" aria-label="Games a day, the last 28 days"><i class="re-open" style="left:${from / d.length * 100}%"><span>Season ${D.seasons[0].number + 1} opens</span></i>
      ${KIND.map(([n], k) => `<div class="re-row k${k}"><p><b>${n}</b><span class="fine">${plural(sum(d.map(x => x[k + 1])), 'game')}</span></p><div>${d.map((x, i) => `<i data-i="${i}"${we(x) ? ' class="we"' : ''} style="--h:${(x[k + 1] / top * 100).toFixed(1)}%"></i>`).join('')}</div></div>`).join('')}</div>
      <ol class="re-dates" aria-hidden="true">${d.map((x, i) => `<li class="${we(x) ? 'we' : ''}">${i === 0 || i === d.length - 1 || wd(x[0]) === 1 && i < d.length - 3 ? H.date(x[0]).replace(/ (\w{3})\w*/, i ? '' : ' $1') : ''}</li>`).join('')}</ol>
      <p class="re-say">All ladders of this server, 1 to 28 December. The low marks under the floor are weekends.</p></div>
    <details class="re-det"><summary>The 28 days as a table</summary><div>${table('Games a day', ['Day', ...KIND.map(k => H.cap(k[1]))], d.map(x => [`${WD[wd(x[0])].slice(0, 3)}, ${H.date(x[0])}`, x[1], x[2], x[3]]))}</div></details></section>`;
}

/* ---- the faction matrix ---- */
const M = S.matrix, SURE = 60, W = f => Object.values(M[f]), won = f => sum(W(f).map(x => x[0])), met = f => sum(W(f).map(x => x[1]));
const ORDER = [...D.factions].sort((a, b) => won(b) / met(b) - won(a) / met(a)), cellOf = (a, b) => ({ ...share(...M[a][b]), w: M[a][b][0], n: M[a][b][1] });
const FAR = ORDER.flatMap(a => ORDER.filter(b => b !== a && M[a][b][1] >= SURE).map(b => [a, b])).sort((x, y) => cellOf(...y).p - cellOf(...x).p)[0];
const tint = p => `--k:${Math.round(clamp(Math.abs(p - .5) / .2, 0, 1) * 100)}%;--h:var(--re-${p < .5 ? 'c' : 'w'})`;
/* What the chosen cell, row or column says, in a sentence. */
function verdict([a, b]) {
  if (!b) { const o = ORDER.filter(x => x !== a && M[a][x][1] >= SURE).sort((x, y) => cellOf(a, y).p - cellOf(a, x).p), t = x => `${x} (${pc(cellOf(a, x).p)}, ${plural(cellOf(a, x).n, 'game')})`;
    return `<h3>${a}</h3><p class="re-big">${pc(won(a) / met(a))}</p><p>${a} won ${num(won(a))} of ${num(met(a))} games and is picked ${S.usage[a]} times in 100. It does best against ${t(o[0])}, worst against ${t(o.at(-1))}.</p>`; }
  const c = cellOf(a, b), m = Math.round(c.m * 100);
  return `<h3>${a} against ${b}</h3><p class="re-big">${pc(c.p)}</p><p>${a} won ${c.w} of ${c.n} games, give or take ${m} points. ${c.n < SURE ? 'That is a rumour, not a result, so the cell stays unlit.' : c.sure ? `More than luck: ${c.p > .5 ? a : b} has the better of this one.` : 'Which is to say: nobody knows yet, and even is a fair guess.'}</p>`;
}
function matrix() {
  const c = cellOf(...FAR), top = ORDER[0], low = ORDER.at(-1), r = f => of100(won(f) / met(f)); st.pick ||= [...FAR];
  const btn = (a, b, inner, label) => `<button data-a="${a}" data-b="${b || ''}" tabindex="-1" aria-label="${label}">${inner}</button>`;
  return `<section class="page re-wide" aria-labelledby="q-mx">${text('mx', 'Which faction beats which?', { h: `${top} wins ${r(top)}, ${low} ${r(low).split(' ')[0]}.`, t: `The widest gap is ${FAR[0]} against ${FAR[1]}, ${pc(c.p)} of ${plural(c.n, 'game')}. Most of the rest is close to even, whatever the forums say.` })}
    <div class="re-mx"><div class="re-mxt"><p class="re-honest"><b>Opens with Whole Game Duel.</b> These numbers are invented to show the page.</p><div class="re-pick" id="re-pick" aria-live="polite">${verdict(st.pick)}</div></div>
    <div class="re-grid"><table aria-describedby="re-how"><caption class="vh">Win rate of the row's faction against the column's</caption><thead><tr><td></td>${ORDER.map(b => `<th scope="col">${btn(b, '', `<span>${b}</span>`, `${b}, in short`)}</th>`).join('')}</tr></thead>
      <tbody>${ORDER.map(a => `<tr><th scope="row">${btn(a, '', `<span>${a}</span><small class="num">${pc(won(a) / met(a))}, ${num(met(a))}</small>`, `${a}, ${pc(won(a) / met(a))} of ${met(a)} games`)}</th>${ORDER.map(b => { if (a === b) return '<td class="self"></td>'; const x = cellOf(a, b);
        return `<td>${btn(a, b, `<b>${Math.round(x.p * 100)}</b><small>${x.n}</small>`, `${a} against ${b}: ${pc(x.p)} of ${x.n} games${x.n < SURE ? ', too few to be sure' : ''}`).replace('<button', `<button class="${x.n < SURE ? 'few' : ''}" style="${tint(x.p)}"`)}</td>`; }).join('')}</tr>`).join('')}</tbody></table>
      <div class="re-how" id="re-how"><p>Read across: the row's faction against the column's, in percent, with the games below. Both are sorted by the overall win rate.</p><ul><li><i class="re-ramp"></i>30 to 70 %</li><li><i class="re-few"></i>fewer than ${SURE} games, so unlit</li></ul></div></div>
    <div class="re-mxs"><div class="re-fs" role="group" aria-label="Faction">${ORDER.map(f => `<button data-f="${f}">${f}</button>`).join('')}</div><div class="re-vs"></div></div></div></section>`;
}
const versus = a => `<p class="re-vh"><b>${a}</b> wins ${pc(won(a) / met(a))} of ${num(met(a))} games and is picked ${S.usage[a]} times in 100.</p><ul>${ORDER.filter(b => b !== a).sort((x, y) => cellOf(a, y).p - cellOf(a, x).p).map(b => { const c = cellOf(a, b), d = (c.p - .5) * 250;
  return `<li class="${c.n < SURE ? 'few' : ''}"><span>${b}</span><i class="re-dv" style="${tint(c.p)}"><i style="${d < 0 ? 'right' : 'left'}:50%;width:${Math.abs(d).toFixed(1)}%"></i></i><b class="num">${pc(c.p)}</b><small class="num">${plural(c.n, 'game')}</small></li>`; }).join('')}</ul><p class="fine">Outlined: fewer than ${SURE} games. The middle of each line is even.</p>`;
function wireMatrix(box) {
  const all = $$('.re-grid button', box), at = () => all.find(b => b.dataset.a === st.pick[0] && b.dataset.b === (st.pick[1] || '') && (st.pick[2] !== 'col' || b.closest('thead')) ) || all[0];
  const mark = ([a, b] = st.pick) => { all.forEach(x => { const f = x.dataset, head = !f.b; x.classList.toggle('rc', head ? f.a === (x.closest('thead') ? b || a : a) : b ? f.a === a || f.b === b : st.pick[2] === 'col' ? f.b === a : f.a === a); }); };
  const pick = x => { st.pick = [x.dataset.a, x.dataset.b, x.closest('thead') ? 'col' : '']; all.forEach(y => { y.tabIndex = y === x ? 0 : -1; y.setAttribute('aria-pressed', y === x); }); $('#re-pick').innerHTML = verdict(st.pick); mark(); };
  const cells = $$('.re-grid tr', box).map(r => [...r.children].map(c => $('button', c)));
  $('.re-grid', box).addEventListener('click', e => { const b = e.target.closest('button'); if (b) pick(b); });
  $('.re-grid', box).addEventListener('pointerover', e => { const b = e.target.closest('button'); if (b && e.pointerType === 'mouse') { $('#re-pick').innerHTML = verdict([b.dataset.a, b.dataset.b]); all.forEach(x => x.classList.toggle('hot', x === b)); } });
  $('.re-grid', box).addEventListener('pointerleave', () => { $('#re-pick').innerHTML = verdict(st.pick); all.forEach(x => x.classList.remove('hot')); });
  $('.re-grid', box).addEventListener('keydown', e => { const m = { ArrowLeft: [0, -1], ArrowRight: [0, 1], ArrowUp: [-1, 0], ArrowDown: [1, 0] }[e.key]; if (!m) return; e.preventDefault(); let r = cells.findIndex(q => q.includes(document.activeElement)), c = cells[r]?.indexOf(document.activeElement); if (r < 0) return;
    do { r += m[0]; c += m[1]; } while (cells[r] && c >= 0 && c < 10 && !cells[r][c]); const b = cells[r]?.[c]; if (b) { pick(b); b.focus(); } });
  const vs = f => { st.faction = f; $$('.re-fs button', box).forEach(b => b.setAttribute('aria-pressed', b.dataset.f === f)); $('.re-vs', box).innerHTML = versus(f); };
  $('.re-fs', box).addEventListener('click', e => { const b = e.target.closest('button'); if (b) vs(b.dataset.f); });
  pick(at()); vs(st.faction);
}

H.screen('stats', {
  title: () => 'Statistics', theme: 'dark', light: { at: [.5, .5], dim: .66 }, lightPhone: { at: [.5, .4], dim: .44 },
  html() {
    const l = S.ladders[st.ladder];
    return `<header class="page top re-head"><div class="re-row1">${tabs('stats')}<p>Ranked, finished, and all under one ruleset. The answers below are computed from them.</p></div><h1><span id="re-n">${num(l.games)}</span> battles</h1><p class="re-thin" id="re-thin">${thin(l)}</p></header>
      <div class="re-scope"><div class="re-bar"><div class="page"><div class="seg" role="group" aria-label="Ladder">${live.map(x => `<button data-ladder="${x.id}" aria-pressed="${x.id === st.ladder}">${esc(x.name)}</button>`).join('')}</div><p id="re-proof">${proof(l)}</p></div></div><div id="re-in"></div></div>
      ${days()}${matrix()}${H.foot()}`;
  },
  ready(main) {
    const box = $('#re-in');
    const draw = () => { const l = S.ladders[st.ladder]; box.innerHTML = bands(); was = l.attacker[0] / l.attacker[1]; const fig = $('.re-side', box); requestAnimationFrame(() => requestAnimationFrame(() => fig.style.setProperty('--re-s', fig.dataset.s))); H.light({ on: $('.re-aim', box) });
      const b = better(l), n = length(l);
      walk($('.re-walk-b', box), 5, i => { const x = b.f[i]; return `<b>${x.gap} points apart:</b> the higher rating won ${x.w} of ${x.n}, ${pc(x.w / x.n)}. Expected: ${pc(x.e)}.`; });
      walk($('.re-walk-l', box), 7, i => `<b>Rounds ${n.bins[i].k}:</b> ${plural(n.bins[i].v, 'game')}, ${pc(n.bins[i].v / l.games)}.`); };
    draw();
    $('.re-bar', main).addEventListener('click', e => { const b = e.target.closest('[data-ladder]'); if (!b || b.dataset.ladder === st.ladder) return; st.ladder = b.dataset.ladder; const l = S.ladders[st.ladder];
      $$('[data-ladder]', main).forEach(x => x.setAttribute('aria-pressed', x === b)); $('#re-n').textContent = num(l.games); $('#re-thin').textContent = thin(l); $('#re-proof').innerHTML = proof(l); draw(); H.say(`${b.textContent}, ${plural(l.games, 'game')}`); });
    walk($('.re-walk-d', main), S.days.length, i => { const x = S.days[i]; return `<b>${WD[wd(x[0])]}, ${H.date(x[0])}:</b> ${x[1]} between people, ${x[2]} against a bot, ${x[3]} among bots.`; });
    wireMatrix($('.re-mx', main)); return () => { was = .5; };
  },
});

/* ---- the archive ---- */
const current = r => D.ladders.some(l => l.hash === r.hash), VERB = { attacker: 'beat', defender: 'lost to', draw: 'drew with' };
const pair = (r, link) => { const n = (k, o) => `<span class="re-nm ${k === 'attacker' ? 'w' : 'c'}${r.result === k ? ' won' : r.result === 'draw' ? ' even' : ''}">${H.name(r[k], !!link)}</span>`; return `${n('attacker')} <span class="re-verb">${VERB[r.result]}</span> ${n('defender')}`; };
const watch = r => H.handover({ title: `Watch replay ${r.id}`, text: `${esc(r.attacker)} ${VERB[r.result]} ${esc(r.defender)}, ${plural(r.rounds, 'round')}. The client fetches the file, ${r.kb} KB, and plays it at your speed.`, link: `replay/${r.id}`, go: 'Watch in the client' });
const checked = r => { const n = r.id === D.replay.id ? D.replay.checks : 0; return `${H.icon('tick')}${n ? `${n} state hashes, all match` : 're-simulated, matches'}`; };
const row = r => `<li class="re-r"><time class="num" datetime="${r.date}T${r.time}">${r.time}</time><a class="re-pair" href="#replay/${r.id}">${pair(r)}</a>
  <p class="re-f"><b>${esc(r.ladder)}</b><span>${plural(r.rounds, 'round')}, ${r.minutes} min</span></p><p class="re-c"><span>${checked(r)}</span>${current(r) ? `<code>${r.hash.slice(0, 8)}</code>` : `<span class="re-old">old rules <code>${r.hash.slice(0, 8)}</code></span>`}</p>
  <button class="lnk re-w" data-watch="${r.id}" aria-label="Watch replay ${r.id} in the client">${H.icon('play')}Watch</button></li>`;
function archive() {
  const f = st.f, q = f.name.trim().toLowerCase(), list = D.replays.filter(r => (f.ladder === 'all' || r.ladder === f.ladder) && (!q || (r.attacker + '\n' + r.defender).toLowerCase().includes(q)) && (!f.now || current(r))), by = [];
  list.forEach(r => { const d = by.find(x => x[0] === r.date); d ? d[1].push(r) : by.push([r.date, [r]]); });
  const name = iso => { const a = H.dayAgo(iso); return /today|yesterday/.test(a) ? `${H.cap(a)}<span>${H.date(iso)}</span>` : `${H.date(iso)}<span>${WD[wd(iso)]}</span>`; };
  return [list.length, by.length ? by.map(([d, rs]) => `<section class="re-day"><h2>${name(d)}</h2><ol class="quiet">${rs.map(row).join('')}</ol></section>`).join('')
    : `<div class="re-none"><h2>Nothing here matches.</h2><p class="dim">${q ? `Nobody called \u201c${esc(f.name.trim())}\u201d has fought under these conditions. Not on record, at any rate.` : 'No game fits both conditions. The archive is honest about that.'}</p><button class="btn" data-clear>Show all replays</button></div>`];
}
H.screen('replays', {
  title: () => 'Replays', theme: 'dark', light: { at: [.94, .4], dim: .74 }, lightPhone: { at: [.9, .1], dim: .4 },
  html() {
    const f = st.f, names = ['all', ...new Set(D.replays.map(r => r.ladder))];
    return `<header class="page top re-head">${tabs('replays')}<h1>Replays</h1><p class="lead">A replay is the seed and the list of commands, nothing more. The server plays each one again and compares the states. Should one ever disagree, the server is wrong, and it will say so here.</p></header>
      <div class="page re-filter"><div class="seg" role="group" aria-label="Ladder">${names.map(n => `<button data-l="${esc(n)}" aria-pressed="${f.ladder === n}">${n === 'all' ? 'All' : esc(n)}</button>`).join('')}</div>
        <label class="re-find"><span class="vh">Player</span>${H.icon('search')}<input class="field" type="search" placeholder="A player's name" value="${esc(f.name)}" autocomplete="off" spellcheck="false"></label><button class="sw" role="switch" aria-checked="${f.now}"><i></i>Only the current rules</button><p class="fine" id="re-count" role="status"></p></div>
      <div class="page" id="re-list"></div>${H.foot()}`;
  },
  ready(main) {
    const f = st.f, list = $('#re-list'), head = $('.re-filter', main), draw = () => { const [n, h] = archive(); list.innerHTML = h; $('#re-count').textContent = n === D.replays.length ? `the last ${n}` : `${n} of ${D.replays.length}`; }; draw();
    head.addEventListener('click', e => { const b = e.target.closest('button'); if (!b) return; if (b.dataset.l) { f.ladder = b.dataset.l; $$('[data-l]', head).forEach(x => x.setAttribute('aria-pressed', x === b)); } else { f.now = !f.now; b.setAttribute('aria-checked', f.now); } draw(); });
    $('.field', head).addEventListener('input', e => { f.name = e.target.value; draw(); });
    list.addEventListener('click', e => { const w = e.target.closest('[data-watch]'); if (w) watch(D.replays.find(r => r.id === +w.dataset.watch)); if (e.target.closest('[data-clear]')) { Object.assign(f, { ladder: 'all', name: '', now: false }); H.render(); } });
  },
});

/* ---- one replay ---- */
function faceoff(r) {
  const full = r.rating, half = (k, i) => { const won = r.result === k, role = `${i ? 'Defended' : 'Attacked'}${r.result === 'draw' ? '' : won ? ' and won' : ' and lost'}`, now = full && r.rating[i] + r.change[i];
    return `<div class="re-slab glass ${i ? 'c' : 'w'}${won ? ' won' : ''}"><div class="re-sin"><p class="re-role tight">${role}</p><p class="re-mega"><span>${H.name(r[k])}</span></p>
      ${full ? `<div class="re-who">${H.emblem(H.tierOf(now), 76, true)}<p><b class="num">${now}</b> ${H.delta(r.change[i])}<span class="fine">${r.rating[i]} before</span></p></div>` : ''}</div></div>`; };
  return `<section class="re-face${full ? '' : ' brief'}" aria-label="Who met whom">${tabs('')}<i class="re-gap"></i>${half('attacker', 0)}${half('defender', 1)}
    <div class="re-bug cut"><p class="b1">${esc(r.ladder)}<span>replay ${r.id}</span></p><p class="b2" aria-label="${r.result === 'draw' ? 'A draw' : esc(r[r.result]) + ' won'}">${{ attacker: '1 : 0', defender: '0 : 1', draw: '\u00bd : \u00bd' }[r.result]}</p><p class="b3">${plural(r.rounds, 'round')} in ${r.minutes} min<br>${H.date(r.date)}, ${r.time}</p></div></section>`;
}
/* The battle as two beams against a common middle: how far each still reaches is what the army is worth. */
function beams(r) {
  const w = r.worth, n = w.length - 1, top = Math.max(...r.start), lost = w.map((x, i) => i ? [w[i - 1][0] - x[0], w[i - 1][1] - x[1]] : [0, 0]), tip = lost.reduce((b, x, i) => Math.abs(x[1] - x[0]) > Math.abs(lost[b][1] - lost[b][0]) ? i : b, 1);
  const X = i => i / n * 900, Y = (v, s) => 500 + s * v / top * 480, edge = k => w.map((x, i) => `${X(i).toFixed(1)} ${Y(x[k], k ? 1 : -1).toFixed(1)}`), E = [edge(0), edge(1)], shut = k => `M-900 ${500 + (k ? 3 : -3)}V${E[k][0].split(' ')[1]}L${E[k].join('L')}V${500 + (k ? 3 : -3)}z`, line = k => `M-900 ${E[k][0].split(' ')[1]}L${E[k].join('L')}`;
  const loser = lost[tip][0] > lost[tip][1] ? 0 : 1, N = [esc(r.attacker), esc(r.defender)], word = ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten'];
  const grad = (id, y1, c) => `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="500" y2="${y1}">${c.map(([o, v, a]) => `<stop offset="${o}" style="stop-color:var(${v})" stop-opacity="${a}"/>`).join('')}</linearGradient>`;
  const caps = r.moments.map(([i, side, t]) => `<li class="${side === 'attacker' ? 'w' : 'c'}${i === n ? ' end' : ''}" data-i="${i}" style="--x:${i / n * 100}%;--l:${((1 - w[i][side === 'attacker' ? 0 : 1] / top * .96) / 2).toFixed(3)}"><b class="num">${i}</b><span>${esc(t)}</span></li>`).join('');
  return { tip, n, html: `<section class="re-battle" aria-labelledby="q-tip"><div class="page re-under">${text('tip', 'Where did it tip?', { h: `In round${NB}${tip}.`, t: `Up to then it was a battle. In round${NB}${tip} ${N[loser]} lost ${num(lost[tip][loser])} worth of army, ${N[1 - loser]} ${num(lost[tip][1 - loser])}, and the other ${word[n - tip] || n - tip} rounds were paperwork.` })}<p class="re-say re-score"></p></div>
    <div class="page re-bw" style="--ea:${(w[n][0] / top).toFixed(3)};--eb:${(w[n][1] / top).toFixed(3)}"><div class="re-plot re-beams" style="--n:${n}" aria-label="What each army is still worth, by round"><svg viewBox="0 0 900 1000" preserveAspectRatio="none" aria-hidden="true"><defs>${grad('re-gw', 0, [[0, '--re-core', 1], [.16, '--re-w1', .95], [.6, '--re-w2', .85], [1, '--re-w3', .7]])}${grad('re-gc', 1000, [[0, '--re-core', 1], [.16, '--re-c1', .95], [.6, '--re-c2', .85], [1, '--re-c3', .7]])}</defs>
        <path d="${shut(0)}" fill="url(#re-gw)"/><path d="${shut(1)}" fill="url(#re-gc)"/><path class="re-ew" d="${line(0)}"/><path class="re-ec" d="${line(1)}"/></svg>
      <i class="re-now"></i>${w.map((x, i) => i ? `<svg class="re-rd${r.moments.some(m => m[0] === i) ? ' m' : ''}${i === tip ? ' tip' : ''}" data-i="${i}" viewBox="-12 -12 24 24" style="left:${i / n * 100}%" aria-hidden="true"><polygon points="${H.hexPts(0, 0, 11)}"/><text y="3.700">${i}</text></svg>` : '').join('')}</div>
      <p class="re-from w"><b>${N[0]}</b> ${num(r.start[0])}</p><p class="re-from c"><b>${N[1]}</b> ${num(r.start[1])}</p><p class="re-to w">${w[n][0] ? `${num(w[n][0])} left` : 'nothing left'}</p><p class="re-to c">${w[n][1] ? `${num(w[n][1])} left` : 'nothing left'}</p><ol class="re-caps">${caps}</ol></div>
    <div class="page"><p class="fine re-scale">Army value after every round. Both beams share one scale; the hexagons on the middle line are the rounds.</p><details class="re-det"><summary>The battle as a table</summary><div>${table('Army value after each round', ['Round', N[0], N[1], 'Ahead'], w.map((x, i) => [i || 'Start', num(x[0]), num(x[1]), `${num(Math.abs(x[0] - x[1]))} ${N[x[0] > x[1] ? 0 : 1]}`]))}</div></details></div></section>`,
    say: i => `<span>${i ? `After round ${i}` : 'At the start'}</span><b class="num"><i class="w">${num(w[i][0])}</i> : <i class="c">${num(w[i][1])}</i></b><span>${i ? `lost in that round: ${num(lost[i][0])} and ${num(lost[i][1])}` : 'as good as even'}</span>` };
}
function proofs(r) {
  const old = !current(r), rule = D.rulesets.findIndex(x => x.hash === r.hash), dl = [['Ladder', `${esc(r.ladder)}, ranked`], r.settings && ['Field', esc(r.settings).replace(/, seed .*/, '')], r.settings && ['Seed', `<code>${esc(r.settings.split('seed ')[1])}</code>`], ['Played', `${H.date(r.date, true)}, ${r.time}`], ['Length', `${plural(r.rounds, 'round')}, ${r.minutes} min`], ['Rules', `<code>${esc(r.rules)}</code>`], ['Ruleset hash', `<code>${r.hash}</code>${old ? '<span class="re-old">no longer current</span>' : ''}`], ['File', `<code>${r.id}.replay</code>, ${r.kb} KB`]].filter(Boolean);
  return `<section class="page re-two re-proof" aria-labelledby="q-ok"><div class="re-txt"><p class="re-q tight" id="q-ok">Can it be trusted?</p><h2>${H.icon('tick')}<span>${r.checks ? `${r.checks} state hashes, all match.` : 'Re-simulated, matches.'}</span></h2><p class="re-why">The server has played this file again from its seed and arrived at the same states${r.checks ? ' every time it looked' : ''}. Your client can do the same; it takes less time than reading this.${old ? ` The rules have changed since${rule > 0 ? `, on ${H.date(D.rulesets[rule - 1].date)}` : ''}; the server keeps the old ones for exactly this purpose.` : ''}</p>
      <div class="acts"><button class="btn go" data-watch="${r.id}">Watch in the client</button><button class="btn" data-file>Download, ${r.kb} KB</button></div></div>
    <dl class="quiet re-dl">${dl.map(([k, v]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join('')}</dl></section>`;
}
// A game of a player's log that the archive's sample does not hold: what the log knows, in the archive's form.
const logged = id => { for (const p of [...D.ladder, ...D.unranked]) { const g = p.log.find(g => g.id === id); if (!g) continue; const a = g.side === 'attack', won = g.result === 'D' ? 'draw' : (g.result === 'W') === a ? 'attacker' : 'defender';
  return { ...g, time: `${String(17 + id % 6).padStart(2, '0')}:${String(id * 7 % 60).padStart(2, '0')}`, attacker: a ? p.name : g.opponent, defender: a ? g.opponent : p.name, result: won, hash: g.date < D.replays[0].date.slice(0, 8) + '19' ? '91d2f07ab3c4e811' : D.replays[0].hash, kb: 9 + id % 40, minutes: Math.round(g.rounds * 1.6), verified: true }; } };
const get = arg => { const n = +(arg || D.replay.id), r = D.replays.find(x => x.id === n) || logged(n); return r && r.id === D.replay.id ? D.replay : r; };
H.screen('replay', {
  title: arg => { const r = get(arg); return r ? `Replay ${r.id}, ${r.attacker} ${VERB[r.result]} ${r.defender}` : 'No such replay'; }, theme: 'dark', light: { at: [.5, .36], dim: .84 }, lightPhone: { at: [.5, .3], dim: .5 },
  html(arg) {
    const r = get(arg); if (!r) return `<header class="page top re-head">${tabs('')}<h1>Not on record</h1><p class="lead">There is no replay ${esc(arg)} here. Numbers above ${D.replays[0].id} have yet to happen; the others never did.</p><p class="acts"><a class="btn full" href="#replays">All replays</a></p></header>${H.foot()}`;
    return `<h1 class="vh">Replay ${r.id}: ${esc(r.attacker)} ${VERB[r.result]} ${esc(r.defender)}</h1>${faceoff(r)}${r.worth ? beams(r).html : `<section class="page re-short"><p class="quiet pad">This prototype keeps one replay round by round, and it is not this one: see <a href="#replay/${D.replay.id}">${D.replay.id}, ${esc(D.replay.attacker)} against ${esc(D.replay.defender)}</a>. Below is what the archive's list knows.</p></section>`}${proofs(r)}${H.foot()}`;
  },
  ready(main, arg) {
    const r = get(arg); if (!r) { H.light({ at: innerWidth < 760 ? [.95, .3] : [.86, .62], dim: innerWidth < 760 ? .4 : .7 }); return; }
    const fit = () => $$('.re-mega', main).forEach(m => { m.style.setProperty('--f', 1); const s = m.firstElementChild; m.style.setProperty('--f', Math.min(1, m.clientWidth / s.offsetWidth * .995)); });
    fit(); document.fonts?.ready.then(fit); addEventListener('resize', fit); H.light({ on: $('.re-gap', main), dim: innerWidth < 760 ? .5 : r.worth ? .84 : .66 });
    if (r.worth) { const b = beams(r); walk($('.re-battle', main), b.n + 1, b.say, { home: b.tip, points: true }); }
    main.firstElementChild.parentElement.querySelectorAll('[data-watch]').forEach(b => b.onclick = () => watch(r));
    $('[data-file]', main).onclick = () => H.dialog(`<h2 id="dlg-t">${r.id}.replay</h2><p>${r.kb} KB: the seed, the ruleset hash and every command in order. Prototype: there is no file behind this button.</p><div class="acts"><button class="btn full" data-close>Close</button></div>`);
    return () => removeEventListener('resize', fit);
  },
});
}
