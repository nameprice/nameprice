//! NamePrice 的 SDK —— 查一个名字能不能用、能值多少。
//!
//! 跟网站、跟 npm 上那个包是同一套判断、同一个接口:
//! <https://x-cmd.com/nameprice/api/check>
//!
//! ```no_run
//! # async fn run() -> Result<(), nameprice::Error> {
//! use nameprice::NamePrice;
//!
//! let np = NamePrice::new();
//! let report = np.check("zoom.us").await?;
//! if let Some(advice) = &report.advice {
//!     println!("{}", advice.title);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! 查过的名字服务端缓存七天 —— 同一个名字查多少遍,上游都只被打一遍。

use serde::{Deserialize, Serialize};
use std::fmt;
use std::time::Duration;

/// 站点的地址 —— 默认就是线上那个。
pub const DEFAULT_BASE_URL: &str = "https://x-cmd.com/nameprice";

/// 出错了。
#[derive(Debug)]
pub enum Error {
    /// 名字不合法(空、太长、含非法字符)。
    InvalidName(String),
    /// 连不上,或者超时了。
    Network(String),
    /// 接口回的不是 JSON。
    BadResponse(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidName(s) => write!(f, "{s}"),
            Error::Network(s) => write!(f, "连不上 NamePrice:{s}"),
            Error::BadResponse(s) => write!(f, "接口回的不是预期的东西:{s}"),
        }
    }
}

impl std::error::Error for Error {}

/// 语言。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    fn as_str(self) -> &'static str {
        match self {
            Lang::Zh => "zh",
            Lang::En => "en",
        }
    }
}

/// 一份完整的报告。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Report {
    pub ok: bool,
    /// 查的是什么
    pub query: String,
    pub label: String,
    /// `single` = 一个域名;`multi` = 裸名字,一次查了好几个后缀
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub valuation: Valuation,
    #[serde(default)]
    pub trademark: Option<Trademark>,
    #[serde(default)]
    pub namespace: Option<Namespace>,
    #[serde(default)]
    pub presence: Option<Presence>,
    #[serde(default)]
    pub registration: Option<Registration>,
    #[serde(default)]
    pub confusion: Option<Confusion>,
    #[serde(default)]
    pub advice: Option<Advice>,
    /// 多后缀模式:每一个候选
    #[serde(default)]
    pub domains: Vec<Domain>,
    /// 这是个什么公司
    #[serde(default)]
    pub about: Option<String>,
    #[serde(default)]
    pub errors: Vec<String>,
    #[serde(default)]
    pub cached: bool,
    /// 查不了的理由
    #[serde(default)]
    pub reason: Option<String>,
}

/// 名字质量 / 可用性 —— 两个分,回答两个不同的问题。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Valuation {
    #[serde(default)]
    pub ok: Option<bool>,
    #[serde(default)]
    pub domain: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub tld: String,
    /// 名字质量:0–100
    #[serde(default)]
    pub quality: f64,
    /// 可用性:0–100
    #[serde(default)]
    pub usability: f64,
    /// 注册成本:首年(买它)与续费(留着它)的两笔账 —— 事实
    #[serde(default)]
    pub price: Price,
    /// 名字估值:我们用 18 个维度与市场基础估的 —— 估算,不是行情
    #[serde(default)]
    pub estimate: Option<Price>,
    #[serde(default)]
    pub presence_tier: i32,
    #[serde(default)]
    pub dimensions: Vec<Dimension>,
}

/// 一个区间。估值与注册成本都是它。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Price {
    #[serde(default)]
    pub low: Option<f64>,
    #[serde(default)]
    pub mid: Option<f64>,
    #[serde(default)]
    pub high: Option<f64>,
    /// 续费(留着它)那一笔
    #[serde(default)]
    pub renew_low: Option<f64>,
    #[serde(default)]
    pub renew_high: Option<f64>,
    /// 无价:这个名字已经是某个公司的品牌资产了
    #[serde(default)]
    pub priceless: bool,
}

/// 18 个维度里的一个。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Dimension {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub score: Option<f64>,
    #[serde(default)]
    pub note: String,
}

/// 商标风险。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Trademark {
    #[serde(default)]
    pub level: String,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub score: f64,
    #[serde(default)]
    pub detail: Option<TrademarkHit>,
    #[serde(default)]
    pub matches: Vec<TrademarkHit>,
}

/// 一条商标命中。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TrademarkHit {
    #[serde(default)]
    pub wordmark: String,
    #[serde(default)]
    pub alive: Option<bool>,
    #[serde(default)]
    pub similarity: f64,
    #[serde(default)]
    pub same_class: bool,
    #[serde(default)]
    pub owner: String,
}

/// 包名、账号这些有没有被占。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Namespace {
    #[serde(default)]
    pub available: Option<bool>,
    #[serde(default)]
    pub items: Vec<NamespaceItem>,
}

/// 一个具体的占用。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct NamespaceItem {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub taken: Option<bool>,
    #[serde(default)]
    pub url: String,
}

/// 这个名字在外面有多被认识。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Presence {
    #[serde(default)]
    pub tier: i32,
    #[serde(default)]
    pub tier_label: String,
    #[serde(default)]
    pub npm_downloads: f64,
}

