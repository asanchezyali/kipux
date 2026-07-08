// Small progressive-enhancement helpers for modals.
// Single-select pickers: elements share [data-pick="<group>"]; clicking one
// marks it [data-selected] and clears its siblings (scoped to the open modal).
document.addEventListener("click", function (e) {
  // Project switcher popover: toggle on the button, close on any outside click.
  const toggle = e.target.closest("[data-switcher-toggle]");
  if (toggle) {
    const pop = toggle.parentElement.querySelector(".switcher-pop");
    if (pop) pop.toggleAttribute("hidden");
    return;
  }
  if (!e.target.closest(".switcher-pop")) {
    document
      .querySelectorAll(".switcher-pop:not([hidden])")
      .forEach((p) => p.setAttribute("hidden", ""));
  }

  const pick = e.target.closest("[data-pick]");
  if (!pick) return;

  const group = pick.getAttribute("data-pick");
  const scope = pick.closest("[data-modal]") || document;
  scope
    .querySelectorAll('[data-pick="' + group + '"]')
    .forEach((el) => el.removeAttribute("data-selected"));
  pick.setAttribute("data-selected", "");

  const val = pick.getAttribute("data-val");

  // Quick-add: reflect the chosen category into the hidden form field.
  if (group === "qa-cat") {
    const inp = scope.querySelector("#qa-cat-input");
    if (inp) inp.value = val;
  }

  // New-project live preview
  if (group === "np-icon") {
    const p = scope.querySelector("#np-preview");
    if (p) p.textContent = val;
  }
  if (group === "np-color") {
    const p = scope.querySelector("#np-preview");
    if (p) {
      p.style.background =
        "color-mix(in oklab, " + val + " 22%, var(--surface-2))";
      p.style.borderColor =
        "color-mix(in oklab, " + val + " 36%, transparent)";
    }
  }
});
