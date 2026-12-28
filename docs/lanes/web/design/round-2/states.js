/* What the hall tells: the states in which something is wrong or missing, allowing a browser, the halls nearby, the news.
   The states share one stage: two lamps on a pipe over a floor of hexagons. H.light always crosses both beams on one point;
   here each lamp hangs where it can be seen and aims for itself, so the stage paints its own light over the dimmed hall. */
{
const D = H.D, $ = H.$, $$ = H.$$, esc = H.esc, S = D.server;

/* ---- the stage ---- */
/* Everything is measured in the picture's width: x and y from its top left corner. The floor lies in perspective: a point X to the
   side and Z deep stands at x = .5 + X / Z, y = HZ + CAM / Z. Its hexagons are CELL wide; JS and the shader use the same numbers. */
const HZ = .2, CAM = .42, CELL = .1;
const SHADE = `#version 300 es
precision highp float;
uniform vec2 uR,uW,uQ; uniform vec3 uP,uO,uN; uniform vec4 uA,uB,uI; uniform float uK,uDay; out vec4 o;
float h(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
float fbm(vec2 p){return n(p)*.55+n(p*2.1+7.)*.3+n(p*4.3+3.)*.15;}
vec2 aim(vec4 q){return normalize(q.zw-q.xy);}
float pool(vec2 p,vec4 q,float r){vec2 e=(p-q.zw)/(vec2(1.,.42)*r/max(.45,abs(aim(q).y)));return dot(e,e);}
// intensity in x, position across the beam (-1..1) in y; with ends = 1 the beam ends in its pool on the floor
vec2 beam(vec2 p,vec4 q,float r,float ends,float seed){
  vec2 a=aim(q),v=p-q.xy;float len=length(q.zw-q.xy),s=dot(v,a),c=a.x*v.y-a.y*v.x,w0=.044*uK,w=w0+(r-w0)*s/len,t=c/max(w,.004);
  float edge=smoothstep(1.12,.6,abs(t)),core=exp(-t*t*2.2);
  float shaft=.84+.34*n(vec2(t*5.+seed,seed))*(1.-abs(t)*.4),haze=.66+.56*fbm(p*vec2(3.4,5.2)+seed);
  float i=edge*(.4+.78*core)*shaft*haze/(1.+s*s*2.6)*smoothstep(.0,.014,s);
  i*=mix(smoothstep(len*2.1,len*.9,s),mix(1.,smoothstep(1.25,.7,pool(p,q,r)),smoothstep(-.012,.012,p.y-q.w)),ends);
  return vec2(i,t);
}
vec4 hexc(vec2 p){vec2 s=vec2(1.,1.7320508);vec4 c=floor(vec4(p,p-vec2(.5,.8660254))/s.xyxy)+.5;vec4 q=vec4(p-c.xy*s,p-c.zw*s-vec2(.5,.8660254));return dot(q.xy,q.xy)<dot(q.zw,q.zw)?vec4(q.xy,c.xy):vec4(q.zw,c.zw+.37);}
float lens(vec2 p,vec2 l){vec2 d=p-l;float r=dot(d,d)/(uK*uK);return exp(-r/.0011)*.8+.00042/(r+.0012);}
void main(){
  vec2 px=vec2(gl_FragCoord.x,uR.y-gl_FragCoord.y),p=(px-uP.xy)/uP.z;
  vec2 A=beam(p,uA,uW.x,uQ.x,1.7)*vec2(uI.x,1.),B=beam(p,uB,uW.y,uQ.y,9.2)*vec2(uI.y,1.);
  float end=1.-smoothstep(uR.y*.86,uR.y,px.y),face=0.,line=0.,pa=0.,pb=0.,sa=0.,sb=0.;
  if(p.y>${HZ}+.06&&uI.z>0.){
    float z=${CAM}/(p.y-${HZ});vec2 q=vec2((p.x-.5)*z,z)/${CELL};vec4 c=hexc(q);vec2 g=abs(c.xy);float d=.5-max(dot(g,vec2(.5,.8660254)),g.x),aa=fwidth(q.x)+fwidth(q.y)*.6;
    float far=smoothstep(3.6,1.5,z)*uI.z*end*mix(.3,1.,smoothstep(-.55,.02,p.x))*mix(.22,1.,smoothstep(1.4,.86,p.y));line=smoothstep(.028+aa,.028,d)*far*clamp(.16/aa,0.,1.);face=far*(.72+.28*h(c.zw))*(1.-smoothstep(.028+aa,.028,d)*.75);
    float ea=pool(p,uA,uW.x),eb=pool(p,uB,uW.y);pa=smoothstep(1.2,.35,ea)*uI.x*uQ.x;pb=smoothstep(1.2,.35,eb)*uI.y*uQ.y;sa=exp(-ea*.32)*uI.x*uQ.x;sb=exp(-eb*.32)*uI.y*uQ.y;
  }
  float w=A.x*end,c=B.x*end,x=w*c;
  if(uDay<.5){
    vec3 wc=mix(vec3(1.,.62,.24),vec3(1.,.27,.13),smoothstep(-.7,.8,A.y)),cc=mix(uO,uN,smoothstep(-.8,.6,B.y));
    vec3 L=wc*w*1.45+cc*c*1.25+vec3(1.,.97,.93)*x*1.9;
    vec3 fl=vec3(1.,.66,.42)*(pa*.62+sa*.13)+mix(uO,uN,.7)*(pb*.55+sb*.11)+vec3(1.)*pa*pb*.6;
    L+=face*(vec3(.034,.02,.038)+fl);
    L+=vec3(1.,.82,.6)*lens(p,uA.xy)*uI.x+mix(uN,vec3(1.),.4)*lens(p,uB.xy)*uI.y;
    o=vec4(1.-exp(-L)+(h(gl_FragCoord.xy)-.5)/120.,1.);
  }else{
    vec3 ws=mix(vec3(1.,.82,.58),vec3(1.,.6,.46),smoothstep(-.7,.8,A.y)),cs=mix(uO,uN,smoothstep(-.8,.6,B.y));
    vec3 t=vec3(1.)-line*vec3(.085,.11,.11)-face*.012;
    float lw=clamp(w*1.2+(pa*.45+sa*.1)*face,0.,1.),lc=clamp(c*1.2+(pb*.45+sb*.1)*face,0.,1.);
    t*=mix(vec3(1.),ws,lw)*mix(vec3(1.),cs,lc);t=mix(t,vec3(1.,.95,.93),clamp(x*1.7+pa*pb*face*.4,0.,.72));
    o=vec4(t,1.);
  }
}`;
const TINT = { dark: { cold: [.06, .55, .58, .7, .93, 1], wrong: [.2, .5, .02, .78, 1, .3] }, light: { cold: [.5, .79, .8, .7, .9, .95], wrong: [.66, .84, .22, .84, .95, .5] } };
const cv = document.createElement('canvas'); cv.className = 'st-cv'; cv.setAttribute('aria-hidden', 'true');
let shown = '', gl = null, U = {}, host = null, run = false, last = 0, now = null, goal = null, seen = null, edge = 1.16;                                       // edge: the window's right side, in the picture's measure
function begin() {
  gl = cv.getContext('webgl2', { antialias: false, alpha: false, powerPreference: 'low-power' }); if (!gl) return;
  const mk = (t, s) => { const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x); if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(x)); return x; }, pr = gl.createProgram();
  gl.attachShader(pr, mk(gl.VERTEX_SHADER, '#version 300 es\nvoid main(){vec2 p=vec2(gl_VertexID%2*4-1,gl_VertexID/2*4-1);gl_Position=vec4(p,0,1);}')); gl.attachShader(pr, mk(gl.FRAGMENT_SHADER, SHADE)); gl.linkProgram(pr); gl.useProgram(pr);
  for (const k of ['uR', 'uP', 'uA', 'uB', 'uI', 'uW', 'uQ', 'uO', 'uN', 'uK', 'uDay']) U[k] = gl.getUniformLocation(pr, k);
}
/* A setting of the lamps: a, b: { at: the pivot, to: the target, on: 0..1, r: the spread there, ends: 1 when it falls on the floor }; k: the lamps' size; floor: 0..1; wrong: the second light is not ours and comes from outside the window */
const pack = c => [...c.a.to, c.a.on, c.a.r, ...c.b.to, c.b.on, c.b.r, c.floor ?? 1];
const HEAD = 70;                                                              // from a lamp's pivot to its lens, in thousandths at size 1
function draw() {
  if (!host) return; const c = goal.c, [ax, ay, ai, ar, bx, by, bi, br, fl] = now, lens = (l, x, y) => { const q = Math.atan2(y - l.at[1], x - l.at[0]), d = HEAD * c.k / 1000; return [l.at[0] + Math.cos(q) * d, l.at[1] + Math.sin(q) * d, q]; };
  const la = lens(c.a, ax, ay), lb = lens(c.b, bx, by);
  for (const [k, l, q, i] of [['a', c.a, la[2], ai], ['b', c.b, lb[2], c.wrong ? 0 : bi]]) for (const e of $$(`[data-lamp=${k}]`, host)) { e.firstElementChild.setAttribute('transform', `rotate(${(q * 180 / Math.PI).toFixed(2)}) scale(${c.k})`); e.style.setProperty('--on', H.clamp(i, 0, 1).toFixed(3)); }
  if (!gl || !seen) return; const t = TINT[H.dark ? 'dark' : 'light'][c.wrong ? 'wrong' : 'cold'];
  gl.uniform2f(U.uR, cv.width, cv.height); gl.uniform3f(U.uP, ...seen); gl.uniform4f(U.uA, la[0], la[1], ax, ay); gl.uniform4f(U.uB, ...(c.b.from ? [edge, by - (edge - bx) * .123] : lb.slice(0, 2)), bx, by); gl.uniform4f(U.uI, ai, bi, fl, 0); gl.uniform2f(U.uW, ar, br);
  gl.uniform2f(U.uQ, c.a.ends ?? 1, c.b.ends ?? 1); gl.uniform3f(U.uO, ...t.slice(0, 3)); gl.uniform3f(U.uN, ...t.slice(3)); gl.uniform1f(U.uK, c.k); gl.uniform1f(U.uDay, H.dark ? 0 : 1); gl.drawArrays(gl.TRIANGLES, 0, 3);
}
/* Lamps have weight: they travel to their aim in about a second and then stand. */
function frame(ms) {
  if (!host) { run = false; return; } const dt = Math.min(.08, (ms - last) / 1000 || .016), e = H.still.matches ? 1 : 1 - Math.exp(-dt * goal.speed); last = ms; let rest = true;
  now = now.map((v, i) => { const g = goal.v[i]; if (Math.abs(g - v) < .0008) return g; rest = false; return v + (g - v) * e; }); draw(); if (rest) run = false; else requestAnimationFrame(frame);
}
const go = () => { if (!run) { run = true; last = performance.now(); requestAnimationFrame(frame); } };
const aimAt = (c, speed = 4) => { goal = { c, v: pack(c), speed }; go(); };
function measure() {
  if (!host) return; const b = host.getBoundingClientRect(), p = $('.st-pic', host)?.getBoundingClientRect(); if (!p?.width || !b.width) return; const k = Math.min(1, 1300 / Math.max(b.width, b.height));
  if (cv.width !== Math.round(b.width * k) || cv.height !== Math.round(b.height * k)) { cv.width = Math.round(b.width * k); cv.height = Math.round(b.height * k); gl?.viewport(0, 0, cv.width, cv.height); }
  seen = [(p.left - b.left) * k, (p.top - b.top) * k, p.width * k]; edge = Math.max(1.12, (b.right - p.left) / p.width + .04); draw();
}
/* Puts the stage behind a section and switches the lamps on; returns what takes it away again. */
function stage(section, c, from) {
  if (!gl) begin(); host = section; section.prepend(cv); cv.hidden = !gl; section.classList.toggle('st-nogl', !gl);
  now = from || pack({ ...c, a: { ...c.a, on: 0 }, b: { ...c.b, on: 0 } }); goal = { c, v: pack(c), speed: 4 }; if (H.still.matches) now = pack(c);
  const ro = new ResizeObserver(measure); ro.observe(section); const dress = () => draw(); addEventListener('dress', dress); measure(); go();
  return () => { ro.disconnect(); removeEventListener('dress', dress); if (host === section) host = null; };
}

