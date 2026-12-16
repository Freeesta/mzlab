"""Shared e2e helper: click one of the Add controls (#np-chrom, #np-spec, #np-map, #np-mrm) when they may be folded into the + menu."""


def click_add(pg, direct, cmd):
    """Click `direct` (e.g. "#np-map") when its label is shown, else open the + menu and pick `cmd` (e.g. "map").
    It waits for either to be visible first: the + trigger appears only after the bar measured itself, so a bare is_visible check could see neither."""
    shown = "(s => { const e = document.querySelector(s); return !!e && !e.hidden && e.getClientRects().length > 0 && getComputedStyle(e).visibility !== 'hidden'; })"
    pg.wait_for_function(f"() => {shown}('{direct}') || {shown}('#np-add-panel')")
    if pg.evaluate(f"() => {shown}('{direct}')"):
        pg.click(direct)
    else:
        pg.click("#np-add-panel")
        pg.click(f"#stmenu [data-cmd={cmd}]")
