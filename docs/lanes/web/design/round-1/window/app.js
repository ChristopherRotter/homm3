/* The window: a prototype for the portal of one server.
   1 helpers · 2 the glass (WebGL) · 3 emblems and marks · 4 the window that navigates ·
   5 glazing for page elements · 6 lobby · 7 ladder · 8 library · 9 servers, news, kit · 10 routing */
'use strict';
const D = window.DATA;
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => [...r.querySelectorAll(s)];
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const lerp = (a, b, t) => a + (b - a) * t;
const smooth = t => t * t * (3 - 2 * t);
const num = n => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, '\u202f');
const plural = (n, one, many = one + 's') => `${num(n)} ${n === 1 ? one : many}`;
const LEAD = 5;                                   // every lead line of the site has this weight
const calmMotion = matchMedia('(prefers-reduced-motion: reduce)');
const solidGlass = matchMedia('(prefers-reduced-transparency: reduce)');
const day = () => document.documentElement.dataset.theme === 'light';
const BOTS = new Set([...D.ladder, ...D.unranked].filter(p => p.bot).map(p => p.name));

/* ---------- geometry: every pane is a polygon, every cut a straight line ---------- */
const V = (top, bottom, h) => [[top, 0], [bottom, h]];               // a line that runs down
const H = (left, right, w) => [[0, left], [w, right]];               // a line that runs across
const side = (l, p) => (l[1][0] - l[0][0]) * (p[1] - l[0][1]) - (l[1][1] - l[0][1]) * (p[0] - l[0][0]);
function clip(poly, line, s) {
  const out = [];
  for (let i = 0; i < poly.length; i++) {
    const a = poly[i], b = poly[(i + 1) % poly.length], da = side(line, a) * s, db = side(line, b) * s;
    if (da >= 0) out.push(a);
    if ((da > 0 && db < 0) || (da < 0 && db > 0)) { const t = da / (da - db); out.push([lerp(a[0], b[0], t), lerp(a[1], b[1], t)]); }
  }
  return out;
}
const right = (p, l) => clip(p, l, -1), left = (p, l) => clip(p, l, 1);
const below = (p, l) => clip(p, l, 1), above = (p, l) => clip(p, l, -1);
const rect = (x, y, w, h) => [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
function area(p) { let a = 0; for (let i = 0; i < p.length; i++) { const q = p[(i + 1) % p.length]; a += p[i][0] * q[1] - q[0] * p[i][1]; } return a / 2; }
function centroid(p) {
  let a = 0, x = 0, y = 0;
  for (let i = 0; i < p.length; i++) { const q = p[(i + 1) % p.length], c = p[i][0] * q[1] - q[0] * p[i][1]; a += c; x += (p[i][0] + q[0]) * c; y += (p[i][1] + q[1]) * c; }
  return Math.abs(a) < 1e-6 ? p[0] : [x / (3 * a), y / (3 * a)];
}
function bounds(p) { const x = p.map(v => v[0]), y = p.map(v => v[1]); return [Math.min(...x), Math.min(...y), Math.max(...x), Math.max(...y)]; }
function spanAt(p, y) {
  let a = Infinity, b = -Infinity;
  for (let i = 0; i < p.length; i++) {
    const u = p[i], v = p[(i + 1) % p.length];
    if ((u[1] <= y && v[1] >= y) || (u[1] >= y && v[1] <= y)) {
      const xs = u[1] === v[1] ? [u[0], v[0]] : [lerp(u[0], v[0], (y - u[1]) / (v[1] - u[1]))];
      for (const x of xs) { a = Math.min(a, x); b = Math.max(b, x); }
    }
  }
  return a > b ? null : [a, b];
}
function inner(p, y0, y1, pad = 0) {
  let l = -Infinity, r = Infinity;
  for (let i = 0; i <= 6; i++) { const s = spanAt(p, lerp(y0, y1, i / 6)); if (s) { l = Math.max(l, s[0]); r = Math.min(r, s[1]); } }
  return [l + pad, r - pad];
}
/* the biggest upright box of a pane that no slanted edge cuts */
function safe(p, pad = 0) { const b = bounds(p), m = (b[1] + b[3]) / 2, y0 = Math.max(...p.filter(q => q[1] < m).map(q => q[1])), y1 = Math.min(...p.filter(q => q[1] >= m).map(q => q[1])), [x0, x1] = inner(p, y0 + 1, y1 - 1, pad); return [x0, y0 + pad, x1, y1 - pad]; }
function triangles(p) {
  const v = area(p) < 0 ? [...p].reverse() : [...p], out = [];
  const cr = (a, b, c) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
  let guard = 200;
  while (v.length > 3 && guard--) {
    let cut = false;
    for (let i = 0; i < v.length; i++) {
      const a = v[(i + v.length - 1) % v.length], b = v[i], c = v[(i + 1) % v.length];
      if (cr(a, b, c) <= 0) { if (Math.abs(cr(a, b, c)) < 1e-7) { v.splice(i, 1); cut = true; break; } continue; }
      if (v.some(q => q !== a && q !== b && q !== c && cr(a, b, q) >= 0 && cr(b, c, q) >= 0 && cr(c, a, q) >= 0)) continue;
      out.push(a, b, c); v.splice(i, 1); cut = true; break;
    }
    if (!cut) break;
  }
  if (v.length >= 3) for (let i = 1; i < v.length - 1; i++) out.push(v[0], v[i], v[i + 1]);
  return out;
}

/* ---------- 2 the glass ---------- */
const lin = h => { const n = parseInt(h.slice(1), 16); return [n >> 16, (n >> 8) & 255, n & 255].map(c => { c /= 255; return c <= .04045 ? c / 12.92 : ((c + .055) / 1.055) ** 2.4; }); };
const hexOf = c => '#' + c.map(x => Math.round(255 * clamp(x <= .0031308 ? x * 12.92 : 1.055 * x ** (1 / 2.4) - .055)).toString(16).padStart(2, '0')).join('');
const mixHex = (a, b, t) => { const p = lin(a), q = lin(b); return hexOf(p.map((x, i) => lerp(x, q[i], t))); };

/* What each glass is. `a` to `b` is its colour with a full light behind it. tex: 0 blown, 1 opal, 2 reeded, 3 hammered. */
const GLASS = {
  yellow: { a: '#FFD45E', b: '#F2A324', tex: 0 },
  honey: { a: '#F0A93A', b: '#B4650F', tex: 0 },
  opal: { a: '#FBF7EC', b: '#D3DDDB', tex: 1 },
  milk: { a: '#E4E4DC', b: '#A9B7B8', tex: 1 },
  green: { a: '#74DCC2', b: '#2FA898', tex: 0 },
  bottle: { a: '#1FA08F', b: '#0A5757', tex: 3 },
  ruby: { a: '#CC1735', b: '#930A24', tex: 0 },
  wine: { a: '#9A1230', b: '#4C0819', tex: 3 },
  copper: { a: '#E0875A', b: '#A9512B', tex: 0 },
  steel: { a: '#C3D1D4', b: '#7F979D', tex: 2 },
  grey: { a: '#6A7378', b: '#363C40', tex: 3 },
  smoke: { a: '#282C30', b: '#15181B', tex: 3, dayA: '#F4F3EE', dayB: '#DDE2E0', dayTex: 1 },
  dusk: { a: '#282C30', b: '#15181B', tex: 3, dayA: '#5D696D', dayB: '#3C464A' },
  sel: { a: '#EDE9DD', b: '#CDD5D2', tex: 1, dayA: '#2B3135', dayB: '#15191C' },          // the chosen one: a neutral inversion
  clear: { a: '#20262A', b: '#121619', tex: 0, dayA: '#CFD9DA', dayB: '#B7C5C8' },
  night: { a: '#1B1E21', b: '#0E1012', tex: 0, dayA: '#2C3236', dayB: '#1A1E21' },
};
const Glass = (() => {
  const cv = document.createElement('canvas');
  const gl = cv.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: true, preserveDrawingBuffer: true });
  if (!gl) return { ok: false };
  const vs = `#version 300 es
in vec2 a; uniform vec2 uR; uniform vec4 uM; out vec2 p;
void main(){ p=a; vec2 q=a*uM.xy+uM.zw; gl_Position=vec4(q/uR*vec2(2.,-2.)+vec2(-1.,1.),0.,1.); }`;
  const common = `#version 300 es
precision highp float;
uniform vec2 uV[16]; uniform int uN; uniform float uSeed;
in vec2 p; out vec4 o;
float h21(vec2 q){ vec3 r=fract(vec3(q.xyx)*.1031); r+=dot(r,r.yzx+33.33); return fract((r.x+r.y)*r.z); }
vec2 h22(vec2 q){ return vec2(h21(q),h21(q+17.7)); }
float vn(vec2 q){ vec2 i=floor(q),f=fract(q); f=f*f*f*(f*(f*6.-15.)+10.);
  return mix(mix(h21(i),h21(i+vec2(1,0)),f.x),mix(h21(i+vec2(0,1)),h21(i+vec2(1,1)),f.x),f.y); }
float fbm(vec2 q){ float a=.5,s=0.; for(int i=0;i<4;i++){ s+=a*vn(q); q=mat2(1.6,1.2,-1.2,1.6)*q+7.3; a*=.5; } return s; }
float fbm2(vec2 q){ return .62*vn(q)+.28*vn(q*2.1+3.7)+.10*vn(q*4.3+9.1); }
float poly(vec2 q){ float d=dot(q-uV[0],q-uV[0]); float s=1.; int j=uN-1;
  for(int i=0;i<uN;i++){ vec2 e=uV[j]-uV[i], w=q-uV[i]; vec2 b=w-e*clamp(dot(w,e)/max(dot(e,e),1e-6),0.,1.); d=min(d,dot(b,b));
    bvec3 c=bvec3(q.y>=uV[i].y,q.y<uV[j].y,e.x*w.y>e.y*w.x); if(all(c)||all(not(c))) s=-s; j=i; }
  return s*sqrt(d); }`;
  const fsGlass = common + `
uniform vec3 uA,uB; uniform vec4 uG,uL; uniform float uAmb,uCalm,uSky,uAlpha,uBlow; uniform int uTex; uniform vec3 uCore;
float wave(vec2 q){
  if(uTex==2) return .5+.32*sin(q.x*.80)+.25*vn(q*.02);
  if(uTex==3){ return .16*vn(q*.30)+.10*vn(q*.62+5.)+.55*fbm2(q*.011); }
  return fbm2(vec2(q.x*.0165,q.y*.0042)+1.1*vn(q*.004));
}
void main(){
  float c=cos(uBlow),s=sin(uBlow); vec2 q=mat2(c,-s,s,c)*p+uSeed*vec2(37.1,91.7);
  float edge=-poly(p);
  float w0=wave(q); vec2 n=vec2(wave(q+vec2(1.5,0))-w0,wave(q+vec2(0,1.5))-w0);
  float live=1.-uCalm;
  vec2 pr=p+n*(uTex==0?900.:uTex==3?90.:150.)*(.35+.65*live);
  float g=clamp(dot(pr-uG.xy,uG.zw-uG.xy)/max(dot(uG.zw-uG.xy,uG.zw-uG.xy),1.),0.,1.);
  g=clamp(g+(fbm2(q*vec2(.0125,.0032)+3.1)-.5)*.9*(.3+.7*live),0.,1.);
  vec3 T=mix(uA,uB,g);
  float streak=.7*(fbm2(vec2(q.x*.030,q.y*.0030)+1.6*vn(q*.0035))-.5)+.3*(vn(vec2(q.x*.16,q.y*.006))-.5);
  float dens=1.+streak*(uTex==0?1.35:.7)*(.25+.75*live);
  T=pow(max(T,vec3(.0008)),vec3(dens));
  if(uTex==1){ vec2 u=q*.0075; float k=fbm(u+vec2(fbm(u*1.7+4.),fbm(u*1.7-8.))*1.9); T*=1.+(k-.47)*(.62*live+.12); T=mix(T,T*vec3(.93,.985,1.03),smoothstep(.35,.7,k)); }
  float dl=length(pr-uL.xy)/max(uL.z,1.);
  float lamp=exp(-dl*dl*1.6);
  float I=uAmb+uL.w*lamp;
  vec3 col=T*I+uCore*uL.w*lamp*lamp*.5;
  float sh=dot(n,vec2(-.7,-.7))*(uTex==0?30.:uTex==1?5.:uTex==2?1.6:3.6);
  col*=1.+clamp(sh,-.5,.7)*(.15+.85*live)*(uTex==2?.5:.8);
  if(uSky>0.){ float r=smoothstep(.2,.9,.5+.5*sin((p.x*.55+p.y+n.x*900.)*.008+uSeed)); col+=vec3(.30,.36,.39)*uSky*(.35+.65*r)*(1.+sh*.6); }
  /* seeds: air caught while the glass was blown */
  if(uTex<2){ for(int k=0;k<2;k++){ float cs=k==0?46.:21.; vec2 sg=q/cs+float(k)*9.; vec2 id=floor(sg); vec2 rn=h22(id); float on=step(k==0?.90:.95,h21(id+3.3));
    vec2 dv=(fract(sg)-.2-.6*rn)*cs; float len=1.2+2.6*rn.x; dv.y/=len; float rr=(k==0?1.7:.9)*(.6+.7*rn.y); float dd=length(dv);
    float ring=smoothstep(rr+.8,rr,dd)-smoothstep(rr-.2,rr-1.2,dd)*.75; float lit=dot(normalize(dv+1e-4),vec2(-.6,-.8));
    col*=1.+on*ring*(lit>0.?.5:-.34)*(.3+.7*live); } }
  /* the thick rim and the dirt that gathers along the lead */
  col*=mix(.70,1.,smoothstep(1.,9.,edge))*mix(.86,1.,smoothstep(0.,70.,edge));
  col+=T*(uAmb*.5+uL.w*lamp)*.26*exp(-pow((edge-4.)/1.2,2.));
  col*=1.+(h21(floor(p*2.)+uSeed)-.5)*.10;
  col=mix(col,vec3(.80)+.2*(1.-exp(-(col-.80)/.2)),step(.80,col));
  col=clamp(col,0.,1.);
  col=mix(col*12.92,1.055*pow(col,vec3(1./2.4))-.055,step(.0031308,col));
  o=vec4(col*uAlpha,uAlpha);
}`;
  /* a pane's patch of light on the floor: the same polygon, softer the farther it falls */
  const fsPatch = common + `
uniform vec3 uA; uniform vec4 uL; uniform float uAlpha; uniform float uSoft0,uSoft1,uFar; uniform int uAdd;
void main(){ float far=clamp(p.y/uFar,0.,1.); float soft=mix(uSoft0,uSoft1,far);
  float d=-poly(p); float a=smoothstep(-soft,soft*.7,d);
  float caust=.70+.60*fbm(vec2(p.x*.018,p.y*.006)+uSeed);
  a*=caust*uAlpha*pow(1.-far,1.25)*smoothstep(0.,14.,p.y);
  vec3 c=mix(uA*12.92,1.055*pow(uA,vec3(1./2.4))-.055,step(.0031308,uA));
  a+= (h21(p)-.5)*.012*step(.002,a);
  o=uAdd==1?vec4(c*a,a*.9):vec4(c*a,a);
}`;
  const make = fs => {
    const pr = gl.createProgram();
    for (const [t, s] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]]) {
      const sh = gl.createShader(t); gl.shaderSource(sh, s); gl.compileShader(sh);
      if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(sh));
      gl.attachShader(pr, sh);
    }
    gl.bindAttribLocation(pr, 0, 'a'); gl.linkProgram(pr);
    if (!gl.getProgramParameter(pr, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(pr));
    const u = {}; return { pr, u: n => u[n] ??= gl.getUniformLocation(pr, n) };
  };
  const pg = make(fsGlass), pp = make(fsPatch);
  const buf = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, buf); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  const begin = (w, h, dpr) => {
    const W = Math.ceil(w * dpr), Hh = Math.ceil(h * dpr);
    if (cv.width < W || cv.height < Hh) { cv.width = Math.max(cv.width, W); cv.height = Math.max(cv.height, Hh); }
    gl.viewport(0, cv.height - Hh, W, Hh); gl.disable(gl.SCISSOR_TEST); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT);
    return [W, Hh];
  };
  const put = (P, v, verts, seed) => {
    const f = new Float32Array(32); v.slice(0, 16).forEach((q, i) => { f[2 * i] = q[0]; f[2 * i + 1] = q[1]; });
    gl.uniform2fv(P.u('uV'), f); gl.uniform1i(P.u('uN'), Math.min(16, v.length)); gl.uniform1f(P.u('uSeed'), seed);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(verts.flat()), gl.STREAM_DRAW); gl.drawArrays(gl.TRIANGLES, 0, verts.length);
  };
  return {
    ok: true, cv,
    panes(w, h, dpr, list) {
      const [W, Hh] = begin(w, h, dpr); gl.useProgram(pg.pr); gl.disable(gl.BLEND);
      gl.uniform2f(pg.u('uR'), w, h); gl.uniform4f(pg.u('uM'), 1, 1, 0, 0);
      for (const q of list) {
        const b = q.box ?? bounds(q.v), an = q.angle ?? 1.2, cx = (b[0] + b[2]) / 2, cy = (b[1] + b[3]) / 2, r = (Math.abs(Math.cos(an)) * (b[2] - b[0]) + Math.abs(Math.sin(an)) * (b[3] - b[1])) / 2;
        gl.uniform3fv(pg.u('uA'), q.A); gl.uniform3fv(pg.u('uB'), q.B);
        gl.uniform4f(pg.u('uG'), cx - Math.cos(an) * r, cy - Math.sin(an) * r, cx + Math.cos(an) * r, cy + Math.sin(an) * r);
        gl.uniform4f(pg.u('uL'), ...(q.light ?? [cx, cy, 100, 0])); gl.uniform3fv(pg.u('uCore'), q.core ?? [0, 0, 0]);
        gl.uniform1f(pg.u('uAmb'), q.amb ?? 1); gl.uniform1f(pg.u('uCalm'), q.calm ?? 0); gl.uniform1f(pg.u('uSky'), q.sky ?? 0);
        gl.uniform1f(pg.u('uAlpha'), q.alpha ?? 1); gl.uniform1f(pg.u('uBlow'), q.blow ?? ((q.seed ?? 0) * 2.399 % .5 - .25)); gl.uniform1i(pg.u('uTex'), q.tex ?? 0);
        put(pg, q.v, triangles(q.v), q.seed ?? 0);
      }
      return [W, Hh];
    },
    patches(w, h, dpr, list, add) {
      const [W, Hh] = begin(w, h, dpr); gl.useProgram(pp.pr); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, add ? gl.ONE : gl.ONE_MINUS_SRC_ALPHA);
      gl.uniform2f(pp.u('uR'), w, h); gl.uniform4f(pp.u('uM'), 1, 1, 0, 0); gl.uniform1i(pp.u('uAdd'), add ? 1 : 0); gl.uniform1f(pp.u('uFar'), h);
      gl.uniform1f(pp.u('uSoft0'), 7); gl.uniform1f(pp.u('uSoft1'), 95);
      for (const q of list) {
        const b = bounds(q.v), m = 110; gl.uniform3fv(pp.u('uA'), q.A); gl.uniform1f(pp.u('uAlpha'), q.alpha);
        const r = rect(b[0] - m, b[1] - m, b[2] - b[0] + 2 * m, b[3] - b[1] + 2 * m); put(pp, q.v, triangles(r), q.seed ?? 0);
      }
      return [W, Hh];
    },
  };
})();

