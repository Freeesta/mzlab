// @ts-strict
// @ts-check
// Only ?telefono=1 uses the legacy card and skips the engine. On an actual
// phone the workspace stays mounted across rotations, including unsaved edits.
(function () {
  const q = new URLSearchParams(location.search).get("telefono");
  let force = q === "0" || q === "1" ? q : null;
  try {
    if (force !== null) sessionStorage.setItem(NOMI.KEY("phone"), force);
    else force = sessionStorage.getItem(NOMI.KEY("phone"));
  } catch (_) { /* the URL still works when storage is blocked */ }
  const ua = navigator.userAgent || "";
  const coarse = !!(/** @type {any} */ (window).matchMedia && matchMedia("(pointer:coarse)").matches);
  const auto = /iPhone|iPod|Android.+Mobile|Windows Phone|Mobile.+Firefox|Opera Mini/i.test(ua) || (coarse && Math.min(screen.width, screen.height) < 500);
  window.MZLAB_PHONE = force === "1";
  if (window.MZLAB_PHONE) document.documentElement.classList.add("phone");
  if (!auto || force !== null) return;

  document.documentElement.classList.add("phone-device");
  document.addEventListener("DOMContentLoaded", () => {
    const notice = document.createElement("dialog");
    notice.id = "rotate-phone";
    notice.setAttribute("aria-modal", "true");
    notice.setAttribute("aria-labelledby", "rotate-title");
    notice.setAttribute("aria-describedby", "rotate-tip");
    notice.innerHTML = `<div><svg viewBox="0 0 48 48" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <rect x="8" y="15" width="32" height="18" rx="4" transform="rotate(-45 24 24)"/>
      <path d="M5 20A15 15 0 0 1 20 5m-5-3 5 3-4 5M43 28a15 15 0 0 1-15 15m5 3-5-3 4-5"/>
    </svg><h1 id="rotate-title" data-i18n="phone.rotate"></h1><p id="rotate-tip" data-i18n="phone.rotate.tip"></p></div>`;
    document.body.append(notice);
    I18N.apply(notice);
    // A native modal makes the rest of the document inert without rewriting
    // focusability or closing a dialog the user was editing before rotating.
    notice.addEventListener("cancel", e => e.preventDefault());
    // Native inert blocks clicks and focus, but document-level shortcuts can
    // still receive key events from a modal. Keep browser shortcuts available.
    notice.addEventListener("keydown", e => e.stopPropagation());
    const portrait = matchMedia("(orientation: portrait)");
    const sync = () => {
      const v = window.visualViewport;
      const upright = portrait.matches && (!v || v.height >= v.width);
      if (upright && !notice.open) notice.showModal();
      if (!upright && notice.open) notice.close();
    };
    portrait.addEventListener("change", sync);
    window.visualViewport?.addEventListener("resize", sync);
    sync();
  }, { once: true });
})();
