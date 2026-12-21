/* Direction "liquid": glass that refracts a pool of colour. No framework, no build. */
'use strict';
const D = window.DATA;
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const esc = v => String(v ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const cap1 = s => s.charAt(0).toUpperCase() + s.slice(1);
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const lerp = (a, b, t) => a + (b - a) * t;
const mq = q => matchMedia(q);
const still = mq('(prefers-reduced-motion: reduce)');
const solid = mq('(prefers-reduced-transparency: reduce)');
const root = document.documentElement;

/* ------------------------------------------------------------------ colour */
const hex = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16) / 255);
const lin = c => c <= .04045 ? c / 12.92 : ((c + .055) / 1.055) ** 2.4;
function lab(h) {
  const [r, g, b] = hex(h).map(lin);
  const l = Math.cbrt(.4122214708 * r + .5363325363 * g + .0514459929 * b),
        m = Math.cbrt(.2119034982 * r + .6806995451 * g + .1073969566 * b),
        s = Math.cbrt(.0883024619 * r + .2817188376 * g + .6299787005 * b);
  return [.2104542553 * l + .793617785 * m - .0040720468 * s,
          1.9779984951 * l - 2.428592205 * m + .4505937099 * s,
          .0259040371 * l + .7827717662 * m - .808675766 * s];
}

/* The pools of a section: [x in viewport widths, y in screens, radius, strength, colour].
   Later pools lie over earlier ones; the row repeats down the page, mirrored each time. */
const NP = 7;
const POOLS = {
  night: {
    base: '#061817',
    lobby:    [[.06, .16, .50, .62, '#0D5A54'], [.97, .80, .50, .85, '#84241F'], [.95, .72, .33, .85, '#EE7F3F'], [.99, .66, .15, .75, '#FFD3A2'], [-.02, .02, .28, .75, '#25A696'], [.34, 1.02, .30, .55, '#138074'], [.70, .10, .22, .30, '#0B4F4B']],
    platinum: [[.16, .50, .56, .70, '#0D5F58'], [.08, .56, .36, .75, '#22AD9C'], [.05, .56, .16, .70, '#C9F6EA'], [1.00, .34, .36, .80, '#8A2B25'], [1.02, .30, .20, .80, '#F6A06A'], [.62, .98, .34, .50, '#13857A'], [.50, .00, .24, .30, '#0E615B']],
    gold:     [[.16, .50, .56, .65, '#5A3408'], [.08, .56, .36, .80, '#B96A14'], [.05, .56, .18, .80, '#FFD27A'], [1.00, .34, .38, .75, '#0D5F58'], [1.02, .30, .18, .60, '#7FE0CC'], [.62, .98, .34, .60, '#A5530F'], [.50, .00, .24, .35, '#6B3A0A']],
    silver:   [[.16, .50, .56, .60, '#1F4C4B'], [.08, .56, .36, .75, '#5F9391'], [.05, .56, .17, .75, '#EAF6F2'], [1.00, .34, .38, .65, '#3D6C69'], [1.02, .30, .18, .55, '#CFE6DF'], [.62, .98, .34, .55, '#3F7774'], [.50, .00, .24, .30, '#27504E']],
    griffin:  [[.10, .26, .46, .60, '#0D5A54'], [.80, .64, .52, .90, '#84241F'], [.80, .62, .34, .75, '#E8793C'], [.80, .70, .15, .70, '#FFD3A2'], [-.02, .84, .30, .70, '#22A394'], [.36, 1.06, .30, .45, '#9A3324'], [1.02, .06, .28, .75, '#25A696']],
    kit:      [[.88, .20, .46, .60, '#0D5A54'], [.02, .62, .48, .85, '#84231F'], [-.02, .78, .28, .62, '#E26B4A'], [-.03, .84, .11, .60, '#FFC9A8'], [1.00, .12, .28, .75, '#25A696'], [.62, 1.02, .32, .55, '#138074'], [.44, .04, .22, .25, '#5E2018']],
  },
  day: {
    base: '#F4EBDF',
    lobby:    [[.12, .34, .58, .85, '#C3EDE3'], [.94, .74, .62, .90, '#FFC3A8'], [.96, .72, .42, .90, '#FFA766'], [.99, .66, .20, .85, '#FFE2AE'], [.00, .04, .36, .85, '#6FD3C3'], [.38, 1.02, .36, .75, '#92DDD0'], [.62, .14, .28, .70, '#FFF6E8']],
    platinum: [[.46, .40, .70, .75, '#D2F1E9'], [.10, .54, .46, .85, '#79D9C9'], [.06, .54, .22, .85, '#F2FFFB'], [.96, .32, .46, .85, '#FFC2AA'], [1.00, .28, .24, .85, '#FFE3C4'], [.62, .98, .38, .70, '#94E0D2'], [.50, .02, .28, .50, '#FFE6D6']],
    gold:     [[.46, .40, .70, .70, '#FFE9BE'], [.10, .54, .46, .90, '#FFBE5C'], [.06, .54, .22, .85, '#FFF1C4'], [.96, .32, .46, .80, '#BFEBE1'], [1.00, .28, .24, .80, '#F1FFFB'], [.62, .98, .38, .75, '#FFCB7C'], [.50, .02, .28, .50, '#FFDDB8']],
    silver:   [[.46, .40, .70, .70, '#E3F0EC'], [.10, .54, .46, .85, '#A9D3CC'], [.06, .54, .22, .90, '#FFFFFF'], [.96, .32, .46, .75, '#CFE4DE'], [1.00, .28, .24, .80, '#FFF3E4'], [.62, .98, .38, .65, '#B4D9D2'], [.50, .02, .28, .50, '#FBE0D1']],
    griffin:  [[.14, .28, .54, .75, '#CFF0E8'], [.76, .52, .66, .90, '#FFC4AC'], [.78, .56, .44, .90, '#FFAA68'], [.80, .62, .22, .85, '#FFE4B2'], [.00, .84, .40, .85, '#7AD6C7'], [.40, 1.04, .34, .60, '#FFD0B6'], [1.01, .08, .34, .85, '#6FD3C3']],
    kit:      [[.84, .28, .58, .80, '#C3EDE3'], [.06, .62, .58, .85, '#FFB9AE'], [.00, .68, .36, .85, '#FF9484'], [-.02, .72, .17, .80, '#FFE3D0'], [.99, .14, .34, .85, '#6FD3C3'], [.62, 1.00, .36, .75, '#92DDD0'], [.48, .06, .26, .60, '#FFE7C6']],
  },
};
for (const th of ['night', 'day']) {
  // bronze is the kit's rose with more copper
  POOLS[th].bronze = POOLS[th].kit;
  for (const k in POOLS[th]) if (Array.isArray(POOLS[th][k])) POOLS[th][k] = POOLS[th][k].map(p => ({ g: p.slice(0, 4), c: lab(p[4]) }));
  POOLS[th].base = lab(POOLS[th].base);
}

const LOOK = {
  night: { light: [-.26, -.966], ink: hex('#F6EEE4'), inkA: 1., tint: hex('#06201F'), spec: hex('#FFF1DE'), glow: hex('#FFB27C'), shadow: hex('#010807'), shA: .42, cauC: hex('#FFC79A'), cauA: .09, ca: .13, caC: hex('#FFD3A8'), liquid: hex('#0E6A62'), seat: hex('#F6EEE4'), rimDark: .10 },
  day:   { light: [.34, .94],    ink: hex('#0D2B2C'), inkA: 1., tint: hex('#FFFBF5'), spec: hex('#FFFFFF'), glow: hex('#FFF3E2'), shadow: hex('#5B3A2C'), shA: .20, cauC: hex('#FFF6E6'), cauA: .70, ca: .46,  caC: hex('#FFFFFF'), liquid: hex('#9ADFD3'), seat: hex('#0D2B2C'), rimDark: .30 },
};

/* ------------------------------------------------------------------ shaders */
const COMMON = `#version 300 es
precision highp float;
uniform float uT, uVW, uS, uCa, uDpr;
uniform vec3 uBase, uCaC, uInk; uniform float uDark, uFar, uCeil;
uniform vec4 uPool[${NP}];
uniform vec3 uPCol[${NP}];
uniform vec4 uTBox; uniform float uInkA; uniform sampler2D uTitle;
out vec4 O;
vec3 lab2lin(vec3 c){
  float l=c.x+.3963377774*c.y+.2158037573*c.z, m=c.x-.1055613458*c.y-.0638541728*c.z, s=c.x-.0894841775*c.y-1.291485548*c.z;
  l=l*l*l; m=m*m*m; s=s*s*s;
  vec3 r=vec3(4.0767416621*l-3.3077115913*m+.2309699292*s,-1.2684380046*l+2.6097574011*m-.3413193965*s,-.0041960863*l-.7034186147*m+1.707614701*s);
  return max(r,0.);
}
vec3 enc(vec3 r){ r=clamp(r,0.,1.);
  return mix(r*12.92,1.055*pow(r,vec3(1./2.4))-.055,step(.0031308,r));
}
/* Light on the floor of a pool: seven waves bend it, it gathers where the bent map folds (det = 0). */
float web(vec2 q){
  q*=4.7; q+=.35*vec2(sin(q.y*1.3+uT*.2),sin(q.x*1.1-uT*.17)); float xx=0.,yy=0.,xy=0.;
  #define W(kx,ky,a,s) {vec2 k=vec2(kx,ky); float f=-a*sin(dot(k,q)+uT*s); xx+=f*k.x*k.x; yy+=f*k.y*k.y; xy+=f*k.x*k.y;}
  W(2.6,.5,.10,.33) W(-1.4,2.3,.10,-.41) W(1.2,2.4,.09,.37) W(-2.7,1.0,.08,-.47) W(4.1,2.2,.034,.61) W(-2.0,-4.3,.034,.55) W(5.6,-3.1,.012,.7)
  float det=(1.+xx)*(1.+yy)-xy*xy;
  return clamp(.20/(abs(det)+.12)-.24,0.,1.3);
}
float hash(vec2 p){ return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453); }
vec3 field(vec2 p, float ca){
  vec2 q=p/uS, w=q;
  w+=.075*vec2(sin(q.y*3.1+uT*.10+1.3),sin(q.x*2.7-uT*.08));
  w+=.034*vec2(sin(q.y*7.3-uT*.13+w.x*2.),sin(q.x*6.1+uT*.11+2.));
  vec3 c=uBase, light=lab2lin(uBase); const float per=1.05; float cell=floor(w.y/per);
  for(int i=0;i<${NP};i++){
    vec4 P=uPool[i]; float g=0.;
    for(float j=-1.;j<2.;j++){
      float cc=cell+j, mx=mod(cc,2.)>.5?1.-P.x:P.x;
      vec2 o=vec2(mx*uVW/uS,P.y*.9+cc*per)+.03*vec2(sin(uT*.05+float(i)*2.),cos(uT*.043+float(i)*1.7));
      float d=length(w-o)/P.z; g+=(uDark>.5?exp(-d*d*2.2):1./(1.+exp((d-.66)*7.5)))*(cc<0.?0.:cc<.5?1.:uFar);
    }
    // by day colours are dyes and mix; by night they are lamps and add
    if(uDark>.5) light+=lab2lin(uPCol[i])*g*P.w; else c=mix(c,uPCol[i],min(g,1.)*P.w);
  }
  // the lamps stand below: towards the surface the water is darker
  light*=mix(.34,1.,smoothstep(10.,230.,p.y));
  vec3 l=uDark>.5?1.-exp(-light*1.15):lab2lin(c);
  // on a phone text crosses the whole pool at night: a soft ceiling on brightness keeps it readable
  if(uCeil>0.){ float y=dot(l,vec3(.2126,.7152,.0722))+1e-4; l*=uCeil*(1.-exp(-y/uCeil))/y; }
  vec3 r=enc(l);
  float k=web(q+w*.3);
  return mix(r,uCaC,clamp(k*ca,0.,1.));
}
float title(vec2 p, float lod){
  vec2 uv=(p-uTBox.xy)/uTBox.zw;
  if(uTBox.z<1.||uv.x<0.||uv.y<0.||uv.x>1.||uv.y>1.) return 0.;
  return textureLod(uTitle,uv,lod).a;
}
float titleSoft(vec2 p, float lod){
  if(lod<.4) return title(p,lod);
  float r=exp2(lod)*.7/uDpr;
  return (title(p,lod)*2.+title(p+vec2(r,0),lod)+title(p-vec2(r,0),lod)+title(p+vec2(0,r),lod)+title(p-vec2(0,r),lod))/6.;
}
`;
const VERT = `#version 300 es
in vec2 a; void main(){ gl_Position=vec4(a,0,1); }`;

const POOL_F = COMMON + `
uniform vec2 uRes; uniform float uScale, uFrom;
void main(){
  vec2 p=vec2(gl_FragCoord.x,uRes.y-gl_FragCoord.y+uFrom)*uScale;
  O=vec4(field(p,uCa)+(hash(gl_FragCoord.xy)-.5)/170.,1.);
}`;

/* One body of glass: a smooth union of up to ten round boxes. At the rim the surface falls away like a
   quarter circle, so what lies below is seen from further inside; that is all the refraction there is. */
