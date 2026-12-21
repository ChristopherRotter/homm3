'use strict';
/* The floor: one plane of hexagonal glass plates (WebGL2), lettering set flat on it (2D canvas),
   and everything the visitor touches as HTML above it. */
(() => {
const D = window.DATA, S3 = Math.sqrt(3), TAU = Math.PI * 2;
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const clamp = (v, a, b) => Math.min(b, Math.max(a, v)), mix = (a, b, t) => a + (b - a) * t;
const calm = matchMedia('(prefers-reduced-motion: reduce)');
const phone = matchMedia('(max-width: 859px)');
const num = n => n < 10000 ? String(n) : String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ' ');
const plural = (n, one, many) => `${n} ${n === 1 ? one : many || one + 's'}`;
const clock = s => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
const BOTS = new Set([...D.ladder, ...D.unranked].filter(p => p.bot).map(p => p.name));
const TIERS = ['unranked', 'bronze', 'silver', 'gold', 'platinum'];
const cap = s => s[0].toUpperCase() + s.slice(1);
const say = t => { $('#say').textContent = ''; setTimeout(() => $('#say').textContent = t, 40); };

/* ---------- marks: one person, one bot, drawn once and used by canvas and SVG ---------- */
const MARK = {
  person: 'M12 2.6a4.3 4.3 0 1 1 0 8.6a4.3 4.3 0 0 1 0-8.6zM3.6 20.6l2.3-5.7q.7-1.8 2.7-1.8h6.8q2 0 2.7 1.8l2.3 5.7z',
  bot: 'M12 1.6l4.7 2.7v5.3L12 12.3L7.3 9.6V4.300zM9 6.100v1.700h6V6.100zM3.600 20.600V15.300l2.300-2.200h3.100v2.400h6v-2.400h3.100l2.300 2.200v5.300z',
  plus: 'M11 5h2v6h6v2h-6v6h-2v-6H5v-2h6z',
  pause: 'M7 5h3.500v14H7zM13.500 5H17v14h-3.500z'
};
const PATH = Object.fromEntries(Object.entries(MARK).map(([k, d]) => [k, new Path2D(d)]));
const mark = (k, cls = '') => `<svg class="mk ${cls}" viewBox="0 0 24 24" aria-hidden="true"><path fill-rule="evenodd" d="${MARK[k]}"/></svg>`;
const who = n => BOTS.has(n) ? 'bot' : 'person';

/* ---------- tables ---------- */
const FORMATS = ['1v1', '2v2', '3v3', '2v2v2', 'Free for all'];
const freeSeats = t => t.kind === 'casual' && t.state === 'waiting' ? t.seats.filter(s => !s.taken).length : 0;
const DIR = { E: [S3, 0], NE: [S3 / 2, -1.5], NW: [-S3 / 2, -1.5], W: [-S3, 0], SW: [-S3 / 2, 1.5], SE: [S3 / 2, 1.5] };
const RING = {
  '1v1': [['W'], ['E']], '2v2': [['W', 'NW'], ['E', 'SE']], '3v3': [['NW', 'W', 'SW'], ['NE', 'E', 'SE']],
  '2v2v2': [['W', 'NW'], ['NE', 'E'], ['SE', 'SW']], six: [['NW'], ['NE'], ['E'], ['SE'], ['SW'], ['W']]
};
/* Six neighbours seat six; a double plate has eight. The formats fit the hexagon by themselves. */
function cluster(t) {
  const out = [];
  if (t.seats.length === 8) {
    const h = S3 / 2, at = [[-S3, -1.5], [0, -1.5], [S3, -1.5], [3 * h, 0], [S3, 1.5], [0, 1.5], [-S3, 1.5], [-3 * h, 0]];
    out.push({ dx: -h + .035, dy: 0, kind: 'centre', half: -1 }, { dx: h - .035, dy: 0, kind: 'centre', half: 1 });
    at.forEach(([x, y], i) => { const n = Math.hypot(x, y); out.push({ dx: x + x / n * .1, dy: y + y / n * .1, cx: x, cy: y, kind: 'seat', seat: i }); });
    return out;
  }
  const ring = RING[t.seats.length === 6 && t.teams.length === 6 ? 'six' : t.format];
  out.push({ dx: 0, dy: 0, kind: 'centre' });
  const used = t.teams.map(() => 0);
  t.seats.forEach((s, i) => {
    const team = ring[s.team], [x, y] = DIR[team[used[s.team]++]];
    let sx = 0, sy = 0; for (const d of team) { sx += DIR[d][0]; sy += DIR[d][1]; }
    const n = Math.hypot(sx, sy) || 1, push = team.length > 1 ? .17 : .1;
    out.push({ dx: x + sx / n * push, dy: y + sy / n * push, cx: x, cy: y, kind: 'seat', seat: i });
  });
  return out;
}
const cellX = (c, r) => S3 * (c + (r & 1 ? 0 : .5)), cellY = r => 1.5 * r;
const cellOf = (x, y) => { const r = Math.round(y / 1.5); return [Math.round(x / S3 - (r & 1 ? 0 : .5)), r]; };
const key = (c, r) => (c + 5000) * 10000 + r + 5000;

/* Tonight: fifteen by eleven, the field everyone here has walked across. */
const SPOT = { 417: [4, 0], 416: [8, 0], 407: [12, 1], 412: [1, 2], 409: [5, 2], 411: [9, 3], 415: [5, 5], 414: [1, 6], 410: [13, 5], 418: [9, 6], 413: [5, 8], 408: [1, 9] };
const QUEUE = { id: 'queue', kind: 'queue', format: '1v1', teams: [1, 1], seats: [{ team: 0, taken: false }, { team: 1, taken: false }], name: '', where: '', state: 'queue' };
function makeTonight() {
  const tables = D.tables.map(t => ({ ...t, seats: t.seats.map(s => ({ ...s })), at: SPOT[t.id] }));
  QUEUE.at = [9, 8];
  return { id: 'tonight', tables, all: [...tables, QUEUE], field: [0, 0, 14, 10], zones: [] };
}
/* A busy night: the same twelve tables again and again, in halls by format. */
function makeBusy() {
  const base = D.tables, tables = []; let id = 1200, seed = 7;
  const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  for (let i = 0; i < 200; i++) {
    const b = base[i % base.length];
    tables.push({ ...b, id: id - i, seats: b.seats.map(s => ({ ...s })), minutes: b.minutes == null ? b.minutes : Math.max(1, Math.round(b.minutes * (.5 + rnd()))), rnd: rnd() });
  }
  const order = t => freeSeats(t) ? 0 : t.state === 'starting' ? 1 : t.state === 'running' ? 2 : 3;
  const zones = [
    { f: '1v1', c: 0, r: 0, cols: 6, sw: 4, sh: 2, rows: 20, off: [1, 0] }, // under the plan, which hangs in the corner
    { f: 'Free for all', c: 26, r: -9, cols: 5, sw: 5, sh: 4, rows: 7, off: [1, 1] },
    { f: '2v2v2', c: 26, r: 25, cols: 6, sw: 4, sh: 4, rows: 3, off: [1, 1] },
    { f: '2v2', c: 53, r: -9, cols: 6, sw: 4, sh: 4, rows: 3, off: [1, 1] }, // these two end above the queue
    { f: '3v3', c: 53, r: 7, cols: 6, sw: 4, sh: 4, rows: 3, off: [1, 1] }];
  for (const z of zones) {
    z.tables = tables.filter(t => t.format === z.f).sort((a, b) => order(a) - order(b) || b.rnd - a.rnd);
    const need = Math.ceil(z.tables.length / z.cols);
    z.rows = Math.min(z.rows, need); z.top = z.r + 4;
    z.tables.forEach((t, i) => { // free seats nearest the visitor, that is at the front
      const row = z.rows - 1 - Math.floor(i / z.cols), col = i % z.cols;
      t.at = [z.c + z.off[0] + col * z.sw, z.top + z.off[1] + row * z.sh];
    });
    z.open = z.tables.filter(freeSeats).length;
    z.x = cellX(z.c, 1) - .6; z.y = cellY(z.r + 2.1); z.w = z.cols * z.sw * S3; z.bottom = cellY(z.top + z.rows * z.sh);
  }
  return { id: 'busy', tables, all: tables, field: [-1, -9, 76, 43], zones };
}
const NIGHTS = { tonight: makeTonight(), busy: makeBusy() };

/* ---------- state ---------- */
const st = { view: 'lobby', theme: 'auto', mode: phone.matches ? 'list' : 'floor', night: 'tonight', format: 'all', open: false, hot: null, pin: null, ladder: D.ladders[0].id };
const night = () => NIGHTS[st.night];
const matches = t => t.kind === 'queue' ? !st.open && (st.format === 'all' || st.format === '1v1') : (st.format === 'all' || t.format === st.format) && (!st.open || freeSeats(t) > 0);

/* ---------- plates ---------- */
let plates = [], taken = new Set(), idle = new Float32Array(0), idleN = 0, idleKey = '';
const WARM = [1, .90, .68], YOU = [1, .80, .36], GREEN = [.62, .86, .70];
function buildPlates(rise) {
  plates = []; taken = new Set();
  const n = night(), mid = [(n.field[0] + n.field[2]) / 2 * S3, (n.field[1] + n.field[3]) / 2 * 1.5];
  for (const t of n.all) {
    const [c, r] = t.at, x = cellX(c, r), y = cellY(r), even = t.seats.length === 8 ? S3 / 2 : 0;
    t.x = x + even; t.y = y; t.plates = []; t.z = 0;
    for (const p of cluster(t)) {
      const q = { ...p, x: t.x + p.dx, y: t.y + p.dy, table: t, h: -.45, lamp: 0, clear: 0, v: 0, wait: rise ? Math.hypot(t.x - mid[0], t.y - mid[1]) * (st.night === 'busy' ? .008 : .03) + Math.abs(p.dx) * .03 : 0, phase: (t.x * 1.7 + t.y * 2.3) % TAU };
      t.plates.push(q); plates.push(q);
      const [cc, cr] = cellOf(t.x + (p.cx ?? p.dx), t.y + (p.cy ?? p.dy)); taken.add(key(cc, cr));
    }
    const ys = t.plates.map(p => p.y), xs = t.plates.map(p => p.x);
    t.box = [Math.min(...xs) - S3 / 2, Math.min(...ys) - 1, Math.max(...xs) + S3 / 2, Math.max(...ys) + 1];
  }
  idleKey = ''; retarget();
  if (!rise || calm.matches) for (const p of plates) { p.h = p.ht; p.lamp = p.lampT; p.clear = p.clearT; p.wait = 0; }
  dirty = true;
}
function retarget() {
  for (const p of plates) {
    const t = p.table, on = matches(t), up = t === st.hot || t === st.pin;
    let h = .22, lamp = .06, clear = 0, col = GREEN;
    if (p.kind === 'seat') {
      const s = t.seats[p.seat];
      if (s.you) { lamp = 1; h = .36; col = YOU; }
      else if (s.taken) { lamp = t.state === 'paused' ? .13 : .92; h = t.state === 'paused' ? .14 : .32; col = WARM; }
      else { clear = 1; lamp = .05; h = .16; }
    } else if (t.state === 'running') { lamp = .1; col = WARM; }
    if (up) h += .62;
    if (!on) { h = -.42; lamp = 0; clear = 0; }
    p.on = on; p.ht = h; p.lampT = lamp; p.clearT = clear; p.col = col; p.pulse = t.state === 'running' && p.kind === 'seat' ? 1 : 0;
  }
  dirty = true;
}

/* ---------- camera: a long lens, tilted; zoom is pixels per hex radius ---------- */
const TILT = 33 * Math.PI / 180, SIN = Math.sin(TILT), COS = Math.cos(TILT), LENS = 2500;
const cam = { x: 0, y: 0, z: 48, cx: 0, cy: 0, W: 0, H: 0 }, goal = { x: 0, y: 0, z: 48 };
let fly = null, dirty = true, day = 0, dayGoal = 0;
const project = (x, y, z) => {
  const L = LENS / cam.z, dx = x - cam.x, dy = y - cam.y, dep = L - (dy * SIN + z * COS), k = cam.z * L / dep;
  return [cam.cx + dx * k, cam.cy + (dy * COS - z * SIN) * k, k];
};
const unproject = (sx, sy, z) => {
  const L = LENS / cam.z, u = (sx - cam.cx) / cam.z, v = (sy - cam.cy) / cam.z;
  const y = (v * (L - z * COS) + L * z * SIN) / (L * COS + v * SIN), dep = L - (y * SIN + z * COS);
  return [cam.x + u * dep / L, cam.y + y];
};
const ROOM = { ladder: [12, -74, 40], griffin: [96, -40, 74], kit: [92, 40, 34] };
function home() {
  if (st.view === 'lobby' && st.mode === 'list') return { x: 13, y: -46, z: 44 * clamp(cam.W / 1440, .7, 1.3) };
  if (st.view !== 'lobby') { const [x, y, z] = ROOM[st.view]; return { x, y, z: z * clamp(cam.W / 1440, .7, 1.3) }; }
  const [a, b, c, d] = night().field, x = S3 * (a + c + .5) / 2, y = 1.5 * (b + d) / 2;
  const fitW = (cam.W - 24) / ((c - a + 1.5) * S3 * 1.075), fitH = (cam.H - (phone.matches ? 150 : 205)) / ((d - b + 2) * 1.5 * COS);
  const z = Math.min(fitW, Math.max(fitH, fitW * .8));
  if (st.night === 'busy') return phone.matches ? { x: S3 * 12, y: 1.5 * 30, z: 17 } : { x, y: y + .5, z: Math.min(fitW, (cam.H - 150) / ((d - b + 2) * 1.5 * COS)) };
  return phone.matches ? { x: S3 * 5.4, y: 1.5 * 3.95, z: 43 } : cam.W < 1241 ? { x, y: 1.5 * 3.9, z: 40 } : z < 40 ? { x, y, z: 44 } : { x, y, z };
}
function limits() { const h = home(); return [Math.min(h.z, st.night === 'busy' ? 11 : 30), 84]; }
const level = () => cam.z * S3 >= 66 ? 2 : cam.z * S3 >= 34 ? 1 : 0;
function goTo(g, ms = 900) {
  goal.x = g.x; goal.y = g.y; goal.z = g.z;
  if (calm.matches || !ms) { Object.assign(cam, { x: g.x, y: g.y, z: g.z }); fly = null; dirty = true; return; }
  fly = { t0: performance.now(), ms, from: { x: cam.x, y: cam.y, z: cam.z }, dip: Math.min(.45, Math.hypot(g.x - cam.x, g.y - cam.y) / 220) };
  wake();
}
function bound() {
  const [a, b, c, d] = night().field, m = 2;
  goal.x = clamp(goal.x, (a - m) * S3, (c + m) * S3); goal.y = clamp(goal.y, (b - m) * 1.5, (d + m) * 1.5);
}

/* ---------- WebGL ---------- */
const glc = $('#gl'), inkc = $('#ink'), ink = inkc.getContext('2d');
const gl = glc.getContext('webgl2', { antialias: true, alpha: false, powerPreference: 'low-power' });
const GLSL_LIB = `
float hash(vec2 p){ p=fract(p*vec2(123.34,456.21)); p+=dot(p,p+45.32); return fract(p.x*p.y); }
float noise(vec2 p){ vec2 i=floor(p),f=fract(p); f=f*f*(3.-2.*f);
  return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y); }
vec3 finish(vec3 c, vec2 px){ c=c/(1.+max(max(c.r,c.g),c.b)*.12); c=pow(max(c,0.),vec3(1./2.2)); return c+(hash(px*.71)-.5)/170.; }
`;
const VS_HEAD = `#version 300 es
precision highp float;
uniform vec4 uCam; uniform vec4 uScr; uniform vec2 uTilt;
vec4 proj(vec3 w){ float L=uCam.w; vec2 d=w.xy-uCam.xy; float dep=L-(d.y*uTilt.x+w.z*uTilt.y);
  vec2 s=vec2(d.x,d.y*uTilt.y-w.z*uTilt.x)*uCam.z*L; // pixels times dep
  vec2 n=(uScr.zw*dep+s)/uScr.xy*2.-dep; float near=L*.4, far=L*1.7;
  return vec4(n.x,-n.y,((dep-near)/(far-near)*2.-1.)*dep,dep); }
`;
const PROG = {};
function program(name, vs, fs, uniforms) {
  const p = gl.createProgram();
  for (const [type, src] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]]) {
    const s = gl.createShader(type); gl.shaderSource(s, src); gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(name + ': ' + gl.getShaderInfoLog(s));
    gl.attachShader(p, s);
  }
  gl.linkProgram(p); if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(name + ': ' + gl.getProgramInfoLog(p));
  PROG[name] = { p, u: Object.fromEntries(uniforms.map(u => [u, gl.getUniformLocation(p, u)])) };
}
const G = {};
function initGL() {
  const uni = ['uCam', 'uScr', 'uTilt', 'uLM', 'uSM', 'uBox', 'uDay', 'uDim'];
  program('hex', VS_HEAD + `
layout(location=0) in vec3 aP; layout(location=1) in vec3 aN; layout(location=2) in float aF;
layout(location=3) in vec4 iA; layout(location=4) in vec4 iB; layout(location=5) in vec4 iC;
out vec3 vW; out vec2 vL; out vec3 vN; flat out float vF; flat out vec4 vB; flat out vec4 vC; flat out vec2 vR;
void main(){ float r=iA.w, b=.062*r; float rad=aP.z<.5?0.:aP.z<1.5?r-b:r;
  float z=aP.z<1.5?iA.z:aP.z<2.5?iA.z-b*.8:min(iA.z-.30,-.07);
  vec3 w=vec3(iA.xy+aP.xy*rad,z); vW=w; vL=aP.xy*rad; vN=aN; vF=aF; vB=iB; vC=iC; vR=vec2(r,iA.z); gl_Position=proj(w); }`,
  `#version 300 es
precision highp float;
in vec3 vW; in vec2 vL; in vec3 vN; flat in float vF; flat in vec4 vB; flat in vec4 vC; flat in vec2 vR;
uniform sampler2D uLM, uSM; uniform vec4 uBox; uniform float uDay, uDim; uniform vec4 uCam;
out vec4 o;` + GLSL_LIB + `
float edge(vec2 p,float r){ p=abs(p); return r*.8660254-max(p.x,p.x*.5+p.y*.8660254); }
void main(){
  float lamp=vB.x, clear=vB.y, seed=vB.z, table=vB.w, field=vC.a; vec3 lc=vC.rgb;
  vec2 uv=(vW.xy-uBox.xy)/(uBox.zw-uBox.xy);
  float e=edge(vL,vR.x), detail=smoothstep(14.,40.,uCam.z);
  float fine=mix(.5,noise(vW.xy*46.)*.6+noise(vW.xy*110.)*.4,detail), cloud=noise(vW.xy*1.7+seed*9.), big=noise(vW.xy*.55+3.);
  // a long roof window far above: broad, soft, broken from plate to plate
  float sweep=vW.x*.10+vW.y*.17+seed*.16; float gloss=smoothstep(.34,.0,abs(fract(sweep*.5)-.5))*(.5+.5*big);
  vec3 c=vec3(0.);
  if(uDay<.999){
    vec3 sp=texture(uLM,uv).rgb;
    vec3 body=mix(vec3(.0100,.0116,.0086),vec3(.0190,.0222,.0168),cloud)*(1.+.5*table)+vec3(.0190,.0215,.0170)*gloss;
    body*=mix(.34,1.,field);
    vec3 cel=vec3(.60,.78,.66);
    vec3 n;
    if(vF<.5){
      n=body*(.86+.28*fine)+cel*table*(1.-clear)*(.017+.012*cloud+.014*gloss);
      n+=sp*vec3(.92,1.,.84)*(.115+.10*fine)*(1.-lamp)*(1.-.80*table);
      // the lamp under the plate, seen through its thickness
      vec2 q=vL-vec2(0.,.20); float core=exp(-dot(q,q)*1.75), wide=exp(-dot(q,q)*.62);
      vec3 hue=mix(lc*vec3(1.,.90,.66),lc*vec3(1.,1.01,1.08),smoothstep(.10,.85,core));
      vec3 lit=hue*(.46*wide+.62*core)*(.90+.20*fine);
      float rim=smoothstep(.17,.0,e); lit+=vec3(.86,1.,.82)*rim*.20;
      n=mix(n,lit*1.16,smoothstep(0.,.9,lamp)*.985)+lit*lamp*.05;
      // clear glass: the ground shows, the edges gather the light
      float far=smoothstep(.42,.0,e); vec2 g=vL-vec2(0.,.30); float well=smoothstep(.62,.50,length(g))*smoothstep(.36,.47,length(g));
      vec3 cl=vec3(.0062,.0080,.0062)+sp*vec3(.8,1.,.86)*.18+cel*(far*far*.30+.016)+cel*well*.045+cel*gloss*.05;
      n=mix(n,cl,clear);
      n+=cel*smoothstep(.055,.0,e)*(.004+.10*clear+.02*table)*field;
    } else if(vF<1.5){
      float up=.5+.5*dot(vN.xy,normalize(vec2(-.35,-.9))), down=1.-up;
      n=body*1.35+cel*((.006+.022*up)*(1.-table)+.055*table*(.4+up)+.26*clear*(.25+up))*mix(.35,1.,field)+sp*vec3(1.,.95,.76)*(.12+.40*down)*(1.-lamp*.6);
      n=mix(n,vec3(.98,1.,.86)*(.62+.50*up),smoothstep(0.,.9,lamp)*.93);
    } else {
      float lo=min(vR.y-.30,-.07), t=clamp((vW.z-lo)/(vR.y-lo),0.,1.), side=vN.x>0.?1.:.74;
      float glow=exp(-t*1.5);
      n=body*.55*side+cel*vec3(.62,1.,.72)*(.012+.05*t*t)*(.4+table+clear)*side*field+sp*(.16+.40*glow)*side;
      n+=mix(vec3(.62,.80,.56),lc*vec3(1.,.90,.60),glow)*lamp*(.20+.85*glow)*side;
      n+=cel*vec3(.7,1.,.78)*clear*(.05+.10*glow)*side;
    }
    c+=n*(1.-uDay);
  }
  if(uDay>.001){
    vec3 sh=clamp(texture(uSM,uv).rgb,0.,1.); float sun=.5+.5*dot(normalize(vN),normalize(vec3(-.55,-.62,.56)));
    vec3 stone=mix(vec3(.700,.678,.590),vec3(.790,.770,.690),cloud)*(.98+.04*fine)*(.97+.07*gloss);
    stone=mix(vec3(.695,.675,.592),stone,.35+.65*field);
    vec3 honey=vec3(.93,.60,.17), sage=vec3(.60,.735,.625), d;
    if(vF<.5){
      d=stone*(1.-sh*.62);
      vec3 mid=sage*(.90+.16*gloss+.05*fine); d=mix(d,mid,table*(1.-clear)*(1.-smoothstep(0.,.5,lamp)));
      vec2 q=vL-vec2(.22,.26); float pool=exp(-dot(q,q)*1.5);
      vec3 hue=mix(honey,vec3(1.,.80,.36),pool)*mix(vec3(1.),lc*1.05,.35);
      d=mix(d,hue*(.95+.08*fine+.14*gloss),smoothstep(0.,.9,lamp));
      float far=smoothstep(.36,.0,e);
      vec3 cl=vec3(.585,.590,.505)*(1.-.10*smoothstep(-.7,.9,-vL.y-vL.x*.6))*mix(vec3(1.),vec3(.66,.87,.72),.25+.75*far*far)+.10*gloss; d=mix(d,cl,clear);
    } else if(vF<1.5){
      d=mix(stone*(.80+.36*sun),vec3(.80,.90,.80)*(.55+.68*sun),max(clear,table*.8)); d=mix(d,mix(honey,vec3(1.,.86,.55),sun)*(.62+.62*sun),smoothstep(0.,.9,lamp)); d*=1.-sh*.4*(1.-table);
    } else {
      float lo=min(vR.y-.30,-.07), t=clamp((vW.z-lo)/(vR.y-lo),0.,1.), side=vN.x>0.?.62:.82;
      d=mix(stone*.66,vec3(.13,.27,.18)*(.8+.7*t),max(clear,table)); d=mix(d,vec3(.52,.24,.035)*(.75+.6*t),smoothstep(0.,.9,lamp)); d*=side;
    }
    c+=d*uDay;
  }
  o=vec4(finish(c*uDim,gl_FragCoord.xy),1.);
}`, uni);
  program('ground', VS_HEAD + `
layout(location=0) in vec2 aQ; uniform vec4 uBox; out vec2 vW; void main(){ vW=mix(uBox.xy,uBox.zw,aQ); gl_Position=proj(vec3(vW,-.5)); }`,
  `#version 300 es
precision highp float; in vec2 vW; uniform sampler2D uLM,uSM; uniform vec4 uBox; uniform float uDay,uDim; out vec4 o;` + GLSL_LIB + `
void main(){ vec2 uv=(vW-uBox.xy)/(uBox.zw-uBox.xy);
  vec3 n=vec3(.0042,.0050,.0038)+texture(uLM,uv).rgb*vec3(1.,.86,.56)*.52;
  vec3 s=clamp(texture(uSM,uv).rgb,0.,1.); vec3 d=vec3(.545,.525,.45)*(.96+.06*noise(vW*14.))*(1.-s*.72);
  o=vec4(finish(mix(n,d,uDay)*uDim,gl_FragCoord.xy),1.); }`, uni);
  program('glow', `#version 300 es
precision highp float; layout(location=0) in vec2 aQ; layout(location=3) in vec4 iA; layout(location=4) in vec4 iB; layout(location=5) in vec4 iC;
uniform vec4 uBox; uniform float uDay; out vec2 vQ; flat out vec4 vB; flat out vec4 vC;
void main(){ vQ=(aQ*2.-1.)*(uDay>.5?1.5:3.9); vB=iB; vC=iC; vec2 w=iA.xy+vQ+(uDay>.5?vec2(.40,.52)*(iA.z+.5):vec2(0.));
  vec2 u=(w-uBox.xy)/(uBox.zw-uBox.xy)*2.-1.; gl_Position=vec4(u,0.,1.); }`,
  `#version 300 es
precision highp float; in vec2 vQ; flat in vec4 vB; flat in vec4 vC; uniform float uDay; out vec4 o;
void main(){ if(uDay>.5){ vec2 p=abs(vQ); float e=.8660254*.94-max(p.x,p.x*.5+p.y*.8660254); float k=smoothstep(-.12,.10,e)*vB.w;
    vec3 a=mix(vec3(.42,.26,.36),vec3(.16,.36,.86),smoothstep(0.,.9,vB.x)); a=mix(a,vec3(.26,.10,.20),vB.y); o=vec4(a*k*.72,1.); }
  else { float r=dot(vQ,vQ); float k=exp(-r*.95)*.72+exp(-r*.30)*.20; k*=smoothstep(3.9,2.2,length(vQ)); o=vec4(vC.rgb*vec3(1.,.90,.66)*vB.x*k,1.); } }`, ['uBox', 'uDay']);

  // geometry of one plate: top fan, bevel ring, sides
  const v = [], P = (a, k) => [Math.cos(a), Math.sin(a), k];
  for (let i = 0; i < 6; i++) {
    const a = (i * 60 - 90) * Math.PI / 180, b = a + Math.PI / 3, m = (a + b) / 2, nx = Math.cos(m), ny = Math.sin(m);
    const tri = (p, n, f) => p.forEach(q => v.push(...q, ...n, f));
    tri([[0, 0, 0], P(a, 1), P(b, 1)], [0, 0, 1], 0);
    tri([P(a, 1), P(a, 2), P(b, 2), P(a, 1), P(b, 2), P(b, 1)], [nx * .7, ny * .7, .7], 1);
    tri([P(a, 2), P(a, 3), P(b, 3), P(a, 2), P(b, 3), P(b, 2)], [nx, ny, 0], 2);
  }
  G.verts = v.length / 7; G.inst = gl.createBuffer(); G.hexVAO = gl.createVertexArray(); G.quadVAO = gl.createVertexArray();
  const hb = gl.createBuffer(), qb = gl.createBuffer();
  const inst = () => { gl.bindBuffer(gl.ARRAY_BUFFER, G.inst); for (let i = 0; i < 3; i++) { gl.enableVertexAttribArray(3 + i); gl.vertexAttribPointer(3 + i, 4, gl.FLOAT, false, 48, i * 16); gl.vertexAttribDivisor(3 + i, 1); } };
  gl.bindVertexArray(G.hexVAO); gl.bindBuffer(gl.ARRAY_BUFFER, hb); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(v), gl.STATIC_DRAW);
  [[0, 3, 0], [1, 3, 12], [2, 1, 24]].forEach(([l, n, o]) => { gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, n, gl.FLOAT, false, 28, o); }); inst();
  gl.bindVertexArray(G.quadVAO); gl.bindBuffer(gl.ARRAY_BUFFER, qb); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 8, 0); inst(); gl.bindVertexArray(null);
  const half = gl.getExtension('EXT_color_buffer_float') || gl.getExtension('EXT_color_buffer_half_float');
  const target = () => { const t = gl.createTexture(), f = gl.createFramebuffer(); gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texImage2D(gl.TEXTURE_2D, 0, half ? gl.RGBA16F : gl.RGBA8, 1024, 640, 0, gl.RGBA, half ? gl.HALF_FLOAT : gl.UNSIGNED_BYTE, null);
    for (const [k, q] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, q);
    gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0); return { t, f }; };
  G.lm = target(); G.sm = target(); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
}
let hasGL = false;
try { if (gl) { initGL(); hasGL = true; } } catch (e) { console.error(e); }
if (!hasGL) { st.mode = 'list'; document.documentElement.classList.add('no-gl'); }