/* a pane of a named glass; `lit` 0…1 is how much light stands behind it */
let seedCount = 0;
function pane(v, glass, lit = 0, o = {}) {
  const g = typeof glass === 'string' ? GLASS[glass] : glass, d = day(), self = g.dayA !== undefined;
  const A = lin(d && g.dayA || g.a), B = lin(d && g.dayB || g.b), b = bounds(v), w = b[2] - b[0], h = b[3] - b[1];
  const q = { v, A, B, mute: glass === 'dusk' || glass === 'night', tex: d && g.dayTex !== undefined ? g.dayTex : g.tex, seed: o.seed ?? (seedCount = (seedCount + 1) % 97), angle: o.angle, calm: o.calm ?? 0, box: o.box, blow: o.blow, alpha: o.alpha };
  if (self) { q.amb = o.amb ?? 1; q.sky = d ? .06 : .012; q.light = [b[0] + w * .3, b[1], Math.max(w, h) * .8, d ? .05 : .5 + lit]; }
  else {
    q.amb = o.amb ?? lerp(d ? .07 : .06, .70, lit); q.sky = d ? .115 * (1 - lit) : .014 * (1 - lit);
    q.light = o.light ? [...o.light, lit * (o.power ?? .55)] : [b[0] + w * .5, b[1] + h * .55, Math.max(w, h) * .62, lit * (o.power ?? .55)];
    q.core = glass === 'ruby' ? [.05 * lit, 0, 0] : [.16 * lit, .15 * lit, .12 * lit]; if (glass === 'ruby') q.light[3] *= .55;
  }
  return q;
}
function paint(canvas, w, h, list, leads, o = {}) {
  const dpr = Math.min(devicePixelRatio || 1, 2), W = Math.max(1, Math.ceil(w * dpr)), Hh = Math.max(1, Math.ceil(h * dpr));
  if (canvas.width !== W) canvas.width = W; if (canvas.height !== Hh) canvas.height = Hh;
  const c = canvas.getContext('2d'); c.setTransform(1, 0, 0, 1, 0, 0); c.clearRect(0, 0, W, Hh);
  if (o.layers) { for (const [ps, ls] of o.layers) { layer(c, w, h, dpr, ps); drawLead(c, ls, o.lead ?? LEAD); c.setTransform(1, 0, 0, 1, 0, 0); } return c; }
  layer(c, w, h, dpr, list); drawLead(c, leads ?? list.map(q => q.v), o.lead ?? LEAD);
  return c;
}
function layer(c, w, h, dpr, list) {
  const W = Math.max(1, Math.ceil(w * dpr)), Hh = Math.max(1, Math.ceil(h * dpr)); list = list.filter(q => q.v.length > 2 && Math.abs(area(q.v)) > 3);
  if (Glass.ok && !solidGlass.matches) { Glass.panes(w, h, dpr, list); c.drawImage(Glass.cv, 0, 0, W, Hh, 0, 0, W, Hh); c.scale(dpr, dpr); }
  else {
    c.scale(dpr, dpr);
    for (const q of list) {
      const b = bounds(q.v), g = c.createLinearGradient(b[0], b[1], b[2] * .4 + b[0] * .6, b[3]), I = q.amb + (q.light?.[3] ?? 0) * .3, sky = (q.sky ?? 0) * .3;
      g.addColorStop(0, hexOf(q.A.map(x => x * I + sky))); g.addColorStop(1, hexOf(q.B.map(x => x * I + sky)));
      c.fillStyle = g; trace(c, q.v); c.fill();
    }
  }
}
/* the largest size at which a box of text stays clear of every lead line, as near the middle as it can */
function fitText(p, box, max, min, gap = 7) {
  const b = bounds(p), c = centroid(p), inside = (x, y, w, h) => { for (let i = 0; i < 5; i++) { const s = spanAt(p, y - h / 2 + h * i / 4); if (!s || x - w / 2 < s[0] + gap || x + w / 2 > s[1] - gap) return false; } return y - h / 2 > b[1] + gap && y + h / 2 < b[3] - gap; };
  let top = null, score = 0; const reach = .62 * (b[3] - b[1]);
  for (let size = max; size >= min; size -= .5) { if (size < score) break; const [w, h] = box(size); let best = null, bd = 1e9; for (let i = -8; i <= 8; i++) for (let j = -8; j <= 8; j++) { const x = c[0] + i * (b[2] - b[0]) / 26, y = c[1] + j * (b[3] - b[1]) / 26, q = Math.hypot(x - c[0], (y - c[1]) * 1.4); if (q < bd && inside(x, y, w, h)) { bd = q; best = [x, y]; } } if (best && size * (1 - bd / reach) > score) { score = size * (1 - bd / reach); top = { size, x: best[0], y: best[1], w }; } }
  if (top) return top;
  return { size: min, x: c[0], y: c[1], w: box(min)[0] };
}
const trace = (c, v) => { c.beginPath(); v.forEach((p, i) => i ? c.lineTo(...p) : c.moveTo(...p)); c.closePath(); };
function drawLead(c, polys, w) {
  const d = day(); c.lineJoin = 'miter'; c.miterLimit = 3; c.lineCap = 'butt';
  const pass = (width, style, dx = 0, dy = 0) => { c.save(); c.translate(dx, dy); c.lineWidth = width; c.strokeStyle = style; for (const v of polys) { if (v.length < 2) continue; if (v.open) { c.beginPath(); v.forEach((p, i) => i ? c.lineTo(...p) : c.moveTo(...p)); } else trace(c, v); c.stroke(); } c.restore(); };
  pass(w, d ? '#1f2427' : '#050607'); pass(w * .56, d ? '#343a3e' : '#15181a'); pass(Math.max(.5, w * .13), d ? '#7d878b' : '#454d52', -w * .12, -w * .16);
}

/* ---------- 3 emblems and marks: vector artwork, one silhouette ---------- */
const TIERS = ['unranked', 'bronze', 'silver', 'gold', 'platinum'];
const TIER_NAME = { unranked: 'Unranked', bronze: 'Bronze', silver: 'Silver', gold: 'Gold', platinum: 'Platinum' };
const FACET = {                                   // light side, middle, shadow side · rondel ground, figure
  unranked: { f: ['#93A1A6', '#6C797E', '#4C575C'], g: ['#59656A', '#39434A'], fig: '#A9B6BA' },
  bronze: { f: ['#F2A77A', '#B9603A', '#6E301A'], g: ['#7A371E', '#4A1D0F'], fig: '#FFC59B' },
  silver: { f: ['#E3ECEE', '#92A7AE', '#4F636B'], g: ['#5B7078', '#34464D'], fig: '#F1F7F8' },
  gold: { f: ['#FFE48A', '#EFA828', '#96590B'], g: ['#A8650F', '#653A05'], fig: '#FFE9A0' },
  platinum: { f: ['#FFFFFF', '#CFE0E4', '#7E98A4'], g: ['#33505E', '#16272F'], fig: '#FFFFFF' },
};
let uid = 0;
const P2 = n => n.map(v => v.toFixed(2)).join(' ');
function emblem(tier, size, o = {}) {
  const id = 'e' + (++uid), lvl = TIERS.indexOf(tier), c = FACET[tier], cx = 50, cy = 58, R = size < 26 ? 27 : 26;
  const detail = size >= 56 ? 3 : size >= 26 ? 2 : 1;
  const lw = clamp(size * .036, size < 26 ? 1 : 1.25, 4.6) * 116 / size;
  const node = k => [[50, 0], [75, 29], [100, 58], [75, 87], [50, 116], [25, 87], [0, 58], [25, 29]][(k + 8) % 8];
  const ang = k => { const n = node(k); return Math.atan2(n[1] - cy, n[0] - cx); };
  const on = (k, r = R) => [cx + r * Math.cos(ang(k)), cy + r * Math.sin(ang(k))];
  const inset = (k, s) => { const n = node(k); return [cx + (n[0] - cx) * s, cy + (n[1] - cy) * s]; };
  let defs = '', fills = '', leads = '', glow = '';
  const shade = (x, y) => { const l = Math.hypot(x - cx, y - cy) || 1; return clamp(.5 - .62 * ((x - cx) * -.55 + (y - cy) * -.83) / l); };   // 0 light … 1 shadow
  const tone = (t, pal = c.f) => t < .5 ? mixHex(pal[0], pal[1], t * 2) : mixHex(pal[1], pal[2], t * 2 - 1);
  const grad = (p, q, a, b) => { const g = id + 'g' + (defs.length); defs += `<linearGradient id="${g}" gradientUnits="userSpaceOnUse" x1="${p[0].toFixed(1)}" y1="${p[1].toFixed(1)}" x2="${q[0].toFixed(1)}" y2="${q[1].toFixed(1)}"><stop stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient>`; return `url(#${g})`; };
  const add = (d, fill, extra = '') => { fills += `<path d="${d}" fill="${fill}"${extra}/>`; leads += d; };
  const cuts = [[], [0, 4], [0, 2, 4, 6], [0, 1, 2, 3, 4, 5, 6, 7], [0, 1, 2, 3, 4, 5, 6, 7]][lvl].filter(() => detail > 1);   // at 16 px only the glass and the figure are left
  const rim = lvl === 4 && detail > 1 ? .79 : 1;
  /* the ring of facets between the straight edge and the rondel */
  if (!cuts.length) add(`M50 0L100 58L50 116L0 58ZM${cx - R} ${cy}a${R} ${R} 0 1 0 ${2 * R} 0a${R} ${R} 0 1 0 ${-2 * R} 0Z`, grad([18, 10], [82, 106], c.f[0], c.f[lvl ? 1 : 2]), ` fill-rule="evenodd"${lvl ? '' : ' fill-opacity=".62"'}`);
  cuts.forEach((k, i) => {
    const e = cuts[(i + 1) % cuts.length], end = e <= k ? e + 8 : e, outer = [];
    for (let m = k; m <= end; m++) outer.push(inset(m, rim));
    const mid = inset((k + end) / 2 % 1 ? Math.floor((k + end) / 2) : (k + end) / 2, .8), m2 = (k + end) % 2 ? [(node(k)[0] + node(end)[0]) / 2, (node(k)[1] + node(end)[1]) / 2] : mid;
    let t = shade(...m2); if (lvl > 2) t = clamp(t + (i % 2 ? .20 : -.14)); if (lvl === 1) t = i ? .30 : .74;
    add(`M${outer.map(P2).join('L')}L${P2(on(end))}A${R} ${R} 0 0 0 ${P2(on(k))}Z`, grad(outer[0], on(end), tone(clamp(t - .22)), tone(clamp(t + .2))));
    if (o.live && lvl === 4 && detail === 3) glow += `<path class="chase" style="animation-delay:${(-i * .75).toFixed(2)}s" d="M${outer.map(P2).join('L')}L${P2(on(end))}A${R} ${R} 0 0 0 ${P2(on(k))}Z" fill="#fff"/>`;
  });
  if (rim < 1) for (let k = 0; k < 8; k++) {
    const q = [inset(k, 1), inset(k + 1, 1), inset(k + 1, rim), inset(k, rim)], m = [(q[0][0] + q[1][0]) / 2, (q[0][1] + q[1][1]) / 2];
    const spark = { 0: ['#FFD766', '#E99B1E'], 3: ['#E8345018', '#A30E2B'], 5: ['#4FC7AE', '#137F78'] }[k];
    const t = clamp(shade(...m) + (k % 2 ? .12 : -.1));
    add(`M${q.map(P2).join('L')}Z`, spark ? grad(q[0], q[1], k === 3 ? '#E23650' : spark[0], spark[1]) : grad(q[0], q[1], tone(clamp(t - .2)), tone(clamp(t + .15))));
  }
  /* the rondel; its figure gains sides with every tier: chord, triangle, square, star */
  const rg = id + 'r'; defs += `<radialGradient id="${rg}" cx=".38" cy=".3" r=".85"><stop stop-color="${c.g[0]}"/><stop offset="1" stop-color="${c.g[1]}"/></radialGradient>`;
  const ring = r => `M${cx - r} ${cy}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0Z`;
  const ngon = (n, r, off) => Array.from({ length: n }, (_, i) => [cx + r * Math.cos(off + i * 2 * Math.PI / n), cy + r * Math.sin(off + i * 2 * Math.PI / n)]);
  add(ring(R), `url(#${rg})`, lvl ? '' : ' fill-opacity=".55"');
  const fig = grad([cx - R * .6, cy - R], [cx + R * .6, cy + R], c.fig, c.f[1]);
  if (lvl === 1) add(`M${cx - R} ${cy}A${R} ${R} 0 0 1 ${cx + R} ${cy}Z`, fig);
  if (lvl === 2) add(`M${ngon(3, R, -Math.PI / 2).map(P2).join('L')}Z`, fig);
  if (lvl === 3) { add(`M${ngon(4, R, -Math.PI / 2).map(P2).join('L')}Z`, fig); if (detail === 3) { leads += `M${cx} ${cy - R}V${cy + R}`; fills += `<path d="M${cx} ${cy - R}L${cx + R} ${cy}L${cx} ${cy + R}Z" fill="${c.f[2]}" fill-opacity=".45"/>`; } }
  if (lvl === 4) {
    const a = ngon(8, R, -Math.PI / 2), b = ngon(8, R * (detail === 1 ? .42 : .5), -Math.PI / 2 + Math.PI / 8), pts = [];
    const n = detail === 1 ? 4 : 8, big = ngon(n, R, -Math.PI / 2), small = ngon(n, R * (n === 4 ? .42 : .52), -Math.PI / 2 + Math.PI / n);
    for (let i = 0; i < n; i++) pts.push(big[i], small[i]);
    if (detail < 3) add(`M${pts.map(P2).join('L')}Z`, fig);
    else {
      let star = '', sl = '';
      for (let i = 0; i < n; i++) {
        const s0 = small[(i + n - 1) % n], s1 = small[i];
        star += `<path d="M${P2(big[i])}L${P2([cx, cy])}L${P2(s0)}Z" fill="#fff"/><path d="M${P2(big[i])}L${P2(s1)}L${P2([cx, cy])}Z" fill="${mixHex('#9DB8C2', '#DCE9EC', (i % 4) / 4)}"/>`;
        sl += `M${P2(big[i])}L${P2(s1)}L${P2(big[(i + 1) % n])}`;
      }
      fills += `<g${o.live ? ' class="turn"' : ''}>${star}</g>`; fills += `<path class="${o.live ? 'turn' : ''}" d="${sl}" fill="none" stroke="#0d1114" stroke-width="${(lw * .55).toFixed(2)}"/>`;
      const core = ngon(8, R * .24, 0); fills += `<path d="M${core.map(P2).join('L')}Z" fill="#D81C3A" stroke="#0d1114" stroke-width="${(lw * .5).toFixed(2)}"/>`;
    }
  }
  const label = o.label === false ? 'aria-hidden="true"' : `role="img" aria-label="${TIER_NAME[tier]}"`;
  return `<svg class="emblem" ${label} width="${(size * 100 / 116).toFixed(1)}" height="${size}" viewBox="${-lw / 2} ${-lw / 2} ${100 + lw} ${116 + lw}"><defs>${defs}</defs>${fills}${glow}` +
    `<path d="${leads}" fill="none" stroke="#fff" stroke-opacity=".34" stroke-width="${(lw * 1.7).toFixed(2)}" stroke-linejoin="round" style="mix-blend-mode:soft-light"/>` +
    `<path d="${leads}" fill="none" stroke="${o.lead ?? 'var(--lead)'}" stroke-width="${lw.toFixed(2)}" stroke-linejoin="round"/>` +
    (detail > 1 ? `<path d="${leads}" fill="none" stroke="#8b969c" stroke-opacity=".6" stroke-width="${(lw * .16).toFixed(2)}" transform="translate(${-lw * .16} ${-lw * .2})"/>` : '') + `</svg>`;
}
/* a person's head is round, a bot's is square; both sit in a rondel */
const mark = (bot, size = 20, o = {}) => `<svg class="mark" width="${size}" height="${size}" viewBox="0 0 24 24" ${o.quiet ? 'aria-hidden="true"' : `role="img" aria-label="${bot ? 'bot' : 'player'}"`} fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10.4"/>` +
  (bot ? '<path d="M7.6 5.9h8.8v7.4H7.6zM7.6 13.3v8M16.4 13.3v8"/><path d="M10.2 8.6v2M13.8 8.6v2" stroke-width="1.7"/>' : '<circle cx="12" cy="9" r="3.9"/><path d="M9.1 11.8 4.4 19M14.9 11.8 19.6 19"/>') + '</svg>';