/// 域名注册状态 —— 注册局给的真实状态。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Registration {
    #[serde(default)]
    pub registered: Option<bool>,
    #[serde(default)]
    pub registrar: String,
    #[serde(default)]
    pub created: String,
    #[serde(default)]
    pub expires: String,
    #[serde(default)]
    pub registry: String,
}

/// 跟库里哪个品牌撞了。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Confusion {
    #[serde(default)]
    pub brand: Option<Brand>,
    #[serde(default)]
    pub exact: Option<bool>,
    #[serde(default)]
    pub similarity: f64,
}

/// 品牌库里的一个品牌。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Brand {
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub domain: String,
    #[serde(default)]
    pub about: Option<String>,
}

/// 结论:要不要避开这个名字。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Advice {
    #[serde(default)]
    pub level: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub reasons: Vec<String>,
}

/// 裸名字模式下的一个候选后缀。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Domain {
    #[serde(default)]
    pub tld: String,
    #[serde(default)]
    pub domain: String,
    #[serde(default)]
    pub registered: Option<bool>,
    #[serde(default)]
    pub price: Option<Price>,
}

/// 查重:这个名字是不是已经是某个品牌了。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Dedup {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub hit: Option<Brand>,
}

/// 客户端。
#[derive(Debug, Clone)]
pub struct NamePrice {
    client: reqwest::Client,
    base_url: String,
    lang: Lang,
}

impl Default for NamePrice {
    fn default() -> Self {
        Self::new()
    }
}

impl NamePrice {
    /// 默认的客户端 —— 打线上那个接口。
    pub fn new() -> Self {
        Self::with_base_url(DEFAULT_BASE_URL).expect("建不出 HTTP 客户端")
    }

    /// 自建站就改这个地址。
    pub fn with_base_url(base_url: &str) -> Result<Self, Error> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(45))
            .user_agent(concat!("nameprice-rs/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| Error::Network(e.to_string()))?;
        Ok(Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            lang: Lang::Zh,
        })
    }

    /// 报告的语言。
    pub fn lang(mut self, lang: Lang) -> Self {
        self.lang = lang;
        self
    }

    /// 查一个名字。名字不合法会返回 `Error::InvalidName`。
    pub async fn check(&self, name: &str) -> Result<Report, Error> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::InvalidName("要给一个名字".into()));
        }
        let url = format!(
            "{}/api/check?q={}&lang={}",
            self.base_url,
            urlenc(name),
            self.lang.as_str()
        );
        let value: serde_json::Value = self.get(&url).await?;
        if value.get("ok").and_then(|v| v.as_bool()) != Some(true) {
            let reason = value
                .get("reason")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .or_else(|| {
                    value
                        .get("errors")
                        .and_then(|v| v.as_array())
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str())
                                .collect::<Vec<_>>()
                                .join("; ")
                        })
                })
                .unwrap_or_else(|| "查不了这个名字".to_string());
            return Err(Error::InvalidName(reason));
        }
        Ok(serde_json::from_value(value).map_err(|e| Error::BadResponse(e.to_string()))?)
    }

    /// 查重:这个名字是不是已经是某个品牌了。
    pub async fn dedup(&self, name: &str) -> Result<Dedup, Error> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::InvalidName("要给一个名字".into()));
        }
        let url = format!(
            "{}/api/dedup?q={}&lang={}",
            self.base_url,
            urlenc(name),
            self.lang.as_str()
        );
        let value: serde_json::Value = self.get(&url).await?;
        Ok(serde_json::from_value(value).map_err(|e| Error::BadResponse(e.to_string()))?)
    }

    /// 一次查几个名字。
    pub async fn compare(&self, names: &[&str]) -> Result<Vec<Report>, Error> {
        let mut out = Vec::with_capacity(names.len());
        for n in names {
            out.push(self.check(n).await?);
        }
        Ok(out)
    }

    /// 报告页的地址 —— 给人看的完整报告在那儿。
    pub fn page_url(&self, name: &str) -> String {
        format!("{}/{}", self.base_url, urlenc(name.trim()))
    }

    async fn get(&self, url: &str) -> Result<serde_json::Value, Error> {
        let res = self
            .client
            .get(url)
            .header("accept", "application/json")
            .send()
            .await
            .map_err(|e| Error::Network(e.to_string()))?;
        let text = res.text().await.map_err(|e| Error::Network(e.to_string()))?;
        serde_json::from_str(&text).map_err(|e| Error::BadResponse(e.to_string()))
    }
}

/// URL 编码 —— 只 encode 该 encode 的那几个。
fn urlenc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urlenc_escapes_what_it_should() {
        assert_eq!(urlenc("zoom.us"), "zoom.us");
        assert_eq!(urlenc("a b"), "a+b");
        assert_eq!(urlenc("a&b"), "a%26b");
        assert_eq!(urlenc("名字"), "%E5%90%8D%E5%AD%97");
    }

    #[test]
    fn empty_name_is_rejected_before_any_request() {
        let np = NamePrice::new();
        let rt = tokio::runtime::Runtime::new().unwrap();
        let err = rt.block_on(np.check("   ")).unwrap_err();
        assert!(matches!(err, Error::InvalidName(_)));
    }

    #[test]
    fn page_url_has_the_mount_point() {
        let np = NamePrice::with_base_url("https://x-cmd.com/nameprice/").unwrap();
        assert_eq!(np.page_url("zoom.us"), "https://x-cmd.com/nameprice/zoom.us");
    }
}