function viewBox() {
  const p = [unproject(0, 0, -.5), unproject(cam.W, 0, -.5), unproject(0, cam.H, .9), unproject(cam.W, cam.H, .9)];
  return [Math.min(p[0][0], p[2][0]) - 2, p[0][1] - 2, Math.max(p[1][0], p[3][0]) + 2, p[2][1] + 2.5];
}
function layIdle(b) {
  const r0 = Math.floor(b[1] / 1.5), r1 = Math.ceil(b[3] / 1.5), c0 = Math.floor(b[0] / S3) - 1, c1 = Math.ceil(b[2] / S3);
  const k = [r0, r1, c0, c1, st.night].join(); if (k === idleKey) return; idleKey = k;
  const f = night().field, out = new Float32Array((r1 - r0 + 1) * (c1 - c0 + 1) * 12); let n = 0;
  const h1 = (c, r) => { const s = Math.sin(c * 127.1 + r * 311.7) * 43758.5453; return s - Math.floor(s); };
  for (let r = r0; r <= r1; r++) for (let c = c0; c <= c1; c++) {
    if (taken.has(key(c, r))) continue;
    const dx = Math.max(f[0] - c, 0, c - f[2]), dy = Math.max(f[1] - r, 0, r - f[3]), out1 = Math.hypot(dx, dy);
    const inHall = out1 < 14, fld = out1 === 0 ? 1 : inHall ? .30 : .55, s = h1(c, r);
    out.set([cellX(c, r), cellY(r), (out1 ? -.10 : 0) + (s - .5) * .035, .955, 0, 0, s, 0, 0, 0, 0, fld], n * 12); n++;
  }
  idle = out; idleN = n;
}
let instBuf = new Float32Array(0);
function drawGL(now) {
  const dpr = glc.width / cam.W, b = viewBox(); layIdle(b);
  const total = idleN + plates.length; if (instBuf.length < total * 12) instBuf = new Float32Array(total * 12 + 1200);
  instBuf.set(idle.subarray(0, idleN * 12), 0);
  let n = idleN; const lit = [];
  for (const p of plates) {
    const beat = p.pulse && !calm.matches ? 1 - .15 * (.5 + .5 * Math.sin(now * .0012 + p.phase)) : 1;
    instBuf.set([p.x, p.y, p.h, .93, p.lamp * beat, p.clear, (p.phase * .159) % 1, clamp((p.h + .3) / .4, 0, 1), p.col[0], p.col[1], p.col[2], 1], n * 12); n++;
  }
  gl.bindBuffer(gl.ARRAY_BUFFER, G.inst); gl.bufferData(gl.ARRAY_BUFFER, instBuf.subarray(0, n * 12), gl.DYNAMIC_DRAW);
  const off = o => { for (let i = 0; i < 3; i++) gl.vertexAttribPointer(3 + i, 4, gl.FLOAT, false, 48, o * 48 + i * 16); };
  gl.bindVertexArray(G.quadVAO); gl.bindBuffer(gl.ARRAY_BUFFER, G.inst); off(idleN);
  gl.useProgram(PROG.glow.p); gl.uniform4f(PROG.glow.u.uBox, ...b); gl.viewport(0, 0, 1024, 640); gl.disable(gl.DEPTH_TEST); gl.enable(gl.BLEND);
  for (const [t, d] of [[G.lm, 0], [G.sm, 1]]) {
    gl.bindFramebuffer(gl.FRAMEBUFFER, t.f); gl.clearColor(0, 0, 0, 1); gl.clear(gl.COLOR_BUFFER_BIT);
    if (d ? day < .001 : day > .999) continue;
    gl.blendEquation(d ? gl.MAX : gl.FUNC_ADD); gl.blendFunc(gl.ONE, gl.ONE); gl.uniform1f(PROG.glow.u.uDay, d);
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, plates.length);
  }
  gl.blendEquation(gl.FUNC_ADD); gl.disable(gl.BLEND); gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, glc.width, glc.height);
  gl.enable(gl.DEPTH_TEST); gl.clearColor(0, 0, 0, 1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
  gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, G.lm.t); gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, G.sm.t);
  const use = P => { gl.useProgram(P.p); gl.uniform4f(P.u.uCam, cam.x, cam.y, cam.z * dpr, LENS / cam.z); gl.uniform4f(P.u.uScr, glc.width, glc.height, cam.cx * dpr, cam.cy * dpr);
    gl.uniform2f(P.u.uTilt, SIN, COS); gl.uniform1i(P.u.uLM, 0); gl.uniform1i(P.u.uSM, 1); gl.uniform4f(P.u.uBox, ...b); gl.uniform1f(P.u.uDay, day); gl.uniform1f(P.u.uDim, 1); };
  use(PROG.ground); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  gl.bindVertexArray(G.hexVAO); gl.bindBuffer(gl.ARRAY_BUFFER, G.inst); off(0); use(PROG.hex); gl.drawArraysInstanced(gl.TRIANGLES, 0, G.verts, n);
  gl.bindVertexArray(null);
}