const BODY_F = COMMON + `
uniform vec2 uRes, uPad, uOrg; uniform int uN; uniform vec4 uPrim[10]; uniform float uRad[10]; uniform float uSeat[10];
uniform vec4 uSheet, uSheetC; uniform float uK, uBezel, uBend, uMag, uTintA, uFrost, uShA, uCauA, uDrop, uLevel, uRimDark, uSolid; uniform vec2 uLight;
uniform vec3 uTint,uSpec,uGlow,uShC,uCauC,uLiq,uSeatC;
float smin(float a,float b,float k){ float h=max(k-abs(a-b),0.)/k; return min(a,b)-h*h*k*.25; }
float map(vec2 p){
  float d=1e5;
  for(int i=0;i<uN;i++){ vec2 q=abs(p-uPrim[i].xy)-uPrim[i].zw+uRad[i];
    float e=length(max(q,0.))+min(max(q.x,q.y),0.)-uRad[i]; d=i==0?e:smin(d,e,uK); }
  return d;
}
void main(){
  vec2 l=vec2(gl_FragCoord.x,uRes.y-gl_FragCoord.y)/uDpr-uPad;
  float d=map(l), aa=.8/uDpr, in_=smoothstep(aa,-aa,d);
  // below the glass: its shadow, and the light it gathers inside that shadow
  float ds=map(l-uLight*uDrop);
  float sh=smoothstep(uDrop*1.25,-uDrop*.9,ds)*uShA;
  float cu=exp(-pow((ds+uDrop*.42)/(uDrop*.34),2.))*uCauA;
  vec4 under=vec4(mix(uShC,uCauC,cu/(cu+sh+1e-4)),clamp(sh+cu,0.,1.));
  if(in_<=0.){ O=vec4(under.rgb*under.a,under.a); return; }
  vec2 e=vec2(.7,0.); vec2 n=vec2(map(l+e.xy)-map(l-e.xy),map(l+e.yx)-map(l-e.yx)); n/=max(length(n),1e-4);
  float t=clamp(-d/uBezel,0.,1.), u=1.-t, fall=1.-sqrt(max(1.-u*u,0.));
  vec2 c=uPrim[0].xy, m=mix(l,c+(l-c)*uMag,smoothstep(0.,1.,t));
  vec2 s=uOrg+m-n*fall*uBend;
  vec3 col=field(s,uCa*mix(1.7,.35,t));
  if(uSheet.z>0.&&s.x>uSheet.x&&s.x<uSheet.z&&s.y>uSheet.y&&s.y<uSheet.w) col=mix(col,uSheetC.rgb,uSheetC.a);
  float lod=log2(uDpr)+mix(.0,uFrost,smoothstep(.05,.9,t));
  // the letters below break into their colours at the rim
  vec3 ti=vec3(titleSoft(s-n*fall*uBend*.10,lod),titleSoft(s,lod),titleSoft(s+n*fall*uBend*.10,lod));
  col=mix(col,uInk,ti*uInkA*mix(1.,.62,t));
  float body=smoothstep(.10,.62,t);
  vec3 deep=uDark>.5?col*.46+uTint*.34:1.-(1.-col)*.42;
  col=mix(col,mix(deep,uTint,max(uTintA*2.-1.,0.)),mix(.06,min(uTintA*2.,1.),body)); col=mix(col,uTint,uSolid*.94);
  // liquid that rises while you wait
  if(uLevel>0.){
    float H=2.*uPrim[0].w, y0=uPrim[0].y+uPrim[0].w-uLevel*H;
    float wv=y0+2.6*sin(l.x*.022+uT*1.1)+1.7*sin(l.x*.051-uT*1.7);
    float f=smoothstep(-.8,.8,l.y-wv); float deep=clamp((l.y-wv)/H,0.,1.);
    col=mix(col,mix(uLiq*1.12,uLiq*.82,deep),f*.86);
    col+=uSpec*exp(-abs(l.y-wv)*1.1)*.42;
  }
  // light: a hard line on the side that faces the lamp, a soft gathering on the far side
  float face=max(dot(n,-uLight),0.), away=max(dot(n,uLight),0.);
  float line=smoothstep(1.9,.5,abs(d+1.3));
  col=mix(col,col*(1.-uRimDark),exp(d/5.)*(.35+.65*away));
  col+=uSpec*line*(.10+.95*face*face*face+.42*away*away);
  col+=uSpec*exp(-pow((d+7.)/3.2,2.))*pow(face,6.)*.30;
  col=mix(col,uGlow,exp(d/(uBezel*.55))*away*away*.42);
  // seats: what is filled is taken
  for(int i=1;i<uN;i++){ if(uSeat[i]<-.5) continue;
    vec2 q=l-uPrim[i].xy; float r=uPrim[i].z, k=length(q);
    float st=uSeat[i];
    float ring=smoothstep(1.1,.3,abs(k-r+4.2));
    float fill=smoothstep(.7,-.7,k-(r-4.2)*(st>1.5?.55+.12*sin(uT*3.):1.));
    if(st>.5){ float sh2=.90+.22*dot(q/r,-uLight); col=mix(col,uSeatC*sh2,fill*(st>1.5?.8:.96)); 
      col+=uSpec*exp(-dot(q+uLight*r*.34,q+uLight*r*.34)/(r*r*.03))*.35; }
    if(st<.5||st>1.5) col=mix(col,uSeatC,ring*.85);
  }
  col+=(hash(gl_FragCoord.xy)-.5)/200.;
  float A=in_+under.a*(1.-in_);
  O=vec4(clamp(col,0.,1.)*in_+under.rgb*under.a*(1.-in_),A);
}`;

/* The sculpture: normals and thickness come from drawn parts, the colour from what the light passes through. */
const CAST_F = COMMON + `
uniform vec2 uRes, uOrg, uCss; uniform sampler2D uNorm, uStain; uniform vec2 uLight; uniform vec3 uSpec,uShC,uCauC; uniform float uShA,uCauA,uSolid;
void main(){
  vec2 l=vec2(gl_FragCoord.x,uRes.y-gl_FragCoord.y)/uDpr, uv=l/uCss;
  vec2 so=uLight*30./uCss; float rim=smoothstep(0.,.07,min(min(uv.x,uv.y),min(1.-uv.x,1.-uv.y)));
  float s0=(textureLod(uNorm,uv-so,5.).a*.5+textureLod(uNorm,uv-so*1.6,6.).a*.5)*rim;
  float s1=textureLod(uNorm,uv-so*.9,4.).a*rim;
  float cu=s1*s1*uCauA*.5; float sh=s0*uShA*.8;
  vec4 under=vec4(mix(uShC,uCauC*textureLod(uStain,uv-so,5.).rgb/max(textureLod(uStain,uv-so,5.).a,.05),cu/(cu+sh+1e-4)),clamp(sh+cu,0.,1.));
  vec4 N=texture(uNorm,uv); vec4 C=texture(uStain,uv);
  if(N.a<=.003){ O=vec4(under.rgb*under.a,under.a); return; }
  vec2 n=(N.rg/max(N.a,.001)-.5)*2.; float th=N.b/max(N.a,.001), sl=min(length(n),1.), z=sqrt(max(1.-sl*sl,0.));
  vec2 s=uOrg+l-n*(40.+70.*th);
  vec3 f=field(s,uCa*3.2);
  float lod=log2(uDpr)+.3;
  vec3 ti=vec3(title(s-n*5.,lod),title(s,lod),title(s+n*5.,lod));
  f=mix(f,uInk,ti*(1.-smoothstep(.1,.75,th))*mix(.62,.42,uDark));
  // thick glass is deeper in colour, a thin rim is nearly clear
  vec3 stain=pow(clamp(C.rgb/max(C.a,.001),.004,1.),vec3(.30+1.25*th));
  float face=max(dot(n,-uLight),0.), away=max(dot(n,uLight),0.);
  // by night the lamp stands below, behind the glass
  float low=smoothstep(.10,1.,uv.y);
  vec3 lamp=mix(vec3(.74,.80,.70),vec3(1.,.66,.40),smoothstep(.12,.62,uv.y))*(.52+.18*low);
  vec3 lit=mix(f*1.06,f*.9+lamp*(.55+.75*away+.30*z),uDark);
  vec3 col=lit*stain;
  col*=1.-mix(.50,.62,uDark)*pow(sl,2.4)*(.45+.55*face)*(1.-face*.25);
  col+=mix(stain,vec3(1.),.25)*pow(away,1.6)*mix(.36,.30,uDark);
  // what the glass mirrors: one lamp with a hard edge, and a dim room
  vec3 L=normalize(vec3(-uLight,.95)), H=normalize(L+vec3(0,0,1)); float hn=dot(vec3(n,z),H);
  col+=uSpec*(smoothstep(.972,.992,hn)*mix(.62,.50,uDark)+pow(max(hn,0.),14.)*.10+pow(sl,5.)*.20);
  col=mix(col,uShC*.5+uInk*.1,uSolid*0.);
  O=vec4(clamp(col,0.,1.)*N.a+under.rgb*under.a*(1.-N.a),N.a+under.a*(1.-N.a));
}`;

/* ------------------------------------------------------------------ engine */
/* no WebGL: tables become drawn rings, the sculpture a drawn picture; everything else is blur in the style sheet */
function plainBody(el, kind, o) {
  if (kind === 'table') { const c = o.R + o.rs, s = c * 2; el.insertAdjacentHTML('afterbegin', `<svg class="gl" style="inset:0" viewBox="0 0 ${s} ${s}" aria-hidden="true"><circle cx="${c}" cy="${c}" r="${o.R}" fill="var(--glass-fill)" stroke="var(--glass-line)" stroke-width="1.5"/>${o.seats.map(q => `<circle cx="${c + Math.cos(q.a) * o.R}" cy="${c + Math.sin(q.a) * o.R}" r="${o.rs * .7}" fill="${q.state === 1 ? 'var(--ink)' : 'var(--ground)'}" stroke="var(--ink)" stroke-width="1.5"/>`).join('')}</svg>`); }
  if (kind === 'cast') { const c = Griffin.flat(.8, .34, .94); c.className = 'gl'; c.style.cssText = 'inset:0;width:100%'; el.append(c); el.classList.add('in'); }
  return { o: {} };
}
const Glass = (() => {
  const src = document.createElement('canvas');
  const gl = src.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: false, preserveDrawingBuffer: false });
  const pool = $('#pool'), pc = pool.getContext('2d');
  const bodies = new Set();
  const api = { hold: false }; let all = true;
  let T = 40, mode = 'night', section = 'lobby', cur = null, dirty = true, raf = 0, slow = 0, tick = 0;
  const dpr = () => clamp(devicePixelRatio || 1, 1, 2);
  if (!gl) { root.classList.add('nogl'); return { ok: false, add: plainBody, clear() {}, set(m, s) { mode = m; section = s; }, title() {}, poke() {}, drawAll() {} }; }

  const make = frag => {
    const p = gl.createProgram();
    for (const [type, text] of [[gl.VERTEX_SHADER, VERT], [gl.FRAGMENT_SHADER, frag]]) {
      const s = gl.createShader(type); gl.shaderSource(s, text); gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(s));
      gl.attachShader(p, s);
    }
    gl.bindAttribLocation(p, 0, 'a'); gl.linkProgram(p);
    const u = {}, n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS);
    for (let i = 0; i < n; i++) { const a = gl.getActiveUniform(p, i), k = a.name.replace('[0]', ''); u[k] = gl.getUniformLocation(p, a.name); }
    return { p, u };
  };
  const PPool = make(POOL_F), PBody = make(BODY_F), PCast = make(CAST_F);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);

  const texture = (c, unit, mip) => {
    const t = gl.createTexture(); gl.activeTexture(gl.TEXTURE0 + unit); gl.bindTexture(gl.TEXTURE_2D, t);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, c);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, mip ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR);
    if (mip) gl.generateMipmap(gl.TEXTURE_2D);
    return t;
  };
  let tTex = texture(Object.assign(document.createElement('canvas'), { width: 1, height: 1 }), 0, true), tBox = [0, 0, 0, 0];

  /* The giant word is ordinary text on the page; the glass needs a copy of it to bend. */
  function title() {
    const h = $('.giant'); if (!h) { tBox = [0, 0, 0, 0]; return; }
    const cs = getComputedStyle(h), size = parseFloat(cs.fontSize), k = dpr();
    const box = h.getBoundingClientRect(), pad = size * .3;
    const ox = box.left + scrollX - pad, oy = box.top + scrollY - pad, W = Math.min(box.width + pad * 2, innerWidth * 1.2), H = box.height + pad * 2;
    const c = document.createElement('canvas'); c.width = Math.ceil(W * k); c.height = Math.ceil(H * k);
    const x = c.getContext('2d'); x.scale(k, k); x.fillStyle = '#fff'; x.textBaseline = 'alphabetic';
    x.font = `${cs.fontWeight} expanded ${size}px Archivo`;
    if ('fontStretch' in x) x.fontStretch = 'expanded';
    const asc = x.measureText('H').fontBoundingBoxAscent, r = document.createRange();
    const walk = document.createTreeWalker(h, NodeFilter.SHOW_TEXT); let n;
    while ((n = walk.nextNode())) for (let i = 0; i < n.data.length; i++) {
      if (/\s/.test(n.data[i])) continue;
      r.setStart(n, i); r.setEnd(n, i + 1); const b = r.getBoundingClientRect();
      x.fillText(n.data[i], b.left + scrollX - ox, b.top + scrollY - oy + asc);
    }
    gl.deleteTexture(tTex); tTex = texture(c, 0, true); tBox = [ox, oy, W, H]; dirty = true;
  }

  const target = () => POOLS[mode][section] || POOLS[mode].lobby;
  const copy = a => a.map(p => ({ g: [...p.g], c: [...p.c] }));
  function common(P, W) {
    const L = LOOK[mode], u = P.u;
    gl.useProgram(P.p);
    gl.uniform1f(u.uT, T); gl.uniform1f(u.uVW, W); gl.uniform1f(u.uS, Math.max(W, 780)); const low = mode === 'night' && W <= 760; gl.uniform1f(u.uCeil, low ? .105 : 0); gl.uniform1f(u.uCa, low ? L.ca * .7 : L.ca);
    gl.uniform3fv(u.uBase, POOLS[mode].base); gl.uniform3fv(u.uCaC, L.caC); gl.uniform3fv(u.uInk, L.ink); gl.uniform1f(u.uInkA, L.inkA); gl.uniform1f(u.uDark, mode === 'night' ? 1 : 0); gl.uniform1f(u.uFar, mode === 'night' ? .24 : .8);
    gl.uniform4fv(u.uPool, cur.flatMap(p => p.g)); gl.uniform3fv(u.uPCol, cur.flatMap(p => p.c));
    gl.uniform4fv(u.uTBox, tBox); gl.uniform1i(u.uTitle, 0);
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, tTex);
  }
  function room(w, h) { if (src.width < w) src.width = w; if (src.height < h) src.height = h; }
  function run(w, h, ctx, at = 0) {
    gl.viewport(0, 0, w, h); gl.scissor(0, 0, w, h); gl.enable(gl.SCISSOR_TEST);
    gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT); gl.drawArrays(gl.TRIANGLES, 0, 3);
    ctx.clearRect(0, at, w, h); ctx.drawImage(src, 0, src.height - h, w, h, 0, at, w, h);
  }

  function drawPool(W, only) {
    const H = root.scrollHeight, sc = (W < 700 ? 3 : 4) + slow, w = Math.ceil(W / sc), h = Math.ceil(H / sc);
    let from = 0, part = h;
    if (pool.width !== w || pool.height !== h) { pool.width = w; pool.height = h; pool.style.height = h * sc + 'px'; pool.style.width = w * sc + 'px'; }
    else if (only) { from = clamp(Math.floor((scrollY - 240) / sc), 0, h - 1); part = Math.min(h - from, Math.ceil((innerHeight + 480) / sc)); }
    room(w, part); common(PPool, W); gl.uniform1f(PPool.u.uDpr, 1);
    gl.uniform2f(PPool.u.uRes, w, part); gl.uniform1f(PPool.u.uScale, sc); gl.uniform1f(PPool.u.uFrom, from);
    run(w, part, pc, from);
  }

  function prims(b, r) {
    const el = b.el, k = b.kind;
    if (k === 'table') {
      const o = b.data, c = [r.width / 2, r.height / 2], R = o.R, out = [[c[0], c[1], R, R, R, -1]];
      for (const s of o.seats) out.push([c[0] + Math.cos(s.a) * R, c[1] + Math.sin(s.a) * R, o.rs, o.rs, o.rs, s.state]);
      return out;
    }
    if (k === 'lobes') return $$('[data-lobe]', el).map(l => {
      const q = l.getBoundingClientRect(), w = q.width / 2, h = q.height / 2;
      return [q.left - r.left + w, q.top - r.top + h, w, h, Math.min(w, h, +l.dataset.lobe || 1e4), -1];
    });
    return [[r.width / 2, r.height / 2, r.width / 2, r.height / 2, Math.min(r.width, r.height, 2 * (parseFloat(b.r) || 1e4)) / 2, -1]];
  }

  function draw(b, W) {
    const r = b.el.getBoundingClientRect(); if (!r.width) return;
    const k = dpr(), L = LOOK[mode], o = b.o, pad = o.pad, w = Math.ceil((r.width + pad * 2) * k), h = Math.ceil((r.height + pad * 2) * k);
    if (b.cv.width !== w || b.cv.height !== h) { b.cv.width = w; b.cv.height = h; }
    Object.assign(b.cv.style, { left: -pad + 'px', top: -pad + 'px', width: w / k + 'px', height: h / k + 'px' });
    room(w, h);
    if (b.kind === 'cast') return drawCast(b, W, r, w, h, k, L);
    common(PBody, W); const u = PBody.u, P = prims(b, r).slice(0, 10), fill = (i, n) => P.flatMap(p => p.slice(i, i + n));
    gl.uniform1f(u.uDpr, k); gl.uniform2f(u.uRes, w, h); gl.uniform2f(u.uPad, pad, pad); gl.uniform2f(u.uOrg, r.left + scrollX, r.top + scrollY);
    gl.uniform1i(u.uN, P.length); gl.uniform4fv(u.uPrim, fill(0, 4)); gl.uniform1fv(u.uRad, fill(4, 1)); gl.uniform1fv(u.uSeat, fill(5, 1));
    const day = mode === 'day', sh = o.over && $(o.over)?.getBoundingClientRect();
    gl.uniform4f(u.uSheet, ...(sh ? [sh.left + scrollX, sh.top + scrollY, sh.right + scrollX, sh.bottom + scrollY] : [0, 0, 0, 0])); gl.uniform4f(u.uSheetC, ...(day ? [1, .988, .969, .7] : [.02, .094, .094, .64]));
    gl.uniform1f(u.uK, o.k); gl.uniform1f(u.uBezel, o.bezel); gl.uniform1f(u.uBend, o.bend); gl.uniform1f(u.uMag, o.mag);
    gl.uniform1f(u.uTintA, o.tint[day ? 1 : 0]); gl.uniform1f(u.uFrost, o.frost); gl.uniform1f(u.uDrop, o.drop); gl.uniform1f(u.uLevel, b.level || 0);
    gl.uniform1f(u.uShA, L.shA * o.sh); gl.uniform1f(u.uCauA, L.cauA * o.sh); gl.uniform1f(u.uRimDark, L.rimDark); gl.uniform1f(u.uSolid, solid.matches ? 1 : 0);
    gl.uniform2fv(u.uLight, L.light); gl.uniform3fv(u.uTint, L.tint); gl.uniform3fv(u.uSpec, L.spec); gl.uniform3fv(u.uGlow, L.glow);
    gl.uniform3fv(u.uShC, L.shadow); gl.uniform3fv(u.uCauC, L.cauC); gl.uniform3fv(u.uLiq, L.liquid); gl.uniform3fv(u.uSeatC, L.seat);
    if (o.plain) gl.uniform4f(u.uTBox, 0, 0, 0, 0);
    run(w, h, b.cx);
  }

  function drawCast(b, W, r, w, h, k, L) {
    if (!b.maps) return;
    common(PCast, W); const u = PCast.u;
    if (!b.tex) b.tex = [texture(b.maps.norm, 1, true), texture(b.maps.stain, 2, true)];
    b.tex.forEach((t, i) => { gl.activeTexture(gl.TEXTURE1 + i); gl.bindTexture(gl.TEXTURE_2D, t); });
    gl.uniform1i(u.uNorm, 1); gl.uniform1i(u.uStain, 2); gl.uniform1f(u.uDpr, k); gl.uniform2f(u.uRes, w, h); gl.uniform2f(u.uCss, w / k, h / k);
    gl.uniform2f(u.uOrg, r.left + scrollX, r.top + scrollY); gl.uniform2fv(u.uLight, L.light); gl.uniform3fv(u.uSpec, L.spec);
    gl.uniform3fv(u.uShC, L.shadow); gl.uniform3fv(u.uCauC, L.cauC); gl.uniform1f(u.uShA, L.shA); gl.uniform1f(u.uCauA, L.cauA);
    gl.uniform1f(u.uSolid, solid.matches ? 1 : 0);
    run(w, h, b.cx);
  }

  const KIND = {
    box:   { pad: 60, k: 1, bezel: 36, bend: 110, mag: 1, tint: [.53, .53], frost: 3.4, sh: 1, drop: 26 },
    lobes: { pad: 60, k: 70, bezel: 40, bend: 120, mag: 1, tint: [.52, .52], frost: 3.4, sh: 1, drop: 26 },
    table: { pad: 26, k: 12, bezel: 26, bend: 46, mag: .72, tint: [.30, .34], frost: 1, sh: .8, drop: 11 },
    chip:  { pad: 18, k: 1, bezel: 16, bend: 34, mag: .9, tint: [.5, .5], frost: 1, sh: .7, drop: 8 },
    cast:  { pad: 0 },
  };
  function add(el, kind, data) {
    const cv = document.createElement('canvas'); cv.className = 'gl'; cv.setAttribute('aria-hidden', 'true'); el.prepend(cv);
    const b = { el, kind, data, cv, cx: cv.getContext('2d'), o: { ...KIND[kind] }, r: el.dataset.r }; bodies.add(b); dirty = true; return b;
  }
  function clear() { for (const b of bodies) { b.tex?.forEach(t => gl.deleteTexture(t)); if (!b.keep) bodies.delete(b); } }

  function drawAll(only) {
    const W = root.clientWidth; if (!cur) cur = copy(target());
    drawPool(W, only);
    for (const b of bodies) {
      if (!b.el.isConnected) { bodies.delete(b); continue; }
      if (only) { const r = b.el.getBoundingClientRect(); if (r.bottom < -80 || r.top > innerHeight + 80) continue; }
      draw(b, W);
    }
  }
  let last = 0;
  function frame(now) {
    raf = requestAnimationFrame(frame);
    const dt = now - last; if (!all && (api.hold || dt < 30 + slow * 60)) return; last = now;
    // a machine that cannot keep up gets a slower pool, not a slower page
    if (dt > 90 + slow * 60 && dt < 1200) { if (++tick > 8 && slow < 4) { slow++; tick = 0; } } else tick = Math.max(0, tick - 1);
    let moving = false; const tg = target(), f = still.matches ? 1 : 1 - Math.exp(-Math.min(dt, 120) / 520);
    cur.forEach((p, i) => { for (const k of ['g', 'c']) p[k].forEach((v, j) => { const d = tg[i][k][j] - v; if (Math.abs(d) > .0008) { p[k][j] = v + d * f; moving = true; } }); });
    if (!still.matches) T += Math.min(dt, 200) / 1000; else if (!moving && !dirty && !all) return;
    const only = !all; dirty = all = false; drawAll(only);
  }
  function set(m, s, snap) { mode = m; section = s; if (snap || !cur) cur = copy(target()); dirty = true; }
  addEventListener('scroll', () => { dirty = true; }, { passive: true });
  document.addEventListener('visibilitychange', () => { cancelAnimationFrame(raf); if (!document.hidden) raf = requestAnimationFrame(frame); });
  return Object.assign(api, { ok: true, drop(t) { gl.deleteTexture(t); }, add, clear, set, title, drawAll() { all = true; }, poke() { dirty = true; }, at(t) { T = t; all = true; }, start() { if (!raf) raf = requestAnimationFrame(frame); }, });
})();