const botMark = (name, s) => BOTS.has(name) ? `<span class="bot">${mark(true, s)}<span class="sr">bot</span></span>` : '';

/* ---------- 4 the window that navigates ---------- */
const RULES = Object.values(D.rule_counts).reduce((a, b) => a + b, 0);
const SECT = [
  { id: 'lobby', name: 'Lobby', glass: 'yellow', note: `${D.server.online} online`, share: [.505, .185, .17, .14] },
  { id: 'ladder', name: 'Ladders', glass: 'opal', note: `${D.ladders.filter(l => l.live).length} open`, share: [.175, .515, .17, .14] },
  { id: 'griffin', name: 'Library', glass: 'green', note: `${num(RULES)} rules`, share: [.17, .185, .505, .14] },
  { id: 'servers', name: 'Servers', glass: 'ruby', note: `${D.servers.length} known`, share: [.19, .22, .21, .38] },
  { id: 'news', name: 'News', glass: 'milk', note: '19 December', share: [.19, .22, .21, .38] },
];
const EVEN = [.25, .28, .26, .21];
const Win = {
  el: null, cv: null, w: {}, goal: {}, hot: {}, H: 520, h0: 64, active: 'lobby', ref: {}, geo: null, raf: 0, wide: true,
  init() {
    this.el = $('#window'); this.cv = $('#glass');
    $('#nav').innerHTML = SECT.map(s => `<a href="#${s.id}" data-s="${s.id}"><span class="name">${s.name}</span><span class="note">${esc(s.note)}</span></a>`).join('') + '<span class="name big" aria-hidden="true"></span>';
    $('#transom').innerHTML = `<a class="host" href="#lobby">${esc(D.server.name)}</a><div class="theme" role="group" aria-label="Light">${['auto', 'dark', 'light'].map(t => `<button type="button" data-t="${t}">${t[0].toUpperCase() + t.slice(1)}</button>`).join('')}</div>`;
    $$('#transom button').forEach(b => b.onclick = () => setTheme(b.dataset.t));
    for (const s of [...SECT, { id: 'kit' }]) { this.w[s.id] = this.goal[s.id] = 0; this.hot[s.id] = 0; }
    $$('#nav a').forEach(a => { const s = a.dataset.s, set = v => () => { this.hotGoal = { ...this.hotGoal, [s]: v }; this.go(); }; a.onpointerenter = set(1); a.onpointerleave = set(0); a.onfocus = set(1); a.onblur = set(0); });
    this.hotGoal = {};
    addEventListener('scroll', () => this.go(), { passive: true });
  },
  measure() {
    const p = document.createElement('span'); p.className = 'name'; p.style.cssText = 'position:absolute;visibility:hidden;font-size:100px;white-space:nowrap;width:auto'; $('#nav').append(p);
    for (const n of [...SECT.map(s => s.name), 'Kit', 'The kit']) { p.textContent = n; this.ref[n] = p.getBoundingClientRect().width / 100; } p.remove();
  },
  size() {
    const vw = document.documentElement.clientWidth, vh = innerHeight; this.wide = vw >= 860;
    this.H = Math.round(this.wide ? clamp(vh * .62, 460, 610) : clamp(vh * .60, 440, 540)); this.h0 = this.wide ? 60 : 52;
    document.documentElement.style.setProperty('--H', this.H + 'px'); document.documentElement.style.setProperty('--h0', this.h0 + 'px');
  },
  activate(id, jump) {
    this.active = id; for (const k in this.goal) this.goal[k] = k === id ? 1 : 0;
    if (jump || calmMotion.matches) for (const k in this.w) this.w[k] = this.goal[k];
    $$('#nav a').forEach(a => a.dataset.s === id ? a.setAttribute('aria-current', 'page') : a.removeAttribute('aria-current'));
    this.go(true); Floor.draw();
  },
  go() { if (!this.raf) this.raf = requestAnimationFrame(t => this.frame(t)); },
  frame(t) {
    this.raf = 0; let moving = false; const dt = Math.min(50, t - (this.t ?? t)) || 16; this.t = t;
    for (const [cur, goal, sp] of [[this.w, this.goal, 6.5], [this.hot, this.hotGoal, 9]]) for (const k in cur) {
      const g = goal[k] ?? 0, d = g - cur[k]; if (Math.abs(d) < .003 || calmMotion.matches) cur[k] = g; else { cur[k] += d * (1 - Math.exp(-sp * dt / 1000)); moving = true; }
    }
    this.draw(); if (moving) this.go(); else this.t = undefined;
  },
  draw() {
    const W = document.documentElement.clientWidth, h = Math.max(this.h0, this.H - scrollY), f = clamp((this.H - h) / (this.H - this.h0));
    this.el.style.height = h + 'px'; this.el.dataset.fold = f > .55 ? 'band' : 'full';
    const g = this.geo = (this.wide ? composeWide : composeTall)(W, h, f, this.w, this.hot, this.H);
    const key = [W, h, day(), this.active, ...Object.values(this.w), ...Object.values(this.hot)].map(x => typeof x === 'number' ? Math.round(x * 500) : x).join();
    if (key !== this.key) { this.key = key; paint(this.cv, W, h, g.panes, g.panes.map(p => p.v)); this.cv.style.height = h + 'px'; this.cv.style.width = W + 'px'; }
    this.place(W, h, f, g);
  },
  place(W, h, f, g) {
    for (const a of $$('#nav a')) {
      const s = SECT.find(q => q.id === a.dataset.s), n = g.nav[s.id], b = n.hit ? bounds(n.hit) : bounds(n.v), v = n.hit ?? n.v, w = this.w[s.id];
      a.style.cssText = `left:${b[0]}px;top:${b[1]}px;width:${b[2] - b[0]}px;height:${b[3] - b[1]}px;clip-path:polygon(${v.map(p => `${(p[0] - b[0]).toFixed(1)}px ${(p[1] - b[1]).toFixed(1)}px`).join(',')})`;
      const [nm, nt] = a.children; nm.style.cssText = `left:${n.x - b[0]}px;top:${n.y - b[1]}px;font-size:${n.size.toFixed(2)}px`;
      nt.style.cssText = n.note ? `left:${n.note[0] - b[0]}px;top:${n.note[1] - b[1]}px;opacity:${clamp(1 - f * 3) * clamp(1 - w * 2.5)}` : 'display:none';
      if (s.id === 'lobby') {                    // while you queue, the lobby's pane keeps the time, wherever you are
        const away = Win.active !== 'lobby' || f > .5, t = away && Queue.state === 'waiting' || away && Queue.state === 'found' ? Queue.clock : null;
        if (Win.wide) { nm.textContent = s.name; nt.textContent = t ? `${t} ${Queue.state === 'found' ? 'to accept' : 'in the queue'}` : s.note; if (t) nt.style.cssText = f > .5 ? `left:${n.x - b[0] + n.size * Win.ref[s.name] + 16}px;top:${(b[3] - b[1]) / 2 - 9}px;opacity:${clamp(f * 3 - 2)}` : `left:${(n.note?.[0] ?? n.x) - b[0]}px;top:${(n.note?.[1] ?? 0) - b[1]}px;opacity:1`; }
        else { nm.textContent = t ?? s.name; if (t) nm.style.fontSize = n.size * .92 + 'px'; }
        a.classList.toggle('busy', !!t);
      }
      a.classList.toggle('lit', this.active === s.id || this.active === 'kit'); a.classList.toggle('ruby', s.glass === 'ruby');
    }
    const big = $('#nav .big'); if (g.big) { big.style.cssText = `left:${g.big.x}px;top:${g.big.y}px;font-size:${g.big.size}px;opacity:${clamp(1 - f * 2.4)}`; big.textContent = g.big.text; big.classList.toggle('white', this.active === 'servers'); } else big.style.cssText = 'display:none';
    const lit = $('#lit'), L = g.lit; lit.style.cssText = L ? `left:${L[0]}px;top:${L[1]}px;width:${L[2] - L[0]}px;height:${L[3] - L[1]}px;opacity:${clamp(1 - f * 2.6) * clamp(((this.w[this.active] ?? 1) - .7) / .3)};visibility:${f > .36 ? 'hidden' : 'visible'}` : 'display:none';
    lit.classList.toggle('white', this.active === 'servers');
    const T = g.transom, tr = $('#transom'); tr.style.cssText = `opacity:${clamp(1 - f * 4)};visibility:${f > .24 ? 'hidden' : 'visible'}`;
    tr.children[0].style.cssText = `left:${T.name[0]}px;top:0;height:${T.h}px;font-size:${T.name[1]}px`; tr.children[1].style.cssText = `right:${T.right}px;top:0;height:${T.h}px`;
  },
};
/* how far the lamp behind the lit pane reaches: the small panes near it glow */
const spill = (v, c, reach, base) => { const p = centroid(v), d = Math.hypot(p[0] - c[0], (p[1] - c[1]) * 1.3) / reach; return clamp(base + .95 * Math.exp(-d * d)); };

function composeWide(W, h, f, w, hot, H0) {
  const e = smooth(f), T = lerp(56, 0, e), k = clamp(W / 1440, .75, 1.25), panes = [], nav = {};
  const sh = [0, 1, 2, 3].map(i => SECT.reduce((a, s) => a + s.share[i] * (w[s.id] ?? 0), 0) + EVEN[i] * w.kit); const sum = sh.reduce((a, b) => a + b, 0) || 1;
  const c1 = W * sh[0] / sum, c2 = c1 + W * sh[1] / sum, c3 = c2 + W * sh[2] / sum, z = k * lerp(1, .62, e);
  const v = { a: V(0, 40 * z, h), b1: V(c1 - 44 * z, c1 + 14 * z, h), b2: V(c1 + 26 * z, c1 + 30 * z, h), c1: V(c2 + 2 * z, c2 - 58 * z, h), c2: V(c2 + 18 * z, c2 + 16 * z, h), d1: V(c3 - 20 * z, c3 + 4 * z, h), d2: V(c3 + 12 * z, c3 + 36 * z, h) };
  const t = H(T, T, W), lo = H(h - lerp(96, 0, e), h - lerp(38, 0, e), W), all = [[0, 0], [W, 0], [W, h], [0, h]];
  const band = above(below(all, t), lo), top = above(all, t), foot = below(all, lo);
  const secs = { lobby: left(right(band, v.a), v.b1), ladder: left(right(band, v.b2), v.c1), griffin: left(right(band, v.c2), v.d1) };
  const col = right(band, v.d2), sv = clamp((w.servers ?? 0) * .74 + (w.news ?? 0) * .26 + (1 - (w.servers ?? 0) - (w.news ?? 0)) * .52), my = lerp(T, h - lerp(50, 0, e), lerp(sv, .5, e)), m = H(my + 26 * (1 - e) * (c3 / W), my - 8 * (1 - e), W);
  secs.servers = above(col, m); secs.news = below(col, m);
  /* where the lamp stands */
  const lamp = SECT.reduce((a, s) => { const c = centroid(secs[s.id]), q = w[s.id] ?? 0; return [a[0] + c[0] * q, a[1] + c[1] * q, a[2] + q]; }, [0, 0, 0]);
  const c = lamp[2] > .02 ? [lamp[0] / lamp[2], lamp[1] / lamp[2]] : [W / 2, h / 2], reach = lerp(W * .30, W * .30, e) + w.kit * W * .5, R = W * .34;
  let n = 0; const put = (poly, glass, base = .1, o = {}) => { if (poly.length > 2 && Math.abs(area(poly)) > 6) panes.push(pane(poly, glass, o.fix ?? spill(poly, c, reach, base), { seed: ++n * 1.7, ...o })); };
  /* the section panes */
  for (const s of SECT) {
    const p = secs[s.id], l = clamp((w[s.id] ?? 0) * 1 + w.kit), b = bounds(p), glow = Math.max(l, (hot[s.id] ?? 0) * .20);
    const q = pane(p, s.glass, glow, { seed: 5 + s.id.length * 3.3, angle: 1.05, light: [lerp(b[0], b[2], .64), lerp(b[1], b[3], .42), Math.max(b[2] - b[0], (b[3] - b[1]) * .8) * .62], calm: .25 });
    q.name = s.id; q.A0 = q.A; panes.push(q);
    const big = s.id === 'lobby' || s.id === 'ladder' || s.id === 'griffin', pad = lerp(18, 14, e) * k, ph = b[3] - b[1];
    const y0 = b[1] + lerp(big ? 26 * k : 20 * k, 0, e), cap = lerp(lerp(big ? 200 : 84, s.id === 'ladder' ? Math.min(260 * k, (b[3] - b[1]) * .62) : big ? Math.min(250 * k, (b[3] - b[1] - 26 * k - (W < 1240 ? 236 : 206) - (b[0] / W) * -20) / .95) : 210 * k, l * (1 - w.kit)), ph * (big ? .62 : .74), e);
    const [x0, x1] = inner(p, lerp(y0, b[1] + ph * .2, e), lerp(y0 + 70, b[3] - ph * .2, e), pad);
    let size = Math.min((x1 - x0) / Win.ref[s.name], cap); if (e > .5) size = Math.min(size, 40);
    const [xa, xb] = inner(p, lerp(y0, b[1] + ph * .2, e), lerp(y0 + size * .74, b[3] - ph * .2, e), pad); size = Math.min(size, (xb - xa) / Win.ref[s.name]);
    const y = lerp(y0, b[1] + (ph - size * .74) / 2, e), ny = safe(p)[3] - 32, ns = spanAt(p, Math.min(ny + 9, b[3] - 2)) ?? [xa, xb];
    nav[s.id] = { v: p, x: xa, y, size, note: ny > y + size * .74 + 9 || e > .5 ? [Math.max(ns[0] + 14, xa), ny] : null };
  }
  /* slivers between them, cut at uneven heights */
  const sliver = (poly, ys, gl) => { let rest = poly; ys.forEach(([a, tilt], i) => { const yy = lerp(T, h, a), ln = H(yy - tilt * (1 - e), yy + tilt * (1 - e), W); put(above(rest, ln), ...gl[i]); rest = below(rest, ln); }); put(rest, ...gl[ys.length]); };
  sliver(left(right(band, v.b1), v.b2), [[.62, 40], [.70, 40]], [['ruby', .2], ['night', 0], ['opal', .26]]);
  /* a run of equal bars: the one place where the window keeps a beat */
  const bars = Array.from({ length: 11 }, (_, i) => [.14 + i * .045, 0]); sliver(left(right(band, v.c1), v.c2), bars, Array.from({ length: 12 }, (_, i) => i === 0 ? ['night', 0] : i === 11 ? ['yellow', .2] : i % 2 ? ['opal', .24] : ['night', 0]));
  sliver(left(right(band, v.d1), v.d2), [[.36, -30], [.43, -30]], [['bottle', .16], ['night', 0], ['ruby', .16]]);
  put(left(band, v.a), 'night', 0);
  /* transom: dark, with a few long lights */
  const tcell = (poly, xs, gl) => { let rest = poly; xs.forEach((x, i) => { const ln = V(x, x - 6, T || 1); put(left(rest, ln), ...gl[i]); rest = right(rest, ln); }); put(rest, ...gl[xs.length]); };
  const nameSize = clamp(c1 * .092, 15, 23), nameW = Math.min(nameSize * 6.15 + 32, c1 - 40);
  tcell(left(top, v.b1), [nameW, lerp(nameW, c1, .55)], [['night', 0, { fix: .1 }], ['dusk', 0], ['yellow', .16]]);
  put(left(right(top, v.b1), v.b2), 'night', 0);
  tcell(left(right(top, v.b2), v.c1), [lerp(c1, c2, .46)], [['dusk', 0], ['wine', .16]]);
  put(left(right(top, v.c1), v.c2), 'opal', .3);
  tcell(left(right(top, v.c2), v.d1), [lerp(c2, c3, .7)], [['dusk', 0], ['bottle', .14]]);
  put(left(right(top, v.d1), v.d2), 'night', 0); put(right(top, v.d2), 'night', 0, { fix: .1 });
  /* the low strip: one long line across the whole window, crossed by the column lines */
  const fcell = (poly, ls, gl) => { let rest = poly; ls.forEach((l, i) => { put(left(rest, l), ...gl[i]); rest = right(rest, l); }); put(rest, ...gl[ls.length]); };
  const D0 = (x, lean) => V(x - lean * (h / 60), x, h), F = a => lerp(0, c1, a), L2 = a => lerp(c1, c2, a), B = a => lerp(c2, c3, a);
  fcell(left(foot, v.b1), [D0(F(.30), -9), D0(F(.38), -9)], [['bottle', .2], ['opal', .3], ['ruby', .22]]);
  put(left(right(foot, v.b1), v.b2), 'night', 0);
  fcell(left(right(foot, v.b2), v.c1), [D0(L2(.62), 10)], [['dusk', 0], ['yellow', .22]]);
  put(left(right(foot, v.c1), v.c2), 'night', 0);
  fcell(left(right(foot, v.c2), v.d1), [D0(B(.4), 12)], [['wine', .2], ['bottle', .2]]);
  put(left(right(foot, v.d1), v.d2), 'opal', .28); put(right(foot, v.d2), 'dusk', 0);
  /* the room inside the lit pane for its words */
  let lit = null; const act = Win.active;
  if (nav[act] && w[act] > .35) { const q = nav[act], sf = safe(q.v, 0), y0 = q.y + q.size * (/y$/.test(SECT.find(s => s.id === act).name) ? .93 : .74) + 14 * k, y1 = sf[3] - 12; const [a, z1] = inner(q.v, y0, y1, 20 * k); lit = [Math.max(a, q.x), y0, z1, y1]; }
  return { panes, nav, lit, lamp: c, transom: { h: T, name: [18, nameSize], right: 14 } };
}

