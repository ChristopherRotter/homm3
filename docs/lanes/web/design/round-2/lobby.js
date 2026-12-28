/* The lobby and the queue. Round 1's three praised parts in one light: floodlight's opening, floor's hall seen from above,
   liquid's table list. What joins them: the two beams fall on the floor and pick out one table.
   1 the tables, 2 the floor (WebGL, drawn when something changed), 3 its lettering, 4 what one touches, 5 the lobby, 6 the queue. */
{
const D = H.D, $ = H.$, $$ = H.$$, esc = H.esc, clamp = H.clamp, S3 = Math.sqrt(3), mix = (a, b, t) => a + (b - a) * t;
const phone = () => innerWidth < 760, roomy = () => innerWidth >= 1200;

/* ---- 1 the tables ---- */
const copy = T => T.map(t => ({ ...t, seats: t.seats.map(s => ({ ...s })) }));
const NIGHT = { quiet: copy(D.tables), busy: copy(D.busy) }, tables = () => NIGHT[H.night];
const star = NIGHT.quiet.find(t => t.id === 416); NIGHT.busy[NIGHT.busy.findIndex(t => t.kind === 'ranked' && t.state === 'running')] = star;      // the featured match is there on both nights
const next = NIGHT.quiet.find(t => t.state === 'starting');
const FORMATS = ['1v1', '2v2', '3v3', '2v2v2', 'Free for all'];
const free = t => t.kind === 'casual' && t.state === 'waiting' ? t.seats.filter(s => !s.taken).length : 0;
const mine = t => t.seats.some(s => s.you), open = t => free(t) > 0 && !mine(t);
const S = { mode: null, format: 'all', join: false, pick: 'open-field', more: {} };
const fits = t => (S.format === 'all' || t.format === S.format) && (!S.join || open(t));
const mode = () => floor.dead ? 'list' : S.mode || (phone() ? 'list' : 'hall');
const now = t => (/(round|day) \d+/.exec(t.where) || [t.state])[0];
const place = t => H.cap(t.where.replace(/, (round|day) \d+$/, '').replace(/ · (round|day) \d+$/, '').replace(/^siege · /, '').replace(' · ', ', '));
function status(t) {
  const n = free(t);
  if (t.state === 'waiting') return n ? [`${n} of ${t.seats.length} seats free`, t.minutes ? `for ${H.mins(t.minutes)}` : 'since just now'] : ['Full', 'about to begin'];
  if (t.state === 'starting') return t.countdown_s > 0 ? [`Starts in ${H.mmss(t.countdown_s)}`, 'names appear then'] : ['Starting', 'names in a moment'];
  if (t.state === 'paused') return ['Paused', `after ${H.mins(t.minutes)}`];
  return [`${H.cap(now(t))}, ${H.mins(t.minutes)}`, t.spectators ? H.num(t.spectators) + ' watching' : 'nobody watching'];
}

/* A table is a cluster of hexagons: the middle and one plate a seat. The formats fit the six neighbours by themselves; eight take a double middle. */
const DIR = { E: [S3, 0], NE: [S3 / 2, -1.5], NW: [-S3 / 2, -1.5], W: [-S3, 0], SW: [-S3 / 2, 1.5], SE: [S3 / 2, 1.5] };
const RING = { '1v1': ['W', 'E'], '2v2': ['W NW', 'E SE'], '3v3': ['NW W SW', 'NE E SE'], '2v2v2': ['W NW', 'NE E', 'SE SW'], 4: ['NW', 'NE', 'SE', 'SW'], 6: ['NW', 'NE', 'E', 'SE', 'SW', 'W'] };
const EIGHT = [[-S3, -1.5], [0, -1.5], [S3, -1.5], [S3 * 1.5, 0], [S3, 1.5], [0, 1.5], [-S3, 1.5], [-S3 * 1.5, 0]];
function cluster(t) {
  if (t.seats.length === 8) return [{ dx: -S3 / 2 + .03, dy: 0, half: -1 }, { dx: S3 / 2 - .03, dy: 0, half: 1 }, ...EIGHT.map(([x, y], seat) => { const n = Math.hypot(x, y); return { dx: x + x / n * .1, dy: y + y / n * .1, cx: x, cy: y, seat }; })];
  const ring = RING[t.format] || RING[t.seats.length], used = {};
  return [{ dx: 0, dy: 0 }, ...t.seats.map((s, seat) => {
    const team = ring[s.team].split(' '), [x, y] = DIR[team[used[s.team] = (used[s.team] ?? -1) + 1]], [sx, sy] = team.reduce((a, d) => [a[0] + DIR[d][0], a[1] + DIR[d][1]], [0, 0]), n = Math.hypot(sx, sy) || 1, push = team.length > 1 ? .17 : .1;
    return { dx: x + sx / n * push, dy: y + sy / n * push, cx: x, cy: y, seat };     // a team stands a finger's breadth apart from the next
  })];
}
/* Where the tables stand, in columns and rows of the hex field. Free seats are in front, near the visitor. A phone gets one long band to walk along. */
const SPOT = {
  stage: { 417: [1, 0], 412: [5, 1], 418: [9, 0], 407: [16, 1], 410: [12, 2], 409: [1, 3], 416: [9, 3], 413: [5, 5], 408: [5, 8], 414: [1, 7], 415: [9, 7], 411: [12, 6], 419: [12, 10] },
  broad: { 417: [1, 0], 412: [5, 1], 418: [9, 0], 407: [13, 1], 409: [1, 3], 416: [9, 3], 413: [5, 5], 411: [13, 6], 414: [1, 7], 408: [5, 8], 415: [9, 7], 410: [13, 10], 419: [5, 11] },
  band: { 416: [1, 0], 413: [1, 3], 408: [5, 5], 415: [5, 1], 414: [9, 1], 418: [9, 5], 411: [13, 1], 417: [13, 5], 407: [17, 1], 409: [17, 5], 412: [22, 1], 410: [22, 5], 419: [1, 6] },
};
/* The busy night stands in blocks by format: [format, column, row, tables a row, width, height of one]. */
const BLOCKS = {
  broad: [['1v1', 0, 0, 7, 4, 2], ['2v2v2', 0, 41, 7, 4, 4], ['Free for all', 30, 0, 5, 5, 4], ['3v3', 30, 35, 6, 4, 4], ['2v2', 57, 0, 5, 4, 4]],
  band: [['1v1', 0, 0, 17, 4, 2], ['2v2', 70, 0, 10, 4, 4], ['Free for all', 112, 0, 12, 5, 4], ['2v2v2', 174, 0, 3, 4, 4], ['3v3', 188, 0, 4, 4, 4]],
};
BLOCKS.stage = BLOCKS.broad;
const cellX = (c, r) => S3 * (c + (r & 1 ? 0 : .5)), cellOf = (x, y) => { const r = Math.round(y / 1.5); return [Math.round(x / S3 - (r & 1 ? 0 : .5)), r]; }, key = (c, r) => c * 4096 + r;

/* ---- 2 the floor ---- */
const TILT = 33 * Math.PI / 180, SIN = Math.sin(TILT), COS = Math.cos(TILT), LENS = 2600;
const cam = { x: 0, y: 0, z: 44, cx: 0, cy: 0, W: 0, H: 0 }, goal = { x: 0, y: 0, z: 44 }, aim = { x: 0, y: 0, r: 3 }, aimed = { x: 0, y: 0, r: 3 };
const floor = { dead: false, plates: [], zones: [], taken: new Set(), box: [0, 0, 1, 1], shape: '', idleKey: '', idle: new Float32Array(0), idleN: 0, hot: null, pin: null, fly: null, dirty: true, ink: true, day: 0, el: null };
const cv = document.createElement('canvas'), ck = document.createElement('canvas'), ink = ck.getContext('2d'); let gl = null; const P = {}, G = {};
cv.className = 'lo-gl'; ck.className = 'lo-ink'; cv.setAttribute('aria-hidden', 'true'); ck.setAttribute('aria-hidden', 'true');

const shapeNow = () => phone() ? 'band' : H.version('lobby') === 'b' && roomy() ? 'stage' : 'broad';
function lay() {
  const T = tables(), busy = H.night === 'busy', shape = floor.shape = shapeNow();
  floor.zones = []; floor.taken = new Set(); floor.plates = []; floor.idleKey = '';
  if (busy) {
    const order = t => open(t) || mine(t) ? 0 : t.state === 'starting' ? 1 : t === star ? 2 : 3;
    floor.zones = BLOCKS[shape].map(([f, c, r, cols, w, h]) => {
      const G = T.filter(t => t.format === f).sort((a, b) => order(a) - order(b) || b.id - a.id), rows = Math.ceil(G.length / cols);
      G.forEach((t, i) => { t.at = [c + 1 + i % cols * w, r + 4 + (h > 2 ? 1 : 0) + (rows - 1 - Math.floor(i / cols)) * h]; });
      return { f, n: G.length, open: G.filter(open).length, x: cellX(c, 1) - .8, y: 1.5 * (r + 2.3), w: cols * w * S3, bottom: 1.5 * (r + 4 + rows * h) };
    });
  } else T.forEach(t => { t.at = SPOT[shape][t.id] || [5, 5]; });
  const B = [1e9, 1e9, -1e9, -1e9];
  for (const t of T) {
    const [c, r] = t.at; t.x = cellX(c, r) + (t.seats.length === 8 ? S3 / 2 : 0); t.y = 1.5 * r;
    t.plates = cluster(t).map(p => { floor.taken.add(key(...cellOf(t.x + (p.cx ?? p.dx), t.y + (p.cy ?? p.dy)))); return { ...p, t, x: t.x + p.dx, y: t.y + p.dy, h: .2, lamp: 0, clear: 0, seed: (t.x * .27 + t.y * .37 + 90) % 1 }; });
    const xs = t.plates.map(p => p.x), ys = t.plates.map(p => p.y); t.box = [Math.min(...xs) - S3 / 2, Math.min(...ys) - 1, Math.max(...xs) + S3 / 2, Math.max(...ys) + 1];
    B[0] = Math.min(B[0], t.box[0]); B[1] = Math.min(B[1], t.box[1]); B[2] = Math.max(B[2], t.box[2]); B[3] = Math.max(B[3], t.box[3] + (busy ? 0 : 1.2)); floor.plates.push(...t.plates);
  }
  if (busy) B[1] = Math.min(...floor.zones.map(z => z.y)) - 2.6;
  floor.box = B; tune(); for (const p of floor.plates) { p.h = p.ht; p.lamp = p.lampT; p.clear = p.clearT; }
}
/* What every plate should be now; the loop walks there and stops. */
const TEAM = [[1, .30, .11], [.13, .72, .86], [.80, .62, .98]], YOU = [1, .66, .12];
function tune() {
  for (const p of floor.plates) {
    const t = p.t, on = fits(t), up = t === floor.hot || t === floor.pin, s = p.seat != null && t.seats[p.seat]; let h = .2, lamp = 0, clear = 0;
    if (s) { if (s.taken || s.you) { lamp = t.state === 'paused' ? .2 : 1; h = .3; } else { clear = 1; h = .14; } }
    p.ht = on ? h + (up ? .34 : 0) : -.36; p.lampT = on ? lamp : 0; p.clearT = on ? clear : 0; p.on = on; p.col = s?.you ? YOU : TEAM[t.teams.length === 2 ? t.seats[p.seat]?.team ?? 2 : 2];
  }
  const t = floor.pin || floor.hot || (fits(star) ? star : tables().find(fits)); if (t) { const w = t.box[2] - t.box[0], h = t.box[3] - t.box[1]; Object.assign(aimed, { x: t.x, y: t.y + .1, r: Math.max(Math.hypot(w, h) * .56, 62 / (goal.z || 44)) }); }
  floor.dirty = floor.ink = true; wake();
}
const project = (x, y, z, c = cam) => { const L = LENS / c.z, dx = x - c.x, dy = y - c.y, k = c.z * L / (L - dy * SIN - z * COS); return [cam.cx + dx * k, cam.cy + (dy * COS - z * SIN) * k, k]; };
const unproject = (sx, sy, z) => { const L = LENS / cam.z, u = (sx - cam.cx) / cam.z, v = (sy - cam.cy) / cam.z, y = (v * (L - z * COS) + L * z * SIN) / (L * COS + v * SIN), d = L - y * SIN - z * COS; return [cam.x + u * d / L, cam.y + y]; };
const level = () => cam.z >= 31 ? 2 : cam.z >= 19 ? 1 : 0;
/* The part of the canvas nothing floats over; the field is fitted into it. */
function safe() {
  const e = floor.el; if (!e) return [0, 0, cam.W, cam.H]; const o = e.getBoundingClientRect(), r = [14, phone() ? 30 : 66, cam.W - 14, cam.H - 40];
  if (H.version('lobby') === 'b' && !phone()) { const b = $('.lo-tools')?.getBoundingClientRect(), t = $('.lo-third')?.getBoundingClientRect(); if (b) r[1] = b.bottom - o.top + 14; r[3] = roomy() && t ? t.top - o.top - 12 : cam.H - 296; }
  return r;
}
function home() {
  const b = floor.box, [l, t, r, d] = safe(), w = b[2] - b[0], h = b[3] - b[1], busy = H.night === 'busy';
  if (floor.shape === 'band') { const z = clamp((d - t) / (h * COS * 1.02), busy ? 15 : 34, 46); return { x: b[0] + (cam.W / 2 - 12) / z, y: (b[1] + b[3]) / 2, z }; }
  const at = { x: (b[0] + b[2]) / 2, y: (b[1] + b[3]) / 2, z: (r - l) / w };             // the lens widens the front rows, so the field's corners are what is fitted
  for (let i = 0; i < 6; i++) {
    const c = [[0, 1], [2, 1], [0, 3], [2, 3]].map(([i, j]) => project(b[i], b[j], 0, at)), x0 = Math.min(...c.map(p => p[0])), x1 = Math.max(...c.map(p => p[0])), y0 = Math.min(...c.map(p => p[1])), y1 = Math.max(...c.map(p => p[1])), k = Math.min((r - l) / (x1 - x0), (d - t) / (y1 - y0));
    at.x += ((x0 + x1) / 2 - (l + r) / 2) / at.z; at.y += ((y0 + y1) / 2 - (t + d) / 2 + (d - t - (y1 - y0) * k) * .16) / at.z / COS; at.z = clamp(at.z * k, busy ? 6.8 : 31, 58);
  }
  if (at.z > (r - l) / w * 1.001) at.x = b[0] + (r - l) / 2 / at.z; return at;
}
const steps = () => { const z = home().z; return H.night === 'busy' ? [z, 21, 32, 44, 60] : [z, z * 1.3, z * 1.7]; };
function goTo(g, ms = 700, free) {      // free: the target is known to be good, the field's edges do not matter
  const b = floor.box, w = cam.W / 2 / g.z, h = cam.H / 2 / g.z / COS, hm = home(), m = H.night === 'busy' ? 5 : 1.4, lim = (v, a, c, mid, full) => full ? mid : clamp(v, a, c);
  goal.z = g.z; goal.x = lim(g.x, b[0] + w - m, b[2] - w + m, hm.x, b[2] - b[0] + 2 * m < 2 * w); goal.y = lim(g.y, b[1] + h * .8, b[3] - h * .72, hm.y, b[3] - b[1] < 1.5 * h);
  if (b[0] + w - m > b[2] - w + m) goal.x = hm.x; if (b[1] + h * .8 > b[3] - h * .72) goal.y = hm.y; if (Math.abs(g.z - hm.z) < .01 && floor.shape !== 'band') { goal.x = hm.x; goal.y = hm.y; }
  if (free) Object.assign(goal, g); if (H.still.matches || !ms) { Object.assign(cam, goal); floor.fly = null; } else floor.fly = { t0: performance.now(), ms, a: { x: cam.x, y: cam.y, z: cam.z } };
  floor.dirty = floor.ink = true; tune(); drawZoom();
}
function zoom(d, at) {
  const s = steps(), z = d > 0 ? s.find(s => s > goal.z * 1.04) : [...s].reverse().find(s => s < goal.z * .96); if (!z) return;
  let { x, y } = goal; const t = floor.pin || star; if (d > 0) { const k = 1 - goal.z / z; if (at) { x = mix(x, at[0], k); y = mix(y, at[1], k); } else if (t && z === s[1]) ({ x, y } = t); }
  goTo({ x, y, z }, 420);
}
function zoneView(z) {
  const [l, t, d] = [0, 1, 3].map(i => safe()[i]), q = floor.shape === 'stage' && $('.lo-q')?.getBoundingClientRect(), r = q ? q.left - floor.el.getBoundingClientRect().left - 16 : cam.W - 14, k = clamp(Math.min((r - l) / (z.w + 3), (d - t) / ((z.bottom - z.y + 4) * COS)), steps()[0], 34);
  return { x: z.w > cam.W / k ? z.x + (cam.W / 2 - 12) / k : z.x + z.w / 2 + (cam.W / 2 - (l + r) / 2) / k, y: (z.y + z.bottom) / 2 - .8 - ((t + d) / 2 - cam.cy) / k, z: k };
}

const LIB = `
float hash(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float noise(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y);}
uniform vec4 uPA,uPB;uniform float uPR;uniform float uDay;
const vec3 WA=vec3(1.,.30,.11),CO=vec3(.17,.70,.84);
// a lamp's pool on the floor: begins at the table it points at and runs on, away from the lamp
float pool(vec2 w,vec4 P){vec2 v=w-P.xy;float a=dot(v,P.zw)-uPR*.62,b=dot(v,vec2(-P.w,P.z)),q=length(vec2(a/(uPR*1.95),b/(uPR*1.12)));return smoothstep(1.,.42,q)*(1.12-.45*q);}
vec3 finish(vec3 c,vec2 px){c=c/(1.+max(max(c.r,c.g),c.b)*.12);c=pow(max(c,0.),vec3(1./2.2));return c+(hash(px*.71)-.5)/150.;}`;
const PROJ = `#version 300 es
precision highp float;uniform vec4 uCam,uScr;uniform vec2 uTilt;
vec4 proj(vec3 w){float L=uCam.w;vec2 d=w.xy-uCam.xy;float dep=L-(d.y*uTilt.x+w.z*uTilt.y);vec2 s=vec2(d.x,d.y*uTilt.y-w.z*uTilt.x)*uCam.z*L,n=(uScr.zw*dep+s)/uScr.xy*2.-dep;return vec4(n.x,-n.y,((dep-L*.4)/(L*1.3)*2.-1.)*dep,dep);}`;
const HEX_V = PROJ + `
layout(location=0) in vec3 aP;layout(location=1) in vec3 aN;layout(location=2) in float aF;layout(location=3) in vec4 iA;layout(location=4) in vec4 iB;layout(location=5) in vec4 iC;
out vec3 vW,vN;out vec2 vL;flat out float vF;flat out vec4 vB,vC;flat out vec2 vR;
void main(){float r=iA.w,b=.058*r,rad=aP.z<.5?0.:aP.z<1.5?r-b:r,z=aP.z<1.5?iA.z:aP.z<2.5?iA.z-b*.8:min(iA.z-.30,-.07);
  vW=vec3(iA.xy+aP.xy*rad,z);vL=aP.xy*rad;vN=aN;vF=aF;vB=iB;vC=iC;vR=vec2(r,iA.z);gl_Position=proj(vW);}`;
const HEX_F = `#version 300 es
precision highp float;in vec3 vW,vN;in vec2 vL;flat in float vF;flat in vec4 vB,vC;flat in vec2 vR;uniform sampler2D uLM,uSM;uniform vec4 uBox,uCam;out vec4 o;` + LIB + `
float edge(vec2 p,float r){p=abs(p);return r*.8660254-max(p.x,p.x*.5+p.y*.8660254);}
// the dashed rim of a free seat: a band inside the edge, broken along each side
float dashes(vec2 p,float e){float s=floor(atan(p.y,p.x)/1.0471976+1.)*1.0471976-.5235988;float t=dot(p,vec2(-sin(s),cos(s)));return smoothstep(.030,.045,e)*smoothstep(.105,.085,e)*smoothstep(.30,.36,abs(fract(t*4.4+.5)-.5)+.10);}
void main(){
  float lamp=smoothstep(0.,.95,vB.x),clear=vB.y,seed=vB.z,tab=vB.w,field=vC.a,e=edge(vL,vR.x),near=smoothstep(12.,38.,uCam.z);vec3 lc=vC.rgb;
  vec2 uv=(vW.xy-uBox.xy)/(uBox.zw-uBox.xy);
  float fine=mix(.5,noise(vW.xy*46.)*.6+noise(vW.xy*110.)*.4,near),cloud=noise(vW.xy*1.7+seed*9.),gl=smoothstep(.34,.0,abs(fract((vW.x*.10+vW.y*.17+seed*.16)*.5)-.5));
  float A=pool(vW.xy,uPA),B=pool(vW.xy,uPB);vec3 sp=texture(uLM,uv).rgb,c;
  float la=max(dot(vN.xy,-uPA.zw),0.),lb=max(dot(vN.xy,-uPB.zw),0.),wa=.045*(1.-uv.x),wb=.045*uv.x;
  float dash=dashes(vL,e)*clear;
  if(uDay<.5){
    vec3 body=mix(vec3(.0058,.0020,.0064),vec3(.0112,.0042,.0118),cloud)+vec3(.0070,.0028,.0066)*gl;body*=mix(.45,1.,field);
    vec3 L=WA*(A+wa*.5)+CO*(B+wb*.5)+vec3(1.,.93,.86)*A*B*.55,rim=vec3(.42,.29,.44);
    if(vF<.5){
      c=body*(.84+.32*fine)+vec3(.030,.013,.033)*tab*(1.-clear)*(.7+.5*cloud+.6*gl)+L*(.15+.11*fine)*(1.-.62*tab)+sp*(.10+.08*fine)*(1.-.7*tab);
      vec2 q=vL+vec2(0.,.34);vec3 lit=mix(vec3(.80,.60,.38),vec3(1.,.93,.80),exp(-dot(q,q)*1.05))*(.95+.07*fine);
      lit=mix(lit*1.13,lc*1.25,smoothstep(.13,.0,e)*.5);c=mix(c,lit,lamp);
      vec3 cl=vec3(.0060,.0024,.0070)+L*.07+sp*.10+rim*(smoothstep(.36,.0,e)*.05+.05*gl*(1.-e));c=mix(c,cl,clear);c+=vec3(.62,.44,.64)*dash;
    }else if(vF<1.5){
      c=body*1.3+WA*la*(A*1.1+wa*.55)+CO*lb*(B*1.1+wb*.55)+rim*(.016+.11*tab+.22*clear)*(.25+la+lb)*mix(.5,1.,field);
      c=mix(c,mix(vec3(1.,.95,.88),lc*1.3,.45),lamp);
    }else{
      float lo=min(vR.y-.30,-.07),t=clamp((vW.z-lo)/(vR.y-lo),0.,1.),side=vN.x>0.?.86:1.;
      c=body*.5+L*.05*side+sp*(.10+.2*t)*side+rim*(.03+.07*t)*(tab+clear)*side;c+=mix(lc*.55,mix(lc,vec3(1.,.9,.8),.25)*1.15,t)*lamp*side;
    }
    c*=mix(.72,1.,smoothstep(-.05,.45,uv.y));
  }else{
    vec3 sh=clamp(texture(uSM,uv).rgb,0.,1.),stone=mix(vec3(.90,.805,.72),vec3(.97,.895,.815),cloud)*(.985+.03*fine)+.02*gl;stone=mix(vec3(.90,.82,.745),stone,.4+.6*field);
    vec3 tint=mix(vec3(1.),vec3(1.,.56,.38),clamp(A*.92+wa,0.,1.))*mix(vec3(1.),vec3(.36,.76,.82),clamp(B*.92+wb,0.,1.));tint=mix(tint,vec3(1.,.90,.88),clamp(A*B*1.6,0.,.8));
    vec3 spill=exp(-(vec3(max(sp.r,max(sp.g,sp.b)))-sp)*.42);
    if(vF<.5){
      c=stone*tint*spill*(1.-sh*.45);c=mix(c,vec3(.70,.55,.60)*(.96+.14*gl+.05*fine)*mix(vec3(1.),tint,.4),tab*(1.-clear)*(1.-lamp)*.8);
      vec2 q=vL+vec2(0.,.34);vec3 lit=mix(vec3(1.,.72,.44),vec3(1.,.985,.93),exp(-dot(q,q)*.95));lit=mix(lit,lc,smoothstep(.12,.0,e)*.42);c=mix(c,lit,lamp);
      vec3 cl=vec3(.77,.66,.64)*mix(vec3(1.),tint,.5)*(.94+.10*smoothstep(.0,.4,e));c=mix(c,cl,clear);c=mix(c,vec3(.24,.13,.21),dash*.85);
    }else if(vF<1.5){
      float sun=.5+.5*dot(normalize(vN),normalize(vec3(-.35,-.75,.55)));c=stone*tint*(.90+.17*sun);c=mix(c,vec3(.93,.84,.84)*(.62+.5*sun),max(clear,tab*.8));c=mix(c,mix(vec3(1.,.96,.88),lc,.5)*(.72+.45*sun),lamp);
    }else{
      float lo=min(vR.y-.30,-.07),t=clamp((vW.z-lo)/(vR.y-lo),0.,1.),side=vN.x>0.?.8:1.;c=stone*.80;c=mix(c,vec3(.26,.12,.24)*(.8+.7*t),max(clear,tab));c=mix(c,mix(lc*.62,lc,t),lamp);c*=side;
    }
  }
  o=vec4(finish(c,gl_FragCoord.xy),1.);}`;
const GROUND_V = PROJ + `layout(location=0) in vec2 aQ;uniform vec4 uBox;out vec2 vW;void main(){vW=mix(uBox.xy,uBox.zw,aQ);gl_Position=proj(vec3(vW,-.5));}`;
const GROUND_F = `#version 300 es
precision highp float;in vec2 vW;uniform sampler2D uLM,uSM;uniform vec4 uBox;out vec4 o;` + LIB + `
void main(){vec2 uv=(vW-uBox.xy)/(uBox.zw-uBox.xy);vec3 sp=texture(uLM,uv).rgb;float A=pool(vW,uPA),B=pool(vW,uPB);
  vec3 c=uDay<.5?vec3(.0036,.0012,.0040)+sp*.42+(WA*A+CO*B)*.10:vec3(.70,.57,.53)*(1.-clamp(texture(uSM,uv).r,0.,1.)*.45)*exp(-(vec3(max(sp.r,max(sp.g,sp.b)))-sp)*.5);o=vec4(finish(c,gl_FragCoord.xy),1.);}`;
/* Every lit plate spills its team's colour over the floor (additive), and throws a shadow by day (maximum). */
const GLOW_V = `#version 300 es
precision highp float;layout(location=0) in vec2 aQ;layout(location=3) in vec4 iA;layout(location=4) in vec4 iB;layout(location=5) in vec4 iC;uniform vec4 uBox;uniform float uDay;out vec2 vQ;flat out vec4 vB,vC;
void main(){vQ=(aQ*2.-1.)*(uDay>.5?1.5:3.3);vB=iB;vC=iC;vec2 w=iA.xy+vQ+(uDay>.5?vec2(.10,.46)*(iA.z+.5):vec2(0.)),u=(w-uBox.xy)/(uBox.zw-uBox.xy)*2.-1.;gl_Position=vec4(u,0.,1.);}`;
const GLOW_F = `#version 300 es
precision highp float;in vec2 vQ;flat in vec4 vB,vC;uniform float uDay;out vec4 o;
void main(){if(uDay>.5){vec2 p=abs(vQ);float e=.8660254*.94-max(p.x,p.x*.5+p.y*.8660254);o=vec4(vec3(smoothstep(-.16,.12,e)*vB.w*.8),1.);}
  else{float r=dot(vQ,vQ);o=vec4(vC.rgb*smoothstep(.3,1.,vB.x)*(exp(-r*1.1)*.75+exp(-r*.42)*.22)*smoothstep(3.3,2.,length(vQ)),1.);}}`;
/* The beams in the air above the floor: the hall's own light (core.js), ending where it lands. */
const AIR_F = `#version 300 es
precision highp float;uniform vec2 uR,uTA,uTB,uLP;uniform vec2 uHA;out vec4 o;` + LIB + `
vec3 beam(vec2 p,vec2 L,vec2 T,float ha,float seed){vec2 a=T-L;float len=length(a);a/=len;vec2 v=p-L;float d=length(v),t=atan(a.x*v.y-a.y*v.x,dot(a,v))/ha;
  float shaft=.82+.36*noise(vec2(t*5.+seed,seed))*(1.-abs(t)*.4),haze=.6+.6*noise(p*vec2(1.7,2.6)+seed);
  return vec3(smoothstep(1.12,.55,abs(t))*(.40+.75*exp(-t*t*2.2))*shaft*haze/(1.+d*d*.7)*(1.-smoothstep(.62,1.05,d/len)),t,0.);}
void main(){vec2 p=vec2(gl_FragCoord.x,uR.y-gl_FragCoord.y)/uR.y;float asp=uR.x/uR.y;vec3 A=beam(p,vec2(asp*uLP.x,uLP.y),uTA,uHA.x,1.7),B=beam(p,vec2(asp*(1.-uLP.x),uLP.y),uTB,uHA.y,9.2);
  if(uDay<.5){vec3 w=mix(vec3(1.,.62,.24),vec3(1.,.27,.13),smoothstep(-.7,.8,A.y)),c=mix(vec3(.06,.55,.58),vec3(.7,.93,1.),smoothstep(-.8,.6,B.y));vec3 L=w*A.x*1.05+c*B.x*.85;o=vec4((1.-exp(-L))*.80+(hash(p*997.)-.5)/200.,1.);}
  else{vec3 w=mix(vec3(1.,.80,.56),vec3(1.,.64,.52),smoothstep(-.7,.8,A.y)),c=mix(vec3(.55,.82,.83),vec3(.72,.91,.95),smoothstep(-.8,.6,B.y));o=vec4(mix(vec3(1.),w,clamp(A.x*1.1,0.,.9))*mix(vec3(1.),c,clamp(B.x*1.1,0.,.9)),1.);}}`;

function build() {
  gl = cv.getContext('webgl2', { antialias: true, alpha: false, powerPreference: 'low-power' }); if (!gl) throw new Error('no WebGL 2');
  const mk = (name, vs, fs) => { const p = gl.createProgram(); for (const [k, s] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]]) { const x = gl.createShader(k); gl.shaderSource(x, s); gl.compileShader(x); if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) throw new Error(name + ': ' + gl.getShaderInfoLog(x)); gl.attachShader(p, x); }
    gl.linkProgram(p); if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(name + ': ' + gl.getProgramInfoLog(p)); const u = {}; for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) { const n = gl.getActiveUniform(p, i).name; u[n] = gl.getUniformLocation(p, n); } P[name] = { p, u }; };
  mk('hex', HEX_V, HEX_F); mk('ground', GROUND_V, GROUND_F); mk('glow', GLOW_V, GLOW_F); mk('air', '#version 300 es\nvoid main(){vec2 p=vec2(gl_VertexID%2*4-1,gl_VertexID/2*4-1);gl_Position=vec4(p,0,1);}', AIR_F);
  const v = [], pt = (a, k) => [Math.cos(a), Math.sin(a), k], tri = (p, n, f) => p.forEach(q => v.push(...q, ...n, f));       // one plate: its face, its bevel, its sides
  for (let i = 0; i < 6; i++) { const a = (i * 60 - 90) * Math.PI / 180, b = a + Math.PI / 3, m = (a + b) / 2, x = Math.cos(m), y = Math.sin(m);
    tri([[0, 0, 0], pt(a, 1), pt(b, 1)], [0, 0, 1], 0); tri([pt(a, 1), pt(a, 2), pt(b, 2), pt(a, 1), pt(b, 2), pt(b, 1)], [x * .75, y * .75, .66], 1); tri([pt(a, 2), pt(a, 3), pt(b, 3), pt(a, 2), pt(b, 3), pt(b, 2)], [x, y, 0], 2); }
  G.n = v.length / 7; G.inst = gl.createBuffer(); G.hex = gl.createVertexArray(); G.quad = gl.createVertexArray();
  const inst = () => { gl.bindBuffer(gl.ARRAY_BUFFER, G.inst); for (let i = 3; i < 6; i++) { gl.enableVertexAttribArray(i); gl.vertexAttribDivisor(i, 1); } G.at(0); };
  G.at = o => { for (let i = 0; i < 3; i++) gl.vertexAttribPointer(3 + i, 4, gl.FLOAT, false, 48, o * 48 + i * 16); };
  gl.bindVertexArray(G.hex); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(v), gl.STATIC_DRAW); [[0, 3, 0], [1, 3, 12], [2, 1, 24]].forEach(([l, n, o]) => { gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, n, gl.FLOAT, false, 28, o); }); inst();
  gl.bindVertexArray(G.quad); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 8, 0); inst(); gl.bindVertexArray(null);
  const half = gl.getExtension('EXT_color_buffer_float') || gl.getExtension('EXT_color_buffer_half_float');
  const target = () => { const t = gl.createTexture(), f = gl.createFramebuffer(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, half ? gl.RGBA16F : gl.RGBA8, 1024, 640, 0, gl.RGBA, half ? gl.HALF_FLOAT : gl.UNSIGNED_BYTE, null);
    for (const [k, q] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, q);
    gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0); return { t, f }; };
  G.lm = target(); G.sm = target(); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
}
try { build(); } catch (e) { floor.dead = true; console.warn('The hall is shown as a list:', e.message); }
cv.addEventListener('webglcontextlost', e => { e.preventDefault(); floor.dead = true; if (floor.el) H.render(); });

