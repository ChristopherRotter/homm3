/* The library: its index and search, and the three page types: a creature on its battlefield, a rule, a quirk. */
{
const D = H.D, W = D.wiki, { $, $$, esc, num, icon, plural } = H;
const later = f => { const t = setTimeout(f, 60); return () => clearTimeout(t); };   // the router scrolls to the top after ready()

/* ---- what the library knows, looked up by id ---- */
const RULES = new Map(), FULL = new Map(W.rules.map(r => [r.id, r])), BEASTS = new Map(), QUIRKS = new Map(W.quirks.map(q => [q[0], q]));
/* The chapters: the middle part of a rule's id, in words. */
const CHAPTER = Object.fromEntries(`BAT GEO The field|SET The armies placed|TRN Rounds and turns|TER Terrain|MOV Movement|ATK Melee|RNG Shooting|DMG Damage|RET Retaliation|MOR Morale|LCK Luck|END The end|WAR War machines|HER Heroes in battle|TAC Tactics|FLE Retreat and surrender|MAG Spells|SIE Sieges|AI The original's battle AI
ADV MOV Movement|FOG Sight|OBJ Objects|MAP The map|PIK Pickups|VIS Places to visit|MON Monsters|GRD Special grounds|ARM Armies|TCH Places that teach|RWD Rewards|SEA Boats|OWN Ownership|MIN Mines|SHY Shipyards|WEK Weekly mills|DWL Dwellings|RFG The Refugee Camp|HIR Hiring|TEL Teleporters|GAR Garrisons|BON Passing bonuses|BNK Creature banks|MKT Markets|ALT The Altar of Sacrifice|HFT The Hill Fort|WMF The War Machine Factory|PRI Prisons|QST Quests|INF Places that inform|SPL Adventure spells
TWN INC Income|SIE Before the siege|CAP Capture|VIS Visitors|VEW What a viewer sees|SET The town at the start|BLD Building|EVT Town events|GRO Growth|REC Recruiting|ROW The two bars|TAV The tavern|GLD The mage guild|TRD Trades|HBL Buildings for heroes|MKT The marketplace|STK Artifact stock|SMT The blacksmith|SHY The shipyard|UNI The Magic University|TRF The Skeleton Transformer|ONC One visit only|STB The stables|TRS The Treasury|PND The Mystic Pond|LHT The Lighthouse|SGT The Lookout|NEC Necromancy|COV The Cover of Darkness|UPG Upgrades|TPT Town Portal|CGT The Castle Gate|OBL Obelisks|GRL The Grail's place|DIG The dig|GRB The Grail's building|PUZ The puzzle map|NAM The name
HER DET Details|SEC Secondary skills|ART Artifacts|SPL Spells known|WAR War machines|BAT In battle|MAN Spell points|EXP Experience|LVL Levels|CHG Changes|NEC Necromancy|ADV On the map
GAM SET Setup|HER The store of heroes|TRN Turns|CAL The calendar|RES Resources|DEC Decisions|BAT Battles on the map|MET Meetings|MAN Managing heroes|SYS The system actor|SPL Casting on the map|TEM Teams|END Defeat|VIC Victory|LOS Loss|SCO Score|BON Starting bonus|HCP Handicap|DIF Difficulty|RUM Rumours
CPU TRN The turn|SIM Simulated combat|STA The turn's start|SPL Spells valued|SKL Skills valued|ART Artifacts valued|ARM Armies|TRD Trades|TWN Towns valued|OBJ Objects valued|PTH The search|PLN Planning|WLK The walk|ANS Answers
RMG SET Settings|TPL Templates|ZON Zones|TER Terrain|OBJ Generators|TWN Towns|CON Obstacles and lanes|OBS Junctions and shores|MIN Mines|TRS Treasure|RDR Roads|WRT The writer|AIM What a map is measured by
KER RNG Chance|HSH The state hash|MOD Modifiers`.split('\n').flatMap(l => l.slice(4).split('|').map(x => [l.slice(0, 4).trim() + '-' + x.slice(0, x.indexOf(' ')), x.slice(x.indexOf(' ') + 1)])));
const FAMILY = new Map(W.families.map(f => {
  const ch = new Map(); for (const [id, title] of W.index[f.id]) { const c = id.slice(0, id.lastIndexOf('-')); if (!ch.has(c)) ch.set(c, []); ch.get(c).push({ id, title, family: f, chapter: c }); }
  for (const l of ch.values()) l.forEach((r, i) => RULES.set(r.id, Object.assign(r, { at: i, all: l }))); return [f.id, { ...f, chapters: ch, code: W.index[f.id][0][0].slice(0, 3) }]; }));
const total = RULES.size, chapter = c => CHAPTER[c] || c;
for (const [town, l] of Object.entries(W.bestiary)) l.forEach(([id, name, level, up], i) => BEASTS.set(id, { id, name, level, town, base: up, next: up ? l[i + 1] : null, prev: i && l[i - 1][3] ? l[i - 1] : null }));
/* The rules in one plain sentence each; the catalogue says it exactly. */
const PLAIN = {
  'BAT-RET-003': 'A Griffin strikes back twice a round, a Royal Griffin every time, everyone else once.',
  'BAT-RET-001': 'Whoever is hit in melee and lives hits back, with what is left of the stack.',
  'BAT-RET-002': 'Some attackers leave no opening: the target does not strike back, and loses nothing by it.',
  'BAT-TRN-003': 'When every stack has acted, a new round begins and all retaliations are back.',
  'BAT-ATK-001': 'A stack strikes from any hex where it touches its target. Getting there is part of the attack.',
  'BAT-LCK-002': 'A lucky strike counts its base damage twice: 1, 2 or 3 chances in 24 at luck +1, +2, +3.',
  'BAT-DMG-007': 'A Dread Knight has one chance in five to count its base damage twice.',
};
/* Quirks: what each profile does. The ledger's classes come in many spellings; there are four answers. */
const FATE = q => /withdrawn|retired/i.test(q[1]) || !q[2] || q[2] === 'none:' ? 'none' : q[4] ? 'flag' : /preserve|faithful|accepted|^no$/.test(q[2]) ? 'kept' : /fix-optional/.test(q[2]) ? 'off' : 'fixed';
const SAYS = {   // [in base:faithful, in base:strict-fixed, what kind of thing it is]
  flag: ['as the original', 'as intended', 'A slip with a flag of its own. The profile decides.'], fixed: ['as intended', 'as intended', 'Fixed in every profile. There is no flag, and nothing to discuss.'],
  kept: ['as the original', 'as the original', 'Harmless and accepted. Every profile keeps it, without a flag.'], off: ['as intended', 'as intended', 'It has a flag, and the flag is off in both profiles.'], none: ['no difference', 'no difference', 'Withdrawn: on a second look the original was right.'],
};
const AREA = { battle: 'Battle', adventure: 'Adventure map', town: 'Towns', computer: 'The computer player', rmg: 'Map generator' };
const bare = t => t.replace(/\s*\((?=[^)]*(?:exploit class|retired|survey|batch|\bE\d\d|\bT\d|-Q\d))[^)]*\)/g, '').replace(/`/g, '');

/* Ids inside a text become links, names from the code become code. "BAT-ATK-001/002" and "BAT-DMG-007..009" are two links each. */
const link = (id, t = id) => RULES.has(id) ? `<a class="wi-id" href="#rule/${id}">${t}</a>` : QUIRKS.has(id) ? `<a class="wi-id" href="#quirk/${id}">${t}</a>` : `<span class="wi-id">${t}</span>`;
const linked = (text, self) => esc(text).replace(/\b((?:[A-Z]{3}-[A-Z]{2,3}-)\d{3})((?:\/\d{3}|\.\.\d{3})*)|\b((?:BAT|ADV|TWN|AI|RMG)-QUIRK-\d+|Q-\d{4})\b|\b([a-z]{2,}(?:[._][a-z0-9]{2,})+(?:\[\w\])?)|\b(0x[0-9A-F]+)\b/g, (m, a, more, q, code, hex) => code || hex ? `<code>${m}</code>` : q ? link(q)
  : (a === self ? `<span class="wi-id">${a}</span>` : link(a)) + more.replace(/(\/|\.\.)(\d{3})/g, (_, s, n) => (s === '/' ? '/' : ' to ') + link(a.slice(0, -3) + n, n)));
const crumbs = l => `<nav class="wi-crumbs" aria-label="Where this is"><a href="#wiki">Library</a>${l.map(([t, h]) => h ? `<a href="${h}">${t}</a>` : `<span>${t}</span>`).join('')}</nav>`;
const KIND = { wiki: 'Wiki', vcmi: 'VCMI', observation: 'Observed', 'original-data': 'Original data' };
const sources = l => `<ul class="wi-src">${l.map(s => `<li><b>${KIND[s.kind] || esc(s.kind)}</b><div><p>${linked(s.ref)}</p>${s.url ? `<a href="${esc(s.url)}" rel="noreferrer">${esc(new URL(s.url).hostname)}${icon('out')}</a>` : '<span class="fine">In the repository, not on the web.</span>'}</div>${s.confidence ? `<span class="wi-conf">${esc(s.confidence)} confidence</span>` : ''}</li>`).join('')}</ul>`;

/* ---- drawing ---- */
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
function griffin(id) {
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
  out += part(smooth([[600, 940], [676, 930], [734, 940], [752, 964], [742, 985], [560, 985], [540, 962]]), { w: 12, b: 1, s: 3, warm: .4 });
  // a paw: three toes, each with a claw
  const paw = (x, y) => [[0, 0, 36, 38], [32, 5, 33, 33], [62, 11, 28, 27]].map(([dx, dy, rx, ry]) => part(smooth([[x + dx + rx * .5, 978], [x + dx + rx * 1.02, 966], [x + dx + rx * 1.42, 990, 1], [x + dx + rx * .9, 990], [x + dx + rx * .4, 987]]), { ...small, c: 'nail' }) + part(smooth([[x + dx - rx * .2, y + dy - ry], [x + dx + rx * .7, y + dy - ry * .72], [x + dx + rx * 1.12, y + dy + ry * .1], [x + dx + rx * .82, 986], [x + dx - rx * .9, 986], [x + dx - rx, y + dy - ry * .3]]), { ...small, warm: .6 })).join('');
  // torso and neck
  out += part(smooth([[706, 235], [676, 300], [652, 366], [612, 440], [552, 520], [480, 586], [430, 680], [500, 790], [610, 822], [712, 794], [782, 730], [824, 640], [840, 556], [826, 470], [806, 400], [808, 335], [800, 260]]), { w: 36, wy: 14 });
  // the rump behind, the thigh in front of it; tufts where the lion begins
  out += part(smooth([[566, 560], [476, 590], [394, 650], [340, 738], [322, 838], [344, 922], [390, 972], [440, 986], [560, 986], [610, 960], [650, 820], [664, 742], [640, 660], [604, 600]]), { w: 34, wy: 20, cold: .5, warm: 1 });
  out += part(smooth([[452, 720], [530, 668], [612, 684], [660, 742], [668, 806], [636, 868], [590, 914], [640, 934], [652, 962], [640, 986], [470, 986], [412, 950], [388, 880], [404, 790]]), { w: 34, wy: 22, s: 3.5, cold: .95, warm: 0 });
  out += `<path class="fold" d="M536 668 C470 694 414 756 402 840"/><path class="fold" d="M424 910 C446 938 482 948 524 940" opacity=".7"/>`;
  out += paw(604, 958);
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
  // far ear, head, the open beak, near ear
  out += part(smooth([[760, 190], [746, 126], [712, 74, 1], [706, 140], [708, 200], [724, 226]]), small);
  out += part(smooth([[676, 316, 1], [672, 262], [690, 208], [728, 172], [778, 156], [824, 166], [850, 196], [846, 244], [826, 290], [806, 344, 1], [788, 316], [772, 376, 1], [752, 326], [728, 370, 1], [714, 316], [690, 346, 1]]), { w: 24, wy: 12, b: 1, s: 4 });
  out += `<path class="nos" d="M778 272 C800 262 850 262 912 274 L890 296 C850 300 806 296 778 272Z"/>`;
  out += part(smooth([[776, 274, 1], [812, 280], [858, 282], [896, 288, 1], [872, 306], [832, 312], [796, 300]]), { w: 9, b: 0, wy: -5, s: 2.6 });
  out += part(smooth([[826, 184], [872, 174], [922, 192], [952, 236], [954, 286], [938, 326, 1], [924, 290], [896, 270], [846, 266], [776, 274, 1], [812, 246], [832, 214]]), { w: 16, b: 1, s: 3.5 });
  out += `<path class="cere" d="M842 188 C862 204 866 236 846 262"/><path class="nos" d="M878 206 q14 -5 21 6 q-12 5 -21 -6Z"/>`;
  out += part(smooth([[770, 184], [738, 124], [664, 58, 1], [676, 126], [698, 188], [738, 226]]), { w: 12, b: 1, s: 3.5 });
  out += part(smooth([[752, 190], [726, 140], [686, 92, 1], [700, 146], [728, 198]]), { ...small, c: 'nail' });
  // the eye under its ridge; three strokes for the cheek
  out += `<path class="socket" d="M766 208 L842 212 C840 226 822 240 802 239 C784 238 772 226 766 208Z"/><path class="eye" d="M780 214 L837 215 C833 226 818 234 803 233 C792 232 784 225 780 214Z"/><path class="nos" d="M806 213 h14 c1 10 -3 17 -7 17 s-8 -7 -7 -17Z"/>`;
  out += part(smooth([[730, 192, 1], [768, 180], [812, 184], [866, 208, 1], [838, 214], [800, 212], [764, 210]]), { w: 6, b: 0, wy: 5, s: 2.6 });
  out += `<path class="hr wr" d="M752 244 C756 266 768 284 784 298" opacity=".7"/><path class="hr wr" d="M732 252 C736 276 748 298 764 312" opacity=".5"/><path class="hr wr" d="M712 254 C716 280 726 304 740 320" opacity=".35"/>`;
  return `<svg class="wi-art" viewBox="60 -240 1130 1250" role="img" aria-label="A griffin sits in the light of two lamps, one foreleg raised to strike"><defs>${defs}</defs>${out}</svg>`;
}

/* ---- the battlefield: 15 by 11 hexes, seen from the attacker's side. Even rows are shifted half a hex to the right (BAT-GEO-001). ---- */
const S3 = Math.sqrt(3), COLS = 15, ROWS = 11, HOME = [2, 5], FW = 1328, FH = 298;   // HOME: the front hex; the rear one is to its left (BAT-GEO-002)
const planX = (c, r) => S3 * (c + .5 + (r & 1 ? 0 : .5)), planY = r => 1.5 * r + 1, BACK = 1 / 1.34;
const see = (x, y) => { const s = 1 / (1.34 - .34 * y / 17), u = S3 * 15.5; return [FW / 2 + (x - u / 2) * FW / u * s, 6 + (s - BACK) / (1 - BACK) * FH, s]; };
const away = (c, r, [c0, r0] = HOME) => { const dy = Math.abs(r - r0), dx = Math.abs(planX(c, r) - planX(c0, r0)) / S3; return Math.round(Math.max(dy, dx + dy / 2)); };
const cell = (c, r, k = .94) => Array.from({ length: 6 }, (_, i) => { const a = (i * 60 - 90) * R; return see(planX(c, r) + k * Math.cos(a), planY(r) + k * Math.sin(a)); });
const poly = p => p.map(q => f1(q[0]) + ' ' + f1(q[1])).join(' ');
const CELLS = Array.from({ length: COLS * ROWS }, (_, i) => { const c = i % COLS, r = Math.floor(i / COLS), d = away(c, r); return { c, r, d, k: r === HOME[1] && (c === HOME[0] || c === HOME[0] - 1) ? 'me' : d <= W.griffin.speed ? 'near' : d <= W.royal_griffin.speed ? 'far' : 'out' }; });
const COUNT = k => CELLS.filter(x => x.k === k).length;
const flights = d => { const [g, r] = [W.griffin, W.royal_griffin].map(x => Math.ceil(d / x.speed)), w = n => ['', 'One flight', 'Two flights', 'Three flights'][n]; return g === r ? `${w(g)} for either.` : `${w(r)} for the Royal Griffin, ${w(g).split(' ')[0].toLowerCase()} for the Griffin.`; };
const tell = ({ c, r, d, k }) => k === 'me' ? 'It stands here, on two hexes. The front one counts.'
  : `${plural(d, 'hex', 'hexes')} away. ${flights(d)}${c ? '' : ' Only the rear hex fits here.'}`;
function field() {
  const h = 9;   // the plate's thickness at the front
  const plates = CELLS.map(x => { const p = cell(x.c, x.r), t = h * p[0][2], low = [p[1], p[2], p[3], p[4]], side = [...low, ...low.slice().reverse().map(([a, b]) => [a, b + t])], glow = x.k === 'near' ? 1 - .075 * (x.d - 1) : x.k === 'far' ? .92 - .09 * (x.d - 7) : 1;
    return `<g class="c ${x.k}" style="--i:${f1(glow * 10) / 10}" data-c="${x.c}" data-r="${x.r}" tabindex="${x.c === 3 && x.r === 5 ? 0 : -1}" role="img" aria-label="Column ${x.c + 1}, row ${x.r + 1}: ${tell(x)}"><polygon class="s" points="${poly(side)}"/><polygon class="p" points="${poly(p)}"/><polygon class="l" points="${poly(p)}"/></g>`; }).join('');
  // the row it stands in carries the distances
  const marks = CELLS.filter(x => x.r === HOME[1] && x.c > HOME[0] && x.d > 1).map(x => { const [a, b, s] = see(planX(x.c, x.r), planY(x.r)); return `<text class="${x.k}" transform="translate(${f1(a)} ${f1(b + 5)}) scale(${f1(s * 10) / 10} ${f1(s * 7) / 10})">${x.d}</text>`; }).join('');
  const [mx, my] = see((planX(1, 5) + planX(2, 5)) / 2, planY(5));
  return { mx, my, svg: `<svg class="wi-field" viewBox="0 0 ${FW} ${FH + 20}" role="group" aria-label="The battlefield, 15 by 11 hexes. Arrow keys walk over it."><defs>
      <linearGradient id="wi-w" x1="0" y1="0" x2="1" y2="1"><stop offset="0" class="wa"/><stop offset="1" class="wb"/></linearGradient><linearGradient id="wi-c" x1="1" y1="0" x2="0" y2="1"><stop offset="0" class="ca"/><stop offset="1" class="cb"/></linearGradient>
      <filter id="wi-bl" x="-40%" y="-90%" width="180%" height="280%"><feGaussianBlur stdDeviation="13 5"/></filter></defs>
    ${plates}<g class="marks" aria-hidden="true">${marks}</g>
    <g class="shade" filter="url(#wi-bl)" aria-hidden="true"><path class="sw" d="M${mx - 60} ${my + 12}L${mx + 90} ${my + 16}L${mx + 330} ${my - 34}L${mx + 210} ${my - 52}Z"/><path class="sc" d="M${mx + 60} ${my + 14}L${mx - 90} ${my + 12}L${mx - 250} ${my - 20}L${mx - 150} ${my - 36}Z"/><ellipse cx="${mx}" cy="${my + 8}" rx="104" ry="15"/></g></svg>` };
}
/* What lies over the figure: the flight to the hex pointed at. */
function flight(x) {
  if (!x || x.k === 'me') return ''; const a = see(planX(...HOME), planY(HOME[1])), b = see(planX(x.c, x.r), planY(x.r)), top = Math.min(a[1], b[1]) - 26 - x.d * 13;
  return `<polygon class="to ${x.k}" points="${poly(cell(x.c, x.r))}"/>${x.c > 1 || (x.c && x.r !== HOME[1]) ? `<polygon class="to rear ${x.k}" points="${poly(cell(x.c - 1, x.r))}"/>` : ''}<path class="arc ${x.k}" d="M${f1(a[0])} ${f1(a[1])}C${f1(a[0] + (b[0] - a[0]) * .25)} ${f1(top)} ${f1(a[0] + (b[0] - a[0]) * .75)} ${f1(top)} ${f1(b[0])} ${f1(b[1])}"/>
    <g transform="translate(${f1(b[0])} ${f1(b[1] - 34)})"><path class="flag" d="M-21 -19h42v30h-14l-7 9-7-9h-14z"/><text class="ft" y="3">${x.d}</text></g>`;
}

/* ---- a creature ---- */
const LABEL = [['attack', 'Attack'], ['defense', 'Defence'], ['damage', 'Damage'], ['hit_points', 'Hit points'], ['speed', 'Speed'], ['growth', 'Growth a week'], ['cost', 'Cost in gold'], ['fight_value', 'Fight value'], ['ai_value', 'AI value']];
const val = (c, k) => k === 'cost' ? c.cost.gold : k === 'damage' ? c.damage.join('\u2013') : c[k], raw = (c, k) => k === 'cost' ? c.cost.gold : k === 'damage' ? c.damage[1] : c[k];
const beast = (id, name, cl = '') => `<a class="${cl}" href="#creature/${id}"${id === 'griffin' ? ' data-g' : ''}>${esc(name)}</a>`;
const neighbours = (town, now) => { const l = W.bestiary[town], lv = [...new Set(l.map(x => x[2]))].sort((a, b) => a - b);
  return `<section class="page wi-near"><h2>${town === 'Neutral' ? 'Others of no town' : `Also at the ${esc(town)}`}</h2><ol>${lv.map(n => `<li><span class="num">${n}</span><span>${l.filter(x => x[2] === n).map(x => x[0] === now ? `<b aria-current="page">${esc(x[1])}</b>` : beast(x[0], x[1])).join('')}</span></li>`).join('')}</ol></section>`; };
const BEHIND = ['BAT-RET-003', 'BAT-RET-001', 'BAT-RET-002', 'BAT-TRN-003', 'BAT-ATK-001', 'BAT-LCK-002'], ALSO = ['BAT-GEO-002', 'BAT-MOV-002', 'BAT-TER-001', 'BAT-MOR-001'];
const code = t => t.split('\n').map(l => esc(l).replace(/^(\[\[.*\]\])$/, '<b>$1</b>').replace(/^(\w+)( = )/, '<i>$1</i>$2')).join('\n');

function griffinPage() {
  const a = W.griffin, b = W.royal_griffin, q = W.quirk, F = field(), up = F.my + 13, gw = 520;
  return `<article class="wi wi-beast"><div class="wi-scene" data-show="both">
    <div class="wi-title">${crumbs([['Creatures', '#wiki/creatures'], ['Castle, level 3']])}<h1>${esc(a.name)}</h1><div class="glass cut wi-say"><p>${esc(W.griffin_text)}</p></div></div>
    <div class="wi-ground">${F.svg}<div class="wi-stand" style="left:${f1((F.mx - gw * .533) / FW * 100)}%;top:${f1(up / (FH + 20) * 100)}%;width:${f1(gw / FW * 100)}%">${griffin('wg')}<i class="wi-heart"></i></div><svg class="wi-over" viewBox="0 0 ${FW} ${FH + 20}" aria-hidden="true"></svg></div>
    <div class="wi-reach"><div class="seg" role="group" aria-label="Whose reach"><button data-show="griffin" aria-pressed="false">Griffin</button><button data-show="royal" aria-pressed="false">Royal Griffin</button><button data-show="both" aria-pressed="true">Both</button></div>
      <p class="wi-key"><span class="near"><i></i><b class="num">${COUNT('near')}</b> hexes within speed ${a.speed}</span><span class="far"><i></i><b class="num">${COUNT('far')}</b> more within speed ${b.speed}</span></p><p class="wi-tell" aria-live="polite">Both fly. The front hex counts.</p></div></div>
  <section class="page wi-stages"><div class="quiet pad"><table><caption><h2>Both stages</h2></caption><thead><tr><td></td><th scope="col">${esc(a.name)}</th><th scope="col">${esc(b.name)}</th><th scope="col">Change</th></tr></thead><tbody>${LABEL.map(([k, l]) => { const d = raw(b, k) - raw(a, k); return `<tr class="${d ? 'ch' : ''}"><th scope="row">${l}</th><td>${val(a, k)}</td><td>${val(b, k)}</td><td>${d ? H.sgn(d) : 'same'}</td></tr>`; }).join('')}
      <tr class="ch"><th scope="row">Retaliations a round</th><td>2</td><td class="w">no limit</td><td></td></tr></tbody></table><p class="fine">Ruleset <code>base:faithful</code>, hash <code>${D.rulesets[0].hash}</code>.</p></div>
    <dl class="wi-can"><div><dt>Strikes back</dt><dd>Twice a round. The Royal Griffin does it every time it is hit, until there is nothing left to do it with.</dd></div><div><dt>Flies</dt><dd>Over stacks, obstacles and walls. It has to land on two free hexes.</dd></div><div><dt>Takes two hexes</dt><dd>Strikes with either of them, and can be struck on either.</dd></div><div><dt>Lives</dt><dd>Resurrection brings it back. Animate Dead does not.</dd></div></dl></section>
  <section class="page wi-rules"><h2>The rules behind it</h2><div class="quiet">${BEHIND.map(id => { const r = FULL.get(id); return `<details><summary><span class="tight wi-no">${id}</span><span class="wi-plain"><b>${esc(r.title)}</b>${esc(PLAIN[id])}</span><span class="wi-st">${icon('tick')}${esc(r.status)}</span>${icon('more', 'wi-more')}</summary><div class="wi-open"><p>${linked(r.summary, id)}</p>${sources(r.sources)}<p><a href="#rule/${id}">The rule's own page</a></p></div></details>`; }).join('')}</div>
    <p class="wi-also">It also moves under ${ALSO.map(id => `${link(id)} ${esc(RULES.get(id).title)}`).join('; ')}.</p></section>
  <section class="page wi-qk"><a class="glass cut" href="#quirk/${q.id}"><span class="tight wi-no">${q.id}</span><h2>${esc(q.title)}</h2><p>A Griffin whose side has no hero never strikes luckily under <code>base:faithful</code>, whatever its luck says. Under <code>base:strict-fixed</code> it does.</p><span class="lnk">The quirk, both sides of it</span></a></section>
  <section class="page wi-mod" id="wi-mod"><div><h2>For modders</h2><p>An override changes a creature and leaves the pack alone. This one gives the Griffin five more hit points and a third retaliation. The ruleset it makes has a hash of its own.</p>
      <dl><div><dt>Id</dt><dd><code>base:griffin</code>, <code>base:royal_griffin</code></dd></div><div><dt><code>packs/base/core.toml</code></dt><dd class="fields"><code>speed</code> <code>cost</code> <code>growth</code> <code>fight_value</code> <code>ai_value</code> <code>flags</code> <code>upgrades</code></dd></div><div><dt><code>packs/base/battle.toml</code></dt><dd class="fields"><code>attack</code> <code>defense</code> <code>damage</code> <code>hit_points</code> <code>abilities</code></dd></div></dl></div>
    <div class="wi-code"><pre class="code" tabindex="0">${code(W.override)}</pre><button class="btn" data-copy>${icon('copy')}<span>Copy the override</span></button></div></section>
  ${neighbours('Castle', 'griffin')}${H.foot()}</article>`;
}
/* Every other creature: what the pack's list says of it, and that the rest is not here. */
function plainBeast(x) {
  const kin = x.next ? `Upgrades to ${beast(x.next[0], x.next[1])}.` : x.prev ? `Upgraded from ${beast(x.prev[0], x.prev[1])}.` : 'It has no upgrade.';
  return `<article class="wi"><header class="page top wi-flat">${crumbs([['Creatures', '#wiki/creatures'], [`${esc(x.town)}, level ${x.level}`]])}<h1>${esc(x.name)}</h1><div class="glass cut wi-say"><p>${kin} Its id is <code>base:${esc(x.id)}</code>.</p><p>Its numbers stand in <code>packs/base/core.toml</code> and <code>battle.toml</code>. This prototype carries one creature's, and that is ${beast('griffin', 'the Griffin')}.</p></div></header>${neighbours(x.town, x.id)}${H.foot()}</article>`;
}
const copy = (b, text, node) => { const t = $('span', b), w = t.textContent; const done = s => { t.textContent = s; H.say(s); setTimeout(() => t.textContent = w, 1800); };
  navigator.clipboard?.writeText(text).then(() => done('Copied'), () => { getSelection().selectAllChildren(node); done('Selected, press Ctrl C'); }) ?? done('Not copied'); };