/* narrow screens: one large lit field, joined to the active one of five tabs */
function composeTall(W, h, f, w, hot, H0) {
  const e = smooth(f), T = lerp(44, 0, e), panes = [], nav = {}, yR = h - lerp(58, h, e), rowH = h - yR; let n = 0;
  const all = [[0, 0], [W, 0], [W, h], [0, h]], wid = [.19, .22, .22, .22, .15], xs = [0]; wid.forEach(q => xs.push(xs[xs.length - 1] + q * W)); xs[5] = W;
  const lean = [0, 9, -8, 8, -7, 0], ln = i => [[xs[i] - lean[i], yR], [xs[i] + lean[i], h]], row = below(all, H(yR, yR, W));
  const act = SECT.find(s => s.id === Win.active), kit = !act, glass = act ? act.glass : 'opal';
  const v1 = [[W - 40, T], [W - 13, Math.max(yR, T + 1)]], lampX = W * .55, lampY = lerp(T, yR, .4);
  let tl = [0, 0], tr = [0, 0]; const totalW = SECT.reduce((a, s) => a + w[s.id], 0) || 1; SECT.forEach((s, i) => { const q = w[s.id] / totalW; tl = [tl[0] + (xs[i] - lean[i]) * q, tl[1] + (xs[i] + lean[i]) * q]; tr = [tr[0] + (xs[i + 1] - lean[i + 1]) * q, tr[1] + (xs[i + 1] + lean[i + 1]) * q]; });
  const put = (p, g, l, o = {}) => { if (p.length > 2 && Math.abs(area(p)) > 6) panes.push(pane(p, g, l, { seed: ++n * 1.9, ...o })); };
  SECT.forEach((s, i) => { let p = left(right(row, ln(i)), ln(i + 1)); if (i === 0) p = left(row, ln(1)); if (i === 4) p = right(row, ln(4)); const l = kit ? .8 : Math.max(w[s.id], hot[s.id] * .2);
    const q = pane(p, s.glass, l, { seed: 3 + i * 2.1, calm: .3 }); q.name = s.id; panes.push(q);
    const y0 = yR + rowH * .3, [a, b] = inner(p, y0, yR + rowH * .72, 7), size = Math.min(rowH * .42, 23, (b - a) / Win.ref[s.name]); nav[s.id] = { v: p, x: (a + b) / 2 - size * Win.ref[s.name] / 2, y: yR + (rowH - size * .74) / 2, size }; });
  if (yR > T + 4) {
    const low = H(yR - 30, yR - 12, W), body = above(below(all, H(T, T, W)), H(yR, yR, W)), xr = p => W - 40 + 27 * (p - T) / (yR - T);
    let big = left(body, v1); if (!kit) big = [[0, T], [W - 40, T], [W - 13, yR], [Math.max(tr[0], tl[0] + 4), yR], [tr[1], h], [tl[1], h], [tl[0], yR], [0, yR]].filter((p, i, a) => i === 0 || Math.hypot(p[0] - a[i - 1][0], p[1] - a[i - 1][1]) > .5);
    if (!kit && tr[0] > W - 13) big = [[0, T], [W - 40, T], [W - 13, yR], [W, yR], [W, h], [tl[1], h], [tl[0], yR], [0, yR]];
    if (!kit) panes.splice(panes.findIndex(p => p.name === act.id), 1);
    const q = pane(big, glass, 1, { seed: 6.6, angle: 1.05, light: [W * .62, lerp(T, yR, .38), W * .62], calm: .25, box: [0, T, W, h] }); q.name = act?.id ?? 'kit'; panes.push(q);
    const sl = right(body, v1), cut = (p, a, b, g, l) => put(above(below(p, H(lerp(T, yR, a), lerp(T, yR, a), W)), H(lerp(T, yR, b), lerp(T, yR, b), W)), g, l);
    [[0, .13, 'ruby', .75], [.13, .2, 'night', .1], [.2, .27, 'opal', .8], [.27, .34, 'night', .1], [.34, .62, 'bottle', .7], [.62, .7, 'yellow', .7], [.7, 1, 'wine', .5]].filter(c => !(glass === 'ruby' && c[2] === 'ruby')).forEach(c => cut(sl, ...c));
    const top = above(all, H(T, T, W)), cuts = [[0, .40, 'night', .1], [.40, .46, 'yellow', .4], [.46, .54, 'ruby', .35], [.54, 1, 'night', .1]];
    cuts.forEach(([a, b, g, l]) => put(left(right(top, V(a ? a * W + 5 : -1, a ? a * W - 5 : -1, T || 1)), V(b < 1 ? b * W + 5 : W + 1, b < 1 ? b * W - 5 : W + 1, T || 1)), g, l));
  }
  const name = act?.name ?? 'The kit', size = Math.min((W - 40 - 34) / Win.ref[name], (yR - T) * .40 / .72, 190), y = T + 20;
  const lit = yR > T + 80 ? [16, y + size * (/y$/.test(name) ? .95 : .74) + 14, W - 40, yR - 12] : null;
  return { panes, nav, lit, big: yR > T + 60 ? { x: 15, y, size, text: name } : null, lamp: [lampX, lampY], transom: { h: T, name: [14, 17], right: 10 } };
}

/* the coloured light on the floor below the window */
const Floor = {
  k: 0, sky: 0,
  draw() {
    const wrap = $('#floor'), W = document.documentElement.clientWidth, Hf = Math.round(Win.H * 2.3), M = Math.round(W * .2); if (!Glass.ok || solidGlass.matches) { wrap.style.display = 'none'; return; }
    const g = (Win.wide ? composeWide : composeTall)(W, Win.H, 0, Win.goal, {}, Win.H), d = day(), list = [];
    const reach = Hf / Win.H, cx = g.lamp[0];
    for (const p of g.panes) {
      if (p.mute) continue;
      const main = !!p.name, lit = p.name ? (Win.goal[p.name] || Win.active === 'kit' || !Win.wide && p.name === Win.active ? 1 : 0) : 0, v = p.v.map(([x, y]) => { const yy = (Win.H - y) * reach + 10; return [M + cx + (x - cx) * (1 + .22 * yy / Hf), yy]; });
      const glow = p.amb * .9; let alpha = d ? (lit ? .55 : main ? .05 : .08 + .55 * clamp((glow - .1) * 1.5)) : (lit ? .36 : main ? .035 : .06 + .62 * clamp((glow - .06) * 1.5));
      const A = p.A.map((x, i) => lerp(x, p.B[i], .45)); if (!main && Math.max(...A) < .05) continue; { const c = A.map(x => Math.sqrt(x) * alpha * 1.15), L = .2126 * c[0] ** 2.2 + .7152 * c[1] ** 2.2 + .0722 * c[2] ** 2.2; if (!d && L > .042) alpha *= (.042 / L) ** (1 / 2.2);
        if (d) { const dim = al => [.2126, .7152, .0722].reduce((s, k, i) => s + k * (.87 * (1 - al + al * (Math.sqrt(A[i]) * .55 + A[i] * .45))) ** 2.2, 0); while (alpha > .05 && dim(alpha * 1.1) < .43) alpha *= .94; } }
      list.push({ v, A: d ? A.map(x => Math.sqrt(x) * .55 + x * .45) : A, alpha, seed: p.seed });
    }
    const cvs = $$('canvas', wrap), cv = cvs[this.k ^= 1], old = cvs[this.k ^ 1], s = .5; const [a, b] = Glass.patches(W + 2 * M, Hf, s, list, !d);
    cv.width = a; cv.height = b; cv.getContext('2d').drawImage(Glass.cv, 0, 0, a, b, 0, 0, a, b);
    for (const c of cvs) { c.style.width = W + 2 * M + 'px'; c.style.left = -M + 'px'; c.style.height = Hf + 'px'; } wrap.style.height = Hf + 'px'; cv.style.opacity = 1; old.style.opacity = 0; this.sun();
  },
  /* the light leans with the hour, upright at one o'clock and thirteen degrees over at seven, and drifts two degrees in a minute and a half */
  sun() { const t = new Date(), hr = t.getHours() + t.getMinutes() / 60, slow = calmMotion.matches ? 0 : Math.sin(performance.now() / 90000 * Math.PI * 2) * 2.2; $('#floor').style.setProperty('--lean', (Math.sin((hr - 13) / 12 * Math.PI) * 13 + slow).toFixed(2) + 'deg'); },
};
setInterval(() => Floor.sun(), 4000);

/* ---------- 5 glazing for page elements: every child with data-g becomes a pane of one leaded window ---------- */
const glazedSet = new Set();
const glazeWatch = new ResizeObserver(es => { for (const e of es) if (e.target.isConnected) glaze(e.target); else { glazeWatch.unobserve(e.target); glazedSet.delete(e.target); } });
const pair = s => (s ? s.split(',').map(Number) : [0, 0]);
function glaze(el) {
  let cv = el.querySelector(':scope > canvas.gl'); if (!cv) { cv = document.createElement('canvas'); cv.className = 'gl'; cv.setAttribute('aria-hidden', 'true'); el.prepend(cv); }
  const R = el.getBoundingClientRect(), m = LEAD / 2, list = [], leads = []; if (!R.width) return;
  const base = (el._seed ??= Math.random() * 40 | 0); let n = 0; const cells = $$('[data-g]', el).filter(c => c.closest('.glazed') === el);
  const boxes = {};
  for (const c of cells) {
    const r = c.getBoundingClientRect(), x0 = r.left - R.left + m, y0 = r.top - R.top + m, x1 = x0 + r.width, y1 = y0 + r.height, [lt, lb] = r.left - R.left < 2 ? [0, 0] : pair(c.dataset.l), [rt, rb] = R.right - r.right < 2 ? [0, 0] : pair(c.dataset.r); if (r.width < 1 || r.height < 1) continue;
    const v = [[x0 + lt, y0], [x1 + rt, y0], [x1 + rb, y1], [x0 + lb, y1]]; if (c.dataset.key) boxes[c.dataset.key] = v; leads.push(v);
    if (c.dataset.g === 'none') continue;
    if (c.dataset.key && el._panes?.[c.dataset.key]) { for (const [poly, g, lit, o] of el._panes[c.dataset.key](v)) { list.push(pane(poly, g, lit, { seed: base + ++n * 1.3, ...o })); leads.push(poly); } continue; }
    list.push(pane(v, c._g ?? c.dataset.g, +(c.dataset.lit ?? 0), { seed: base + ++n * 2.7, calm: +(c.dataset.calm ?? .62), angle: c.dataset.angle ? +c.dataset.angle : undefined, ...(c._o ?? {}) }));
  }
  if (el._lines) leads.push(...el._lines(boxes));
  paint(cv, R.width + LEAD, R.height + LEAD, list, leads); cv.style.width = R.width + LEAD + 'px'; cv.style.height = R.height + LEAD + 'px';
}
function glazeAll(root = document) { for (const el of $$('.glazed', root)) if (!glazedSet.has(el)) { glazedSet.add(el); glazeWatch.observe(el); } }
const reglaze = () => { for (const el of [...glazedSet]) if (el.isConnected) glaze(el); else { glazeWatch.unobserve(el); glazedSet.delete(el); } for (const f of redraws) f(); };
let redraws = [];                                  // the view's own canvases, redrawn on a new width or theme

/* ---------- 6 the lobby ---------- */
const TEAM = ['yellow', 'green', 'ruby'];
const FORMATS = ['1v1', '2v2', '2v2v2', '3v3', 'Free for all'];
const free = t => t.seats.filter(s => !s.taken).length;
const joinable = t => t.state === 'waiting' && free(t) > 0;
const lobby = { format: 'all', only: false, held: null };

