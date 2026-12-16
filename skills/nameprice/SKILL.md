---
name: nameprice
description: 查一个名字能不能用 —— 商标风险、域名注册状态、npm / crates.io / PyPI / GitHub 有没有被占、18 个维度的评分,以及「避开 / 要谨慎 / 可以用」的结论。在给产品、项目、公司、域名、包名、账号起名字,或用户问「这个名字能用吗」「会不会撞名」「商标注册了吗」「值多少钱」时使用;也用于对比几个候选名字。
metadata:
  version: "0.2.2"
  license: MIT
  homepage: https://x-cmd.com/nameprice
  author: x-cmd
---

# NamePrice —— 给名字做一次尽调

一个名字定下来之前,该问的问题就那几个:能不能用?会不会撞?值多少?
NamePrice 把这些一次查完,给你一份能拿去拍板的报告。

**先说清它是什么**:它给的是**参考**,不是判决。商标法务、注册局、平台的
最终规则以对方为准。报告里的每一条都写明了来源与判断依据,你可以自己看。

## 什么时候用

- 用户在给产品 / 项目 / 公司 / 域名 / 包名 / 账号起名字
- 用户问「XXX 这个名字能用吗」「会不会跟别人撞」「值多少钱」
- 手里有几个候选名字,要挑一个
- 用户要评估一个已有的域名或品牌名

## 怎么用

### 一、命令行(推荐)

```bash
nameprice zoom.us            # 人看的:一屏之内说清结论
nameprice zoom.us --json     # 机器看的:完整报告
nameprice acme --lang en     # 英文报告
```

装不上 CLI 也能用 —— 直接调接口,返回的 JSON 是一样的:

```bash
curl -s "https://x-cmd.com/nameprice/api/check?q=zoom.us" | jq '.advice'
```

装法(Node 18+ 就行,不带运行时依赖):

```bash
npx nameprice zoom.us            # 不想装,直接跑
npm i -g nameprice              # 装成命令
```

Rust 那边是 `cargo install nameprice`。两个包是同一套东西:
npm 上的 `nameprice` 与 crates.io 上的 `nameprice`。
完整说明在 <https://x-cmd.com/nameprice/cli>。

### 二、接口

```
GET https://x-cmd.com/nameprice/api/check?q=<名字>&lang=zh|en
```

返回的是完整报告:`valuation`(18 个维度的分与注册成本)、`trademark`(商标风险
与命中表)、`namespace`(包名 / 账号占用)、`registration`(注册状态)、
`presence`(市场基础)、`advice`(结论与理由)。

裸名字(不带后缀)会一次查好几个后缀,`mode` 是 `multi`,`domains[]` 里是
每一个候选。

### 三、报告页

<https://x-cmd.com/nameprice/zoom.us> —— 全部维度、命中表、注册信息都在上面,
带图带说明,适合给人看。

## 报告里有什么

| 那一栏 | 说的是什么 |
| --- | --- |
| **结论** | 要不要避开这个名字,以及为什么 |
| **名字质量** | 18 个维度:长度、顺口、记忆度、拼写、能不能念出来…… |
| **可用性** | 有没有在册商标、域名有没有被占、会不会被投诉 |
| **注册成本** | 注册它一年要花多少(Cloudflare 到成本 → GoDaddy 零售)。**首年是买它的价,续费是留着它的价** —— 两笔账,十年里九年在续费 |
| **商标** | USPTO 的命中:完全同名 / 近似,在不在同一业务分类,权利人是谁 |
| **命名空间** | npm、crates.io、PyPI、GitHub 组织、RubyGems…… 占没占 |
| **域名** | 注册局给的真实状态:注册商、创建时间、到期时间、DNS |

**那一栏是注册成本,不是行情** —— 我们不卖域名,没有成交数据,不知道一个
域名值多少钱,也不装作知道。它只回答「自己掏十几二十块,能不能把这个名字
拿下」。想看名字好不好,看那两个分(名字质量 / 可用性)。

## 用的时候注意

- **结论优先**:先看 `advice.level`(避开 / 要谨慎 / 可以用),再决定要不要看细节。
- **商标是硬约束**:有在册商标且同属一类业务的,基本就该避开 —— 商标方可以
  发函、提 UDRP、起诉。
- **同一个名字查多少遍都不贵**:服务端缓存三十天,上游(商标库、注册局)只被打一次。
  放心多查几个候选。
- **别把「无价」当成「免费」**:无价的意思是这个名字太有名了,没人卖 —— 意思
  是别用。
- 名字不合法(空、太长、含非法字符)时接口会给 400 与理由,照着改就行。

## 例子

```
$ nameprice zoom.us
NamePrice · x-cmd
zoom.us

结论: 建议避开这个名字
  「ZOOM」是别人在册的商标。商标方可以给你发函、对域名提 UDRP。
评分  名字质量 74/100   可用性 0/100   注册成本 无价
商标: 高 — 存在完全同名的在册商标「ZOOM」
命名空间: 5/9  被占(npm, crates.io, PyPI, GitHub, RubyGems)
域名: 已被注册 (NameCheap, Inc.)
市场基础: known · npmDownloads 161 · wikiLangs 42

https://x-cmd.com/nameprice/zoom.us
```

## 更多 —— 站上的那整份清单

每一篇都有对应的地址,按顺序读就是一次完整的尽调:

- 跑分怎么算的:<https://x-cmd.com/nameprice/docs/scoring>
- 怎么挑一个名字:<https://x-cmd.com/nameprice/guide/pick-a-name>
- 估值是怎么算出来的:<https://x-cmd.com/nameprice/guide/valuation>
- 商标风险怎么读:<https://x-cmd.com/nameprice/guide/trademark>
- 域名注册状态怎么读:<https://x-cmd.com/nameprice/guide/registration>
- 为什么还要查包名与账号:<https://x-cmd.com/nameprice/guide/namespace>
- 后缀怎么选:<https://x-cmd.com/nameprice/guide/tld>
- 名字被占了怎么办:<https://x-cmd.com/nameprice/guide/taken>
- 还能查什么 —— 扩展查询清单:<https://x-cmd.com/nameprice/guide/extend>

命令行的装法、接口、还有本 skill 的说明,都在这一份里:
<https://x-cmd.com/nameprice/llms.txt>

源码与贡献(MIT):<https://github.com/nameprice/nameprice>