H.screen('creature', {
  title: a => BEASTS.get(a || 'griffin')?.name || 'No such creature', theme: 'light', light: { at: [.2, .44], dim: .9, cold: { at: [.93, .6], dim: .4 } }, lightPhone: { at: [.3, .5], dim: .5, cold: { at: [.95, .5], dim: .7 } },
  html: a => { a = a === 'royal_griffin' ? 'griffin' : a || 'griffin'; return a === 'griffin' ? griffinPage() : BEASTS.has(a) ? plainBeast(BEASTS.get(a)) : missing('No such creature', 'The packs hold 146, and none of them is called', a); },
  ready(main, a) {
    const scene = $('.wi-scene', main); if (!scene) { H.light({ at: innerWidth < 760 ? [.5, .1] : [.78, .3], dim: .7 }); return; }
    H.light({ on: $('.wi-heart', scene) }); const over = $('.wi-over', scene), line = $('.wi-tell', scene), rest = line.textContent, svg = $('.wi-field', scene);
    const at = g => CELLS[+g.dataset.r * COLS + +g.dataset.c], point = g => { over.innerHTML = g ? flight(at(g)) : ''; line.textContent = g ? tell(at(g)) : rest; line.classList.toggle('on', !!g); };
    svg.addEventListener('pointerover', e => point(e.target.closest('.c'))); svg.addEventListener('pointerleave', () => point(document.activeElement?.closest?.('.c'))); svg.addEventListener('focusin', e => point(e.target.closest('.c'))); svg.addEventListener('focusout', () => point(null));
    svg.addEventListener('keydown', e => { const g = e.target.closest('.c'), s = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1], Home: [-COLS, 0], End: [COLS, 0] }[e.key]; if (!g || !s) return; e.preventDefault();
      const n = $(`[data-c="${H.clamp(+g.dataset.c + s[0], 0, COLS - 1)}"][data-r="${H.clamp(+g.dataset.r + s[1], 0, ROWS - 1)}"]`, svg); g.tabIndex = -1; n.tabIndex = 0; n.focus(); });
    const show = k => { scene.dataset.show = k; $$('.wi-reach [data-show]', scene).forEach(b => b.setAttribute('aria-pressed', b.dataset.show === k)); $('.wi-key', scene).innerHTML = KEY[k]; };
    const KEY = { both: $('.wi-key', scene).innerHTML, griffin: `<span class="near"><i></i><b class="num">${COUNT('near')}</b> of 163 hexes within speed ${W.griffin.speed}</span>`, royal: `<span class="far"><i></i><b class="num">${COUNT('near') + COUNT('far')}</b> of 163 hexes within speed ${W.royal_griffin.speed}</span>` };
    $('.wi-reach .seg', scene).onclick = e => { const b = e.target.closest('button'); if (b) show(b.dataset.show); }; if (a === 'royal_griffin') show('royal');
    $('[data-copy]', main).onclick = e => copy(e.currentTarget, W.override, $('.wi-code .code', main));
  },
});
const missing = (h, t, a) => `<article class="wi"><header class="page top wi-flat">${crumbs([])}<h1>${h}</h1><div class="glass cut wi-say"><p>${t} <code>${esc(a)}</code>.</p><p><a href="#wiki">Ask the library</a></p></div></header>${H.foot()}</article>`;