/* how a format divides its pane. Returns panes: seats in the order of the data, then what is left between them. */
function construct(poly, t) {
  const b = bounds(poly), c = centroid(poly), hgt = b[3] - b[1], wid = b[2] - b[0], n = t.seats.length, teams = t.teams.length, seats = [], rest = [];
  if (teams === 2 && n === 2) { const l = [[c[0] + hgt * .20, b[1]], [c[0] - hgt * .20, b[3]]]; seats.push(left(poly, l), right(poly, l)); }
  else if (teams === 2) {
    const g = clamp(wid * .026, 7, 13), le = hgt * .10, l1 = [[c[0] - g + le, b[1]], [c[0] - g - le, b[3]]], l2 = [[c[0] + g + le, b[1]], [c[0] + g - le, b[3]]], k = t.teams[0];
    let A = left(poly, l1), B = right(poly, l2); rest.push([right(left(poly, l2), l1), 'night']);
    for (const [half, dir] of [[A, 1], [B, -1]]) { let r = half; for (let i = 1; i < k; i++) { const y = b[1] + hgt * i / k, q = [[b[0], y + dir * hgt * .07], [b[2], y - dir * hgt * .07]]; seats.push(above(r, q)); r = below(r, q); } seats.push(r); }
  } else {
    /* a fan: rays from the middle to points spread evenly over the edge */
    const per = [], corners = poly; let len = 0; corners.forEach((p, i) => { const q = corners[(i + 1) % corners.length], L = Math.hypot(q[0] - p[0], q[1] - p[1]); per.push([p, q, L]); len += L; });
    const at = s => { s = (s % len + len) % len; for (const [p, q, L] of per) { if (s <= L) return [lerp(p[0], q[0], s / L), lerp(p[1], q[1], s / L)]; s -= L; } return per[0][0]; };
    const off = teams === 3 ? len * .043 : n === 6 ? len * -.028 : len * .045, ray = i => [c, at(off + len * i / n)];
    const hub = clamp(Math.min(wid, hgt) * (teams === 3 ? .07 : .15), 12, 50);
    if (teams === 3) rest.push([poly, 'night']);
    const pts = []; for (let i = 0; i < n; i++) { const r = ray(i)[1], L = Math.hypot(r[0] - c[0], r[1] - c[1]); pts.push([c[0] + (r[0] - c[0]) / L * hub, c[1] + (r[1] - c[1]) / L * hub]); }
    for (let i = 0; i < n; i++) {
      let r1 = ray(i), r2 = ray(i + 1); const shift = (r, s) => { const dx = r[1][0] - r[0][0], dy = r[1][1] - r[0][1], L = Math.hypot(dx, dy), o = 6 * s; return r.map(p => [p[0] - dy / L * o, p[1] + dx / L * o]); };
      if (teams === 3) { if (i % 2 === 0) r1 = shift(r1, 1); else r2 = shift(r2, -1); }
      let w = clip(clip(poly, r1, 1), r2, -1); if (teams > 3) w = clip(w, [pts[i], pts[(i + 1) % n]], -1); seats.push(w);
    }
    if (teams > 3) rest.push([pts, 'ruby', .55]);
  }
  return { seats, rest };
}
/* a free seat is clear glass with a breath of its team's colour */
const tinted = g => { const c = GLASS.clear, t = GLASS[g]; return { ...c, a: mixHex(c.a, t.b, .10), b: mixHex(c.b, t.b, .07), dayA: mixHex(c.dayA, t.a, .22), dayB: mixHex(c.dayB, t.a, .22) }; };
const mins = m => m >= 120 ? `${Math.floor(m / 60)}\u00a0h ${m % 60}\u00a0min` : `${m}\u00a0min`;
function tableState(t) {
  if (t.state === 'starting') return `<span class="tick" data-end="${t._end ??= Date.now() + t.countdown_s * 1000}">Starts in ${t.countdown_s} s</span>`;
  if (t.state === 'waiting') { const f = free(t); return `${f} of ${t.seats.length} seats free, open ${mins(t.minutes)}`; }
  if (t.state === 'paused') return `Paused after ${mins(t.minutes)}`;
  return `Running for ${mins(t.minutes)}${t.spectators != null ? `, ${t.spectators} watching` : ''}`;
}
function buildWall(host, tables, big) {
  host.innerHTML = ''; if (!tables.length) return;
  host.style.width = ''; const full = host.clientWidth, narrow = full < 700, wt = t => ({ '1v1': .80, '2v2': 1.18, '3v3': 1.2, '2v2v2': 1.2, 'Free for all': 1.34 }[t.format] ?? 1), cap = full < 1050 ? 1.85 : 2.8;
  const total = tables.reduce((a, t) => a + wt(t), 0), count = narrow ? tables.length : Math.max(1, Math.ceil(total / cap - .02)), rows = Array.from({ length: count }, () => []); let sum = 0;
  tables.forEach((t, i) => { rows[narrow ? i : Math.min(count - 1, Math.floor((sum + wt(t) / 2) / total * count))].push(t); sum += wt(t); });
  const W = narrow ? full : Math.round(full * Math.min(1, total / 1.45)); host.style.width = W + 'px';
  const scene = []; let Y = 0, id = 0;
  rows.forEach((row, ri) => {
    const tot = row.reduce((a, t) => a + wt(t), 0), hgt = narrow ? (big ? 372 : row[0].format === '3v3' ? 336 : 300) : big ? 340 : 276, slant = narrow ? 0 : 22; let x = 0, prev = V(0, 0, 1);
    row.forEach((t, ci) => {
      const x1 = x + W * wt(t) / tot, last = ci === row.length - 1, s = ((ri + ci) % 2 ? -1 : 1) * slant, line = last ? [[W, Y], [W, Y + hgt]] : [[x1 + s, Y], [x1 - s, Y + hgt]];
      let cell = left(right(rect(0, Y, W, hgt), prev[1][1] === 1 ? [[0, Y], [0, Y + hgt]] : prev), line); prev = line;
      const b = bounds(cell), cw = b[2] - b[0], across = !narrow && cw > 520, flip = (ri + ci) % 2 === 1; let glassP, textP;
      if (across) { const tw = Math.max(262, cw * .41), q = flip ? b[0] + tw : b[2] - tw, l = [[q - s * .9, Y], [q + s * .9, Y + hgt]]; [glassP, textP] = flip ? [right(cell, l), left(cell, l)] : [left(cell, l), right(cell, l)]; }
      else { const th = big ? 176 : 146, y = Y + hgt - th, l = [[b[0], y + (flip ? -9 : 9)], [b[2], y - (flip ? -9 : 9)]]; glassP = above(cell, l); textP = below(cell, l); }
      scene.push({ t, ...construct(glassP, t), textP, seed: ++id * 7 }); x = x1;
    }); Y += hgt;
  });
  host.style.height = Y + 'px'; const cv = document.createElement('canvas'); cv.className = 'gl'; cv.setAttribute('aria-hidden', 'true'); host.append(cv);
  for (const s of scene) {
    const { t } = s, b = bounds(s.textP), pad = narrow ? 16 : 20, [x0, , x1] = safe(s.textP, pad), top = Math.max(...s.textP.filter(p => p[1] < (b[1] + b[3]) / 2).map(p => p[1])), art = document.createElement('article');
    art.className = 'table ' + t.state; art.setAttribute('aria-label', `Table ${t.id}, ${t.name}`);
    art.innerHTML = `<div class="words" style="left:${x0}px;top:${top + pad * .8}px;width:${x1 - x0}px;height:${b[3] - top - pad * 1.5}px"><h3>${esc(t.name)}</h3><p>${esc(t.kind === 'ranked' ? 'Ranked' : 'Casual')} ${esc(t.format === 'Free for all' ? 'free for all' : t.format)}, table&nbsp;${t.id}${big ? '<br>' : ', '}<code>${esc(t.rules)}</code><br>${esc(t.where).replace(/^./, c => c.toUpperCase())}</p><div class="do"><span class="state">${tableState(t)}</span>${joinable(t) ? `<button type="button" class="btn" data-join="${t.id}">${lobby.held === t.id ? 'Seat held' : 'Join'}</button>` : t.state === 'running' && t.spectators != null ? `<button type="button" class="link" data-watch="${t.id}">Watch</button>` : ''}</div></div>` +
      s.seats.map((p, i) => {
        const q = t.seats[i], lit = q.taken || lobby.held === t.id && i === t.seats.findIndex(z => !z.taken), g = t.teams.length > 3 ? 'opal' : TEAM[q.team], plain = q.taken ? (q.name ?? 'Player').replace(' & ', ' &\u00a0') : lit ? 'Held for you' : 'Free', bot = BOTS.has(q.name);
        const max = t.seats.length === 2 ? 44 : t.seats.length > 6 ? 22 : 28, k = 1.10, words = plain.split(' '), W1 = nameWidth(plain), W2 = Math.max(...words.map(nameWidth)), show = q.taken && (bot || !(narrow && t.seats.length > 6)), ic = z => clamp(z * .85, 14, 26);
        const ways = [{ box: z => [W1 * z * k, z * .98 + (show ? ic(z) * 1.14 : 0)], s: '' }]; if (words.length > 1) ways.push({ box: z => [W2 * z * k, z * 1.96 + (show ? ic(z) * 1.14 : 0)], s: 'duo' }); if (show) ways.push({ box: z => [W1 * z * k + ic(z) + 7, z * .98], s: 'flat' });
        if (narrow && t.format === '3v3' && show) ways.splice(0, ways.length - 1);   // low panes: the mark beside the name, in all six
        for (const y of ways) y.f = fitText(p, y.box, max, 12.5); const y = ways.reduce((m, y) => y.f.size > m.f.size * 1.22 ? y : m), f = y.f;
        return `<span class="seat ${lit ? 'on' : 'off'} ${y.s} ${g === 'ruby' && lit ? 'white' : ''}" style="left:${f.x}px;top:${f.y}px;width:${f.w + 6}px;font-size:${f.size}px">${show ? mark(bot, ic(f.size), { quiet: !bot }) : ''}<b>${esc(plain)}</b></span>`; }).join('');
    host.append(art);
  }
  const draw = () => {
    const list = [], leads = [];
    for (const s of scene) {
      let k = 0; for (const [p, g, lit] of s.rest) { list.push(pane(p, g, lit ?? .02, { seed: s.seed + ++k })); leads.push(p); }
      const held = lobby.held === s.t.id ? s.t.seats.findIndex(z => !z.taken) : -1, dim = s.t.state === 'paused' ? .30 : 1;
      s.seats.forEach((p, i) => { const q = s.t.seats[i], on = q.taken || i === held, g = on ? (s.t.teams.length > 3 ? 'opal' : TEAM[q.team]) : s.t.teams.length > 3 ? 'clear' : tinted(TEAM[q.team]), b = bounds(p); list.push(pane(p, g, on ? (s.t.state === 'paused' ? .55 : .92) : 0, { seed: s.seed + i * 3.1 + 5, calm: .3, angle: .7 + i * 1.3, light: [lerp(b[0], b[2], .45), lerp(b[1], b[3], .42), Math.max(b[2] - b[0], b[3] - b[1]) * .6] })); leads.push(p); });
      list.push(pane(s.textP, 'smoke', 0, { seed: s.seed + 2, calm: .75 })); leads.push(s.textP);
    }
    const sh = list.map(q => ({ ...q, v: q.v.map(p => [p[0] + LEAD / 2, p[1] + LEAD / 2]), light: [q.light[0] + LEAD / 2, q.light[1] + LEAD / 2, q.light[2], q.light[3]] }));
    paint(cv, W + LEAD, Y + LEAD, sh, leads.map(v => v.map(p => [p[0] + LEAD / 2, p[1] + LEAD / 2]))); cv.style.width = W + LEAD + 'px'; cv.style.height = Y + LEAD + 'px';
  }; draw(); host._draw = draw;
}

/* the ranked queue: the one thing that is played from the web */
const Queue = {
  state: 'idle', ladder: 'open-field', since: 0, until: 0,
  get l() { return D.ladders.find(x => x.id === this.ladder); },
  html() {
    const l = this.l, live = D.ladders.filter(x => x.live);
    if (this.state === 'idle') return `<p class="say">The ranked queue. Both names stay hidden until the battle starts.</p>
      <div class="pick" role="radiogroup" aria-label="Ladder to queue for">${live.map(x => `<label><input type="radio" name="ql" value="${x.id}" ${x.id === l.id ? 'checked' : ''}><span>${esc(x.name)}<i>${x.waiting ? `${x.waiting} waiting` : 'nobody waiting'}</i></span></label>`).join('')}</div>
      <p class="go"><button type="button" class="btn primary" data-q="join">Join the queue</button><span class="fine">A bot steps in after ${l.bot_after_s} s.</span></p>`;
    if (this.state === 'waiting') return `<div class="wait"><p class="clock"><span data-clock="up">0:00</span></p><p class="say">In the queue for ${esc(l.name)}. ${l.waiting ? `${plural(l.waiting, 'other player')} waiting.` : 'Nobody else is waiting.'} A bot steps in at 1:00.</p></div>
      <p class="go"><button type="button" class="btn plain" data-q="leave">Leave the queue</button></p>`;
    if (this.state === 'found') return `<div class="wait"><p class="clock"><span data-clock="down">0:30</span></p><p class="say">An opponent is here: Player. You learn the name when the battle starts, and so do they.</p></div>
      <p class="go"><button type="button" class="btn primary" data-q="start">Start the game</button><button type="button" class="btn plain" data-q="leave">Decline</button></p>`;
    return `<p class="say">Handed to your client. It opens the battle; the table appears below as soon as it runs.</p><p class="go"><button type="button" class="btn plain" data-q="leave">Back to the queue</button></p>`;
  },
  set(s) {
    this.state = s; if (s === 'waiting') this.since = Date.now(); if (s === 'found') this.until = Date.now() + this.l.accept_s * 1000;
    clearInterval(this.timer); if (s === 'waiting' || s === 'found') this.timer = setInterval(() => this.tick(), 250); renderLit(); this.tick(); const b = $('#lit .btn'); if (b && Win.active === 'lobby') b.focus({ preventScroll: true });
  },
  tick() {
    const m = s => `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`, up = Math.floor((Date.now() - this.since) / 1000), down = Math.max(0, Math.ceil((this.until - Date.now()) / 1000)), el = $('[data-clock]');
    this.clock = m(this.state === 'found' ? down : up); if (el) el.textContent = this.clock;
    if (this.state === 'waiting' && up >= (this.l.waiting ? 14 : this.l.bot_after_s)) return this.set('found');
    if (this.state === 'found' && !down) return this.set('idle');
    document.title = this.state === 'waiting' || this.state === 'found' ? `${this.clock}, ${this.state === 'found' ? 'opponent found' : 'in the queue'}` : pageTitle(); Win.go();
  },
};

function viewLobby(main) {
  main.innerHTML = `<h1 class="sr">Lobby</h1>
    <div class="bar"><div class="glazed strip" id="formats" role="radiogroup" aria-label="Format">${['all', ...FORMATS].map((f, i, a) => `<button type="button" role="radio" data-f="${esc(f)}" data-g="smoke" ${i < a.length - 1 ? `data-r="${i % 2 ? '-6,6' : '6,-6'}"` : ''} ${i ? `data-l="${(i - 1) % 2 ? '-6,6' : '6,-6'}"` : ''}>${f === 'all' ? 'Every format' : esc(f)}</button>`).join('')}</div>
    <label class="only"><input type="checkbox" id="only"><i></i><span>Only tables I can join</span></label></div>
    <section aria-labelledby="h-open"><h2 id="h-open"></h2><div class="wall" id="open"></div><p class="none" id="none"></p></section>
    <section aria-labelledby="h-run" id="runs"><h2 id="h-run"></h2><div class="wall" id="under"></div></section>`;
  const fill = () => {
    $$('#formats button').forEach(b => { const on = b.dataset.f === lobby.format; b.setAttribute('aria-checked', on); b.dataset.g = on ? 'sel' : 'smoke'; b.classList.toggle('sel', on); }); $('#only').checked = lobby.only;
    const all = D.tables.filter(t => lobby.format === 'all' || t.format === lobby.format), open = all.filter(joinable), rest = all.filter(t => !joinable(t));
    $('#h-open').textContent = open.length ? `${plural(open.length, 'table')} with a free seat` : 'No free seat';
    $('#none').textContent = open.length ? '' : `No ${lobby.format} table is waiting. ${rest.length ? `${plural(rest.length, 'is', 'are')} already under way${lobby.only ? ', which the filter hides' : ''}.` : ''}`;
    $('#runs').hidden = lobby.only || !rest.length; $('#h-run').textContent = `${rest.length} under way`;
    buildWall($('#open'), open, true); if (!$('#runs').hidden) buildWall($('#under'), rest, false);
  };
  $('#formats').onclick = e => { const b = e.target.closest('button'); if (b) { lobby.format = b.dataset.f; fill(); glaze($('#formats')); } };
  $('#only').onchange = e => { lobby.only = e.target.checked; fill(); };
  fill(); redraws.push(fill);
}
setInterval(() => { for (const e of $$('.tick')) { const s = Math.ceil((+e.dataset.end - Date.now()) / 1000); e.textContent = s > 0 ? `Starts in ${s} s` : 'Starting now'; } }, 500);

/* joining a table hands over to the client */
function handover(id, watch) {
  const t = D.tables.find(x => x.id === id), dlg = $('#handover'); let step = 0;
  const show = () => {
    dlg.innerHTML = `<div class="glazed sheet"><div data-g="smoke" class="side"><div class="mini" id="mini"></div></div><div data-g="smoke" class="body"><h2 id="ho-title">${step ? 'Waiting for your client' : watch ? 'Watching happens in the client' : 'Playing happens in the client'}</h2>
      ${step ? `<p>${watch ? 'It connects to the table as a spectator. You can close this.' : 'Your seat is lit now. It stays lit once the client has taken it, and goes out when you give it up.'}</p>`
        : `<p>This page only opens the door. It hands table ${t.id}, ${esc(t.name)}, to the client on this computer${watch ? '.' : ', and then shows how the table fills.'}</p><p>The table runs <code>${esc(t.rules)}</code> on ${esc(t.where)}.</p>`}
      <p class="addr"><code>${esc(D.server.address)}</code>, table ${t.id}, protocol ${D.server.protocol}</p>
      <p class="go">${step ? '' : `<button type="button" class="btn primary" data-h="open">Open in the client</button>`}<button type="button" class="btn plain" data-h="${step && !watch ? 'drop' : 'close'}">${step ? (watch ? 'Close' : 'Give up the seat') : 'Stay here'}</button>${step && !watch ? '<button type="button" class="link" data-h="close">Close, keep the seat</button>' : ''}</p></div></div>`;
    glazeAll(dlg); const mini = $('#mini', dlg), W = mini.clientWidth, h = mini.clientHeight, cv = document.createElement('canvas'); mini.append(cv);
    const c = construct(rect(0, 0, W, h), t), held = lobby.held === t.id ? t.seats.findIndex(z => !z.taken) : -1, list = [...c.rest.map(([p, g, l], i) => pane(p, g, l ?? .02, { seed: i })), ...c.seats.map((p, i) => { const on = t.seats[i].taken || i === held; return pane(p, on ? (t.teams.length > 3 ? 'opal' : TEAM[t.seats[i].team]) : 'clear', on ? .9 : 0, { seed: 4 + i * 3 }); })];
    paint(cv, W, h, list); cv.style.cssText = `width:${W}px;height:${h}px`;
  };
  dlg.onclick = e => { const h = e.target.closest('[data-h]')?.dataset.h; if (e.target === dlg || h === 'close') dlg.close(); if (h === 'open') { step = 1; if (!watch) lobby.held = t.id; show(); redraws.forEach(f => f()); $('.btn', dlg)?.focus(); } if (h === 'drop') { lobby.held = null; dlg.close(); redraws.forEach(f => f()); } };
  if (lobby.held === t.id) step = 1; dlg.showModal(); show(); $('.btn', dlg).focus();
}