function viewBox() { const p = [unproject(0, 0, -.5), unproject(cam.W, 0, -.5), unproject(0, cam.H, .9), unproject(cam.W, cam.H, .9)]; return [Math.min(p[0][0], p[2][0]) - 2, p[0][1] - 2, Math.max(p[1][0], p[3][0]) + 2, p[2][1] + 2.5]; }
/* The empty plates of the field in view, laid again only when the view has moved by a cell. */
function idle(b) {
  const r0 = Math.floor(b[1] / 1.5), r1 = Math.ceil(b[3] / 1.5), c0 = Math.floor(b[0] / S3) - 1, c1 = Math.ceil(b[2] / S3), k = [r0, r1, c0, c1].join(); if (k === floor.idleKey) return; floor.idleKey = k;
  const f = floor.box, out = new Float32Array((r1 - r0 + 1) * (c1 - c0 + 1) * 12), rnd = (c, r) => { const s = Math.sin(c * 127.1 + r * 311.7) * 43758.5453; return s - Math.floor(s); }; let n = 0;
  for (let r = r0; r <= r1; r++) for (let c = c0; c <= c1; c++) { if (floor.taken.has(key(c, r))) continue; const x = cellX(c, r), y = 1.5 * r, d = Math.hypot(Math.max(f[0] - x, 0, x - f[2]), Math.max(f[1] - y, 0, y - f[3])), s = rnd(c, r);
    out.set([x, y, (s - .5) * .04 - (d > 1.4 ? .08 : 0), .955, 0, 0, s, 0, 0, 0, 0, d > 1.4 ? .3 : 1], n * 12); n++; }
  floor.idle = out; floor.idleN = n;
}
let inst = new Float32Array(0);
function drawGL() {
  const dpr = cv.width / cam.W, b = viewBox(), day = H.dark ? 0 : 1; idle(b); let n = floor.idleN; const total = n + floor.plates.length; if (inst.length < total * 12) inst = new Float32Array(total * 12 + 2400);
  inst.set(floor.idle.subarray(0, n * 12), 0); const low = floor.plates.filter(p => !p.on && p.h < 0), high = floor.plates.filter(p => p.on || p.h >= 0), under = floor.idleN + low.length;      // a table the filter hides sinks into the bare floor
  for (const p of [...low, ...high]) { inst.set([p.x, p.y, p.h, .93, p.lamp, p.clear, p.seed, clamp((p.h + .28) / .34, 0, 1), p.col[0], p.col[1], p.col[2], 1], n * 12); n++; }
  gl.bindBuffer(gl.ARRAY_BUFFER, G.inst); gl.bufferData(gl.ARRAY_BUFFER, inst.subarray(0, n * 12), gl.DYNAMIC_DRAW);
  gl.bindVertexArray(G.quad); gl.bindBuffer(gl.ARRAY_BUFFER, G.inst); G.at(floor.idleN); gl.useProgram(P.glow.p); gl.uniform4f(P.glow.u.uBox, ...b); gl.viewport(0, 0, 1024, 640); gl.disable(gl.DEPTH_TEST); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE);
  for (const [t, d] of [[G.lm, 0], [G.sm, 1]]) { if (d && !day) continue; gl.bindFramebuffer(gl.FRAMEBUFFER, t.f); gl.clearColor(0, 0, 0, 1); gl.clear(gl.COLOR_BUFFER_BIT); gl.blendEquation(d ? gl.MAX : gl.FUNC_ADD); gl.uniform1f(P.glow.u.uDay, d); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, floor.plates.length); }
  gl.blendEquation(gl.FUNC_ADD); gl.disable(gl.BLEND); gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, cv.width, cv.height); gl.enable(gl.DEPTH_TEST); gl.clearColor(0, 0, 0, 1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
  gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, G.lm.t); gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, G.sm.t);
  // the lamps hang above the two upper corners; seen from below the opening they hang higher
  const up = H.version('lobby') === 'b' ? -.03 : -.22, lx = phone() ? -.04 : .045, away = s => { const [x, y] = unproject(cam.W * s, cam.H * (up - .25), 0), dx = aim.x - x, dy = Math.max(aim.y - y, 2), l = Math.hypot(dx, dy); return [dx / l, dy / l]; }, da = away(lx), db = away(1 - lx);
  const light = u => { gl.uniform4f(u.uPA, aim.x, aim.y, ...da); gl.uniform4f(u.uPB, aim.x, aim.y, ...db); gl.uniform1f(u.uPR, aim.r); gl.uniform1f(u.uDay, day); };
  const use = q => { gl.useProgram(q.p); const u = q.u; gl.uniform4f(u.uCam, cam.x, cam.y, cam.z * dpr, LENS / cam.z); gl.uniform4f(u.uScr, cv.width, cv.height, cam.cx * dpr, cam.cy * dpr); gl.uniform2f(u.uTilt, SIN, COS); gl.uniform1i(u.uLM, 0); gl.uniform1i(u.uSM, 1); gl.uniform4f(u.uBox, ...b); light(u); };
  const hexes = (from, m) => { gl.bindVertexArray(G.hex); gl.bindBuffer(gl.ARRAY_BUFFER, G.inst); G.at(from); use(P.hex); gl.drawArraysInstanced(gl.TRIANGLES, 0, G.n, m); };
  use(P.ground); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); hexes(0, under);
  // the beams stand between the bare floor and the tables: what is written on a table is never washed out
  gl.disable(gl.DEPTH_TEST); gl.enable(gl.BLEND); if (day) gl.blendFunc(gl.DST_COLOR, gl.ZERO); else gl.blendFunc(gl.ONE, gl.ONE); gl.useProgram(P.air.p); const u = P.air.u, asp = cam.W / cam.H;
  const T = d => { const [x, y] = project(aim.x + d[0] * aim.r * .5, aim.y + d[1] * aim.r * .5, 0); return [x / cam.H, y / cam.H]; }, ta = T(da), tb = T(db), ha = (t, x) => Math.atan(aim.r * cam.z * .86 / cam.H / Math.hypot(t[0] - x * asp, t[1] - up)); light(u);
  gl.uniform2f(u.uR, cv.width, cv.height); gl.uniform2f(u.uTA, ...ta); gl.uniform2f(u.uTB, ...tb); gl.uniform2f(u.uLP, lx, up); gl.uniform2f(u.uHA, ha(ta, lx), ha(tb, 1 - lx)); gl.drawArrays(gl.TRIANGLES, 0, 3); gl.disable(gl.BLEND);
  gl.enable(gl.DEPTH_TEST); hexes(under, high.length); gl.bindVertexArray(null);
}

