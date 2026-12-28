/* The foundation of round 2: the light, the glass, the emblems and seats, the router. Every screen registers itself with
   H.screen(); see README.md, "How a screen is built". No framework, no build. */
'use strict';
const H = { D: window.DATA, screens: {}, night: 'quiet', versions: {} };
{
const D = H.D, $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const still = matchMedia('(prefers-reduced-motion: reduce)'), solid = matchMedia('(prefers-reduced-transparency: reduce)');
const root = document.documentElement;
H.$ = $; H.$$ = $$; H.still = still;

/* ---- words and numbers ---- */
H.esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
H.cap = s => s[0].toUpperCase() + s.slice(1);
H.num = v => String(v).replace(/\B(?=(\d{3})+(?!\d))/g, '\u202f');                       // 1 284, a thin space
H.sgn = v => v > 0 ? '+' + v : v < 0 ? '\u2212' + -v : '\u00b10';
H.pct = (a, n) => n ? Math.round(a / n * 100) + ' %' : 'no games';
H.plural = (n, w, m) => `${H.num(n)} ${n === 1 ? w : m || w + 's'}`;
H.mmss = s => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
H.mins = m => m < 60 ? `${m} min` : `${Math.floor(m / 60)} h${m % 60 ? ` ${m % 60} min` : ''}`;
const MONTH = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
H.date = (iso, year) => { const [y, m, d] = iso.split('-').map(Number); return `${d} ${MONTH[m - 1]}${year || y !== 2026 ? ' ' + y : ''}`; };
H.dayAgo = iso => { const n = Math.round((new Date(D.today) - new Date(iso)) / 864e5); return n <= 0 ? 'today' : n === 1 ? 'yesterday' : n < 14 ? `${n} days ago` : H.date(iso); };
H.ago = a => /min|h$|days$/.test(a) ? a + ' ago' : a;
H.say = t => { $('#live').textContent = t; };
H.clamp = (v, a, b) => Math.max(a, Math.min(b, v));
H.everyone = [...D.ladder, ...D.unranked]; H.who = n => H.everyone.find(p => p.name === n);
H.ladder = id => D.ladders.find(l => l.id === id);
/* A ladder's players, the ranked first; null when it has no games yet. */
H.standings = id => id === 'open-field' ? H.everyone : D.standings[id] || null;

/* ---- marks ---- */
const SHOULDERS = 'M8 60V47c0-7 5-11 11-12l6-1h7l15 12v14z';
H.mark = (bot, cl = '') => `<svg class="mark ${cl}" viewBox="4 0 46 60" aria-hidden="true">${bot
  ? `<path d="M16 5h18l7 7v18H16z"/><path class="ms" d="M20.5 14.5h16v5.500h-16z"/><path d="M25 1h3v5h-3z"/><path d="${SHOULDERS}"/><path class="ms" d="M17 46h9v3h-9zM17 52h9v3h-9z"/>`
  : `<circle cx="28" cy="18" r="12.5"/><path d="${SHOULDERS}"/>`}</svg>`;
const ICON = {
  play: 'M7 4.5v15l12-7.5z', up: 'M12 6l7 11H5z', down: 'M12 18L5 7h14z', same: 'M5 10.4h14v3.200H5z', x: 'M6.300 4.500L12 10.200l5.700-5.700 1.800 1.800L13.800 12l5.700 5.700-1.800 1.800L12 13.800l-5.700 5.700-1.800-1.800L10.200 12 4.500 6.300z',
  clock: 'M12 3a9 9 0 1 0 .01 0zm1.200 9.800L17 15l-1.200 2-5-3.100V7h2.400z', out: 'M5 5h7v2.400H7.400v9.200h9.200V12H19v7H5zM13.600 4H20v6.400h-2.400V8.100l-6.200 6.200-1.700-1.700 6.200-6.200h-2.300z',
  tick: 'M4.500 12.500l2-2 3.500 3.500 7.500-8 2 2-9.500 10z', more: 'M5 8.500l2-2 5 5 5-5 2 2-7 7.200z', next: 'M8.500 5l2-2 7 9-7 9-2-2 5-7z', plus: 'M10.700 5h2.600v5.700H19v2.600h-5.700V19h-2.600v-5.700H5v-2.600h5.700z',
  copy: 'M8 3h11v13h-2.300V5.300H8zM5 7.500h9.500V21H5z', search: 'M10.500 3.500a7 7 0 0 1 5.600 11.200l4.700 4.600-1.900 1.900-4.600-4.700A7 7 0 1 1 10.500 3.500zm0 2.600a4.400 4.400 0 1 0 0 8.800 4.400 4.400 0 0 0 0-8.800z',
};
H.icon = (n, cl = '') => `<svg class="ic ${cl}" viewBox="0 0 24 24" aria-hidden="true"><path d="${ICON[n]}"/></svg>`;
H.name = (n, link = true) => { const p = H.who(n), bot = p?.bot || /^ckpt|^random/.test(n), t = `${H.esc(n)}${bot ? `<span class="botm" title="a bot">${H.mark(true)}<span class="vh"> (bot)</span></span>` : ''}`;
  return link && p ? `<a class="pl" href="#player/${encodeURIComponent(n)}">${t}</a>` : `<span class="nm">${t}</span>`; };
H.rating = (r, d) => `<span class="num">${r}<span class="dev">\u00b1${d}</span></span>`;
const RES = { W: 'won', L: 'lost', D: 'drew' };
H.form = f => `<span class="form" role="img" aria-label="Last five, newest last: ${f.map(x => RES[x]).join(', ')}">${f.map(x => `<i class="${x}">${x}</i>`).join('')}</span>`;
H.move = m => `<span class="mv">${m ? `${H.icon(m < 0 ? 'up' : 'down')}${Math.abs(m)}<span class="vh"> ${m < 0 ? 'up' : 'down'}</span>` : `${H.icon('same')}<span class="vh">unmoved</span>`}</span>`;   // below zero is up
H.delta = v => `<span class="dl ${v > 0 ? 'pos' : v < 0 ? 'neg' : ''}">${H.sgn(v)}</span>`;

/* ---- hexagons: emblems (from the direction "floor") and seats ---- */
const hexPts = H.hexPts = (x, y, r) => Array.from({ length: 6 }, (_, i) => { const a = (i * 60 - 90) * Math.PI / 180; return [(x + r * Math.cos(a)).toFixed(2), (y + r * Math.sin(a)).toFixed(2)].join(); }).join(' ');
const RAMP = {
  unranked: ['#1a101b', '#352638', '#6d5b70', '#a897ab', '#e2d6e3'], bronze: ['#241207', '#5e3217', '#b06c3a', '#e6ac7a', '#ffe6cb'],
  silver: ['#14181a', '#454e51', '#8e9b9d', '#ced7d6', '#ffffff'], gold: ['#271802', '#74500a', '#d1951c', '#ffd069', '#fff6d6'], platinum: ['#0c211f', '#37645f', '#97c5be', '#dbf2ed', '#ffffff'],
};
H.TIERS = Object.keys(RAMP);
H.tierOf = r => [...D.bands].reverse().find(b => r >= b.low)?.tier || 'unranked';
function defs() {
  let o = ''; const lg = (id, st, a = '') => `<linearGradient id="${id}" ${a || 'x1="0" y1="1" x2="0" y2="0"'}>${st.map(([p, c, k]) => `<stop offset="${p}" stop-color="${c}"${k != null ? ` stop-opacity="${k}"` : ''}/>`).join('')}</linearGradient>`;
  for (const [t, c] of Object.entries(RAMP)) o += lg(`b-${t}`, [[0, c[2]], [.38, c[1]], [1, c[0]]]) + lg(`l-${t}`, [[0, c[4]], [.45, c[3]], [1, c[2]]], 'x1="0" y1="1" x2=".6" y2="0"') + lg(`r-${t}`, [[0, c[3]], [.4, c[2]], [1, c[1]]], 'x1="1" y1="1" x2=".4" y2="0"')
    + `<radialGradient id="g-${t}" cx=".5" cy="1" r=".75"><stop offset="0" stop-color="${c[4]}" stop-opacity=".85"/><stop offset=".45" stop-color="${c[3]}" stop-opacity=".3"/><stop offset="1" stop-color="${c[3]}" stop-opacity="0"/></radialGradient>`;
  for (const [t, c] of Object.entries(RAMP)) o += `<linearGradient id="f-${t}" gradientUnits="userSpaceOnUse" x1="0" y1="50" x2="0" y2="-50"><stop offset="0" stop-color="${c[4]}"/><stop offset=".25" stop-color="${c[3]}"/><stop offset=".55" stop-color="${c[2]}"/><stop offset="1" stop-color="${c[1]}"/></linearGradient>`;
  o += lg('cl', [[0, '#fffdf2'], [.5, '#f1fbf8'], [1, '#ffffff']]) + lg('cr', [[0, '#cfe6df'], [.5, '#86b9b1'], [1, '#bfe0da']]) + `<radialGradient id="halo"><stop offset="0" stop-color="#fff" stop-opacity=".75"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>`;
  o += `<clipPath id="hx39"><polygon points="${hexPts(0, 0, 39.5)}"/></clipPath>`;
  const stop = st => st.map(([p, c, k]) => `<stop offset="${p}" stop-color="${c}"${k != null ? ` stop-opacity="${k}"` : ''}/>`).join('');
  for (const [t, a, b] of [['w', '#ff6a3c', '#ffb48c'], ['c', '#2aa7b4', '#b4eef6'], ['n', '#c9a9d6', '#fff3ea'], ['y', '#f0a51e', '#ffe9a8'], ['f', '#4b2c4e', '#8d6f90']])
    o += `<linearGradient id="hs-${t}" x1="0" y1="0" x2="1" y2="0">${stop([[0, a], [.5, b], [1, a]])}</linearGradient><radialGradient id="hh-${t}">${stop([[.45, a, .62], [1, a, 0]])}</radialGradient>`;
  o += `<radialGradient id="ht" cx=".5" cy=".3" r=".75"><stop offset="0" style="stop-color:var(--lit)"/><stop offset="1" style="stop-color:var(--lit2)"/></radialGradient><radialGradient id="hy" cx=".5" cy=".3" r=".8"><stop offset="0" stop-color="#fff3c4"/><stop offset="1" style="stop-color:var(--you)"/></radialGradient>`;
  $('#defs').innerHTML = `<defs>${o}</defs>`;
}
const slab = (y, t, tier, w = 40, gap = 0) => { const k = .57735, e = 3.2, h = (s, x0) => { const a = s * x0, b = s * w; return [[a, y + x0 * k], [b, y + w * k], [b, y + w * k + t], [a, y + x0 * k + t]]; };
  const P = a => a.map(p => p.map(v => (+v).toFixed(2)).join()).join(' '), L = h(-1, gap), R = h(1, gap), low = q => [q[3], q[2], [q[2][0], q[2][1] + e], [q[3][0], q[3][1] + e]];
  return `<polygon points="${P(low(L))}" fill="${RAMP[tier][4]}"/><polygon points="${P(low(R))}" fill="${RAMP[tier][3]}"/><polygon points="${P(L)}" fill="url(#l-${tier})"/><polygon points="${P(R)}" fill="url(#r-${tier})"/><path d="M${L[1]}L${L[0]}M${R[0]}L${R[1]}" stroke="${RAMP[tier][4]}" stroke-width=".9" opacity=".8" fill="none"/>`; };
const AT = [7, -12, -31], LIT = { unranked: 0, bronze: 1, silver: 2, gold: 3, platinum: 3 };
function emblem(tier, size, title) {
  const c = RAMP[tier], a = title ? `role="img" aria-label="${H.cap(tier)}"` : 'aria-hidden="true"';
  if (size <= 24) { // drawn for the pixel grid, not shrunk: outline, then one, two, three steps, then the inverse with a star
    const st = { bronze: [9.200], silver: [5.600, 9.700], gold: [3.900, 7.500, 11.100] }[tier] || [], hx = 'M8 .8L14.300 4.400V11.600L8 15.200L1.700 11.600V4.400z';
    const chev = st.map(y => `<path d="M3.600 ${y + 2.500}L8 ${y}L12.400 ${y + 2.500}" fill="none" stroke="currentColor" stroke-width="${tier === 'gold' ? 1.900 : 2.200}"/>`).join('');
    return `<svg class="em t-${tier}" width="${size}" height="${size}" viewBox="0 0 16 16" ${a}>` + (tier === 'platinum' ? `<path d="${hx}" fill="currentColor"/><path class="cutout" d="M8 2.900L9.500 6.100L13 6.600L10.300 8.500L11 12L8 10.300L5 12L5.700 8.500L3 6.600L6.500 6.100z"/>` : `<path d="${hx}" fill="none" stroke="currentColor" stroke-width="1.500"${tier === 'unranked' ? ' stroke-dasharray="2.600 1.700"' : ''}/>${chev}`) + '</svg>';
  }
  const big = size >= 60, v = Array.from({ length: 6 }, (_, i) => { const q = (i * 60 - 90) * Math.PI / 180; return [Math.cos(q), Math.sin(q)]; }), sh = [.16, .30, .20, 0, .12, 0];
  const quad = (i, r1, r2) => { const p = v[i], q = v[(i + 1) % 6]; return [[p, r1], [q, r1], [q, r2], [p, r2]].map(([w, r]) => (w[0] * r).toFixed(2) + ',' + (w[1] * r).toFixed(2)).join(' '); };
  let g = `<polygon points="${hexPts(0, 0, 50)}" fill="url(#f-${tier})"/>` + v.map((_, i) => `<polygon points="${quad(i, 50, 43)}" fill="${i < 3 ? '#fff' : '#000'}" opacity="${sh[i]}"/>`).join('')
    + v.map(p => `<path d="M${(p[0] * 50).toFixed(2)} ${(p[1] * 50).toFixed(2)}L${(p[0] * 43).toFixed(2)} ${(p[1] * 43).toFixed(2)}" stroke="${c[4]}" stroke-width=".6" opacity=".45"/>`).join('')
    + `<polygon points="${hexPts(0, 0, 43)}" fill="${c[0]}"/><polygon points="${hexPts(0, 0, 41)}" fill="url(#b-${tier})"/>`;
  if (tier === 'gold' || tier === 'platinum') { let rays = ''; for (let i = -7; i <= 7; i++) { const q = (i * 11.5 - 92.9) * Math.PI / 180, q2 = ((i + .5) * 11.5 - 92.9) * Math.PI / 180; rays += `<polygon points="0,38 ${(90 * Math.cos(q)).toFixed(1)},${(38 + 90 * Math.sin(q)).toFixed(1)} ${(90 * Math.cos(q2)).toFixed(1)},${(38 + 90 * Math.sin(q2)).toFixed(1)}"/>`; } g += `<g clip-path="url(#hx39)" fill="${c[3]}" opacity="${tier === 'gold' ? .26 : .34}">${rays}</g>`; }
  g += `<polygon points="${hexPts(0, 0, 41)}" fill="url(#g-${tier})"/><g clip-path="url(#hx39)">`;
  // steps not reached are only engraved
  if (tier !== 'unranked') for (let i = 2; i >= 0; i--) g += i < LIT[tier] ? `<g class="${big ? 'sb' : ''}">${slab(AT[i], 11, tier, 42, tier === 'platinum' ? 11 : 0)}</g>` : `<path d="M-42 ${AT[i] + 24.250}L0 ${AT[i]}L42 ${AT[i] + 24.250}M-42 ${AT[i] + 35.250}L0 ${AT[i] + 11}L42 ${AT[i] + 35.250}" fill="none" stroke="${c[3]}" stroke-width="1" opacity=".34"/>`;
  if (tier === 'platinum') g += `<ellipse cx="0" cy="2" rx="17" ry="42" fill="url(#halo)"/><g class="${big ? 'sb' : ''}"><polygon points="0,-37 -8.500,-20 -8.500,16 0,34" fill="url(#cl)"/><polygon points="0,-37 8.500,-20 8.500,16 0,34" fill="url(#cr)"/><polygon points="0,-37 -8.500,-20 0,-13" fill="#fff"/><polygon points="0,-37 8.500,-20 0,-13" fill="#cfe9e4"/><polygon points="0,34 -8.500,16 0,9" fill="#fff6d6"/><polygon points="0,34 8.500,16 0,9" fill="#e3d9c4"/><path d="M0 -13V9" stroke="#fff" stroke-width=".7"/></g>`;
  g += '</g>';
  if (tier === 'unranked') g += `<polygon points="${hexPts(0, 0, 24)}" fill="none" stroke="${c[3]}" stroke-width="2.400" stroke-dasharray="6.200 3.800" stroke-dashoffset="3"/>`;
  g += `<path d="M-37 -19L-16 -31L-2 37L-14 30Z" fill="#fff" opacity=".07" clip-path="url(#hx39)"/><polygon points="${hexPts(0, 0, 40.6)}" fill="none" stroke="${c[4]}" stroke-width=".8" opacity="${{ unranked: .3, bronze: .4, silver: .55, gold: .75, platinum: .9 }[tier]}"/>`;
  g += `<path d="M-41 25.700L0 49.400L41 25.700" stroke="${c[4]}" stroke-width="1.100" fill="none" opacity=".9"/>`;
  if (tier === 'gold' || tier === 'platinum') g += v.map(p => `<polygon points="${hexPts(p[0] * 46.500, p[1] * 46.500, tier === 'gold' ? 3.200 : 4)}" fill="${tier === 'gold' ? c[3] : '#fff'}" stroke="${c[1]}" stroke-width=".9"/>`).join('');
  return `<svg class="em big t-${tier}" width="${size}" height="${(size * 1.08).toFixed(0)}" viewBox="-50 -54 100 108" ${a}>${g}</svg>`;
}
H.emblem = emblem;
/* A seat: {taken, name, bot, you, paused, team}, team 0 in the attacker's light, 1 in the defender's, others where both cross. */
H.seat = (s, size = 84, label = true) => {
  const k = s.you ? 'y' : !s.taken ? 'f' : s.team === 0 ? 'w' : s.team === 1 ? 'c' : 'n', nm = s.you ? 'You' : s.taken ? s.name || 'Player' : 'Free', r = 46, q = 8, c = r * .866, h = r / 2;
  const face = s.taken || s.you ? `url(#${s.you ? 'hy' : 'ht'})` : 'var(--free)', w = nm.length > 9 ? ` textLength="66" lengthAdjust="spacingAndGlyphs"` : '';
  return `<svg class="hx ${s.taken || s.you ? 'taken' : 'free'}${s.paused ? ' paused' : ''}" width="${size}" height="${Math.round(size * 1.16)}" viewBox="-50 -54 100 116" role="img" aria-label="${H.esc(s.you ? 'Your seat' : s.taken ? 'Taken by ' + (s.name || 'a player') : 'A free seat')}">`
    + (s.taken || s.you ? `<circle class="halo" r="66" fill="url(#hh-${k})"/>` : '')
    + `<path d="M${-c} ${h}L0 ${r}L${c} ${h}V${h + q}L0 ${r + q}L${-c} ${h + q}z" fill="url(#hs-${k})"/><polygon points="${hexPts(0, 0, r)}" fill="${face}"/>`
    + `<polygon points="${hexPts(0, 0, r - 1.200)}" fill="none" stroke="${s.taken || s.you ? '#fff' : 'var(--free-line)'}" stroke-width="${s.taken || s.you ? 1.600 : 2.200}" opacity=".85"${s.taken || s.you ? '' : ' stroke-dasharray="7 5"'}/>`
    + (s.taken || s.you ? `<g class="on" transform="translate(-9.800 -31) scale(.42)">${H.mark(s.bot).replace(/<\/?svg[^>]*>/g, '').replace(/class="ms"/g, 'fill="#fff3df"')}</g>` : `<path class="on" d="M-1.500 -26h3v9.500h9.500v3h-9.500v9.500h-3v-9.500H-11v-3h9.500z"/>`)
    + (label ? `<text y="13" font-size="15.500"${w}>${H.esc(nm)}</text>` : '') + '</svg>';
};

/* ---- the light: two beams, drawn when they move and never otherwise ---- */
const HALL = `#version 300 es
precision highp float;
uniform vec2 uR,uA,uB; uniform float uCold,uDim,uDay,uSnap; out vec4 o;
float h(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
float fbm(vec2 p){return n(p)*.55+n(p*2.1+7.)*.3+n(p*4.3+3.)*.15;}
// intensity in x, position across the cone (-1..1) in y
vec2 beam(vec2 p,vec2 L,vec2 T,float ha,float seed){
  vec2 a=normalize(T-L),v=p-L;float d=length(v),t=atan(a.x*v.y-a.y*v.x,dot(a,v))/ha;
  float edge=smoothstep(1.12,.62,abs(t)),core=exp(-t*t*2.2);
  float shaft=.82+.36*n(vec2(t*5.+seed,seed))*(1.-abs(t)*.4);
  float haze=.62+.62*fbm(p*vec2(1.7,2.6)+seed);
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
  vec3 coral=vec3(1.,.27,.13),amber=vec3(1.,.62,.24),ice=vec3(.7,.93,1.),teal=vec3(.06,.55,.58);
  vec3 wc=mix(amber,coral,smoothstep(-.7,.8,A.y)),cc=mix(teal,ice,smoothstep(-.8,.6,B.y));
  float w=A.x,c=B.x*uCold,x=w*c;
  vec3 night=vec3(.076,.03,.08)*(1.1-.5*p.y);
  night+=vec3(.05,.018,.05)*smoothstep(.95,.2,p.y)*(1.-abs(cx)*1.2);
  vec3 L=wc*w*1.5+cc*c*1.25+vec3(1.,.97,.93)*x*(1.5+uSnap*7.);
  L*=mix(1.,.93+.42*who,stands);
  night+=stands*who*(.02+.05*(w+c));
  night=night+(1.-exp(-L*1.05))*uDim;
  // the same hall in the afternoon: windows, and the beams as coloured shade
  vec3 day=vec3(.955,.915,.875);
  vec2 s=vec2(p.x/asp*5.2+p.y*1.5/ max(asp,.8)-.4,p.y);float col=fract(s.x)-.5,wi=floor(s.x);
  float win=smoothstep(.37,.33,abs(col))*smoothstep(1.02,.9,s.y+.05*wi)*smoothstep(-.1,.02,s.y);
  win*=1.-.55*smoothstep(.018,.006,abs(col))-.5*smoothstep(.012,.004,abs(fract(s.y*3.1)-.5));
  day=mix(day,vec3(1.,.985,.955),win*.5);
  vec3 ws=mix(vec3(1.,.83,.6),vec3(1.,.63,.5),smoothstep(-.7,.8,A.y)),cs=mix(vec3(.5,.79,.8),vec3(.7,.9,.95),smoothstep(-.8,.6,B.y));
  float dw=clamp(w*1.15,0.,1.)*uDim,dc=clamp(c*1.15,0.,1.)*uDim;
  day*=mix(vec3(1.),ws,dw)*mix(vec3(1.),cs,dc);day=mix(day,vec3(1.,.94,.93),clamp(x*1.7,0.,.72)*uDim);
  vec3 f=mix(night,day,uDay)+(h(gl_FragCoord.xy)-.5)/110.;
  o=vec4(f,1.);
}`;
const L = { a: [.5, .36], b: [.5, .36], at: [.5, .36], dim: 1, tdim: 1, day: 0, tday: 0, snap: 0, tsnap: 0, seek: 0, tseek: 0, cold: 1, tcold: 1, bt: null };
let wake = () => {}, anchor = null, keep = false;
/* The beams belong to a page's opening: scrolled past it, they sink to a third, so that text further down has a quiet ground. */
const sunk = () => keep ? 1 : 1 - .68 * H.clamp(scrollY / (innerHeight * .6), 0, 1);
/* H.light({ at: [x, y] in the window's share, or on: an element; dim: 0..1.2; snap: 0..1, the flash of a crossing; seek: 0..1 while something is
   searched; keep: true when the light must not sink on scrolling; cold: { at, dim }: the cold lamp's own aim and share, null for the common one }) */
H.light = o => {
  if (o.at) { L.at = o.at; anchor = null; } if (o.on !== undefined) { anchor = o.on; follow(); }
  if (o.keep != null) keep = o.keep; if (o.dim != null) L.tdim = o.dim; if (o.snap != null) L.tsnap = o.snap; if (o.seek != null) L.tseek = o.seek;
  if (o.cold !== undefined) { L.bt = o.cold?.at || null; L.tcold = o.cold?.dim ?? 1; }
  if (o.now) { L.a = [...L.at]; L.b = [...(L.bt || L.at)]; L.cold = L.tcold; L.dim = L.tdim; L.snap = L.tsnap; } wake();
};
function follow() { if (!anchor?.isConnected) return; const r = anchor.getBoundingClientRect(); L.at = [(r.left + r.width / 2) / innerWidth, H.clamp((r.top + r.height / 2) / innerHeight, .1, .9)]; }
addEventListener('scroll', () => { if (anchor) follow(); wake(); }, { passive: true });
function lamps() {
  const cv = $('#hall'), gl = cv.getContext('webgl2', { antialias: false, alpha: false, powerPreference: 'low-power' }); if (!gl) { root.classList.add('nogl'); return; }
  const mk = (t, s) => { const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x); if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(x)); return x; };
  const pr = gl.createProgram(); gl.attachShader(pr, mk(gl.VERTEX_SHADER, '#version 300 es\nvoid main(){vec2 p=vec2(gl_VertexID%2*4-1,gl_VertexID/2*4-1);gl_Position=vec4(p,0,1);}')); gl.attachShader(pr, mk(gl.FRAGMENT_SHADER, HALL)); gl.linkProgram(pr); gl.useProgram(pr);
  const U = {}; ['uR', 'uA', 'uB', 'uDim', 'uDay', 'uSnap', 'uCold'].forEach(k => U[k] = gl.getUniformLocation(pr, k));
  let run = false, last = 0;
  const size = () => { const k = Math.min(1, 1100 / Math.max(innerWidth, innerHeight)); cv.width = innerWidth * k; cv.height = innerHeight * k; gl.viewport(0, 0, cv.width, cv.height); };
  const frame = ms => {
    const dt = Math.min(.1, (ms - last) / 1000 || .016), k = still.matches ? 1 : 1 - Math.exp(-dt * 4.2), go = (v, g) => Math.abs(g - v) < .0006 ? g : v + (g - v) * k; last = ms;
    const s = still.matches ? 0 : L.seek * .16, t = ms / 1000, ga = [L.at[0] + s * Math.sin(t * .9), L.at[1] + s * .5 * Math.sin(t * .7)], bt = L.bt || L.at, gb = [bt[0] - s * Math.sin(t * .77 + 1), bt[1] + s * .5 * Math.sin(t * .6 + 2)];
    for (const i of [0, 1]) { L.a[i] = go(L.a[i], ga[i]); L.b[i] = go(L.b[i], gb[i]); }
    const td = L.tdim * sunk(); L.dim = go(L.dim, td); L.day = go(L.day, L.tday); L.snap = go(L.snap, L.tsnap); L.seek = go(L.seek, L.tseek); L.cold = go(L.cold, L.tcold);
    gl.uniform2f(U.uR, cv.width, cv.height); gl.uniform2fv(U.uA, L.a); gl.uniform2fv(U.uB, L.b); gl.uniform1f(U.uDim, L.dim); gl.uniform1f(U.uDay, L.day); gl.uniform1f(U.uSnap, L.snap); gl.uniform1f(U.uCold, L.cold); gl.drawArrays(gl.TRIANGLES, 0, 3);
    const rest = !L.seek && L.a.every((v, i) => v === ga[i]) && L.b.every((v, i) => v === gb[i]) && L.dim === td && L.day === L.tday && L.snap === L.tsnap && L.seek === L.tseek && L.cold === L.tcold;
    if (rest || document.hidden) run = false; else requestAnimationFrame(frame);
  };
  wake = () => { if (!run) { run = true; last = performance.now(); requestAnimationFrame(frame); } };
  addEventListener('resize', () => { size(); follow(); wake(); }); document.addEventListener('visibilitychange', () => document.hidden || wake()); size(); wake();
}

