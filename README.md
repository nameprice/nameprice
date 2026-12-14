# nameprice

> 好的想法值得一个好的名字。NamePrice 查一个名字能不能用 —— 商标风险、域名状态、
> npm / crates.io / PyPI / GitHub 占用,以及 18 个维度的评分与结论。

线上:<https://x-cmd.com/nameprice/> · 命令行、SDK 与给 agent 用的 skill · MIT

**先说清它是什么**:它给的是**参考**,不是判决。商标法务、注册局、平台的
最终规则以对方为准。

## 装

命令行(Node 18+,不带运行时依赖):

```bash
npx nameprice zoom.us            # 人看的:一屏之内说清结论
npx nameprice zoom.us --json     # 机器看的:完整报告
npm i -g nameprice              # 装成命令
```

Rust:

```bash
cargo install nameprice
```

两个包是同一套东西:npm 上的 `nameprice` 与 crates.io 上的 `nameprice`。
完整说明在 <https://x-cmd.com/nameprice/cli>。

## 当库用

```ts
import { NamePrice } from 'nameprice';

const np = new NamePrice();          // 默认打线上的接口
const report = await np.check('zoom.us');

report.advice?.title;                // 「建议避开这个名字」
report.valuation.quality;            // 名字质量 0–100
report.valuation.price;              // 注册成本(事实,不是行情)
report.trademark?.level;             // high / medium / low
```

```rust
use nameprice::NamePrice;

let np = NamePrice::new();
let report = np.check("zoom.us").await?;
println!("{:?}", report.advice.map(|a| a.title));
```

各自更细的用法在 [`sdk-js/README.md`](sdk-js/README.md) 与
[`sdk-rust/README.md`](sdk-rust/README.md)。

## 给 agent 用

`skills/nameprice/` 是一个 [ClawHub](https://clawhub.ai) 格式的 skill ——
装到你的 agent 里,它就会在「该给名字做次尽调」的时候自己拿出来用。
里面写清了什么时候用、怎么用(CLI / 接口 / 报告页)、报告里每一栏是什么意思,
以及几个容易踩的坑(比如「无价」不是「免费」)。

## 这个仓里有什么

```
├── sdk-js/               npm 包:SDK + 命令行
├── sdk-rust/             crates.io 的 crate:SDK + 命令行
└── skills/nameprice/     给 agent 用的 skill(ClawHub 格式)
```

站本身(网站、Worker、评分引擎)在另一个仓:`nameprice/nameprice-saas`(私有)。

## 测

```sh
cd sdk-js && npm test        # npm 包
cd sdk-rust && cargo test    # Rust crate
```

## 许可

MIT。
