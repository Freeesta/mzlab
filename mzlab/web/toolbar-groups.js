// @ts-strict
// @ts-check
// Collapse icon-only commands using one snapshot of their actual widths.
// The existing command registry keeps ownership of visibility, dispatch and shortcuts.

/** @param {HTMLElement} bar @param {Map<string,string>} dropped */
function collapse(bar, dropped) {
  const gap = parseFloat(getComputedStyle(bar).columnGap) || 0;
  const widths = new Map();
  for (const el of bar.children) {
    if (!(el instanceof HTMLElement) || el.hidden) continue;
    const style = getComputedStyle(el);
    const id = el.dataset.cmd || (el.hasAttribute("data-hrgrp") ? "hrSep" : "endSep");
    widths.set(id, el.getBoundingClientRect().width + parseFloat(style.marginLeft) + parseFloat(style.marginRight) + gap);
  }
  // Each candidate is a set of keys. Only the final set is written to the DOM.
  const shown = new Set(widths.keys());
  shown.delete("more");
  shown.delete("chemistry");
  const available = bar.clientWidth + gap;
  const fits = () => [...shown].reduce((sum, id) => sum + widths.get(id), 0) <= available;
  const move = (/** @type {string} */ id, /** @type {string} */ group) => {
    if (!shown.delete(id)) return;
    dropped.set(id, group);
    shown.add(group);
  };
  if (!fits()) move("lists", "libraries");
  const chemistry = ["calc", "addloss", "ptable"];
  if (!fits()) chemistry.forEach(id => move(id, "chemistry"));
  for (const id of ["qaqc", "form", "scan", "chemistry", "idn"]) {
    if (fits()) break;
    if (id === "chemistry" && !shown.has("more")) continue;
    if (id === "chemistry" && shown.delete(id)) {
      for (const cmd of chemistry) if (dropped.has(cmd)) dropped.set(cmd, "more");
      shown.add("more");
    } else move(id, "more");
    if (!["scan", "form", "idn"].some(key => shown.has(key))) shown.delete("hrSep");
  }
  return !fits(); // omit the last decorative separator at the minimum width
}

BARRA.setGrouping(collapse);

// Keep the real Add buttons (including their undo paths and disabled reasons).
// Their order changes with the active files. Read it again when opening the menu.
function installAddStrip() {
  const group = document.getElementById("g-add");
  if (!group || !window.BARRA) return;
  const buttons = Array.from(group.querySelectorAll("button"));
  const labels = buttons.map(button => {
    const command = BARRA.byId(button.id.slice(3));
    const label = document.createElement("span");
    function decorate() {
      if (button.contains(label)) return;
      label.textContent = button.textContent;
      const name = label.textContent?.replace(/^\+\s*/, "") || BARRA.name(command);
      button.setAttribute("aria-label", name);
      if (!button.title || button.title === button.dataset.addName) button.title = name;
      button.dataset.addName = name;
      button.innerHTML = command.ic();
      button.append(label);
    }
    decorate();
    // SIM and MRM share one command. SIMUI changes its text when files change.
    if (button.id === "np-mrm") new MutationObserver(decorate).observe(button, { childList: true });
    return label;
  });
  const add = document.createElement("button");
  add.id = "np-add-panel";
  add.type = "button";
  add.textContent = "+";
  add.title = I18N.t("cmd.add.tip");
  add.setAttribute("aria-label", I18N.t("cmd.add.lab"));
  add.setAttribute("aria-haspopup", "menu");
  add.setAttribute("aria-expanded", "false");
  add.hidden = true;
  group.prepend(add);
  group.classList.add("adaptive");
  add.onclick = () => {
    if (add.getAttribute("aria-expanded") === "true") return BARRA.closeMenu(true);
    const rows = Array.from(group.querySelectorAll("button")).filter(b => b !== add).map(button => {
      const id = button.id.slice(3), command = BARRA.byId(id);
      return { id, label: button.dataset.addName, ic: command.ic(), title: button.title,
        dis: button.dataset.why || (button.disabled ? button.title : ""), fn: () => button.click() };
    });
    BARRA.openMenu(add, rows);
  };
  function fitAdd() {
    if (!group?.offsetWidth) return;
    const style = getComputedStyle(group);
    const target = parseFloat(style.getPropertyValue("--target"));
    const gap = parseFloat(style.columnGap) || 0;
    const room = group.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    const spare = room - target * buttons.length - gap * (buttons.length - 1);
    const deck = spare < 0;
    const focus = document.activeElement;
    if (add.hidden === deck) {
      const restore = !deck && add.getAttribute("aria-expanded") === "true";
      if (restore) BARRA.closeMenu(false);
      group.classList.toggle("deck", deck);
      add.hidden = !deck;
      if (deck && buttons.some(b => b === focus)) add.focus();
      if (!deck && (focus === add || restore)) buttons.find(b => !b.disabled)?.focus();
    }
    if (deck) return;
    // Hidden labels stay measurable. Measure all of them before changing any class.
    const extra = labels.map(label => Math.max(0, Math.ceil(label.getBoundingClientRect().width) + 32 - target));
    let left = spare;
    buttons.forEach((button, i) => {
      const full = left >= extra[i];
      if (full) left -= extra[i];
      button.classList.toggle("brief", !full);
    });
  }
  FRAME.ro(group, fitAdd);
  for (const label of labels) FRAME.ro(label, fitAdd);
  fitAdd();
}
installAddStrip();
