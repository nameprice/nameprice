// 接口回的那些东西 —— 跟 worker 的接口一一对应。
//
// 结构照着 https://x-cmd.com/nameprice/api/check?q=… 的返回写,
// 少一个字段就当它没有(接口会给不同页面不同的字段)。

/** 名字质量 / 可用性 —— 两个分,回答两个不同的问题。 */
export interface Valuation {
  ok: boolean;
  domain: string;
  name: string;
  tld: string;
  tldLabel: string;
  /** 名字质量:0–100 */
  score: number;
  quality: number;
  /** 可用性:0–100 */
  usability: number;
  /** 注册成本:首年(买它)与续费(留着它)的两笔账 —— 事实 */
  price: Price;
  /** 名字估值:我们用 18 个维度与市场基础估的 —— 估算,不是行情 */
  estimate?: Price;
  presenceTier: number;
  dimensions?: Dimension[];
}

/** 注册成本 —— 首年是买它的价,续费是留着它的价。 */
export interface Price {
  low: number;
  mid: number;
  high: number;
  /** 续费(留着它)那一笔 */
  renewLow?: number;
  renewHigh?: number;
  /** 无价:这个名字已经是某个公司的品牌资产了 */
  priceless?: boolean;
}

export interface Dimension {
  key: string;
  label: string;
  group: string;
  max: number;
  score: number;
  note: string;
}

/** 商标风险。 */
export interface Trademark {
  level: 'high' | 'medium' | 'low' | string;
  reason: string;
  score: number;
  detail?: TrademarkHit;
  matches?: TrademarkHit[];
  total?: number;
}

export interface TrademarkHit {
  wordmark: string;
  alive: boolean;
  similarity: number;
  sameClass: boolean;
  nearClass: boolean;
  owner: string;
  classes?: string[];
  status?: string;
}

/** 包名、账号这些有没有被占。 */
export interface Namespace {
  available: boolean;
  taken?: { label: string; taken: boolean }[];
  items?: NamespaceItem[];
}

export interface NamespaceItem {
  key: string;
  label: string;
  weight: number;
  url: string;
  taken: boolean;
  version?: string;
  meta?: string;
}

/** 这个名字在外面有多被认识。 */
export interface Presence {
  tier: number;
  tierLabel: string;
  signals?: { label: string; value: string; weight: number }[];
  npmDownloads?: number;
  partial?: boolean;
}

/** 域名注册状态 —— 注册局给的真实状态。 */
export interface Registration {
  registered: boolean;
  registrar: string;
  created: string;
  expires: string;
  updated?: string;
  registry: string;
  error?: string | null;
  dns?: { resolves: boolean; hasMx: boolean; hosts?: string[] };
  siblings?: { tld: string; registered: boolean | null }[];
}

/** 跟库里哪个品牌撞了。 */
export interface Confusion {
  brand?: { slug: string; name: string; domain: string; about?: string };
  exact: boolean;
  similarity: number;
}

/** 结论:要不要避开这个名字。 */
export interface Advice {
  level: 'avoid' | 'caution' | 'ok' | string;
  title: string;
  summary: string;
  reasons?: string[];
}

/** 一份完整的报告。 */
export interface Report {
  ok: boolean;
  /** 查的是什么 */
  query: string;
  label: string;
  /** single = 一个域名;multi = 裸名字,一次查了好几个后缀 */
  mode: 'single' | 'multi' | string;
  valuation: Valuation;
  trademark?: Trademark;
  namespace?: Namespace;
  presence?: Presence;
  registration?: Registration;
  confusion?: Confusion;
  advice?: Advice;
  /** 多后缀模式:每一个候选 */
  domains?: Domain[];
  /** 这是个什么公司 */
  about?: string;
  errors?: string[];
  cached?: boolean;
  /** 查不了的理由 */
  reason?: string;
}

export interface Domain {
  tld: string;
  domain: string;
  registered: boolean;
  registrar?: string;
  price?: Price;
  valuation?: Valuation;
  registration?: Registration;
}

/** 查重:这个名字是不是已经是某个品牌了。 */
export interface Dedup {
  ok: boolean;
  hit: {
    slug: string;
    name: string;
    domain: string;
    about?: string;
    langs?: number;
    npm?: number;
  } | null;
}

/** 品牌库里的一个品牌。 */
export interface BrandHit {
  slug: string;
  name: string;
  domain: string;
  about?: string;
  similarity?: number;
}