/* ------------------------------------------------------------------ the capsule and its lens */
const NAV = [['lobby', 'Lobby'], ['ladder', 'Ladder'], ['griffin', 'Wiki'], ['kit', 'Kit']];
const Cap = (() => {
  const el = $('#cap'); let lens, strip, links, x = 0, w = 0, vx = 0, tx = 0, tw = 0, run = 0, M = 1.3, off = 0;
  const rowHTML = tag => NAV.map(([h, t]) => tag === 'a' ? `<a href="#${h}">${t}</a>` : `<span>${t}</span>`).join('');
  el.innerHTML = `<div class="cap-row">${rowHTML('a')}</div><div class="lens" aria-hidden="true"><div class="lens-view"><div class="lens-strip">${rowHTML('span')}</div></div></div>`;
  lens = $('.lens', el); strip = $('.lens-strip', el); links = $$('a', el);
  /* A displacement map for a round-ended box: red and green say how far to look sideways and up. */
  function filter(id, W, H, bezel, bend, mag = 1) {
    const c = document.createElement('canvas'); c.width = W; c.height = H; const g = c.getContext('2d'), im = g.createImageData(W, H), r = Math.min(W, H) / 2, S = bend * 2;
    for (let y = 0; y < H; y++) for (let X = 0; X < W; X++) {
      const px = X + .5 - W / 2, py = y + .5 - H / 2, qx = Math.max(Math.abs(px) - (W / 2 - r), 0) * Math.sign(px), qy = Math.max(Math.abs(py) - (H / 2 - r), 0) * Math.sign(py);
      const l = Math.hypot(qx, qy) || 1, u = 1 - clamp((r - l) / bezel, 0, 1), f = (1 - Math.sqrt(1 - u * u)) * bend, i = (y * W + X) * 4;
      im.data[i] = 128 - (qx / l * f) / S * 255; im.data[i + 1] = 128 - (qy / l * f) / S * 255; im.data[i + 2] = 128; im.data[i + 3] = 255;
    }
    g.putImageData(im, 0, 0);
    let s = document.getElementById(id + '-svg'); if (!s) { s = document.createElement('div'); s.id = id + '-svg'; s.className = 'zero'; document.body.append(s); }
    s.innerHTML = `<svg width="0" height="0" aria-hidden="true"><filter id="${id}" filterUnits="userSpaceOnUse" primitiveUnits="userSpaceOnUse" x="0" y="0" width="${W}" height="${H}" color-interpolation-filters="sRGB"><feImage href="${c.toDataURL()}" x="0" y="0" width="${W}" height="${H}" result="m" preserveAspectRatio="none"/><feDisplacementMap in="SourceGraphic" in2="m" scale="${S}" xChannelSelector="R" yChannelSelector="G"/></filter></svg>`;
  }
  const chromium = !!window.chrome || /Chrome\//.test(navigator.userAgent);   // the only engine that takes an SVG filter behind an element
  function measure() {
    const W = el.offsetWidth, H = el.offsetHeight; if (!W) return;
    if (chromium && !solid.matches) { filter('capf', W, H, 20, 34); el.style.setProperty('--bend', 'url(#capf)'); }
    go(true);
  }
  function go(snap) {
    const a = links.find(l => l.getAttribute('aria-current')); if (!a) return;
    off = links[0].offsetLeft; tx = a.offsetLeft + a.offsetWidth / 2; tw = a.offsetWidth + 14;
    if (snap || still.matches || !w) { x = tx; w = tw; vx = 0; paint(); } else if (!run) { run = performance.now(); requestAnimationFrame(step); }
  }
  let prev = 0;
  function step(t) {
    const dt = Math.min((t - (prev || t)) / 1000, .034) || .016; prev = t;
    vx += ((tx - x) * 190 - vx * 21) * dt; x += vx * dt; w += (tw + Math.min(Math.abs(vx) * .035, 34) - w) * Math.min(1, dt * 14);
    paint();
    if (Math.abs(tx - x) > .2 || Math.abs(vx) > 2 || Math.abs(tw - w) > .4) requestAnimationFrame(step); else { x = tx; w = tw; run = prev = 0; paint(); }
  }
  function paint() {
    lens.style.width = w + 'px'; lens.style.transform = `translate(${x - w / 2}px,-50%)`;
    strip.style.transform = `translate(${w / 2 - (x - off) * M}px,0) scale(${M})`;
  }
  function active(h) { links.forEach(l => l.getAttribute('href') === '#' + h ? l.setAttribute('aria-current', 'page') : l.removeAttribute('aria-current')); go(); }
  return { measure, active, filter };
})();

/* ------------------------------------------------------------------ the griffin, cast in glass
   The picture is a list of parts: limbs with a thickness along their length, feathers with a curved
   spine. Each part gets a rounded surface; the shader looks through it at the pool. */