/* ---------- lettering on the floor ---------- */
const FONT = { big: (w, s) => `expanded ${w} ${s}px Archivo`, cond: (w, s) => `extra-condensed ${w} ${s}px Archivo`, semi: (w, s) => `condensed ${w} ${s}px Archivo`, norm: (w, s) => `${w} ${s}px Archivo`, mono: (w, s) => `${w} ${s}px "JetBrains Mono"` };
function flat(x, y, z, stretch, fn, lean = stretch ? .35 : .6) { // fn draws in pixels around 0,0 as if painted on the plane
  const [sx, sy, k] = project(x, y, z), a = project(x, y + .5, z), dy = (a[1] - sy) / .5, dx = (a[0] - sx) / .5;
  const v = mix(dy / k, 1, stretch), dpr = inkc.width / cam.W;
  if (sx < -300 || sx > cam.W + 300 || sy < -80 || sy > cam.H + 80) return;
  ink.setTransform(dpr, 0, dx / k * dpr * lean, v * dpr, sx * dpr, sy * dpr); fn(k / cam.z);
}
function text(s, x, y, font, fill, align = 'center', max) { ink.font = font; ink.fillStyle = fill; ink.textAlign = align; ink.fillText(s, x, y, max); }
const SOFT = [0, 1].map(d => { const c = document.createElement('canvas'); c.width = 160; c.height = 80; const x = c.getContext('2d'); x.shadowColor = d ? 'rgb(222,219,206)' : 'rgb(17,19,14)'; x.shadowBlur = 20; x.shadowOffsetX = 400; x.fillStyle = '#000'; x.fillRect(-376, 24, 112, 32); return c; }); // a soft patch of ground under the lettering, so joints and light do not cut it
function patch(x, y, w, h, a) { ink.globalAlpha = a; ink.drawImage(SOFT[day > .5 ? 1 : 0], x - w * .2, y - h * .62, w * 1.4, h * 2.3); ink.globalAlpha = 1; }
function icon(k, x, y, size, fill) { ink.save(); ink.translate(x - size / 2, y - size / 2); ink.scale(size / 24, size / 24); ink.fillStyle = fill; ink.fill(PATH[k], 'evenodd'); ink.restore(); }
function wrapName(s, font, max) {
  ink.font = font; if (ink.measureText(s).width <= max) return [s];
  const cuts = [...s.matchAll(/[\s\-_]/g)].map(m => m.index + 1); let best = null;
  for (const c of cuts) { const a = s.slice(0, c).trim(), b = s.slice(c).trim(), w = Math.max(ink.measureText(a).width, ink.measureText(b).width); if (!best || w < best.w) best = { w, l: [a, b] }; }
  return best && best.w <= max ? best.l : [s];
}
const stateShort = t => t.state === 'waiting' ? (freeSeats(t) === 1 ? '1 seat free' : freeSeats(t) + ' seats free') : t.state === 'starting' ? 'starts in' : t.state;
function drawInk() {
  const dpr = inkc.width / cam.W; ink.setTransform(1, 0, 0, 1, 0, 0); ink.clearRect(0, 0, inkc.width, inkc.height);
  ink.textBaseline = 'alphabetic';
  if (st.mode === 'list' || (st.view !== 'lobby' && !fly)) return;
  const light = day > .5, INK = light ? '#23261d' : '#f6f0dd', INK2 = light ? '#34382a' : '#cfd2bf', DARK = '#1c1a10', LINE = light ? 'rgba(60,64,46,.20)' : 'rgba(214,226,206,.17)';
  const lv = level(), n = night(), u = clamp(cam.z / 47, .74, 1.5);
  if (n.id === 'tonight' && !phone.matches) {
    const [a, b, c] = n.field, x = cellX(3.15, 1) - .4, y = cellY(-1) - .16;
    flat(x, y, -.05, 0, k => { const s = 74 * u * k; text(D.server.name, 0, 0, FONT.big(800, s), light ? 'rgba(52,56,38,.80)' : 'rgba(226,234,214,.56)', 'left');
      const w = ink.measureText(D.server.name).width; patch(w + 20 * u, -s * .37 - 16 * u, 165 * u, 48 * u, .8);
      text(`${D.server.online} players here,`, w + 26 * u, -s * .37, FONT.norm(600, 19 * u), INK2, 'left'); text(`${D.server.games} games on`, w + 26 * u, -s * .03, FONT.norm(600, 19 * u), INK2, 'left'); });
  }
  for (const z of n.zones) {
    const dim = st.format !== 'all' && st.format !== z.f; let note = null;
    flat(z.x, z.y, 0, 0, k => { const s = Math.max(3.1 * cam.z, 24) * k; text(z.f, 0, 0, FONT.big(800, s), light ? `rgba(48,52,34,${dim ? .25 : .88})` : `rgba(236,240,222,${dim ? .16 : .80})`, 'left');
      const w = ink.measureText(z.f).width, f = clamp(cam.z * .95, 14.5, 30), a = plural(z.tables.length, 'table'), b = z.open ? `${z.open} with a free seat` : 'no free seat', px = cam.z * k;
      ink.font = FONT.semi(600, f); if (!dim && z.w * px - w > ink.measureText(b).width + 20) note = [z.x + (w + f) / px, a, b, f]; });
    if (note) flat(note[0], z.y, 0, .6, () => { text(note[1], 0, -note[3] * 1.08, FONT.semi(600, note[3]), INK2, 'left'); text(note[2], 0, 0, FONT.semi(600, note[3]), INK2, 'left'); });
  }
  for (const t of n.all) {
    if (!t.plates[0].on || t.plates[0].h < -.2) continue;
    const isQ = t.kind === 'queue', fs = freeSeats(t), hot = t === st.hot || t === st.pin;
    for (const p of t.plates) {
      const lit = p.lamp > .5, col = light ? '#22241a' : lit ? DARK : INK;
      if (p.kind === 'seat') {
        if (lv === 0) continue;
        const s = t.seats[p.seat];
        flat(p.x, p.y, p.h, .55, k => { const q = u * k, nm = 13 * Math.max(q, .9);
          if (lv === 1) { icon(s.taken ? who(s.name) : 'plus', 0, 0, cam.z * .62, col); return; }
          if (isQ) { const Q = queue; if (p.seat === 0) { icon(s.you ? 'person' : 'plus', 0, -13 * q, 22 * q, col); text(s.you ? 'You' : 'Your seat', 0, 17 * q, FONT.semi(650, nm + 1), col); }
            else { if (s.taken) icon('person', 0, -13 * q, 22 * q, col); else text('?', 0, -4 * q, FONT.norm(500, 25 * q), col); text(s.taken ? 'Player' : 'anyone', 0, 17 * q, FONT.semi(650, nm + 1), col); } return; }
          if (!s.taken) { icon('plus', 0, -10 * q, 25 * q, col); text('Free', 0, 18 * q, FONT.semi(600, nm + 1), col); return; }
          const name = s.you ? 'You' : s.name || 'Player', f = FONT.cond(650, nm + .6), l = wrapName(name, f, 76 * q);
          icon(who(s.name), 0, l.length > 1 ? -16 * q : -12 * q, 22 * q, col);
          l.forEach((x, i) => text(x, 0, (l.length > 1 ? 10 : 17) * q + i * nm * 1.02, f, col)); });
        continue;
      }
      if (p.half && lv < 2 && p.half === 1) continue;
      flat(p.half && lv < 2 ? t.x : p.x, p.y, p.h, .55, k => { const q = u * k, c1 = light ? '#1d2118' : '#fbf5e2', c2 = light ? '#363b2b' : '#d3d6c3';
        if (lv === 0) { if (fs) text(fs, 0, cam.z * .42, FONT.norm(750, Math.max(cam.z * 1.12, 12)), c1); return; }
        if (lv === 1) { const f = cam.z / 27; text(t.format === 'Free for all' ? 'FFA' : t.format, 0, -1 * f, FONT.cond(700, 14 * f), c1); text(t.state === 'waiting' ? (fs ? `${fs} free` : 'full') : t.state === 'starting' ? 'soon' : t.state === 'paused' ? 'paused' : 'playing', 0, 12 * f, FONT.cond(650, 12 * f), light ? c1 : c2); return; }
        if (isQ) { const Q = queue; if (Q.phase === 'idle') { text('Ranked', 0, -3 * q, FONT.semi(700, 15 * q), c1); text('queue', 0, 14 * q, FONT.semi(700, 15 * q), c1); }
          else { text(Q.phase === 'waiting' ? 'waiting' : Q.phase === 'found' ? 'start within' : 'in the client', 0, -13 * q, FONT.cond(600, 13 * q), c2); text(Q.phase === 'waiting' ? clock(Q.s) : Q.phase === 'found' ? clock(Q.left) : '', 0, 13 * q, FONT.mono(700, 21 * q), c1); } return; }
        const wide = t.format === 'Free for all';
        if (p.half === 1) { text((/day \d+/.exec(t.where) || [t.state])[0], 0, -2 * q, FONT.semi(700, 17 * q), c1); text('table ' + t.id, 0, 17 * q, FONT.cond(550, 12.5 * q), c2); return; }
        if (p.half === -1) { text('Free', 0, -2 * q, FONT.semi(700, 17 * q), c1); text('for all', 0, 16 * q, FONT.semi(700, 17 * q), c1); return; }
        if (wide) { text(t.state === 'waiting' ? `${fs} free` : t.state, 0, -13 * q, FONT.semi(750, 18 * q), c1); text('Free for all', 0, 5 * q, FONT.cond(650, 14.5 * q), c1); text('table ' + t.id, 0, 24 * q, FONT.cond(550, 12.5 * q), c2); return; }
        text(t.format, 0, -13 * q, FONT.semi(750, (t.format.length > 4 ? 18 : 22) * q), c1);
        if (t.state === 'starting') { if (t.countdown_s > 0) { text('starts in', 0, 4 * q, FONT.cond(600, 13 * q), c2); text(clock(t.countdown_s), 0, 24 * q, FONT.mono(700, 18 * q), c1); } else { text('starting', 0, 7 * q, FONT.semi(650, 14 * q), c1); text('table ' + t.id, 0, 25 * q, FONT.cond(550, 12.5 * q), c2); } return; }
        const l2 = t.state === 'waiting' ? (fs ? `${fs} free` : 'full') : t.state === 'paused' ? 'paused' : (/round \d+|day \d+/.exec(t.where) || ['running'])[0];
        text(l2, 0, 7 * q, FONT.semi(650, 14 * q), c1);
        text('table ' + t.id, 0, 25 * q, FONT.cond(550, 12.5 * q), c2); });
    }
    if (hot && lv < 2) for (const p of t.plates) { ink.setTransform(dpr, 0, 0, dpr, 0, 0); ink.beginPath(); for (let i = 0; i < 6; i++) { const a = (i * 60 - 90) * Math.PI / 180, q = project(p.x + Math.cos(a) * .93, p.y + Math.sin(a) * .93, p.h); ink[i ? 'lineTo' : 'moveTo'](q[0], q[1]); } ink.closePath(); ink.lineWidth = 2; ink.strokeStyle = light ? '#23261c' : '#ffffff'; ink.stroke(); }
    if (lv === 2 && !isQ) {
      const y = t.box[3] + .36, big = t.seats.length > 2 ? 0 : 0;
      flat(t.x, y + big, 0, .35, k => { const f = 15 * Math.max(u * k, .86); let nm = t.name, fnt = FONT.semi(650, f);
        ink.font = fnt; const mx = 252 * u, w1 = ink.measureText(nm).width; ink.font = FONT.cond(500, f * .9); const w2 = Math.max(w1, ink.measureText(t.where).width) + 8; patch(-w2 / 2, -f, w2, f * 2.15, .86); text(nm, 0, 0, fnt, INK, 'center', mx); text(t.where, 0, f * 1.02, FONT.cond(500, f * .9), INK2, 'center', mx); });
    }
  }
}

/* ---------- the loop ---------- */
let raf = 0, last = 0, slow = 0, visible = true, inkDirty = true;
function wake() { if (!raf) raf = requestAnimationFrame(frame); }
function frame(now) {
  raf = 0; if (!visible) return;
  const pulsing = st.view === 'lobby' && st.mode === 'floor' && !calm.matches && day < .5 && slow < 12;
  const dt = Math.min(.09, (now - last) / 1000 || .016);
  let moving = false, camMoved = false;
  if (fly) {
    const t = clamp((now - fly.t0) / fly.ms, 0, 1), e = t < .5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
    cam.x = mix(fly.from.x, goal.x, e); cam.y = mix(fly.from.y, goal.y, e); cam.z = Math.exp(mix(Math.log(fly.from.z), Math.log(goal.z), e)) * (1 - fly.dip * Math.sin(Math.PI * e));
    camMoved = moving = true; if (t >= 1) fly = null;
  }
  const kd = calm.matches ? 1 : 1 - Math.exp(-dt * 7);
  if (Math.abs(day - dayGoal) > .002) { day = calm.matches ? dayGoal : day + clamp(dayGoal - day, -dt * 2.6, dt * 2.6); moving = inkDirty = true; } else day = dayGoal;
  for (const p of plates) {
    if (p.wait > 0) { p.wait -= dt; moving = true; continue; }
    const d = Math.abs(p.ht - p.h) + Math.abs(p.lampT - p.lamp) + Math.abs(p.clearT - p.clear);
    if (d > .004) { p.h += (p.ht - p.h) * kd; p.lamp += (p.lampT - p.lamp) * kd; p.clear += (p.clearT - p.clear) * kd; moving = true; } else if (d) { p.h = p.ht; p.lamp = p.lampT; p.clear = p.clearT; moving = true; }
  }
  if (moving || dirty || (pulsing && now - last > (level() ? 45 : 90))) {
    if (pulsing && last) slow = clamp(slow + (now - last > 170 ? 1 : -.5), 0, 12); // a machine that draws this in software keeps the light still
    if (hasGL) drawGL(now);
    if (moving || dirty || inkDirty) { drawInk(); inkDirty = false; if (camMoved || dirty || moving) { placeSpots(); placeCard(); drawHere(); } }
    const lv = $('#lvl'), nm = ['Far', 'Middle', 'Near'][level()]; if (lv && lv.textContent !== nm) lv.textContent = nm;
    dirty = false; last = now;
  }
  if (moving || fly || pulsing || dirty) wake();
}
function resize() {
  const w = $('#world'), r = w.getBoundingClientRect(), dpr = Math.min(window.devicePixelRatio || 1, 2);
  if (r.width < 40 || r.height < 40) return;
  for (const c of [glc, inkc]) { c.width = Math.round(r.width * dpr); c.height = Math.round(r.height * dpr); }
  cam.W = r.width; cam.H = r.height; cam.cx = r.width / 2; cam.cy = r.height * (phone.matches ? .5 : .505);
  const h = home(); goal.x = h.x; goal.y = h.y; goal.z = h.z; if (!fly) Object.assign(cam, { x: h.x, y: h.y, z: h.z });
  idleKey = ''; dirty = true; wake();
}

/* ---------- the plan: the building's map is the navigation ---------- */
const ROOMS = [
  { v: 'ladder', n: 'Gallery', s: 'Ladders', p: [[30, 0], [140, 0], [140, 54], [0, 54], [0, 52]], t: [34, 24] },
  { v: 'griffin', n: 'Library', s: 'Wiki', p: [[145, 0], [214, 0], [244, 52], [244, 82], [145, 82]], t: [156, 24] },
  { v: 'lobby', n: 'Hall', s: 'Tables', p: [[0, 59], [140, 59], [140, 168], [30, 168], [0, 116]], t: [18, 84] },
  { v: 'kit', n: 'Workshop', s: 'Kit', p: [[145, 87], [244, 87], [244, 116], [214, 168], [145, 168]], t: [156, 112] }
];
function drawPlan() {
  const nav = $('#plan'), cur = st.view, pts = p => p.map(q => q.map(v => +v.toFixed(1)).join()).join(' ');
  let rooms = ROOMS, W = 244, H = 168, art = true;
  if (phone.matches) {
    W = clamp(innerWidth - 16, 300, 560); H = 56; art = false; const c = 16, xs = [0, .25, .5, .75, 1].map(f => f * W), g = 2;
    rooms = ['lobby', 'ladder', 'griffin', 'kit'].map((v, i) => { const a = xs[i] + (i ? g : 0), b = xs[i + 1] - (i < 3 ? g : 0), r = ROOMS.find(r => r.v === v);
      const p = i === 0 ? [[c, 0], [b, 0], [b, H], [c, H], [0, H / 2]] : i === 3 ? [[a, 0], [b - c, 0], [b, H / 2], [b - c, H], [a, H]] : [[a, 0], [b, 0], [b, H], [a, H]];
      return { ...r, p, t: [(a + b) / 2 + (i === 0 ? 4 : i === 3 ? -4 : 0), 24], mid: true }; });
  }
  const tiny = (x, y, on) => `<path class="dot${on ? ' on' : ''}" d="M${x} ${y - 3.4}l2.900 1.700v3.400l-2.900 1.700l-2.900-1.700v-3.400z"/>`;
  const deco = {
    ladder: [0, 1, 2, 3, 4].map(i => `<path class="ln" d="M${134 - i * 8} 1v52"/>`).join(''),
    griffin: [0, 1, 2].map(i => `<path class="ln" d="M${156} ${56 + i * 8}h78"/>`).join(''),
    lobby: [[34, 112, 1], [41, 124, 1], [64, 120, 0], [71, 108, 1], [78, 120, 1], [100, 112, 1], [107, 124, 0], [52, 146, 1], [59, 134, 1], [84, 144, 1], [98, 144, 1], [120, 138, 0], [120, 98, 1]].map(a => tiny(...a)).join('') + '<rect id="here" class="here" x="0" y="0" width="0" height="0"/>',
    kit: '<path class="ln" d="M158 134h52v12h-52zM166 146v12M202 146v12"/>'
  };
  nav.style.width = W + 'px';
  nav.innerHTML = `<svg viewBox="-3 -3 ${W + 6} ${H + 6}" width="${W + 6}" height="${H + 6}">` + rooms.map(r => `
    <a href="#${r.v}" class="rm${r.v === cur ? ' cur' : ''}"${r.v === cur ? ' aria-current="page"' : ''} aria-label="${r.n}: ${r.s}">
      <polygon points="${pts(r.p)}"/>${art ? `<g class="deco">${deco[r.v]}</g>` : ''}
      <text class="a" x="${r.t[0]}" y="${r.t[1]}"${r.mid ? ' text-anchor="middle"' : ''}>${r.n}</text>
      <text class="b" x="${r.t[0]}" y="${r.t[1] + 16}"${r.mid ? ' text-anchor="middle"' : ''}>${r.s}</text></a>`).join('') +
    (art ? '<path class="door" d="M58 56.500h26M142.500 30v18M142.500 100v22M184 84.500h26"/>' : '') + '</svg>' +
    (art ? `<p class="srv"><b>${esc(D.server.name)}</b><span>${D.server.online} online</span></p>` : '');
}
const here0 = `${D.server.online} players here, ${D.server.games} games on.`;
function drawSub() { // a phone shows one part of the busy hall at a time; the header says which
  const e = $('.h-sub'); if (!e) return; let t = here0;
  if (phone.matches && st.mode === 'floor' && st.night === 'busy') { let best = 1e9; for (const z of night().zones) { const h = z.bottom - z.y, dx = Math.max(z.x - cam.x, 0, cam.x - z.x - z.w), dy = Math.max(z.y - cam.y, 0, cam.y - z.y - h), d = Math.hypot(dx, dy); if (d < best) { best = d; t = `${z.f}: ${plural(z.tables.length, 'table')}, ${z.open || 'none'} to join.`; } } }
  if (e.textContent !== t) e.textContent = t;
}
function drawHere() { drawSub(); // the part of the hall in view, as a frame on the plan
  const h = $('#here'); if (!h) return; const f = night().field, a = f[0] * S3, b = f[1] * 1.5, w = (f[2] - f[0] + 1) * S3, hh = (f[3] - f[1] + 1) * 1.5;
  const tl = unproject(0, 0, 0), br = unproject(cam.W, cam.H, 0), X = v => 8 + clamp((v - a) / w, 0, 1) * 124, Y = v => 92 + clamp((v - b) / hh, 0, 1) * 70;
  const x0 = X(tl[0]), x1 = X(br[0]), y0 = Math.max(98, Y(tl[1])), y1 = Y(br[1]), whole = (x1 - x0) > 118 && (y1 - y0) > 62;
  h.style.display = whole || st.view !== 'lobby' || st.mode !== 'floor' ? 'none' : ''; for (const [k, v] of [['x', x0], ['y', y0], ['width', Math.max(6, x1 - x0)], ['height', Math.max(6, y1 - y0)]]) h.setAttribute(k, v.toFixed(1));
}

