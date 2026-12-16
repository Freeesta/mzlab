"""Measure ready target windows with the same worker used for a single manual window."""
# covers: mzlab/web/integra-batch-measure.js, mzlab/web/rust-bridge-info.js
from pathlib import Path
from tempfile import TemporaryDirectory

from lib import BROWSER, Run, free_port, sync_playwright

CHECK = r"""async () => {
    const {measureBatch} = await import('./static/integra-batch-measure.js');
    const row = (id, y) => {
        const fileId = id.length === 1 ? id.repeat(64) : id;
        return {sample:{sha256:fileId}, revision:1, manual:false, excluded:false, conflict:false,
            preview:{fileId, channel:'mrm', transition:'one', polarity:'positive', unit:'counts',
                revision:1, status:'ready', a:0, b:6, origin:'shifted'},
            rt:new Float64Array(y.map((_,i) => 6*i/(y.length-1))), y, q1:180.1, q3:90};
    };
    const a = row('b',[0,0,50,100,50,0,0]), b = row('c',[0,0,200,0,0]);
    const src = {source:{sha256:'a'.repeat(64)}, revision:2, baseline:'zero', targets:[a,b]};
    const controller = new AbortController();
    const result = await measureBatch(() => src, controller.signal);
    const [x,z] = result.rows;
    if (+x.display.area !== 12000 || +z.display.area !== 18000 || !Object.isFrozen(x.display))
        throw Error(JSON.stringify(result));
    for (const [i,r] of src.targets.entries()) {
        const files = JSON.stringify([{name:'one.mzML', transitions:[{q1:180.1,q3:90,rt:[...r.rt],y:r.y}]}]);
        const windows = JSON.stringify([{file:0,tr:0,a:0,b:6,baseline:'zero'}]);
        const reply = await fetch('api/mantraces', {method:'POST',headers:{'content-type':'application/json'},
            body:JSON.stringify({files,windows,sums:false})});
        const cells = (await reply.text()).split('\n')[1].split(',');
        if (result.rows[i].display.snr !== (cells[9] || null)) throw Error('S/N mismatch');
    }
    async function reject(get, signal = controller.signal) {
        try { await measureBatch(get, signal); }
        catch (e) { if (signal.aborted && e.name !== 'AbortError') throw e; return; }
        throw Error('Unsafe batch accepted');
    }
    for (const patch of [{manual:true},{excluded:true},{conflict:true},{revision:2},
                         {y:[0,1,NaN,2,0]},{rt:[0,1,2,2,6]},{sample:{...b.sample,gone:true}},
                         {preview:{...b.preview,unit:'cps'}}])
        await reject(() => ({...src,targets:[a,{...b,...patch}]}));
    await reject(() => ({...src,targets:[a,a]}));
    for (const change of [{revision:3},{targets:[b]},{targets:[a,{...b,manual:true}]},
                          {targets:[a,{...b,sample:{...b.sample}}]}]) {
        let first = true;
        await reject(() => { if (!first) return {...src,...change}; first=false; return src; });
    }

    async function largeSeries() {
        const targets = Array.from({length:128}, (_,i) => {
            const n = 1024 + (i % 3) * 256;
            const y = Float64Array.from({length:n+1}, (_,j) => (i+1) * (1-Math.abs(2*j/n-1)));
            return row(i.toString(16).padStart(64,'0'), y);
        });
        const read = () => ({...src, targets});
        const stop = new AbortController();
        const original = window.fetch;
        let calls = 0, pending = 0, peak = 0;
        window.fetch = async (path, options) => {
            if (path !== 'api/mantraces') return original(path, options);
            peak = Math.max(peak, ++pending);
            try {
                const reply = await original(path, options);
                if (++calls === 64) stop.abort();
                return reply;
            } finally { pending--; }
        };
        try {
            await measureBatch(read, stop.signal);
            throw Error('Partial result after cancellation');
        } catch (error) {
            if (error.name !== 'AbortError') throw error;
        } finally { window.fetch = original; }
        if (calls !== 64 || peak !== 1 || pending) throw Error(JSON.stringify({calls,peak,pending}));

        const signal = new AbortController().signal;
        const batch = await measureBatch(read, signal);
        if (batch.rows.length !== targets.length) throw Error('Missing measurements');
        for (const [i,r] of batch.rows.entries()) {
            // Triangle, six minutes wide, integrated in seconds.
            if (r.target.fileId !== targets[i].sample.sha256 || +r.display.area !== 180*(i+1))
                throw Error('Unexpected measurement at ' + i);
        }
        for (const i of [0,63,64,127]) {
            const one = await measureBatch(() => ({...src, targets:[targets[i]]}), signal);
            if (JSON.stringify(one.rows[0]) !== JSON.stringify(batch.rows[i])) throw Error('Single mismatch');
        }
        // Result retention must scale with descriptors, not sampled points.
        const bytes = targets.reduce((n,t) => n+t.y.byteLength+t.rt.byteLength, 0);
        const retained = new TextEncoder().encode(JSON.stringify(batch)).length;
        if (retained >= bytes/10) throw Error('Unexpected result size: ' + retained);
        return {bytes, retained};
    }
    const pending = reject(() => src);
    controller.abort();
    await pending;
    if (a.manual || b.manual || a.y[3] !== 100 || b.y[2] !== 200) throw Error('Unexpected edit');
    return largeSeries();
}"""


with TemporaryDirectory() as tmp:
    server = Run(port=free_port(), wd=str(Path(tmp) / "wd"))
    try:
        with sync_playwright() as pw:
            page = server.page(pw, service_workers="block")
            session = page.context.new_cdp_session(page) if BROWSER == "chromium" else None
            before = session.send("Runtime.getHeapUsage") if session else None
            sizes = page.evaluate(CHECK)
            if session and before:
                after = session.send("Runtime.getHeapUsage")
                print("Renderer JS heap before and after (bytes)", before["usedSize"], after["usedSize"])
            print("OK 128 targets, mid-series abort, input and serialized result sizes", sizes)
            print("OK target area and S/N, protected windows, stale selection and atomic cancellation")
    finally:
        server.close()