/* ---- 3 the lettering, set on the glass in a 2D canvas above it ---- */
const F = { wide: (w, s) => `expanded ${w} ${s}px Archivo`, norm: (w, s) => `${w} ${s}px Archivo`, semi: (w, s) => `condensed ${w} ${s}px Archivo`, cond: (w, s) => `extra-condensed ${w} ${s}px Archivo`, mono: (w, s) => `${w} ${s}px "JetBrains Mono"` };
const glyph = bot => { const on = new Path2D(), off = new Path2D(); for (const m of H.mark(bot).matchAll(/<path( class="ms")? d="([^"]+)"/g)) (m[1] ? off : on).addPath(new Path2D(m[2])); if (!bot) { on.moveTo(40.5, 18); on.arc(28, 18, 12.5, 0, 7); } return { on, off }; };
const MARK = [glyph(false), glyph(true)], isBot = n => !!n && (H.who(n)?.bot || /^ckpt|^random$/.test(n));
function flat(x, y, z, fn, lean = .3) {                          // fn draws in pixels around 0, 0 as if painted on the plane, but not foreshortened as much: it has to be read
  const [sx, sy, k] = project(x, y, z), a = project(x, y + .5, z); if (sx < -260 || sx > cam.W + 260 || sy < -60 || sy > cam.H + 60) return; const dpr = ck.width / cam.W, v = mix((a[1] - sy) / .5 / k, 1, .5);
  ink.setTransform(dpr, 0, (a[0] - sx) / .5 / k * dpr * lean, v * dpr, sx * dpr, sy * dpr); fn(k / cam.z);
}
const text = (s, x, y, font, fill, align = 'center', max) => { ink.font = font; ink.fillStyle = fill; ink.textAlign = align; ink.fillText(s, x, y, max); };
function icon(bot, y, size, c, c2) { const m = MARK[+bot]; ink.save(); ink.translate(0, y - size / 2); ink.scale(size / 60, size / 60); ink.translate(-27, 0); ink.fillStyle = c; ink.fill(m.on); if (bot) { ink.fillStyle = c2; ink.fill(m.off); } ink.restore(); }
function plus(y, s, c) { ink.fillStyle = c; ink.fillRect(-s * .5, y - s * .07, s, s * .14); ink.fillRect(-s * .07, y - s * .5, s * .14, s); }
function wrap(s, font, max) { ink.font = font; const w = t => ink.measureText(t).width; if (w(s) <= max) return [s]; let best = null; for (const m of s.matchAll(/[\s\-_]/g)) { const a = s.slice(0, m.index + 1).trim(), b = s.slice(m.index + 1), k = Math.max(w(a), w(b)); if (!best || k < best.k) best = { k, l: [a, b] }; } return best ? best.l : [s]; }
function shade(on) { ink.shadowColor = on ? H.dark ? 'rgba(14,5,14,.95)' : 'rgba(246,236,228,.95)' : 'transparent'; ink.shadowBlur = on ? 7 * ck.width / cam.W : 0; }
function letters() {
  ink.setTransform(1, 0, 0, 1, 0, 0); ink.clearRect(0, 0, ck.width, ck.height); ink.textBaseline = 'alphabetic';
  const T1 = H.dark ? '#fdf5f1' : '#2b1027', T2 = H.dark ? '#e3d5dd' : '#4c3045', ON = '#2a1210', PL = '#fff3df', lv = level(), z = cam.z, u = clamp(z / 46, .72, 1.5);
  for (const b of floor.zones) {
    const dim = S.format !== 'all' && S.format !== b.f; ink.globalAlpha = dim ? .3 : 1; shade(true);
    flat(b.x, b.y, 0, k => { const s = clamp(3 * z, 23, 64) * k, f = clamp(z * 1.05, 14, 22); text(b.f, 0, 0, F.wide(800, s), T1, 'left'); const w = ink.measureText(b.f).width + s * .4; text(H.plural(b.n, 'table'), w, -f * 1.12, F.semi(600, f), T2, 'left'); text(b.open ? `${b.open} with a free seat` : 'no free seat', w, 0, F.semi(600, f), T2, 'left'); }, .5);
    ink.globalAlpha = 1; shade(false);
  }
  for (const t of tables()) {
    if (!t.plates[0].on || t.plates[0].h < -.1) continue; const n = free(t), hot = t === floor.hot || t === floor.pin;
    for (const p of t.plates) {
      const s = p.seat != null && t.seats[p.seat];
      if (s) {
        if (!lv) continue; const c = p.lamp > .5 ? ON : T1;
        flat(p.x, p.y, p.h, k => { const q = u * k, f = Math.max(13.4 * q, 12); ink.globalAlpha = p.lamp > .5 || !s.taken ? 1 : .85;
          if (lv === 1) { if (s.taken || s.you) icon(isBot(s.name), 0, z * .72, c, PL); else plus(0, z * .6, c); }
          else if (!s.taken && !s.you) { plus(-9 * q, 17 * q, c); text('Free', 0, 17 * q, F.semi(600, f + .5), c); }
          else { const l = wrap(s.you ? 'You' : s.name || 'Player', F.cond(650, f + .8), z * 1.62), y = l.length > 1 ? -17 : -12; icon(isBot(s.name), y * q, 23 * q, c, p.lamp > .5 ? PL : '#3a1f3b'); l.forEach((x, i) => text(x, 0, (l.length > 1 ? 9 : 17) * q + i * f * 1.02, F.cond(650, f + .8), c)); }
          ink.globalAlpha = 1; });
        continue;
      }
      if (p.half === 1 && lv < 2) continue;
      flat(p.half && lv < 2 ? t.x : p.x, p.y, p.h, k => {
        const q = u * k, ffa = t.format === 'Free for all', st = t.state === 'waiting' ? n ? `${n} free` : 'full' : t.state === 'starting' ? 'starting' : now(t);
        if (!lv) { if (n) text(n, 0, Math.max(z * .4, 4.6), F.norm(750, Math.max(z * 1.12, 13)), T1); return; }
        if (lv === 1) { const f = z / 24; text(ffa ? 'FFA' : t.format, 0, -1 * f, F.cond(700, 14 * f), T1); text(st === 'starting' ? 'soon' : st.replace('round ', 'r. '), 0, 12 * f, F.cond(600, 12 * f), T2); return; }
        const id = y => text('table ' + t.id, 0, y * q, F.cond(550, Math.max(12.5 * q, 11.5)), T2);
        if (p.half === -1) { text('Free', 0, -3 * q, F.semi(700, 18 * q), T1); text('for all', 0, 16 * q, F.semi(700, 18 * q), T1); return; }
        if (p.half === 1) { text(st, 0, 0, F.semi(700, 18 * q), T1); id(18); return; }
        if (ffa) { text(st, 0, -13 * q, F.semi(750, 19 * q), T1); text('Free for all', 0, 5 * q, F.cond(650, Math.max(14.5 * q, 12)), T1); id(23); return; }
        text(t.format, 0, -11 * q, F.semi(750, (t.format.length > 4 ? 19 : 23) * q), T1);
        if (t.state === 'starting' && t.countdown_s > 0) { text('starts in', 0, 5 * q, F.cond(600, Math.max(13 * q, 12)), T2); text(H.mmss(t.countdown_s), 0, 25 * q, F.mono(700, 18 * q), T1); return; }
        text(st, 0, 8 * q, F.semi(650, Math.max(15 * q, 12)), T1); id(25);
      });
    }
    if (hot && lv < 2) for (const p of t.plates) { const d = ck.width / cam.W; ink.setTransform(d, 0, 0, d, 0, 0); ink.beginPath(); for (let i = 0; i < 6; i++) { const a = (i * 60 - 90) * Math.PI / 180, q = project(p.x + Math.cos(a) * .93, p.y + Math.sin(a) * .93, p.h); ink[i ? 'lineTo' : 'moveTo'](q[0], q[1]); } ink.closePath(); ink.lineWidth = 2; ink.strokeStyle = T1; ink.stroke(); }
    if (lv === 2) flat(t.x, t.box[3] + .42, 0, k => { const f = Math.max(16 * u * k, 13.5), mx = z * (t.seats.length > 2 ? 5.6 : 6.4); shade(true); for (let i = 0; i < 2; i++) { text(t.name, 0, 0, F.semi(650, f), T1, 'center', mx); if (H.night === 'quiet') text(place(t), 0, f * 1.06, F.cond(500, f * .9), T2, 'center', mx); } shade(false); }, .2);
  }
}

/* ---- the loop: runs while something is on its way, then stops ---- */
let raf = 0, last = 0; const seen = { on: true };
function wake() { if (!raf && floor.el) raf = requestAnimationFrame(frame); }
function frame(ms) {
  raf = 0; if (!floor.el || !seen.on || floor.dead) return; const dt = Math.min(.1, (ms - last) / 1000 || .016), still = H.still.matches, k = still ? 1 : 1 - Math.exp(-dt * 8), kb = still ? 1 : 1 - Math.exp(-dt * 6); last = ms; let go = false;
  if (floor.fly) { const f = floor.fly, t = clamp((ms - f.t0) / f.ms, 0, 1), e = t < .5 ? 4 * t * t * t : 1 - (2 - 2 * t) ** 3 / 2; cam.x = mix(f.a.x, goal.x, e); cam.y = mix(f.a.y, goal.y, e); cam.z = Math.exp(mix(Math.log(f.a.z), Math.log(goal.z), e)); go = floor.ink = true; if (t >= 1) floor.fly = null; }
  for (const i of ['x', 'y', 'r']) { const d = aimed[i] - aim[i]; if (Math.abs(d) > .012) { aim[i] += d * kb; go = true; } else if (d) { aim[i] = aimed[i]; go = true; } }
  for (const p of floor.plates) { const d = Math.abs(p.ht - p.h) + Math.abs(p.lampT - p.lamp) + Math.abs(p.clearT - p.clear); if (!d) continue; const q = d > .006 ? k : 1; p.h += (p.ht - p.h) * q; p.lamp += (p.lampT - p.lamp) * q; p.clear += (p.clearT - p.clear) * q; go = floor.ink = true; }
  if (go || floor.dirty) drawGL(); if (floor.ink) letters(); const rest = !go; if (floor.ink || floor.dirty) { drawCard(); if (rest) spots(); } floor.dirty = floor.ink = false; if (go) wake();
}
function size() {
  const e = floor.el; if (!e) return; const r = $('.lo-pad', e).getBoundingClientRect(), dpr = Math.min(devicePixelRatio || 1, 2); if (r.width < 40 || r.height < 40) return;
  for (const c of [cv, ck]) { c.width = Math.round(r.width * dpr); c.height = Math.round(r.height * dpr); } cam.W = r.width; cam.H = r.height; const [l, t, rr, b] = safe(); cam.cx = (l + rr) / 2; cam.cy = (t + b) / 2; floor.idleKey = ''; goTo(home(), 0);
}
const watch = new ResizeObserver(() => { const e = floor.el && $('.lo-pad', floor.el); if (e && (Math.abs(e.clientWidth - cam.W) > 1 || Math.abs(e.clientHeight - cam.H) > 1)) { if (shapeNow() !== floor.shape) lay(); size(); } });
const sight = new IntersectionObserver(e => { seen.on = e.at(-1).isIntersecting; if (seen.on) wake(); }, { rootMargin: '80px' });

/* ---- 4 what one touches ---- */
const boxOf = t => { const h = t.plates.reduce((m, p) => Math.max(m, p.h), 0), a = project(t.box[0], t.box[1], h), b = project(t.box[2], t.box[3], h), c = project(t.box[0], t.box[3], h); return [Math.min(a[0], c[0]), a[1], b[0], b[1]]; };
let spotEls = [];
function makeSpots() { const el = $('.lo-spots'); if (!el) return; el.innerHTML = tables().map((t, i) => `<button class="lo-spot" data-i="${i}" tabindex="-1" aria-label="${esc(`Table ${t.id}, ${t.name}, ${t.format}, ${t.kind}. ${status(t).join(', ')}.`)}"></button>`).join(''); spotEls = $$('.lo-spot', el); rove(); }
function rove() { const T = tables(); let first = true; spotEls.forEach((b, i) => { const on = fits(T[i]); b.disabled = !on; b.tabIndex = on && first ? 0 : -1; if (on) first = false; }); }
function spots() { const T = tables(); spotEls.forEach((b, i) => { const r = boxOf(T[i]); b.style.cssText = `transform:translate(${r[0].toFixed(0)}px,${r[1].toFixed(0)}px);width:${(r[2] - r[0]).toFixed(0)}px;height:${(r[3] - r[1]).toFixed(0)}px`; }); }
function under(e) {
  const r = floor.el.getBoundingClientRect(), [x, y] = unproject(e.clientX - r.left, e.clientY - r.top, .3); let best = null, bd = 1.35;
  for (const t of tables()) { if (x < t.box[0] - .6 || x > t.box[2] + .6 || y < t.box[1] - .6 || y > t.box[3] + 1.5 || !fits(t)) continue; for (const p of t.plates) { const d = Math.hypot(p.x - x, p.y - y); if (d < bd) { bd = d; best = t; } } if (!best && level() === 2 && y > t.box[3]) best = t; }
  return best;
}
let later = 0;
const hover = (t, wait = 0) => { clearTimeout(later); later = setTimeout(() => { if (floor.hot === t) return; floor.hot = t; tune(); }, wait); };
/* A table that is picked while half of it lies outside the window is brought in. */
function bring(t) { const r = boxOf(t), [l, u, w, d] = safe(); if (r[0] < l - 10 || r[2] > w + 10 || r[1] < u - 20 || r[3] > d + 30) goTo({ x: t.x, y: floor.shape === 'band' ? goal.y : t.y, z: goal.z }, 420); }
function select(t, focus) { clearTimeout(later); floor.pin = t; floor.hot = null; tune(); if (t) bring(t); fillCard(); if (t) H.say(`Table ${t.id}, ${t.name}. ${status(t).join(', ')}.`); if (focus && t) ($('.lo-card .btn') || $('.lo-card .lo-x'))?.focus({ preventScroll: true }); }
const seatHex = (s, z = 30) => { const c = s.you ? 'var(--you)' : 'url(#ht)'; return `<svg class="lo-sx" width="${z}" height="${z * 1.12}" viewBox="-17 -18 34 38" aria-hidden="true">${s.taken || s.you ? `<polygon points="${H.hexPts(0, 2.6, 15)}" fill="url(#hs-${s.you ? 'y' : 'wcn'[s.lamp]})"/><polygon class="lo-b ${s.you ? 'y' : 'wcn'[s.lamp]}" points="${H.hexPts(0, 0, 14.5)}" fill="${c}"/><g transform="translate(-6.900 -8.600) scale(.257)" fill="var(--lit-ink)">${H.mark(isBot(s.name)).replace(/<\/?svg[^>]*>/g, '').replace(/class="ms"/g, 'fill="#fff3df"')}</g>` : `<polygon points="${H.hexPts(0, 0, 14.300)}" fill="var(--free)" stroke="var(--free-line)" stroke-width="1.700" stroke-dasharray="4.400 3"/><path d="M-1-5h2v4h4v2h-4v4h-2v-4h-4v-2h4z" fill="currentColor"/>`}</svg>`; };
const teamsOf = t => t.teams.map((_, i) => t.seats.filter(s => s.team === i).map(s => ({ ...s, lamp: t.teams.length === 2 ? i : 2 })));
const seatWord = s => s.you ? 'You' : s.taken ? s.name ? H.name(s.name) : 'Player' : '<span class="dim">Free</span>';
function actions(t, card) {
  if (mine(t)) return `<p class="fine">Your seat is lit. ${free(t) ? `The table begins when the other ${free(t) > 1 ? free(t) + ' are' : 'one is'} taken.` : 'Everyone is here.'}</p>`;
  if (open(t)) return `<button class="btn full" data-join="${t.id}">Join</button>`;
  if (t.state === 'running') return `<button class="btn" data-watch="${t.id}">${H.icon('play')}Watch</button>`;
  return card ? `<p class="fine">${t.state === 'starting' ? 'Both seats are taken. Names, factions and tiers appear when the game starts, not before.' : 'Every seat is kept. Nothing to watch until they are back.'}</p>` : '';
}
function fillCard() {
  const el = $('.lo-card'), t = floor.pin; if (!el) return; if (!t) { el.hidden = true; el.innerHTML = ''; return; }
  const [a, b] = status(t), T = teamsOf(t), li = s => `<li>${seatHex(s)}<span>${seatWord(s)}</span></li>`;
  el.innerHTML = `<button class="lo-x" data-close-card aria-label="Close">${H.icon('x')}</button><p class="fine">Table <span class="num">${t.id}</span>, ${t.kind} ${esc(t.format === 'Free for all' ? 'free for all' : t.format)}</p><h3>${esc(t.name)}</h3><p>${esc(place(t))}</p>
    <div class="lo-who${T.length > 3 ? ' many' : ''}">${T.length > 3 ? `<ul>${T.flat().map(li).join('')}</ul>` : T.map(m => `<ul>${m.map(li).join('')}</ul>`).join('<i>v</i>')}</div>
    <dl><div><dt>State</dt><dd><span data-state="${t.id}">${a}, ${b}</span></dd></div><div><dt>Rules</dt><dd><code>${esc(t.rules)}</code></dd></div></dl><div class="lo-act">${actions(t, true)}</div>`;
  el.hidden = false; H.glass(el.parentNode); drawCard();
}
/* The card stands beside its table, never on it and never on the queue. */
function drawCard() {
  const el = $('.lo-card'), t = floor.pin; if (!el || !t || el.hidden) return; if (phone()) { el.style.transform = ''; return; }
  const r = boxOf(t), w = el.offsetWidth, h = el.offsetHeight, o = floor.el.getBoundingClientRect(), [, top, , bot] = safe(), q = H.version('lobby') === 'b' && $('.lo-q')?.getBoundingClientRect(), clear = (x, y) => !q || x + w < q.left - o.left - 10 || y + h < q.top - o.top - 10;
  const y = clamp((r[1] + r[3]) / 2 - h / 2, top, Math.max(top, bot - h)), at = [[r[2] + 18, y], [r[0] - w - 18, y], [r[2] + 18, top], [clamp(r[0], 14, cam.W - w - 14), r[3] + 14], [clamp(r[0], 14, cam.W - w - 14), r[1] - h - 14]].find(([x, y]) => x > 10 && x + w < cam.W - 10 && y > 4 && y + h < cam.H - 6 && clear(x, y)) || [14, y];
  el.style.transform = `translate(${Math.round(at[0])}px,${Math.round(at[1])}px)`;
}
function drawZoom() { const s = steps(), i = s.findIndex(z => Math.abs(z - goal.z) < .3), a = $('[data-zoom="-1"]'), b = $('[data-zoom="1"]'); if (a) { a.disabled = goal.z <= s[0] * 1.01; b.disabled = goal.z >= s.at(-1) * .99; } }
function join(id) {
  const t = tables().find(t => t.id === +id), i = t.seats.findIndex(s => !s.taken);
  H.handover({ title: `A seat at ${esc(t.name)}`, text: `Games are played in the client, not in the browser. This link opens it at table ${t.id} and takes the free seat; the page then shows the table fill.`, link: `table/${t.id}/seat/${i + 1}`, note: 'The seat is not held in the meantime.',
    then: () => { Object.assign(t.seats[i], { taken: true, you: true }); H.say(`You are seated at table ${t.id}.`); refresh(); if (floor.el && mode() === 'hall' && seen.on) select(t); } });
}
function watchTable(id) { const t = tables().find(t => t.id === +id) || star; H.handover({ title: `Watch ${esc(t.name)}`, text: `Games are shown in the client, not in the browser. This link opens it at table ${t.id}, in the stands: you see both sides and touch neither.`, link: `table/${t.id}/watch`, go: 'Open the client' }); }
const spare = () => ({ id: 419, kind: 'casual', format: '1v1', teams: [1, 1], name: 'Your table', state: 'waiting', where: 'whole game · 72×72', rules: 'base:faithful', seats: [{ team: 0, taken: true, name: null, you: true }, { team: 1, taken: false, name: null }], spectators: 0, minutes: 0 });
function create() { H.handover({ title: 'Create a table', text: `Map, format, seats and rules are chosen in the client; this link opens it there. Once it stands, the table appears in the hall and others can sit down.`, link: 'create', then: () => { if (!NIGHT.quiet.some(t => t.id === 419)) NIGHT.quiet.push(spare()); H.night = 'quiet'; S.format = 'all'; S.join = false; H.render(); H.say('Your table stands in the hall.'); if (mode() === 'hall') select(NIGHT.quiet.at(-1)); } }); }

/* The same tables to read: a small glass table with its seats on the rim, a name, a state, one action. One drawing for each shape of table. */
const RIM = { 2: 33, 4: 41, 6: 50, 8: 58 }, BR = 10.5, shapes = {};
function seatAt(t) {
  const n = t.seats.length, R = RIM[n], T = t.teams.length; if (t.teams.every(x => x === 1)) return t.seats.map((_, i) => (n === 2 ? Math.PI : -Math.PI / 2) + i * 2 * Math.PI / n);
  return t.teams.flatMap((c, k) => Array.from({ length: c }, (_, j) => Math.PI + k * 2 * Math.PI / T + (j - (c - 1) / 2) * (2 * BR + 7) / R));
}
function outline(k, R, at) { // the glass bulges where a seat is let into it: a circle and its seats' circles, melted into one line
  return shapes[k] ||= 'M' + Array.from({ length: 144 }, (_, i) => { const q = i / 144 * 2 * Math.PI; let s = Math.exp(R * .55); for (const a of at) { const d = Math.atan2(Math.sin(q - a), Math.cos(q - a)), b = BR + 6.500, y = R * Math.sin(d); if (Math.cos(d) > 0 && Math.abs(y) < b) s += Math.exp((R * Math.cos(d) - 2 + Math.sqrt(b * b - y * y)) * .55) - Math.exp((R * Math.cos(d) - 2) * .55); } const r = Math.log(s) / .55; return (r * Math.cos(q)).toFixed(1) + ' ' + (r * Math.sin(q)).toFixed(1); }).join('L') + 'Z';
}
function tableArt(t) {
  const n = t.seats.length, R = RIM[n], at = seatAt(t), d = outline(t.format + n, R, at), z = 2 * (R + BR + 9), ffa = t.format === 'Free for all';
  const bead = (s, i) => { const x = (R * 1.02 * Math.cos(at[i])).toFixed(1), y = (R * 1.02 * Math.sin(at[i])).toFixed(1), on = s.taken || s.you, l = s.you ? 'y' : t.teams.length === 2 ? 'wc'[s.team] : 'n'; return on ? `<g transform="translate(${x} ${y})"><circle r="17" fill="url(#hh-${l})" class="lo-hl"/><polygon points="${H.hexPts(0, 1.8, BR)}" fill="url(#hs-${l})"/><polygon class="lo-b ${l}" points="${H.hexPts(0, 0, BR)}" fill="url(#${s.you ? 'hy' : 'ht'})"/></g>` : `<polygon points="${H.hexPts(+x, +y, BR - .5)}" fill="var(--free)" stroke="var(--free-line)" stroke-width="1.500" stroke-dasharray="3.300 2.200"/>`; };
  return `<svg class="lo-art${t.state === 'paused' ? ' off' : ''}" width="${z}" height="${z}" viewBox="${-z / 2} ${-z / 2} ${z} ${z}" aria-hidden="true"><path d="${d}" fill="url(#lo-g)"/><path d="${d}" fill="url(#lo-s)"/><path d="${d}" fill="none" stroke="url(#lo-r)" stroke-width="1.400"/>${t.seats.map(bead).join('')}${ffa ? '<text class="f" y="-2">Free</text><text class="f" y="13">for all</text>' : `<text y="${t.format.length > 4 ? 6 : 8}"${t.format.length > 4 ? ' class="l"' : ''}>${t.format}</text>`}</svg>`;
}
const ART = `<svg width="0" height="0" class="lo-defs" aria-hidden="true"><linearGradient id="lo-r" x1="0" x2="1" y1=".3" y2=".7"><stop offset="0" style="stop-color:var(--warm)"/><stop offset=".45" style="stop-color:var(--text)" stop-opacity=".55"/><stop offset="1" style="stop-color:var(--cold)"/></linearGradient><linearGradient id="lo-g" x1="0" x2="0" y1="0" y2="1"><stop offset="0" style="stop-color:var(--text)" stop-opacity=".16"/><stop offset=".3" style="stop-color:var(--text)" stop-opacity=".03"/><stop offset=".72" style="stop-color:var(--text)" stop-opacity=".02"/><stop offset="1" style="stop-color:var(--warm)" stop-opacity=".22"/></linearGradient><radialGradient id="lo-s" cy=".42"><stop offset=".72" style="stop-color:var(--text)" stop-opacity="0"/><stop offset="1" style="stop-color:var(--text)" stop-opacity=".13"/></radialGradient></svg>`;
function people(t) {
  if (t.kind === 'ranked' && t.state === 'starting') return 'Player v Player'; const w = s => s.you ? '<b>You</b>' : s.taken ? s.name ? H.name(s.name) : 'Player' : '<span class="lo-fr">free</span>', T = teamsOf(t); if (T.length <= 3) return T.map(m => m.map(w).join(', ')).join(' <span class="dim">v</span> ');
  const L = t.seats.filter(s => s.name || s.you).map(w), a = t.seats.filter(s => s.taken && !s.name && !s.you).length; if (a) L.push(H.plural(a, L.length ? 'other' : 'player')); return L.length > 1 ? L.slice(0, -1).join(', ') + ' and ' + L.at(-1) : L[0];
}
const row = t => { const [a, b] = status(t); return `<li class="lo-row" data-t="${t.id}"><div class="lo-tab">${tableArt(t)}</div><div class="lo-nm"><h3>${esc(t.name)}</h3><p>${H.cap(t.kind)} ${esc(t.where.replace(/( ·|,) (round|day) \d+/, '').replace(' · ', ', '))}</p><p class="lo-pp">${people(t)}</p></div><div class="lo-st" data-row="${t.id}"><b>${a}</b><span>${b}</span><code>${esc(t.rules)}</code></div><div class="lo-ac">${open(t) ? `<button class="btn" data-join="${t.id}">Join</button>` : t.state === 'running' ? `<button class="lnk" data-watch="${t.id}">Watch</button>` : ''}</div></li>`; };
function list() {
  const T = tables().filter(fits), G = [['Your seat', T.filter(mine)], ['With a free seat', T.filter(t => t.state === 'waiting' && !mine(t))], ['Being played', T.filter(t => t.state === 'running' || t.state === 'starting')], ['Paused', T.filter(t => t.state === 'paused')]].filter(g => g[1].length);
  if (!G.length) return `<div class="quiet pad lo-none"><h2>No ${S.format === 'all' ? '' : esc(S.format) + ' '}table${S.join ? ' with a free seat' : ''}</h2><p>Somebody has to be the first to sit down. It might as well be you.</p><button class="btn" data-create>Create a table</button></div>`;
  return ART + G.map(([h, L], i) => { const lim = S.more[h] ? 999 : 12; return `<section class="quiet lo-grp g${h[0]}"><h2>${h} <span class="num">${L.length}</span></h2><ul>${L.slice(0, lim).map(row).join('')}</ul>${L.length > lim ? `<button class="btn" data-more="${h}">Show the other ${L.length - lim}</button>` : ''}</section>`; }).join('');
}

/* ---- 5 the lobby ---- */
const seg = (label, attr, list, cur) => `<div class="seg" role="group" aria-label="${label}">${list.map(([v, n]) => `<button ${attr}="${esc(v)}" aria-pressed="${v === cur}">${esc(n)}</button>`).join('')}</div>`;
const tools = () => `${seg('How the tables are shown', 'data-mode', floor.dead ? [['list', 'List']] : [['hall', 'Hall'], ['list', 'List']], mode())}${seg('Format', 'data-format', [['all', 'All'], ...FORMATS.map(f => [f, f])], S.format)}<button class="sw" role="switch" aria-checked="${S.join}" data-only aria-label="Only what I can join"><i></i><span><span class="lo-wide">Only what </span>I can join</span></button>
  ${mode() === 'hall' ? `<div class="lo-zoom" role="group" aria-label="Distance"><button data-zoom="-1" aria-label="Further away"><svg class="ic" viewBox="0 0 24 24"><path d="M5 10.700h14v2.600H5z"/></svg></button><button data-zoom="1" aria-label="Closer">${H.icon('plus')}</button></div>` : ''}<button class="btn" data-create>Create a table</button>`;
const stage = () => mode() === 'list' ? `<div class="lo-list">${list()}</div>` : `<section class="lo-floor" aria-label="The hall from above"><div class="lo-pad"></div><div class="lo-spots" role="group" aria-label="Tables. Arrow keys go from table to table, Enter opens one."></div><article class="lo-card glass cut" hidden aria-label="The selected table"></article></section>`;
const big = p => `<span class="num">${p.rating}<span class="dev">\u00b1${p.deviation}</span></span>`;
/* Two slabs of glass and the light between them. o: [role, name, emblem, figure, small print] a side. */
const slabs = (a, b, label) => `<section class="lo-face" aria-label="${label}">${[a, b].map((s, i) => `<div class="lo-half glass ${i ? 'cold' : 'warm'}" data-bend="40"><div class="lo-in"><p class="lo-role">${s[0]}</p><p class="lo-mega" data-fit>${s[1]}</p><div class="lo-rt">${s[2]}<p>${s[3]}<br><span class="dim">${s[4]}</span></p></div></div></div>`).join('')}<i class="lo-slit"></i></section>`;
function faceoff() { const [a, b] = star.seats.map(s => H.who(s.name)), side = (p, r) => [r, `<a class="pl" href="#player/${p.name}">${esc(p.name)}</a>`, H.emblem(p.tier, 92, true), big(p), `Open Field, ${H.plural(p.games, 'game')}`]; return slabs(side(a, 'Attacks'), side(b, 'Defends'), 'The featured match'); }
const third = () => `<section class="lo-third cut" aria-label="Now on table ${star.id}"><p class="t1">${esc(star.name)}<small>table ${star.id}</small></p><p class="t2">${H.cap(now(star))}</p><p class="t3">${esc(place(star).replace('Siege, ', ''))}, ${H.mins(star.minutes)} in<br>${star.spectators} watching</p><button class="btn" data-watch="${star.id}">${H.icon('play')}Watch</button></section>`;
const line = () => `<section class="lo-third cut one" aria-label="The featured match"><p class="t1"><button class="pl" data-find="${star.id}" title="Show it in the hall">${esc(star.seats[0].name)} <span>v</span> ${esc(star.seats[1].name)}</button></p><p class="t3">${esc(star.name)}, ${now(star)}<span class="lo-wide">, ${star.spectators} watching</span></p><button class="btn" data-watch="${star.id}">${H.icon('play')}Watch</button></section>`;
const upnext = () => `<p class="lo-next"><span>Next, ${esc(next.name)}, table ${next.id}<br><b>Player v Player</b> <span data-state="${next.id}">${status(next)[0].toLowerCase()}</span></span></p>`;
function queuePanel() {
  const l = H.ladder(S.pick), live = D.ladders.filter(l => l.live);
  if (Q.on()) return `<h2>${Q.st === 'found' ? 'A table is set' : 'In the queue'}</h2><p class="lo-qt num" data-qtime>0:00</p><p class="fine">${esc(H.ladder(Q.ladder).name)}. ${Q.st === 'found' ? 'Accept before the time is up.' : 'The wait goes on while you look around.'}</p><div class="lo-qa"><a class="btn go" href="#queue">${Q.st === 'found' ? 'To the table' : 'Back to the queue'}</a><button class="lnk" data-leave>Leave the queue</button></div>`;
  return `<h2>Ranked queue</h2><div class="lo-pick" role="radiogroup" aria-label="Ladder">${live.map(x => `<button role="radio" aria-checked="${x.id === S.pick}" tabindex="${x.id === S.pick ? 0 : -1}" data-pick="${x.id}"><b>${esc(x.name)}</b><span>${x.waiting ? `${x.waiting} waiting` : 'nobody waiting'}</span></button>`).join('')}</div>
    <button class="btn go" data-queue>Find a match</button><p class="fine">You have ${l.accept_s} s to accept; after ${l.bot_after_s} s alone, a bot takes the other seat; both names stay hidden until the start.</p>`;
}
const queue = () => `<section class="lo-q glass soft${Q.on() ? ' on' : ''}" data-bend="96" data-bezel="36" aria-label="Ranked queue">${queuePanel()}</section>`;
function below() {
  const e = D.news.filter(n => n.type === 'event' && n.runs?.[0] >= D.today).at(-1) || D.news.find(n => n.type === 'event'), s = D.news.find(n => n.runs && n !== e), [d, m] = H.date(e.runs[0]).split(' ');
  return `<section class="page lo-below"><div class="lo-ev"><p class="lo-day"><b class="num">${d}</b>${m}</p><div><h2>${esc(e.title)}</h2><p>${esc(e.text)}</p><p class="fine">${s ? `${esc(s.title)} runs until ${H.date(s.runs[1])}. ` : ''}<a href="#news">All news</a></p></div></div>
    <div class="lo-near"><h2>Halls nearby</h2><ul>${D.servers.filter(s => !s.here).map(s => `<li><b>${esc(s.name)}</b><span><span class="num">${s.online}</span> online, <span class="num">${s.games}</span> games${s.protocol !== D.server.protocol ? `; speaks protocol <span class="num">${s.protocol}</span>, this hall <span class="num">${D.server.protocol}</span>` : ''}</span></li>`).join('')}</ul><p class="fine">A rating does not travel. <a href="#servers">Their keys and who vouches</a></p></div></section>`;
}
const count = () => { const n = tables().filter(fits).length, o = tables().filter(t => fits(t) && open(t)).length; return n && n === o ? `${H.plural(n, 'table')} with a free seat` : `${H.plural(n, 'table')}, ${o ? `${o} with a free seat` : 'no free seat'}`; };
H.screen('lobby', {
  title: () => 'The hall', theme: 'dark', light: { at: [.5, .36], dim: 1 }, lightPhone: { at: [.5, .2], dim: .7 }, versions: [['a', 'Match first'], ['b', 'Hall first']],
  html() {
    const b = H.version('lobby') === 'b', bar = `<div class="lo-tools${b ? ' glass pill' : ''}">${tools()}</div>`;
    return `<div class="lo ${b ? 'b' : 'a'} is-${mode()} n-${H.night}"><h1 class="vh">The hall of ${esc(D.server.name)}</h1>` + (b
      ? `<div class="lo-first">${line()}${queue()}${bar}<div class="lo-stage">${stage()}</div></div>`
      : `<div class="lo-open">${faceoff()}<div class="lo-under">${third()}${upnext()}</div><div class="page">${queue()}</div></div><section class="lo-tables" aria-label="Tables"><div class="page lo-hd"><h2 class="lo-count">${count()}</h2>${bar}</div><div class="lo-stage">${stage()}</div></section>`) + `${below()}${H.foot()}</div>`;
  },
  ready(main) {
    const root = main.firstElementChild, on = (e, t, f, o) => { e.addEventListener(t, f, o); off.push(() => e.removeEventListener(t, f, o)); }, off = []; enter(); fit(root);
    if (H.version('lobby') === 'a') { const e = $('.lo-slit', root).getBoundingClientRect(); H.light({ at: [.5, (e.top + e.height / 2) / innerHeight] }); } else H.light(mode() === 'hall' ? { at: [.5, .3], dim: .55 } : { at: phone() ? [.5, .1] : [.7, .3], dim: phone() ? .5 : .8 });
    on(root, 'click', e => {
      const b = e.target.closest('button, a'), d = b?.dataset; if (!b) return;
      if (d.mode) { S.mode = d.mode; floor.pin = null; relight(); } if (d.format) { S.format = d.format; refilter(); } if (d.only != null) { S.join = !S.join; refilter(); }
      if (d.zoom) zoom(+d.zoom); if (d.create != null) create(); if (d.join) join(d.join); if (d.watch) watchTable(d.watch); if (d.more) { S.more[d.more] = true; $('.lo-list').innerHTML = list(); }
      if (d.find) { if (mode() === 'hall') { select(star); $('.lo-floor').scrollIntoView({ block: 'nearest' }); } else location.hash = 'player/' + star.seats[0].name; }
      if (d.pick) { S.pick = d.pick; $('.lo-q').innerHTML = queuePanel(); $(`[data-pick="${d.pick}"]`).focus(); } if (d.queue != null) { Q.go('search', S.pick); location.hash = 'queue'; } if (d.leave != null) { Q.go('idle'); redrawQueue(); }
      if (d.closeCard != null) { const i = tables().indexOf(floor.pin); select(null); spotEls[i]?.focus({ preventScroll: true }); }
    });
    on(root, 'keydown', e => {
      const p = e.target.closest('[data-pick]'), step = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[e.key]; if (p && step) { e.preventDefault(); const L = D.ladders.filter(l => l.live), i = L.findIndex(l => l.id === S.pick); S.pick = L[(i + step + L.length) % L.length].id; $('.lo-q').innerHTML = queuePanel(); $(`[data-pick="${S.pick}"]`).focus(); }
    });
    on(window, 'keydown', e => { if (e.key === 'Escape' && floor.pin && !$('#dlg').open) { const i = tables().indexOf(floor.pin); select(null); spotEls[i]?.focus({ preventScroll: true }); hover(null); } });
    on(window, 'dress', () => { floor.dirty = floor.ink = true; wake(); }); let was = phone(); on(window, 'resize', () => { fit(root); if (was !== phone()) { was = phone(); H.render(); } });
    const clock = setInterval(() => { // only the start of a ranked game counts down
      for (const t of tables()) if (t.state === 'starting' && t.countdown_s > 0) { t.countdown_s--; $$(`[data-state="${t.id}"]`, root).forEach(e => { const c = e.closest('.lo-card'); e.textContent = c ? status(t).join(', ') : status(t)[0].toLowerCase(); }); const r = $(`[data-row="${t.id}"]`, root); if (r) { const [a, b] = status(t); r.children[0].textContent = a; r.children[1].textContent = b; } if (level() === 2) { floor.ink = true; wake(); } }
    }, 1000);
    return () => { off.forEach(f => f()); clearInterval(clock); clearTimeout(later); leave(); };
  },
});
/* The two names are as large as the longer one allows. */
function fit(root) {
  const L = $$('[data-fit]', root), r = document.createRange(); if (!L.length) return; L.forEach(e => { e.style.fontSize = '100px'; });
  const k = Math.min(...L.map(e => { r.selectNodeContents(e); return e.clientWidth / Math.max(1, r.getBoundingClientRect().width); })); L.forEach(e => { e.style.fontSize = Math.min(98 * k, phone() ? 66 : innerWidth * .125) + 'px'; });
}
function enter() {
  const el = $('.lo-floor'); if (!el) return; floor.el = el; floor.hot = floor.pin = null; $('.lo-pad', el).before(cv, ck); lay(); makeSpots(); size(); Object.assign(aim, aimed); watch.observe(el); sight.observe(el); touch(el);
  const want = [F.wide(800, 40), F.norm(700, 20), F.semi(650, 16), F.cond(600, 14), F.mono(700, 18)]; Promise.all(want.map(f => document.fonts.load(f, 'Free for all 12'))).then(() => { floor.ink = true; wake(); });
}
function leave() { watch.disconnect(); sight.disconnect(); cancelAnimationFrame(raf); raf = 0; floor.el = null; floor.hot = floor.pin = null; }
const redrawQueue = () => { const q = $('.lo-q'); if (q) { q.innerHTML = queuePanel(); q.classList.toggle('on', Q.on()); Q.paint(); } };
function redraw() { $$('.lo-tools').forEach(e => e.innerHTML = tools()); const c = $('.lo-count'); if (c) c.innerHTML = count(); const l = $('.lo-list'); if (l) l.innerHTML = list(); }
function refresh() { if (floor.el) { tune(); makeSpots(); spots(); fillCard(); } redraw(); drawZoom(); }
function relight() { H.render(); $(`[data-mode="${S.mode}"]`)?.focus({ preventScroll: true }); }
function refilter() {
  const f = document.activeElement?.dataset, sel = f?.format ? `[data-format="${f.format}"]` : f?.only != null ? '[data-only]' : ''; if (floor.pin && !fits(floor.pin)) select(null);
  if (floor.el) { tune(); rove(); if (H.night === 'busy') { const z = floor.zones.find(z => z.f === S.format); z ? goTo(zoneView(z), 700, true) : goTo(home()); } } redraw(); drawZoom(); if (sel) $(sel)?.focus({ preventScroll: true }); H.say(count());
}
/* Drag to walk, pinch or Ctrl and wheel to come closer. A finger moves along the band only, so that the page can still be scrolled past the hall. */
function touch(el) {
  const pad = $('.lo-pad', el), ptr = new Map(); let drag = null, pinch = 0; const at = e => { const r = el.getBoundingClientRect(); return unproject(e.clientX - r.left, e.clientY - r.top, 0); };
  pad.onpointerdown = e => { pad.setPointerCapture(e.pointerId); ptr.set(e.pointerId, e); if (ptr.size === 2) { const [a, b] = [...ptr.values()]; pinch = Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY); } drag = { x: e.clientX, y: e.clientY, cx: cam.x, cy: cam.y, moved: false }; };
  pad.onpointermove = e => {
    if (ptr.has(e.pointerId)) ptr.set(e.pointerId, e);
    if (ptr.size === 2) { const [a, b] = [...ptr.values()], d = Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY), s = steps(); if (pinch) goTo({ x: cam.x, y: cam.y, z: clamp(cam.z * d / pinch, s[0], s.at(-1)) }, 0); pinch = d; drag.moved = true; return; }
    if (drag && e.buttons) { const dx = e.clientX - drag.x, dy = e.clientY - drag.y; if (Math.hypot(dx, dy) > 6) drag.moved = true; if (drag.moved) { floor.hot = null; goTo({ x: drag.cx - dx / cam.z, y: drag.cy - dy / cam.z / COS, z: cam.z }, 0); } return; }
    if (e.pointerType !== 'touch') { const t = under(e); pad.style.cursor = t ? 'pointer' : ''; if (t !== floor.hot) hover(t, t ? 70 : 500); }
  };
  const up = e => { ptr.delete(e.pointerId); pinch = 0; const d = drag; drag = null; if (!d || d.moved || e.type === 'pointercancel') return; const t = under(e); if (t) return select(t); if (floor.pin) return select(null); const p = at(e), z = floor.zones.find(z => p[0] > z.x - 1 && p[0] < z.x + z.w && p[1] > z.y - 4 && p[1] < z.y + 1); if (z) goTo(zoneView(z)); };
  pad.onpointerup = pad.onpointercancel = up; pad.onpointerleave = () => hover(null, 500); pad.ondblclick = e => zoom(1, at(e)); pad.addEventListener('wheel', e => { if (!e.ctrlKey && !e.metaKey) return; e.preventDefault(); if (!floor.fly) zoom(e.deltaY < 0 ? 1 : -1, at(e)); }, { passive: false });
  const sp = $('.lo-spots', el); sp.addEventListener('focusin', e => { const t = tables()[e.target.dataset.i]; if (!e.target.matches(':focus-visible')) return; if (floor.pin && floor.pin !== t) select(null); hover(t); const r = boxOf(t); if (r[0] < 0 || r[2] > cam.W || r[1] < 0 || r[3] > cam.H) goTo({ x: t.x, y: t.y, z: goal.z }, 300); }); sp.addEventListener('focusout', () => hover(null, 200));
  sp.onclick = e => { const b = e.target.closest('.lo-spot'); if (b) select(tables()[b.dataset.i], true); };
  sp.onkeydown = e => { const v = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key]; if (!v) return; e.preventDefault(); const T = tables(), a = T[e.target.dataset.i]; let best = -1, bs = 1e9; T.forEach((t, i) => { if (t === a || !fits(t)) return; const dx = t.x - a.x, dy = t.y - a.y, f = dx * v[0] + dy * v[1], c = f + 2.2 * (Math.abs(dx * v[1]) + Math.abs(dy * v[0])); if (f > .5 && c < bs) { bs = c; best = i; } }); if (best >= 0) { spotEls.forEach(b => b.tabIndex = -1); spotEls[best].tabIndex = 0; spotEls[best].focus({ preventScroll: true }); } };
}

