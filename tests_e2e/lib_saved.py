"""Wait for the session in the notebook (the copy a reload resumes from) and, when it does not arrive, say why."""

WHY = ("Promise.race([fetch('api/notebook').then(r => r.text()).then(t => 'stored ' + t.length + ' B: ' + t.slice(0, 80)).catch(x => 'GET failed: ' + x), "
       "new Promise(k => setTimeout(() => k('GET pending after 5 s'), 5000))])"
       ".then(get => ({get, read: nbEverLoaded, last: nbLast.length, resetting: !!window.QQ_RESETTING, files: E.files.length, nav: performance.getEntriesByType('navigation').map(n => n.type).join()}))")


def saved(pg, timeout=60000):
    """Save the view now and wait until the notebook (which a reload resumes from) holds the session: it is written in the background."""
    pg.evaluate("uiSave(true)")
    try: pg.wait_for_function("fetch('api/notebook').then(r => r.json()).then(n => (n.session || []).length >= 1)", timeout=timeout)
    except Exception as e:      # the save was dropped (notebook not read yet, reset, no file) or the storage does not answer: the message tells which
        raise AssertionError(f"the session did not reach the notebook: {pg.evaluate(WHY)}") from e
