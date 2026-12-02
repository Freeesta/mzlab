"""The one way the e2e tests open the XIC dialog (re-exported by lib.py): its single entry is the XIC button of the panel bar."""
XIC_BTN = '#pbar [data-a="xic"]'   # the one visible control of the XIC dialog: the XIC button of the panel bar (the hint of the bar when no chart is open)
OPEN_XIC_JS = "AZIONI.run('data.xic', { view: 'data', p: null })"   # the same entry as a JavaScript string, for opener lists


def open_xic(pg):
    """Open the XIC dialog through its single entry: the panel-bar button when the bar shows it, else the same registry action (a spectrum selected, the phone sheet)."""
    if pg.locator(XIC_BTN).first.is_visible(): pg.click(XIC_BTN)
    else: pg.evaluate(OPEN_XIC_JS)
