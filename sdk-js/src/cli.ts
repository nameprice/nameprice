#!/usr/bin/env node
// 命令行 —— 一条命令,一份报告。
//
//   nameprice zoom.us            # 人看的
//   nameprice zoom.us --json     # 机器看的
//   nameprice acme.io acme.dev  # 几个名字并排,按可用性排序
//
// 报告里带着站名与地址:抬头是 NamePrice · x-cmd,末尾是那份报告页的链接。

import { NamePrice, NamePriceError } from './index.js';
import type { Report } from './types.js';

const VERSION = '0.2.0';

const USAGE = `nameprice —— 查一个名字能不能用、能值多少。

用法:
  nameprice <名字>              查一个名字
  nameprice <名字> <名字> …     查几个,并排着按可用性排
  nameprice <名字> --json       输出 JSON(给脚本和 agent 用)

选项:
  --json            输出 JSON
  --lang <zh|en>    报告语言(默认 zh)
  --base-url <url>  接口地址(默认 https://x-cmd.com/nameprice)
  --timeout <秒>    一次请求的超时(默认 45)
  --version         打印版本
  -h, --help        这段话

例子:
  nameprice zoom.us
  nameprice my-startup --json
  nameprice acme.io acme.dev --lang en
`;

interface Args {
  names: string[];
  json: boolean;
  lang: 'zh' | 'en';
  baseUrl?: string;
  timeout: number;
  help: boolean;
  version: boolean;
}

function parseArgs(argv: string[]): Args {
  const out: Args = {
    names: [],
    json: false,
    lang: 'zh',
    timeout: 45,
    help: false,
    version: false,
  };
  let i = 0;
  // 取下一个参数 —— 没有了就当空
  const next = (): string => {
    i += 1;
    const v = argv[i];
    return typeof v === 'string' ? v : '';
  };
  for (; i < argv.length; i++) {
    const a = argv[i] ?? '';
    if (a === '--json') out.json = true;
    else if (a === '-h' || a === '--help') out.help = true;
    else if (a === '--version') out.version = true;
    else if (a === '--lang') out.lang = next() === 'en' ? 'en' : 'zh';
    else if (a === '--base-url') out.baseUrl = next();
    else if (a === '--timeout') out.timeout = Number(next()) || 45;
    else if (a.startsWith('-')) throw new NamePriceError(`不认识的选项 ${a}`);
    else out.names.push(a);
  }
  return out;
}

const money = (n: number): string => {
  if (n == null) return '—';
  const s = Number(n).toLocaleString('en-US', { maximumFractionDigits: 2 });
  return `$${s}`;
};

const priceText = (p: Report['valuation']['price'], en: boolean): string => {
  if (!p) return '—';
  if (p.priceless) return en ? 'priceless' : '无价';
  if (!p.low && !p.high) return '—';
  return `${money(p.low)} – ${money(p.high)}`;
};

const levelText = (level: string, en: boolean): string => {
  const map: Record<string, [string, string]> = {
    high: ['高', 'high'],
    medium: ['中', 'medium'],
    low: ['低', 'low'],
  };
  const v = map[level];
  return v ? (en ? v[1] : v[0]) : level;
};