const Griffin = (() => {
  const VW = 1120, VH = 1060, OX = -20, OY = 168;
  const cr = (a, b, c, d, t) => .5 * ((2 * b) + (-a + c) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (-a + 3 * b - 3 * c + d) * t * t * t);
  function spline(P, n = 14) {
    const o = [];
    for (let i = 0; i < P.length - 1; i++) for (let j = 0; j < n; j++) {
      const a = P[Math.max(0, i - 1)], b = P[i], c = P[i + 1], d = P[Math.min(P.length - 1, i + 2)];
      o.push(b.map((_, k) => cr(a[k], b[k], c[k], d[k], j / n)));
    }
    o.push(P.at(-1)); return o;
  }
  const box = (p, b, pts, r = 0) => { for (const [x, y, q] of pts) { const R = r || q || 0; b[0] = Math.min(b[0], x - R); b[1] = Math.min(b[1], y - R); b[2] = Math.max(b[2], x + R); b[3] = Math.max(b[3], y + R); } p.b = b; return p; };
  const none = () => [1e9, 1e9, -1e9, -1e9];
  const poly = pts => { const p = box(new Path2D(), none(), pts.map(q => q.slice(0, 2))); pts.forEach(([x, y], i) => i ? p.lineTo(x, y) : p.moveTo(x, y)); p.closePath(); return p; };
  const closed = P => { const n = P.length, o = []; for (let i = 0; i < n; i++) for (let j = 0; j < 12; j++) o.push([0, 1].map(k => cr(P[(i - 1 + n) % n][k], P[i][k], P[(i + 1) % n][k], P[(i + 2) % n][k], j / 12))); return poly(o); };
  function limb(P) {
    const S = spline(P), p = box(new Path2D(), none(), S);
    S.forEach(([x, y, r], i) => {
      p.moveTo(x + r, y); p.arc(x, y, r, 0, 7);
      if (!i) return; const [X, Y, R] = S[i - 1], dx = x - X, dy = y - Y, l = Math.hypot(dx, dy) || 1, nx = -dy / l, ny = dx / l;
      p.moveTo(X + nx * R, Y + ny * R); p.lineTo(X - nx * R, Y - ny * R); p.lineTo(x - nx * r, y - ny * r); p.lineTo(x + nx * r, y + ny * r); p.closePath();
    });
    return p;
  }
  /* angle in degrees, 0 to the right, 90 up; bend turns the tip */
  function blade(x, y, ang, len, wid, bend = 0, tip = 5, rootw = .34) {
    const L = [], R = []; let a = -ang * Math.PI / 180, n = 34; const da = -bend * Math.PI / 180 / n;
    for (let i = 0; i <= n; i++) {
      const t = i / n, w = wid / 2 * (rootw + (1 - rootw) * Math.sin(Math.min(1, t / .55) * Math.PI / 2)) * Math.pow(1 - Math.pow(t, tip), .62);
      L.push([x - Math.sin(a) * w, y + Math.cos(a) * w]); R.unshift([x + Math.sin(a) * w, y - Math.cos(a) * w]);
      x += Math.cos(a) * len / n; y += Math.sin(a) * len / n; a += da;
    }
    return { p: poly([...L, ...R]), end: [x, y] };
  }
  const mixc = (a, b, t) => '#' + hex(a).map((v, i) => Math.round(lerp(v, hex(b)[i], t) * 255).toString(16).padStart(2, '0')).join('');

  function parts() {
    const out = [];
    const add = (p, bevel, c0, c1, line, th = 1, cut = .3, veil = 0) => out.push({ p, bevel, c0, c1: c1 || c0, line, th, cut, veil });
    const join = ps => { const p = new Path2D(), b = none(); ps.forEach(q => { p.addPath(q); box(p, b, [[q.b[0], q.b[1]], [q.b[2], q.b[3]]]); }); return p; };
    const pearl = '#FFF6EA', cream = '#FFE6CB', apr = '#FFCB9C', amber = '#FBB267', rose = '#F6A79C', wine = '#D9736F', sea = '#A5E0D5', deep = '#6CC4B8', petrol = '#2F7F7B';
    /* a leaf laid along the body: thin at both ends */
    const leaf = (P, c0, c1, th = .7, cut = .42) => add(limb(P), Math.max(...P.map(p => p[2])) * 1.02, c0, c1, [P[0], P.at(-1)], th, cut);

    /* a wing: a leading edge, feathers along it, layer over layer */
    function wing(ox, oy, k, rot, far) {
      const ca = Math.cos(rot), sa = Math.sin(rot);
      const at = ([x, y]) => [ox + (x * ca - y * sa) * k, oy + (x * sa + y * ca) * k], deg = rot * -180 / Math.PI;
      const edge = spline([[0, 0], [-34, -118], [6, -236], [92, -318], [190, -372]], 20);
      const on = t => at(edge[Math.round(clamp(t, 0, 1) * (edge.length - 1))]);
      const f = (t, a, l, w, b, c0, c1, tip, root = .3) => { const [x, y] = on(t), q = blade(x, y, a + deg, l * k, w * k, b, tip, root); add(q.p, w * k * .52, c0, c1, [[x, y], q.end], far ? .45 : .75, .46, veil); };
      let veil = .12; const N = 10, m = far ? .75 : 1, pale = c => mixc(pearl, c, m);
      for (let i = 0; i < N; i++) { const u = i / (N - 1); f(lerp(1, .55, u), lerp(36, -32, u), lerp(400, 338, u) + 34 * Math.sin(u * 3.1), 54, lerp(-16, -32, u), pale(mixc(cream, sea, .3 + u * .5)), pale(mixc(sea, deep, .35 + u * .65)), 5, .24); }
      veil = .34;
      for (let i = 0; i < 7; i++) { const u = i / 6; f(lerp(.50, .13, u), lerp(-26, -62, u), lerp(326, 206, u), 56, -26, pale(mixc(sea, cream, u * .7)), pale(mixc(deep, rose, u * .9)), 4.4, .24); }
      veil = .42;
      for (let i = 0; i < 10; i++) { const u = i / 9; f(lerp(.94, .10, u), lerp(27, -54, u), lerp(204, 126, u), 44, -20, pale(cream), pale(mixc(apr, rose, u)), 3.6); }
      for (let i = 0; i < 10; i++) { const u = i / 9; f(lerp(.87, .05, u), lerp(24, -48, u), lerp(112, 80, u), 36, -16, pearl, pale(cream), 3); }
      add(limb([[4, 10, 34], [-34, -118, 25], [6, -236, 18], [92, -318, 12], [206, -380, 3]].map(([x, y, r]) => [...at([x, y]), r * k])), 22 * k, pearl, cream, null, .8, .2);
    }
    wing(452, 376, .84, -.24, true);

    // tail
    leaf([[720, 596, 10], [772, 640, 17], [842, 652, 14], [904, 606, 11], [916, 520, 9], [880, 452, 8], [896, 388, 6]], apr, cream, .8, .2);
    for (const [a, l, w, b] of [[150, 78, 24, -58], [4, 96, 26, 62], [112, 116, 30, -26], [38, 124, 30, 34], [76, 150, 32, 6]]) { const q = blade(896, 398, a, l, w, b, 2.4, .3); add(q.p, w * .52, amber, rose, [[896, 398], q.end], .8, .46); }

    // the far legs, one piece each
    const paw = (x, y, k) => [[0, 0], [-12, 5], [-26, 8]].map(([a, b], i) => limb([[x + 26 * k + a * .2, y - 6 * k, 14 * k], [x + a * k - 4, y + b * k * .5, 13 * k], [x + a * k - 16 * k, y + (4 + b * .4) * k, (10 - i) * k]]));
    add(join([limb([[742, 660, 50], [724, 716, 34], [762, 772, 20], [774, 806, 15], [758, 838, 15]]), ...paw(728, 850, .92)]), 30, rose, wine, [[740, 640], [740, 860]], .7, .2);
    foot(282, 592, 188, .84, [[430, 540, 40], [356, 580, 25], [296, 592, 13]], rose, cream);

    // the lion: one body, then the muscles laid on it as leaves
    add(join([limb([[690, 602, 84], [604, 548, 72], [510, 494, 80], [434, 428, 88], [386, 352, 66], [346, 284, 50], [326, 234, 44]]), limb([[690, 618, 86], [640, 680, 58], [600, 724, 34], [634, 764, 23], [662, 800, 17], [652, 830, 15], [634, 846, 15]]), ...paw(610, 856, 1)]), 62, cream, apr, [[420, 260], [720, 700]], .75, .12, .8);
    for (const [a, b] of [[640, 852], [624, 856], [608, 858]]) leaf([[a, b - 8, 3], [a - 14, b, 9], [a - 32, b + 6, 9], [a - 46, b + 6, 3]], cream, apr);
    leaf([[452, 372, 4], [540, 420, 22], [640, 486, 24], [724, 536, 18], [772, 606, 4]], cream, amber);
    leaf([[470, 470, 4], [548, 498, 24], [628, 532, 22], [700, 548, 4]], cream, amber);
    leaf([[470, 540, 4], [540, 580, 20], [610, 604, 18], [664, 600, 3]], cream, rose);
    leaf([[764, 580, 4], [764, 650, 24], [716, 704, 26], [640, 742, 14], [604, 738, 4]], amber, rose, .9);
    leaf([[728, 552, 4], [704, 622, 34], [656, 680, 30], [596, 724, 6]], amber, rose, .9);
    leaf([[668, 556, 4], [640, 606, 26], [606, 658, 22], [580, 712, 4]], amber, apr, .9);
    leaf([[592, 716, 4], [634, 754, 15], [664, 796, 11], [648, 838, 3]], apr, amber);

    // breast and neck: feathers like tiles, the upper over the lower
    const rows = [[462, 512, 118], [446, 474, 126], [428, 436, 126], [411, 398, 118], [394, 360, 104], [376, 322, 90], [360, 288, 78]];
    rows.forEach(([x, y, w], r) => { const n = 5 - (r % 2), v = r / 6; for (const i of [...Array(n).keys()].sort((a, b) => Math.abs(b - (n - 1) / 2) - Math.abs(a - (n - 1) / 2))) {
      const u = (i / (n - 1) - .5) * 1.5, X = x + .85 * w * u, Y = y - w * u * .18, q = blade(X, Y - 28, -110 + u * 40 + v * 4, lerp(92, 64, v), lerp(42, 30, v), u * 26, 2.6, .5);
      add(q.p, 21, mixc(cream, pearl, v), mixc(rose, cream, .1 + v * .7), [[X, Y - 28], q.end], .7, .46, .3);
    } });

    // the near foreleg
    foot(192, 446, 170, 1, [[452, 478, 50], [372, 530, 29], [298, 490, 15], [212, 450, 12]], cream, apr);
    for (const [x, y, a, l, w, b] of [[470, 452, 214, 150, 40, -34], [462, 480, 206, 128, 36, -30], [440, 456, 208, 112, 34, -30]]) { const q = blade(x, y, a, l, w, b, 2.6, .5); add(q.p, w * .52, cream, rose, [[x, y], q.end], .7, .46, .4); }

    /* an eagle's foot: three toes forward, one back, and the talons */
    function foot(x, y, dir, k, leg, c0, c1) {
      const d = dir * Math.PI / 180, toes = [[d + 2.45, 30, .6, 38], [d - .66, 54, -.75, 50], [d + .56, 52, -.95, 52], [d - .04, 66, -.85, 56]].map(([a, l, b, g]) => {
        l *= k; const e = [x + Math.cos(a - b * .5) * l, y - Math.sin(a - b * .5) * l];
        return { p: limb([[x, y, 12 * k], [x + Math.cos(a) * l * .55, y - Math.sin(a) * l * .55, 9.5 * k], [...e, 8 * k]]), t: blade(e[0], e[1], (a - b * .4) * 180 / Math.PI, g * k, 15 * k, -b * 105, 1.5, .95).p };
      });
      add(join([limb(leg), ...toes.map(t => t.p)]), 16, c0, c1, [leg[0], [x, y]], .8, .2, .5);
      toes.forEach(t => add(t.t, 8, deep, petrol, null, 1, .4));
    }

    // the head: ears, skull, beak, brow, eye
    for (const [x, y, a, l, w, b] of [[366, 216, 8, 104, 30, 30], [360, 200, 26, 124, 32, 26], [346, 186, 48, 140, 34, 22]]) { const q = blade(x, y, a, l, w, b, 2, .55); add(q.p, w * .52, cream, rose, [[x, y], q.end], .7, .46); }
    add(closed([[386, 268], [394, 218], [368, 176], [324, 158], [280, 164], [250, 186], [244, 214], [258, 234], [286, 246], [302, 270], [326, 304], [368, 306]]), 30, pearl, cream, [[330, 160], [340, 300]], .7, .14, .7);
    for (const [x, y, a, l, w, b] of [[322, 268, -66, 62, 26, -16], [314, 246, -46, 78, 28, -18], [309, 224, -27, 88, 29, -18], [306, 200, -11, 92, 29, -20], [298, 176, 4, 92, 27, -26]]) { const q = blade(x, y, a, l, w, b, 2.4, .42); add(q.p, w * .52, pearl, mixc(cream, apr, .5), [[x, y], q.end], .62, .46, .45); }
    add(closed([[264, 172], [232, 168], [198, 180], [174, 210], [168, 252], [180, 276], [190, 250], [208, 232], [236, 225], [264, 222], [272, 198]]), 22, amber, '#EE8A45', [[262, 170], [174, 270]], 1, .3, .7);
    add(closed([[270, 227], [236, 231], [212, 242], [220, 254], [248, 256], [280, 251]]), 11, '#EE8A45', wine, null, .9, .3);
    add(blade(342, 170, 199, 112, 27, 12, 2, .5).p, 13, cream, amber, null, .8, .46, .5);
    out.push({ eye: [284, 204, 8.6] });

    wing(498, 424, 1.04, .05, false);
    return out;
  }

  /* exact distance to the outside, one axis at a time */
  function edt(f, w, h) {
    const n = Math.max(w, h), v = new Int32Array(n), z = new Float64Array(n + 1), d = new Float64Array(n), g = new Float64Array(n);
    const one = (get, set, m) => {
      for (let i = 0; i < m; i++) g[i] = get(i);
      let k = 0; v[0] = 0; z[0] = -1e20; z[1] = 1e20;
      for (let q = 1; q < m; q++) { let s; do { const p = v[k]; s = ((g[q] + q * q) - (g[p] + p * p)) / (2 * q - 2 * p); } while (s <= z[k] && --k > -1); k++; v[k] = q; z[k] = s; z[k + 1] = 1e20; }
      k = 0; for (let q = 0; q < m; q++) { while (z[k + 1] < q) k++; const p = v[k]; d[q] = (q - p) * (q - p) + g[p]; }
      for (let i = 0; i < m; i++) set(i, d[i]);
    };
    for (let x = 0; x < w; x++) one(y => f[y * w + x], (y, a) => { f[y * w + x] = a; }, h);
    for (let y = 0; y < h; y++) one(x => f[y * w + x], (x, a) => { f[y * w + x] = a; }, w);
    for (let i = 0; i < w * h; i++) f[i] = Math.sqrt(f[i]);
  }

  /* a box average that ignores what lies outside the part */
  function blur(a, m, w, h, r) {
    const one = (src, n, len, s0, s1) => { const o = new Float32Array(src.length); for (let j = 0; j < n; j++) { let v = 0, c = 0; const at = i => j * s1 + i * s0;
      for (let i = -r; i < len; i++) { const p = i + r, q = i - r - 1; if (p < len && m[at(p)]) { v += src[at(p)]; c++; } if (q >= 0 && m[at(q)]) { v -= src[at(q)]; c--; } if (i >= 0) o[at(i)] = c ? v / c : 0; } } return o; };
    return one(one(a, h, w, 1, w), w, h, w, 1);
  }

  function* steps(k) {
    const W = Math.round(VW * k), H = Math.round(VH * k), N = new Float32Array(W * H * 4);
    const tmp = document.createElement('canvas'); tmp.width = W; tmp.height = H; const tx = tmp.getContext('2d', { willReadFrequently: true });
    const st = document.createElement('canvas'); st.width = W; st.height = H; const sx = st.getContext('2d');
    for (const q of parts()) {
      yield;
      if (q.eye) { const [x, y, r] = q.eye; sx.globalCompositeOperation = 'source-over'; sx.setTransform(k, 0, 0, k, OX * k, OY * k); for (const [c, a, b, q] of [['#5A2416', 0, 0, 1.35], ['#F7A93B', 0, 0, 1.08], ['#0B2322', -.5, .3, .72], ['#FFFFFF', 1.5, -2.6, .24]]) { sx.fillStyle = c; sx.beginPath(); sx.ellipse(x + a, y + b, r * q * 1.12, r * q, -.3, 0, 7); sx.fill(); } continue; }
      const b = q.p.b, x0 = Math.max(0, Math.floor((b[0] + OX) * k) - 2), y0 = Math.max(0, Math.floor((b[1] + OY) * k) - 2), x1 = Math.min(W - 1, Math.ceil((b[2] + OX) * k) + 2), y1 = Math.min(H - 1, Math.ceil((b[3] + OY) * k) + 2);
      const w = x1 - x0 + 1, h = y1 - y0 + 1; if (w < 3 || h < 3) continue;
      tx.setTransform(1, 0, 0, 1, 0, 0); tx.clearRect(x0, y0, w, h); tx.setTransform(k, 0, 0, k, OX * k, OY * k); tx.fillStyle = '#000'; tx.fill(q.p);
      const im = tx.getImageData(x0, y0, w, h).data;
      const f = new Float32Array(w * h), A = (x, y) => im[(y * w + x) * 4 + 3] / 255;
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) f[y * w + x] = A(x, y) > .5 ? 1e10 : 0;
      edt(f, w, h);
      /* slope: round at the rim, a flat cut towards the ridge; averaged over a few pixels, or the grid shows */
      const B = q.bevel * k, at = (x, y) => f[clamp(y, 0, h - 1) * w + clamp(x, 0, w - 1)];
      let gx = new Float32Array(w * h), gy = new Float32Array(w * h);
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
        const i = y * w + x; if (!f[i]) continue; const t = clamp(f[i] / B, 0, 1), m = (q.cut + (.97 - q.cut) * (1 - t) ** 1.7) * (1 - t ** 6 * .85);
        const X = at(x + 1, y) - at(x - 1, y), Y = at(x, y + 1) - at(x, y - 1), l = Math.max(Math.hypot(X, Y), .6); gx[i] = -X / l * m; gy[i] = -Y / l * m;
      }
      const br = Math.max(1, Math.round((B > 26 * k ? 5 : 2) * k)); for (let j = 0; j < 2; j++) { gx = blur(gx, f, w, h, br); gy = blur(gy, f, w, h, br); }
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
        const a = A(x, y); if (a < .01) continue;
        const j = y * w + x, t = clamp(f[j] / B, 0, 1), i = ((y + y0) * W + x + x0) * 4, ht = Math.sqrt(1 - (1 - t) ** 2) * q.th, pa = N[i + 3];
        N[i] = lerp(N[i], gx[j] * .94 + N[i] * .16, a); N[i + 1] = lerp(N[i + 1], gy[j] * .94 + N[i + 1] * .16, a);
        N[i + 2] = Math.min(1, N[i + 2] * (1 - a * .45) + ht * a * .7); N[i + 3] = pa + a * (1 - pa);
      }
      sx.setTransform(k, 0, 0, k, OX * k, OY * k);
      if (q.veil) { sx.globalCompositeOperation = 'source-atop'; sx.globalAlpha = q.veil; sx.fillStyle = '#FFF8EE'; sx.fill(q.p); sx.globalAlpha = 1; }
      sx.globalCompositeOperation = 'multiply';
      const X0 = x0 / k - OX, Y0 = y0 / k - OY, L = q.line || [[X0, Y0], [X0, Y0 + h / k]], g = sx.createLinearGradient(...L[0], ...L[1]);
      g.addColorStop(0, q.c0); g.addColorStop(1, q.c1); sx.fillStyle = g; sx.fill(q.p);
    }
    const nc = document.createElement('canvas'); nc.width = W; nc.height = H; const nx = nc.getContext('2d'), im = nx.createImageData(W, H);
    for (let i = 0; i < W * H * 4; i += 4) { const l = Math.min(1, .99 / (Math.hypot(N[i], N[i + 1]) || 1)); im.data[i] = (N[i] * l * .5 + .5) * 255; im.data[i + 1] = (N[i + 1] * l * .5 + .5) * 255; im.data[i + 2] = N[i + 2] * 255; im.data[i + 3] = N[i + 3] * 255; }
    nx.putImageData(im, 0, 0);
    return { norm: nc, stain: st };
  }
  /* in slices, so that the page stays awake */
  const cast = (k, slice = 14) => new Promise(done => { const g = steps(k); (function go() { const t = performance.now(); let r; do r = g.next(); while (!r.done && performance.now() - t < slice); r.done ? done(r.value) : setTimeout(go); })(); });
  const castNow = k => { const g = steps(k); let r; do r = g.next(); while (!r.done); return r.value; };
  /* without a shader: the same normals, lit by hand on a plain canvas */
  function flat(k, lx, ly) {
    const m = castNow(k), W = m.norm.width, H = m.norm.height, c = document.createElement('canvas'); c.width = W; c.height = H;
    const N = m.norm.getContext('2d').getImageData(0, 0, W, H).data, C = m.stain.getContext('2d').getImageData(0, 0, W, H).data, x = c.getContext('2d'), im = x.createImageData(W, H), O = im.data;
    for (let i = 0; i < O.length; i += 4) { if (!N[i + 3]) continue; const nx = N[i] / 127.5 - 1, ny = N[i + 1] / 127.5 - 1, th = N[i + 2] / 255, s = Math.min(1, nx * nx + ny * ny), d = nx * lx + ny * ly, hi = Math.max(0, -d) ** 3 * .6, sh = 1 - .4 * s * (d < 0 ? .5 : .9) + Math.max(0, d) * .22;
      for (let j = 0; j < 3; j++) O[i + j] = 255 * clamp((C[i + j] / 255) ** (.3 + 1.25 * th) * sh + hi, 0, 1); O[i + 3] = N[i + 3]; }
    x.putImageData(im, 0, 0); return c;
  }
  return { VW, VH, parts, cast, castNow, flat };
})();

