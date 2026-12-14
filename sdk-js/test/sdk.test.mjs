// SDK 的测试 —— 不发真请求,拿一个假的 fetch 顶上。

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { NamePrice, NamePriceError } from '../dist/index.js';

const sample = {
  ok: true,
  query: 'zoom.us',
  label: 'zoom.us',
  mode: 'single',
  valuation: {
    ok: true,
    domain: 'zoom.us',
    name: 'zoom',
    tld: 'us',
    tldLabel: '.us',
    score: 74.4,
    quality: 74.4,
    usability: 0,
    price: { low: 11.17, mid: 12.08, high: 12.99, renewLow: 11.17, renewHigh: 22.99 },
    estimate: { low: 90500, mid: 165000, high: 315000 },
    presenceTier: 3,
    dimensions: [],
  },
  trademark: { level: 'high', reason: '存在完全同名的在册商标「ZOOM」', score: 0 },
  namespace: { available: false, items: [{ key: 'npm', label: 'npm', taken: true, weight: 1, url: '' }] },
  registration: { registered: true, registrar: 'NameCheap, Inc.', created: '', expires: '', registry: '' },
  advice: { level: 'avoid', title: '建议避开这个名字', summary: '…', reasons: ['「ZOOM」是别人在册的商标。'] },
};

function fakeFetch(body, status = 200) {
  const calls = [];
  const fn = async (url, init) => {
    calls.push({ url: String(url), init });
    return new Response(JSON.stringify(body), {
      status,
      headers: { 'content-type': 'application/json' },
    });
  };
  fn.calls = calls;
  return fn;
}

test('SDK:查一个名字,拿到完整的报告', async () => {
  const fetchImpl = fakeFetch(sample);
  const np = new NamePrice({ fetch: fetchImpl, baseUrl: 'https://example.test/nameprice' });
  const report = await np.check('zoom.us');

  assert.equal(report.ok, true);
  assert.equal(report.query, 'zoom.us');
  assert.equal(report.advice.level, 'avoid');
  assert.equal(report.valuation.quality, 74.4);
  // 两个价都在
  assert.equal(report.valuation.price.low, 11.17);
  assert.equal(report.valuation.estimate.high, 315000);
  // 地址带上了挂载点
  assert.match(fetchImpl.calls[0].url, /^https:\/\/example\.test\/nameprice\/api\/check\?q=zoom\.us/);
  assert.match(fetchImpl.calls[0].url, /lang=zh/);
});

test('SDK:英文报告', async () => {
  const fetchImpl = fakeFetch(sample);
  const np = new NamePrice({ fetch: fetchImpl, lang: 'en' });
  await np.check('zoom.us');
  assert.match(fetchImpl.calls[0].url, /lang=en/);
});

test('SDK:名字不合法 —— 给个理由,不是崩', async () => {
  const np = new NamePrice({ fetch: fakeFetch({ ok: false, reason: '含有不合法的字符' }, 400) });
  await assert.rejects(
    () => np.check('..'),
    (e) => e instanceof NamePriceError && /不合法的字符/.test(e.message)
  );
});

test('SDK:空名字直接拦下来', async () => {
  const np = new NamePrice({ fetch: fakeFetch(sample) });
  await assert.rejects(() => np.check('   '), NamePriceError);
});

test('SDK:接口回的不是 JSON —— 说清楚', async () => {
  const np = new NamePrice({
    fetch: async () => new Response('<html>404</html>', { status: 502 }),
  });
  await assert.rejects(() => np.check('zoom.us'), /不是 JSON/);
});

test('SDK:一次查几个名字', async () => {
  const fetchImpl = fakeFetch(sample);
  const np = new NamePrice({ fetch: fetchImpl });
  const reports = await np.compare(['a.com', 'b.com']);
  assert.equal(reports.length, 2);
  assert.equal(fetchImpl.calls.length, 2);
});

test('SDK:报告页的地址', async () => {
  const np = new NamePrice({ fetch: fakeFetch(sample), baseUrl: 'https://x-cmd.com/nameprice' });
  assert.equal(np.pageUrl('zoom.us'), 'https://x-cmd.com/nameprice/zoom.us');
});
