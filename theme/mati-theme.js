/* Mati Mati · palette of the day and light/dark theme, shared by every project.
   Load it in <head> as a plain, blocking script (no defer, no module), so it
   runs before the page paints.
   It sets on <html>:
     data-serie  one of the manual's eight colour series, the same for everyone
                 on a given date (?paleta=milpa previews one)
     data-theme  "light" by default, "dark" once the person chooses it; the
                 choice is shared by every project on the site
   and exposes window.MatiTheme for the project's own theme button. */
(function () {
  // The manual's eight series (§04 C), in the order the days take them.
  // src/main.rs keeps the same list to check articles and projects.
  var SERIES = ["mati", "mar", "milpa", "jacaranda", "fiesta", "anil", "barro", "noche"];
  var KEY = "mati-tema";
  // Older per-project keys, read once so nobody loses their choice.
  var OLD_KEYS = ["theme", "chinamitl-theme", "buul.theme"];
  var BG = { light: "#FFF9F5", dark: "#2B1D1A" };
  var root = document.documentElement;

  // Days since 1970 in the person's own calendar, so the palette changes at
  // their local midnight.
  function serieFor(date) {
    var n = date || new Date();
    var day = Math.floor(Date.UTC(n.getFullYear(), n.getMonth(), n.getDate()) / 864e5);
    return SERIES[day % SERIES.length];
  }

  function stored() {
    try {
      var t = localStorage.getItem(KEY);
      if (t === "dark" || t === "light") return t;
      for (var i = 0; i < OLD_KEYS.length; i++) {
        if (localStorage.getItem(OLD_KEYS[i]) === "dark") return "dark";
      }
    } catch (e) {}
    return "light";
  }

  function showTheme(theme) {
    root.setAttribute("data-theme", theme);
    var meta = document.querySelector('meta[name="theme-color"]');
    if (meta) meta.setAttribute("content", BG[theme]);
  }

  var query = null;
  try { query = new URLSearchParams(location.search).get("paleta"); } catch (e) {}
  var serie = SERIES.indexOf(query) >= 0 ? query : serieFor();
  root.setAttribute("data-serie", serie);
  showTheme(stored());

  window.MatiTheme = {
    series: SERIES.slice(),
    serie: serie,
    serieFor: serieFor,
    get theme() { return root.getAttribute("data-theme"); },
    // Sets and remembers "light" or "dark"; tells the page with a
    // "mati-theme" event on window (detail: the theme).
    setTheme: function (theme) {
      theme = theme === "dark" ? "dark" : "light";
      showTheme(theme);
      try { localStorage.setItem(KEY, theme); } catch (e) {}
      try { window.dispatchEvent(new CustomEvent("mati-theme", { detail: theme })); } catch (e) {}
      return theme;
    },
    toggleTheme: function () {
      return this.setTheme(this.theme === "dark" ? "light" : "dark");
    }
  };
  // The theme-color meta tag may come after this script.
  document.addEventListener("DOMContentLoaded", function () { showTheme(root.getAttribute("data-theme")); });
})();
