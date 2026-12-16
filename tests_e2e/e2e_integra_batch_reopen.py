"""Rebind saved SIM/MRM targets with real worker identities, never old file slots."""
# covers: mzlab/web/integra-batch-restore.js, mzlab/web/explore.js
from pathlib import Path
from tempfile import TemporaryDirectory

from lib import Run, free_port, sync_playwright

CHECK = r"""async () => {
    const {restoreBatchRecords} = await import('./static/integra-batch-restore.js');
    const fileId = 'b'.repeat(64), sourceId = 'a'.repeat(64);
    const file = {file:'example.mzML',sha256:fileId,polarity:'positive'};
    const ion = {id:7,q1:120.003,q3:90,ce:20,intensity_unit:'counts',rt:[0,1,2],y:[0,1,0]};
    const other = {...ion,id:4,q1:121};
    const batch = {version:1,sourceId,fileId,revision:2,origin:'shifted',q1:ion.q1,q3:ion.q3,
        channel:'MRM',transition:'["120.003>90",20,null]',polarity:'+',unit:'counts'};
    const saved = {k:0,key:'m|0|4',a:0.12345678,b:1.9,bm:'edges',batch};
    const plain = {k:0,key:'m|0|4',a:0,b:1};
    const read = (files, list=[ion], it=saved) =>
        restoreBatchRecords([plain,it],files,async () => list);
    const files = [{...file,sha256:'c'.repeat(64)},file];
    const good = await read(files,[other,ion]), active = good.get(saved);
    if (good.size !== 1 || active?.key !== 'm|1|7' || active.k !== 1 ||
        active.a !== saved.a || saved.k !== 0 || plain.key !== 'm|0|4')
        throw Error('Target did not follow its exact acquisition');
    const sim = {...saved,batch:{...batch,q3:null,channel:'SIM',transition:'["120.003",20,null]'}};
    if ((await read([file],[{...ion,q3:null}],sim)).get(sim)?.key !== 'm|0|7')
        throw Error('SIM target lost without source file');
    const reject = async (...args) => {
        if ((await read(...args)).size) throw Error('Reopened unavailable target: ' + JSON.stringify(args));
    };
    for (const f of [{sha256:''},{sha256:sourceId},{polarity:'negative'},{gone:true},{excluded:true}])
        await reject([{...file,...f}]);
    await reject([file,{...file,sha256:fileId.toUpperCase()}]);
    for (const list of [[],[other],[ion,{...ion,id:8}],[ion,{...other,id:7}]]) await reject([file],list);
    for (const t of [{ce:21},{id:null},{q1:120.00301},{intensity_unit:'cps'},{rt:[]},{y:[0,NaN,1]}])
        await reject([file],[{...ion,...t}]);
    for (const b of [{version:2},{sourceId:''},{q1:120},{unit:'cps'},{transition:''}])
        await reject([file],[ion],{...saved,batch:{...batch,...b}});
    await reject([file],[ion],{...saved,a:2});
    const replaced = [file];
    if ((await restoreBatchRecords([saved],replaced,async () => {
        replaced[0] = {...file}; return [ion];
    })).size) throw Error('Reused a stale file slot');
    const second = {...saved,batch:{...batch,fileId:files[0].sha256}};
    const partial = await restoreBatchRecords([saved,second],files,async k => {
        if (k === 0) throw Error('Unavailable sample');
        return [ion];
    });
    if (partial.size !== 1 || !partial.has(saved)) throw Error('Lost available sample');
}"""


with TemporaryDirectory() as tmp:
    server = Run(port=free_port(), wd=str(Path(tmp) / "wd"))
    try:
        with sync_playwright() as pw:
            page = server.page(pw, service_workers="block")
            page.evaluate(CHECK)
            print("OK exact SIM/MRM recovery, reordered files, stale or unavailable samples and legacy records")
    finally:
        server.close()