/* ---- what stands on the stage ---- */
/* A lamp seen from the side: clamp, yoke, a ribbed barrel, a lens and four doors, two of them seen edge on. Drawn for this site. */
const PIPE = .046;
const lamp = (k, at, z = 1) => { const x = at[0] * 1000, y = at[1] * 1000, up = (PIPE * 1000 - y), w = 7 * z;
  return `<g class="st-lamp ${k}" data-lamp="${k}" transform="translate(${x} ${y})"><g><path class="cb" d="M-98 6C-128 14-140-14-122-34"/><path class="bd" d="M-60-36L46-44V44L-60 36z"/><path class="bk" d="M-60-36L-90-31Q-101-29-101-17V17Q-101 29-90 31L-60 36z"/><path class="rb" d="M-91-28V28M-82-31V31M-73-33V33M-64-35V35M-6-38V38M30-41V41"/>
      <path class="hl" d="M-60-31L44-38.500M-88-26L-61-30"/><path class="gl" d="M58-41Q84 0 58 41z"/><path class="fi" d="M62-9l5 4-5 5 5 5-5 4"/><path class="lt" d="M58-41Q84 0 58 41z"/><rect class="bz" x="45" y="-49" width="14" height="98" rx="3"/><path class="hl" d="M48-46V-8"/>
      <path class="dr" d="M57-49L108-82L112-77L60-43z"/><path class="dr" d="M57 49L108 82L112 77L60 43z"/><path class="dl" d="M60-43L112-77M60 43L112 77"/></g>
    <path class="yk" d="M${-w} 0V${up + 16}H${w}V0z"/><path class="ye" d="M${-w + 1} 0V${up + 16}"/><circle class="kn" r="${13 * z}"/><circle class="kc" r="${5 * z}"/><path class="cl" d="M${-15 * z} ${up + 18}V${up - 4}a${15 * z} ${15 * z} 0 0 1 ${30 * z} 0V${up + 18}z"/><circle class="pi" cy="${up}" r="7"/></g>`; };
