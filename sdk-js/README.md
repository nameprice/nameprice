# nameprice(npm)

查一个名字能不能用、能值多少 —— 商标风险、域名注册状态、npm / crates.io / PyPI / GitHub
占用、18 维评分,以及「避开 / 要谨慎 / 可以用」的结论。

跟网站同一套判断、同一个接口:<https://x-cmd.com/nameprice>

## 装

```bash
npm i nameprice          # 当库用
npm i -g nameprice       # 当命令行用
npx nameprice zoom.us    # 不想装就直接跑
```

Node 18 以上就行 —— 不带任何运行时依赖。

## 命令行

```bash
nameprice zoom.us            # 人看的:一屏之内说清结论
nameprice zoom.us --json     # 机器看的:完整报告
nameprice acme.io acme.dev  # 几个名字并排,按可用性排
nameprice acme --lang en     # 英文报告
```

```
$ nameprice zoom.us
NamePrice · x-cmd
zoom.us

结论: 建议避开这个名字
  · 「ZOOM」是别人在册的商标。商标方可以给你发函、对域名提 UDRP。
评分  名字质量 74/100   可用性 0/100
名字估值(我们的估算) 无价
注册成本 $11.17 – $12.99

商标: 高 — 存在完全同名的在册商标「ZOOM」
命名空间: 5/9 被占(npm, crates.io, PyPI, GitHub, RubyGems)
域名: 已被注册 (NameCheap, Inc.)

https://x-cmd.com/nameprice/zoom.us
```

## 当库用

```ts
import { NamePrice } from 'nameprice';

const np = new NamePrice();          // 默认打线上的接口
const report = await np.check('zoom.us');

report.advice?.title;                // 「建议避开这个名字」
report.valuation.quality;            // 名字质量 0–100
report.valuation.usability;          // 可用性 0–100
report.valuation.estimate;          // 名字估值(我们的估算,不是行情)
report.valuation.price;              // 注册成本(事实)
report.trademark?.level;             // high / medium / low
report.namespace?.items;             // 包名与账号的占用

// 一次查几个
const reports = await np.compare(['a.com', 'b.com']);

// 报告页的地址
np.pageUrl('zoom.us');               // https://x-cmd.com/nameprice/zoom.us
```

自建站:

```ts
const np = new NamePrice({ baseUrl: 'https://nameprice.example/api', lang: 'en' });
```

## 报告里有什么

| 那一栏 | 说的是什么 |
| --- | --- |
| **结论** | 要不要避开这个名字,以及为什么 |
| **名字质量** | 18 个维度:长度、顺口、记忆度、拼写、能不能念出来…… |
| **可用性** | 有没有在册商标、域名有没有被占、会不会被投诉 |
| **名字估值** | 我们用 18 个维度与市场基础估的区间 —— **估算,不是行情** |
| **注册成本** | 注册它一年要花多少(Cloudflare 到成本 → GoDaddy 零售)—— **事实** |
| **商标** | USPTO 的命中:完全同名 / 近似,在不在同一业务分类,权利人是谁 |
| **命名空间** | npm、crates.io、PyPI、GitHub 组织、RubyGems…… 占没占 |
| **域名** | 注册局给的真实状态:注册商、创建时间、到期时间、DNS |

## 用的时候注意

- **结论优先**:先看 `advice.level`(避开 / 要谨慎 / 可以用)。
- **商标是硬约束**:有在册商标且同属一类业务的,基本就该避开。
- **同一个名字查多少遍都不贵**:服务端缓存三十天,上游(商标库、注册局)只被打一次。
- **估值不是行情**:我们没有成交数据,别拿它当报价;注册成本才是实打实的。

## 别的语言

- Rust:<https://crates.io/crates/nameprice>(同一个接口)
- 命令行、skill 与源码:<https://github.com/nameprice/nameprice>

MIT。
