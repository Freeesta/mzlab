// Download page: finds the visitor's system and marks its card (CSS reads html[data-os]). Reads only the browser's own platform text; sends nothing.
(() => {
  const plat = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || "";
  const agent = navigator.userAgent || "";
  let os = "";
  if (/iPhone|iPad|iPod|Android|CrOS/i.test(agent) || (/Mac/i.test(plat) && navigator.maxTouchPoints > 1)) os = "browser";
  else if (/Win/i.test(plat + agent)) os = "win";
  else if (/Mac/i.test(plat)) os = "mac";
  else if (/Linux|X11/i.test(plat + agent)) os = "linux";
  if (!os) return;
  document.documentElement.dataset.os = os;
  const line = document.querySelector("[data-os-line]");
  if (!line) return;
  const name = { win: "Windows", mac: "a Mac", linux: "Linux", browser: "a phone, a tablet or a Chromebook" }[os];
  const hint = os === "browser" ? "There is no app for it. Open mzLab in your browser." : "Its card is the first one below.";
  line.querySelector("[data-os-name]").textContent = name;
  line.querySelector("[data-os-hint]").textContent = hint;
  line.hidden = false;
})();