const pipe = `<defs><linearGradient id="st-metal" gradientUnits="userSpaceOnUse" x1="0" y1="-44" x2="0" y2="44"><stop offset="0" class="m2"/><stop offset=".22" class="m5"/><stop offset=".5" class="m1"/><stop offset=".86" class="m3"/><stop offset="1" class="m1"/></linearGradient>
  <linearGradient id="st-rod" gradientUnits="userSpaceOnUse" x1="-60" x2="200"><stop offset="0" class="m1" stop-opacity="0"/><stop offset="1" class="m1"/></linearGradient><linearGradient id="st-rod2" gradientUnits="userSpaceOnUse" x1="-60" x2="200"><stop offset="0" class="m5" stop-opacity="0"/><stop offset="1" class="m5"/></linearGradient></defs>
  <g><rect x="-60" y="${PIPE * 1000 - 7}" width="1500" height="14" fill="url(#st-rod)"/><rect x="-60" y="${PIPE * 1000 - 6}" width="1500" height="2.500" fill="url(#st-rod2)"/></g>`;
const at = (X, Z, up = 0) => [(500 + X / Z * 1000), (HZ + (CAM - up) / Z) * 1000];
const pts = a => a.map(p => p.map(v => v.toFixed(1)).join()).join(' ');
/* A hexagonal block on the floor: m rows deep (its Z), X cells to the side, r its width in cells, up its height. Only the faces the viewer sees. */
const block = (X, m, o = {}) => { const { r = .92, up = .03, cl = '', a = '' } = o, x = X * CELL, z = m * CELL * .8660254, w = r * CELL, V = [[.5, -.2887], [.5, .2887], [0, .5774], [-.5, .2887], [-.5, -.2887], [0, -.5774]].map(([u, v]) => [x + u * w, z + v * w]);
  const face = (i, j, c) => `<polygon class="${c}" points="${pts([at(...V[i], up), at(...V[j], up), at(...V[j]), at(...V[i])])}"/>`;
  return `<g class="st-bl ${cl}" ${a}>${x < -.01 ? face(0, 1, 'sd') : x > .01 ? face(3, 4, 'sd') : ''}${face(4, 5, 'fl')}${face(5, 0, 'fr')}<polygon class="tp" points="${pts(V.map(p => at(...p, up)))}"/></g>`; };
/* A table and its six seats, the far ones drawn first. */
const table = (seat, mid) => { const R = 2.350, six = [60, 120, 0, 180, 240, 300].map(d => block(Math.cos(d * Math.PI / 180) * R, 12 + Math.sin(d * Math.PI / 180) * R / .8660254, { r: 1.300, up: .03, cl: seat })), c = 12 * CELL * .8660254;
  const inlay = k => `<polygon class="st-in" points="${pts([[.5, -.2887], [.5, .2887], [0, .5774], [-.5, .2887], [-.5, -.2887], [0, -.5774]].map(([u, v]) => at(u * k * CELL, c + v * k * CELL, .06)))}"/>`;
  return six.slice(0, 4).join('') + block(0, 12, { r: 2.600, up: .06, cl: mid }) + inlay(2.200) + inlay(.7) + six.slice(4).join(''); };
const pic = (inner, over = '', cl = '') => `<div class="st-pic ${cl}"><svg viewBox="0 0 1000 820" aria-hidden="true">${inner}</svg>${over}</div>`;
const tag = (x, y, html, cl = '') => `<div class="st-tag ${cl}" style="left:${x * 100}%;top:${y / .82 * 100}%">${html}</div>`;

/* ---- the states: one frame ---- */
const facts = a => `<dl class="st-facts">${a.map(([k, v]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join('')}</dl>`;
const copy = (text, what) => `<button class="st-copy" data-copy="${esc(text)}" aria-label="Copy ${what}">${H.icon('copy')}</button>`;
const mono = (t, what) => `<span class="num">${esc(t)}</span>${what ? copy(t, what) : ''}`;
const state = (id, o) => H.screen(id, { title: () => o.title, theme: 'dark', light: { at: [.72, .2], dim: 0 }, lightPhone: { at: [.5, .1], dim: 0 },
  html: a => `<section class="st st-${id}"><div class="page st-g"><div class="st-t">${o.text(a)}</div>${o.pic(a)}</div></section>${o.below?.(a) || ''}${H.foot()}`,
  ready(main, a) { const s = $('.st', main), off = stage(s, o.lamps(a), o.from?.(a) || (shown === id && now)), end = o.ready?.(s, a, main); shown = id; return () => { off(); end?.(); }; } });
document.addEventListener('click', e => { const b = e.target.closest('.st-copy, [data-copy]'); if (!b) return; navigator.clipboard?.writeText(b.dataset.copy).catch(() => {}); b.classList.add('did'); H.say('Copied'); setTimeout(() => b.classList.remove('did'), 1400); });
/* While the server is away or full the bar must not go on counting its players. The core draws the bar once, so it gets its line back on leaving. */
const barSays = t => { const s = $('#bar .ident small'), l = $('#bar .latest'), was = s.textContent; s.textContent = t; l.style.visibility = 'hidden'; return () => { s.textContent = was; l.style.visibility = ''; }; };
const UP = { a: [.12, .15], b: [.88, .15] };                                   // where the two lamps hang

/* The server does not answer: both lamps out, their heads hanging. A try heats the filaments, and they cool again. */
const LOW = (i = 0) => ({ k: 1.75, floor: .8, a: { at: [.25, .25], to: [.315, .8], on: i, r: .2 }, b: { at: [.75, .25], to: [.685, .8], on: i, r: .2 } });
state('down', {
  title: 'No answer', lamps: () => LOW(),
  text: () => `<h1>The lamps are out</h1><p class="lead">${esc(S.name)} does not answer. It was last seen today at 21:14, three minutes ago. A restart takes about one.</p>
    <p class="st-next" id="st-next">Next try in <b class="num">24</b> s</p><div class="acts"><button class="btn go" id="st-try">Try now</button><a class="btn" href="#wiki">Read in the library</a></div>
    <p class="fine st-note">A running game is safe: the server writes every command down before it answers. The library and the news are files and need no server.</p>
    ${facts([['Address', mono(S.address, 'the address')], ['Tries so far', '<span class="num" id="st-n">3</span>'], ['What the browser reports', 'closed before the greeting, code <span class="num">1006</span>']])}`,
  pic: () => pic(pipe + table('dark', 'dark') + lamp('a', [.25, .25], 1.6) + lamp('b', [.75, .25], 1.6)),
  ready(s) {
    let left = 24, wait = 30, n = 3, busy = false; const T = new Set(), later = (f, ms) => { const t = setTimeout(() => { T.delete(t); f(); }, ms); T.add(t); }, line = $('#st-next', s), bar = barSays('no answer');
    const attempt = () => { if (busy) return; busy = true; line.innerHTML = 'Asking \u2026'; $('#st-try', s).disabled = true; if (!H.still.matches) [[.34, 0], [.04, 170], [.46, 300], [.1, 520], [.3, 640], [0, 980]].forEach(([i, ms]) => later(() => aimAt(LOW(i), 16), ms));
      later(() => { busy = false; n++; left = wait; wait = Math.min(120, wait * 2); $('#st-n', s).textContent = n; $('#st-try', s).disabled = false; tick(); H.say(`No answer. Next try in ${left} seconds`); }, 1500); };
    const tick = () => { line.innerHTML = `Next try in <b class="num">${left}</b> s`; };
    $('#st-try', s).onclick = attempt; const iv = setInterval(() => { if (busy) return; if (--left <= 0) attempt(); else tick(); }, 1000);
    return () => { clearInterval(iv); T.forEach(clearTimeout); bar(); };
  },
});

