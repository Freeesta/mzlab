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
        const ion = {id:7,q1:121,q3:80,ce:10,dwell:3,unit:'counts'};
        const row = hash => ({sample:{sha256:hash.repeat(64),polarity:'positive'},
            transitions:[ion], tr:0, revision:0, manual:false, excluded:false, conflict:false});
        const src = row('a'), dst = row('b');
        const other = {...ion,id:4,q3:99};
        dst.transitions = [other,{...ion,id:8}];
        dst.tr = 1;
        const reply = [{file:1,tr:1,a:3,b:4,origin:'shifted',area:42}];
        const finish = prepareLiveBatch([src,dst]);
        const check = (status, result) => {
            if (result.length !== 1 || result[0].status !== status || 'area' in result[0] ||
                (status === 'ready' ? result[0].a !== 3 : 'a' in result[0]))
                throw Error(status + ': ' + JSON.stringify(result));
        };
        check('ready', finish(reply, [{...dst,tr:0,transitions:[ion,other]},src]));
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
        for (const patch of [{q1:121.001},{q3:null},{dwell:4},{ce:11},{unit:'mAU'}])
            check('incompatible', run(src,{...dst,transitions:[other,{...ion,...patch}]}));
        for (const patch of [{unit:''},{unit:undefined},{q1:null},{q3:undefined},{ce:NaN},{polarity:'-'}])
            check('invalid', run(src,{...dst,transitions:[other,{...ion,...patch}]}));
        check('invalid', run(src,{...dst,transitions:[ion,{...ion,id:9}]}));
        check('invalid', run(src,{...dst,sample:{...dst.sample,polarity:'mixed'}}));
        check('invalid', run(src,{...dst,sample:{...dst.sample,sha256:''}}));
        const sim = {...ion,q3:null};
        check('ready', run({...src,transitions:[sim]}, {...dst,transitions:[other,sim]}));
        const abort = new AbortController();
        const late = prepareLiveBatch([src,dst],abort.signal);
        abort.abort();
        try { late(reply,[src,dst]); throw Error('Accepted cancelled batch'); }
        catch (err) { if (err.name !== 'AbortError') throw err; }
    }""")
    print("OK live SIM/MRM identity, stale responses, protection and cancellation")


with TemporaryDirectory() as tmp:
    server = Run(port=free_port(), wd=str(Path(tmp) / "wd"))
    try:
        with sync_playwright() as pw:
            check_live(server.page(pw))
    finally:
        server.close()