/* ---- the glass's edge bends what is behind it. Only Chromium takes an SVG filter behind an element; elsewhere it stays frosted. ---- */
const bends = !!window.chrome || /Chrome\//.test(navigator.userAgent), lensOf = new Map(); let lensN = 0;
function bend(el) {
  if (!bends || solid.matches) return; const W = el.offsetWidth, Ht = el.offsetHeight; if (!W || !Ht || W * Ht > 1.6e6) return;
  const cs = getComputedStyle(el), cut = el.classList.contains('cut'), r = Math.min(parseFloat(cs.borderTopLeftRadius) || 0, W / 2, Ht / 2), bz = +el.dataset.bezel || 30, S = +el.dataset.bend || 70, key = [W, Ht, r, cut, bz, S].join();
  let id = lensOf.get(key);
  if (!id) {
    id = 'lens' + lensN++; lensOf.set(key, id); const q = Math.min(1, 700 / Math.max(W, Ht)), w = Math.ceil(W * q), h = Math.ceil(Ht * q), c = document.createElement('canvas'); c.width = w; c.height = h; const g = c.getContext('2d'), im = g.createImageData(w, h), rr = Math.max(r, 2);
    const cx = 40, cy = 25, cl = Math.hypot(cx, cy);                                                        // the cut's normal
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const X = (x + .5) / q, Y = (y + .5) / q, px = X - W / 2, py = Y - Ht / 2, qx = Math.abs(px) - (W / 2 - rr), qy = Math.abs(py) - (Ht / 2 - rr); let nx, ny, d;
      if (qx > 0 && qy > 0) { const l = Math.hypot(qx, qy); d = rr - l; nx = qx / l * Math.sign(px); ny = qy / l * Math.sign(py); } else if (qx > qy) { d = rr - qx; nx = Math.sign(px); ny = 0; } else { d = rr - qy; nx = 0; ny = Math.sign(py); }
      if (cut) { const e = ((W - 25 - X) * cx + Y * cy) / cl; if (e < d) { d = e; nx = cx / cl; ny = -cy / cl; } }
      const u = 1 - H.clamp(d / bz, 0, 1), f = (1 - Math.sqrt(1 - u * u)) * .5, i = (y * w + x) * 4; im.data[i] = 128 - nx * f * 254; im.data[i + 1] = 128 - ny * f * 254; im.data[i + 2] = 128; im.data[i + 3] = 255;
    }
    g.putImageData(im, 0, 0);
    $('#defs').insertAdjacentHTML('beforeend', `<filter id="${id}" filterUnits="userSpaceOnUse" primitiveUnits="userSpaceOnUse" x="0" y="0" width="${W}" height="${Ht}" color-interpolation-filters="sRGB"><feImage href="${c.toDataURL()}" x="0" y="0" width="${W}" height="${Ht}" result="m" preserveAspectRatio="none"/><feDisplacementMap in="SourceGraphic" in2="m" scale="${S}" xChannelSelector="R" yChannelSelector="G"/></filter>`);
  }
  el.style.setProperty('--bend', `url(#${id})`);
}
const sizes = new ResizeObserver(list => list.forEach(e => bend(e.target)));
/* Call after drawing new .glass elements outside a render. Few and large: a dozen on a screen at most. */
H.glass = (scope = document) => $$('.glass', scope).forEach(e => { if (!e.dataset.lens) { e.dataset.lens = 1; sizes.observe(e); } });