/* All connections are taken: sixty-four seats, all lit, and a sixty-fifth outside the light. */
const FULL = { k: 1, a: { at: UP.a, to: [.44, .58], on: 1, r: .4 }, b: { at: UP.b, to: [.55, .58], on: 1, r: .4 } };
const seats64 = () => { let o = ''; for (let m = 18; m >= 11; m--) for (const i of [-4, 3, -3, 2, -2, 1, -1, 0]) { const X = i + (m % 2 ? .5 : .25), t = X / 9 + .5; o += block(m % 2 ? i + .5 : i, m, { cl: t < .4 ? 'w' : t > .62 ? 'c' : 'n' }); } return o; };
state('full', {
  title: 'Every seat is taken', lamps: () => FULL,
  text: () => `<h1>Every seat is taken</h1><p class="lead">${esc(S.name)} holds 64 connections, and 64 are in use. This page asks again by itself; whoever asks first gets the next one, so there is no line to stand in.</p>
    <p class="st-next" id="st-next">Asking again in <b class="num">18</b> s</p><div class="acts"><button class="btn go" id="st-try">Ask now</button><a class="btn" href="#servers">Halls nearby</a></div>
    <p class="fine st-note">Still open, because they are files and take no seat: <a href="#wiki">the library</a>, <a href="#news">the news</a>.</p>
    ${facts([['In use', '<span class="num">64</span> of <span class="num">64</span>'], ['Longest anyone idles', '<span class="num">60</span> s without a game or a queue'], ['Set by the operator', '<code>connections = 64</code>']])}<p class="st-proto fine">Prototype: <button class="lnk" id="st-free">someone leaves</button></p>`,
  pic: () => pic(pipe + seats64() + block(1.500, 7, { cl: 'me', up: .02 }) + lamp('a', UP.a) + lamp('b', UP.b), tag(.5 + .15 / (7 * .0866), .955, 'You, the sixty-fifth', 'below')),
  ready(s) {
    let left = 18, over = false; const line = $('#st-next', s), bar = barSays('64 of 64 connections'), again = () => { left = 20; line.innerHTML = `Still full. Asking again in <b class="num">${left}</b> s`; H.say('Still full'); };
    $('#st-try', s).onclick = e => over ? location.hash = 'lobby' : again();
    $('#st-free', s).onclick = () => { over = true; const g = $$('.st-bl', s)[60]; g.classList.remove('w', 'c', 'n'); g.classList.add('out'); setTimeout(() => { g.classList.remove('out'); g.classList.add('you'); $('.me', s).classList.add('gone'); $('.st-tag', s).textContent = ''; line.innerHTML = 'A seat is free, and it is yours.'; $('#st-try', s).textContent = 'Enter the hall'; H.say('A seat is free, and it is yours'); $('.st-proto', s).hidden = true; }, H.still.matches ? 0 : 700); };
    const iv = setInterval(() => { if (over) return; if (--left <= 0) again(); else $('b', line).textContent = left; }, 1000); return () => { clearInterval(iv); bar(); };
  },
});

/* Pages and server of different versions: two beams that should meet and do not. */
const PV = S.protocol, SV = S.protocol + 1, APART = { k: 1, a: { at: UP.a, to: [.232, .64], on: 1, r: .15 }, b: { at: UP.b, to: [.768, .64], on: 1, r: .15 } };
const plinth = (X, n, cl) => { const p = at(X * CELL, 11 * CELL * .8660254, .05); return block(X, 11, { r: 2.500, up: .05, cl }) + `<text class="st-no" transform="translate(${p[0]} ${p[1] + 21}) scale(1 .6)">${n}</text>`; };
state('version', {
  title: 'Two versions', lamps: () => APART, from: () => pack({ ...APART, a: { ...APART.a, to: [.5, .6], on: .2 }, b: { ...APART.b, to: [.5, .6], on: .2 } }),
  text: () => { const say = `The pages at ${S.address.replace('wss', 'https')} speak protocol ${PV}, the server speaks ${SV}. They have to come from the same version.`;
    return `<h1>They miss each other</h1><p class="lead">These pages speak protocol ${PV}, the server speaks ${SV}. Neither guesses what the other means, so nothing is shown rather than something wrong.</p>
    <div class="acts"><button class="btn go" id="st-re">Load the pages again</button><button class="btn" data-copy="${esc(say)}">Copy a note for the operator</button></div>
    <p class="fine st-note" id="st-said">An old copy in this browser is the usual reason. If a fresh one says the same, the operator has updated the server and not the pages.</p>
    ${facts([['These pages', `protocol <span class="num">${PV}</span>`], ['The server', `protocol <span class="num">${SV}</span>`], ['Its last words', '<code>Goodbye { Protocol }</code>'], ['Address', mono(S.address, 'the address')]])}`; },
  pic: () => pic(pipe + block(0, 11, { r: 1.500, up: .004, cl: 'gap' }) + plinth(-2.550, PV, 'w') + plinth(2.550, SV, 'c') + lamp('a', UP.a) + lamp('b', UP.b), tag(.232, .765, 'These pages', 'below') + tag(.768, .765, 'The server', 'below') + tag(.5, .5, 'Here they<br>should meet', 'below')),
  ready(s) { $('#st-re', s).onclick = () => { $('#st-said', s).innerHTML = `<b>Loaded again, still ${PV}.</b> So it is not this browser. The operator has to put up the pages that came with the server.`; now = pack({ ...APART, a: { ...APART.a, on: 0 } }); go(); H.say(`Loaded again, still protocol ${PV}`); }; },
});

/* Another key: our own second lamp is out, and a light that is not ours comes in low from the side. */
const NEWKEY = 'b7e1 09c4 d13e 706b', groups = S.key.split(' ');
const keyLine = (key, other) => key.split(' ').map((g, i) => g === other.split(' ')[i] ? `<span>${g}</span>` : `<mark>${g}</mark>`).join(' ');
state('key', {
  title: 'Another key', lamps: () => ({ k: 1, wrong: 1, a: { at: UP.a, to: [.47, .62], on: .85, r: .15 }, b: { at: UP.b, from: 'outside', to: [.47, .585], on: 1.2, r: .15, ends: 0 } }),
  text: () => `<h1>Another key answers</h1><p class="lead">The server at <span class="nb">${esc(S.address.replace('wss://', ''))}</span> proves itself with a key this browser does not know. Either the operator replaced it, or somebody else is answering.</p>
    <dl class="st-keys quiet"><div><dt>Known since 3 October</dt><dd class="num">${keyLine(S.key, NEWKEY)}</dd></div><div class="new"><dt>Answering now</dt><dd class="num">${keyLine(NEWKEY, S.key)}</dd></div><p class="fine">Two of four groups differ. The first two matching proves nothing: a key can be made to begin like another.</p></dl>
    <p class="st-warn">Do not log in and do not allow this browser anything. Ask the operator over another channel, one that does not run through this server.</p>
    <div class="acts"><a class="btn go" href="#news">Stay away</a><button class="lnk" id="st-know" aria-expanded="false" aria-controls="st-sure">I know why it changed</button></div>
    <form class="st-sure" id="st-sure" hidden><label for="st-last">Then type the last group of the new key <em>as the operator told you</em>, not as it stands above.</label><div><input class="field num" id="st-last" maxlength="4" autocomplete="off" spellcheck="false" placeholder="four characters"><button class="btn" disabled>Know this key from now on</button></div><p class="fine" id="st-ans" role="status"></p></form>
    ${facts([['Address', mono(S.address)], ['Certificate', 'valid, and no help here: it names the address, not the hall'], ['Sent to this server', 'nothing but the greeting']])}`,
  pic: () => pic(pipe + block(-.35, 11, { r: 1.5, up: .035, cl: 'you' }) + lamp('a', UP.a) + lamp('b', UP.b), tag(.5 - .035 / .9526, .725, 'You', 'below') + tag(.88, .3, 'Our lamp is out', 'below edge') + tag(.87, .635, 'This one is not ours', 'below edge')),
  ready(s) {
    const f = $('#st-sure', s), i = $('#st-last', s), b = $('button', f), k = $('#st-know', s), ans = $('#st-ans', s), end = NEWKEY.slice(-4);
    k.onclick = () => { f.hidden = !f.hidden; k.setAttribute('aria-expanded', !f.hidden); if (!f.hidden) i.focus(); };
    i.oninput = () => { const v = i.value.trim().toLowerCase(), full = v.length === 4; b.disabled = v !== end; ans.textContent = full && v !== end ? 'That is not this key. Whoever answers here is not who the operator means.' : ''; };
    f.onsubmit = e => { e.preventDefault(); if (!b.disabled) { ans.innerHTML = 'Known from now on. <a href="#lobby">Enter the hall</a>'; b.disabled = true; } }; return barSays('unknown key');
  },
});

