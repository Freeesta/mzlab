// @ts-check
// Ketcher in the colours of the site: its active tool takes the page tint (--tint) and accent (--accent) instead of Ketcher's own teal.
// The frame is a separate document, so the two values are copied onto its root now and again whenever the page theme changes.

/** @param {Document} d the document of the Ketcher frame */
export function mountTint(d) {
  const st = d.createElement("style");
  st.textContent = '.active,[class*="ActionButton-module_selected"]{background-color:var(--k-tint,#ecedf0)!important;color:var(--k-acc,#4a4f5a)!important}' +
    '.active svg,[class*="ActionButton-module_selected"] svg{color:var(--k-acc,#4a4f5a)!important}';
  d.head.appendChild(st);
  const copy = () => {
    const cs = getComputedStyle(document.documentElement), r = d.documentElement.style;
    r.setProperty("--k-tint", cs.getPropertyValue("--tint").trim()); r.setProperty("--k-acc", cs.getPropertyValue("--accent").trim());
  };
  copy();
  new MutationObserver(copy).observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme", "data-a11y-bg", "data-pal"] });
}
