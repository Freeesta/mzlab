"""Check live acquisition identity on both sides of a delayed preview."""
# covers: mzlab/web/integra-batch-live.js, mzlab/web/integra-batch.js, mzlab/web/integra-batch-entry.js, mzlab/web/integra-batch-measure.js
from pathlib import Path
from tempfile import TemporaryDirectory

from lib import ROOT, Run, free_port, sync_playwright


def check_live(page):
    page.route("http://localhost/", lambda r: r.fulfill(body="<html></html>", content_type="text/html"))
    for name in ["integra-batch-live.js", "integra-batch.js"]:
        page.route("http://localhost/" + name, lambda r: r.fulfill(
            path=str(ROOT / "mzlab/web" / r.request.url.split("/")[-1]), content_type="text/javascript"))
    page.goto("http://localhost/")
    page.evaluate("""async () => {
        const {prepareLiveBatch} = await import('/integra-batch-live.js');
        const identity = {channel:'MRM',transition:'engine-key',unit:'counts',polarity:'+'};
        const row = hash => ({sample:{sha256:hash.repeat(64)}, identity, tr:0,
            revision:0, manual:false, excluded:false, conflict:false});
        const src = row('a'), dst = {...row('b'),tr:1};
        const reply = [{file:1,tr:1,a:3,b:4,origin:'shifted',area:42}];
        const finish = prepareLiveBatch([src,dst]);
        const check = (status, result) => {
            if (result.length !== 1 || result[0].status !== status || 'area' in result[0] ||
                (status === 'ready' ? result[0].a !== 3 : 'a' in result[0]))
                throw Error(status + ': ' + JSON.stringify(result));
        };
        check('ready', finish(reply, [{...dst,tr:0},src]));
        check('missing', finish([{...reply[0],tr:0}], [src,dst]));
        check('conflict', finish(reply, [src,{...dst,sample:{...dst.sample}}]));
        check('conflict', finish(reply, [{...src,sample:{...src.sample}},dst]));
        check('stale', finish(reply, [dst]));
        check('ambiguous', finish(reply, [src,dst,dst]));
        check('missing', finish(reply, [src,{...dst,sample:{...dst.sample,gone:true}}]));
        for (const flag of ['excluded','manual','conflict'])
            check(flag, finish(reply, [src,{...dst,[flag]:true}]));
        check('stale', finish(reply, [src,{...dst,revision:1}]));
        const run = (s,t) => prepareLiveBatch([s,t])(reply,[s,t]);
        check('invalid', run(src,{...dst,identity:null}));
        check('invalid', run({...src,identity:null},dst));
        check('invalid', run(src,{...dst,sample:{sha256:''}}));
        check('conflict', run(src,{...dst,manual:undefined}));
        check('missing', finish(reply,[src,{...dst,identity:{...identity,transition:'changed'}}]));
        check('incompatible', finish(reply,[src,{...dst,identity:{...identity,unit:'changed'}}]));
        const sim = {...identity,channel:'SIM'};
        check('ready', run({...src,identity:sim}, {...dst,identity:sim}));
        const abort = new AbortController();
        const late = prepareLiveBatch([src,dst],abort.signal);
        abort.abort();
        try { late(reply,[src,dst]); throw Error('Accepted cancelled batch'); }
        catch (err) { if (err.name !== 'AbortError') throw err; }
    }""")
    print("OK live SIM/MRM identity, stale responses, protection and cancellation")