/* ---- dialogs and the way into the client ---- */
const dlg = $('#dlg');
H.dialog = html => { dlg.innerHTML = `<div class="dg cut rim">${html}</div>`; if (!dlg.open) dlg.showModal(); return dlg; };
H.close = () => dlg.open && dlg.close();
dlg.addEventListener('click', e => { if (e.target === dlg || e.target.closest('[data-close]')) dlg.close(); });
/* Everything that is played is played in the client; a page only hands over. { title, text, link, note, go: the button's word, then: called when handed over } */
H.handover = o => {
  const d = H.dialog(`<h2 id="dlg-t">${o.title}</h2><p>${o.text}</p><code class="addr">h3://${H.esc(D.server.address.replace('wss://', ''))}/${H.esc(o.link)}</code>
    <p class="fine">The client compares this hall's key, <code>${H.esc(D.server.key)}</code>, with the one it knows. If they differ, it stops and says so.</p>
    <div class="acts"><button class="btn go" data-hand>${o.go || 'Open the client'}</button><button class="btn" data-close>Not now</button></div><p class="fine">${o.note ? o.note + ' ' : ''}Prototype: no client opens.</p>`);
  $('[data-hand]', d).onclick = () => { d.close(); o.then?.(); };
};

/* ---- the bar, the foot, the prototype's strip ---- */
const NAV = [['lobby', 'Lobby', ['queue']], ['ladder', 'Ladders', ['player', 'tiers', 'season']], ['stats', 'Records', ['replays', 'replay']], ['wiki', 'Library', ['creature', 'rule', 'quirk']], ['news', 'News', ['post']]];
function bar() {
  const p = H.everyone.reduce((a, b) => parseInt(b.last.age) < parseInt(a.last.age) && /min/.test(b.last.age) ? b : a), verb = { W: 'beat', L: 'lost to', D: 'drew with' };
  $('#bar').innerHTML = `<a class="ident" href="#servers"><svg viewBox="0 0 48 40" aria-hidden="true"><path class="ia" d="M2 2h9l31 36H26z"/><path class="ib" d="M46 2h-9L6 38h16z"/></svg><span>${H.esc(D.server.name)}<small>${D.server.online} online, ${D.server.games} games</small></span></a>
    <div class="tabs"><i class="lens"></i>${NAV.map(([h, n]) => `<a href="#${h}">${n}</a>`).join('')}</div><a class="qchip" id="qchip" href="#queue" hidden></a>
    <p class="latest"><a href="#replays"><b>${H.esc(p.name)}</b> ${verb[p.last.result]} <b>${H.esc(p.last.opponent)}</b> <span class="num">${H.sgn(p.last.change)}</span>, ${H.ago(p.last.age)}</a></p>`;
}
function place() { const a = $('#bar [aria-current]'), l = $('.lens'); if (!a) { l.style.opacity = 0; return; } l.style.cssText = `width:${a.offsetWidth}px;transform:translateX(${a.offsetLeft}px)`; }
H.foot = () => `<footer class="foot page"><p>${H.esc(D.note)} Pictures are drawn for this site. Not affiliated with the owner of the game.<br>${H.esc(D.server.name)}, <code>${H.esc(D.server.address)}</code>, protocol ${D.server.protocol}.</p><div class="seg" role="group" aria-label="Theme">${['auto', 'dark', 'light'].map(t => `<button data-theme-set="${t}" aria-pressed="${t === theme}">${H.cap(t)}</button>`).join('')}</div></footer>`;
/* The screens in the order a visitor would meet them; those with an argument show an example. */
const TOUR = [['lobby', 'Lobby'], ['queue', 'Queue and match'], ['ladder', 'Ladder'], ['player/Quillon', 'Player'], ['player/ckpt-41', 'Player: a bot'], ['tiers', 'The tiers'], ['season/2', 'A closed season'], ['stats', 'Statistics'], ['replays', 'Replays'], ['replay/4183', 'One replay'],
  ['wiki', 'Library'], ['creature/griffin', 'Creature'], ['rule/BAT-RET-003', 'Rule'], ['quirk/Q-0003', 'Quirk'], ['news', 'News'], ['post/0', 'A post'], ['servers', 'Halls nearby'], ['allow', 'Allow this browser'], ['down', 'Server away'], ['full', 'Server full'], ['version', 'Another version'], ['key', 'Another key'], ['lost', 'No such page'], ['kit', 'The kit']];
