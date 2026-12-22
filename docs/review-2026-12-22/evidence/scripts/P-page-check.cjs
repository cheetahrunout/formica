const { chromium } = require('playwright');
(async()=>{
  const b=await chromium.launch(); const p=await b.newPage({viewport:{width:1280,height:800}});
  const errs=[]; p.on('pageerror',e=>errs.push(String(e))); p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
  await p.goto('file://'+require('path').resolve(__dirname,'../../../../controls/formica.html')); await p.waitForTimeout(1500);
  const q=async()=>p.evaluate(()=>{const s=document.querySelector('.stage'),c=document.getElementById('cv'),cs=getComputedStyle(s);
    return {overflowX:cs.overflowX,overflowY:cs.overflowY,client:s.clientHeight,scroll:s.scrollHeight,cv:[c.clientWidth,c.clientHeight],
      day:document.getElementById('s-day').textContent, temp:document.getElementById('v-temp').textContent, model:ambient.toFixed(1), workers:antCount, title:document.title, lang:document.documentElement.lang, doctype:!!document.doctype, compat:document.compatMode}});
  console.log('start',await q());
  // try wheel scroll
  const box=await p.locator('.stage').boundingBox(); await p.mouse.move(box.x+200,box.y+200); await p.mouse.wheel(0,600); await p.waitForTimeout(400);
  console.log('scrollTop after wheel',await p.evaluate(()=>[document.querySelector('.stage').scrollTop, window.scrollY]));
  await p.click('#b-insane'); await p.waitForTimeout(12000); console.log('later',await q());
  await p.click('#b-season'); await p.waitForTimeout(500); console.log('after Enter diapause',await q(), await p.textContent('#b-season'));
  await p.evaluate(()=>window.scrollTo(0,0)); await p.screenshot({path:process.env.SHOT||'nest.png'});
  await p.setViewportSize({width:390,height:800}); await p.waitForTimeout(400); console.log('mobile',await q()); 
  console.log('errors',errs); await b.close();
})();