/* ---------- 7 the ladder ---------- */
const board = { id: 'open-field', open: null };
const tierT = p => { const b = D.bands.findIndex(x => x.tier === p.tier), lo = D.bands[b]?.low ?? 1000, hi = D.bands[b + 1]?.low ?? 2050; return clamp((p.rating - lo) / (hi - lo)); };
/* the glass of a row: its tier gives the colour, its rating how far the light comes through */
function rowGlass(p) {
  const t = tierT(p), m = mixHex, d = day();
  if (p.tier === 'platinum') return d ? { a: '#FDFCF8', b: '#E3E8E7', tex: 1 } : { a: m('#FBFAF3', '#FFFDF5', t), b: m('#E0E7E6', '#ECEFEB', t), tex: 1 };
  if (p.tier === 'gold') return d ? { a: m('#E2C27A', '#F6D98B', t), b: m('#C9AE72', '#E3C987', t), tex: 0 } : { a: m('#E29B38', '#FFD75E', t), b: m('#D08A2E', '#EFAA30', t), tex: 0 };
  if (p.tier === 'silver') return d ? { a: m('#B9C7CB', '#D9E2E4', t), b: m('#A6B6BB', '#BFCCD0', t), tex: 2 } : { a: m('#93ACB4', '#D0DEE1', t), b: m('#7E979F', '#A9BDC3', t), tex: 2 };
  if (p.tier === 'bronze') return d ? { a: m('#D6A48A', '#E8BC9F', t), b: m('#BC8B72', '#CFA389', t), tex: 0 } : { a: m('#B8623A', '#E59468', t), b: m('#8E4524', '#BC6B42', t), tex: 0 };
  return GLASS.clear;
}
const spineGlass = p => p.tier === 'unranked' ? ['clear', 'clear'] : { platinum: [{ a: '#FFFFFF', b: '#E2ECEE', tex: 1 }, { a: '#C5D9DE', b: '#8FB0BA', tex: 0 }], gold: [{ a: '#FFE27A', b: '#F8B32E', tex: 0 }, { a: '#D8801A', b: '#9C5208', tex: 0 }], silver: [{ a: '#D9E6E9', b: '#A6BDC4', tex: 0 }, { a: '#6E8E98', b: '#4B6872', tex: 0 }], bronze: [{ a: '#F0A27A', b: '#C96D42', tex: 0 }, { a: '#8E4524', b: '#662C13', tex: 0 }] }[p.tier];
const sgn = n => n > 0 ? `+${n}` : n < 0 ? `\u2212${-n}` : '±0';
const moved = p => p.move < 0 ? `up ${-p.move}` : p.move > 0 ? `down ${p.move}` : 'held';
const WORD = { W: 'won', L: 'lost', D: 'drew' };
const formRow = p => `<span class="form" role="img" aria-label="Last five: ${p.form.map(f => WORD[f]).join(', ')}">${p.form.map(f => `<b class="${f}">${f}</b>`).join('')}</span>`;
const record = p => `${num(p.wins)} won, ${num(p.losses)} lost, ${num(p.draws)} drawn`;
const lastGame = p => `${{ W: 'Beat', L: 'Lost to', D: 'Drew with' }[p.last.result]} ${esc(p.last.opponent)}, ${esc(p.last.age)}${/min|h$|days?$/.test(p.last.age) && p.last.age !== 'yesterday' ? ' ago' : ''}, ${sgn(p.last.change)}`;
function trend(v, w, h, o = {}) {
  const lo = Math.min(...v), hi = Math.max(...v), pad = o.pad ?? 4, x = i => pad + i * (w - 2 * pad) / (v.length - 1), y = q => h - pad - (q - lo) / (hi - lo || 1) * (h - 2 * pad), pts = v.map((q, i) => [x(i), y(q)]);
  const base = o.area ? `<path d="M${pts.map(P2).join('L')}L${x(v.length - 1)} ${h}L${x(0)} ${h}Z" fill="var(--line)" opacity=".13"/>${pts.map(p => `<path d="M${P2(p)}V${h}" stroke="var(--line)" stroke-width="1" opacity=".35"/>`).join('')}` : '';
  return `<svg class="trend" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" ${o.stretch ? 'preserveAspectRatio="none"' : ''} role="img" aria-label="Rating over the last ${v.length} games: from ${v[0]} to ${v[v.length - 1]}, lowest ${lo}, highest ${hi}">${base}<path d="M${pts.map(P2).join('L')}" fill="none" stroke="var(--line)" stroke-width="${o.sw ?? 2}" stroke-linejoin="miter" vector-effect="non-scaling-stroke"/>${o.stretch ? '' : `<circle cx="${pts.at(-1)[0]}" cy="${pts.at(-1)[1]}" r="${o.dot ?? 3}" fill="var(--line)"/>`}</svg>`;
}
/* first, second, third: three panes of one window */
function topWindow(host, three) {
  const W = host.clientWidth, narrow = W < 760; host.innerHTML = '';
  const cv = document.createElement('canvas'); cv.className = 'gl'; cv.setAttribute('aria-hidden', 'true'); host.append(cv);
  const panes = [], leads = [], m = LEAD / 2; let h, main; let n = 0;
  const put = (v, g, lit, o) => { if (v.length > 2) { panes.push(pane(v.map(p => [p[0] + m, p[1] + m]), g, lit, { seed: 11 + ++n * 1.9, ...o })); leads.push(panes.at(-1).v); } };
  if (!narrow) {
    h = clamp(W * .355, 420, 490); const x1 = W * .455, x2 = W * .738, L = { a: V(x1 + 26, x1 - 52, h), b: V(x1 + 40, x1 - 6, h), c: V(x2 - 44, x2 + 20, h), d: V(x2 + 2, x2 + 34, h), lo: H(h - 26, h - 62, W), e: V(0, 0, h) }, all = rect(0, 0, W, h), up = above(all, L.lo), lo = below(all, L.lo);
    main = [left(up, L.a), left(right(up, L.b), L.c), right(up, L.d)];
    const s1 = left(right(up, L.a), L.b), s2 = left(right(up, L.c), L.d); let q = H(h * .30, h * .36, W); put(above(s1, q), 'ruby', .85); let r = below(s1, q); q = H(h * .42, h * .40, W); put(above(r, q), 'night', .1); r = below(r, q); q = H(h * .8, h * .7, W); put(above(r, q), 'yellow', .8); put(below(r, q), 'bottle', .8);
    q = H(h * .10, h * .12, W); put(above(s2, q), 'yellow', .85); r = below(s2, q); q = H(h * .5, h * .46, W); put(above(r, q), 'bottle', .85); r = below(r, q); q = H(h * .62, h * .6, W); put(above(r, q), 'night', .1); put(below(r, q), 'ruby', .85);
    const cutLo = (xs, g) => { let rest = lo; xs.forEach((x, i) => { const l = V(x[0], x[1], h); put(left(rest, l), ...g[i]); rest = right(rest, l); }); put(rest, ...g[xs.length]); };
    const at = (l, y) => l[0][0] + (l[1][0] - l[0][0]) * y / h; cutLo([[W * .2, W * .13], [at(L.a, 0), at(L.a, h)], [at(L.b, 0), at(L.b, h)], [W * .66, W * .60], [at(L.c, 0), at(L.c, h)], [at(L.d, 0), at(L.d, h)], [W * .84, W * .91]], [['bottle', .5], ['dusk', 0], ['ruby', .8], ['dusk', 0], ['yellow', .75], ['opal', .8], ['dusk', 0], ['wine', .7]]);
  } else {
    const hs = [352, 218, 218], gap = 13; let y = 0; h = hs.reduce((a, b) => a + b, 0) + 2 * gap; const all = rect(0, 0, W, h); main = []; let from = H(0, 0, W);
    hs.forEach((q, i) => { y += q; const t = i % 2 ? 9 : -9, l = i < 2 ? H(y - t, y + t, W) : H(h, h, W); main.push(above(below(all, from), l)); if (i < 2) { const l2 = H(y + gap - t, y + gap + t, W), s = above(below(all, l), l2); y += gap; const v = V(W * (i ? .7 : .22), W * (i ? .7 : .22), h), v2 = V(W * (i ? .8 : .5), W * (i ? .8 : .5), h); put(left(s, v), i ? 'bottle' : 'ruby', .85); put(left(right(s, v), v2), i ? 'yellow' : 'opal', .8); put(right(s, v2), i ? 'ruby' : 'bottle', .8); from = l2; } });
  }
  main.forEach((v, i) => { const b = bounds(v); put(v, { a: ['#FFFDF5', '#FBF9F0', '#F7F6EE'][i], b: ['#E6ECE9', '#DCE5E4', '#D6E0E1'][i], tex: 1 }, 1, { calm: .5, power: .3, amb: .84, light: [b[2] - (b[2] - b[0]) * .28, b[1] + (b[3] - b[1]) * .34, (b[2] - b[0]) * .55] }); });
  host.style.height = h + 'px'; paint(cv, W + LEAD, h + LEAD, panes, leads); cv.style.width = W + LEAD + 'px'; cv.style.height = h + LEAD + 'px';
  three.forEach((p, i) => {
    const v = main[i], b = bounds(v), pad = narrow ? 18 : i ? 24 : 34, sf = safe(v, pad), [x0, , x1] = sf, w = x1 - x0, art = document.createElement('article'), big = !i, es = narrow ? (big ? 128 : 92) : (big ? clamp(W * .173, 150, 232) : clamp((w - clamp(innerWidth * .036, 40, 56) * 2.3 - 10) / .86, 48, 112)), er = narrow ? 0 : inner(v, sf[1], sf[1] + es, pad)[1] - x1;
    art.className = 'top' + (big ? ' first' : ''); art.style.cssText = `left:${x0}px;top:${sf[1] - pad * .2}px;width:${w}px;height:${sf[3] - sf[1] + pad * .5}px`;
    const fit = Math.min(big ? (narrow ? 84 : 150) : (narrow ? 54 : 76), (narrow ? w - es * .86 - 14 : big ? w + er - es * .86 - 26 : w) / (nameWidth(p.name) || 3));
    const tw = narrow ? (big ? w : w - es * .86 - 16) : w;
    art.innerHTML = `<div class="em" style="right:${-er}px">${emblem('platinum', es, { live: true })}</div><p class="place">${['First', 'Second', 'Third'][i]}, ${moved(p)}</p>${big || narrow ? '' : rate(p)}<h3 style="font-size:${fit}px">${esc(p.name)} ${botMark(p.name, big ? 30 : 24)}</h3>${big || narrow ? rate(p) : ''}
      <div class="tr">${trend(p.trend, Math.round(tw), narrow ? (big ? 62 : 0) : big ? 74 : 50, { area: true, dot: 4, sw: 2.5 })}</div>
      <p class="facts">${record(p)}. ${esc(p.faction)} in ${p.share}&nbsp;% of ${num(p.games)} games.${big || !narrow ? `<br>${lastGame(p)}.` : ''}</p>`;
    host.append(art);
  });
}
const rate = p => `<p class="rate"><b>${p.rating}</b><span>±${p.deviation}</span></p>`;
const nameCache = {};
function nameWidth(s) { if (!nameCache[s]) { const c = document.createElement('span'); c.className = 'nm'; c.style.cssText = 'position:absolute;visibility:hidden;font-size:100px;white-space:nowrap'; c.textContent = s; document.body.append(c); nameCache[s] = c.getBoundingClientRect().width / 100 + (BOTS.has(s) ? .55 : 0); c.remove(); } return nameCache[s]; }

function viewLadder(main) {
  const l = D.ladders.find(x => x.id === board.id), n = D.ladders.length;
  const cut = i => `${i < n - 1 ? `data-r="${i % 2 ? '-9,9' : '9,-9'}"` : ''} ${i ? `data-l="${(i - 1) % 2 ? '-9,9' : '9,-9'}"` : ''}`;
  main.innerHTML = `<h1 class="sr">Ladders</h1><div class="glazed switch" role="tablist" aria-label="Ladder">${D.ladders.map((x, i) => `<button type="button" role="tab" aria-selected="${x.id === l.id}" data-id="${x.id}" data-g="${x.id === l.id ? 'sel' : x.live ? 'smoke' : 'none'}" ${cut(i)} class="${x.id === l.id ? 'sel' : ''} ${x.live ? '' : 'later'}"><b>${esc(x.name)}</b><span>${x.live ? `${esc(x.format)}, ${x.players} players` : `${esc(x.format)}, not open yet`}</span></button>`).join('')}</div>
    <p class="about">${l.live ? `Season ${l.season}. ` : ''}Rules <code>${esc(l.rules)}</code>${l.hash ? `, hash <code>${esc(l.hash)}</code>` : ''}. ${l.live ? `${l.waiting ? `${plural(l.waiting, 'player')} in the queue now.` : 'Nobody is in the queue now.'} ` : ''}${l.id === 'open-field' ? `A rating counts as a rank once its deviation is ${D.threshold} or less.` : ''}</p><div id="standing"></div>`;
  $('.switch', main).onclick = e => { const b = e.target.closest('button'); if (b) { board.id = b.dataset.id; board.open = null; redraws = []; viewLadder(main); glazeAll(main); $('.switch .sel', main).focus({ preventScroll: true }); } };
  const box = $('#standing');
  if (l.id === 'open-field') return standings(box);
  if (!l.live) {
    box.innerHTML = `<div class="unglazed"><canvas class="gl"></canvas><div><h2>Leaded, not glazed yet</h2><p>${esc(l.name)} will rate the ${esc(l.format)}, by <code>${esc(l.rules)}</code>. The frame is up; the glass goes in when whole games are rated. Until then the three battle ladders are the ones that count.</p></div></div>`;
    const draw = () => { const el = $('.unglazed', box), W = el.clientWidth, h = el.clientHeight, cv = $('canvas', el), all = rect(3, 3, W - 6, h - 6), lo = H(h * .82, h * .72, W), up = above(all, lo), dn = below(all, lo), k = l.id === 'whole-2v2' ? 4 : 2, out = []; let r = up; for (let i = 1; i < k; i++) { const q = V(W * i / k + 30 * (i % 2 ? 1 : -1), W * i / k - 30 * (i % 2 ? 1 : -1), h); out.push(left(r, q)); r = right(r, q); } out.push(r); r = dn; for (let i = 1; i < 6; i++) { const q = V(W * i / 6 + 60, W * i / 6 - 20, h); out.push(left(r, q)); r = right(r, q); } out.push(r); paint(cv, W, h, [], out); cv.style.width = W + 'px'; cv.style.height = h + 'px'; };
    draw(); redraws.push(draw); return;
  }
  const on = D.tables.filter(t => t.name === l.name);
  box.innerHTML = `<section class="thin"><h2>${plural(l.players, 'player')}, ${plural(on.length, 'battle')} under way</h2><div class="wall" id="lw"></div><p class="none">This prototype carries the standings of Open Field only. Inventing ${l.players} more players felt like cheating.</p></section>`;
  const fill = () => buildWall($('#lw'), on, false); fill(); redraws.push(fill);
}
function standings(box) {
  const rows = [...D.ladder.slice(3), ...D.unranked], counts = {}; D.ladder.forEach(p => counts[p.tier] = (counts[p.tier] ?? 0) + 1);
  const bandRow = t => t === 'unranked' ? `<div class="band"><b>Unranked</b><span>deviation still above ${D.threshold}</span></div>` : `<div class="band"><b>${TIER_NAME[t]}</b><span>from ${num(D.bands.find(b => b.tier === t).low)}, ${plural(counts[t] ?? 0, 'player')}</span></div>`;
  let html = '', tier = null; rows.forEach((p, i) => { if (p.tier !== tier) { if (p.tier === 'unranked' && !counts.bronze) html += `<div class="band"><b>Bronze</b><span>from ${num(D.bands[0].low)}, nobody at the moment</span></div>`; tier = p.tier; html += bandRow(tier); }
    html += `<div class="line ${p.tier}" role="listitem"><button type="button" class="row glazed" aria-expanded="false" data-i="${i}"><span class="who" data-g="opal" data-key="l"><span class="rank">${p.rank ?? 'new'}</span><span class="move">${p.rank ? moved(p) : ''}</span><span class="fac">${esc(p.faction)} <i>${p.share} % of ${num(p.games)}</i></span><span class="nm">${botMark(p.name, 20)}${esc(p.name)}</span></span><span class="spine" data-g="opal" data-key="s">${emblem(p.tier, innerWidth < 760 ? 50 : 62)}</span><span class="figs" data-g="opal" data-key="r"><span class="rt">${p.rating}</span><span class="dv">±${p.deviation}</span><span class="dl">${sgn(p.delta)}</span><span class="sp">${trend(p.trend, 104, 30)}</span>${formRow(p)}<span class="rc">${num(p.games)}</span></span></button><div class="detail glazed" hidden></div></div>`; });
  box.innerHTML = `<div class="tops" id="tops"></div><div class="rows" role="list"><div class="heads" aria-hidden="true"><span>Rating</span><span>Deviation</span><span>Last</span><span class="sp">Last ten games</span><span>Last five</span><span class="rc">Games</span></div>${html}</div>`;
  const lines = $$('.line', box), shape = () => {
    const W = $('.rows', box).clientWidth, narrow = W < 720, S0 = narrow ? 62 : W < 1000 ? 120 : 184, S1 = narrow ? 44 : 66, axis = Math.round(narrow ? W * .56 : W * .515), N = lines.length; $('.heads', box).style.left = axis + 'px';
    lines.forEach((ln, i) => {
      const p = rows[i], a = lerp(S0, S1, i / N), b = lerp(S0, S1, (i + 1) / N), mid = (a + b) / 2, d = (b - a) / 2, r = $('.row', ln), wh = $('.who', ln), sp = $('.spine', ln), g = rowGlass(p), clearRow = p.tier === 'unranked';
      r.style.gridTemplateColumns = `${axis - mid}px ${mid}px minmax(0, 1fr)`; wh.dataset.r = sp.dataset.l = `${d * -1 * -1},${-d}`;
      if (narrow) $('.nm', ln).style.fontSize = Math.min(23, (axis - a - 24) / nameWidth(p.name)) + 'px'; else $('.nm', ln).style.fontSize = '';
      sp.style.setProperty('--ex', (narrow ? 22 : 33) + 'px'); r.classList.toggle('pale', !clearRow);
      const amb = day() ? .94 : p.tier === 'platinum' ? .97 : .92;
      r._panes = { l: v => [[v, g, .16, { amb, angle: Math.PI, calm: .55, blow: 1.45, power: .3, light: [v[1][0], (v[0][1] + v[2][1]) / 2, 340] }]], r: v => [[v, g, .16, { amb, angle: 0, calm: .55, blow: 1.52, power: .3, light: [v[0][0], (v[0][1] + v[2][1]) / 2, 340] }]],
        s: v => { if (clearRow) return [[v, 'clear', 0, {}]]; const cx = v[1][0] - (narrow ? 22 : 33), cy = (v[0][1] + v[2][1]) / 2, [A, B] = spineGlass(p), vl = [[cx, 0], [cx, 99]], hl = [[0, cy], [999, cy]], o = clearRow ? {} : { power: .5 }, lit = clearRow ? 0 : 1; return [[above(left(v, vl), hl), A, lit, o], [above(right(v, vl), hl), B, lit, o], [below(left(v, vl), hl), B, lit, o], [below(right(v, vl), hl), A, lit, o]]; } };
      if (clearRow) r._lines = ({ s: v }) => { const cx = v[1][0] - (narrow ? 22 : 33), cy = (v[0][1] + v[2][1]) / 2, hw = narrow ? 21 : 27, o = q => Object.assign(q, { open: true }); return [o([[(v[0][0] + v[3][0]) / 2, cy], [cx - hw, cy]]), o([[cx + hw, cy], [v[1][0], cy]])]; };
    }); lines.forEach(ln => glaze($('.row', ln)));
  };
  topWindow($('#tops'), D.ladder.slice(0, 3)); shape(); redraws.push(() => { topWindow($('#tops'), D.ladder.slice(0, 3)); shape(); });
  $('.rows', box).onclick = e => { const b = e.target.closest('.row'); if (!b) return; const i = +b.dataset.i, d = b.nextElementSibling, open = d.hidden; $$('.detail', box).forEach(x => { x.hidden = true; x.previousElementSibling.setAttribute('aria-expanded', 'false'); }); if (!open) return;
    const p = rows[i], lo = Math.min(...p.trend), hi = Math.max(...p.trend); b.setAttribute('aria-expanded', 'true'); d.hidden = false;
    d.innerHTML = `<div data-g="smoke" class="d1" data-r="14,-14"><p class="cap">Rating after each of the last ten games</p><div class="chart"><span class="hi">${hi}</span><span class="lo">${lo}</span>${trend(p.trend, 460, 96, { area: true, dot: 4.5, sw: 2.5 })}</div></div>
      <div data-g="smoke" class="d2" data-l="14,-14" data-r="-14,14"><p class="cap">${num(p.games)} ${p.games === 1 ? 'game' : 'games'}</p><div class="wld" role="img" aria-label="${record(p)}"><i style="flex:${p.wins}"></i><i style="flex:${p.draws || .001}"></i><i style="flex:${p.losses}"></i></div><p>${record(p)}: ${(100 * p.wins / p.games).toFixed(0)} % of ${num(p.games)} won.</p><p>${esc(p.faction)} in ${p.share} % of ${num(p.games)} games.</p></div>
      <div data-g="smoke" class="d3" data-l="-14,14"><p class="cap">Last game</p><p>${lastGame(p)}.</p><p>${p.tier === 'unranked' ? `The deviation is ${p.deviation}. It takes a place in the standings at ${D.threshold}.` : `${p.rating} ±${p.deviation}${p.bot ? '. A bot, and never late' : ''}.`}</p></div>`; glazeAll(d); glaze(d); };
}