function strip() {
  const now = location.hash.slice(1) || 'lobby', known = TOUR.some(t => t[0] === now), s = H.screens[view], v = s?.versions;
  $('#strip').innerHTML = `<b>Round 2</b><button data-step="-1" aria-label="Previous screen">\u2039</button><button data-step="1" aria-label="Next screen">\u203a</button><label><span class="w">Screen</span><select id="st-s">${known ? '' : '<option selected>\u2026</option>'}${TOUR.map(([h, n]) => `<option value="${h}"${h === now ? ' selected' : ''}>${n}</option>`).join('')}</select></label>`
    + (v ? `<span class="g" role="group" aria-label="Version">${v.map(([k, n]) => `<button data-version="${k}" aria-pressed="${H.version(view) === k}">${k.toUpperCase()}: ${n}</button>`).join('')}</span>` : '')
    + (view === 'lobby' ? `<label><span class="w">Night</span><select id="st-n"><option value="quiet"${H.night === 'quiet' ? ' selected' : ''}>12 tables</option><option value="busy"${H.night === 'busy' ? ' selected' : ''}>200 tables</option></select></label>` : '')
    + `<label><span class="w">Theme</span><select id="st-t">${['auto', 'dark', 'light'].map(t => `<option${t === theme ? ' selected' : ''}>${t}</option>`).join('')}</select></label>`;
}
$('#strip').addEventListener('change', e => { const v = e.target.value; if (e.target.id === 'st-s') location.hash = v; if (e.target.id === 'st-t') setTheme(v); if (e.target.id === 'st-n') { H.night = v; render(); } });
$('#strip').addEventListener('click', e => { const b = e.target.closest('button'); if (!b) return; if (b.dataset.version) { H.versions[view] = b.dataset.version; render(); } if (b.dataset.step) { const i = TOUR.findIndex(t => t[0] === (location.hash.slice(1) || 'lobby')); location.hash = TOUR[(i + +b.dataset.step + TOUR.length) % TOUR.length][0]; } });
H.version = id => H.versions[id] || 'a';