/* ------------------------------------------------------------------ the tier emblems
   One silhouette, a drop of glass shaped like a shield. Inside it the same event, caught later each
   time: the drop hangs, it lands, a collar rises, the collar becomes a crown. */
const TIERS = ['unranked', 'bronze', 'silver', 'gold', 'platinum'];
const METAL = {   // dark, body, bright, edge light
  unranked: ['#48605E', '#8FA6A3', '#E6F0ED', '#B8C9C6'],
  bronze:   ['#5B2713', '#BB6A3A', '#FFC79B', '#8E4722'],
  silver:   ['#47575A', '#A9B9BB', '#FFFFFF', '#6F8184'],
  gold:     ['#7A4505', '#E6A52B', '#FFF2B8', '#AD6C0C'],
  platinum: ['#3E7F7B', '#B7E6DC', '#FFFFFF', '#F2B9AE'],
};
const SHIELD = 'M50 3.5C77 3.5 95.5 12.5 95.5 38C95.5 70 72 94 50 109C28 94 4.5 70 4.5 38C4.5 12.5 23 3.5 50 3.5Z';
const Emblem = (() => {
  const f1 = v => (Math.round(v * 100) / 100).toString();
  /* a splash crown: a ring of water whose edge rises into n points and leans outward */
  function crown({ n, cx, cy, rx, ry, h0, h1, flare, pw, step = 3 }) {
    const top = h0 + h1, at = th => {
      const pk = n ? Math.pow(.5 + .5 * Math.cos(n * (th - Math.PI / 2)), pw) : 0, h = h0 + h1 * pk, k = 1 + flare * Math.pow(h / top, 1.6);
      return [cx + rx * k * Math.cos(th), cy + ry * k * Math.sin(th) - h];
    };
    const run = (a, b) => { const o = []; for (let i = 0; i <= 180 / step; i++) o.push(at(a + (b - a) * i / (180 / step))); return o; };
    const d = p => p.map((q, i) => (i ? 'L' : 'M') + f1(q[0]) + ' ' + f1(q[1])).join('');
    const F = run(0, Math.PI), B = run(Math.PI, 2 * Math.PI);
    const tips = [...Array(n || 0).keys()].map(i => { const th = Math.PI / 2 + i * 2 * Math.PI / n, p = at(th); return { x: p[0], y: p[1], front: Math.sin(th) > -.05, lean: Math.cos(th) }; });
    return { front: `${d(F)}A${rx} ${ry} 0 0 0 ${f1(cx + rx)} ${cy}Z`.replace(/A[^Z]+Z/, `L${f1(cx - rx)} ${cy}A${rx} ${ry} 0 0 0 ${f1(cx + rx)} ${cy}Z`),
      back: `${d(B)}L${f1(cx + rx)} ${cy}A${rx} ${ry} 0 0 0 ${f1(cx - rx)} ${cy}Z`, rimF: d(F), rimB: d(B), tips };
  }
  const SHAPE = {
    bronze:   { n: 0, cx: 50, cy: 66, rx: 21, ry: 7, h0: 9, h1: .01, flare: .22, pw: 1 },
    silver:   { n: 5, cx: 50, cy: 67, rx: 20, ry: 7, h0: 11, h1: 10, flare: .34, pw: 2.2 },
    gold:     { n: 7, cx: 50, cy: 69, rx: 20, ry: 7, h0: 14, h1: 21, flare: .50, pw: 2.6 },
    platinum: { n: 9, cx: 50, cy: 72, rx: 19, ry: 6.5, h0: 17, h1: 28, flare: .60, pw: 2.0 },
  };
  function defs() {
    const lg = (id, st, a = 'x1="0" y1="0" x2="1" y2="0"') => `<linearGradient id="${id}" ${a}>${st.map(([o, c, op = 1]) => `<stop offset="${o}" stop-color="${c}" stop-opacity="${op}"/>`).join('')}</linearGradient>`;
    const rg = (id, st, a) => `<radialGradient id="${id}" ${a}>${st.map(([o, c, op = 1]) => `<stop offset="${o}" stop-color="${c}" stop-opacity="${op}"/>`).join('')}</radialGradient>`;
    let s = '';
    for (const t of TIERS) {
      const [d, m, b, e] = METAL[t];
      s += rg(`e-body-${t}`, [[0, b, t === 'unranked' ? .10 : .34], [.45, m, t === 'unranked' ? .10 : .30], [.8, d, t === 'unranked' ? .22 : .62], [1, d, t === 'unranked' ? .34 : .92]], 'cx=".5" cy=".62" r=".66"');
      s += lg(`e-rim-${t}`, [[0, b, .95], [.35, m, .25], [.65, d, .15], [1, b, .8]], 'x1=".15" y1="0" x2=".8" y2="1"');
      s += t === 'platinum'
        ? lg(`e-front-${t}`, [[0, '#4E9590'], [.14, '#CFF4EA'], [.30, '#FFFFFF'], [.44, '#F7C7BB'], [.58, '#9FDCD1'], [.72, '#F4FFFB'], [.86, '#7DBDB4'], [1, '#2F706C']])
        : lg(`e-front-${t}`, [[0, d], [.12, m], [.30, b], [.42, m], [.62, e], [.76, m], [.88, b], [1, d]]);
      s += t === 'platinum' ? lg(`e-back-${t}`, [[0, '#B4E3DA'], [.25, '#6DB5AC'], [.5, '#EDBCAF'], [.72, '#74BAB1'], [1, '#CDEEE6']]) : lg(`e-back-${t}`, [[0, m], [.25, d], [.5, e], [.78, d], [1, m]]);
      s += rg(`e-bead-${t}`, [[0, '#fff'], [.35, b], [.75, m], [1, d]], 'cx=".36" cy=".3" r=".75"');
      s += rg(`e-pool-${t}`, [[0, b, .9], [.5, m, .55], [1, d, .0]], 'cx=".5" cy=".5" r=".5"');
    }
    s += lg('e-shine', [[0, '#fff', .95], [1, '#fff', 0]], 'x1=".1" y1="0" x2=".7" y2="1"');
    s += `<clipPath id="e-clip"><path d="${SHIELD}"/></clipPath>`;
    s += lg('v-shade', [[0, '#fff', .55], [.35, '#fff', .05], [1, '#fff', .35]], 'x1="0" y1="0" x2="0" y2="1"');
    for (const t of TIERS) { const [d, m, b] = METAL[t]; s += lg(`v-${t}`, [[0, b], [.42, m], [1, t === 'unranked' ? m : d]], 'x1="0" y1="0" x2="0" y2="1"'); }
    return `<svg class="zero" width="0" height="0"><defs>${s}</defs></svg>`;
  }

  function full(t, mid) {
    const [d, m, b] = METAL[t], s = SHAPE[t], c = s && crown(s), sw = mid ? 3.6 : 1.5; let g = '';
    const ring = (rx, ry, y, o, w = 1.1, dash = '') => `<ellipse cx="50" cy="${y}" rx="${rx}" ry="${ry}" fill="none" stroke="${b}" stroke-opacity="${o}" stroke-width="${w}"${dash && ` stroke-dasharray="${dash}"`}/>`;
    if (t === 'unranked') {
      g += `<ellipse cx="50" cy="74" rx="30" ry="9.5" fill="${b}" fill-opacity=".10"/>` + ring(30, 9.5, 74, .85, mid ? 3.4 : 1.4, mid ? '9 6' : '4 4');
      g += `<path d="M50 24C54 33 61.5 39 61.5 47A11.5 11.5 0 0 1 38.5 47C38.5 39 46 33 50 24Z" fill="url(#e-bead-unranked)" fill-opacity=".9"/>`;
    } else {
      const y = s.cy + 1;
      g += `<ellipse cx="50" cy="${y}" rx="37" ry="12.5" fill="url(#e-pool-${t})"/>`;
      if (!mid) { const k = TIERS.indexOf(t); for (let i = 0; i < 3; i++) g += ring(27 + i * 6.5, 9 + i * 2.4, y + 1 + i * .8, [.75, .45, .22][i] + k * .02, 1.1 - i * .2); }
      g += `<g class="e-crown"><path d="${c.back}" fill="url(#e-back-${t})"/><path d="${c.rimB}" fill="none" stroke="${b}" stroke-width="${mid ? 2 : .9}" stroke-opacity=".8" stroke-linejoin="round"/>`;
      if (t === 'platinum' && !mid) g += `<path d="M44 74C47.5 62 48.8 48 49.2 33C49.4 28 50.6 28 50.8 33C51.2 48 52.5 62 56 74Z" fill="url(#e-front-platinum)"/><path d="M48.6 60C49.2 52 49.6 44 49.7 35" fill="none" stroke="#fff" stroke-width=".8"/><circle cx="50" cy="27.4" r="3.3" fill="url(#e-bead-platinum)"/>`;
      g += `<path d="${c.front}" fill="url(#e-front-${t})"/>`;
      if (!mid) g += `<path d="${c.front}" fill="url(#v-shade)" opacity=".5"/>`;
      g += `<path d="${c.rimF}" fill="none" stroke="#fff" stroke-width="${mid ? 2.2 : 1}" stroke-opacity=".9" stroke-linejoin="round"/>`;
      if (t === 'bronze' && !mid) g += `<circle cx="50" cy="35" r="5.2" fill="url(#e-bead-bronze)"/><circle cx="50" cy="46.5" r="2.1" fill="url(#e-bead-bronze)"/>`;
      if (t === 'bronze' && mid) g += `<circle cx="50" cy="37" r="7" fill="url(#e-bead-bronze)"/>`;
      if (t === 'gold' || t === 'platinum') for (const p of c.tips) if (!mid || p.front) g += `<circle cx="${f1(p.x + p.lean * 1.2)}" cy="${f1(p.y - (mid ? 2 : 2.4))}" r="${mid ? 4.2 : p.front ? 2.6 : 1.9}" fill="url(#e-bead-${t})"/>`;
      if (t === 'platinum' && !mid) for (const [x, y2, r, k] of [[50, 13.5, 3.1, 0], [35, 17.5, 1.7, 1], [65.5, 17, 1.9, 2], [23.5, 27, 1.5, 3], [77, 26, 1.6, 4]]) g += `<circle class="e-fly f${k}" cx="${x}" cy="${y2}" r="${r}" fill="url(#e-bead-platinum)"/>`;
      g += '</g>';
      if (!mid) g += `<path d="M${50 - s.rx - 2} ${y + 3}Q50 ${y + 14} ${50 + s.rx + 2} ${y + 3}" fill="none" stroke="#fff" stroke-opacity=".35" stroke-width="1"/>`;
      if (t === 'gold' && !mid || t === 'platinum' && !mid) g += `<path d="M50 104C40 97 32 89.5 27 82.5C41 91 59 91 73 82.5C68 89.5 60 97 50 104Z" fill="${b}" fill-opacity=".34"/>`;
    }
    const sheen = t === 'platinum' && !mid ? `<g class="e-sheen"><path d="M-40 -10L-14 -10L-52 122L-78 122Z" fill="#fff" fill-opacity=".34"/><path d="M-6 -10L2 -10L-36 122L-44 122Z" fill="#fff" fill-opacity=".26"/></g>` : '';
    return `<path d="${SHIELD}" class="e-ground"/><path d="${SHIELD}" fill="url(#e-body-${t})"/><g clip-path="url(#e-clip)">
      ${mid ? '' : `<path d="${SHIELD}" fill="none" stroke="url(#e-rim-${t})" stroke-width="13" stroke-opacity=".55"/><path d="${SHIELD}" fill="none" stroke="${d}" stroke-opacity=".5" stroke-width="5"/>`}
      ${g}${sheen}
      ${mid ? '' : `<path d="M13 41C11 21 24 11.5 44 10.2C29 15 20 25 19.5 45C19 52 14 49 13 41Z" fill="url(#e-shine)"/><path d="M87 52C84 69 72 84 58 95" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="2" stroke-linecap="round"/>`}
      </g><path d="${SHIELD}" fill="none" stroke-width="${sw}"${t === 'unranked' ? ` stroke-dasharray="${mid ? '12 7' : '6 4.2'}"` : ''} class="e-edge"/>`;
  }
  /* at 16 px only the outline and the number of points survive, so they are drawn on the pixel grid */
  const MICRO = {
    unranked: '<path d="M8 1.2C12 1.2 14.4 2.6 14.4 6.2C14.4 10.6 11 13.4 8 15.2C5 13.4 1.6 10.6 1.6 6.2C1.6 2.6 4 1.2 8 1.2Z" fill="none" stroke="currentColor" stroke-width="1.3" stroke-dasharray="2.4 1.6"/><circle cx="8" cy="6.8" r="1.7" fill="currentColor"/>',
    bronze: '<path d="M8 1.2C12 1.2 14.4 2.6 14.4 6.2C14.4 10.6 11 13.4 8 15.2C5 13.4 1.6 10.6 1.6 6.2C1.6 2.6 4 1.2 8 1.2Z" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M4.4 7.6H11.6C11.4 9.6 10 10.8 8 10.8S4.6 9.6 4.4 7.6Z" fill="currentColor"/>',
    silver: '<path d="M8 1.2C12 1.2 14.4 2.6 14.4 6.2C14.4 10.6 11 13.4 8 15.2C5 13.4 1.6 10.6 1.6 6.2C1.6 2.6 4 1.2 8 1.2Z" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M4 5L6 7L8 4.6L10 7L12 5L11 10.4Q8 11.6 5 10.4Z" fill="currentColor"/>',
    gold: '<path d="M8 .5C12.4 .5 15 2 15 6.2C15 11 11.4 14 8 16C4.6 14 1 11 1 6.2C1 2 3.6 .5 8 .5Z" fill="currentColor"/><path d="M3.4 4.2L5.8 6.6L8 2.8L10.2 6.6L12.6 4.2L11.2 10.6Q8 12 4.8 10.6Z" class="e-cut"/>',
    platinum: '<path d="M8 .5C12.4 .5 15 2 15 6.2C15 11 11.4 14 8 16C4.6 14 1 11 1 6.2C1 2 3.6 .5 8 .5Z" fill="currentColor"/><path d="M3 5.6L5.2 7.6L6.4 4.4L8 7L9.6 4.4L10.8 7.6L13 5.6L11.4 11.4Q8 13 4.6 11.4Z" class="e-cut"/><circle cx="8" cy="3.2" r="1.2" class="e-cut"/><circle cx="4.6" cy="3.6" r=".8" class="e-cut"/><circle cx="11.4" cy="3.6" r=".8" class="e-cut"/>',
  };
  function draw(t, px, title) {
    const a = title ? `role="img" aria-label="${esc(title)}"` : 'aria-hidden="true"', w = Math.round(px * .9);
    if (px <= 20) return `<svg class="em em-${t}" width="${px}" height="${px}" viewBox="0 0 16 16.4" ${a}>${MICRO[t]}</svg>`;
    return `<svg class="em em-${t}" width="${w}" height="${px}" viewBox="0 0 100 112" style="--b:${METAL[t][2]};--d:${METAL[t][0]}" ${a}>${full(t, px < 48)}</svg>`;
  }
  return { draw, defs };
})();