/* ---------- 8 the library: the Griffin ---------- */
/* A griffin built from cuts: points first, then the panes that hang between them. */
const GP = {
  /* head */
  br: [172, 112], bt: [146, 138], bm: [104, 154], tip: [78, 216], bh: [112, 190], mo: [178, 186], lj: [126, 214], ch: [186, 220], ck: [256, 194], cr: [262, 120], e1: [226, 66], e2: [292, 22], e3: [312, 110], nb: [326, 188],
  /* neck, three chevrons */
  a1: [172, 276], a2: [240, 292], a3: [334, 250], b1: [156, 344], b2: [234, 376], b3: [340, 318], c1: [146, 420], c2: [236, 464], c3: [352, 386],
  /* body */
  w: [434, 430], sh: [300, 548], el: [236, 500], f1: [372, 476], f2: [436, 508],
};
function drawGriffin(cv, W, royal, lamp) {
  const BW = 660, BH = 800, k = W / BW, h = BH * k, list = [], leads = []; let n = 0; const d = day(), P = s => typeof s === 'string' ? GP[s] : s;
  const L = [lamp[0] * BW, lamp[1] * BH];
  const put = (pts, g, lit = .9, angle, o = {}) => { const v = pts.map(P).map(p => [p[0] * k, p[1] * k]); if (v.length < 3 || Math.abs(area(v)) < 4) return; const c = centroid(v), q = Math.hypot(c[0] / k - L[0], c[1] / k - L[1]), l = lit * lerp(1.06, .56, clamp(q / 620)); list.push(pane(v, g, l, { seed: 3 + ++n * 1.37, angle, calm: o.calm ?? .12, light: [lerp(c[0], L[0] * k, .3), lerp(c[1], L[1] * k, .3), 190 * k], power: .5, ...o })); leads.push(v); };
  const G = (a, b, tex = 0) => ({ a, b, tex });
  const layers = [], next = () => { layers.push([list.splice(0), leads.splice(0)]); };
  /* the ground is upright and level, so that every slant belongs to the animal */
  const col = (x0, x1, ys, gl) => ys.slice(1).forEach((y, i) => put(rect(x0, ys[i], x1 - x0, y - ys[i]), ...gl[i]));
  const slate = d ? G('#6B8288', '#4A5F66', 3) : G('#33464D', '#1B282D', 3), deep = d ? G('#4F666D', '#35484E') : G('#22333A', '#121C20'), pale = d ? G('#93A7AB', '#728A90', 2) : G('#4B6067', '#2B3A40', 2), sea = d ? G('#3E7A7A', '#245456') : G('#1D5053', '#0E2B2E'), g1 = d ? .78 : .74;
  col(0, 60, [0, 250, 436, 458, 480, 502, 524, 546, 568, 590, 716], [[slate, g1], [deep, g1], ['opal', .82], [deep, .3], ['opal', .82], [deep, .3], ['opal', .82], [deep, .3], ['opal', .82], [sea, g1]]);
  col(60, 214, [0, 74, 300, 716], [[deep, g1], [slate, g1], [deep, g1]]);
  col(214, 330, [0, 300, 716], [[slate, g1], [slate, g1]]);
  col(330, 344, [0, 716], [['yellow', .85]]);
  col(344, 520, [0, 460, 716], [[deep, g1], [slate, g1]]);
  col(520, 640, [0, 52, 96, 330, 716], [[slate, g1], ['ruby', .85], [sea, g1], [deep, g1]]);
  col(640, 660, [0, 330, 372, 716], [[pale, g1], ['opal', .85], [slate, g1]]);
  const floorX = [0, 60, 214, 330, 344, 520, 640, 660], fg = [['ruby', .9], [pale, .8], ['bottle', .85], ['yellow', .85], [pale, .8], ['bottle', .85], ['wine', .9]]; for (let i = 0; i < 7; i++) put(rect(floorX[i], 716, floorX[i + 1] - floorX[i], BH - 716), ...fg[i]);
  next();
  /* tail, behind everything */
  const tail = [[560, 646], [612, 654], [640, 604], [612, 556]], wd = [15, 14, 12, 11, 8]; const nr = tail.map((p, i) => { const a = tail[Math.max(0, i - 1)], b = tail[Math.min(3, i + 1)], q = Math.hypot(b[0] - a[0], b[1] - a[1]); return [-(b[1] - a[1]) / q, (b[0] - a[0]) / q]; });
  for (let i = 0; i < 3; i++) put([[tail[i][0] + nr[i][0] * wd[i], tail[i][1] + nr[i][1] * wd[i]], [tail[i + 1][0] + nr[i + 1][0] * wd[i + 1], tail[i + 1][1] + nr[i + 1][1] * wd[i + 1]], [tail[i + 1][0] - nr[i + 1][0] * wd[i + 1], tail[i + 1][1] - nr[i + 1][1] * wd[i + 1]], [tail[i][0] - nr[i][0] * wd[i], tail[i][1] - nr[i][1] * wd[i]]], i % 2 ? G('#E8A23A', '#B86A14') : G('#F6BE52', '#D08422'), .9);
  put([[600, 562], [578, 522], [604, 460], [618, 553]], 'ruby', 1, .9); put([[618, 553], [604, 460], [640, 508]], 'wine', 1, .9);
  /* far foreleg, then the body */
  put([[262, 520], [306, 540], [278, 646], [244, 640]], G('#C9781E', '#8A4708'), .9, 1.5); put([[244, 640], [278, 646], [300, 716], [218, 716]], G('#A85C10', '#6E3404'), .9, 1.5);
  next();
  put(['a3', 'b3', 'c3', 'w', [378, 334], [332, 246]], G('#8FA6AE', '#4A6069', 1), .8, 1.3);
  put(['c2', 'c3', 'f1', 'sh', 'el'], G('#FFD978', '#EDA32E'), .95, 1.1); put(['c3', 'w', 'f2', 'f1'], G('#F7BC4A', '#D07F1A'), .95, .9);
  put(['f1', 'f2', [388, 612], 'sh'], G('#E59A30', '#A85A0C'), .95, 1.3); put(['w', [498, 476], [514, 518], 'f2'], G('#FFD468', '#E59A28'), .95, .4);
  put(['sh', [388, 612], [397, 664], [320, 630]], G('#B9690F', '#7A3D05'), .95, 1.4);
  /* the haunch: the fan of the wing once more, smaller, out of the hock */
  const hk = [402, 694], hp = [[388, 612], [436, 508], [514, 518], [566, 566], [584, 634], [566, 716]], hg = [G('#D88522', '#97500A'), G('#F0A63A', '#C26E14'), G('#FFE08A', '#F3AE36'), G('#FFCB5A', '#E08C22'), G('#E08F2A', '#A4590E')];
  hp.slice(0, 5).forEach((p, i) => put([hk, p, hp[i + 1]].concat(i === 4 ? [[402, 716]] : []), hg[i], .97, -1.9 + i * .5));
  put([[402, 694], [402, 716], [322, 716], [338, 690]], G('#F2AE40', '#B9690F'), .95, 3); put([[338, 690], [322, 716], [284, 716], [304, 692]], G('#FFE08A', '#E9A432'), .95, 3);
  next();
  /* near foreleg and its claw */
  put(['c1', 'c2', 'el', [230, 520], [172, 506]], G('#FBF7EC', '#D9DFDB', 1), .92, 1.4); put([[172, 506], [230, 520], [216, 604], [176, 604]], G('#FFD25C', '#E4972A'), .95, 1.5); put([[176, 604], [216, 604], [212, 662], [172, 662]], G('#EDA134', '#BC6A12'), .95, 1.5);
  put([[172, 662], [186, 662], [150, 716], [112, 716]], G('#FFDB78', '#EBA22C'), .95, 1.9); put([[186, 662], [200, 662], [194, 716], [150, 716]], G('#F2AE40', '#C6761A'), .95, 1.6); put([[200, 662], [212, 662], [236, 716], [194, 716]], G('#D88522', '#9A520A'), .95, 1.2);
  /* neck */
  const pl = [G('#FFFDF5', '#DFE7E4', 1), G('#E3EAE8', '#A9BCC0', 1), G('#F3F1E7', '#CBD6D5', 1), G('#CFDADB', '#8FA8AE', 1), G('#FBF8EE', '#D6DFDC', 1), G('#D9E2E1', '#9DB3B8', 1)];
  put(['c1', 'c2', 'b2', 'b1'], pl[4], .95, 1.2); put(['c2', 'c3', 'b3', 'b2'], pl[5], .95, .6); put(['b1', 'b2', 'a2', 'a1'], pl[2], .97, 1.2); put(['b2', 'b3', 'a3', 'a2'], pl[3], .95, .6); put(['ch', 'ck', 'a2', 'a1'], pl[0], 1, 1.2); put(['ck', 'nb', 'a3', 'a2'], pl[1], .95, .6);
  next();
  /* the wing: seven blades on eight rays, cut twice */
  const R = [[332, 246], [350, 280], [364, 308], [378, 334], [392, 358], [406, 382], [420, 406], [434, 430]], A = [-86, -73, -60, -47, -34, -21, -8, 6].map(a => a * Math.PI / 180), len = [232, 262, 274, 276, 268, 250, 222, 180], at = (i, r) => [R[i][0] + Math.cos(A[i]) * r, R[i][1] + Math.sin(A[i]) * r];
  const outer = royal ? [G('#FFF6DC', '#F6D27C', 1), G('#FFE9A8', '#F1B93E'), G('#FFDD7C', '#EBA22A'), G('#FFD25C', '#E08C1C'), G('#F9BE48', '#CE7414'), G('#F0A63A', '#B85E10'), G('#E08F2C', '#9A480B')] : [G('#F7F6EC', '#C9DAD8', 1), G('#CDEBE2', '#7CC5B6'), G('#9FDDCD', '#4BAE9E'), G('#76CDBA', '#2B988B'), G('#50B9A6', '#1B8279'), G('#36A493', '#136B66'), G('#248D80', '#0D5554')];
  const mid = royal ? [G('#D81C3A', '#970B26'), G('#E0304A', '#A50F2C'), G('#C91834', '#8C0A23'), G('#D92B45', '#980D28'), G('#B81230', '#7C081E'), G('#C41C38', '#860A22'), G('#A20F2A', '#6B061A')] : [G('#FBF7EC', '#DDE3DF', 1), G('#F4EFE0', '#C9D4D2', 1), G('#FBF7EC', '#D3DDDB', 1), G('#EFEBDD', '#C1CDCC', 1), G('#F6F2E5', '#CDD7D5', 1), G('#E6E4D8', '#B7C4C4', 1), G('#EDEADD', '#C2CDCC', 1)];
  for (let i = 0; i < 7; i++) {
    const t = q => at(i, len[i] * q), u = q => at(i + 1, len[i] * q * (i === 6 ? 1 : .97)), notch = at(i + 1, len[i] * .86);
    put([t(.60), t(1.04), notch, u(.52)], outer[i], .95, A[i]);
    put([t(.30), t(.60), u(.52), u(.24)], mid[i], .92, A[i]);
    put([R[i], t(.30), u(.24), R[i + 1]], royal ? 'yellow' : i % 2 ? G('#B81230', '#7C081E') : 'ruby', .95, A[i]);
  }
  next();
  /* head */
  put(['e1', 'e2', 'e3', 'cr'], 'ruby', 1, 2.2); put(['br', 'e1', 'cr'], G('#FBF7EC', '#D9E0DC', 1), .95, 1); put(['cr', 'e3', 'nb', 'ck'], G('#E9ECE6', '#B6C6C8', 1), .95, .8);
  put(['br', 'cr', 'ck', 'mo', 'bt'], G('#FFFEF8', '#E9ECE6', 1), 1, 1.1); put(['bt', 'mo', 'bh', 'tip', 'bm'], G('#FFDC6E', '#EE9C1E'), 1, 2); put(['mo', 'ch', 'lj'], G('#D9811A', '#97500A'), 1, 3);
  put([[178, 142], [226, 138], [214, 160], [194, 164]], 'night', 0, 0, { calm: 1 }); put([[199, 142], [215, 141], [209, 157], [199, 158]], 'yellow', 1);
  if (royal) { put([[262, 120], [276, 72], [292, 22], [312, 110]], G('#FFE27A', '#EFA828'), 1, 1.6); }
  next(); layers[0][1].push([[0, 0], [W, 0], [W, h], [0, h]]);
  paint(cv, W, h, layers.flatMap(l => l[0]), null, { layers }); cv.style.width = W + 'px'; cv.style.height = h + 'px';
}
const cost = u => Object.entries(u.cost).map(([k, v]) => `${num(v)} ${k}`).join(', ');
const FLAG = { two_hex: 'two hexes', flying: 'flies', alive: 'alive' };
const AB = a => a.kind === 'unlimited_retaliations' ? 'strikes back without limit' : `strikes back ${1 + a.count} times a round`;
const KIND = { wiki: 'Wiki', vcmi: 'VCMI', observation: 'Observation' };
function viewGriffin(main) {
  const w = D.wiki, g = w.griffin, r = w.royal_griffin;
  const line = (label, a, b) => `<div class="st"><span class="lb" data-g="smoke">${label}</span>${String(a) === String(b) ? `<span class="v both" data-g="smoke">${a}</span>` : `<span class="v" data-g="smoke">${a}</span><span class="v up" data-g="yellow" data-lit=".9" data-calm=".7">${b}</span>`}</div>`;
  main.innerHTML = `<article class="creature"><div class="pic"><canvas id="picture" role="img" aria-label="A griffin as a leaded glass picture: eagle's head and raised wing, a lion's haunch"></canvas><div class="stage" role="group" aria-label="Which stage the picture shows"><button type="button" data-st="0" aria-pressed="true">Griffin</button><button type="button" data-st="1" aria-pressed="false">Royal Griffin</button><span>Move the lamp with the pointer.</span></div></div>
    <div class="col"><h1>${esc(g.name)}</h1><p class="lead">${esc(w.griffin_text)}</p><p class="where">Castle, level ${g.level}. ${g.flags.map(f => FLAG[f]).join(', ').replace(/^./, c => c.toUpperCase())}. The numbers are those of <code>base:faithful</code>.</p>
    <div class="glazed stats" role="group" aria-label="Both stages in numbers"><div class="st hd"><span class="lb" data-g="smoke"></span><span class="v" data-g="smoke">${esc(g.name)}</span><span class="v" data-g="smoke">${esc(r.name)}</span></div>
      ${line('Attack', g.attack, r.attack)}${line('Defense', g.defense, r.defense)}${line('Damage', g.damage.join('–'), r.damage.join('–'))}${line('Hit points', g.hit_points, r.hit_points)}${line('Speed', g.speed, r.speed)}${line('Growth', `${g.growth} a week`, `${r.growth} a week`)}${line('Cost', cost(g), cost(r))}${line('Retaliation', AB(g.abilities[0]), AB(r.abilities[0]))}${line('Fight value', g.fight_value, r.fight_value)}${line('AI value', g.ai_value, r.ai_value)}</div>
    <p class="fine">One pane across: both stages share the number. A lit pane: the upgrade changes it.</p></div></article>
    <section class="behind"><h2>The rules behind it</h2>${w.rules.map((x, i) => `<div class="rule"><div class="rh"><code>${esc(x.id)}</code><h3>${esc(x.title)}</h3><p>${esc(x.status)}${x.quirks.length ? `, quirk ${x.quirks.map(q => `<code>${esc(q)}</code>`).join(', ')}` : ''}</p></div><div class="rb"><p>${esc(x.summary)}</p><details ${i === 1 ? 'open' : ''}><summary>${plural(x.sources.length, 'source')}</summary><ol>${x.sources.map(s => `<li><b>${KIND[s.kind] ?? esc(s.kind)}</b>, ${esc(s.confidence)} confidence. ${s.url ? `<a href="${esc(s.url)}" rel="noreferrer">${esc(s.ref)}</a>` : esc(s.ref)}</li>`).join('')}</ol></details></div></div>`).join('')}</section>
    <section class="lastly"><div class="quirk"><h2>${esc(w.quirk.title)}</h2><p>${esc(w.quirk.text)}</p><div class="glazed flags"><span data-g="yellow" data-lit=".9" data-r="10,-10"><b>base:faithful</b>on: no luck</span><span data-g="clear" data-l="10,-10"><b>base:strict-fixed</b>off: luck works</span></div><p class="fine">Quirk <code>${esc(w.quirk.id)}</code>, ${esc(w.quirk.stance)}, flag <code>${esc(w.quirk.flag)}</code></p></div>
    <div class="mod"><h2>Your own Griffin</h2><p>A ruleset overrides what it names and leaves the rest alone.</p><div class="glazed code"><pre data-g="night" data-calm="1"><code>${esc(w.override)}</code></pre></div><p><button type="button" class="btn plain" id="copy">Copy the override</button></p></div></section>`;
  const cv = $('#picture'); let lamp = [.58, .36], stage = 0, raf = 0; const draw = () => { raf = 0; const W = cv.parentElement.clientWidth; drawGriffin(cv, W, stage, lamp); };
  draw(); redraws.push(draw); const mv = e => { const b = cv.getBoundingClientRect(); lamp = [clamp((e.clientX - b.left) / b.width), clamp((e.clientY - b.top) / b.height)]; if (!raf) raf = requestAnimationFrame(draw); }; cv.onpointermove = mv; cv.onpointerleave = () => { lamp = [.58, .36]; draw(); };
  $('.stage', main).onclick = e => { const b = e.target.closest('button'); if (!b) return; stage = +b.dataset.st; $$('.stage button').forEach(x => x.setAttribute('aria-pressed', x === b)); draw(); };
  $('#copy').onclick = async e => { const b = e.currentTarget; try { await navigator.clipboard.writeText(w.override); b.textContent = 'Copied'; } catch { b.textContent = 'Select it by hand'; } };
}