def check_worker(page):
    page.route("**/static/integra-batch*.js", lambda r: r.fulfill(
        path=str(ROOT / "mzlab/web" / r.request.url.split("/")[-1]), content_type="text/javascript"))
    page.evaluate("""async () => {
        const {previewLiveBatch} = await import('./static/integra-batch-live.js');
        const ion = {id:0, q1:121, q3:null, intensity_unit:'counts',
            get rt(){throw Error('Read times')}, get y(){throw Error('Read signal')}};
        const row = hash => ({sample:{sha256:hash.repeat(64),polarity:'positive'},
            transitions:[ion], tr:0, revision:0, manual:false, excluded:false, conflict:false});
        const a = row('a'), b = row('b'), c = row('c');
        const reply = [{file:1,tr:0,a:3,b:4,origin:'applied',area:99}];
        const check = async (expected, src=a, dst=b, now=[src,dst]) => {
            let live = [src,dst];
            const result = await previewLiveBatch(() => live, async () => {live=now; return reply});
            if (result.length !== 1 || result[0].status !== expected || 'area' in result[0])
                throw Error(expected + ': ' + JSON.stringify(result));
        };
        await check('ready',a,b,[b,a]);
        const mrm = {id:0, q1:121, q3:80, intensity_unit:'counts'};
        const s = {...a,transitions:[mrm]}, d = {...b,transitions:[mrm]};
        await check('ready',s,d);
        await check('incompatible',a,d);
        await check('invalid',a,{...b,transitions:[ion,ion]});
        await check('invalid',a,{...b,transitions:[{q1:121,q3:NaN,intensity_unit:'counts'}]});
        await check('missing',a,b,[a,c]);
        await check('missing',a,b,[a,{...b,sample:{...b.sample}}]);
        await check('missing',a,b,[a,{...b,transitions:[ion,ion]}]);
        const replacement = row('d');
        const changed = await previewLiveBatch(() => [a,replacement], async () => {
            replacement.sample.sha256 = 'f'.repeat(64);
            return reply;
        });
        if (changed[0].status !== 'missing') throw Error('Rebound changed file');
        await check('manual',a,b,[a,{...b,manual:true}]);
        await check('stale',a,b,[{...a,revision:1},b]);
        const abort = new AbortController();
        try {
            await previewLiveBatch(() => [a,b], async () => {abort.abort(); return reply}, abort.signal);
            throw Error('Accepted a cancelled lookup');
        } catch (err) { if (err.name !== 'AbortError') throw err; }
    }""")
    print("OK SIM and MRM worker preview, duplicate siblings, protected targets and cancellation")


def install_dialog_routes(page):
    # check_live has installed the two identity modules on this isolated origin.
    for name in ["integra-batch-entry.js", "integra-batch-plan.js", "integra-batch-measure.js"]:
        page.route("http://localhost/" + name, lambda r: r.fulfill(
            path=str(ROOT / "mzlab/web" / r.request.url.split("/")[-1]), content_type="text/javascript"))


def check_dialog(page, checks):
    page.evaluate("""async () => {
        window.I18N = {t: k => k};
        const {openBatch} = await import('/integra-batch-entry.js');
        const source = {key:'m|0|7', a:0, b:6, area:12345};
        const p = {ints:[source], _a:{sr:[{k:0},{k:1},{k:2}]}};
        const files = ['a','b','c'].map(ch => ({label:ch,sha256:ch.repeat(64),polarity:'positive'}));
        files[2].excluded = true;
        window.E = {files, panels:[p]};
        const ion = {id:7,q1:180.1,q3:90,intensity_unit:'counts',rt:[0,1,2,3,4,5,6]};
        const lists = files.map((_,i) => [{...ion,y:[0,0,50,100*i,50,0,0]}]);
        window.getMrm = k => lists[k];
        const marker = JSON.stringify(E);
        const identity = t => t.intensity_unit ? {
            channel:t.q3 === null ? 'SIM' : 'MRM', unit:t.intensity_unit, polarity:t.polarity || '+',
            transition:JSON.stringify([t.q3 === null ? String(t.q1) : t.q1 + '>' + t.q3,null,null])
        } : null;
        let requests = 0, change = () => {};
        window.fetch = async (url,init) => {
            if (url.startsWith('api/manfollow')) return Response.json([1,2].map(file =>
                ({file,tr:0,a:0,b:6,origin:'applied',area:999})));
            const body = JSON.parse(init.body);
            if (body.batch_identity) return Response.json(JSON.parse(body.files).map((f,file) => ({file,tr:0,identity:identity(f.transitions[0])})));
            requests++;
            if (JSON.parse(body.files)[0].transitions[0].y[3] !== 100) throw Error('Wrong trace');
            await change(init.signal);
            return new Response(['area,height,apex_rt_min,snr,file,baseline,origin,start_min,end_min',
                '12000,100,3,1.7,target.mzML,zero,manual,0,6'].join('\\n'));
        };
        const open = (baseline='zero') => openBatch({p,it:source,k:0,tr:0}, JSON.stringify, () => ({baseline}), 'MRM');
        const dialog = () => document.getElementById('batch-preview');
        const close = async () => {
            const d = dialog();
            await new Promise(resolve => { d.addEventListener('close',resolve,{once:true}); d.close(); });
        };
    """ + checks + "}")