/* Who sits in a seat: a vessel with something in it. A bot's vessel is square. */
const mark = (kind, px = 16) => `<svg class="mk" width="${px}" height="${px}" viewBox="0 0 16 16" aria-hidden="true">${{
  player: '<circle cx="8" cy="8" r="6.6" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M3.2 9.2Q5.6 7.9 8 9.2T12.8 9.2A4.9 4.9 0 0 1 3.2 9.2Z" fill="currentColor"/>',
  bot: '<rect x="1.4" y="1.4" width="13.2" height="13.2" fill="none" stroke="currentColor" stroke-width="1.4"/><rect x="3.6" y="8.6" width="8.8" height="3.8" fill="currentColor"/><rect x="4.6" y="4.4" width="1.8" height="1.8" fill="currentColor"/><rect x="9.6" y="4.4" width="1.8" height="1.8" fill="currentColor"/>',
  free: '<circle cx="8" cy="8" r="6.6" fill="none" stroke="currentColor" stroke-width="1.4" stroke-dasharray="2.6 2"/>',
  up: '<path d="M8 3L13 11H3Z" fill="currentColor"/>', down: '<path d="M8 13L13 5H3Z" fill="currentColor"/>', same: '<path d="M3 8H13" stroke="currentColor" stroke-width="1.6"/>',
}[kind]}</svg>`;

/* ------------------------------------------------------------------ small words */
const ALL = [...D.ladder, ...D.unranked], byName = Object.fromEntries(ALL.map(p => [p.name, p]));
const LO = 1000, HI = 2100, pos = r => (r - LO) / (HI - LO) * 100;
const mins = m => m < 60 ? `${m} min` : `${Math.floor(m / 60)} h${m % 60 ? ` ${m % 60} min` : ''}`;
const ago = a => /min$|h$|days?$/.test(a) ? a + ' ago' : a;
const pct = (a, n) => Math.round(a / n * 100);
const signed = n => n > 0 ? '+' + n : n < 0 ? '−' + -n : '±0';
const day = d => new Date(d + 'T12:00:00Z').toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' });
const who = (n, px) => n === null ? 'Player' : `<b>${esc(n)}</b>${byName[n]?.bot ? `<span class="bot" title="A bot">${mark('bot', px || 13)}<span class="vh"> (bot)</span></span>` : ''}`;
const list = a => a.length < 2 ? a.join('') : a.slice(0, -1).join(', ') + ' and ' + a.at(-1);
const sample = 'Prototype';

/* ------------------------------------------------------------------ the vessel
   Every player gets the same amount of liquid. Its width is the rating's ±, so its height follows. */
const shapeOf = dev => lerp(.5, 1.2, clamp((dev - 30) / 110, 0, 1));
const fullness = p => { let s = 0; for (let i = 0; i < 60; i++) s += (1 - ((i + .5) / 60) ** 2) ** p; return s / 60; };
const VOL = 31 * fullness(shapeOf(31));
function bead(p, top = 34) {
  const e = shapeOf(p.deviation), h = Math.max(top * VOL / (p.deviation * fullness(e)), 3.5), pt = [], hi = [];
  for (let i = 0; i <= 48; i++) { const u = i / 24 - 1, y = (1 - u * u) ** e; pt.push(`${(u * 50 + 50).toFixed(2)} ${(100 - y * 100).toFixed(2)}`); }
  for (let i = 8; i <= 26; i++) { const u = i / 24 - 1, y = (1 - u * u) ** e; hi.push(`${(u * 43 + 50).toFixed(2)} ${(100 - y * 84).toFixed(2)}`); }
  return `<svg class="bead" style="left:${pos(p.rating - p.deviation).toFixed(2)}%;width:${(p.deviation * 200 / (HI - LO)).toFixed(2)}%;--h:${h.toFixed(1)}px" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true"><path d="M${pt.join('L')}Z" fill="url(#v-${p.tier})"/><path d="M${hi.join('L')}" fill="none" stroke="#fff" stroke-opacity=".75" stroke-width="1.6" stroke-linecap="round" vector-effect="non-scaling-stroke"/><path d="M${pt.join('L')}" fill="none" class="bead-e be-${p.tier}" vector-effect="non-scaling-stroke"/></svg>`;
}
const tube = (p, top) => `<span class="tube">${bead(p, top)}<i class="pin" style="left:${pos(p.rating).toFixed(2)}%"></i></span>`;

/* ------------------------------------------------------------------ lobby */
const L = { format: 'all', open: false, ladder: 'open-field', q: 'idle', t0: 0, left: 0, note: '' };
const joinable = t => t.state === 'waiting' && t.seats.some(s => !s.taken);
const narrow = mq('(max-width: 760px)'), RAD = { 2: 40, 4: 49, 6: 61, 8: 73 };
function seatPlan(t) {
  const k = narrow.matches ? .74 : 1, SEATR = 12 * (k + 1) / 2, n = t.seats.length, R = (RAD[n] || 60) * k, T = t.teams.length, solo = t.teams.every(x => x === 1);
  let out = [];
  if (solo) out = t.seats.map((s, i) => ({ a: (n === 2 ? Math.PI : -Math.PI / 2) + i * 2 * Math.PI / n, s }));
  else { let i = 0; t.teams.forEach((c, k) => { const mid = Math.PI + k * 2 * Math.PI / T, st = (2 * SEATR + 5) / R; for (let j = 0; j < c; j++) out.push({ a: mid + (j - (c - 1) / 2) * st, s: t.seats[i++] }); }); }
  return { R, rs: SEATR, seats: out.map(o => ({ a: o.a, state: o.s.yours ? 2 : o.s.taken ? 1 : 0 })) };
}
function people(t) {
  if (t.kind === 'ranked' && t.state === 'starting') return 'Player v Player, names at the start';
  const free = t.seats.filter(s => !s.taken).length, teams = t.teams.map((_, k) => t.seats.filter(s => s.team === k));
  const one = s => s.yours ? '<b>your seat</b>' : s.taken ? who(s.name) : '<span class="free">free</span>';
  if (teams.length > 3) {
    const named = t.seats.filter(s => s.taken && s.name).map(s => who(s.name)), anon = t.seats.filter(s => s.taken && !s.name).length;
    if (anon) named.push(`${anon} player${anon > 1 ? 's' : ''}`); if (t.seats.some(s => s.yours)) named.push('<b>your seat</b>'); return list(named);
  }
  return teams.map(m => m.map(one).join(', ')).join(' <span class="v">v</span> ');
}
function stateOf(t) {
  if (t.state === 'starting') return ['Starting', `in <span data-count="${t.countdown_s}">${t.countdown_s}</span> s`];
  const free = t.seats.filter(s => !s.taken).length;
  if (t.state === 'waiting') return [`${free} of ${t.seats.length} seats free`, `for ${mins(t.minutes)}`];
  if (t.state === 'paused') return ['Paused', `after ${mins(t.minutes)}`];
  return [`Running ${mins(t.minutes)}`, `${t.spectators} watching`];
}
function tableRow(t) {
  const [a, b] = stateOf(t), p = seatPlan(t), s = 2 * (p.R + p.rs), j = joinable(t);
  const f = t.format === 'Free for all' ? '<span class="ffa">Free<br>for all</span>' : esc(t.format);
  return `<li class="tb is-${t.state}" data-id="${t.id}">
    <div class="tb-drop"><div class="drop f${t.format.length}" data-table="${t.id}" style="--s:${s}px"><span>${f}</span></div></div>
    <div class="tb-main"><h3>${esc(t.name)}</h3><p>${t.kind === 'ranked' ? 'Ranked ' : 'Casual '}${esc(t.where)}</p><p class="tb-who">${people(t)}</p></div>
    <div class="tb-state"><b>${a}</b><span>${b}</span><code>${esc(t.rules)}</code></div>
    <div class="tb-act">${j ? `<button class="btn" data-join="${t.id}">Join</button>` : t.state === 'running' ? `<button class="link" data-watch="${t.id}">Watch</button>` : ''}</div></li>`;
}
function tablesHTML() {
  const T = D.tables.filter(t => (L.format === 'all' || t.format === L.format) && (!L.open || joinable(t)));
  if (!T.length) return `<p class="none">No ${L.format === 'all' ? '' : esc(L.format) + ' '}table has a free seat. The quickest way to one is to create it.</p>`;
  const g = [['With a free seat', T.filter(joinable)], ['Being played', T.filter(t => ['running', 'starting'].includes(t.state))], ['Paused', T.filter(t => t.state === 'paused')]];
  return g.filter(x => x[1].length).map(([h, r]) => `<h2 class="grp">${h} <span>${r.length}</span></h2><ul class="tbs">${r.map(tableRow).join('')}</ul>`).join('');
}
function queueHTML() {
  const l = D.ladders.find(x => x.id === L.ladder), live = D.ladders.filter(x => x.live);
  if (L.q === 'idle') return `<h2>Ranked queue</h2><p class="q-sub">${esc(l.format)}, <code>${esc(l.rules)}</code>, season ${l.season}</p>
    <div class="q-pick" role="radiogroup" aria-label="Ladder">${live.map(x => `<button role="radio" aria-checked="${x.id === L.ladder}" data-ladder="${x.id}"><span>${esc(x.name)}</span><span>${x.waiting ? x.waiting + ' waiting' : 'nobody yet'}</span></button>`).join('')}</div>
    <button class="btn go" data-q="start">Find a match</button>
    <p class="q-note">${L.note || `You get ${l.accept_s} s to accept. After ${l.bot_after_s} s alone, a bot takes the other seat.`}</p>`;
  if (L.q === 'waiting') return `<h2>Waiting, ${esc(l.name)}</h2><p class="q-time" role="timer"><span id="q-t">0:00</span></p>
    <p class="q-sub" id="q-s">A bot takes the seat in ${l.bot_after_s} s.</p>
    <div class="q-row"><button class="btn" data-q="leave">Leave the queue</button></div>
    <p class="q-note"><button class="link" data-q="skip">Skip the wait</button> (in this prototype only)</p>`;
  return `<h2>The table is set</h2><p class="q-time" role="timer"><span id="q-t">${l.accept_s}</span><small>s</small></p>
    <p class="q-seats">${mark('player', 20)} Player <span class="v">v</span> ${mark('player', 20)} Player</p>
    <button class="btn go" data-q="play">Start the game</button>
    <p class="q-note">Names, factions and tiers appear once it runs. <button class="link" data-q="leave">Decline</button></p>`;
}
function lobby() {
  const f = ['all', ...new Set(D.tables.map(t => t.format))], n = D.tables.filter(joinable).length, [n0, ...ns] = D.news;
  const news = (x, big) => `<article class="${big ? 'big' : ''}"><p class="when">${esc(cap1(x.type))}, ${day(x.date)}</p><h3>${esc(x.title).replace('…', '…\u2060')}</h3><p>${esc(x.text)}</p>${x.changes.length ? `<dl>${x.changes.map(([k, v]) => `<div><dt>${esc(cap1(k))}</dt><dd>${esc(v)}</dd></div>`).join('')}</dl>` : ''}</article>`;
  return `<section class="v-lobby"><h1 class="giant">The Long Table</h1>
    <div class="hall"><div class="hall-main">
      <div class="hall-line"><p>${D.server.online} players are here, ${D.server.games} games are on, ${n} tables have a free seat.</p><button class="link" data-create>Create a table</button></div>
      <div class="sheet"><div class="filter"><div class="seg" role="group" aria-label="Format">${f.map(x => `<button aria-pressed="${x === L.format}" data-format="${esc(x)}">${x === 'all' ? 'All formats' : esc(x)}</button>`).join('')}</div>
        <label class="tick"><input type="checkbox" id="only"${L.open ? ' checked' : ''}><span>Only tables I can join</span></label></div>
        <div id="tables" aria-live="polite">${tablesHTML()}</div></div></div>
      <aside class="hall-side"><div class="queue glass" id="queue" data-r="96"><div class="queue-in" id="queue-in">${queueHTML()}</div></div></aside></div>
    <div class="below"><section class="news"><h2>News</h2>${news(n0, true)}<div class="two">${ns.map(x => news(x)).join('')}</div></section>
      <section class="halls"><h2>Halls nearby</h2>${D.servers.filter(s => !s.here).map(s => `<div class="hallrow"><h3>${esc(s.name)}</h3><p>${s.online} online, ${s.games} games</p><p>${esc(cap1(s.vouched))}</p><p><code>${esc(s.address)}</code></p><p><code>${esc(s.key)}</code></p>${s.protocol !== D.server.protocol ? `<p class="warn">Speaks protocol ${s.protocol}, this hall speaks ${D.server.protocol}. Your client will need the older one.</p>` : ''}</div>`).join('')}</section></div></section>`;
}