/* ---- a rule ---- */
const nth = ['first', 'second', 'third', 'fourth', 'fifth', 'sixth', 'seventh', 'eighth', 'ninth', 'tenth'];
const sentences = t => t.split(/(?<=[^.][.])\s+(?=[A-Z])/);
const test = t => { const p = t.split('::'), n = p.pop(); return `<li><b>${esc(H.cap(n.replace(/quirk_bat_quirk_(\d+)/, 'BAT-QUIRK-$1').replace(/quirk_q(\d{4})/, 'Q-$1').replace(/_/g, ' ')))}</b><code>${esc(p.join('::'))}::<wbr>${esc(n).replace(/_/g, '_<wbr>')}</code></li>`; };
const rowOf = (r, now) => `<li><a href="#rule/${r.id}"${r.id === now ? ' aria-current="page"' : ''}><span class="num">${r.id.slice(-3)}</span><span>${esc(bare(r.title))}</span></a></li>`;
function rulePage(r) {
  const f = r.family, x = FULL.get(r.id), [a, b, c] = r.id.split('-'), fam = [...FAMILY.get(f.id).chapters.values()].flat(), i = fam.indexOf(r), step = (n, w) => n ? `<a class="wi-step" href="#rule/${n.id}" rel="${w}"><span class="fine">${w === 'prev' ? 'Before it' : 'After it'}</span><span class="tight wi-no">${n.id}</span><span>${esc(n.title)}</span></a>` : '<span></span>';
  const clash = x?.sources.some(s => /disagrees/.test(s.ref));
  return `<article class="wi wi-rule"><header class="page top">${crumbs([['Rules', '#wiki/rules'], [esc(f.name), '#wiki/' + f.id], [esc(chapter(r.chapter)), `#wiki/${f.id}/${b}`]])}
      <div class="wi-idline" aria-label="${r.id}"><a href="#wiki/${f.id}" aria-label="${a}: ${esc(f.name)}, ${f.rules} rules"><b>${a}</b><span>${esc(f.name)}, ${f.rules}</span></a><i>-</i><a href="#wiki/${f.id}/${b}" aria-label="${b}: ${esc(chapter(r.chapter))}, ${r.all.length} rules"><b>${b}</b><span>${esc(chapter(r.chapter))}, ${r.all.length}</span></a><i>-</i><span class="wi-n"><b>${c}</b><span>${r.all.length === 1 ? 'the only one' : 'the ' + (nth[r.at] || r.at + 1 + 'th')}</span></span></div></header>
    <div class="page quiet wi-sheet"><div class="wi-text"><h1>${esc(r.title)}</h1>${x ? `<p class="lead">${esc(PLAIN[r.id])}</p><div class="wi-exact">${sentences(x.summary).map(s => `<p>${linked(s, r.id)}</p>`).join('')}</div>`
      : `<p class="lead">This prototype holds seven rules in full, and this is not one of them.</p><p>Its statement, sources and tests stand in <code>docs/rules/catalog/${f.id}.toml</code> under this id. What is true here is its place: ${esc(f.name)}, ${esc(chapter(r.chapter))}.</p><p>The seven: ${W.rules.map(y => link(y.id)).join(', ')}.</p>`}</div>
      <aside class="wi-margin"><dl>${x ? `<div><dt>Status</dt><dd>${esc(H.cap(x.status))}</dd></div><div><dt>Quirks</dt><dd>${x.quirks.length ? x.quirks.map(q => `${link(q)} ${esc(bare(QUIRKS.get(q)?.[1] || ''))}`).join('<br>') : 'None known'}</dd></div>` : ''}<div><dt>Ruleset</dt><dd><code>base:faithful</code><br><code>${D.rulesets[0].hash}</code></dd></div></dl>
        <nav aria-label="The chapter"><h2>${esc(chapter(r.chapter))}</h2><ol class="wi-list">${(r.all.length > 9 ? r.all.slice(Math.max(0, r.at - 3), Math.max(0, r.at - 3) + 7) : r.all).map(y => rowOf(y, r.id)).join('')}</ol>${r.all.length > 9 ? `<a href="#wiki/${f.id}/${b}">All ${r.all.length}</a>` : ''}</nav></aside></div>
    ${x ? `<section class="page wi-proof"><div><h2>${plural(x.sources.length, 'source')}</h2>${sources(x.sources)}<p class="fine">${clash ? 'One source disagrees and says so in its note.' : 'No note says that these disagree. The catalogue has no field for it, so that is all this page can say.'}</p></div><div><h2>${plural(x.tests.length, 'test')}</h2><ul class="wi-tests">${x.tests.map(test).join('')}</ul></div></section>` : ''}
    <nav class="page wi-steps" aria-label="Before and after">${step(fam[i - 1], 'prev')}${step(fam[i + 1], 'next')}</nav>${H.foot()}</article>`;
}
H.screen('rule', {
  title: a => RULES.has(a) ? `${a} ${RULES.get(a).title}` : 'No such rule', theme: 'light', light: { at: [.86, .2], dim: .7 }, lightPhone: { at: [.6, .06], dim: .28 },
  html: a => RULES.has(a) ? rulePage(RULES.get(a)) : missing('No such rule', `The catalogue holds ${num(total)}, and none of them is called`, a),
  // ids differ in width: one that is too long for the page is set smaller
  ready(main) { const l = $('.wi-idline', main); if (!l) return; const fit = () => { l.style.setProperty('--fit', 1); l.style.setProperty('--fit', Math.min(1, l.parentElement.clientWidth / (l.lastElementChild.getBoundingClientRect().right - l.getBoundingClientRect().left))); };
    fit(); document.fonts?.ready.then(fit); addEventListener('resize', fit); return () => removeEventListener('resize', fit); },
});

/* ---- a quirk: two lamps, two readings; each profile stands under the one it takes ---- */
function quirkPage(q) {
  const x = q[0] === W.quirk.id ? W.quirk : null, fate = FATE(q), says = SAYS[fate], l = W.quirks.filter(y => y[3] === q[3]), i = l.indexOf(q);
  const profile = (n, way) => `<li><code>base:${n}</code><span>${x ? (way === says[0] && n === 'faithful' ? 'The flag is on' : 'The flag is off') : fate === 'flag' ? (n === 'faithful' ? 'Its flag is on' : 'Its flag is off') : fate === 'off' ? 'Its flag is off' : 'No flag'}</span></li>`;
  const under = way => { const o = [['faithful', says[0]], ['strict-fixed', says[1]]].filter(p => p[1] === way); return o.length ? `<ul>${o.map(p => profile(p[0], way)).join('')}</ul>` : '<p class="fine">No profile stands here.</p>'; };
  const side = (k, h, t, way) => `<section class="glass ${k} wi-half" data-bend="80"><h2>${h}</h2><p>${t}</p><div class="wi-who">${fate === 'none' ? '' : under(way)}</div></section>`;
  const none = 'Not in this prototype.', step = (n, w) => n ? `<a class="wi-step" href="#quirk/${n[0]}" rel="${w}"><span class="fine">${w === 'prev' ? 'Before it' : 'After it'}</span><span class="tight wi-no">${n[0]}</span><span>${esc(bare(n[1]))}</span></a>` : '<span></span>';
  return `<article class="wi wi-quirk"><header class="page top">${crumbs([['Quirks', '#wiki/quirks'], [AREA[q[3]], '#wiki/quirks/' + q[3]]])}<p class="tight wi-qid">${q[0]}</p><h1${bare(q[1]).length > 34 ? ' class="long"' : ''}>${esc(bare(q[1]))}</h1><p class="lead">${x ? 'The screen shows luck. The dice were never told.' : says[2]}</p></header>
    <div class="page wi-two">${side('warm', 'The original', x ? linked(x.original) : none, 'as the original')}${side('cold', 'As intended', x ? linked(x.intended) : none, 'as intended')}</div>
    <div class="page quiet wi-sheet"><div class="wi-text">${x ? `<h2>The flag</h2><div class="wi-flag"><code>${esc(x.flag)}</code><button class="btn" data-copy>${icon('copy')}<span>Copy</span></button></div><p>On, the engine does what the original did. Off, it does what was meant. ${says[2]} A ruleset may set it either way and gets a hash of its own for it.</p><h2>Sources</h2>${sources([{ kind: 'wiki', ref: 'Luck: "originally, luck never worked for creatures without a hero"', url: x.urls[0] }, { kind: 'wiki', ref: 'Halfling: its luck of +1 is shown and does nothing without a hero', url: x.urls[1] }])}`
      : `<h2>What is known here</h2><p>The title, the area and what the two profiles do. The original's exact behaviour, the sources and the test are in <code>docs/rules/${{ battle: 'quirks-ledger', adventure: 'quirks-adventure', town: 'quirks-town', computer: 'quirks-ai', rmg: 'quirks-rmg' }[q[3]]}.md</code>. This prototype holds one quirk in full: ${link('Q-0003')}.</p>`}</div>
      <aside class="wi-margin"><dl>${x ? `<div><dt>Impact</dt><dd>${esc(H.cap(x.impact))}</dd></div><div><dt>Rule</dt><dd>${link(x.rule)} ${esc(RULES.get(x.rule).title)}</dd></div><div><dt>Test</dt><dd class="wi-tests"><ul>${test(x.test)}</ul></dd></div><div><dt>Decided</dt><dd>${H.date(x.decided)}, by the project's owner</dd></div>` : `<div><dt>Area</dt><dd>${AREA[q[3]]}</dd></div>`}</dl></aside></div>
    <nav class="page wi-steps" aria-label="Before and after">${step(l[i - 1], 'prev')}${step(l[i + 1], 'next')}</nav>${H.foot()}</article>`;
}
H.screen('quirk', {
  title: a => QUIRKS.has(a) ? `${a} ${bare(QUIRKS.get(a)[1])}` : 'No such quirk', theme: 'light', light: { at: [.5, .92], dim: .95 }, lightPhone: { at: [.2, .6], dim: .5, cold: { at: [.8, .6], dim: 1 } },
  html: a => QUIRKS.has(a) ? quirkPage(QUIRKS.get(a)) : missing('No such quirk', `The ledger holds ${W.quirks.length}, and none of them is called`, a),
  ready(main) { const b = $('[data-copy]', main); if (b) b.onclick = () => copy(b, W.quirk.flag, $('.wi-flag code', main)); },
});

/* ---- the search: every id and name the library has ---- */
const SHELF = [
  ...[...RULES.values()].map(r => ({ k: 'Rules', id: r.id, t: r.title, by: `${r.family.name}, ${chapter(r.chapter)}`, h: '#rule/' + r.id })),
  ...[...BEASTS.values()].map(b => ({ k: 'Creatures', id: '', t: b.name, by: `${b.town}, level ${b.level}`, h: '#creature/' + b.id })),
  ...W.spells.map(s => ({ k: 'Spells', id: '', t: s[1], by: s[4] === 'ability' ? 'a creature\'s ability' : `${s[3].length > 1 ? 'every school' : s[3][0]}, level ${s[2]}`, h: '#wiki/spell/' + s[0] })),
  ...W.quirks.map(q => ({ k: 'Quirks', id: q[0], t: bare(q[1]), by: AREA[q[3]], h: '#quirk/' + q[0] })),
  ...W.guides.map((g, i) => ({ k: 'How to', id: '', t: g[0], by: g[1], h: '#wiki/guide/' + i })),
].map(x => ({ ...x, s: `${x.id} ${x.t}`.toLowerCase(), b: x.by.toLowerCase() }));
const rx = w => w.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
function find(q) {
  const ws = q.toLowerCase().trim().split(/\s+/).filter(Boolean), hit = [];
  for (const x of SHELF) { let v = 0; for (const w of ws) { const i = x.s.indexOf(w); if (i < 0) { if (x.b.includes(w)) { v += 1; continue; } v = -1; break; } v += x.t.toLowerCase().startsWith(w) ? 40 : x.id.toLowerCase().startsWith(w) ? 30 : i === 0 || /\W/.test(x.s[i - 1]) ? 20 : 6; } if (v > 0) hit.push([v * 100 - x.t.length + (x.t.toLowerCase() === q.toLowerCase().trim() || x.id.toLowerCase() === q.toLowerCase().trim() ? 9000 : 0), x]); }
  hit.sort((a, b) => b[0] - a[0]); const g = new Map(); for (const [, x] of hit) { if (!g.has(x.k)) g.set(x.k, []); g.get(x.k).push(x); } return { n: hit.length, g, ws };
}
const marked = (t, ws) => { const r = new RegExp(`(${ws.map(rx).join('|')})`, 'gi'); return t.split(r).map((p, i) => i % 2 ? `<mark>${esc(p)}</mark>` : esc(p)).join(''); };
function results(q, all) {
  const { n, g, ws } = find(q); if (!n) return `<div class="quiet pad wi-none"><p class="disp">Nothing under that name.</p><p>Not among ${num(total)} rules, ${BEASTS.size} creatures, ${W.spells.length} spells and ${W.quirks.length} quirks. The index knows titles and ids, not the full text.</p></div>`;
  return `<div class="quiet wi-hits">${[...g].map(([k, l]) => { const c = all === k ? l.length : k === 'Rules' ? 8 : 5; return `<section><h2>${k}<span class="num">${l.length}</span></h2><ul>${l.slice(0, c).map(x => `<li><a href="${x.h}">${x.id ? `<span class="tight wi-no">${marked(x.id, ws)}</span>` : ''}<b>${marked(x.t, ws)}</b><span class="fine">${esc(x.by)}</span></a></li>`).join('')}</ul>${l.length > c ? `<button class="lnk" data-all="${k}">All ${l.length}</button>` : ''}</section>`; }).join('')}</div>`;
}

/* ---- the rules as a floor: a hexagon for each, in the catalogue's order; a change of tone is a new chapter ---- */
function island(f) {
  // the smallest hexagon that holds them all, read like a page; what it holds too much is missing at the top, so that it stands
  let m = 1; while (3 * m * (m + 1) + 1 < f.rules) m++; const at = [];
  for (let y = -m; y <= m; y++) for (let x = -m; x <= m; x++) if (Math.abs(x + y) <= m) at.push([x + y / 2, y * S3 / 2]);
  at.splice(0, at.length - f.rules); const w = 2 * m + 1.12, x0 = -w / 2, y0 = at[0][1] - .62, h = m * S3 / 2 + .62 - y0;
  let i = 0; const cells = [...f.chapters.values()].map((l, t) => l.map(r => { const p = at[i++]; return `<polygon class="${t % 2 ? 'o' : ''}${FULL.has(r.id) ? ' full' : ''}" data-r="${r.id}" points="${H.hexPts(p[0], p[1], .54)}"/>`; }).join('')).join('');
  return `<svg viewBox="${f1(x0 * 10) / 10} ${f1(y0 * 10) / 10} ${f1(w * 10) / 10} ${f1(h * 10) / 10}" style="--w:${f1(w * 10) / 10}" aria-hidden="true">${cells}</svg>`;
}
/* Inside a chapter its name need not be said on every line. */
const brief = l => { const p = l[0].title.match(/^[^:]{6,}: /)?.[0]; return p && l.filter(x => x.title.startsWith(p)).length > l.length / 2 ? l.map(x => x.title.startsWith(p) ? { ...x, title: H.cap(x.title.slice(p.length)) } : x) : l; };
const openFamily = (f, r) => `<div class="quiet wi-fam"><div class="wi-famh"><h3>${esc(f.name)}</h3><p class="fine">${esc(f.about)}. ${plural(f.rules, 'rule')} in ${plural(f.chapters.size, 'chapter')}.</p><button class="btn" data-shut>Close</button></div><div class="wi-chs">${[...f.chapters].map(([c, l]) => `<section id="wi-${c}"><h4><span class="num">${c}</span>${esc(chapter(c))}</h4><ol class="wi-list">${brief(l).map(x => rowOf(x, r)).join('')}</ol></section>`).join('')}</div></div>`;

const SCHOOLS = ['air', 'fire', 'water', 'earth'];
const spell = s => `<span id="wi-s-${s[0]}" class="${s[4] === 'adventure' ? 'map' : ''}">${esc(s[1])}</span>`;
const spells = () => { const of = (l, s) => W.spells.filter(x => x[2] === l && x[3].length === 1 && x[3][0] === s), every = W.spells.filter(x => x[3].length > 1), own = W.spells.filter(x => x[4] === 'ability');
  return `<table class="wi-spt"><thead><tr><th scope="col">Level</th>${SCHOOLS.map(s => `<th scope="col">${H.cap(s)}</th>`).join('')}</tr></thead><tbody>${[1, 2, 3, 4, 5].map(l => `<tr><th scope="row" class="num">${l}</th>${SCHOOLS.map(s => `<td data-s="${H.cap(s)}">${of(l, s).map(spell).join('') || '<span class="fine">none</span>'}</td>`).join('')}</tr>`).join('')}</tbody></table>
    <dl class="wi-spo"><div><dt>In every school</dt><dd>${every.map(spell).join('')}</dd></div><div><dt>Not in the book: what creatures do</dt><dd>${own.map(spell).join('')}</dd></div></dl>`; };
const towns = Object.keys(W.bestiary).filter(t => t !== 'Neutral' && t !== 'Conflux').concat('Conflux');
const beasts = () => `<table class="wi-bst"><thead><tr><th scope="col">Level</th>${[1, 2, 3, 4, 5, 6, 7].map(l => `<th scope="col" class="num">${l}</th>`).join('')}</tr></thead><tbody>${towns.map(t => `<tr><th scope="row">${t}</th>${[1, 2, 3, 4, 5, 6, 7].map(l => `<td data-l="${l}">${W.bestiary[t].filter(x => x[2] === l).map(x => beast(x[0], x[1])).join('')}</td>`).join('')}</tr>`).join('')}</tbody></table>
    <p class="wi-neu"><b>Of no town</b> ${W.bestiary.Neutral.map(x => beast(x[0], x[1])).join(' ')}</p>`;
const quirkRows = (area, only) => { const l = W.quirks.filter(q => q[3] === area), s = only ? l.filter(q => FATE(q) === 'flag') : l;
  return `<table class="wi-qt"><thead><tr><th scope="col">Id</th><th scope="col">Quirk</th><th scope="col"><code>base:faithful</code></th><th scope="col"><code>base:strict-fixed</code></th></tr></thead><tbody>${s.map(q => { const y = SAYS[FATE(q)], w = v => `<td class="${v === 'as the original' ? 'wm' : v === 'as intended' ? 'cd' : ''}">${v}</td>`; return `<tr><td class="tight">${q[0]}</td><td><a href="#quirk/${q[0]}">${esc(bare(q[1]))}</a></td>${w(y[0])}${w(y[1])}</tr>`; }).join('')}</tbody></table>${s.length ? '' : '<p class="pad">None that the profiles treat differently.</p>'}`; };
const differ = W.quirks.filter(q => FATE(q) === 'flag').length;

let area = 'battle', only = true;
H.screen('wiki', {
  title: () => 'The library', theme: 'light', light: { at: [.97, .12], dim: .78, cold: { at: [.97, .5], dim: .8 } }, lightPhone: { at: [.1, .6], dim: .5, cold: { at: [.95, .5], dim: .7 } },
  html: () => `<div class="wi wi-lib"><header class="page top wi-door"><h1>Library</h1><form class="glass pill wi-ask" role="search" data-bend="90" data-bezel="34">${icon('search')}<label class="vh" for="wi-q">Search the library</label><input id="wi-q" type="search" autocomplete="off" spellcheck="false" placeholder="retaliation, Q-0003, griffin"><kbd>/</kbd></form>
      <p class="wi-hold" aria-live="polite">${num(total)} rules, ${BEASTS.size} creatures, ${W.spells.length} spells, ${W.quirks.length} quirks. All of it by name.</p></header>
    <div id="wi-hits" class="page" hidden></div><div id="wi-rest">
    <section class="page wi-isl" id="wi-rules"><div class="wi-h"><h2>The rules</h2><p id="wi-cap">A hexagon is a rule. Where the tone changes, a new chapter begins. Seven stand out: they open in full.</p></div><div class="wi-row">${W.families.map((f, i) => `<button style="--lamp:var(--${i < 4 ? 'near' : 'far'});--t:${f1(Math.abs(i - 3.5) / 3.5 * 100) / 100}" aria-expanded="false" data-f="${f.id}">${island(FAMILY.get(f.id))}<span class="wi-lab"><b>${esc(f.name)}</b><span class="num">${f.rules}</span></span></button>`).join('')}</div><div id="wi-fam"></div></section>
    <section class="page wi-bs" id="wi-creatures"><div class="wi-hp"><div class="wi-h"><h2>The creatures</h2><p>By town and level, both stages. Conflux came late, so four of its own are filed under no town.</p></div><a class="wi-perch" href="#creature/griffin" aria-label="The Griffin, the one that is drawn">${griffin('wl')}</a></div><div class="quiet">${beasts()}</div></section>
    <div class="page wi-mid"><section id="wi-spells"><div class="wi-h"><h2>The spells</h2><p>By school and level. In <i>italics</i>: cast on the map, not in battle.</p></div>${spells()}</section>
      <section id="wi-guides"><div class="wi-h"><h2>How to</h2></div><ol class="wi-how">${W.guides.map((g, i) => `<li><a href="#wiki/guide/${i}">${esc(g[0])}</a><span class="fine">${esc(g[1])}</span></li>`).join('')}</ol></section></div>
    <section class="page" id="wi-quirks"><div class="wi-h"><h2>The quirks</h2><p>The ledger has ${W.quirks.length} entries, a few of them since withdrawn. In ${differ} the two profiles part: <code>base:faithful</code> keeps the slip, <code>base:strict-fixed</code> does not.</p></div>
      <div class="wi-bar"><div class="seg" role="group" aria-label="Area">${Object.entries(AREA).map(([k, n]) => `<button data-area="${k}" aria-pressed="${k === area}">${n}</button>`).join('')}</div><button class="sw" role="switch" aria-checked="${only}"><i></i>Only where they part</button></div><div class="quiet" id="wi-qt">${quirkRows(area, only)}</div></section></div>${H.foot()}</div>`,
  ready(main, arg) {
    const q = $('#wi-q', main), hits = $('#wi-hits', main), rest = $('#wi-rest', main), cap = $('#wi-cap', main), said = cap.textContent, hold = $('.wi-hold', main), held = hold.innerHTML, stops = [];
    H.light({ on: innerWidth < 760 ? undefined : null, at: innerWidth < 760 ? [.6, .16] : [.74, .3] });
    const url = s => history.replaceState(null, '', '#wiki' + (s ? '/' + s : ''));
    /* search */
    const ask = all => { const v = q.value.trim(); hits.hidden = !v; rest.hidden = !!v; hits.innerHTML = v ? results(v, all) : ''; const n = v && find(v).n; hold.innerHTML = n ? `${plural(n, 'entry', 'entries')}. <span class="wi-keys">Arrow keys choose, Enter opens, Escape clears.</span>` : held; url(v ? 'find/' + encodeURIComponent(v) : ''); };
    q.oninput = () => ask(); $('.wi-ask', main).onsubmit = e => { e.preventDefault(); const a = $('a', hits); if (a) location.hash = a.hash; };
    const move = (e, l) => { const i = l.indexOf(document.activeElement), n = e.key === 'ArrowDown' ? i + 1 : e.key === 'ArrowUp' ? i - 1 : null; if (n == null) return; e.preventDefault(); (n < 0 ? q : l[Math.min(n, l.length - 1)]).focus(); };
    const keys = e => { if (e.key === '/' && !/INPUT|SELECT|TEXTAREA/.test(document.activeElement.tagName)) { e.preventDefault(); scrollTo(0, 0); q.focus(); q.select(); } if (e.key === 'Escape' && q.value) { q.value = ''; ask(); q.focus(); } };
    main.firstElementChild.addEventListener('keydown', e => { if (!hits.hidden && (e.target === q || hits.contains(e.target))) move(e, $$('a', hits)); }); document.addEventListener('keydown', keys); stops.push(() => document.removeEventListener('keydown', keys));
    hits.onclick = e => { const b = e.target.closest('[data-all]'); if (b) { ask(b.dataset.all); $('a', hits)?.focus({ preventScroll: true }); } };
    /* the families */
    const row = $('.wi-row', main), fam = $('#wi-fam', main);
    const open = (id, c, r, go) => { $$('[data-f]', row).forEach(b => b.setAttribute('aria-expanded', b.dataset.f === id)); row.classList.toggle('some', !!id); fam.innerHTML = id ? openFamily(FAMILY.get(id), r) : ''; url(id ? id + (c ? '/' + c : '') : '');
      if (go && id) { const t = (r && $('[aria-current]', fam)) || (c && $(`#wi-${FAMILY.get(id).code}-${c}`, fam)) || fam; t.scrollIntoView({ block: r || c ? 'center' : 'nearest' }); }
      else if (id && fam.getBoundingClientRect().top > innerHeight * .62) scrollBy({ top: row.getBoundingClientRect().top - 24, behavior: H.still.matches ? 'auto' : 'smooth' }); };
    row.onpointerover = e => { const r = RULES.get(e.target.dataset?.r); cap.innerHTML = r ? `<b class="tight">${r.id}</b> ${esc(r.title)}` : said; }; row.onpointerleave = () => { cap.textContent = said; };
    row.onclick = e => { const b = e.target.closest('[data-f]'); if (!b) return; const shut = b.getAttribute('aria-expanded') === 'true' && !e.target.dataset.r; open(shut ? '' : b.dataset.f, '', e.target.dataset.r, !!e.target.dataset.r); };
    fam.onclick = e => { if (e.target.closest('[data-shut]')) { const b = $('[aria-expanded=true]', row); open(''); b?.focus(); } };
    /* the quirks */
    const draw = () => { $('#wi-qt', main).innerHTML = quirkRows(area, only); $$('[data-area]', main).forEach(b => b.setAttribute('aria-pressed', b.dataset.area === area)); };
    $('.wi-bar', main).onclick = e => { const b = e.target.closest('[data-area]'), s = e.target.closest('.sw'); if (b) area = b.dataset.area; if (s) { only = !only; s.setAttribute('aria-checked', only); } if (b || s) draw(); };
    /* a place asked for in the address */
    const [a, b] = [arg.split('/')[0], arg.split('/').slice(1).join('/')], to = s => stops.push(later(() => $(s, main)?.scrollIntoView({ block: 'start' })));
    if (a === 'find') { q.value = b; ask(); } else if (FAMILY.has(a)) stops.push(later(() => open(a, b, '', true)));
    else if (a === 'spell') { const s = $('#wi-s-' + b, main); s?.classList.add('hit'); stops.push(later(() => s?.scrollIntoView({ block: 'center' }))); }
    else if (a === 'guide') { to('#wi-guides'); const go = { 0: '#creature/griffin', 3: '#quirk/Q-0003', 4: '#servers' }[b], g = W.guides[b]; if (g) stops.push(later(() => H.dialog(`<h2 id="dlg-t">${esc(g[0])}</h2><p>${go ? 'The guide is not written into this prototype. The page it would send you to is.' : 'The guide is not written into this prototype.'}</p><div class="acts">${go ? `<a class="btn full" href="${go}" data-close>Open that page</a>` : ''}<button class="btn" data-close>Close</button></div>`))); }
    else if (a === 'quirks') { if (AREA[b]) { area = b; draw(); } to('#wi-quirks'); } else if (a) to('#wi-' + a);
    return () => { stops.forEach(f => f()); H.close(); };
  },
});
}
