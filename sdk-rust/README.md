# nameprice(Rust)

查一个名字能不能用、能值多少 —— 商标风险、域名注册状态、npm / crates.io / PyPI / GitHub
占用、18 维评分,以及「避开 / 要谨慎 / 可以用」的结论。

跟网站同一套判断、同一个接口:<https://x-cmd.com/nameprice>

## 装

```toml
[dependencies]
nameprice = "0.2"
```

```bash
cargo install nameprice   # 想要命令行的话
```

## 当库用

```rust
use nameprice::{Lang, NamePrice};

#[tokio::main]
async fn main() -> Result<(), nameprice::Error> {
    let np = NamePrice::new();               // 默认打线上的接口
    let report = np.check("zoom.us").await?;

    if let Some(advice) = &report.advice {
        println!("{}", advice.title);        // 「建议避开这个名字」
    }
    println!("名字质量 {}", report.valuation.quality);
    println!("可用性   {}", report.valuation.usability);
    println!("名字估值 {:?}", report.valuation.estimate);  // 我们的估算,不是行情
    println!("注册成本 {:?}", report.valuation.price);    // 事实

    Ok(())
}
```

一次查几个、自建站、英文报告:

```rust
let np = NamePrice::with_base_url("https://nameprice.example/api")?.lang(Lang::En);
let reports = np.compare(&["a.com", "b.com"]).await?;
println!("{}", np.page_url("zoom.us"));
```

## 命令行

crate 里也带一个命令行:

```bash
nameprice zoom.us            # 人看的:一屏之内说清结论
nameprice zoom.us --json     # 机器看的:完整报告
nameprice acme.io acme.dev  # 几个名字并排,按可用性排
nameprice acme --lang en     # 英文报告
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

- npm:<https://www.npmjs.com/package/nameprice>(同一个接口)
- 命令行、skill 与源码:<https://github.com/nameprice/nameprice>

MIT。
