"""Wait for the session in the notebook (the copy a reload resumes from) and, when it does not arrive, say why."""

# short on purpose (a step message is cut at 300 characters): the size of each stored field, then what the page holds
WHY = ("Promise.race([fetch('api/notebook').then(r => r.json()).then(n => Object.keys(n).map(k => k + ':' + JSON.stringify(n[k]).length).join(' ')).catch(x => 'GET failed: ' + x), "
       "new Promise(k => setTimeout(() => k('GET pending after 5 s'), 5000))])"
       ".then(get => ({get, nb: JSON.stringify(NB.session || null).length, same: JSON.stringify(NB) === nbLast, read: nbEverLoaded, reset: !!window.QQ_RESETTING, files: E.files.length, gone: E.files.filter(f => f.gone).length}))")


def saved(pg, timeout=60000):
    """Save the view now and wait until the notebook (which a reload resumes from) holds the session: it is written in the background."""
    pg.evaluate("uiSave(true)")
    try: pg.wait_for_function("fetch('api/notebook').then(r => r.json()).then(n => (n.session || []).length >= 1)", timeout=timeout)
    except Exception as e:      # the save was dropped (notebook not read yet, reset, no file) or the storage does not answer: the message tells which
        raise AssertionError(f"no session in the notebook: {pg.evaluate(WHY)}") from e
