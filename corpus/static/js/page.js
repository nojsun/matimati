// On every page: the light/dark button and the language switch, which keeps
// the search of the address.
document.addEventListener("click", (ev) => {
  if (ev.target.closest("[data-theme-toggle]")) window.MatiTheme?.toggleTheme();
  const lang = ev.target.closest("[data-lang]");
  if (lang) lang.search = location.search;
});