/* ------------------------------------------------------------------ ladder */
const S = { ladder: 'open-field', row: null };
const form = p => `<span class="form" aria-label="Last five: ${p.form.map(f => ({ W: 'won', L: 'lost', D: 'drawn' }[f])).join(', ')}">${p.form.map(f => `<i class="r${f}">${f}</i>`).join('')}</span>`;
const lastGame = p => `${{ W: 'Beat', L: 'Lost to', D: 'Drew with' }[p.last.result]} ${who(p.last.opponent)} ${esc(ago(p.last.age))}, ${signed(p.last.change)}`;
const moved = p => p.move ? `<span class="mv" title="${p.move < 0 ? 'up' : 'down'} ${Math.abs(p.move)}">${mark(p.move < 0 ? 'up' : 'down', 10)}${Math.abs(p.move)}<span class="vh"> places ${p.move < 0 ? 'up' : 'down'}</span></span>` : '<span class="mv"></span>';
function trail(p) {
  const T = [...p.trend].reverse(), st = 15, H = st * 10 + 6, pt = T.map((r, i) => [pos(r), i * st + 8]);
  return `<div class="trail" style="height:${H}px"><svg viewBox="0 0 100 ${H}" preserveAspectRatio="none" aria-hidden="true"><path d="M${pt.map(q => q.map(v => v.toFixed(2)).join(' ')).join('L')}" fill="none" stroke="var(--accent)" stroke-width="2" stroke-linejoin="round" vector-effect="non-scaling-stroke"/></svg>
    ${pt.map(([x, y], i) => `<i style="left:${x.toFixed(2)}%;top:${y}px"${i ? '' : ' class="now"'}></i>`).join('')}
    <b${pt[0][0] > 50 ? ' class="far"' : ''} style="left:${pt[0][0].toFixed(2)}%;top:${pt[0][1]}px">${T[0]} now</b><b${pt[9][0] > 50 ? ' class="far"' : ''} style="left:${pt[9][0].toFixed(2)}%;top:${pt[9][1]}px">${T[9]}, nine games earlier</b></div>`;
}
function ladderRow(p) {
  const id = 'p-' + ALL.indexOf(p), open = S.row === p.name;
  return `<li class="pl t-${p.tier}" data-tier="${p.tier}"><button class="row" aria-expanded="${open}" aria-controls="${id}" data-row="${esc(p.name)}">
      <span class="rk">${p.rank ?? '–'}${p.rank ? moved(p) : ''}</span>
      <span class="nm"><strong>${esc(p.name)}${p.bot ? `<span class="bot" title="A bot">${mark('bot', 15)}<span class="vh"> (bot)</span></span>` : ''}</strong><span class="sub">${p.games} games ${form(p)}</span></span>
      <span class="ax">${tube(p)}</span>
      <span class="rt"><span class="n">${p.rating}</span><span class="d">±${p.deviation}</span></span>
      <span class="eb">${Emblem.draw(p.tier, 38, cap1(p.tier))}</span></button>
    <div class="more" id="${id}"${open ? '' : ' hidden'}>${open ? more(p) : ''}</div></li>`;
}
const more = p => `<div class="m-a"><p><b>${p.wins}</b> won, <b>${p.losses}</b> lost, <b>${p.draws}</b> drawn</p><p>${pct(p.wins, p.games)} % of ${p.games} games won</p><p>${esc(p.faction)} in ${p.share} % of ${p.games} games</p></div>
  <div class="m-t">${trail(p)}</div><div class="m-b"><p>${lastGame(p)}</p><p>Somewhere between ${p.rating - p.deviation} and ${p.rating + p.deviation}</p></div>`;
const lobe = (p, i) => `<div class="lobe l${i + 1}" data-lobe="999"><div class="lobe-in"><div class="lb-t"><p class="lb-r">${p.rank}</p><h2>${esc(p.name)}${p.bot ? `<span class="bot" title="A bot">${mark('bot', 17)}<span class="vh"> (bot)</span></span>` : ''}</h2></div>
    <div class="lb-n"><p class="lb-v">${p.rating}<small>±${p.deviation}</small></p>${Emblem.draw(p.tier, [124, 92, 78][i], cap1(p.tier))}</div>
    <p class="lb-s">${p.wins} won, ${p.losses} lost, ${p.draws} drawn. ${esc(p.faction)} in ${p.share} % of ${p.games} games.</p></div></div>`;
const axis = () => `<div class="axis" aria-hidden="true"><span></span><span></span><span class="ax">${D.bands.map((b, i) => `<span style="left:${pos(b.low)}%;width:${pos(D.bands[i + 1]?.low ?? HI) - pos(b.low)}%">${Emblem.draw(b.tier, 16)}<em>${cap1(b.tier)}</em> <b>${b.low}</b></span>`).join('')}</span><span></span><span></span></div>`;
function ladder() {
  const l = D.ladders.find(x => x.id === S.ladder), has = l.id === 'open-field', hall = D.tables.filter(t => t.kind === 'ranked' && t.name === l.name && t.state === 'running');
  return `<section class="v-ladder"><div class="switch" role="group" aria-label="Ladder">${D.ladders.map(x => `<button aria-pressed="${x.id === l.id}" data-lad="${x.id}"><b>${esc(x.name)}</b><span>${x.live ? `${esc(x.format)}, ${x.players} players` : `${esc(x.format)}, not open yet`}</span></button>`).join('')}</div>
    <h1 class="giant g-${l.name.length > 12 ? 'long' : 'short'}">${esc(l.name)}</h1>
    ${has ? `<div class="podium glass" id="podium">${D.ladder.slice(0, 3).map(lobe).join('')}</div>` : ''}
    <div class="sheet stand${has ? '' : ' empty'}">${l.live ? `<dl class="facts"><div><dt>Season</dt><dd>${l.season}</dd></div><div><dt>Players</dt><dd>${l.players}</dd></div><div><dt>In the queue</dt><dd>${l.waiting}</dd></div><div><dt>Ruleset</dt><dd><code>${esc(l.rules)}</code> <code>${esc(l.hash)}</code></dd></div></dl>` : ''}
      ${has ? `<p class="how">Everyone gets the same amount of liquid. Its middle is the rating, its width the ±. Many games hold it together in a bead; few let it run.</p>${axis()}<ol class="pls">${D.ladder.map(ladderRow).join('')}</ol>
      <h2 class="grp">Unranked <span>${D.unranked.length}</span></h2><p class="how">A ± above ${D.threshold} is a rumour, not a rating. A few more games settle it.</p><ol class="pls">${D.unranked.map(ladderRow).join('')}</ol>`
      : `${axis()}<div class="pl still"><div class="row"><span class="rk"></span><span class="nm"></span><span class="ax"><span class="tube"></span></span><span></span><span></span></div></div>
      <p class="none">${l.live ? `${l.players} players stand here, and this prototype was only given the standings of Open Field.${hall.length ? ` On right now: ${hall.map(t => `${who(t.seats[0].name)} v ${who(t.seats[1].name)}, ${esc(t.where)}, ${t.spectators} watching`).join('; ')}.` : ''}` : `Not open yet. The ladders rank single battles today; whole games follow when whole games can be ranked. Ruleset when it does: <code>${esc(l.rules)}</code>.`}</p>`}</div></section>`;
}

/* ------------------------------------------------------------------ the wiki's Griffin */
const W = { profile: 'faithful' };
const linkIds = s => esc(s).replace(/\b((?:BAT|Q)-[A-Z0-9-]*\d{2,4})\b/g, '<code>$1</code>');
function griffin() {
  const w = D.wiki, a = w.griffin, b = w.royal_griffin;
  const rows = [['Attack', a.attack, b.attack], ['Defense', a.defense, b.defense], ['Damage', a.damage.join('–'), b.damage.join('–')], ['Hit points', a.hit_points, b.hit_points], ['Speed', a.speed, b.speed], ['Growth a week', a.growth, b.growth], ['Cost', a.cost.gold + ' gold', b.cost.gold + ' gold'], ['Fight value', a.fight_value, b.fight_value], ['AI value', a.ai_value, b.ai_value]];
  const flag = { two_hex: 'two hexes wide', flying: 'flies', alive: 'alive' };
  return `<section class="v-wiki"><p class="crumbs"><a href="#griffin">Wiki</a> <span>/</span> Creatures <span>/</span> ${esc(cap1(a.faction))}, level ${a.level}</p>
    <h1 class="giant">${esc(a.name)}</h1>
    <figure class="cast" id="cast" role="img" aria-label="A griffin of coloured glass, rearing, both foreclaws out"></figure>
    <div class="lead"><p>${esc(w.griffin_text)}</p><p class="flags">${cap1(a.flags.map(f => flag[f]).join(', '))}.</p></div>
    <div class="sheet wiki">
      <section class="nums"><h2>Both stages</h2><table><caption>Numbers of the base ruleset. Where the stages agree, the number stands once.</caption><thead><tr><td></td><th scope="col">${esc(a.name)}</th><th scope="col">${esc(b.name)}</th></tr></thead>
        <tbody>${rows.map(([l, x, y]) => `<tr><th scope="row">${l}</th>${x === y ? `<td colspan="2" class="one">${x}</td>` : `<td>${x}</td><td class="up">${y}</td>`}</tr>`).join('')}</tbody></table></section>
      <section class="ret"><h2>Strikes back</h2><p>Retaliations in one round.</p>
        <div class="rv"><span>Everyone else</span><span class="rt-t"><i style="--n:0"></i></span><b>1</b></div><div class="rv"><span>${esc(a.name)}</span><span class="rt-t"><i style="--n:0"></i><i style="--n:1"></i></span><b>2</b></div><div class="rv"><span>${esc(b.name)}</span><span class="rt-t all"><i></i></span><b>no limit</b></div>
        <p class="ref">Rule <code>BAT-RET-003</code>: the ability <code>${esc(a.abilities[0].kind)}</code>, count ${a.abilities[0].count}, adds to the one everybody has; <code>${esc(b.abilities[0].kind)}</code> removes the limit.</p></section>
      <section class="rules"><h2>The rules behind it</h2>${w.rules.map((r, i) => `<details${i === 1 ? ' open' : ''}><summary><code>${esc(r.id)}</code><span>${esc(r.title)}</span><em>${esc(r.status)}, ${r.sources.length} sources${r.quirks.length ? ', quirk ' + esc(r.quirks.join(', ')) : ''}</em></summary><div class="r-in"><p>${linkIds(r.summary)}</p><ul>${r.sources.map(s => `<li><span class="kind">${esc({ wiki: 'Wiki', vcmi: 'VCMI', observation: 'Observed' }[s.kind] || s.kind)}</span><span>${s.url ? `<a href="${esc(s.url)}" rel="noreferrer">${esc(s.ref)}</a>` : esc(s.ref)}</span><span class="conf">${esc(s.confidence)} confidence</span></li>`).join('')}</ul></div></details>`).join('')}</section>
    </div>
    <div class="pair"><div class="quirk glass" id="quirk" data-r="84"><div class="quirk-in" id="quirk-in">${quirkHTML()}</div></div>
      <section class="mod"><h2>For modders</h2><p>Three strikes back and a little more to hold on with. Put this in your pack:</p><pre tabindex="0"><code>${esc(w.override)}</code></pre><button class="btn" data-copy>Copy the override</button></section></div>
    <p class="shelf">The library so far: ${list(Object.entries(D.rule_counts).map(([k, v]) => `${v} rules on ${{ rmg: 'random maps', computer: 'the computer player', kernel: 'the kernel', game: 'the game', town: 'towns', heroes: 'heroes', adventure: 'adventure', battle: 'battle' }[k]}`))}.</p></section>`;
}
function quirkHTML() {
  const q = D.wiki.quirk, on = W.profile === 'faithful' ? q.faithful : q.strict_fixed;
  return `<h2>${esc(q.title)}</h2><p class="q-id"><code>${esc(q.id)}</code> ${esc(cap1(q.stance))}</p><p>${esc(q.text)}</p>
    <div class="q-prof" role="group" aria-label="Profile"><button aria-pressed="${W.profile === 'faithful'}" data-prof="faithful">base:faithful</button><button aria-pressed="${W.profile === 'strict'}" data-prof="strict">base:strict-fixed</button></div>
    <p class="q-out" aria-live="polite"><b>${on ? 'On.' : 'Off.'}</b> ${on ? 'Griffins without a hero: no lucky strike, whatever the card says.' : 'Griffins without a hero: lucky as printed, 1 strike in 24 at luck +1.'}</p><p class="q-id"><code>${esc(q.flag)}</code></p>`;
}

