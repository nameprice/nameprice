//! 命令行 —— 一条命令,一份报告。
//!
//! ```text
//! nameprice zoom.us            # 人看的
//! nameprice zoom.us --json     # 机器看的
//! nameprice acme.io acme.dev  # 几个名字并排,按可用性排序
//! ```
//!
//! 报告里带着站名与地址:抬头是 `NamePrice · x-cmd`,末尾是那份报告页的链接。

use nameprice::{Lang, NamePrice, Price, Report};

const USAGE: &str = "\
nameprice —— 查一个名字能不能用、能值多少。

用法:
  nameprice <名字>              查一个名字
  nameprice <名字> <名字> …     查几个,并排着按可用性排
  nameprice <名字> --json       输出 JSON(给脚本和 agent 用)

选项:
  --json            输出 JSON
  --lang <zh|en>    报告语言(默认 zh)
  --base-url <url>  接口地址(默认 https://x-cmd.com/nameprice)
  --version         打印版本
  -h, --help        这段话

例子:
  nameprice zoom.us
  nameprice my-startup --json
  nameprice acme.io acme.dev --lang en
";

fn money(n: f64) -> String {
    let s = format!("{:.2}", n);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    let (int_part, frac) = match s.split_once('.') {
        Some((a, b)) => (a.to_string(), format!(".{b}")),
        None => (s.clone(), String::new()),
    };
    let mut out = String::new();
    let digits: Vec<char> = int_part.chars().collect();
    for (i, c) in digits.iter().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*c);
    }
    format!("${out}{frac}")
}

fn price_text(p: &Price, en: bool) -> String {
    if p.priceless {
        return if en { "priceless".into() } else { "无价".into() };
    }
    let (lo, hi) = (p.low.unwrap_or(0.0), p.high.unwrap_or(0.0));
    if lo == 0.0 && hi == 0.0 {
        return "—".into();
    }
    format!("{} – {}", money(lo), money(hi))
}

fn level_text(level: &str, en: bool) -> String {
    match level {
        "high" => if en { "high".into() } else { "高".into() },
        "medium" => if en { "medium".into() } else { "中".into() },
        "low" => if en { "low".into() } else { "低".into() },
        other => other.to_string(),
    }
}

/// 报告里那几栏 —— 人看的部分。
fn render(report: &Report, en: bool, url: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let v = &report.valuation;
    let price = &v.price;
    let est = v.estimate.as_ref().unwrap_or(price);

    out.push("NamePrice · x-cmd".into());
    out.push(if report.label.is_empty() {
        report.query.clone()
    } else {
        report.label.clone()
    });
    out.push(String::new());

    // 结论先说 —— 用户问的就是这个
    if let Some(a) = &report.advice {
        out.push(format!(
            "{}: {}",
            if en { "Verdict" } else { "结论" },
            a.title
        ));
        if !a.summary.is_empty() {
            out.push(format!("  {}", a.summary));
        }
        for r in &a.reasons {
            out.push(format!("  · {r}"));
        }
        out.push(String::new());
    }

    out.push(format!(
        "{}  {} {}/100   {} {}/100",
        if en { "Scores" } else { "评分" },
        if en { "Name quality" } else { "名字质量" },
        v.quality.round() as i64,
        if en { "Usability" } else { "可用性" },
        v.usability.round() as i64
    ));
    out.push(format!(
        "{} {}",
        if en { "Name estimate" } else { "名字估值(我们的估算)" },
        price_text(est, en)
    ));
    if !est.priceless {
        out.push(format!(
            "  {}",
            if en {
                "Estimated from the 18 dimensions — a reference, not a market price"
            } else {
                "用 18 个维度与市场基础估的 —— 当参考,不当行情"
            }
        ));
    }
    if !price.priceless {
        out.push(format!(
            "{} {}",
            if en { "Registration" } else { "注册成本" },
            price_text(price, en)
        ));
        if let (Some(lo), Some(hi)) = (price.renew_low, price.renew_high) {
            out.push(format!(
                "  {} {} – {} — {}",
                if en { "Renewal" } else { "续费" },
                money(lo),
                money(hi),
                if en {
                    "the first year is often discounted, the renewal is the normal cost"
                } else {
                    "首年常有促销,续费才是常态成本"
                }
            ));
        }
    }
    out.push(String::new());

    if let Some(tm) = &report.trademark {
        out.push(format!(
            "{}: {}{}",
            if en { "Trademark" } else { "商标" },
            level_text(&tm.level, en),
            if tm.reason.is_empty() {
                String::new()
            } else {
                format!(" — {}", tm.reason)
            }
        ));
    }
    if let Some(c) = &report.confusion {
        if let Some(b) = &c.brand {
            out.push(format!(
                "{}: {} ({})",
                if en { "Brand" } else { "品牌库" },
                b.name,
                b.domain
            ));
        }
    }
    if let Some(ns) = &report.namespace {
        if !ns.items.is_empty() {
            let taken: Vec<&str> = ns
                .items
                .iter()
                .filter(|i| i.taken.unwrap_or(false))
                .map(|i| i.label.as_str())
                .collect();
            out.push(format!(
                "{}: {}/{}{}{}",
                if en { "Namespace" } else { "命名空间" },
                taken.len(),
                ns.items.len(),
                if en { " taken" } else { " 被占" },
                if taken.is_empty() {
                    String::new()
                } else {
                    format!("({})", taken.join(", "))
                }
            ));
        }
    }
    if let Some(reg) = &report.registration {
        let state = if reg.registered.unwrap_or(false) {
            if en { "registered" } else { "已被注册" }
        } else if en {
            "not registered"
        } else {
            "还没被注册"
        };
        out.push(format!(
            "{}: {}{}",
            if en { "Domain" } else { "域名" },
            state,
            if reg.registrar.is_empty() {
                String::new()
            } else {
                format!(" ({})", reg.registrar)
            }
        ));
    }
    if let Some(p) = &report.presence {
        out.push(format!(
            "{}: {}",
            if en { "Market" } else { "市场基础" },
            p.tier_label
        ));
    }
    if let Some(about) = &report.about {
        out.push(format!("{}: {about}", if en { "About" } else { "这是" }));
    }
    if !report.errors.is_empty() {
        out.push(format!(
            "{}: {}",
            if en { "Partial" } else { "缺的部分" },
            report.errors.join("; ")
        ));
    }

    out.push(String::new());
    out.push(url.to_string());
    out.join("\n")
}

