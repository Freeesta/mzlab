// @ts-check
// Ketcher in the colours of the site: its active and hovered tools take the page tint (--tint) and accent (--accent) instead of Ketcher's own teal.
// The frame is a separate document, so the two values are copied onto its root now and again whenever the page theme changes.

/** @param {Document} d the document of the Ketcher frame */
export function mountTint(d) {
  const st = d.createElement("style");
  st.textContent = '.active,[class*="ActionButton-module_selected"]{background-color:var(--k-tint,#d6ecef)!important;color:var(--k-acc,#1f5f6d)!important}' +
    '.active svg,[class*="ActionButton-module_selected"] svg{color:var(--k-acc,#1f5f6d)!important}' +
    // hover and press: the same grey-slate as the page (Ketcher's own hover is teal #188794 on the icon and on the selected button)
    '[class*="ActionButton-module_button"]:hover{color:var(--k-acc,#1f5f6d)!important;background-color:var(--k-tint,#d6ecef)!important}' +
    '[class*="ActionButton-module_selected"]:hover,[class*="ActionButton-module_button"]:active:hover{color:var(--k-acc,#1f5f6d)!important;background-color:var(--k-tint,#d6ecef)!important}' +
    '[class*="ToggleButtonGroup-module_button"]:hover,[class*="TextButton-module_isActive"]:hover,[class*="SpecialSymbolsButton-module_activeTextButton"]:hover{color:var(--k-acc,#1f5f6d)!important;background-color:var(--k-tint,#d6ecef)!important}' +
    // the teal tokens of Ketcher (icon hover, active menu, links, tab hover, primary button) become the accent
    ':root,.Ketcher-polymer-editor-root{--color-icon-hover:var(--k-acc,#1f5f6d)!important;--color-icon-activeMenu:var(--k-acc,#1f5f6d)!important;--color-text-secondary:var(--k-acc,#1f5f6d)!important;' +
    '--color-link-hover:var(--k-acc,#1f5f6d)!important;--color-link-active:var(--k-acc,#1f5f6d)!important;--color-tab-hover:var(--k-acc,#1f5f6d)!important;' +
    '--color-button-primary-hover:var(--k-acc,#1f5f6d)!important;--color-button-primary-active:var(--k-acc,#1f5f6d)!important;--color-button-group-active:var(--k-acc,#1f5f6d)!important}';
  d.head.appendChild(st);
  const copy = () => {
    const cs = getComputedStyle(document.documentElement), r = d.documentElement.style;
    r.setProperty("--k-tint", cs.getPropertyValue("--tint").trim()); r.setProperty("--k-acc", cs.getPropertyValue("--accent").trim());
  };
  copy();
  new MutationObserver(copy).observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme", "data-a11y-bg", "data-pal"] });
}