/** 报告里那几栏 —— 人看的部分。 */
function render(report: Report, en: boolean, url: string): string {
  const L = en
    ? {
        verdict: 'Verdict',
        scores: 'Scores',
        quality: 'Name quality',
        usability: 'Usability',
        price: 'Registration',
        estimate: 'Name estimate',
        estimateNote: 'Estimated from the 18 dimensions — a reference, not a market price',
        priceNote:
          'Registration cost, first year (Cloudflare at cost → GoDaddy retail) — not a market price',
        renew: 'Renewal',
        renewNote: 'the first year is often discounted, the renewal is the normal cost',
        trademark: 'Trademark',
        brand: 'Brand',
        namespace: 'Namespace',
        taken: ' taken',
        registration: 'Domain',
        presence: 'Market',
        about: 'About',
        partial: 'Partial',
      }
    : {
        verdict: '结论',
        scores: '评分',
        quality: '名字质量',
        usability: '可用性',
        price: '注册成本',
        estimate: '名字估值(我们的估算)',
        estimateNote: '用 18 个维度与市场基础估的 —— 当参考,不当行情',
        priceNote:
          '注册成本:首年(Cloudflare 到成本 → GoDaddy 零售),不是这个域名的行情',
        renew: '续费',
        renewNote: '首年常有促销,续费才是常态成本',
        trademark: '商标',
        brand: '品牌库',
        namespace: '命名空间',
        taken: ' 被占',
        registration: '域名',
        presence: '市场基础',
        about: '这是',
        partial: '缺的部分',
      };

  const out: string[] = [];
  const v = report.valuation || ({} as any);
  const price = v.price;

  out.push('NamePrice · x-cmd');
  out.push(report.label || report.query || '');
  out.push('');

  // 结论先说 —— 用户问的就是这个
  if (report.advice) {
    out.push(`${L.verdict}: ${report.advice.title}`);
    if (report.advice.summary) out.push(`  ${report.advice.summary}`);
    for (const r of report.advice.reasons || []) out.push(`  · ${r}`);
    out.push('');
  }

  const est = v.estimate || price;
  out.push(
    `${L.scores}  ${L.quality} ${Math.round(v.quality || 0)}/100   ${L.usability} ${Math.round(
      v.usability || 0,
    )}/100`,
  );
  out.push(`${L.estimate} ${priceText(est, en)}`);
  if (est && !est.priceless) {
    out.push(`  ${L.estimateNote}`);
  }
  if (price && !price.priceless) {
    out.push(`${L.price} ${priceText(price, en)}`);
    if (price.renewLow != null && price.renewHigh != null) {
      out.push(`  ${L.renew} ${money(price.renewLow)} – ${money(price.renewHigh)} — ${L.renewNote}`);
    }
  }
  out.push('');

  if (report.trademark) {
    out.push(
      `${L.trademark}: ${levelText(report.trademark.level, en)}${
        report.trademark.reason ? ` — ${report.trademark.reason}` : ''
      }`,
    );
  }
  if (report.confusion?.brand) {
    out.push(`${L.brand}: ${report.confusion.brand.name} (${report.confusion.brand.domain})`);
  }
  if (report.namespace?.items?.length) {
    const taken = report.namespace.items.filter((i) => i.taken);
    out.push(
      `${L.namespace}: ${taken.length}/${report.namespace.items.length}${L.taken}${
        taken.length ? `(${taken.map((i) => i.label).join(', ')})` : ''
      }`,
    );
  }
  if (report.registration) {
    const reg = report.registration;
    const state = reg.registered
      ? en
        ? 'registered'
        : '已被注册'
      : en
        ? 'not registered'
        : '还没被注册';
    out.push(
      `${L.registration}: ${state}${reg.registrar ? ` (${reg.registrar})` : ''}`,
    );
  }
  if (report.presence) {
    out.push(
      `${L.presence}: ${report.presence.tierLabel}${
        report.presence.signals?.length
          ? ' · ' + report.presence.signals.map((s) => `${s.label} ${s.value}`).join(' · ')
          : ''
      }`,
    );
  }
  if (report.about) out.push(`${L.about}: ${report.about}`);
  if (report.errors?.length) out.push(`${L.partial}: ${report.errors.join('; ')}`);

  out.push('');
  out.push(url);
  return out.join('\n');
}

/** 几个名字并排 —— 按可用性排,好的在前。 */
function renderCompare(reports: Report[], en: boolean, urls: string[]): string {
  const rows = reports
    .map((r, i) => ({
      r,
      url: urls[i],
      score: Math.round(r.valuation?.usability ?? 0),
      quality: Math.round(r.valuation?.quality ?? 0),
    }))
    .sort((a, b) => b.score - a.score || b.quality - a.quality);
  const out: string[] = ['NamePrice · x-cmd', en ? 'Several names, side by side' : '几个名字放一起看', ''];
  out.push(
    en
      ? 'name          usable  quality  price              verdict'
      : '名字            可用性  质量   注册成本            结论',
  );
  for (const { r, url, score, quality } of rows) {
    const name = (r.label || r.query || '').padEnd(14);
    const v = r.valuation || ({} as any);
    out.push(
      `${name}  ${String(score).padStart(4)}    ${String(quality).padStart(4)}    ${priceText(
        v.price,
        en,
      ).padEnd(16)}  ${r.advice?.title || ''}`,
    );
    out.push(`  ${url}`);
  }
  return out.join('\n');
}

export async function main(argv = process.argv.slice(2)): Promise<number> {
  let args: Args;
  try {
    args = parseArgs(argv);
  } catch (e: any) {
    process.stderr.write(`nameprice: ${e.message}\n`);
    return 1;
  }
  if (args.help) {
    process.stdout.write(USAGE);
    return 0;
  }
  if (args.version) {
    process.stdout.write(`nameprice ${VERSION}\n`);
    return 0;
  }
  if (!args.names.length) {
    process.stderr.write(USAGE);
    return 1;
  }

  const np = new NamePrice({
    baseUrl: args.baseUrl,
    lang: args.lang,
    timeout: args.timeout * 1000,
  });

  try {
    if (args.json) {
      const reports = await np.compare(args.names);
      process.stdout.write(JSON.stringify(reports, null, 2) + '\n');
      return 0;
    }
    if (args.names.length > 1) {
      const reports = await np.compare(args.names);
      const urls = reports.map((r) => np.pageUrl(r.label || r.query));
      process.stdout.write(renderCompare(reports, args.lang === 'en', urls) + '\n');
      return 0;
    }
    const report = await np.check(args.names[0] ?? '');
    if (args.json) {
      process.stdout.write(JSON.stringify(report, null, 2) + '\n');
      return 0;
    }
    const url = np.pageUrl(report.label || report.query);
    process.stdout.write(render(report, args.lang === 'en', url) + '\n');
    return 0;
  } catch (e: any) {
    process.stderr.write(`nameprice: ${e?.message || e}\n`);
    return 1;
  }
}

// 直接跑这个文件的时候才当命令行用(被 import 时不当)
if (process.argv[1] && /cli\.(js|ts)$/.test(process.argv[1])) {
  main().then((code) => {
    process.exitCode = code;
  });
}