/// 几个名字并排 —— 按可用性排,好的在前。
fn render_compare(reports: &[Report], en: bool, urls: &[String]) -> String {
    // 按可用性排,好的在前;一样就看质量
    let mut order: Vec<usize> = (0..reports.len()).collect();
    order.sort_by(|&a, &b| {
        let ua = reports[a].valuation.usability.round();
        let ub = reports[b].valuation.usability.round();
        ub.partial_cmp(&ua)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(
                reports[b]
                    .valuation
                    .quality
                    .partial_cmp(&reports[a].valuation.quality)
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
    });
    let mut out: Vec<String> = vec![
        "NamePrice · x-cmd".into(),
        if en {
            "Several names, side by side".into()
        } else {
            "几个名字放一起看".into()
        },
        String::new(),
    ];
    for i in order {
        let r = &reports[i];
        let name = if r.label.is_empty() {
            r.query.clone()
        } else {
            r.label.clone()
        };
        out.push(format!(
            "{:<16}{:>5}{:>7}  {}  {}",
            name,
            r.valuation.usability.round() as i64,
            r.valuation.quality.round() as i64,
            price_text(&r.valuation.price, en),
            r.advice.as_ref().map(|a| a.title.clone()).unwrap_or_default()
        ));
        out.push(format!("  {}", urls[i]));
    }
    out.join("\n")
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut names: Vec<String> = Vec::new();
    let mut json = false;
    let mut lang = Lang::Zh;
    let mut base_url = nameprice::DEFAULT_BASE_URL.to_string();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--json" => json = true,
            "-h" | "--help" => {
                print!("{USAGE}");
                return;
            }
            "--version" => {
                println!("nameprice {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "--lang" => {
                i += 1;
                lang = if args.get(i).map(|s| s.as_str()) == Some("en") {
                    Lang::En
                } else {
                    Lang::Zh
                }
            }
            "--base-url" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    base_url = v.clone();
                }
            }
            other if other.starts_with('-') => {
                eprintln!("nameprice: 不认识的选项 {other}");
                std::process::exit(1);
            }
            other => names.push(other.to_string()),
        }
        i += 1;
    }
    if names.is_empty() {
        print!("{USAGE}");
        std::process::exit(1);
    }

    let np = NamePrice::with_base_url(&base_url)
        .unwrap_or_else(|e| {
            eprintln!("nameprice: {e}");
            std::process::exit(1);
        })
        .lang(lang);
    let en = lang == Lang::En;

    let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let result = np.compare(&refs).await;
    let reports = match result {
        Ok(r) => r,
        Err(e) => {
            eprintln!("nameprice: {e}");
            std::process::exit(1);
        }
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&reports).unwrap_or_default());
        return;
    }
    if reports.len() > 1 {
        let urls: Vec<String> = reports
            .iter()
            .map(|r| {
                let n = if r.label.is_empty() { &r.query } else { &r.label };
                np.page_url(n)
            })
            .collect();
        println!("{}", render_compare(&reports, en, &urls));
        return;
    }
    let r = &reports[0];
    let n = if r.label.is_empty() { &r.query } else { &r.label };
    println!("{}", render(r, en, &np.page_url(n)));
}
