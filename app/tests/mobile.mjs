import puppeteer from "puppeteer-core";
import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {once} from "node:events";
const server = spawn("python3", ["../mobile/test_companion.py"], {stdio:["ignore","pipe","inherit"]});
let browser;
try {
  const url = String((await once(server.stdout,"data"))[0]).trim();
  browser = await puppeteer.launch({executablePath: process.env.CHROME || "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",args:["--no-sandbox"]});
  const p = await browser.newPage();
  await p.setViewport({width:390,height:844});
  await p.goto(url);
  await p.waitForFunction(() => document.querySelector("#host").textContent === "mock.local");
  assert.equal(new URL(p.url()).hash,"");
  assert.equal(await p.evaluate(() => document.cookie),"");
  assert.equal(await p.evaluate(async token => (await fetch("/pair",{method:"POST",body:token})).status,new URL(url).hash.slice(1)),403);
  await p.evaluate(async () => {await navigator.serviceWorker.ready});
  for (const theme of ["light","dark"]) {
    await p.emulateMediaFeatures([{name:"prefers-color-scheme",value:theme}]);
    await p.screenshot({path:"../docs/screenshots/phone-"+theme+".png"});
  }
  await p.click("#revoke");
  await p.waitForFunction(() => ["Revoked","已撤销"].includes(document.querySelector("#state").textContent));
  assert.equal(await p.evaluate(async () => (await fetch("/status")).status),403);
  await p.reload();
  await p.setOfflineMode(true);
  await p.reload();
  await p.waitForFunction(() => ["Offline","离线"].includes(document.querySelector("#state").textContent));
  assert.equal(await p.$eval("#host", e => e.textContent),"—");
  await p.screenshot({path:"../docs/screenshots/phone-offline.png"});
} finally {
  server.kill();
  await browser?.close();
}
