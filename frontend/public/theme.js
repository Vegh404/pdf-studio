// Dijalankan sebelum render agar tema gelap tidak berkedip. File terpisah supaya CSP bisa ketat.
(function () {
  var saved = null;
  try {
    saved = localStorage.getItem('pdf-studio-theme');
  } catch (e) {
    saved = null;
  }
  var dark = saved ? saved === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches;
  document.documentElement.classList.toggle('dark', dark);
})();