/* ------------------------------------------------------------------ the kit */
function kit() {
  const sizes = [160, 64, 32, 16], set = g => `<div class="ground" data-ground="${g}"><p class="g-n">${g === 'night' ? 'Night pool' : 'Day pool'}</p>${sizes.map(s => `<div class="ems s${s}">${TIERS.map(t => `<figure>${Emblem.draw(t, s, cap1(t))}${s === 160 ? `<figcaption>${cap1(t)}</figcaption>` : ''}</figure>`).join('')}<span class="px">${s} px</span></div>`).join('')}</div>`;
  const chip = (st, k, t) => `<li><span class="chip glass" data-chip="${st}"></span><span class="ch-m">${k ? mark(k, 18) : ''}</span><span><b>${t[0]}</b> ${t[1]}</span></li>`;
  return `<section class="v-kit"><h1 class="giant">Kit</h1>
    <p class="kit-lead">One material, one lamp, one pool. By day the light falls in from the upper left; by night it stands in the water.</p>
    <section class="k-em"><h2>Five moments of one splash</h2><p>The silhouette never changes. The drop hangs, lands, raises a collar, and the collar becomes a crown: the tier can be told by its points alone, without the colour.</p><div class="grounds">${set('night')}${set('day')}</div></section>
    <div class="k-row"><div class="k-panel glass" id="k-panel" data-r="110"><div class="k-panel-in"><h2>A panel</h2><p>Clear at the rim, where it bends what lies below; milky where text stands. Text is measured against the brightest pool that can drift under it.</p><div class="q-row"><button class="btn go" data-noop>Find a match</button><button class="btn" data-noop>Join</button><button class="link" data-noop>Watch</button></div><div class="q-row"><button class="btn go" disabled>Find a match</button><button class="btn" disabled>Join</button><span class="px">no seat, no button</span></div></div></div>
      <section class="k-seat"><h2>A seat</h2><ul class="chips">${chip(0, 'free', ['Free.', 'Nothing in it.'])}${chip(1, 'player', ['Taken.', 'Who by is shown at casual tables.'])}${chip(1, 'bot', ['A bot.', 'Its mark has corners.'])}${chip(2, null, ['Yours.', 'Fills when your client arrives.'])}</ul></section></div>
    <div class="k-row flat"><section class="sheet k-vessel"><h2>The vessel</h2><p>The same amount of liquid, at ±31, ±62, ±97 and ±182.</p>${[31, 62, 97, 182].map((d, i) => `<div class="kv"><span class="ax">${tube({ rating: [1968, 1846, 1452, 1561][i], deviation: d, tier: ['platinum', 'platinum', 'silver', 'unranked'][i] })}</span></div>`).join('')}</section>
      <section class="k-type"><h2>Type</h2><p class="t1">Archivo, light and wide</p><p class="t2">Archivo, heavy and small</p><p class="t3">IBM Plex Sans carries the text, because rules need commas.</p><p class="t4">1968 ±31</p></section></div>
    <div class="k-say"><section><h2>Corners</h2><p>What floats is a capsule or a drop, because liquid pulls itself round; what lies on the floor is square, because nothing pulls at it.</p></section>
      <section><h2>What this direction is best at</h2><p>It makes uncertainty visible, and it gives the hall one material people will recognise from a thumbnail.</p></section>
      <section><h2>What it costs</h2><p>A shader that has to be maintained and rested on weak machines, and discipline: one glass body too many and the page turns into a bathroom shelf.</p></section></div></section>`;
}

/* ------------------------------------------------------------------ page */
const VIEWS = { lobby: [lobby, 'dark', 'Lobby'], ladder: [ladder, 'dark', 'Ladder'], griffin: [griffin, 'light', 'Griffin'], kit: [kit, 'dark', 'Kit'] };
let theme = 'auto', view = 'lobby', queueBody = null, castMaps = null;
const main = $('#main'), hand = $('#hand');

function paintTop() {
  $('#top').innerHTML = `<p class="here"><b>${view === 'lobby' ? esc(D.server.address) : esc(D.server.name)}</b> <span>${D.server.online} online</span></p>
    <div class="theme" role="group" aria-label="Theme">${['auto', 'dark', 'light'].map(t => `<button aria-pressed="${t === theme}" data-theme-set="${t}">${cap1(t)}</button>`).join('')}</div>`;
}
$('#foot').innerHTML = `<p>${esc(D.server.name)}, <code>${esc(D.server.address)}</code>, protocol ${D.server.protocol}. The server's key: <code>${esc(D.server.key)}</code></p><p>${esc(D.note)} All pictures are drawn for this site. It has nothing to do with the owner of the game.</p>`;

const mode = () => (theme === 'auto' ? VIEWS[view][1] : theme) === 'dark' ? 'night' : 'day';
const mix = () => view === 'ladder' ? seenTier : view;
let seenTier = 'platinum';
function applyTheme(snap) {
  root.dataset.theme = mode() === 'night' ? 'dark' : 'light';
  $('meta[name=theme-color]')?.remove(); document.head.insertAdjacentHTML('beforeend', `<meta name="theme-color" content="${mode() === 'night' ? '#061817' : '#EFE8DF'}">`);
  Glass.set(mode(), mix(), snap); paintTop(); if (Glass.ok) { Glass.title(); Glass.drawAll(); }
}
window.setTheme = t => { theme = ['auto', 'dark', 'light'].includes(t) ? t : 'auto'; applyTheme(true); };

function drops(scope = document) { for (const el of $$('[data-table]', scope)) if (!$('.gl', el)) { const b = Glass.add(el, 'table', seatPlan(D.tables.find(t => t.id === +el.dataset.table))); if (b && scope === hand) b.o.plain = true; } }
function bodies() {
  Glass.clear(); queueBody = null;
  for (const [id, kind] of [['queue', 'box'], ['podium', 'lobes'], ['quirk', 'box'], ['k-panel', 'box']]) { const el = document.getElementById(id); if (el) { const b = Glass.add(el, kind); if (id === 'queue') { queueBody = b; level(); } if (id === 'quirk' && b) b.o.over = '.wiki'; } }
  drops();
  for (const el of $$('[data-chip]')) Glass.add(el, 'table', { R: 26, rs: 15, seats: [{ a: -Math.PI / 4, state: +el.dataset.chip }] });
  const c = $('#cast'); if (c && !Glass.ok) Glass.add(c, 'cast'); else if (c) { const b = Glass.add(c, 'cast'); const show = m => { if (!m) return; b.maps = m; b.tex?.forEach(Glass.drop); b.tex = null; c.classList.add('in'); Glass.drawAll(); };
    // a coarse cast at once, the fine one in slices while the page is already up
    if (!castMaps) { castMaps = Griffin.castNow(.62); Griffin.cast(1.15).then(m => { castMaps = m; if (b.el.isConnected) show(m); }); }
    show(castMaps); }
}
function render(jump) {
  main.innerHTML = VIEWS[view][0](); document.title = `${VIEWS[view][2]}, ${D.server.name}`;
  if (jump) scrollTo(0, 0); seenTier = 'platinum';
  bodies(); applyTheme(false); Cap.active(view); if (view === 'ladder') { tierInView(); const sw = $('.switch'), on = $('[aria-pressed=true]', sw); if (sw.scrollWidth > sw.clientWidth) sw.scrollLeft = on.offsetLeft - sw.offsetLeft - (sw.clientWidth - on.offsetWidth) / 2; }
}
function route() { const h = location.hash.slice(1), v = VIEWS[h] ? h : 'lobby', first = !main.childElementCount; if (v === view && !first) return; view = v; render(!first); if (!first) main.focus({ preventScroll: true }); }

/* the pool takes the colour of the tier you are reading */
function tierInView() {
  if (view !== 'ladder') return; const y = innerHeight * .55; let t = 'platinum';
  for (const li of $$('.pl[data-tier]')) if (li.getBoundingClientRect().top < y) t = li.dataset.tier;
  if (t === 'unranked') t = 'silver'; if (t !== seenTier) { seenTier = t; Glass.set(mode(), mix()); }
}
addEventListener('scroll', tierInView, { passive: true });

/* ------------------------------------------------------------------ the queue */
let qTimer = 0;
const lad = () => D.ladders.find(x => x.id === L.ladder);
function level() { if (!queueBody) return; const s = (performance.now() - L.t0) / 1000; queueBody.level = L.q === 'waiting' ? clamp(.05 + s / lad().bot_after_s * .95, .05, 1) : L.q === 'found' ? clamp(1 - s / lad().accept_s, .02, 1) : 0; }
function setQ(q, note = '') { L.q = q; L.note = note; L.t0 = performance.now(); clearInterval(qTimer); if (q !== 'idle') qTimer = setInterval(tick, 200); const el = $('#queue-in'); if (el) { el.innerHTML = queueHTML(); $('#queue').dataset.state = q; $('.btn', el)?.focus({ preventScroll: true }); } level(); Glass.poke(); }
function tick() {
  const s = Math.floor((performance.now() - L.t0) / 1000), l = lad(), t = $('#q-t');
  if (L.q === 'waiting') { if (t) { t.textContent = `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; $('#q-s').textContent = `A bot takes the seat in ${Math.max(l.bot_after_s - s, 0)} s.`; } if (s >= l.bot_after_s) return setQ('found'); }
  if (L.q === 'found') { if (t) t.textContent = Math.max(l.accept_s - s, 0); if (s >= l.accept_s) return setQ('idle', 'Too late: the seat went back. Nobody was told.'); }
  level(); if (still.matches) Glass.poke();
}

/* tables that start by themselves */
setInterval(() => { for (const el of $$('[data-count]')) { const t = D.tables.find(x => x.state === 'starting'); if (!t) return; t.countdown_s = Math.max(0, t.countdown_s - 1); if (t.countdown_s) el.textContent = t.countdown_s; else el.parentElement.textContent = 'any moment'; } }, 1000);

/* ------------------------------------------------------------------ handing over to the client */
function openHand(html, table) {
  hand.innerHTML = `<div class="hand glass" data-r="90"><div class="hand-in">${html}</div></div>`;
  if (!hand.open) hand.showModal(); const b = Glass.add($('.hand', hand), 'box'); if (Glass.ok) b.o.tint = [.86, .82];
  if (table) drops(hand); Glass.drawAll();
}
const dropBig = t => { const p = seatPlan(t), s = 2 * (p.R + p.rs); return `<div class="drop f${t.format.length}" data-table="${t.id}" style="--s:${s}px"><span>${t.format === 'Free for all' ? '<span class="ffa">Free<br>for all</span>' : esc(t.format)}</span></div>`; };
function handJoin(id, step = 0) {
  const t = D.tables.find(x => x.id === id), free = t.seats.filter(s => !s.taken).length;
  openHand(`<div class="hand-h">${dropBig(t)}<div><h2 id="hand-t">${esc(t.name)}</h2><p>Table ${t.id}, ${esc(t.where)}</p></div></div>` + (step === 0
    ? `<p>No game runs in the browser. The button opens your client, which connects to <code>${esc(D.server.address)}</code> and sits down at table ${t.id}. This page then only watches the table fill.</p><div class="q-row"><button class="btn go" data-open="${id}" autofocus>Open in the client</button><button class="link" data-close>Not now</button></div>`
    : step === 1 ? `<p>Handed over. One seat is held for you and fills when your client arrives. Nothing opened? Then the client is not installed here, and the seat goes back.</p><div class="q-row"><button class="btn" data-close autofocus>Back to the hall</button></div>`
    : `<p>Your client is at the table. ${free ? `${free} ${free > 1 ? 'seats are' : 'seat is'} still free.` : 'Everybody is here; the rest happens over there.'}</p><div class="q-row"><button class="btn" data-close autofocus>Back to the hall</button></div>`), true);
}
const plain = (h, p) => openHand(`<h2 id="hand-t">${h}</h2><p>${p}</p><div class="q-row"><button class="btn go" data-close autofocus>Open in the client</button><button class="link" data-close>Not now</button></div>`);
const refreshTables = () => { const el = $('#tables'); if (el) { el.innerHTML = tablesHTML(); drops(el); if (Glass.ok) { Glass.poke(); Glass.drawAll(); } } };

hand.addEventListener('click', e => { if (e.target === hand || e.target.closest('[data-close]')) hand.close(); });
document.addEventListener('click', e => {
  const b = e.target.closest('button'); if (!b) return; const d = b.dataset;
  if (d.themeSet) { setTheme(d.themeSet); $(`[data-theme-set=${d.themeSet}]`).focus(); }
  else if (d.format) { L.format = d.format; $$('[data-format]').forEach(x => x.setAttribute('aria-pressed', x === b)); refreshTables(); }
  else if (d.ladder) { L.ladder = d.ladder; L.note = ''; $('#queue-in').innerHTML = queueHTML(); $(`[data-ladder="${d.ladder}"]`).focus(); }
  else if (d.q === 'start') setQ('waiting');
  else if (d.q === 'leave') setQ('idle', 'You left the queue. It did not notice.');
  else if (d.q === 'skip') setQ('found');
  else if (d.q === 'play') { setQ('idle'); plain('Your table is ready', `The client takes over from here: it connects to <code>${esc(D.server.address)}</code> with your key and starts the battle. Names, factions and tiers appear there and here at the same moment.`); }
  else if (d.join) handJoin(+d.join);
  else if (d.open) { const id = +d.open, t = D.tables.find(x => x.id === id), s = t.seats.find(x => !x.taken); s.yours = true; handJoin(id, 1); refreshTables(); setTimeout(() => { s.taken = true; delete s.yours; s.name = 'You'; if (hand.open) handJoin(id, 2); refreshTables(); }, 5000); }
  else if (d.watch) { const t = D.tables.find(x => x.id === +d.watch); plain(`Watch ${esc(t.name)}`, `The client opens at table ${t.id} and shows the game as the ${t.spectators} others see it. The browser has no board.`); }
  else if ('create' in d) plain('Create a table', 'Format, map, rules and seats are set in the client; it knows what your installation can play. The table then appears here, first in the list.');
  else if (d.lad) { S.ladder = d.lad; S.row = null; const y = scrollY; render(); scrollTo(0, Math.min(y, 40)); $(`[data-lad="${d.lad}"]`).focus({ preventScroll: true }); }
  else if (d.row) { const p = byName[d.row], m = b.nextElementSibling, open = S.row === d.row;
    $$('.row[aria-expanded=true]').forEach(r => { r.setAttribute('aria-expanded', 'false'); r.nextElementSibling.hidden = true; });
    S.row = open ? null : d.row; if (!open) { b.setAttribute('aria-expanded', 'true'); m.innerHTML = more(p); m.hidden = false; } Glass.poke(); }
  else if (d.prof) { W.profile = d.prof; $('#quirk-in').innerHTML = quirkHTML(); $(`[data-prof=${d.prof}]`).focus(); }
  else if ('copy' in d) { const ok = () => { b.textContent = 'Copied'; setTimeout(() => { b.textContent = 'Copy the override'; }, 1600); }; navigator.clipboard?.writeText(D.wiki.override).then(ok, () => { b.textContent = 'Select it by hand, please'; }); }
});
document.addEventListener('change', e => { if (e.target.id === 'only') { L.open = e.target.checked; refreshTables(); } });
document.addEventListener('keydown', e => { const r = e.target.closest?.('[role=radio]'); if (r && /^Arrow/.test(e.key)) { e.preventDefault(); const all = $$('[role=radio]'), i = all.indexOf(r) + (/Down|Right/.test(e.key) ? 1 : -1); all[(i + all.length) % all.length].click(); } });
addEventListener('hashchange', route);
let rs = 0; addEventListener('resize', () => { clearTimeout(rs); rs = setTimeout(() => { Cap.measure(); if (Glass.ok) { Glass.title(); Glass.drawAll(); } }, 80); });
narrow.addEventListener('change', refreshTables);
for (const m of [still, solid]) m.addEventListener('change', () => { Cap.measure(); if (Glass.ok) Glass.drawAll(); });

$('#defs').innerHTML = Emblem.defs();
view = VIEWS[location.hash.slice(1)] ? location.hash.slice(1) : 'lobby';
render(); Cap.measure(); if (Glass.ok) Glass.start();
Promise.all([document.fonts.load('250 100px Archivo'), document.fonts.load('700 14px Archivo'), document.fonts.load('400 14px "IBM Plex Sans"')]).then(() => document.fonts.ready).then(() => { Cap.measure(); if (Glass.ok) { Glass.title(); Glass.drawAll(); } });