/* ---------- small drawings shared by the HTML ---------- */
const hexPts = (x, y, r) => Array.from({ length: 6 }, (_, i) => { const a = (i * 60 - 90) * Math.PI / 180; return [(x + r * Math.cos(a)).toFixed(2), (y + r * Math.sin(a)).toFixed(2)].join(); }).join(' ');
function miniTable(t) { // the table as it stands on the floor, for the list
  const c = cluster(t), xs = c.map(p => p.dx), ys = c.map(p => p.dy), m = 1.08;
  const b = [Math.min(...xs) - m, Math.min(...ys) - m - .1, Math.max(...xs) + m, Math.max(...ys) + m + .1], w = b[2] - b[0], h = b[3] - b[1];
  return `<svg class="mini s-${t.state}" viewBox="${b[0].toFixed(2)} ${b[1].toFixed(2)} ${w.toFixed(2)} ${h.toFixed(2)}" style="--w:${w.toFixed(2)};--h:${h.toFixed(2)}" aria-hidden="true">` + c.map(p => { const s = t.seats[p.seat], k = p.kind === 'centre' ? 'c' : s.you ? 'y' : s.taken ? 't' : 'f'; return `<polygon class="${k}" points="${hexPts(p.dx, p.dy, .9)}"/>${k === 'f' ? `<path class="pl" d="M${(p.dx - .3).toFixed(2)} ${p.dy.toFixed(2)}h.6M${p.dx.toFixed(2)} ${(p.dy - .3).toFixed(2)}v.6"/>` : ''}`; }).join('') + '</svg>';
}
function plate(state, lines = [], opt = {}) { // one plate of the floor as SVG, in every state it can have
  const r = 50, th = opt.th ?? 11, a = hexPts(0, 0, r).split(' ').map(s => s.split(',').map(Number)), inner = hexPts(0, 0, r - 3.2);
  const side = (i, j) => `${a[i]} ${a[j]} ${a[j][0]},${a[j][1] + th} ${a[i][0]},${a[i][1] + th}`;
  return `<svg class="plate p-${state}${opt.cls ? ' ' + opt.cls : ''}" viewBox="-48 -53 96 ${108 + th}" role="img" aria-label="${esc(opt.label || lines.join(', '))}">
    <polygon class="sr1" points="${side(2, 3)}"/><polygon class="sl1" points="${side(3, 4)}"/><polygon class="bev" points="${hexPts(0, 0, r)}"/><polygon class="top" points="${inner}"/><polygon class="glo" points="${inner}"/>
    ${opt.mark ? `<path class="im" fill-rule="evenodd" transform="translate(-14 ${opt.my ?? -32}) scale(1.16)" d="${MARK[opt.mark]}"/>` : ''}${lines.map((l, i) => `<text class="tx tx${i}" y="${(opt.y ?? 16) + i * 14}">${esc(l)}</text>`).join('')}</svg>`;
}

/* ---------- the hall ---------- */
const queue = QUEUE; Object.assign(queue, { phase: 'idle', s: 0, left: 30, note: '' });
let join = null, making = false;
const uri = t => `h3client://${D.server.address.replace('wss://', '')}/table/${t.id}`;
const lasted = m => m >= 90 ? `${Math.floor(m / 60)} h ${m % 60} min` : `${m} min`;
const seatWord = s => s.you ? 'You' : s.taken ? s.name || 'Player' : 'free seat';
const stateLine = t => t.state === 'waiting' ? `Waiting for ${lasted(t.minutes)}` : t.state === 'starting' ? (t.countdown_s > 0 ? `Starts in ${t.countdown_s} s` : 'Starting now') : t.state === 'paused' ? 'Paused' : `Running for ${lasted(t.minutes)}`;
function seatsLine(t) {
  const teams = t.teams.map((_, i) => t.seats.filter(s => s.team === i));
  const one = s => `<span class="st ${s.you ? 'you' : s.taken ? 'tk' : 'fr'}">${s.taken ? mark(who(s.name)) : mark('plus')}${esc(seatWord(s))}</span>`;
  return teams.map(m => `<span class="team">${m.map(one).join('')}</span>`).join(t.teams.length > 3 ? '' : '<span class="vs">against</span>');
}
function handover(t) {
  if (!join || join.id !== t.id) return '';
  if (join.phase === 'offer') return `<div class="hand"><p>Games are played in the client, not in the browser. This link opens it at table ${t.id} and takes the free seat.</p>
    <a class="btn lit" href="${esc(uri(t))}" data-act="open">Open the client at table ${t.id}</a><p class="fine"><a href="#lobby" data-act="get">No client yet? Get it first</a>. The seat is not held in the meantime. <button class="ln" data-act="unjoin">Not now</button></p></div>`;
  if (join.phase === 'opening') return `<div class="hand" role="status"><p><b>Waiting for the client.</b> When it sits down, your plate lights up here.</p><p class="fine">Nothing happened? <button class="ln" data-act="open">Open the link again</button></p></div>`;
  return `<div class="hand" role="status"><p><b>You are seated.</b> The table goes on in the client; this page keeps watching it fill. (Prototype: the client is simulated.)</p><p class="fine"><button class="ln" data-act="leave">Give the seat back</button></p></div>`;
}
function action(t) {
  if (join && join.id === t.id) return handover(t);
  if (freeSeats(t)) return `<button class="btn lit" data-act="join">Join</button>`;
  if (t.state === 'running' && t.spectators != null) return `<a class="btn" href="${esc(uri(t))}/watch" data-act="watch">Watch in the client</a>`;
  if (t.state === 'starting') return '<p class="fine">Both seats are taken. Names appear when the game starts, not before.</p>';
  if (t.state === 'paused') return '<p class="fine">Both seats are kept. There is nothing to watch until tomorrow.</p>';
  return '';
}
function cardHTML(t) {
  return `<button class="x" data-act="close" aria-label="Close the card">${mark('plus')}</button>
    <p class="kick">Table <span class="n">${t.id}</span>, ${t.kind}, ${esc(t.format === 'Free for all' ? 'free for all, ' + t.seats.length + ' seats' : t.format)}</p>
    <h2>${esc(t.name)}</h2><p class="where">${esc(cap(t.where))}</p>
    <div class="seats">${seatsLine(t)}</div>
    <dl><div><dt>State</dt><dd data-live="${t.id}">${stateLine(t)}</dd></div><div><dt>Ruleset</dt><dd class="n">${esc(t.rules)}</dd></div>${t.spectators ? `<div><dt>Watching</dt><dd>${t.spectators}</dd></div>` : ''}</dl>
    <div class="act">${action(t)}</div>`;
}
function buildHall() {
  $('#hall').innerHTML = `
  <h1 class="sr">${esc(D.server.name)}: the hall</h1>
  <section class="scene" aria-label="The floor">
    <div id="pad"></div>
    <div id="spots" role="group" aria-label="Tables on the floor. Arrow keys move between tables, Enter opens one."></div>
    <article id="card" class="panel" hidden aria-label="Table"></article>
  </section>
  <header class="h-head"><p class="h-name">${esc(D.server.name)}</p><p class="h-sub">${here0}</p></header>
  <aside class="queue panel" aria-label="Ranked queue"></aside>
  <div class="tools panel" role="group" aria-label="What the hall shows"></div>
  <p class="busy-note" hidden></p>
  <section id="list" tabindex="-1" aria-label="Tables as a list"></section>
  <section class="news" aria-label="News">
    <h2>On the notice board</h2>
    ${D.news.map((n, i) => `<article class="n${i}"><p class="meta"><time datetime="${n.date}">${n.date}</time> ${esc(n.type)}</p><h3>${esc(n.title)}</h3><p>${esc(n.text)}</p>${n.changes.length ? `<dl class="chg">${n.changes.map(([k, v]) => `<div><dt>${esc(k)}</dt><dd>${esc(v)}</dd></div>`).join('')}</dl>` : ''}</article>`).join('')}
  </section>
  <section class="others" aria-label="Other servers"><h2>Other halls</h2><ul>${D.servers.filter(s => !s.here).map(s => `<li><a href="#lobby">${esc(s.name)}</a><span>${s.online} players, ${s.games} games</span><span>${esc(s.vouched)}</span><span class="n">protocol ${s.protocol}${s.protocol !== D.server.protocol ? `, this hall speaks ${D.server.protocol}` : ''}</span></li>`).join('')}</ul></section>`;
  buildTools(); drawQueue(); buildSpots(); drawList(); bindHall();
}
const seg = (name, opts, cur) => `<div class="seg" role="radiogroup" aria-label="${name}">${opts.map(([v, l, x]) => `<button role="radio" aria-checked="${v === cur}" data-set="${name}" data-v="${esc(v)}">${esc(l)}${x != null ? ` <span class="n">${x}</span>` : ''}</button>`).join('')}</div>`;
function buildTools() {
  const n = night(), hit = n.tables.filter(matches).length, names = ['Far', 'Middle', 'Near'];
  $('.tools').innerHTML = seg('mode', [['floor', 'Floor'], ['list', 'List']], st.mode) + seg('night', [['tonight', 'Tonight', 12], ['busy', 'Busy night', 200]], st.night)
    + `<span class="bar"></span>` + seg('format', [['all', 'All formats'], ...FORMATS.map(f => [f, f])], st.format)
    + `<button class="chk" role="checkbox" aria-checked="${st.open}" data-set="open"><i></i>Free seat</button>`
    + (st.mode === 'floor' ? `<span class="bar"></span><div class="zoom" role="group" aria-label="Distance"><button data-zoom="-1" aria-label="Further away">&minus;</button><span id="lvl">${names[level()]}</span><button data-zoom="1" aria-label="Closer">+</button></div>` : '')
    + `<output class="hit">${hit === n.tables.length ? '' : `${hit} of ${n.tables.length} tables stand, the rest are down`}</output>`;
  const bn = $('.busy-note'); bn.hidden = st.night !== 'busy'; bn.textContent = 'A generated night: tonight’s 12 tables, repeated to 200. A figure on a plate is its free seats.';
  document.documentElement.dataset.mode = st.mode; document.documentElement.dataset.night = st.night;
}
function set(k, v) {
  if (k === 'mode') { st.mode = v; st.hot = st.pin = null; showCard(); document.documentElement.dataset.mode = v; resize(); if (v === 'floor') buildPlates(true); }
  if (k === 'night') { st.night = v; st.hot = st.pin = null; join = null; showCard(); buildPlates(true); buildSpots(); const h = home(); Object.assign(cam, { x: h.x, y: h.y, z: h.z * 1.06 }); goTo(h, 700); }
  if (k === 'format') { st.format = v; if (st.night === 'busy' && st.mode === 'floor') { const z = night().zones.find(z => z.f === v); goTo(z ? zoneView(z) : home(), 800); } }
  if (k === 'open') st.open = !st.open;
  if (st.pin && !matches(st.pin)) { st.pin = null; showCard(); }
  retarget(); const f = document.activeElement?.dataset, sel = f?.set ? `[data-set="${f.set}"][data-v="${f.v}"]` : ''; buildTools(); drawList(); rove(); wake();
  if (sel) ($(sel) || $(`[data-set="${k}"]`))?.focus({ preventScroll: true });
  if (k === 'format' || k === 'open') say(`${night().tables.filter(matches).length} tables match`);
}
function zoneView(z) { // the larger of two clear areas: left of the queue, or above it
  const w = z.w + 3, h = (z.bottom - z.y + 5) * COS, areas = phone.matches ? [[10, 60, cam.W - 10, cam.H - 20]] : [[30, 190, cam.W - 372, cam.H - 80], [280, 60, cam.W - 30, cam.H - 362]];
  const fit = areas.map(a => ({ a, s: Math.min((a[2] - a[0]) / w / 1.05, (a[3] - a[1]) / h) })).sort((p, q) => q.s - p.s)[0], s = clamp(fit.s, limits()[0], 48), a = fit.a;
  return { x: z.x + z.w / 2 - ((a[0] + a[2]) / 2 - cam.cx) / s, y: (z.y + z.bottom) / 2 - 1 - ((a[1] + a[3]) / 2 - cam.cy) / s / COS, z: s };
}
function zoomBy(d, at) {
  const steps = st.night === 'busy' ? [home().z, 22, 30, 40, 50, 62, 80] : [home().z * .72, home().z, home().z * 1.3, home().z * 1.7], cur = goal.z;
  const z = d > 0 ? steps.find(s => s > cur * 1.04) ?? cur : [...steps].reverse().find(s => s < cur * .96) ?? cur;
  if (z === cur) return; let { x, y } = goal;
  if (at) { x = mix(x, at[0], d > 0 ? 1 - cur / z : 0); y = mix(y, at[1], d > 0 ? 1 - cur / z : 0); }
  if (d < 0 && z <= home().z * 1.02) ({ x, y } = home());
  goTo({ x, y, z }, 420);
}

/* the queue: the one thing that begins here */
function drawQueue() {
  const q = queue, el = $('.queue'), L = D.ladders.filter(l => l.live), cur = L.find(l => l.id === (q.ladder || L[0].id)), had = el.contains(document.activeElement);
  el.dataset.phase = q.phase;
  if (making) el.innerHTML = `<h2>Create a table</h2><p>Tables are made in the client: map, format, seats, ruleset. This link opens that screen on ${esc(D.server.name)}. The table then appears on the floor, where others can see it.</p><a class="btn lit" href="h3client://longtable.example/create" data-act="none">Open the client</a><p class="fine"><button class="ln" data-act="unmake">Back to the queue</button></p>`;
  else if (q.phase === 'idle') el.innerHTML = `<h2>Ranked queue</h2>${q.note ? `<p class="note" role="status">${esc(q.note)}</p>` : ''}
    <div class="lad" role="radiogroup" aria-label="Ladder">${L.map(l => `<button role="radio" aria-checked="${l.id === cur.id}" data-lad="${l.id}"><b>${esc(l.name)}</b><span>${l.waiting ? l.waiting + ' waiting' : 'nobody waiting'}</span></button>`).join('')}</div>
    <button class="btn go" data-act="queue">Queue for ${esc(cur.name)}</button>
    <p class="fine">${esc(cur.format)}, <span class="n">${esc(cur.rules)}</span>. A bot takes the other seat after ${cur.bot_after_s} s. <button class="ln" data-act="make">Create a casual table</button></p>`;
  else if (q.phase === 'waiting') el.innerHTML = `<h2>${esc(cur.name)}</h2><p class="big n" role="timer" aria-label="Waiting time">${clock(q.s)}</p>
    <div class="track" style="--p:${clamp(q.s / cur.bot_after_s, 0, 1)}"><i></i></div><p>Your plate is lit. A person can sit down opposite at any time; at <span class="n">${clock(cur.bot_after_s)}</span> a bot does.</p><button class="btn" data-act="unqueue">Leave the queue</button>`;
  else if (q.phase === 'found') el.innerHTML = `<h2>The other seat is taken</h2><p class="big n" role="timer" aria-label="Time left to start">${clock(q.left)}</p>
    <div class="track rev" style="--p:${q.left / cur.accept_s}"><i></i></div><p>Who it is, you learn when the game starts. So do they.</p><button class="btn go" data-act="start">Start the game</button><p class="fine"><button class="ln" data-act="unqueue">Decline</button></p>`;
  else el.innerHTML = `<h2>In the client</h2><p>The match on ${esc(cur.name)} has been handed over. The table stays lit until it is decided.</p><p class="fine">Nothing opened? <a href="h3client://longtable.example/ranked" data-act="none">Open the client again</a>.</p><button class="btn" data-act="unqueue">Clear this table</button>`;
  if (had && !el.contains(document.activeElement)) $('button,a', el)?.focus({ preventScroll: true });
}
let tick = 0;
function setQueue(phase, note = '') {
  Object.assign(queue, { phase, note, s: phase === 'waiting' ? 0 : queue.s, left: 30, t0: performance.now() });
  queue.seats[0] = { team: 0, taken: phase !== 'idle', you: phase !== 'idle' }; queue.seats[1] = { team: 1, taken: phase === 'found' || phase === 'client' };
  retarget(); drawQueue(); if (phase !== 'idle') say({ waiting: 'You are in the queue', found: 'The other seat is taken. Start the game within 30 seconds.', client: 'Handed over to the client' }[phase]);
  inkDirty = true; wake();
}
setInterval(() => {
  tick++; let c = false;
  for (const n of Object.values(NIGHTS)) for (const t of n.tables) if (t.state === 'starting' && t.countdown_s > 0) { t.countdown_s--; c = true; }
  if (c && st.view === 'lobby') { $$('[data-live]').forEach(e => { const t = night().tables.find(t => t.id == e.dataset.live); if (t) e.textContent = stateLine(t); }); dirty = true; wake(); }
  const q = queue, sec = Math.floor((performance.now() - q.t0) / 1000);
  if (q.phase === 'waiting') { q.s = sec; if (sec >= 9) setQueue('found'); else drawTimer(clock(q.s), q.s / 60); }
  else if (q.phase === 'found') { q.left = Math.max(0, 30 - sec); if (!q.left) setQueue('idle', 'You did not start in time. The other player keeps the seat, you do not.'); else drawTimer(clock(q.left), q.left / 30); }
}, 1000);
function drawTimer(t, p) { const b = $('.queue .big'); if (b) { b.textContent = t; $('.queue .track').style.setProperty('--p', p); } dirty = true; wake(); }

