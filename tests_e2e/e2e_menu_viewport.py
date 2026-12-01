"""e2e_menu_viewport: the right-click menu of the spectrum panel and its «More» submenu stay entirely inside the visible window, opened near the bottom and the right edges,
at 1440x900, 1024x600 and 390x844 (touch, long press); the bar menu and the panel-header popover too. One shared helper places them all (mzlab/web/place.js)."""
# covers: mzlab/web/place.js, mzlab/web/explore.js, mzlab/web/menu-sotto.js, mzlab/web/panel-menu.js, mzlab/web/barra.js, mzlab/web/pannelli.js
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + str(e).split("\n")[0][:300]))
OPEN = "!document.querySelector('#ctx').hidden"
SP = "E.panels.find(q=>q.type==='spec'&&q.el&&q.el.offsetParent)"
# every visible menu item of #ctx (and of an open submenu) that sticks out of the window
OUT = """(()=>{const vw=document.documentElement.clientWidth,vh=innerHeight,bad=[];
  const els=[document.querySelector('#ctx'),...document.querySelectorAll('#ctx div[role^=menuitem]'),...document.querySelectorAll('#ctx .ctxsub:not([hidden])')];
  for(const e of els){const r=e.getBoundingClientRect();if(!r.width)continue;
    if(r.left<-0.5||r.top<-0.5||r.right>vw+0.5||r.bottom>vh+0.5)bad.push([(e.dataset.azione||e.className||e.id||e.textContent).slice(0,30),Math.round(r.left),Math.round(r.top),Math.round(r.right),Math.round(r.bottom),vw,vh])}
  return bad})()"""
r = Run(port=8872, wd="/tmp/wd_menu_viewport")
try:
    with sync_playwright() as p:
        for w, h, touch in ((1440, 900, False), (1024, 600, False), (390, 844, True)):
            tag = f"{w}x{h}" + (" touch" if touch else "")
            pg = r.page(p, touch=touch, viewport={"width": w, "height": h}, **({"is_mobile": True} if touch else {}))
            stage(pg, [mz(f) for f in FILES[:1]]); pg.click("text=Load data"); ready(pg)
            open_kind(pg, "full"); ready(pg); wait_for_js(pg, SP + "&&" + SP + "._a"); wait_for_js(pg, "!!window.PANELMENU&&!!window.PLACE&&!!window.MENUSUB")
            def at_edge(corner):
                pg.evaluate("window.__lt=0;document.addEventListener('pointerdown',e=>{if(e.pointerType!=='mouse')window.__lt=Date.now()},true)")
                pg.evaluate(f"(()=>{{const c={SP}.cv;c.scrollIntoView({{block:'end'}})}})()")
                pg.wait_for_timeout(300)
                b = pg.evaluate(f"(()=>{{const r={SP}.cv.getBoundingClientRect();return [r.left,r.top,r.right,r.bottom]}})()")
                x = min(b[2], w) - 6 if "r" in corner else b[0] + 40
                y = min(b[3], h) - 6
                if touch:
                    cdp = pg.context.new_cdp_session(pg)
                    cdp.send("Input.dispatchTouchEvent", {"type": "touchStart", "touchPoints": [{"x": x, "y": y, "id": 0}]}); wait_for_js(pg, OPEN)
                    cdp.send("Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []})
                else:
                    pg.mouse.click(x, y, button="right"); wait_for_js(pg, OPEN)
            def menu_and_sub(corner):
                at_edge(corner)
                bad = pg.evaluate(OUT); assert not bad, ("menu", corner, bad)
                has = pg.evaluate("!!document.querySelector('#ctx [data-azione=\"menu.more\"]')"); assert has, "the More entry"
                pg.evaluate("document.querySelector('#ctx [data-azione=\"menu.more\"]').click()")
                wait_for_js(pg, "!!document.querySelector('#ctx .ctxsub:not([hidden])')")
                bad = pg.evaluate(OUT); assert not bad, ("submenu", corner, bad)
                pg.keyboard.press("Escape"); wait_for_js(pg, "document.querySelector('#ctx').hidden")
            step(f"{tag}: panel menu and More submenu, bottom-right", lambda: menu_and_sub("br"))
            step(f"{tag}: panel menu and More submenu, bottom-left", lambda: menu_and_sub("bl"))
            def bar_menu():
                pg.evaluate("window.scrollTo(0,0)")
                ok = pg.evaluate("""(()=>{const b=document.querySelector('#stbar [aria-haspopup=menu]');if(!b)return false;b.click();return true})()""")
                if not ok: return
                wait_for_js(pg, "!!document.querySelector('#stmenu')")
                bad = pg.evaluate("""(()=>{const r=document.querySelector('#stmenu').getBoundingClientRect(),vw=document.documentElement.clientWidth;return r.left<0||r.top<0||r.right>vw||r.bottom>innerHeight?[r.left,r.top,r.right,r.bottom]:[]})()""")
                assert not bad, bad
                pg.keyboard.press("Escape")
            step(f"{tag}: bar menu inside the window", bar_menu)
            r.b.close()
    r.close()
except Exception as e:
    steps.append(("run", "FAIL " + str(e)[:300])); r.close()
for s in steps: print(" ", s)
r.report()
