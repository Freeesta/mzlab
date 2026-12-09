# Draw export in the e2e files: one helper for the «Export…» dialog (format, options, Save).

def export_click(pg, fmt, nobg=None, name=None, ion=None):
    """Draw: the «Export…» button opens the dialog; picks the format (and the options given), then clicks Save. nobg: True/False to tick/untick Transparent."""
    pg.click("#ex-open"); pg.select_option("#ex-fmt", fmt)
    if nobg is not None and pg.is_visible("#ex-nobg"): pg.set_checked("#ex-nobg", nobg)
    if ion is not None: pg.select_option("#ex-ion", ion)
    if name is not None: pg.fill("#ex-name", name); pg.dispatch_event("#ex-name", "change")
    pg.click("#ex-save")