/* tables: pointer, keyboard, card */
function buildSpots() {
  $('#spots').innerHTML = night().tables.map((t, i) => `<button class="spot" data-i="${i}" tabindex="${i ? -1 : 0}" aria-label="${esc(`Table ${t.id}, ${t.name}, ${t.format}, ${stateLine(t)}, ${freeSeats(t) ? plural(freeSeats(t), 'free seat') : 'no free seat'}`)}"></button>`).join('');
  spots = $$('.spot'); placeSpots();
}
let spots = [];
function rove() { const f = spots.findIndex((b, i) => matches(night().tables[i])); spots.forEach((b, i) => { b.disabled = !matches(night().tables[i]); b.tabIndex = i === f ? 0 : -1; }); }
function screenBox(t) {
  const z = t.plates.reduce((m, p) => Math.max(m, p.h), 0), a = project(t.box[0], t.box[1], z), b = project(t.box[2], t.box[3], z), c = project(t.box[0], t.box[3], z);
  return [Math.min(a[0], c[0]), a[1], b[0], b[1]];
}
function placeSpots() { if (st.mode !== 'floor' || st.view !== 'lobby') return; const T = night().tables; spots.forEach((b, i) => { const r = screenBox(T[i]); b.style.cssText = `transform:translate(${r[0].toFixed(1)}px,${r[1].toFixed(1)}px);width:${(r[2] - r[0]).toFixed(1)}px;height:${(r[3] - r[1]).toFixed(1)}px`; }); }
let cardFor = null;
function showCard() {
  const c = $('#card'), t = st.pin || st.hot; if (!c) return;
  if (!t || t.kind === 'queue') { c.hidden = true; cardFor = null; return; }
  c.dataset.pin = st.pin ? '1' : ''; c.innerHTML = cardHTML(t); c.hidden = false; c.setAttribute('aria-label', `Table ${t.id}, ${t.name}`);
  if (cardFor !== t) { c.classList.remove('in'); void c.offsetWidth; c.classList.add('in'); } cardFor = t; placeCard();
}
function placeCard() {
  const c = $('#card'), t = cardFor; if (!c || c.hidden || !t) return; if (phone.matches) { c.style.transform = ''; return; }
  const r = screenBox(t), w = c.offsetWidth, h = c.offsetHeight, g = 16, right = r[2] + g + w < cam.W - 12;
  const x = right ? r[2] + g : r[0] - g - w > 12 ? r[0] - g - w : clamp(r[0], 12, cam.W - w - 12);
  const q = $('.queue').getBoundingClientRect(), s = $('#world').getBoundingClientRect(); let y = clamp((r[1] + r[3]) / 2 - h / 2, 14, cam.H - h - 84);
  const qx = q.left - s.left, qy = q.top - s.top; if (x + w > qx - 8 && y + h > qy - 10) y = Math.max(14, qy - h - 12);
  c.style.transform = `translate(${Math.round(x)}px,${Math.round(y)}px)`;
}
function tableAt(ex, ey) {
  const r = $('#world').getBoundingClientRect(), [x, y] = unproject(ex - r.left, ey - r.top, .3); let best = null, bd = 1.5;
  for (const t of night().all) { if (x < t.box[0] - .6 || x > t.box[2] + .6 || y < t.box[1] - .6 || y > t.box[3] + 1.4 || !matches(t)) continue;
    for (const p of t.plates) { const d = Math.hypot(p.x - x, p.y - y); if (d < bd) { bd = d; best = t; } } if (y > t.box[3] && level() === 2) best = best || t; }
  return best;
}
let hoverT = 0;
function hot(t, delay = 0) { clearTimeout(hoverT); hoverT = setTimeout(() => { if (st.hot === t) return; st.hot = t; retarget(); if (!st.pin) showCard(); wake(); }, delay); }
function pin(t, focus) { clearTimeout(hoverT); if (join && (!t || join.id !== t.id) && join.phase === 'offer') join = null; st.pin = t; st.hot = null; retarget(); showCard(); wake(); if (focus && t) ($('#card .act button, #card .act a') || $('#card .x'))?.focus({ preventScroll: true }); }
function bindHall() {
  const pad = $('#pad'); let drag = null; const ptr = new Map(); let pinch = 0;
  pad.addEventListener('pointerdown', e => { pad.setPointerCapture(e.pointerId); ptr.set(e.pointerId, e); if (ptr.size === 2) { const [a, b] = [...ptr.values()]; pinch = Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY); } drag = { x: e.clientX, y: e.clientY, cx: goal.x, cy: goal.y, moved: false }; });
  pad.addEventListener('pointermove', e => {
    if (ptr.has(e.pointerId)) ptr.set(e.pointerId, e);
    if (ptr.size === 2) { const [a, b] = [...ptr.values()], d = Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY); if (pinch) { const l = limits(); cam.z = goal.z = clamp(goal.z * d / pinch, l[0], l[1]); fly = null; dirty = true; wake(); } pinch = d; drag.moved = true; return; }
    if (drag && e.buttons) { const dx = e.clientX - drag.x, dy = e.clientY - drag.y; if (Math.hypot(dx, dy) > 6) drag.moved = true;
      if (drag.moved) { goal.x = drag.cx - dx / cam.z; goal.y = drag.cy - dy / cam.z / COS; bound(); fly = null; cam.x = goal.x; cam.y = goal.y; dirty = true; hot(null); wake(); } return; }
    if (e.pointerType !== 'touch') { const t = tableAt(e.clientX, e.clientY); pad.style.cursor = t ? 'pointer' : st.night === 'busy' ? 'grab' : ''; if (t !== st.hot) hot(t, t ? (st.hot ? 40 : 90) : 220); }
  });
  const up = e => { ptr.delete(e.pointerId); pinch = 0; if (!drag) return; const d = drag; drag = null; if (d.moved || e.type === 'pointercancel') return; const t = tableAt(e.clientX, e.clientY);
    if (t && t.kind === 'queue') { $('.queue button')?.focus(); $('.queue').scrollIntoView({ block: 'nearest' }); return; }
    if (t) return pin(t); if (st.pin) return pin(null);
    const r = $('#world').getBoundingClientRect(), p = unproject(e.clientX - r.left, e.clientY - r.top, 0), z = night().zones.find(z => p[0] > z.x - 1 && p[0] < z.x + z.w && p[1] > z.y - 4 && p[1] < z.y + 1); if (z) goTo(zoneView(z), 700); };
  pad.addEventListener('pointerup', up); pad.addEventListener('pointercancel', up);
  pad.addEventListener('pointerleave', () => { if (st.hot) hot(null, 260); });
  pad.addEventListener('dblclick', e => { const r = $('#world').getBoundingClientRect(); zoomBy(1, unproject(e.clientX - r.left, e.clientY - r.top, 0)); });
  pad.addEventListener('wheel', e => { if (!e.ctrlKey && !e.metaKey) return; e.preventDefault(); const r = $('#world').getBoundingClientRect(); if (!fly) zoomBy(e.deltaY < 0 ? 1 : -1, unproject(e.clientX - r.left, e.clientY - r.top, 0)); }, { passive: false });
  const card = $('#card'); card.addEventListener('pointerenter', () => clearTimeout(hoverT)); card.addEventListener('pointerleave', () => { if (!st.pin) hot(null, 200); });
  $('#spots').addEventListener('focusin', e => { const t = night().tables[e.target.dataset.i]; st.pin = null; hot(t); const r = screenBox(t); if (r[0] < 0 || r[2] > cam.W || r[1] < 0 || r[3] > cam.H) goTo({ x: t.x, y: t.y, z: goal.z }, 300); });
  $('#spots').addEventListener('focusout', () => { if (!st.pin) hot(null, 120); });
  $('#spots').addEventListener('click', e => { const b = e.target.closest('.spot'); if (b) pin(night().tables[b.dataset.i], true); });
  $('#spots').addEventListener('keydown', e => { const v = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key]; if (!v) return; e.preventDefault();
    const T = night().tables, a = T[e.target.dataset.i]; let best = null, bs = 1e9; T.forEach((t, i) => { if (t === a || !matches(t)) return; const dx = t.x - a.x, dy = t.y - a.y, f = dx * v[0] + dy * v[1], s = Math.abs(dx * v[1]) + Math.abs(dy * v[0]); if (f < .5) return; const c = f + s * 2.2; if (c < bs) { bs = c; best = i; } });
    if (best != null) { spots.forEach(b => b.tabIndex = -1); spots[best].tabIndex = 0; spots[best].focus({ preventScroll: true }); } });
  $('#hall').addEventListener('click', e => {
    const b = e.target.closest('button,a'); if (!b) return; const d = b.dataset;
    if (d.set) return set(d.set, d.v); if (d.zoom) return zoomBy(+d.zoom);
    if (d.lad) { queue.ladder = d.lad; queue.note = ''; drawQueue(); return $(`[data-lad="${d.lad}"]`).focus(); }
    const row = b.closest('[data-t]'), t = row ? night().tables.find(t => t.id == row.dataset.t) : cardFor;
    const again = () => { retarget(); if (cardFor) showCard(); drawList(); wake(); const h = row ? $(`[data-t="${t.id}"] .act button, [data-t="${t.id}"] .act a`) : $('#card .act button, #card .act a'); h?.focus({ preventScroll: true }); };
    switch (d.act) {
      case 'close': { const i = night().tables.indexOf(cardFor); pin(null); st.hot = null; retarget(); showCard(); spots[i]?.focus({ preventScroll: true }); clearTimeout(hoverT); st.hot = null; showCard(); break; }
      case 'join': if (!row) st.pin = t; join = { id: t.id, phase: 'offer' }; again(); break;
      case 'unjoin': join = null; again(); break;
      case 'open': e.preventDefault(); if (join?.phase === 'seated') break; join = { id: t.id, phase: 'opening' }; again(); clearTimeout(join.to);
        join.to = setTimeout(() => { if (!join || join.id !== t.id || join.phase !== 'opening') return; join.phase = 'seated'; const s = t.seats.find(s => !s.taken); if (s) Object.assign(s, { taken: true, you: true }); say(`You are seated at table ${t.id}`); again(); }, 2600); break;
      case 'leave': { const s = t.seats.find(s => s.you); if (s) Object.assign(s, { taken: false, you: false }); join = null; again(); break; }
      case 'queue': queue.ladder = queue.ladder || D.ladders[0].id; setQueue('waiting'); break;
      case 'unqueue': setQueue('idle'); break; case 'start': setQueue('client'); break;
      case 'make': making = true; drawQueue(); break; case 'unmake': making = false; drawQueue(); break;
      case 'watch': case 'none': case 'get': e.preventDefault(); say('In the finished portal this opens the client.'); break;
    }
  });
  addEventListener('keydown', e => { if (e.key === 'Escape' && (st.pin || st.hot)) { const i = night().tables.indexOf(cardFor), inCard = $('#card').contains(document.activeElement); pin(null); showCard(); if (inCard) { spots[i]?.focus({ preventScroll: true }); clearTimeout(hoverT); showCard(); } } });
}

/* the same tables as a list */
function drawList() {
  const el = $('#list'); if (!el || st.mode !== 'list') { if (el) el.innerHTML = ''; return; }
  const T = night().tables.filter(matches), groups = [['A seat is free', t => t.state === 'waiting'], ['About to start', t => t.state === 'starting'], ['Playing now', t => t.state === 'running'], ['Paused', t => t.state === 'paused']];
  const row = t => `<li data-t="${t.id}" class="s-${t.state}"><div class="gl">${miniTable(t)}<span class="n"><span class="sr">Table </span>${t.id}</span></div><div class="nm"><h3>${esc(t.name)}</h3><p><b>${esc(t.format)}</b>, ${esc(t.where.replace(' · ', ', '))}</p><p class="fx"><span data-live="${t.id}">${stateLine(t)}</span>, ${t.kind}, <span class="n">${esc(t.rules)}</span>${t.spectators ? `, ${t.spectators} watching` : ''}</p></div><div class="ppl">${seatsLine(t)}</div>
    <div class="act">${join?.id === t.id ? '' : action(t).replace(/<p class="fine">.*?<\/p>/, '').replace('Watch in the client', 'Watch<span class="sr"> in the client</span>')}</div>${join?.id === t.id ? `<div class="act wide">${handover(t)}</div>` : ''}</li>`;
  el.innerHTML = groups.map(([n, f]) => { const g = T.filter(f); if (!g.length) return ''; const lim = st.night === 'busy' && !st['all' + n] ? 12 : 999;
    return `<section><h2>${n} <span class="n">${g.length}</span></h2><ul>${g.slice(0, lim).map(row).join('')}</ul>${g.length > lim ? `<button class="btn more" data-more="${n}">Show the other ${g.length - lim}</button>` : ''}</section>`; }).join('') || '<p class="none">No table matches. The filters are strict, the players are few. Take one filter off.</p>';
  $$('[data-more]', el).forEach(b => b.onclick = () => { st['all' + b.dataset.more] = true; drawList(); });
}


/* ---------- tier emblems: one hexagon, one more step for every tier ---------- */
const RAMP = {
  unranked: ['#14170f', '#2c3128', '#5f675a', '#99a18f', '#d9dfd0'], bronze: ['#241207', '#5e3217', '#b06c3a', '#e6ac7a', '#ffe6cb'],
  silver: ['#14181a', '#454e51', '#8e9b9d', '#ced7d6', '#ffffff'], gold: ['#271802', '#74500a', '#d1951c', '#ffd069', '#fff6d6'], platinum: ['#0c211f', '#37645f', '#97c5be', '#dbf2ed', '#ffffff']
};
function defs() {
  let o = ''; const lg = (id, st, a = '') => `<linearGradient id="${id}" ${a || 'x1="0" y1="1" x2="0" y2="0"'}>${st.map(([p, c, k]) => `<stop offset="${p}" stop-color="${c}"${k != null ? ` stop-opacity="${k}"` : ''}/>`).join('')}</linearGradient>`;
  for (const [t, c] of Object.entries(RAMP)) o += lg(`b-${t}`, [[0, c[2]], [.38, c[1]], [1, c[0]]]) + lg(`l-${t}`, [[0, c[4]], [.45, c[3]], [1, c[2]]], 'x1="0" y1="1" x2=".6" y2="0"') + lg(`r-${t}`, [[0, c[3]], [.4, c[2]], [1, c[1]]], 'x1="1" y1="1" x2=".4" y2="0"')
    + `<radialGradient id="g-${t}" cx=".5" cy="1" r=".75"><stop offset="0" stop-color="${c[4]}" stop-opacity=".85"/><stop offset=".45" stop-color="${c[3]}" stop-opacity=".3"/><stop offset="1" stop-color="${c[3]}" stop-opacity="0"/></radialGradient>`;
  for (const [t, c] of Object.entries(RAMP)) o += `<linearGradient id="f-${t}" gradientUnits="userSpaceOnUse" x1="0" y1="50" x2="0" y2="-50"><stop offset="0" stop-color="${c[4]}"/><stop offset=".25" stop-color="${c[3]}"/><stop offset=".55" stop-color="${c[2]}"/><stop offset="1" stop-color="${c[1]}"/></linearGradient>`;
  o += lg('cl', [[0, '#fffdf2'], [.5, '#f1fbf8'], [1, '#ffffff']]) + lg('cr', [[0, '#cfe6df'], [.5, '#86b9b1'], [1, '#bfe0da']]) + `<radialGradient id="halo"><stop offset="0" stop-color="#fff" stop-opacity=".75"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>`;
  o += lg('sweep', [[0, '#fff', 0], [.38, '#ffd9cf', .35], [.5, '#fff', .95], [.62, '#fdf3bf', .4], [1, '#bff0ea', 0]]);
  o += `<clipPath id="hx39"><polygon points="${hexPts(0, 0, 39.5)}"/></clipPath>`;
  const rg = (id, st, a) => `<radialGradient id="${id}" ${a}>${st.map(([p, c]) => `<stop offset="${p}" stop-color="${c}"/>`).join('')}</radialGradient>`;
  o += rg('pl-warm', [[0, '#fffdf6'], [.45, '#fbeed2'], [1, '#d9c79c']], 'cx=".5" cy=".62" r=".62"') + rg('pl-you', [[0, '#fff3c4'], [.5, '#fbd97a'], [1, '#d8a83a']], 'cx=".5" cy=".62" r=".62"') + rg('pl-free', [[0, '#141a14'], [.62, '#1a221b'], [.88, '#2b3a2f'], [1, '#4f6a59']], 'cx=".5" cy=".55" r=".56"')
    + rg('pl-warm-d', [[0, '#fbdc8e'], [1, '#e8b041']], 'cx=".62" cy=".68" r=".7"') + rg('pl-free-d', [[0, '#d9dccd'], [.6, '#cfd8c9'], [1, '#a3c2ae']], 'cx=".5" cy=".5" r=".56"')
    + lg('pl-side', [[0, '#ffeebb'], [1, '#b9c6a2']]) + lg('pl-side2', [[0, '#e6cf95'], [1, '#8f9d7e']]);
  $('#defs').innerHTML = `<defs>${o}</defs>`;
}
const slab = (y, t, tier, w = 40, gap = 0) => { const k = .57735, e = 3.2, h = (s, x0) => { const a = s * x0, b = s * w; return [[a, y + x0 * k], [b, y + w * k], [b, y + w * k + t], [a, y + x0 * k + t]]; };
  const P = a => a.map(p => p.map(v => (+v).toFixed(2)).join()).join(' '), L = h(-1, gap), R = h(1, gap), low = q => [q[3], q[2], [q[2][0], q[2][1] + e], [q[3][0], q[3][1] + e]];
  return `<polygon points="${P(low(L))}" fill="${RAMP[tier][4]}"/><polygon points="${P(low(R))}" fill="${RAMP[tier][3]}"/><polygon points="${P(L)}" fill="url(#l-${tier})"/><polygon points="${P(R)}" fill="url(#r-${tier})"/><path d="M${L[1]}L${L[0]}M${R[0]}L${R[1]}" stroke="${RAMP[tier][4]}" stroke-width=".9" opacity=".8" fill="none"/>`; };
