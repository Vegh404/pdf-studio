// Dijalankan sebelum render agar tema tidak berkedip. File terpisah supaya CSP bisa ketat.
(function () {
  // Sama dengan COLOR_THEMES di src/lib/theme.ts, kecuali warna bawaan.
  var colors = {
    ocean: '#1789cf',
    peach: '#e87878',
    mint: '#16a085',
    sunset: '#e68a2e',
    midnight: '#5468b8',
  };
  var saved = null;
  var color = null;
  try {
    saved = localStorage.getItem('pdf-studio-theme');
    color = localStorage.getItem('pdf-studio-color');
  } catch (e) {
    // Penyimpanan bisa diblokir browser.
  }
  var dark = saved ? saved === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches;
  document.documentElement.classList.toggle('dark', dark);
  if (color && Object.prototype.hasOwnProperty.call(colors, color)) {
    document.documentElement.dataset.color = color;
    var bar = document.querySelector('meta[name="theme-color"]');
    if (bar) bar.setAttribute('content', colors[color]);
  }
})();
