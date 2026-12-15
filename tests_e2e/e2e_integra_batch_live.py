"""Check live acquisition identity on both sides of a delayed preview."""
# covers: mzlab/web/integra-batch-live.js, mzlab/web/integra-batch.js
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


with TemporaryDirectory() as tmp:
    server = Run(port=free_port(), wd=str(Path(tmp) / "wd"))
    try:
        with sync_playwright() as pw:
            page = server.page(pw, service_workers="block")
            check_worker(page)
            check_live(page)
    finally:
        server.close()
