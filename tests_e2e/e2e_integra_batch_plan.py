"""A measured preview requires explicit confirmation of its exact targets."""
# covers: mzlab/web/integra-batch-plan.js, mzlab/web/integra-batch-measure.js
from pathlib import Path
from tempfile import TemporaryDirectory

from lib import Run, free_port, sync_playwright

CHECK = r"""async () => {
    const {prepareBatchPlan} = await import('./static/integra-batch-plan.js');
    const make = letter => {
        const fileId = letter.repeat(64);
        return {sample:{sha256:fileId}, revision:1, manual:false, excluded:false, conflict:false,
            preview:{fileId, channel:'mrm', transition:'one', polarity:'positive', unit:'counts',
                revision:1, status:'ready', a:0.00013, b:5.99997, origin:'shifted'},
            rt:[0,1,2,3,4,5,6], y:[0,0,50,100,50,0,0], q1:180.1, q3:90};
    };
    const a = make('a'), b = make('b');
    const initial = {source:{sha256:'c'.repeat(64)}, revision:7, baseline:'zero', targets:[a,b]};
    const before = JSON.stringify(initial);
    const ids = initial.targets.map(row => row.sample.sha256);
    const consent = {approved:true,fileIds:ids};
    function reject(fn) {
        try { fn(); } catch { return; }
        throw Error('Unsafe confirmation accepted');
    }
    let live = initial;
    const controller = new AbortController();
    const prepare = () => prepareBatchPlan(() => live, controller.signal);
    const plan = await prepare();
    for (const choice of [undefined, {...consent,approved:1}, {...consent,approved:false},
                          [ids[0]], [ids[0],ids[0]], [ids[0],initial.source.sha256], [ids[0],,]])
        reject(() => plan.stage(Array.isArray(choice) ? {approved:true,fileIds:choice} : choice));
    live = {...initial,targets:[b,a]};
    const staged = plan.stage(consent);
    if (!Object.isFrozen(staged) || !Object.isFrozen(staged.windows) || staged.windows.length !== 2 ||
        staged.sourceId !== initial.source.sha256 || staged.revision !== 7 || staged.baseline !== 'zero')
        throw Error('Missing immutable batch metadata');
    staged.windows.forEach((w,i) => {
        if (!Object.isFrozen(w) || w.fileId !== ids[i] || w.revision !== 1 || w.a !== a.preview.a || w.b !== a.preview.b ||
            ['display','area','height','snr','apex','rt','y'].some(k => k in w))
            throw Error('Staged preview values or rounded bounds');
    });
    reject(() => plan.stage(consent));
    for (const change of [{targets:[a]}, {targets:[a,a]}, {source:{...initial.source}},
                           {baseline:'edges'}, {revision:8}, ...[
        {manual:true}, {excluded:true}, {conflict:true}, {revision:2}, {sample:{...b.sample}},
        {y:b.y.slice()}, {q3:80}, {preview:{...b.preview,b:5.99996}}, {preview:{...b.preview,status:'missing'}}
    ].map(patch => ({targets:[a,{...b,...patch}]}))]) {
        live = initial;
        const pending = await prepare();
        live = {...initial,...change};
        reject(() => pending.stage(consent));
    }
    live = initial;
    const cancelled = await prepare();
    controller.abort();
    reject(() => cancelled.stage(consent));
    if (JSON.stringify(initial) !== before) throw Error('Preview changed live records');
}"""


with TemporaryDirectory() as tmp:
    server = Run(port=free_port(), wd=str(Path(tmp) / "wd"))
    try:
        with sync_playwright() as pw:
            page = server.page(pw, service_workers="block")
            page.evaluate(CHECK)
            print("OK explicit batch confirmation, exact bounds, stale targets, protections and cancellation")
    finally:
        server.close()