/* ---------- 9 servers, news, kit ---------- */
function viewServers(main) {
  main.innerHTML = `<h1 class="sr">Servers</h1><p class="about wide">Each server keeps its own players and ladders. A server is known by its key, not by its name; anyone can call a table long.</p><div class="servers">${D.servers.map((s, i) => `<div class="glazed server"><div data-g="${s.here ? 'opal' : 'smoke'}" data-lit="${s.here ? .95 : 0}" class="sn ${s.here ? 'pale' : ''}" data-r="${i % 2 ? '-14,14' : '14,-14'}"><h2>${esc(s.name)}</h2><p>${s.here ? 'You are here' : esc(s.vouched).replace(/^v/, 'V')}</p></div><div data-g="smoke" class="sk" data-l="${i % 2 ? '-14,14' : '14,-14'}"><p class="key"><code>${esc(s.key)}</code></p><p>Public key at <code>${esc(s.address)}</code></p></div><div data-g="smoke" class="so"><p><b>${s.online}</b> online</p><p><b>${s.games}</b> games</p><p><b>${s.protocol}</b> protocol${s.protocol < D.server.protocol ? ', one behind' : ''}</p></div></div>`).join('')}</div>`;
}
function viewNews(main) {
  const day = d => new Date(d + 'T12:00').toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' });
  main.innerHTML = `<h1 class="sr">News</h1><div class="news">${D.news.map((n, i) => `<article class="${i ? '' : 'first'}"><p class="when">${day(n.date)}, ${esc(n.type)}</p><h2>${esc(n.title)}</h2><p>${esc(n.text)}</p>${n.changes.length ? `<ul>${n.changes.map(c => `<li><b>${esc(c[0])}</b> ${esc(c[1])}</li>`).join('')}</ul>` : ''}</article>`).join('')}</div>`;
}
function viewKit(main) {
  const sizes = [160, 64, 32, 16], ground = g => `<div class="ground ${g}">${TIERS.map(t => `<div class="set"><div>${emblem(t, 160, { live: true })}<span>${sizes.slice(1).map(s => emblem(t, s)).join('')}</span></div><p>${TIER_NAME[t]}</p></div>`).join('')}</div>`;
  main.innerHTML = `<h1 class="kith">The kit</h1><p class="lead kitlead">Seven glasses and one lead make every part below.</p>
    <section><h2>Emblems</h2><p class="cap">One lozenge with a rondel. Each tier adds cuts: none, two, four, eight, sixteen. The figure in the rondel gains sides: chord, triangle, square, star.</p>${ground('dk')}${ground('lt')}</section>
    <section class="two"><div><h2>Buttons</h2><p class="btns"><button class="btn primary" type="button">Join the queue</button> <button class="btn" type="button">Join</button> <button class="btn plain" type="button">Leave the queue</button> <button class="btn" type="button" disabled>Table is full</button> <a href="#lobby">A link to the lobby</a></p><p class="cap">Cobalt is the one glass that is kept for what you can do. One primary button to a screen.</p>
      <h2>Marks</h2><p class="marks"><span>${mark(false, 44)}Player</span><span>${mark(true, 44)}Bot</span></p></div>
      <div><h2>A panel</h2><div class="glazed panel"><div data-g="smoke" data-b="1"><h3>Six chairs, one crown</h3><p>Free for all, table 414. Whole game, 144×144, islands. The rules are <code>sod:strict-fixed</code>.</p></div><div class="tail"><span data-g="ruby" data-lit=".9" data-r="8,-8"></span><span data-g="opal" data-lit=".9" data-l="8,-8" data-r="-8,8"></span><span data-g="smoke" data-l="-8,8"></span></div></div></div></section>
    <section><h2>A seat in its states</h2><div class="glazed seats">${[['yellow', .92, 'Pell', '', mark(false, 22)], ['green', .92, 'ckpt-41', '', mark(true, 22)], ['ruby', .92, 'Ostrakon', 'white', mark(false, 22)], ['opal', .92, 'Player', '', mark(false, 22)], ['clear', 0, 'Free', 'off', ''], ['yellow', .55, 'Paused', '', '']].map((s, i, a) => `<span data-g="${s[0]}" data-lit="${s[1]}" data-calm=".35" class="${s[3]}" ${i ? `data-l="${i % 2 ? '16,-16' : '-10,10'}"` : ''} ${i < a.length - 1 ? `data-r="${i % 2 ? '-10,10' : '16,-16'}"` : ''}>${s[4]}<b>${s[2]}</b></span>`).join('')}</div><p class="cap">Taken by a player of team one; by a bot of team two; by a player of team three; taken before a ranked start, when no name is shown; free; in a paused game.</p></section>
    <section><h2>The glasses</h2><div class="glazed swatches">${['yellow', 'opal', 'green', 'ruby', 'clear', 'steel', 'copper'].map((g, i) => `<span data-g="${g}" data-lit="1" data-calm="0" ${i ? `data-l="${i % 2 ? '12,-12' : '-12,12'}"` : ''} ${i < 6 ? `data-r="${i % 2 ? '-12,12' : '12,-12'}"` : ''}></span>`).join('')}${['yellow', 'opal', 'green', 'ruby', 'night', 'steel', 'copper'].map((g, i) => `<span data-g="${g}" data-lit=".06" data-calm="0" ${i ? `data-l="${i % 2 ? '-12,12' : '12,-12'}"` : ''} ${i < 6 ? `data-r="${i % 2 ? '12,-12' : '-12,12'}"` : ''}></span>`).join('')}</div><p class="cap">Above with the lamp behind them, below without.</p></section>
    <section class="words3"><p><b>Corners.</b> Glass is cut straight and leaded at a mitre, so panes, buttons and fields have no radius; only what stands for a person or a rank is round.</p><p><b>Best at</b> being one thing: navigation, atmosphere and state are the same material, so a lit pane always means here, taken or on.</p><p><b>Costs</b> a WebGL renderer and a layout that is cut to measure in code: every new page needs someone to draw its lead lines, and wide tables fit it badly.</p></section>`;
}

/* ---------- 10 routing and light ---------- */
const pageTitle = () => `${SECT.find(s => s.id === Win.active)?.name ?? 'The kit'}, ${D.server.name}`;
const VIEWS = { lobby: [viewLobby, 'dark'], ladder: [viewLadder, 'dark'], griffin: [viewGriffin, 'light'], servers: [viewServers, 'dark'], news: [viewNews, 'light'], kit: [viewKit, 'dark'] };
let theme = 'auto', shown = null;
function applyTheme() { const id = VIEWS[Win.active] ? Win.active : 'lobby', t = theme === 'auto' ? VIEWS[id][1] : theme, was = document.documentElement.dataset.theme; document.documentElement.dataset.theme = t; $$('#transom button').forEach(b => b.setAttribute('aria-pressed', b.dataset.t === theme)); return was !== t; }
window.setTheme = t => { theme = ['auto', 'dark', 'light'].includes(t) ? t : 'auto'; try { sessionStorage.windowTheme = theme; } catch { } if (applyTheme()) { Win.go(); Floor.draw(); reglaze(); } };
function renderLit() {
  const el = $('#lit'), a = Win.active;
  if (a === 'lobby') el.innerHTML = Queue.html();
  else if (a === 'ladder') el.innerHTML = `<p class="say">${D.ladders.filter(l => l.live).length} ladders are open. All of them rate single battles, one against one.</p><p class="tiers">${[...D.bands].reverse().map(b => `<span>${emblem(b.tier, innerWidth < 1240 && innerWidth > 859 ? 58 : 84, { lead: '#0d1114' })}<b>${num(b.low)}</b><i>${TIER_NAME[b.tier]}</i></span>`).join('')}</p>`;
  else if (a === 'griffin') el.innerHTML = `<ul class="index">${Object.entries(D.rule_counts).map(([k, n]) => `<li><b>${n}</b> ${esc({ rmg: 'map maker', computer: 'computer' }[k] ?? k)}</li>`).join('')}</ul>`;
  else if (a === 'servers') el.innerHTML = `<p class="say">${D.servers.length} known, ${D.servers.reduce((x, s) => x + s.online, 0)} people online among them.</p>`;
  else if (a === 'news') el.innerHTML = `<p class="say">What changed, and why it took so long.</p>`;
  else el.innerHTML = `<p class="say">Seven glasses and one lead make every part below.</p>`;
}
function route(first) {
  const id = location.hash.slice(1), v = VIEWS[id] ? id : 'lobby'; if (v === shown && !first) return; shown = v; Win.active = v; redraws = []; applyTheme(); const main = $('#main'); document.body.dataset.view = v;
  scrollTo(0, 0); renderLit(); VIEWS[v][0](main); glazeAll(main); Win.activate(v, first); if (v === 'lobby') Queue.tick(); for (const el of glazedSet) if (el.isConnected) glaze(el);
  if (!Queue.timer) document.title = pageTitle(); if (!first) main.focus({ preventScroll: true });
}
document.addEventListener('click', e => { const j = e.target.closest('[data-join]'), w = e.target.closest('[data-watch]'), q = e.target.closest('[data-q]'); if (j) handover(+j.dataset.join); if (w) handover(+w.dataset.watch, true); if (q) Queue.set({ join: 'waiting', leave: 'idle', start: 'handed' }[q.dataset.q]); });
document.addEventListener('change', e => { if (e.target.name === 'ql') { Queue.ladder = e.target.value; const v = e.target.value; renderLit(); $(`#lit input[value="${v}"]`)?.focus({ preventScroll: true }); } });
$('#foot').innerHTML = `<p>${esc(D.note)}</p><p>A hobby project's portal, not affiliated with the owner of Heroes of Might and Magic. <a href="#kit">The kit of this design</a></p>`;
wallTexture();
async function boot() {
  try { theme = sessionStorage.windowTheme ?? 'auto'; } catch { }
  Win.init(); Win.size(); route(true);
  await Promise.race([Promise.all(['850 100px Archivo', '400 16px "IBM Plex Sans"', '600 16px "JetBrains Mono"'].map(f => document.fonts.load(f))), new Promise(r => setTimeout(r, 2500))]).catch(() => { });
  for (const k in nameCache) delete nameCache[k]; Win.measure(); Win.go(); redraws.forEach(f => f()); let lastW = innerWidth;
  addEventListener('hashchange', () => route()); let tm; addEventListener('resize', () => { clearTimeout(tm); tm = setTimeout(() => { Win.size(); Win.go(); if (innerWidth !== lastW) { lastW = innerWidth; Floor.draw(); redraws.forEach(f => f()); } }, 120); });
}
/* a plastered wall, embossed from periodic noise */
function wallTexture() {
  const n = 256, cv = document.createElement('canvas'); cv.width = cv.height = n; const c = cv.getContext('2d'), im = c.createImageData(n, n), h = new Float32Array(n * n); let s = 7; const rnd = () => (s = (s * 16807) % 2147483647) / 2147483647;
  for (const [g, a] of [[8, .9], [20, .7], [52, .5], [128, .35]]) { const v = Float32Array.from({ length: g * g }, rnd); for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) { const u = x / n * g, w = y / n * g, i = u | 0, j = w | 0, fx = smooth(u - i), fy = smooth(w - j), q = (a, b) => v[(b % g) * g + a % g]; h[y * n + x] += a * lerp(lerp(q(i, j), q(i + 1, j), fx), lerp(q(i, j + 1), q(i + 1, j + 1), fx), fy); } }
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) { const e = h[y * n + x] - h[((y + 1) % n) * n + (x + 1) % n], k = 4 * (y * n + x), l = e * 2.1; im.data[k] = im.data[k + 1] = im.data[k + 2] = l > 0 ? 255 : 0; im.data[k + 3] = Math.min(60, Math.abs(l) * 46); }
  c.putImageData(im, 0, 0); document.documentElement.style.setProperty('--plaster', `url(${cv.toDataURL()})`);
}
boot();
