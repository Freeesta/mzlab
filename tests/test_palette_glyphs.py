"""The palette uses the matching menu glyph, not the QA panel glyph."""
import json
import subprocess
from pathlib import Path


def test_palette_uses_the_action_drawings():
    web = Path(__file__).resolve().parents[1] / "mzlab" / "web"
    script = r"""
    const icons = require('./azioni-icone.js');
    const source = require('fs').readFileSync('barra.js', 'utf8');
    const ids = {gradient:'chrom.grad', pressure:'chrom.press', marker:'chrom.etpk',
                 nocont:'spec.noCont', openms2:'spec.ms2', report:'spec.exportMgf'};
    const result = Object.entries(ids).map(([id, action]) => {
      const line = source.split('\n').find(s => s.includes('{ id: "' + id + '",') && s.includes('ic:'));
      const expr = line.split('ic: ')[1].split(', ')[0];
      const svg = new Function('AZIONI_ICONE', 'return (' + expr + ')()')(icons);
      if (!svg || svg !== icons.svg(icons.POR_ID[action])) throw Error(id);
      return svg;
    });
    console.log(JSON.stringify(result));
    """
    rows = json.loads(subprocess.check_output(["node", "-e", script], cwd=web, text=True))
    assert len(set(rows)) == 6