const AT = [7, -12, -31], LIT = { unranked: 0, bronze: 1, silver: 2, gold: 3, platinum: 3 };
function emblem(tier, size, title) {
  const c = RAMP[tier], a = title ? `role="img" aria-label="${cap(tier)}"` : 'aria-hidden="true"';
  if (size <= 24) { // drawn for the pixel grid, not shrunk: outline, then one, two, three steps, then the inverse with a star
    const st = { bronze: [9.200], silver: [5.600, 9.700], gold: [3.900, 7.500, 11.100] }[tier] || [], hx = 'M8 .8L14.300 4.400V11.600L8 15.200L1.700 11.600V4.400z';
    const chev = st.map(y => `<path d="M3.600 ${y + 2.500}L8 ${y}L12.400 ${y + 2.500}" fill="none" stroke="currentColor" stroke-width="${tier === 'gold' ? 1.900 : 2.200}"/>`).join('');
    return `<svg class="em t-${tier}" width="${size}" height="${size}" viewBox="0 0 16 16" ${a}>` + (tier === 'platinum' ? `<path d="${hx}" fill="currentColor"/><path class="cut" d="M8 2.900L9.500 6.100L13 6.600L10.300 8.500L11 12L8 10.300L5 12L5.700 8.500L3 6.600L6.500 6.100z"/>` : `<path d="${hx}" fill="none" stroke="currentColor" stroke-width="1.500"${tier === 'unranked' ? ' stroke-dasharray="2.600 1.700"' : ''}/>${chev}`) + '</svg>';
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
  if (tier === 'platinum') g += `<ellipse cx="0" cy="2" rx="17" ry="42" fill="url(#halo)"/><g class="${big ? 'sb' : ''}"><polygon points="0,-37 -8.500,-20 -8.500,16 0,34" fill="url(#cl)"/><polygon points="0,-37 8.500,-20 8.500,16 0,34" fill="url(#cr)"/><polygon points="0,-37 -8.500,-20 0,-13" fill="#fff"/><polygon points="0,-37 8.500,-20 0,-13" fill="#cfe9e4"/><polygon points="0,34 -8.500,16 0,9" fill="#fff6d6"/><polygon points="0,34 8.500,16 0,9" fill="#e3d9c4"/><path d="M0 -13V9" stroke="#fff" stroke-width=".7"/></g><rect class="sweep" x="-50" y="-40" width="100" height="46" fill="url(#sweep)" opacity=".62"/>`;
  g += '</g>';
  if (tier === 'unranked') g += `<polygon points="${hexPts(0, 0, 24)}" fill="none" stroke="${c[3]}" stroke-width="2.400" stroke-dasharray="6.200 3.800" stroke-dashoffset="3"/>`;
  g += `<path d="M-37 -19L-16 -31L-2 37L-14 30Z" fill="#fff" opacity=".07" clip-path="url(#hx39)"/><polygon points="${hexPts(0, 0, 40.6)}" fill="none" stroke="${c[4]}" stroke-width=".8" opacity="${{ unranked: .3, bronze: .4, silver: .55, gold: .75, platinum: .9 }[tier]}"/>`;
  g += `<path d="M-41 25.700L0 49.400L41 25.700" stroke="${c[4]}" stroke-width="1.100" fill="none" opacity=".9"/>`;
  if (tier === 'gold' || tier === 'platinum') g += v.map(p => `<polygon points="${hexPts(p[0] * 46.500, p[1] * 46.500, tier === 'gold' ? 3.200 : 4)}" fill="${tier === 'gold' ? c[3] : '#fff'}" stroke="${c[1]}" stroke-width=".9"/>`).join('');
  return `<svg class="em big t-${tier}" width="${size}" height="${(size * 1.08).toFixed(0)}" viewBox="-50 -54 100 108" ${a}>${g}</svg>`;
}

/* ---------- the gallery: the ladder as stairs ---------- */
const BAND = { platinum: [1800, 2100], gold: [1500, 1800], silver: [1200, 1500], bronze: [1000, 1200] };
const RES = { W: 'won', D: 'drawn', L: 'lost' };
const form = f => `<span class="form" role="img" aria-label="Last five, oldest first: ${f.map(x => RES[x]).join(', ')}">${f.map(x => `<i class="${x}"></i>`).join('')}</span>`;
const sign = n => n > 0 ? '+' + n : n < 0 ? '−' + -n : '±0';
let openRow = null;
function trend(p) {
  const w = 420, h = 132, L = 46, R = 70, T = 14, B = 22, lo = Math.min(...p.trend), hi = Math.max(...p.trend), pad = Math.max(8, (hi - lo) * .18), a = lo - pad, b = hi + pad;
  const X = i => L + i * (w - L - R) / (p.trend.length - 1), Y = v => T + (b - v) / (b - a) * (h - T - B), pts = p.trend.map((v, i) => `${X(i).toFixed(1)},${Y(v).toFixed(1)}`);
  return `<svg class="trend" viewBox="0 0 ${w} ${h}" role="img" aria-label="Rating over the last ten rated games, from ${p.trend[0]} to ${p.rating}"><path class="gl" d="M${L} ${Y(hi)}H${w - R}M${L} ${Y(lo)}H${w - R}"/><text x="${L - 8}" y="${Y(hi) + 4}" text-anchor="end">${hi}</text><text x="${L - 8}" y="${Y(lo) + 4}" text-anchor="end">${lo}</text>
    <polyline points="${pts.join(' ')}"/>${pts.map((q, i) => i === pts.length - 1 ? `<polygon class="end" points="${hexPts(X(i), Y(p.trend[i]), 6)}"/>` : '').join('')}<text class="now" x="${w - R + 12}" y="${Y(p.rating) + 5}">${p.rating}</text><text x="${L}" y="${h - 3}">ten games ago</text><text x="${w - R}" y="${h - 3}" text-anchor="end">now</text></svg>`;
}
function playerRow(p, tier) {
  const id = 'p-' + p.name.replace(/\W/g, '_'), open = openRow === p.name, L = D.ladders.find(l => l.id === st.ladder), wr = Math.round(p.wins / p.games * 100);
  const mv = p.move < 0 ? `<span class="mv up" title="Up ${-p.move}">${-p.move}</span>` : p.move > 0 ? `<span class="mv dn" title="Down ${p.move}">${p.move}</span>` : '<span class="mv"></span>';
  return `<li class="pl${open ? ' open' : ''}" data-p="${esc(p.name)}"><div class="rw"><span class="rk n">${p.rank ?? ''}</span>${mv.replace('</span>', `<span class="sr">${p.move ? (p.move < 0 ? ' up' : ' down') : 'same place'}</span></span>`)}${emblem(tier, 16)}
    <button class="who" aria-expanded="${open}" aria-controls="${id}">${p.bot ? mark('bot') : ''}<span>${esc(p.name)}</span>${p.bot ? '<span class="sr">, a bot</span>' : ''}</button>
    <span class="lane" data-r="${p.rating}" data-d="${p.deviation}" aria-hidden="true"><i class="haze"></i><i class="peg"></i></span>
    <span class="rt n"><b>${p.rating}</b><span>±${p.deviation}</span></span><span class="dl n"><span class="sr">last game </span>${sign(p.delta)}</span>${form(p.form)}<i class="cv"></i></div>
    <div class="more" id="${id}" ${open ? '' : 'hidden'}>${open ? `${trend(p)}<dl><div><dt>Record</dt><dd><span class="n">${num(p.wins)}</span> won, <span class="n">${num(p.losses)}</span> lost, <span class="n">${p.draws}</span> drawn; ${wr} % won of <span class="n">${num(p.games)}</span> games</dd></div>
      <div><dt>Plays</dt><dd>${esc(p.faction)} in ${p.share} % of <span class="n">${num(p.games)}</span> games, <span class="n">${esc(L.rules)}</span></dd></div><div><dt>Last game</dt><dd>${cap(RES[p.last.result])} ${p.last.result === 'L' ? 'to' : p.last.result === 'D' ? 'with' : 'against'} ${esc(p.last.opponent)}, ${esc(p.last.age)}${/min|h|day/.test(p.last.age) && p.last.age !== 'yesterday' ? ' ago' : ''}, <span class="n">${sign(p.last.change)}</span></dd></div>
      <div><dt>Certainty</dt><dd>${p.deviation > D.threshold ? `±${p.deviation}. Ranked from ±${D.threshold} down, so not yet` : `±${p.deviation}: probably between <span class="n">${p.rating - p.deviation}</span> and <span class="n">${p.rating + p.deviation}</span>`}</dd></div></dl>` : ''}</div></li>`;
}
function buildLadder() {
  const L = D.ladders.find(l => l.id === st.ladder), all = L.live ? D.ladder.slice(0, Math.max(0, L.players - D.unranked.length)) : [], un = L.live ? D.unranked : [], borrowed = L.live && L.id !== D.ladders[0].id;
  const sw = D.ladders.map(l => `<button role="radio" aria-checked="${l.id === L.id}" data-ladder="${l.id}" class="${l.live ? '' : 'shut'}"><b>${esc(l.name)}</b><span>${esc(l.format)}${l.live ? `, ${l.players}` : ', not open yet'}</span></button>`).join('');
  const terrace = (t, i) => {
    const P = all.filter(p => p.tier === t), [lo, hi] = BAND[t], next = TIERS[TIERS.indexOf(t) + 1];
    const top = t === 'platinum' && P.length ? `<div class="topt" aria-label="The top table">${[1, 0, 2].map(k => P[k]).filter(Boolean).map(p => `<button data-top="${esc(p.name)}" class="k${p.rank}" aria-label="${p.rank}. ${esc(p.name)}, ${p.rating}">${plate('taken', [p.name, p.rating], { mark: p.bot ? 'bot' : 'person', th: p.rank === 1 ? 20 : 11, y: 9, my: -36, cls: 'tt' })}<span class="n">${p.rank}</span></button>`).join('')}</div>` : '';
    return `<section class="terrace" data-tier="${t}"><div class="tread"><h2>${cap(t)}</h2><p class="band">${P.length ? plural(P.length, 'player') : L.live ? 'Nobody stands here' : 'Unlit'}, <span class="n">${lo}</span> ${t === 'platinum' ? 'and up' : `to <span class="n">${hi - 1}</span>`}</p>${top}
      ${P.length ? `<ol class="rows">${P.map(p => playerRow(p, t)).join('')}</ol>` : `<p class="nil">${L.live ? (t === 'bronze' ? 'Everyone on this ladder is above it or not yet measured. It is swept daily all the same.' : 'The step is free. It is also cold.') : t === 'platinum' ? 'No whole game has been rated on this server yet. Whoever is first here is also last.' : ''}</p>`}</div>
      <div class="riser"><p class="edge n">${lo}</p>${emblem(t, phone.matches ? 92 : 148)}<p class="says">${cap(t)} begins here</p></div></section>`; };
  $('#gallery').innerHTML = `<header class="g-head"><h1>The gallery</h1><div class="lsw" role="radiogroup" aria-label="Ladder">${sw}</div>
    <p class="lfacts">${L.live ? `<b>${esc(L.name)}</b>, season ${L.season}: ${plural(L.players, 'player')}, ${L.waiting ? L.waiting + ' waiting in the queue' : 'nobody waiting'}. Ruleset <span class="n">${esc(L.rules)}</span>, <span class="n">${esc(L.hash)}</span>.` : `<b>${esc(L.name)}</b>, ${esc(L.format)}: not open yet. Ladders rate single battles today; whole games come later. The stairs are built, the light is off.`}</p>
    ${borrowed ? `<p class="lnote">Prototype: the sample has one set of standings. ${esc(L.name)} borrows its first ${all.length} places from Open Field.</p>` : ''}
    ${L.live ? '<ul class="key"><li><i class="peg"></i>where a rating stands on its step</li><li><i class="haze"></i>how sure we are of it (±)</li><li><span class="form"><i class="W"></i></span>won</li><li><span class="form"><i class="D"></i></span>drawn</li><li><span class="form"><i class="L"></i></span>lost</li></ul>' : ''}</header>
    <div class="stairs${L.live ? '' : ' dark'}"><svg class="art" aria-hidden="true"></svg>${['platinum', 'gold', 'silver', 'bronze'].map(terrace).join('')}
    <section class="terrace ground" data-tier="unranked"><div class="tread"><h2>Not on the stairs yet</h2><p class="band">${un.length ? `${plural(un.length, 'player')} with a deviation above ±${D.threshold}` : 'Nobody has queued'}</p>${un.length ? `<ol class="rows">${un.map(p => playerRow(p, 'unranked')).join('')}</ol><p class="nil">They have a rating. We do not believe it yet; a few more games settle it.</p>` : `<p class="nil">Everybody starts down here, at ±350.</p>`}</div></section></div>`;
  $('.stairs').addEventListener('click', e => { const r = e.target.closest('.rw'), t = e.target.closest('[data-top]'); if (t) { openRow = null; toggleRow(t.dataset.top, true); } else if (r) toggleRow(r.parentNode.dataset.p); });
  $$('.lsw button').forEach(b => b.onclick = () => { st.ladder = b.dataset.ladder; openRow = null; buildLadder(); $(`[data-ladder="${st.ladder}"]`).focus({ preventScroll: true }); });
  drawStairs(); if (window.ResizeObserver) { G.ro?.disconnect(); let w = 0; G.ro = new ResizeObserver(() => { const n = ($('.stairs')?.offsetHeight || 0) + ',' + innerWidth; if (n !== w) { w = n; drawStairs(); } }); G.ro.observe($('.stairs')); }
}
function toggleRow(name, scroll) {
  openRow = openRow === name ? null : name;
  $$('.pl').forEach(li => { const on = li.dataset.p === openRow; if (on === li.classList.contains('open')) return; const p = [...D.ladder, ...D.unranked].find(p => p.name === li.dataset.p), box = document.createElement('ul'); box.innerHTML = playerRow(p, li.closest('.terrace').dataset.tier); li.replaceWith(box.firstElementChild); });
  drawStairs(); const li = $(`.pl[data-p="${CSS.escape(name)}"]`); li?.querySelector('.who').focus({ preventScroll: true }); if (scroll) li?.scrollIntoView({ block: 'center', behavior: calm.matches ? 'auto' : 'smooth' });
}
function drawStairs() { // treads and risers follow the rows, in one perspective
  const box = $('.stairs'), svg = $('.stairs .art'); if (!box || $('#gallery').hidden) return;
  const B = box.getBoundingClientRect(), W = document.documentElement.clientWidth, x0 = -B.left, ph = phone.matches, T = $$('.terrace', box), dayl = document.documentElement.dataset.theme === 'light';
  const cx = B.width / 2, base = B.width / 2 + (ph ? 2 : 22), grow = ph ? 0 : 13, slant = ph ? 5 : 13; let o = '', dd = '';
  const poly = (a, f, x = '') => `<polygon points="${a.map(p => p.map(v => v.toFixed(1)).join()).join(' ')}" fill="${f}" ${x}/>`;
  svg.setAttribute('viewBox', `${x0} 0 ${W} ${B.height}`); svg.style.cssText = `left:${x0}px;width:${W}px;height:${B.height}px`;
  T.forEach((s, i) => {
    const t = s.dataset.tier, tr = $('.tread', s).getBoundingClientRect(), a = tr.top - B.top, b = tr.bottom - B.top, ri = $('.riser', s), e = ri ? ri.getBoundingClientRect().bottom - B.top : B.height, w0 = base + i * (grow + slant), w1 = w0 + slant, ground = t === 'unranked';
    if (ground) { o += `<rect x="${x0}" y="${a}" width="${W}" height="${e - a}" fill="url(#st-g)"/>`; }
    else {
      o += poly([[cx - w0, a], [cx + w0, a], [cx + w1, b], [cx - w1, b]], `url(#tr-${t})`) + poly([[cx - w0, a], [cx + w0, a], [cx + w1, b], [cx - w1, b]], `url(#tp-${t})`);
      o += poly([[cx - w1, b], [cx + w1, b], [cx + w1 + 4, e], [cx - w1 - 4, e]], `url(#ri-${t})`);
      const lamps = ph ? 3 : 7; for (let k = 0; k < lamps; k++) { const lx = cx + (k - (lamps - 1) / 2) * (w1 * 2 / lamps); o += `<ellipse cx="${lx.toFixed(1)}" cy="${e.toFixed(1)}" rx="${(w1 / lamps * .98).toFixed(1)}" ry="${(e - b) * .62}" fill="url(#lp-${t})" clip-path="url(#rc${i})"/>`; }
      dd += `<clipPath id="rc${i}"><rect x="${cx - w1 - 4}" y="${b}" width="${w1 * 2 + 8}" height="${e - b}"/></clipPath>`;
      o += `<path class="nose n-${t}" d="M${cx - w1} ${b}H${cx + w1}"/><path class="foot n-${t}" d="M${cx - w1 - 4} ${e - 1}H${cx + w1 + 4}"/><path class="flank n-${t}" d="M${cx - w0} ${a}L${cx - w1} ${b}M${cx + w0} ${a}L${cx + w1} ${b}"/>`;
    }
    if (i) { const pt = T[i - 1].dataset.tier, pw = base + (i - 1) * (grow + slant) + slant + 4; o += `<ellipse cx="${cx}" cy="${a}" rx="${pw}" ry="58" fill="url(#sp-${pt})" clip-path="url(#sc${i})"/>`; dd += `<clipPath id="sc${i}"><rect x="${x0}" y="${a}" width="${W}" height="70"/></clipPath>`; }
    const lane = $('.lane', s); // the rating scale, engraved across the tread
    if (lane) {
      const band = BAND[t] || [1200, 1600], l = lane.getBoundingClientRect(), lx = l.left - B.left, lw = l.width, rows = $$('.rows .pl', s), first = rows[0].getBoundingClientRect().top - B.top, conv = y => ph ? 1 : mix(.955, 1, (y - a) / (b - a)), X = (v, y) => cx + (lx + clamp((v - band[0]) / (band[1] - band[0]), 0, 1) * lw - cx) * conv(y);
      const step = 50, low = rows[rows.length - 1].getBoundingClientRect().bottom - B.top + 4;
      for (let v = band[0]; v <= band[1]; v += step) { const major = v % 100 === 0; if (ph && !major) continue; o += `<path class="tick${major ? ' mj' : ''}" d="M${X(v, first - 6).toFixed(1)} ${(first - 6).toFixed(1)}L${X(v, low).toFixed(1)} ${low.toFixed(1)}"/>`; if (major) o += `<text class="tl" x="${X(v, first - 14).toFixed(1)}" y="${(first - 13).toFixed(1)}">${v}${t === 'platinum' && v === band[1] ? '+' : ''}</text>`; }
      $$('.lane', s).forEach(el => { const r = el.getBoundingClientRect(), y = r.top + r.height / 2 - B.top, v = +el.dataset.r, d = +el.dataset.d, off = r.left - B.left, p = X(v, y) - off, p0 = X(v - d, y) - off, p1 = X(v + d, y) - off; $('.peg', el).style.left = p.toFixed(1) + 'px'; const z = $('.haze', el); z.style.left = p0.toFixed(1) + 'px'; z.style.width = (p1 - p0).toFixed(1) + 'px'; });
    }
  });
  const off = box.classList.contains('dark'), g = (id, stops, at = 'x1="0" y1="1" x2="0" y2="0"') => `<linearGradient id="${id}" ${at}>${stops.map(([p, c, k = 1]) => `<stop offset="${p}" stop-color="${c}" stop-opacity="${k}"/>`).join('')}</linearGradient>`;
  for (const t of ['platinum', 'gold', 'silver', 'bronze']) { const c = RAMP[t], q = off ? .28 : 1;
    if (dayl) dd += g(`tr-${t}`, [[0, '#f3f2ea'], [1, '#d9d8cb']]) + g(`tp-${t}`, [[0, c[3], .42 * q], [.5, c[3], .16 * q], [1, c[2], .10 * q]]) + g(`ri-${t}`, [[0, c[3], .95], [.5, c[3], .72], [1, c[2], .80]].map(s => off ? [s[0], '#b9bbac', 1] : s)) + `<radialGradient id="lp-${t}"><stop offset="0" stop-color="#fff" stop-opacity="${.75 * q}"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient><radialGradient id="sp-${t}"><stop offset="0" stop-color="#3a3a22" stop-opacity=".34"/><stop offset=".7" stop-color="#3a3a22" stop-opacity=".12"/><stop offset="1" stop-color="#3a3a22" stop-opacity="0"/></radialGradient>`;
    else dd += g(`tr-${t}`, [[0, '#33392f'], [.6, '#23281f'], [1, '#1c2019']]) + g(`tp-${t}`, [[0, c[2], .20 * q], [.3, c[2], .11 * q], [1, c[2], .05 * q]]) + g(`ri-${t}`, [[0, c[3], .80], [.10, c[2], .80], [.5, c[1], .92], [1, c[1], .55]].map(s => off ? [s[0], '#23271f', 1] : s)) + `<radialGradient id="lp-${t}"><stop offset="0" stop-color="${c[4]}" stop-opacity="${.95 * q}"/><stop offset=".4" stop-color="${c[3]}" stop-opacity="${.42 * q}"/><stop offset="1" stop-color="${c[3]}" stop-opacity="0"/></radialGradient><radialGradient id="sp-${t}"><stop offset="0" stop-color="${c[3]}" stop-opacity="${.42 * q}"/><stop offset=".6" stop-color="${c[3]}" stop-opacity="${.12 * q}"/><stop offset="1" stop-color="${c[3]}" stop-opacity="0"/></radialGradient>`; }
  dd += dayl ? g('st-g', [[0, '#dedbce', 0], [.75, '#d2d0c2'], [1, '#cfcdbf']]) : g('st-g', [[0, '#171914', 0], [.7, '#1b1e17'], [1, '#1b1e17']]);
  svg.innerHTML = `<defs>${dd}</defs>${o}`;
}

/* ---------- the griffin: a figure of stacked glass plates, standing on the two hexes it takes ---------- */
const GLASS = {
  g: ['#1d4636', '#2f6a53', '#56937a', '#8dbda3', '#c4dfcf', '#eef7ee'], h: ['#5f3206', '#9a5b0e', '#cf8d20', '#edb648', '#fbd98c', '#fff2cd'],
  w: ['#8f8b70', '#bdb89a', '#dcd7bd', '#efebd8', '#faf7ea', '#ffffff'], o: ['#14180f', '#262c1f', '#3d4633', '#5b664d', '#87927a', '#b5bea8']
};
function griffin() {
  const f = a => a.map(p => p.map(v => v.toFixed(1)).join()).join(' '), out = [];
  const plateOf = (outline, facets, o = {}) => { // facets: [points, glass, tone]
    const t = o.t ?? 5, sh = outline.map(([x, y]) => [x, y + t]);
    out.push(`<g class="gp${o.c ? ' ' + o.c : ''}"${o.a ? ` opacity="${o.a}"` : ''}><polygon points="${f(sh)}" fill="${GLASS[o.g || 'g'][0]}" class="edge"/><polygon points="${f(outline.map(([x, y]) => [x, y + t * .45]))}" fill="${GLASS[o.g || 'g'][1]}"/>${facets.map(([p, g, k]) => `<polygon points="${f(p)}" fill="${GLASS[g][k]}" stroke="${GLASS[g][k]}" stroke-width=".5"/>`).join('')}<polygon points="${f(outline)}" fill="url(#gloss)"/><polygon points="${f(outline)}" class="rim"/></g>`);
  };
  const dir = d => [Math.cos(d * Math.PI / 180), Math.sin(d * Math.PI / 180)];
  const blade = (x, y, d, len, w, g, k, o = {}) => { // one feather: two folds along a quill, the tip cut at the hexagon's angle
    const [c, s] = dir(d), P = (a, b) => [x + c * a - s * b, y + s * a + c * b], tip = P(len, w * .12), l = P(len * .80, -w * .52), l0 = P(len * .30, -w * .46), rr = P(len * .90, w * .46), r0 = P(len * .30, w * .46), a = P(0, -w * .22), b = P(0, w * .22), m = P(len * .55, -w * .02);
    plateOf([a, l0, l, tip, rr, r0, b], [[[a, l0, l, tip, m], g, clamp(k + 1, 0, 5)], [[a, m, tip, rr, r0, b], g, k], ...(o.eye ? [[[P(len * .80, -w * .52), tip, rr, P(len * .78, w * .47), P(len * .70, 0)], o.eye[0], o.eye[1]]] : [])], { g, t: o.t ?? 4, ...o });
  };
  // far wing
  for (let i = 0; i < 7; i++) blade(250 - i * 1.5, 205 + i * 9, -106 + i * 10.5, 206 - i * 9, 33, 'g', i % 2 ? 1 : 0, { c: 'far' });
  // tail
  { const c = [[470, 284], [560, 330], [640, 262], [584, 172]], N = 11, B = t => { const u = 1 - t; return [0, 1].map(k => u * u * u * c[0][k] + 3 * u * u * t * c[1][k] + 3 * u * t * t * c[2][k] + t * t * t * c[3][k]); }, L = [], R = [], M = [];
    for (let i = 0; i <= N; i++) { const t = i / N, p = B(t), e = B(Math.min(1, t + .01)), z = B(Math.max(0, t - .01)), n = Math.hypot(e[0] - z[0], e[1] - z[1]), w = mix(14, 7, t), nx = -(e[1] - z[1]) / n * w, ny = (e[0] - z[0]) / n * w; L.push([p[0] + nx, p[1] + ny]); R.push([p[0] - nx, p[1] - ny]); M.push([p[0] + nx * .1, p[1] + ny * .1]); }
    const fc = []; for (let i = 0; i < N; i++) fc.push([[L[i], L[i + 1], M[i + 1], M[i]], 'h', i % 2 ? 1 : 2], [[M[i], M[i + 1], R[i + 1], R[i]], 'h', i % 2 ? 3 : 4]); plateOf([...L, ...R.reverse()], fc, { g: 'h', t: 5 }); }
  blade(585, 178, -168, 58, 24, 'o', 1); blade(587, 176, -82, 66, 24, 'o', 1); blade(586, 180, -126, 92, 32, 'o', 2, { eye: ['h', 3] });
  // far legs
  plateOf([[392, 338], [452, 344], [436, 416], [450, 452], [428, 498], [436, 527], [380, 527], [386, 511], [404, 494], [414, 456], [390, 420]], [[[[392, 338], [424, 340], [412, 418], [390, 420]], 'h', 1], [[[424, 340], [452, 344], [436, 416], [412, 418]], 'h', 0], [[[390, 420], [436, 416], [450, 452], [414, 456]], 'h', 1], [[[414, 456], [450, 452], [428, 498], [404, 494]], 'h', 0], [[[404, 494], [428, 498], [436, 527], [380, 527], [386, 511]], 'h', 1]], { g: 'h' });
  const talon = (x, y, a, n, k) => { for (const [d, l] of a) { const [c, s] = dir(d), P = (u, v) => [x + c * u - s * v, y + s * u + c * v]; plateOf([P(-3, -6), P(l * .66, -5), P(l * .72, 4.500), P(-3, 6)], [[[P(-3, -6), P(l * .66, -5), P(l * .70, 0), P(-3, 0)], 'h', k + 1], [[P(-3, 0), P(l * .70, 0), P(l * .72, 4.500), P(-3, 6)], 'h', k]], { g: 'h', t: 3 }); plateOf([P(l * .66, -5), P(l * .88, -4), P(l + 3, 5), P(l * .72, 5)], [[[P(l * .66, -5), P(l * .88, -4), P(l + 3, 5), P(l * .72, 5)], 'o', 1]], { g: 'o', t: 3 }); } };
  // raised foreleg
  plateOf([[214, 322], [250, 356], [226, 392], [176, 398], [158, 380], [176, 352]], [[[[214, 322], [250, 356], [206, 366]], 'w', 1], [[[214, 322], [206, 366], [176, 352]], 'w', 3], [[[176, 352], [206, 366], [176, 398], [158, 380]], 'w', 2], [[[206, 366], [250, 356], [226, 392], [176, 398]], 'w', 0]], { g: 'w' });
  plateOf([[158, 378], [178, 396], [146, 446], [128, 438]], [[[[158, 378], [168, 388], [137, 442], [128, 438]], 'h', 3], [[[168, 388], [178, 396], [146, 446], [137, 442]], 'h', 2]], { g: 'h' });
  talon(136, 441, [[158, 44], [118, 46], [76, 40]], 0, 2);
  // body
  const b = { a: [202, 296], b: [250, 246], c: [330, 258], d: [400, 262], e: [462, 262], f: [452, 336], g: [428, 380], h: [350, 394], i: [286, 402], j: [236, 398], k: [204, 352], m: [272, 322], n: [350, 328], o: [410, 318] };
  plateOf([b.a, b.b, b.c, b.d, b.e, b.f, b.g, b.h, b.i, b.j, b.k], [[[b.a, b.b, b.m], 'h', 4], [[b.b, b.c, b.n, b.m], 'h', 4], [[b.c, b.d, b.o, b.n], 'h', 3], [[b.d, b.e, b.f, b.o], 'h', 4], [[b.o, b.f, b.g], 'h', 2], [[b.n, b.o, b.g, b.h], 'h', 2], [[b.m, b.n, b.h, b.i], 'h', 1], [[b.a, b.m, b.j, b.k], 'h', 3], [[b.m, b.i, b.j], 'h', 2]], { g: 'h', t: 7 });
  // near hind leg
  const q = { a: [396, 288], b: [440, 256], c: [492, 274], d: [516, 328], e: [502, 384], f: [526, 438], g: [508, 500], h: [508, 530], i: [436, 530], j: [442, 511], k: [472, 496], l: [482, 450], m: [448, 414], n: [406, 372], o: [454, 330] };
  plateOf([q.a, q.b, q.c, q.d, q.e, q.f, q.g, q.h, q.i, q.j, q.k, q.l, q.m, q.n], [[[q.a, q.b, q.o, q.n], 'h', 4], [[q.b, q.c, q.o], 'h', 5], [[q.c, q.d, q.o], 'h', 4], [[q.d, q.e, q.o], 'h', 3], [[q.n, q.o, q.m], 'h', 3], [[q.o, q.e, q.m], 'h', 2], [[q.m, q.e, q.f, q.l], 'h', 3], [[q.l, q.f, q.g, q.k], 'h', 2], [[q.k, q.g, q.h, [472, 530]], 'h', 3], [[q.j, q.k, [472, 530], q.i], 'h', 4]], { g: 'h', t: 6 });
  for (const x of [440, 456, 472]) plateOf([[x, 523], [x + 9, 523], [x + 5, 533], [x - 5, 533]], [[[[x, 523], [x + 9, 523], [x + 5, 533], [x - 5, 533]], 'o', 1]], { g: 'o', t: 2 });
  // standing foreleg
  plateOf([[232, 372], [288, 376], [284, 420], [262, 446], [240, 440], [226, 410]], [[[[232, 372], [260, 374], [252, 443], [240, 440], [226, 410]], 'w', 3], [[[260, 374], [288, 376], [284, 420], [262, 446], [252, 443]], 'w', 1]], { g: 'w' });
  plateOf([[240, 438], [262, 444], [258, 506], [240, 506]], [[[[240, 438], [251, 441], [249, 506], [240, 506]], 'h', 3], [[[251, 441], [262, 444], [258, 506], [249, 506]], 'h', 1]], { g: 'h' });
  talon(248, 508, [[166, 62], [140, 40], [24, 40]], 0, 2);
  // neck: rows of short feathers over the chest
  plateOf([[146, 172], [214, 120], [258, 190], [280, 262], [272, 330], [240, 384], [206, 366], [180, 322], [166, 262], [156, 214]], [[[[146, 172], [214, 120], [258, 190], [280, 262], [272, 330], [240, 384], [206, 366], [180, 322], [166, 262], [156, 214]], 'w', 1]], { g: 'w', t: 6 });
  for (let i = 5; i >= 0; i--) { const v = i / 5, y = 196 + v * 142, xl = mix(160, 200, v), xr = mix(240, 262, Math.min(1, v * 1.4)), n = i % 2 ? 4 : 3; for (let k = 0; k < n; k++) { const x = mix(xl, xr, (k + .5) / n); blade(x, y - 14, 104 - (k / n) * 26 - v * 6, 54 + v * 6, 30, v > .75 ? 'h' : 'w', v > .75 ? 3 : 4 - Math.min(2, k), { t: 3.500 }); } }
  // near wing: ten long feathers, two rows of coverts, the arm
  const S = [268, 292], W = [322, 122], arm = u => [mix(W[0], S[0], u), mix(W[1], S[1], u)];
  for (let i = 0; i < 11; i++) { const u = i / 10, [x, y] = arm(u * .86), d = -68 + i * 9.1; blade(x, y, d, [214, 246, 262, 266, 264, 258, 250, 240, 228, 214, 196][i], 40, 'g', [3, 2, 3, 2, 2, 1, 2, 1, 1, 0, 1][i], { t: 5, eye: i < 8 ? ['h', 3] : null }); }
  for (let i = 0; i < 9; i++) { const u = i / 8, [x, y] = arm(u * .88); blade(x, y, -60 + i * 10.6, 150 - u * 26, 36, 'g', [4, 3, 4, 3, 3, 2, 3, 2, 2][i], { t: 4.500 }); }
  for (let i = 0; i < 8; i++) { const u = i / 7, [x, y] = arm(u * .9); blade(x, y, -52 + i * 11.8, 86 - u * 10, 32, 'g', 4 - (i % 2), { t: 4 }); }
  plateOf([[300, 104], [326, 92], [350, 108], [344, 142], [318, 222], [296, 304], [262, 318], [250, 290], [268, 222]], [[[[300, 104], [326, 92], [322, 128]], 'g', 5], [[[326, 92], [350, 108], [344, 142], [322, 128]], 'g', 3], [[[300, 104], [322, 128], [292, 218], [268, 222]], 'g', 4], [[[322, 128], [344, 142], [318, 222], [292, 218]], 'g', 2], [[[268, 222], [292, 218], [272, 296], [250, 290]], 'g', 5], [[[292, 218], [318, 222], [296, 304], [272, 296]], 'g', 3], [[[250, 290], [272, 296], [262, 318]], 'g', 4], [[[272, 296], [296, 304], [262, 318]], 'g', 2]], { t: 7 });
  // crest and ears
  for (const [d, l, k] of [[58, 62, 2], [38, 66, 3], [18, 62, 3], [0, 52, 4]]) blade(218, 134 + d * .3, d, l, 24, 'w', k, { t: 3.500 });
  plateOf([[206, 112], [240, 58], [236, 124]], [[[[206, 112], [240, 58], [222, 118]], 'w', 2], [[[222, 118], [240, 58], [236, 124]], 'w', 0]], { g: 'w', t: 4 });
  // head
  plateOf([[132, 122], [160, 98], [198, 96], [228, 120], [234, 158], [208, 190], [168, 198], [140, 182], [142, 150]], [[[[132, 122], [160, 98], [178, 118]], 'w', 5], [[[160, 98], [198, 96], [178, 118]], 'w', 4], [[[198, 96], [228, 120], [178, 118]], 'w', 3], [[[178, 118], [228, 120], [234, 158], [192, 148]], 'w', 2], [[[192, 148], [234, 158], [208, 190]], 'w', 1], [[[192, 148], [208, 190], [168, 198]], 'w', 3], [[[142, 150], [192, 148], [168, 198], [140, 182]], 'w', 4], [[[132, 122], [178, 118], [192, 148], [142, 150]], 'w', 3]], { g: 'w', t: 6 });
  plateOf([[180, 100], [196, 40], [218, 112]], [[[[180, 100], [196, 40], [200, 106]], 'w', 5], [[[200, 106], [196, 40], [218, 112]], 'w', 1]], { g: 'w', t: 5 });
  plateOf([[143, 171], [112, 170], [97, 182], [120, 193], [148, 188]], [[[[143, 171], [112, 170], [120, 180]], 'h', 2], [[[112, 170], [97, 182], [120, 193], [148, 188], [143, 171], [120, 180]], 'h', 1]], { g: 'h', t: 3 });
  plateOf([[134, 121], [110, 124], [86, 142], [74, 170], [78, 192], [92, 176], [114, 168], [145, 170], [146, 142]], [[[[134, 121], [110, 124], [104, 144], [146, 142]], 'h', 5], [[[110, 124], [86, 142], [104, 144]], 'h', 4], [[[86, 142], [74, 170], [78, 192], [92, 176], [104, 144]], 'h', 3], [[[104, 144], [92, 176], [114, 168], [145, 170], [146, 142]], 'h', 2]], { g: 'h', t: 5 });
  plateOf([[130, 124], [172, 116], [204, 130], [176, 133], [150, 138]], [[[[130, 124], [172, 116], [150, 138]], 'o', 2], [[[172, 116], [204, 130], [176, 133], [150, 138]], 'o', 1]], { g: 'o', t: 3 });
  out.push(`<polygon points="${hexPts(165, 145, 9)}" fill="${GLASS.o[0]}"/><polygon points="${hexPts(164, 144.500, 6.400)}" fill="#ffcf4a"/><polygon points="${hexPts(162.500, 145, 3)}" fill="${GLASS.o[0]}"/><circle cx="165.500" cy="142" r="1.500" fill="#fff"/>`);
  // the two hexes under it, in the floor's perspective
  const base = (cx, cls) => { const R = 154, ky = .37, cy = 528, v = Array.from({ length: 6 }, (_, i) => { const a = (i * 60 - 90) * Math.PI / 180; return [cx + R * Math.cos(a), cy + R * ky * Math.sin(a)]; }), t = 20, lo = i => [v[i][0], v[i][1] + t], inn = v.map(([x, y]) => [cx + (x - cx) * .93, cy + (y - cy) * .93]);
    return `<g class="base ${cls}"><polygon class="b1" points="${f([v[2], v[3], lo(3), lo(2)])}"/><polygon class="b2" points="${f([v[3], v[4], lo(4), lo(3)])}"/><polygon class="b0" points="${f(v)}"/><polygon class="b3" points="${f(inn)}"/></g>`; };
  return `<svg class="griffin" viewBox="52 -88 600 702" role="img" aria-label="A griffin put together from glass plates, standing across two hexes"><defs><linearGradient id="gloss" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".42"/><stop offset=".42" stop-color="#fff" stop-opacity=".04"/><stop offset="1" stop-color="#1a2010" stop-opacity=".16"/></linearGradient><radialGradient id="gsh"><stop offset="0" stop-color="#23281a" stop-opacity=".55"/><stop offset=".6" stop-color="#23281a" stop-opacity=".22"/><stop offset="1" stop-color="#23281a" stop-opacity="0"/></radialGradient><radialGradient id="glow2"><stop offset="0" stop-color="#ffe9b8" stop-opacity=".9"/><stop offset=".5" stop-color="#ffdf9c" stop-opacity=".28"/><stop offset="1" stop-color="#ffdf9c" stop-opacity="0"/></radialGradient><linearGradient id="foot2" x1="0" y1="0" x2="0" y2="1"><stop offset=".35" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#ffe9b0" stop-opacity=".55"/></linearGradient></defs>
    <ellipse class="gglow" cx="340" cy="330" rx="330" ry="300" fill="url(#glow2)"/>${base(210, '')}${base(478, '')}<ellipse class="gshadow" cx="372" cy="532" rx="220" ry="34" fill="url(#gsh)"/><g class="figure">${out.join('')}</g></svg>`;
}

/* ---------- the library ---------- */
const SPAN = { damage: 'Damage', attack: 'Attack', defense: 'Defense', hit_points: 'Hit points', speed: 'Speed', growth: 'Growth per week', cost: 'Cost', fight_value: 'Fight value', ai_value: 'AI value' };
function reach() { // hexes within the creature's speed on the empty 15 by 11 field
  const at = [2, 5];
  const dist = (c, r) => { const x = (cellX(c, r) - cellX(...at)) / S3, dy = Math.abs(r - at[1]); return Math.round(Math.max(dy, Math.abs(x) + dy / 2)); };
  let o = '', n6 = 0, n9 = 0; for (let r = 0; r < 11; r++) for (let c = 0; c < 15; c++) { const d = dist(c, r), here = r === at[1] && (c === at[0] || c === at[0] - 1), k = here ? 'me' : d <= 6 ? 'n6' : d <= 9 ? 'n9' : 'out'; if (!here && d <= 6) n6++; if (!here && d <= 9) n9++; o += `<polygon class="${k}" points="${hexPts(cellX(c, r), cellY(r), .93)}"/>`; }
  return { svg: `<svg class="reach" viewBox="-1 -1.1 ${(15.5 * S3 + .3).toFixed(2)} 17.2" role="img" aria-label="Battlefield of 15 by 11 hexes. From the left edge the Griffin has ${n6} hexes within 6 steps, the Royal Griffin ${n9} within 9.">${o}</svg>`, n6, n9 };
}
function buildWiki() {
  const w = D.wiki, a = w.griffin, b = w.royal_griffin, R = reach();
  const val = (c, k) => k === 'damage' ? c.damage.join('–') : k === 'cost' ? c.cost.gold : c[k], raw = (c, k) => k === 'damage' ? c.damage[1] : k === 'cost' ? c.cost.gold : c[k];
  const rows = ['attack', 'defense', 'damage', 'hit_points', 'speed', 'growth', 'cost', 'fight_value', 'ai_value'].map(k => { const d = raw(b, k) - raw(a, k); return `<tr class="${d ? 'df' : 'eq'}"><th scope="row">${SPAN[k]}</th><td>${val(a, k)}</td><td>${val(b, k)}${k === 'cost' ? '' : ''}</td><td class="d">${d ? '+' + d : 'same'}</td></tr>`; }).join('');
  const kinds = { wiki: 'Wiki', vcmi: 'VCMI', observation: 'Observation' };
  const rule = (x, i) => `<article class="rule" id="${x.id}"><header><span class="n">${x.id}</span><span class="stt">${x.status}</span></header><h3>${esc(x.title)}</h3><p class="sum">${esc(x.summary).replace(/\b([A-Z]{3}-[A-Z]{3}-\d{3}(?:(?:\.\.|\/)\d{3})?|Q-\d{4}|BAT-QUIRK-\d+)\b/g, m => D.wiki.rules.some(r => r.id === m && m !== x.id) ? `<a class="n" href="#griffin" data-goto="${m}">${m}</a>` : m === w.quirk.id ? `<a class="n" href="#griffin" data-goto="quirk">${m}</a>` : `<span class="n">${m}</span>`)}</p>
    <details><summary>${plural(x.sources.length, 'source')}${x.sources.some(s => /disagrees/.test(s.ref)) ? ', one disagrees' : ''}</summary><ul>${x.sources.map(s => `<li><span class="sk">${kinds[s.kind] || esc(s.kind)}<small>${esc(s.confidence)} confidence</small></span><span>${esc(s.ref)}${s.url ? ` <a href="${esc(s.url)}" rel="noopener">${esc(new URL(s.url).hostname)}</a>` : ''}</span></li>`).join('')}</ul></details></article>`;
  const tot = Object.values(D.rule_counts).reduce((x, y) => x + y, 0), q = w.quirk;
  $('#library').innerHTML = `
  <section class="hero"><div class="tx"><p class="crumb">Library, creatures, ${cap(a.faction)}, level ${a.level}</p><h1>${esc(a.name)}</h1><p class="lead">${esc(w.griffin_text)}</p>
    <dl class="abil"><div><dt>${mark('person')}Retaliates</dt><dd><b>twice a round</b> as ${esc(a.name)}, <b>without limit</b> as ${esc(b.name)}</dd></div><div><dt>Takes</dt><dd><b>two hexes</b>, as drawn</dd></div><div><dt>Moves</dt><dd><b>flying</b>, so over whatever is in the way</dd></div><div><dt>Is</dt><dd><b>alive</b>, with everything that follows from it</dd></div></dl></div>
    <figure>${griffin()}</figure></section>
  <section class="stages"><h2>Both stages</h2><div class="st2"><table><thead><tr><td></td><th scope="col">${esc(a.name)}</th><th scope="col">${esc(b.name)}</th><th scope="col"><span class="sr">Difference</span></th></tr></thead><tbody>${rows}<tr class="df"><th scope="row">Retaliations</th><td>2</td><td class="wd">no limit</td><td class="d"></td></tr></tbody></table>
    <figure class="rc">${R.svg}<figcaption><span><i class="n6"></i>within 6 steps, both stages: <span class="n">${R.n6}</span> hexes</span><span><i class="n9"></i>within 9, only the Royal Griffin: <span class="n">${R.n9 - R.n6}</span> more</span><span><i class="me"></i>its two hexes at the start. Empty field, front hex counted.</span></figcaption></figure></div>
    <p class="fine">Numbers from ruleset <span class="n">base:faithful</span>. Cost in gold.</p></section>
  <section class="rules"><h2>The rules behind it</h2>${w.rules.map(rule).join('')}</section>
  <section class="quirk" id="quirk"><div><p class="crumb"><span class="n">${q.id}</span>, a quirk, ${esc(q.stance)}</p><h2>${esc(q.title)}</h2><p>${esc(q.text)}</p><p class="n fl">${esc(q.flag)}</p></div>
    <div class="sw"><div class="seg" role="radiogroup" aria-label="Profile"><button role="radio" aria-checked="true" data-prof="1">base:faithful</button><button role="radio" aria-checked="false" data-prof="0">base:strict-fixed</button></div><div id="qres" aria-live="polite"></div></div></section>
  <section class="mod"><div><h2>For modders</h2><p>An override changes a creature without touching the pack. This one gives the Griffin five more hit points and one more retaliation, three in all.</p></div><div class="code"><button class="btn" data-copy>Copy</button><pre tabindex="0"><code>${w.override.split('\n').map(l => esc(l).replace(/^(\[\[.*\]\])$/, '<b>$1</b>').replace(/^(\w+)( = )/, '<i>$1</i>$2')).join('\n')}</code></pre></div></section>
  <section class="shelves"><h2>The shelves</h2><p>${num(tot)} rules in the catalogue. The number is a coincidence and will not last.</p><ul>${Object.entries(D.rule_counts).sort((x, y) => y[1] - x[1]).map(([k, v], i) => `<li style="--v:${v}"><span>${k === 'rmg' ? 'Map generator' : cap(k)}</span><span class="n">${v}</span></li>`).join('')}</ul></section>`;
  const prof = on => { $('#qres').innerHTML = `${plate(on ? 'free' : 'taken', [on ? 'no luck' : '+1 luck'], { y: 5, th: 9, label: on ? 'Dark plate: never lucky' : 'Lit plate: lucky at 1 in 24' })}<p>${on ? '<b>On.</b> A stack without a hero never strikes luckily. The screen says otherwise; the screen is wrong.' : '<b>Off.</b> A stack without a hero strikes luckily as often as its luck says: 1 in 24 at +1.'}</p>`; $$('[data-prof]').forEach(b => b.setAttribute('aria-checked', String((b.dataset.prof === '1') === on))); };
  prof(true); $$('[data-prof]').forEach(b => b.onclick = () => prof(b.dataset.prof === '1'));
  $('[data-copy]').onclick = async e => { try { await navigator.clipboard.writeText(w.override); e.target.textContent = 'Copied'; } catch { const s = getSelection(), g = document.createRange(); g.selectNodeContents($('.code code')); s.removeAllRanges(); s.addRange(g); e.target.textContent = 'Selected'; } setTimeout(() => e.target.textContent = 'Copy', 1800); };
  $('#library').addEventListener('click', e => { const l = e.target.closest('[data-goto]'); if (l) { e.preventDefault(); $('#' + l.dataset.goto).scrollIntoView({ behavior: calm.matches ? 'auto' : 'smooth', block: 'start' }); } });
}

/* ---------- the workshop ---------- */
function buildKit() {
  const set = (g, n) => `<div class="ground ${g}" aria-label="${n}">${TIERS.map(t => `<figure>${emblem(t, 160, true)}<div>${[64, 32, 16].map(z => emblem(t, z)).join('')}</div><figcaption>${cap(t)}</figcaption></figure>`).join('')}</div>`;
  const chip = (s, l, o, c) => `<figure>${plate(s, l, o)}<figcaption>${c}</figcaption></figure>`;
  $('#workshop').innerHTML = `<header><h1>The workshop</h1><p class="lead">What the hall is made of, laid out on the bench.</p></header>
  <section class="kem"><h2>Emblems</h2><p>One hexagon. Every tier climbs one step; the steps not reached stay engraved. Platinum climbs all three and has something standing on top. Shown at 160, 64, 32 and 16 px; at 16 the drawing is a different, simpler one.</p>${set('night', 'On the night ground')}${set('dayg', 'On the day ground')}</section>
  <section class="kseat"><h2>A seat, in its states</h2><div class="chips">
    ${chip('taken', ['Pell'], { mark: 'person', y: 18 }, 'Taken')}${chip('taken', ['ckpt-41'], { mark: 'bot', y: 18 }, 'Taken by a bot')}${chip('taken', ['Player'], { mark: 'person', y: 18 }, 'Ranked, before the start')}${chip('free', ['Free'], { mark: 'plus', y: 18 }, 'Free')}${chip('you', ['You'], { mark: 'person', y: 18 }, 'Yours')}${chip('paused', ['Tarn'], { mark: 'person', y: 18 }, 'Paused')}</div></section>
  <section class="kbtn"><div><h2>Buttons</h2><p>One screen has one cinnabar button. A free seat is taken with a lit one. The rest is glass.</p><div class="bs"><button class="btn go">Queue for Siege</button><button class="btn lit">Join</button><button class="btn">Watch in the client</button><button class="btn" disabled>Not open yet</button><a href="#kit">A link</a></div></div>
    <div class="panel kp"><h2>A panel</h2><p>It belongs to you, so it is round. At night its bright edge is at the foot, because that is where the light is. By day the shadow is there.</p><div class="seg" role="radiogroup" aria-label="Sample"><button role="radio" aria-checked="true">Selected</button><button role="radio" aria-checked="false">Not selected</button></div></div></section>
  <section class="kcol"><h2>Glass and light</h2><ul>${[['ground', 'Ground'], ['cel', 'Celadon, the glass'], ['warm', 'Lit, someone is there'], ['butter', 'Butter, that is you'], ['go2', 'Cinnabar, act here'], ['bronze', 'Bronze'], ['silver', 'Silver'], ['gold', 'Gold'], ['platinum', 'Platinum']].map(([v, l]) => `<li><svg viewBox="-46 -52 92 104" aria-hidden="true"><polygon points="${hexPts(0, 0, 50)}" style="fill:var(--${v})"/></svg>${l}</li>`).join('')}</ul></section>
  <section class="kty"><h2>Type</h2><p class="t1">Archivo, wide when it lies on the floor</p><p class="t2">Archivo, narrow when it has to fit on a plate</p><p class="t3">IBM Plex Sans for everything that is read rather than seen, at sixteen pixels and up where there is room.</p><p class="t4 n">2014 ±48, 0:12, base:faithful</p></section>
  <section class="ksum"><p><b>Corners.</b> What is part of the building has the hexagon’s true corners and a thin bevel of light; what is handed to the visitor, a card or a control, is round.</p><p><b>Best at.</b> Showing at one glance, for 12 tables or 200, who sits where, what is under way and where a seat is free.</p><p><b>What it costs.</b> A WebGL scene with a plain list beside it, both to be kept equally good, and a layout rule for every new table format.</p></section>`;
}

function buildRooms() { defs(); window.__enter.ladder = () => buildLadder(); if (typeof buildWiki === 'function') { buildWiki(); buildKit(); } }


/* ---------- light and rooms ---------- */
const NATURAL = { lobby: 'dark', ladder: 'dark', griffin: 'light', kit: 'dark' };
const EL = { lobby: 'hall', ladder: 'gallery', griffin: 'library', kit: 'workshop' };
function applyLight(now) {
  const t = st.theme === 'auto' ? NATURAL[st.view] : st.theme; document.documentElement.dataset.theme = t; dayGoal = t === 'light' ? 1 : 0; if (now) day = dayGoal;
  inkDirty = dirty = true; wake();
  $('#light').innerHTML = [['auto', 'Auto'], ['dark', 'Dark'], ['light', 'Light']].map(([v, l]) => `<button aria-pressed="${st.theme === v}" data-l="${v}">${l}</button>`).join('');
}
window.setTheme = t => { if (!['auto', 'dark', 'light'].includes(t)) return; st.theme = t; applyLight(); if (st.view === 'ladder') drawStairs(); };
$('#light').addEventListener('click', e => { const b = e.target.closest('button'); if (b) { setTheme(b.dataset.l); $(`#light [data-l="${b.dataset.l}"]`).focus(); } });
function route(first) {
  const v = location.hash.slice(1), next = EL[v] ? v : first ? 'lobby' : null; if (!next) return; const same = next === st.view && !first;
  if (same) return;
  st.view = next; document.documentElement.dataset.view = next; st.hot = st.pin = null; showCard();
  const enter = () => { for (const [k, id] of Object.entries(EL)) $('#' + id).hidden = k !== next; window.scrollTo(0, 0); $('#skip').hidden = next !== 'lobby'; if (window.__enter[next]) window.__enter[next](); };
  drawPlan(); applyLight(first);
  if (first || calm.matches) { enter(); resize(); goTo(home(), 0); return; }
  document.documentElement.classList.add('moving'); visible = true; goTo(home(), 1000);
  setTimeout(enter, 380); setTimeout(() => document.documentElement.classList.remove('moving'), 560);
  $('#say').textContent = ''; say(ROOMS.find(r => r.v === next).n);
}
window.__enter = {};
$('#skip').addEventListener('click', e => { e.preventDefault(); if (st.mode !== 'list') set('mode', 'list'); $('#list').focus(); });
$('#foot').innerHTML = `<p>${esc(D.note)} Prototype “floor”, design round 1.</p><p>${esc(D.server.name)}, <span class="n">${esc(D.server.address)}</span>, public key <span class="n">${esc(D.server.key)}</span>, protocol <span class="n">${D.server.protocol}</span>. Not affiliated with the owner of Heroes of Might and Magic.</p>`;
buildPlates(true); buildHall(); if (typeof buildRooms === 'function') buildRooms();
addEventListener('hashchange', () => route(false));
let rz = 0; addEventListener('resize', () => { clearTimeout(rz); rz = setTimeout(() => { drawPlan(); resize(); drawHere(); }, 60); });
phone.addEventListener('change', () => { drawPlan(); buildTools(); });
if (window.ResizeObserver) new ResizeObserver(() => { const r = $('#world').getBoundingClientRect(); if (Math.abs(r.width - cam.W) > 1 || Math.abs(r.height - cam.H) > 1) resize(); }).observe($('#world'));
new IntersectionObserver(e => { visible = e[0].isIntersecting; if (visible) { dirty = true; wake(); } }).observe($('#world'));
route(true);
const faces = ['800 40px Archivo', 'expanded 800 40px Archivo', 'extra-condensed 600 13px Archivo', 'condensed 600 13px Archivo', '700 20px "JetBrains Mono"'];
Promise.all(faces.map(f => document.fonts.load(f))).then(() => { inkDirty = dirty = true; wake(); }); document.fonts.ready.then(() => { inkDirty = dirty = true; wake(); });
})();
