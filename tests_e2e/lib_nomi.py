"""WCAG 2.5.3 Label in Name checked by hand, for the e2e that also run axe (e2e_a11y_dati, e2e_flow_meta_grid): one copy of the rule."""
# WCAG 2.5.3 Label in Name, checked by hand as well as by axe: axe-core 4.14 (axe-playwright-python 0.1.9, 2026-11-23) turned
# label-content-name-mismatch on, and it is only as good as the axe version. Same rule as axe: text in (parentheses) is ignored, then the
# visible words must appear in the accessible name as whole words, in order. Covers a control whose aria-label replaces its text.
LABEL_IN_NAME = """(sel) => { const words = s => { let t = (s || '').normalize('NFKD').toLowerCase(), u; while ((u = t.replace(/\\([^()]*\\)/g, '')) !== t) t = u; return t.match(/[\\p{L}\\p{N}]+/gu) || []; }, bad = [];
  for (const e of (document.querySelector(sel) || document).querySelectorAll('button[aria-label], [role=button][aria-label], a[href][aria-label], [role=tab][aria-label], summary[aria-label]')) {
    if (!e.checkVisibility()) continue;
    const vis = words([...e.childNodes].map(function f(n) { return n.nodeType === 3 ? n.textContent : n.nodeType === 1 && n.checkVisibility() ? [...n.childNodes].map(f).join('') : ''; }).join(' ')), nm = words(e.getAttribute('aria-label'));
    if (vis.length && !nm.some((_, i) => vis.every((w, j) => nm[i + j] === w))) bad.push((e.id ? '#' + e.id : e.tagName.toLowerCase() + '.' + [...e.classList].join('.')) + ' name="' + e.getAttribute('aria-label') + '" text="' + e.innerText.trim() + '"'); }
  return bad; }"""
