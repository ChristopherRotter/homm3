/* The foundation shown on one page. */
H.screen('kit', {
  title: () => 'The kit', theme: 'dark', light: { at: [.8, .3], dim: .9 },
  html() {
    const T = H.TIERS, set = z => T.map(t => H.emblem(t, z)).join('');
    const ground = th => `<div class="k-ground" data-theme="${th}"><div class="k-big">${T.map(t => `<figure>${H.emblem(t, 132, true)}<figcaption>${H.cap(t)}</figcaption></figure>`).join('')}</div>
      <div class="k-small">${[64, 32, 16].map(z => `<p>${set(z)}<span class="num fine">${z} px</span></p>`).join('')}</div></div>`;
    const seats = [[{ taken: 1, name: 'Pell', team: 0 }, 'Attacker or team 1: lit by the warm lamp'], [{ taken: 1, name: 'Orchard', team: 1 }, 'Defender or team 2: by the cold one'], [{ taken: 1, name: 'ckpt-41', bot: 1, team: 2 }, 'A bot. No team: where both meet'], [{ taken: 1, team: 0 }, 'Ranked, before the start'], [{}, 'Free'], [{ you: 1 }, 'Yours'], [{ taken: 1, name: 'Tarn', team: 1, paused: 1 }, 'Paused']];
    const light = [['Attacker', '--warm'], ['Defender', '--cold'], ['Both', '--both'], ['Act here', '--accent'], ['Taken', '--lit2'], ['You', '--you']];
    return `<header class="page top"><h1>The kit</h1><p class="lead k-lead">Two lamps, one floor, one glass. Whatever is not lit by the first, standing on the second or made of the third has no business here.</p></header>
    <section class="page k-sec"><h2>Emblems</h2><p class="dim">One hexagon. Every tier climbs a step; the steps not reached stay engraved. Platinum climbs all three and has something standing on top. At 16 px it is a different, simpler drawing.</p>${ground('dark')}${ground('light')}</section>
    <section class="page k-sec"><h2>Seats</h2><ul class="k-seats">${seats.map(([s, t]) => `<li>${H.seat(s, 104)}<span class="fine">${t}</span></li>`).join('')}</ul></section>
    <section class="page k-two"><div class="glass soft pad" data-bend="96" data-bezel="36"><h2>Glass that floats</h2><p>Smoked where text stands, clear at the rim, where it bends the beam behind it. The rim takes the colour of the lamp it faces: warm on the left, cold on the right.</p>
        <div class="acts"><button class="btn go">Find a match</button><button class="btn">Join</button><button class="btn full">Create a table</button><button class="btn" disabled>Not open yet</button><button class="lnk">A link</button></div>
        <div class="acts"><div class="seg" role="group" aria-label="Example"><button aria-pressed="true">Hall</button><button aria-pressed="false">List</button></div><button class="sw" role="switch" aria-checked="true"><i></i>Only what I can join</button></div></div>
      <div class="quiet pad"><h2>Glass that lies</h2><p>For anything longer than two sentences or wider than two columns. Nearly opaque, square, one lit edge.</p>
        <table class="k-table"><tr><td>${H.name('Quillon')}</td><td>${H.rating(1838, 48)}</td><td>${H.emblem(H.tierOf(1838), 16)}</td><td>${H.form(['W', 'D', 'W', 'W', 'W'])}</td></tr><tr><td>${H.name('ckpt-7')}</td><td>${H.rating(1358, 33)}</td><td>${H.emblem(H.tierOf(1358), 16)}</td><td>${H.form(['W', 'L', 'L', 'W', 'W'])}</td></tr></table></div></section>
    <section class="page k-sec"><h2>Corners</h2><div class="k-corners"><div class="glass cut">announces</div><div class="quiet">holds data</div><div class="glass pill">you press it</div><svg viewBox="-50 -50 100 100" width="150" height="150" role="img" aria-label="can be occupied"><polygon points="${H.hexPts(0, 0, 48)}" fill="var(--free)" stroke="var(--free-line)" stroke-width="1.5"/><text text-anchor="middle" y="-2" fill="currentColor" font-size="11">can be</text><text text-anchor="middle" y="11" fill="currentColor" font-size="11">occupied</text></svg></div></section>
    <section class="page k-two k-end"><div><h2>Light</h2><ul class="k-light">${light.map(([n, v]) => `<li><svg viewBox="-50 -50 100 100" width="64" height="64" aria-hidden="true"><polygon points="${H.hexPts(0, 0, 46)}" fill="var(${v})"/></svg><span class="fine">${n}</span></li>`).join('')}</ul></div>
      <div><h2>Type</h2><p class="disp k-type">Archivo, wide, for what announces</p><p class="tight k-type2">Archivo, narrow, where it has to fit on a plate</p><p>IBM Plex Sans for everything that is read rather than seen.</p><p class="num k-type3">1838 ±48, 0:12, base:faithful</p></div></section>${H.foot()}`;
  },
  ready(main) { main.addEventListener('click', e => { const s = e.target.closest('.sw'); if (s) s.setAttribute('aria-checked', s.getAttribute('aria-checked') !== 'true'); }, { once: false }); },
});