def check_results(page):
    check_dialog(page, """
        await open();
        const rows = [...dialog().querySelectorAll('tbody tr')].map(r => [...r.cells].map(c => c.textContent));
        if (requests !== 1 || rows[0][5] !== '12000' || rows[0][6] !== '1.7' ||
            rows[1][5] !== '–' || rows[1][7] !== 'canali.batch.excluded') throw Error(JSON.stringify(rows));
        await close();
        await open('line');
        if (requests !== 1 || !dialog().textContent.includes('canali.batch.bounds')) throw Error('Custom line');
        await close();
        change = () => { files[0].excluded = true; };
        await open();
        if (requests !== 2 || dialog().querySelector('table')) throw Error('Stale results');
        delete files[0].excluded;
        await close();
        let aborted = false;
        change = async signal => { await close(); aborted = signal.aborted; };
        await open();
        if (!aborted || dialog() || marker !== JSON.stringify(E)) throw Error(JSON.stringify({aborted,requests,open:dialog()?.open,changed:marker !== JSON.stringify(E)}));
    """)
    print("OK target measurements, custom line, exclusion, stale source and cancellation")


def check_transition_labels(page):
    check_dialog(page, """
        const rows = () => [...dialog().querySelectorAll('tbody tr')].map(r => [...r.cells].map(c => c.textContent));
        delete files[2].excluded;
        Object.assign(lists[2][0], {q1:180.10001, q3:90.00002, polarity:'-'});
        await open();
        const mrm = rows();
        if (mrm[0][1] !== 'MRM + 180.1 > 90' || mrm[1][1] !== 'MRM - 180.10001 > 90.00002' ||
            mrm[1][7] !== 'canali.batch.incompatible' || mrm[1][5] !== '–' || requests !== 1)
            throw Error('Wrong target transition: ' + JSON.stringify(mrm));
        await close();
        for (const list of lists) list[0].q3 = null;
        delete lists[2][0].intensity_unit;
        await open();
        const sim = rows();
        if (sim[0][1] !== 'SIM + 180.1' || sim[1][1] !== '–' ||
            sim[1][7] !== 'canali.batch.unknown' || requests !== 2)
            throw Error('Wrong SIM or unverified identity: ' + JSON.stringify(sim));
        await close();
    """)
    print("OK exact target masses and polarity for MRM, SIM and missing identity")


def check_hidden_duplicates(page):
    check_dialog(page, """
        // A hidden file is absent from the follow request, but present on notebook reopen.
        const apply = () => dialog().querySelector('[data-batch-apply]');
        for (const hash of [files[0].sha256, files[1].sha256.toUpperCase()]) {
            files.push({sha256:hash, vis:false});
            await open();
            if (apply() || !dialog().textContent.includes('canali.batch.ambiguous'))
                throw Error('A hidden duplicate allowed a batch measurement');
            await close();
            files.pop();
        }
        // Both targets are now eligible. Duplicating only the second after preview
        // must not write the first, allocate an ID or touch the undo stack.
        delete files[2].excluded;
        lists[2][0].y[3] = 100;
        p._a.sr.forEach(s => s.key = 'm|' + s.k + '|7');
        let undo = 0;
        E.seq = 20;
        window.pushIh = () => undo++;
        window.draw = window.uiSave = () => {};
        await open();
        files.push({sha256:files[2].sha256.toUpperCase(), vis:false});
        apply().click();
        if (p.ints.length !== 1 || undo || E.seq !== 20 || !dialog().textContent.includes('canali.batch.stale'))
            throw Error('Late hidden duplicate did not cancel the entire batch');
        await close();
        files.pop();
        await open();
        files.push({sha256:'f'.repeat(64), vis:false});
        apply().click();
        if (p.ints.length !== 3 || undo !== 1 || E.seq !== 22 || dialog()?.open)
            throw Error('Unrelated hidden file blocked the batch');
    """)
    print("OK hidden source and target duplicates, late duplicate and unrelated file")


with TemporaryDirectory() as tmp:
    server = Run(port=free_port(), wd=str(Path(tmp) / "wd"))
    try:
        with sync_playwright() as pw:
            page = server.page(pw, service_workers="block")
            check_worker(page)
            check_live(page)
            install_dialog_routes(page)
            check_results(page)
            check_transition_labels(page)
            check_hidden_duplicates(page)
    finally:
        server.close()