/* No such page: a table nobody has sat down at. */
state('lost', {
  title: 'No such page', lamps: () => ({ k: 1, a: { at: UP.a, to: [.47, .6], on: 1, r: .25 }, b: { at: UP.b, to: [.53, .6], on: 1, r: .25 } }),
  text: () => { const h = decodeURIComponent(location.hash.slice(1)); return `<h1>Nobody sits here</h1><p class="lead">There is no page at ${h && h !== 'lost' ? `<code>#${esc(h.slice(0, 60))}</code>` : 'this address'}. It may have moved, or it was never dealt.</p>
    <div class="acts"><a class="btn go" href="#lobby">To the tables</a><a class="btn" href="#wiki">Search the library</a></div><p class="fine st-note">Six free seats, all the same. If a link on this site brought you here, the link is wrong and not you.</p>`; },
  pic: () => pic(pipe + table('free', 'table') + lamp('a', UP.a) + lamp('b', UP.b)),
});

/* ---- allowing this browser ---- */
/* Two lamps, two plates, one code: the page's in the warm light, the client's in the cold. When both are the same and the client says yes, both lamps meet on one. */
const CODE = 'K7-RIME-42', TILL = '27 January 2027', PLATE = [.375, .63];
const AL = (a, b, ta = PLATE[0], tb = PLATE[1]) => ({ k: 1, floor: .55, a: { at: UP.a, to: [.5, ta], on: a, r: .2, ends: 0 }, b: { at: UP.b, to: [.5, tb], on: b, r: .2, ends: 0 } });
const ALLOW = {
  waiting: { step: 1, lamps: AL(1, 0), now: `<div class="acts"><button class="btn go" id="st-open">Open the client</button><span class="fine">The code holds for <b class="num" id="st-left">4:32</b></span></div>` },
  compare: { step: 2, lamps: AL(1, 1), now: `<p class="st-warn">Same code on both? Then press Allow in the client. This page cannot do it for you, and that is the point.</p><div class="acts"><a class="btn" href="#allow/expired">They differ</a><span class="fine">The code holds for <b class="num" id="st-left">3:58</b></span></div>` },
  allowed: { step: 3, lamps: AL(1.1, 1.1, .49, .49), now: `<div class="acts"><a class="btn go" href="#queue">To the ranked queue</a><button class="btn" id="st-revoke">Take it back</button></div>` },
  expired: { step: 1, lamps: AL(.13, 0), now: `<p class="st-warn">The code has run out and is worth nothing now. Nothing was allowed.</p><div class="acts"><a class="btn go" href="#allow/waiting">Make a new code</a></div>` },
};
const plate = (y, who, code, note, cl = '') => `<div class="st-plate glass cut ${cl}" style="top:${y / .82 * 100}%"><p><b>${who}</b><span>${note}</span></p><div class="num">${code}</div></div>`;
state('allow', {
  title: 'Allow this browser', lamps: a => (ALLOW[a] || ALLOW.waiting).lamps,
  text: a => { const s = ALLOW[a] || ALLOW.waiting, st = [['This browser made a key of its own', 'The client will call it \u201cFirefox on Linux, 28 December\u201d. The secret half never leaves this browser.'], ['Your client is asked', 'The link opens it. It has to be logged in; that is where your password stays.'], ['Compare, then allow it there', 'Both show the same short code. If they differ, somebody else is asking.']];
    return `<h1>Allow this browser</h1><p class="lead">The web has no password. A page\u2019s code comes from whoever runs the server, and a password typed into it would be theirs to read. So your client vouches for this browser instead.</p>
    <ol class="st-steps">${st.map(([t, x], i) => `<li class="${i < s.step ? 'done' : i === s.step ? 'on' : ''}"${i === s.step ? ' aria-current="step"' : ''}><i>${i < s.step ? H.icon('tick') : i + 1}</i><div><b>${t}</b><span>${x}</span></div></li>`).join('')}</ol>${s.now}
    <p class="st-proto fine">Prototype: ${[['waiting', 'waiting for the client'], ['compare', 'codes side by side'], ['allowed', 'allowed'], ['expired', 'expired']].map(([k, n]) => `<a href="#allow/${k}"${(ALLOW[a] ? a : 'waiting') === k ? ' aria-current="true"' : ''}>${n}</a>`).join(', ')}</p>`; },
  pic: a => { const none = CODE.replace(/[^-]/g, '\u00b7'), me = 'Your client';
    return pic(pipe + lamp('a', UP.a) + lamp('b', UP.b), a === 'allowed' ? plate(.49, 'This browser is allowed', '30 days', `until ${TILL}, for the ranked queue`, 'both') : plate(PLATE[0], 'This page', a === 'expired' ? `<s>${CODE}</s>` : CODE, a === 'expired' ? 'ran out at 21:22' : 'made just now', a === 'expired' ? 'w off' : 'w')
      + plate(PLATE[1], me, a === 'compare' ? CODE : none, a === 'compare' ? 'shows the same' : a === 'expired' ? 'was never opened' : 'not opened yet', a === 'compare' ? 'c' : 'c off'), 'st-codes'); },
  below: () => `<section class="page st-may"><div class="quiet pad"><h2>For 30 days, for the queue only</h2><div><div><h3>It may</h3><ul>${['wait in a ranked queue as you', 'answer a match that is found', 'read your standing and your games'].map(t => `<li>${H.icon('tick')}${t}</li>`).join('')}</ul></div>
      <div><h3>It may never</h3><ul>${['join or play a game', 'change your key or your name', 'allow another browser'].map(t => `<li>${H.icon('x')}${t}</li>`).join('')}</ul></div>
      <div><h3>Taking it back</h3><p>Here, with one press, or in the client under Account, Browsers. The server forgets the key at once; a queue it was waiting in is left.</p><p>At worst a stolen browser costs you ranked matches until you notice.</p></div></div></div></section>`,
  ready(s, a) {
    const open = $('#st-open', s), rev = $('#st-revoke', s), left = $('#st-left', s);
    if (open) open.onclick = () => H.handover({ title: 'Allow this browser', text: 'The client shows the code and asks you. Until you say yes there, nothing is allowed.', link: 'allow/' + CODE, go: 'Open the client', then: () => { location.hash = 'allow/compare'; } });
    if (rev) rev.onclick = () => { const d = H.dialog('<h2 id="dlg-t">Take it back?</h2><p>This browser leaves the queue and has to ask again next time. Your account, your rating and your games stay as they are.</p><div class="acts"><button class="btn go" data-yes>Take it back</button><button class="btn" data-close>Keep it</button></div>'); $('[data-yes]', d).onclick = () => { d.close(); location.hash = 'allow/waiting'; }; };
    if (!left) return; let [m, x] = left.textContent.split(':').map(Number), t = m * 60 + x; const iv = setInterval(() => { t--; left.textContent = H.mmss(Math.max(0, t)); if (t <= 0) location.hash = 'allow/expired'; }, 1000); return () => clearInterval(iv);
  },
});

/* ---- halls nearby ---- */
/* The same floor. The two lamps light this hall and no other; from here the light is handed on, and every step takes some of it. */
const [HERE, SINK, NORD] = D.servers, FAR = [[-.24, 9.800], [.34, 14.500], [.36, 26]], R3 = 2.700;
const strip = (i, j, w0, w1, id, o0, o1) => { const g = k => [FAR[k][0], FAR[k][1] * CELL * .8660254], [a, b] = [g(i), g(j)], d = [b[0] - a[0], b[1] - a[1]], l = Math.hypot(...d), u = [d[0] / l, d[1] / l], v = [-u[1], u[0]], P = (s, t) => at(a[0] + u[0] * s + v[0] * t, a[1] + u[1] * s + v[1] * t), e = l - .06, p = [P(0, w0), P(e, w1), P(e, -w1), P(0, -w0)], q = [P(.1, 0), P(e, 0)];
  return `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${q[0][0]}" y1="${q[0][1]}" x2="${q[1][0]}" y2="${q[1][1]}"><stop offset="0" class="lz" stop-opacity="${o0}"/><stop offset="1" class="lz" stop-opacity="${o1}"/></linearGradient><polygon class="st-ray" points="${pts(p)}" fill="url(#${id})"/>`; };
const hall3 = (i, cl) => block(FAR[i][0] / CELL, FAR[i][1], { r: R3, up: .05, cl });
const spot = (i, dy = 0) => { const p = at(FAR[i][0], FAR[i][1] * CELL * .8660254, .05); return [p[0] / 1000, p[1] / 1000 + dy]; };
const relayed = (s, steps, by) => `<article><div><h3>${esc(s.name)}</h3><p>Vouched for by <b>${esc(by)}</b>, ${steps === 1 ? 'one step' : 'two steps'} from here</p></div>
  <dl><div><dt>Address</dt><dd>${mono(s.address, 'the address of ' + s.name)}</dd></div><div><dt>Public key</dt><dd>${mono(s.key, 'the key of ' + s.name)}</dd></div><div><dt>There now</dt><dd><span class="num">${s.online}</span> online, <span class="num">${s.games}</span> games</dd></div><div><dt>Protocol</dt><dd><span class="num">${s.protocol}</span>${s.protocol === S.protocol ? ', the same as here' : ''}</dd></div></dl>
  <div class="st-visit"><button class="btn" data-visit="${s.name}">${s.protocol === S.protocol ? 'Visit this hall' : 'Open its own pages'}</button>${s.protocol === S.protocol ? '' : `<p class="fine"><b>Speaks protocol ${s.protocol}, these pages speak ${S.protocol}.</b> Its card can be read here, its tables cannot.</p>`}</div></article>`;
H.screen('servers', { title: () => 'Halls nearby', theme: 'dark', light: { at: [.72, .2], dim: 0 }, lightPhone: { at: [.5, .1], dim: 0 },
  html: () => `<section class="st st-servers"><div class="page st-g"><div class="st-t"><h1>Halls nearby</h1><p class="lead">There is no central list. A hall is shown here because a hall you know vouches for it, and it is contacted only when you pick it.</p>
      <div class="glass cut st-here" data-bend="60"><p class="fine">You are here</p><h2>${esc(HERE.name)}</h2><dl><div><dt>Address</dt><dd>${mono(HERE.address, 'the address')}</dd></div><div><dt>Public key</dt><dd>${mono(HERE.key, 'the key')}</dd></div><div><dt>Tonight</dt><dd><span class="num">${HERE.online}</span> online, <span class="num">${HERE.games}</span> games</dd></div><div><dt>Protocol</dt><dd class="num">${HERE.protocol}</dd></div>
        <div class="wide"><dt>Its ladders</dt><dd>${D.ladders.filter(l => l.live).map(l => `<a href="#ladder">${esc(l.name)}</a> <span class="dim">(${l.players})</span>`).join(', ')}</dd></div></dl></div></div>
      ${pic(pipe + hall3(2, 'n h3') + strip(1, 2, .03, .13, 'st-l2', .5, .12) + hall3(1, 'n h2') + strip(0, 1, .035, .14, 'st-l1', .95, .3) + hall3(0, 'n') + lamp('a', [.08, .15]) + lamp('b', [.5, .15]),
        tag(...spot(0), `<b>${esc(HERE.name)}</b>`, 'on') + tag(...spot(1), `<b>${esc(SINK.name)}</b>`, 'on') + tag(spot(2)[0], spot(2)[1] - .085, `<b>${esc(NORD.name)}</b><span>two steps</span>`, 'far') + tag(spot(1)[0] + .02, spot(1)[1] + .115, 'one step', 'below'))}</div></section>
    <section class="page st-relay"><h2>Passed on from hall to hall</h2><p class="dim">Each card is signed by the hall it describes and carried here unread. A vouch says who they are, not whether they are any good.</p><div class="quiet">${relayed(SINK, 1, HERE.name)}${relayed(NORD, 2, SINK.name)}</div></section>${H.foot()}`,
  ready(main) {
    const s = $('.st', main), off = stage(s, { k: .95, a: { at: [.08, .15], to: [.235, .66], on: 1, r: .19 }, b: { at: [.5, .15], to: [.24, .66], on: 1, r: .19 } });
    $$('[data-visit]', main).forEach(b => b.onclick = () => { const x = D.servers.find(v => v.name === b.dataset.visit), same = x.protocol === S.protocol, host = x.address.replace('wss://', '');
      H.dialog(`<h2 id="dlg-t">${same ? 'Visit' : 'To the pages of'} ${esc(x.name)}</h2><p>${same ? 'This is the first time this browser speaks to it. It will see your network address, as every server does, and it has to prove that it holds the key its card names.' : `Its pages speak its own protocol, ${x.protocol}. You leave this hall, and it will see your network address.`}</p><code class="addr">${same ? esc(x.address) : 'https://' + esc(host)}<br>${esc(x.key)}</code><p class="fine">Its ladders are its own. Your rating stays here.</p><div class="acts"><button class="btn go" data-close>${same ? 'Visit' : 'Go there'}</button><button class="btn" data-close>Stay here</button></div><p class="fine">Prototype: nothing is contacted.</p>`); });
    return off;
  },
});

/* ---- the news ---- */
const KIND = { release: ['Release', '<path d="M8 .8L14.300 4.400V11.600L8 15.200L1.700 11.600V4.400z" fill="currentColor"/>'], 'dev log': ['Dev log', '<path d="M8 1.600L13.600 4.800V11.200L8 14.400L2.400 11.200V4.800z" fill="none" stroke="currentColor" stroke-width="1.500"/><path d="M5 6.200h6M5 8.200h6M5 10.200h3.500" stroke="currentColor" stroke-width="1.300"/>'], event: ['This hall', '<path d="M.8 1.500h4L12 14.500H8z" fill="var(--warm)"/><path d="M15.200 1.500h-4L4 14.500h4z" fill="var(--cold)" style="mix-blend-mode:multiply"/>'] };
const kind = t => `<span class="st-kind"><svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">${KIND[t][1]}</svg>${KIND[t][0]}</span>`;
/* What a change is, told by a sign, a word and only then a colour. */
const SIGN = { added: ['ad', 'M8 2.500v11M2.500 8h11'], changed: ['ch', 'M2.500 5.500h10M9.500 2.500l3 3-3 3M13.500 11h-10'], fixed: ['fx', 'M2.500 8.500l3.600 3.800 7.400-8.300'], 'known gap': ['gp', 'M1.500 8h4.200M10.300 8h4.200'] };
const changes = a => `<ul class="st-chg">${a.map(([k, t]) => `<li class="${SIGN[k][0]}"><b><svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true"><path d="${SIGN[k][1]}" fill="none" stroke="currentColor" stroke-width="2.200"/></svg>${H.cap(k)}</b><span>${esc(t)}</span></li>`).join('')}</ul>`;
const title = t => esc(t).replace(/0x[0-9a-f\u2026]+/, m => `<span class="hash">${m}</span>`);
const shortDate = iso => { const [d, m] = H.date(iso).split(' '); return `<time datetime="${iso}"><b class="num">${d}</b> ${m}</time>`; };
const day = (iso, n) => { const d = new Date(iso + 'T12:00Z'); d.setUTCDate(d.getUTCDate() + n); return d.toISOString().slice(0, 10); }, gap = (a, b) => Math.round((new Date(b) - new Date(a)) / 864e5);
/* What is coming, as the floor has it: a row of nights, each one a place. Those of the running season are lit, the one evening burns brighter. */
function nights() {
  const ev = D.news.map((n, i) => ({ ...n, i })).filter(n => n.runs && n.runs[1] >= D.today), one = ev.find(e => e.runs[0] === e.runs[1]), run = ev.find(e => e.runs[0] !== e.runs[1]), from = run.runs[0], n = gap(from, run.runs[1]) + 1, now = gap(from, D.today), eve = gap(from, one.runs[0]);
  const cell = i => { const iso = day(from, i), d = +iso.slice(8), c = i < now ? 'past' : i === now ? 'now' : i === eve ? 'eve' : ''; return `<li class="${c}"${d === 1 ? ` data-m="${H.date(iso).split(' ')[1]}"` : ''}><i></i><span>${d}</span></li>`; };
  return `<section class="page st-next-up" style="--n:${n};--eve:${eve}"><h2>Coming up</h2>
    <div class="e1"><p class="when"><b>${H.date(one.runs[0])}</b>in ${gap(D.today, one.runs[0])} days</p><h3><a href="#post/${one.i}">${esc(one.title)}</a></h3><p>${esc(one.text.replace(/^31 December, /, '').replace(/^./, c => c.toUpperCase()))}</p></div>
    <div class="e2"><p class="when"><b>until ${H.date(run.runs[1], false).replace(' 2027', '')}</b>${gap(D.today, run.runs[1])} days left</p><h3><a href="#post/${run.i}">${esc(run.title)}</a></h3><p>${esc(run.text)}</p></div>
    <ol class="st-nights" aria-hidden="true">${Array.from({ length: n }, (_, i) => cell(i)).join('')}</ol><p class="fine st-key2" aria-hidden="true"><span><i class="past"></i>played</span><span><i class="now"></i>today</span><span><i></i>season 3, still to come</span><span><i class="eve"></i>the casual evening</span></p></section>`;
}
const rules = () => `<section class="page st-rules"><h2>The rules, by their hash</h2><p class="dim">A hash covers every number and every flag. When one of them changes it changes, and the ladders that play it start a new season. Old replays keep theirs.</p><ol>${D.rulesets.map((r, i) => `<li><time datetime="${r.date}">${H.date(r.date)}${i ? '' : ', in force'}</time><p class="hash num" title="${r.hash}">0x${r.hash.slice(0, 4)}<span>\u2026</span>${r.hash.slice(-4)}${copy(r.hash, 'the whole hash')}</p><p>${H.cap(esc(r.what))}</p></li>`).join('')}</ol></section>`;
let only = 'all';
H.screen('news', { title: () => 'News', theme: 'light', light: { at: [.7, .3], dim: .72 }, lightPhone: { at: [.62, .3], dim: .5 },
  html() {
    const [a] = D.news, rest = D.news.map((n, i) => ({ ...n, i })).slice(1);
    return `<header class="page top st-nh"><h1>News</h1></header>
    <article class="page"><div class="glass cut st-lead" data-bend="110" data-bezel="40"><div><p class="st-meta">${kind(a.type)}<span>${H.date(a.date)}, ${H.dayAgo(a.date)}</span></p><h2><a href="#post/0">${title(a.title)}</a></h2><p class="lead">${esc(a.text)}</p><a class="btn go" href="#post/0">Read it</a></div>${changes(a.changes)}</div></article>
    ${nights()}
    <section class="page st-list"><div class="st-lh"><div><h2>Before that</h2><p class="dim">What the project releases and writes down, and what this hall does on its own account.</p></div><div class="seg" role="group" aria-label="Show">${[['all', 'Everything'], ['release', 'Releases'], ['dev log', 'Dev logs'], ['event', 'This hall']].map(([k, n]) => `<button data-only="${k}" aria-pressed="${k === only}">${n}</button>`).join('')}</div></div>
      <ol class="quiet">${rest.map(n => `<li data-kind="${n.type}"${only === 'all' || only === n.type ? '' : ' hidden'}><p class="st-d">${shortDate(n.date)}${kind(n.type)}</p><h3><a href="#post/${n.i}">${title(n.title)}</a></h3><div><p>${esc(n.text)}</p>${n.changes.length ? changes(n.changes) : ''}</div></li>`).join('')}</ol></section>
    ${rules()}${H.foot()}`;
  },
  ready(main) { const l = $('.st-list', main); l.onclick = e => { const b = e.target.closest('[data-only]'); if (!b) return; only = b.dataset.only; let n = 0; $$('[data-only]', l).forEach(x => x.setAttribute('aria-pressed', x === b)); $$('ol > li', l).forEach(x => { x.hidden = only !== 'all' && x.dataset.kind !== only; n += !x.hidden; }); H.say(H.plural(n, 'entry', 'entries')); }; },
});

/* ---- a post ---- */
/* The newest post's figure: the smallest map on which the mouse's search takes the dearer way. Prices from ADV-MOV-003: grass 100, swamp 175,
   a dirt road 75 between two of its tiles, a diagonal by the root of two. By hand 5 x 100 + 175 = 675; by the computer's routine 100 x 3 + 141 + 75 + 106 = 622. */
function sketch() {
  const Q = 76, X = c => 20 + c * Q + Q / 2, Y = r => 16 + r * Q + Q / 2, road = ['4,2', '5,2', '6,1', '4,3'], tree = ['0,0', '1,0', '2,0', '3,0', '4,0', '5,0', '7,0', '7,1', '7,2', '6,2', '6,3', '7,3', '5,3', '6,0'], swamp = '5,1'; let t = '';
  for (let y = 0; y < 4; y++) for (let x = 0; x < 8; x++) { const k = `${x},${y}`, px = 20 + x * Q, py = 16 + y * Q; t += `<rect class="${k === swamp ? 'sw' : 'gr'}" x="${px + 1}" y="${py + 1}" width="${Q - 2}" height="${Q - 2}"/>`;
    if (tree.includes(k)) t += [[.3, .74, 15], [.68, .82, 17], [.52, .5, 13]].map(([a, b, z]) => `<path class="tr" d="M${px + a * Q} ${py + b * Q - z * 2.100}l${z} ${z * 1.900}h${-2 * z}z"/>`).join('');
    if (k === swamp) t += [[.2, .3], [.6, .22], [.42, .72], [.76, .66]].map(([a, b]) => `<path class="wv" d="M${px + a * Q - 8} ${py + b * Q}q4-5 8 0t8 0"/>`).join(''); }
  const L = (p, c) => `<polyline class="${c}" points="${p.map(q => q.join()).join(' ')}"/>`, hand = [0, 1, 2, 3, 4, 5].map(c => [X(c), Y(1) - (c > 3 ? 6 : 7)]).concat([[X(6) - 20, Y(1) - 5]]), comp = [[X(0), Y(1) + 7], [X(1), Y(1) + 7], [X(2), Y(1) + 7], [X(3), Y(1) + 7], [X(4), Y(2)], [X(5), Y(2)], [X(6) - 14, Y(1) + 18]];
  return `<figure class="st-fig"><svg viewBox="20 16 608 304" role="img" aria-label="A small map. The route by hand runs straight through a swamp tile to the gate and costs 675 movement points. The computer's route steps down onto a road beside it and costs 622.">${t}<path class="rd" d="M${X(4)} ${16 + 4 * Q}V${Y(2)}H${X(5)}L${X(6)} ${Y(1)}"/>${L(comp, 'cl')}${L(hand, 'hl')}${hand.slice(1, 6).map(p => `<circle class="hd" cx="${p[0]}" cy="${p[1]}" r="5"/>`).join('')}${comp.slice(1, 6).map(p => `<rect class="cd" x="${p[0] - 4.500}" y="${p[1] - 4.500}" width="9" height="9"/>`).join('')}
    <g transform="translate(${X(0)} ${Y(1)})"><circle class="hr" r="19"/><path class="hf" d="M-5-10V12M-5-10l13 5-13 5z"/></g><g transform="translate(${X(6)} ${Y(1)})"><path class="gt" d="M-19 20V-14h7v6h7v-6h10v6h7v-6h7V20H8V7a8 8 0 0 0-16 0v13z"/></g></svg>
    <figcaption><span class="k1"><i></i>By hand: <b class="num">675</b> movement points</span><span class="k2"><i></i>By the computer\u2019s routine: <b class="num">622</b></span><p>The mouse\u2019s search stops as soon as it has reached the gate, and it reached it through the swamp. Grass costs 100 a step, swamp 175, the road 75.</p></figcaption></figure>`;
}
/* Where a post touches the rest of the site */
const SEE = { 0: [['quirk/ADV-QUIRK-71', 'The mouse search\u2019s slips', 'quirk'], ['rule/ADV-MOV-012', 'A hero\u2019s route to a tile', 'rule'], ['rule/ADV-MOV-009', 'Flying', 'rule'], ['season/2', 'Season 2, closed by this change', 'season']], 1: [['ladder', 'Open Field, as it stands', 'ladder'], ['season/2', 'Season 2, how it ended', 'season'], ['tiers', 'What a deviation is', 'tiers']], 2: [['lobby', 'The tables', 'lobby']],
  3: [['quirk/Q-0003', 'No luck without a hero', 'quirk'], ['rule/BAT-LCK-002', 'Lucky strike', 'rule']], 4: [['servers', 'Halls nearby, and what they speak', 'halls']], 5: [['rule/BAT-MAG-006', 'Chain Lightning', 'rule']] };
const linked = t => esc(t).replace(/&#39;/g, '\u2019').replace('quirk.adventure.route_slips', '<a href="#quirk/ADV-QUIRK-71"><code>quirk.adventure.route_slips</code></a>').replace(/base:(faithful|strict-fixed)/g, m => `<code>${m}</code>`).replace('starts a season', '<a href="#season/2">starts a season</a>');
H.screen('post', { title: a => D.news[+a || 0]?.title || 'A post', theme: 'light', light: { at: [.8, .42], dim: .68 }, lightPhone: { at: [.8, .5], dim: .4 },
  html(a) {
    const i = H.clamp(+a || 0, 0, D.news.length - 1), n = D.news[i], new1 = D.news[i - 1], old = D.news[i + 1], body = n.body || [], r = i ? null : D.rulesets, go = (k, m, w) => m ? `<a class="${w}" href="#post/${k}"><span>${w === 'nw' ? 'Newer' : 'Older'}, ${H.date(m.date)}</span><b>${title(m.title)}</b></a>` : `<p class="${w}"><span>${w === 'nw' ? 'Newer' : 'Older'}</span><b>${w === 'nw' ? 'Nothing yet' : 'That was the first one here'}</b></p>`;
    return `<article class="st-post"><header class="page top"><h1>${title(n.title)}</h1><p class="st-meta">${kind(n.type)}<span>${H.date(n.date, true)}</span><span>by ${esc(n.by)}</span><a href="#news">All news</a></p></header>
    <div class="page st-pg"><div class="quiet st-body"><p class="st-first">${linked(n.text)}</p>${body.length ? `<p>${linked(body[0])}</p>${sketch()}${body.slice(1).map(b => `<p>${linked(b)}</p>`).join('')}` : `<p class="fine st-stub">Only the newest post is written out in this prototype. This one has its headline and the best line of it.</p>`}</div>
      <aside class="glass cut">${n.changes.length ? `<section><h2>What changed</h2>${changes(n.changes)}</section>` : ''}${n.runs ? `<section><h2>When</h2><p>${n.runs[0] === n.runs[1] ? H.date(n.runs[0], true) + ', one evening' : `${H.date(n.runs[0], true)} to ${H.date(n.runs[1], true)}`}</p></section>` : ''}
        ${r ? `<section><h2>The hash</h2><dl class="st-hash"><div><dt>From ${H.date(r[0].date)}</dt><dd class="num">0x${r[0].hash.slice(0, 8)}<br>${r[0].hash.slice(8)}${copy(r[0].hash, 'the new hash')}</dd></div><div><dt>Until then</dt><dd class="num dim">0x${r[1].hash.slice(0, 8)}<br>${r[1].hash.slice(8)}</dd></div></dl></section>` : ''}
        <section><h2>In the hall</h2><ul class="st-see">${SEE[i].map(([h, t, k]) => `<li><a href="#${h}">${t}</a>${/quirk|rule/.test(k) ? `<code>${h.split('/')[1]}</code>` : ''}</li>`).join('')}</ul></section></aside></div>
    <nav class="page st-pn" aria-label="Other posts">${go(i + 1, old, 'ol')}${go(i - 1, new1, 'nw')}</nav></article>${H.foot()}`;
  } });
}