/* ---- themes and the router ---- */
let theme = 'auto', view = '', leave = null, arg = '';
try { theme = localStorage.getItem('hall-theme') || 'auto'; } catch { /* a page without storage forgets */ }
const setTheme = window.setTheme = t => { theme = t; try { localStorage.setItem('hall-theme', t); } catch { /* as above */ } dress(); strip(); $$('[data-theme-set]').forEach(b => b.setAttribute('aria-pressed', b.dataset.themeSet === t)); };
/* H.dark: the theme on screen now. A screen that paints for itself listens to the "dress" event. */
function dress() { H.dark = (theme === 'auto' ? H.screens[view]?.theme || 'dark' : theme) === 'dark'; root.dataset.theme = H.dark ? 'dark' : 'light'; L.tday = H.dark ? 0 : 1; wake(); dispatchEvent(new Event('dress')); }
document.addEventListener('click', e => { const b = e.target.closest('[data-theme-set]'); if (b) setTheme(b.dataset.themeSet); });
/* H.screen(id, { title(arg), theme: 'dark' | 'light', light: { at, dim }, versions: [['a', 'name'], ['b', 'name']], html(arg) -> string, ready(main, arg) -> a function called on leaving, or nothing }) */
H.screen = (id, o) => { H.screens[id] = o; };
/* Draws the current screen again; keeps the scroll place. */
const render = H.render = () => {
  leave?.(); leave = null; const s = H.screens[view], main = $('#main'), y = scrollY; main.className = 's-' + view + ' v-' + H.version(view); dress();
  document.title = `${s.title ? s.title(arg) : H.cap(view)}, ${D.server.name}`; anchor = null; const small = innerWidth < 760; H.light({ at: small ? [.5, .1] : [.72, .34], dim: small ? .5 : .8, snap: 0, seek: 0, keep: false, cold: null, ...(small ? s.lightPhone : s.light) });
  main.innerHTML = s.html(arg); leave = s.ready?.(main, arg) || null; H.glass(); strip();
  $$('#bar .tabs a').forEach((a, i) => NAV[i][0] === view || NAV[i][2].includes(view) ? a.setAttribute('aria-current', 'page') : a.removeAttribute('aria-current')); place(); scrollTo(0, y);
};
function route() {
  const [id, ...rest] = decodeURIComponent(location.hash.slice(1) || 'lobby').split('/'), first = !view; view = H.screens[id] ? id : 'lost'; arg = rest.join('/') || (id === 'player' ? 'Quillon' : ''); if (!H.screens[view]) view = 'kit';
  scrollTo(0, 0); render(); scrollTo(0, 0); if (!first) $('#main').focus({ preventScroll: true });
}
H.start = () => { if (/[?&]clean/.test(location.search)) root.classList.add('clean'); defs(); bar(); lamps(); H.glass(); addEventListener('hashchange', route); addEventListener('resize', place); document.fonts?.ready.then(place); route(); };
}