/* ---- 6 the queue: one wait, wherever the visitor walks meanwhile. The prototype's visitor is Ostrakon; the game that follows is replay 4183. ---- */
const me = { name: 'Ostrakon', rating: D.replay.rating[1], dev: 63 }, LO = 1000, HI = 2150, reach = s => 100 + 50 * Math.floor(Math.min(s, 59) / 10);
const Q = {
  st: 'idle', ladder: 'open-field', t0: 0, bot: false, timer: 0, on: () => Q.st === 'search' || Q.st === 'found', s: () => (performance.now() - Q.t0) / 1000,
  go(st, ladder = Q.ladder, from = 0) {
    Object.assign(Q, { st, ladder, bot: st === 'found' && from === 'bot', t0: performance.now() - (+from || 0) * 1000 }); clearInterval(Q.timer); if (Q.on()) Q.timer = setInterval(Q.paint, 250);
    H.say({ search: `In the queue for ${H.ladder(ladder).name}.`, found: 'A table is set. You have 30 seconds to accept.', late: 'The time ran out.', declined: 'You declined.', gone: 'Handed over to the client.', result: 'The game is over.' }[st] || 'You left the queue.');
    if ($('.lo-w')) { if (st === 'idle') location.hash = 'lobby'; else H.render(); } else redrawQueue(); Q.paint();
  },
  paint() {
    const l = H.ladder(Q.ladder), s = Q.s(), here = $('.lo-w'), chip = $('#qchip'), left = Math.max(0, Math.ceil(l.accept_s - s));
    if (Q.st === 'search' && s >= l.bot_after_s) return Q.go('found', Q.ladder, 'bot'); if (Q.st === 'found' && s >= l.accept_s) return Q.go('late');
    const t = H.mmss(Q.st === 'found' ? left : s); chip.hidden = !Q.on() || !!here; if (Q.on()) chip.innerHTML = `${Q.st === 'found' ? 'Table ready' : 'In the queue'} <span class="num">${t}</span>`; $$('[data-qtime]').forEach(e => { if (e.textContent !== t) e.textContent = t; });
    if (here && Q.st === 'search') { here.style.setProperty('--p', Math.min(1, Math.ceil(s) / l.bot_after_s)); const w = reach(s); if (here.dataset.w !== String(w)) { here.dataset.w = w; $('.lo-range').innerHTML = range(w); $('.lo-mast').style.cssText = band(w); $('.lo-mast .hi').textContent = me.rating + w; $('.lo-mast .lo_').textContent = me.rating - w; } }
  },
};
const up = r => ((r - LO) / (HI - LO) * 100).toFixed(2), band = w => `--a:${up(me.rating - w)}%;--b:${up(Math.min(HI, me.rating + w))}%`;
const range = w => { const n = H.ladder(Q.ladder).waiting; return `Looking for someone between <b class="num">${me.rating - w}</b> and <b class="num">${me.rating + w}</b>. ${w < 350 ? 'Every 10 s the window opens by 50 both ways.' : 'It opens no further.'} ${n ? `${n === 1 ? 'One other is' : `${n} others are`} waiting, outside of it so far.` : 'Nobody else is waiting.'}`; };
const mast = w => `<figure class="lo-mast" style="${band(w)}" role="img" aria-label="Your rating, ${me.rating} plus or minus ${me.dev}, and the ratings the queue looks at, on a vertical scale"><i class="win"></i><i class="ax"></i>${D.bands.map(b => `<p class="bd" style="bottom:${up(b.low)}%">${H.emblem(b.tier, 16)}${H.cap(b.tier)}<span class="num">${b.low}</span></p>`).join('')}<p class="me" style="bottom:${up(me.rating)}%"><b>You</b> ${H.rating(me.rating, me.dev)}</p><span class="hi num">${me.rating + w}</span><span class="lo_ num">${me.rating - w}</span></figure>`;
const STEPS = [['search', 'searching'], ['near', 'at 0:52'], ['found', 'found'], ['declined', 'declined'], ['late', 'ran out'], ['gone', 'in the client'], ['result', 'result']];
const proto = () => `<p class="lo-proto fine">Prototype, the steps: ${STEPS.map(([k, n]) => `<button class="lnk" data-step="${k}"${k === Q.st ? ' aria-current="step"' : ''}>${n}</button>`).join(' ')}</p>`;
const VIEW = {
  search: l => `<div class="page lo-wait"><div><h1 class="lo-h">${esc(l.name)}, waiting for an opponent</h1><p class="lo-time num" role="timer" data-qtime>${H.mmss(Q.s())}</p><p class="lead lo-range">${range(reach(Q.s()))}</p></div>${mast(reach(Q.s()))}</div>
    <div class="lo-close"><i class="w"></i><i class="c"></i><div class="lo-duo">${H.seat({ you: 1 }, 118)}${H.seat({}, 118)}</div></div><div class="page lo-wf"><p>When the two lights meet, at <b class="num">${H.mmss(l.bot_after_s)}</b>, a bot takes the seat. Leave this page if you like: the bar below keeps the time.</p><button class="btn" data-leave>Leave the queue</button></div>`,
  found: l => `<div class="page lo-mid"><div class="lo-duo big">${H.seat({ taken: 1, team: 0 }, 190)}${H.seat({ taken: 1, team: 1 }, 190)}</div><div class="glass cut lo-set" data-bend="60"><div><h1 class="lo-h">A table is set</h1><p>${Q.bot ? 'Nobody came in 60 s, so a bot sat down.' : `${esc(l.name)}, ${esc(l.format)}.`} One of the two is you. Who the other is, you both learn when the game starts.</p></div><p class="lo-time num" role="timer" data-qtime>${H.mmss(l.accept_s)}</p><div class="lo-acts"><button class="btn go" data-start>Start the game</button><button class="btn" data-decline>Decline</button></div></div></div>`,
  declined: () => note('You declined', 'The other player is first in the queue again. You are not in it at all. Nobody loses points for a game that was not played.', [{ team: 0 }, { taken: 1, team: 1 }]),
  late: () => note('The 30 s ran out', 'The other player waited, you did not come, and the table was folded up again. No points were moved.', [{ team: 0 }, { taken: 1, team: 1 }]),
  gone: l => note('The game is in the client', `${esc(l.name)} has begun or is about to. This page waits for the result and shows it here; the hall shows the table until then.`, [{ taken: 1, team: 0 }, { taken: 1, team: 1 }], true),
  result() {
    const r = D.replay, P = [r.attacker, r.defender].map(H.who), side = (p, i) => { const was = r.rating[i], ch = r.change[i]; return [`${i ? 'Defended' : 'Attacked'}, ${(r.result === 'attacker') === !i ? 'won' : 'lost'}${p.name === me.name ? '. That was you' : ''}`, `<a class="pl" href="#player/${p.name}">${esc(p.name)}</a>`, H.emblem(p.tier, 92, true), `${H.delta(ch)} <span class="num lo-now">${was + ch}<span class="dev">\u00b1${p.deviation}</span></span>`, `was <span class="num">${was} \u00b1${p.deviation + 1}</span>, ${H.cap(p.tier)} before and after`]; };
    return `${slabs(side(P[0], 0), side(P[1], 1), 'The result')}<div class="lo-under"><section class="lo-third cut"><p class="t1">${esc(r.ladder)}<small>replay ${r.id}</small></p><p class="t2">${r.rounds} rounds</p><p class="t3">${r.minutes} min, ${esc(r.settings?.split(', seed')[0] || '')}</p><a class="btn" href="#replay/${r.id}">${H.icon('play')}Replay</a></section></div>
      <div class="page lo-after"><p class="lead">${esc(r.moments.at(-1)[2])} The better known a rating is, the less one game moves it: that is why the two changes differ.</p><div class="lo-acts"><button class="btn go" data-again>Find another match</button><a class="btn" href="#lobby">Back to the hall</a></div></div>`;
  },
};
const note = (h, t, seats, gone) => `<div class="page lo-mid note"><div class="lo-duo">${seats.map(s => H.seat(s, 132)).join('')}</div><h1 class="lo-h">${h}</h1><p class="lead">${t}</p><div class="lo-acts">${gone ? '<a class="btn" href="#lobby">Back to the hall</a>' : '<button class="btn go" data-again>Find a match</button><a class="btn" href="#lobby">Back to the hall</a>'}</div></div>`;
H.screen('queue', {
  title: () => 'The queue', theme: 'dark', light: { at: [.5, .5], dim: .9 },
  html() { if (Q.st === 'idle') { Q.st = 'search'; Q.t0 = performance.now(); Q.timer = setInterval(Q.paint, 250); } return `<div class="lo-w ${Q.st}">${VIEW[Q.st](H.ladder(Q.ladder))}${proto()}</div>`; },
  ready(main) {
    const root = main.firstElementChild, st = Q.st, small = phone(), refit = () => fit(root); refit(); addEventListener('resize', refit);
    H.light({ search: { on: $('.lo-close', root), seek: 1, dim: .5 }, found: { on: $('.lo-duo', root), snap: .5, dim: .85 }, result: { on: $('.lo-slit', root), dim: small ? .7 : 1 } }[st] || { on: $('.lo-duo', root), dim: .34 }); H.light({ keep: st === 'search' || st === 'found' });
    const calm = setTimeout(() => st === 'found' && H.light({ snap: 0 }), H.still.matches ? 0 : 750);      // the flash of the crossing, then a steady light
    root.addEventListener('click', e => {
      const b = e.target.closest('button'), d = b?.dataset; if (!b) return;
      if (d.step) return d.step === 'near' ? Q.go('search', Q.ladder, 52) : Q.go(d.step); if (d.leave != null) Q.go('idle'); if (d.decline != null) Q.go('declined'); if (d.again != null) Q.go('search');
      if (d.start != null) H.handover({ title: 'Over to the client', text: 'The battle is played there. Your seat is kept while it opens; the other name appears when the game starts.', link: `ranked/${Q.ladder}`, then: () => Q.go('gone') });
    });
    Q.paint(); return () => { clearTimeout(calm); removeEventListener('resize', refit); };
  },
});
}
