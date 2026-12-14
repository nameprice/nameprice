// NamePrice 的 SDK —— 查一个名字能不能用、能值多少。
//
// 同一个接口,网站与命令行都用它:https://x-cmd.com/nameprice/api/check
//
//   import { NamePrice } from 'nameprice';
//
//   const np = new NamePrice();
//   const report = await np.check('zoom.us');
//   console.log(report.advice?.title);
//
// 查过的名字服务端缓存三十天 —— 同一个名字查多少遍,上游都只被打一遍。

import type {
  BrandHit,
  Dedup,
  Report,
} from './types';

export type * from './types';

/** 站点的地址 —— 默认就是线上那个。 */
export const DEFAULT_BASE_URL = 'https://x-cmd.com/nameprice';

export interface NamePriceOptions {
  /** 接口地址(自建站就改这个) */
  baseUrl?: string;
  /** 报告的语言 */
  lang?: 'zh' | 'en';
  /** 自带的 fetch(测试、代理、node 之外的环境) */
  fetch?: typeof globalThis.fetch;
  /** 一次请求的超时(毫秒) */
  timeout?: number;
}

export class NamePriceError extends Error {
  constructor(
    message: string,
    readonly status?: number,
    readonly reason?: string,
  ) {
    super(message);
    this.name = 'NamePriceError';
  }
}

export class NamePrice {
  readonly baseUrl: string;
  readonly lang: 'zh' | 'en';
  private readonly fetchImpl: typeof globalThis.fetch;
  private readonly timeout: number;

  constructor(opts: NamePriceOptions = {}) {
    this.baseUrl = (opts.baseUrl || DEFAULT_BASE_URL).replace(/\/+$/, '');
    this.lang = opts.lang || 'zh';
    this.fetchImpl = opts.fetch || globalThis.fetch;
    this.timeout = opts.timeout ?? 45_000;
    if (typeof this.fetchImpl !== 'function') {
      throw new NamePriceError('这个环境没有 fetch —— Node 18 以下要自己带一个');
    }
  }

  /** 查一个名字。名字不合法的话会抛 NamePriceError(里面有理由)。 */
  async check(name: string): Promise<Report> {
    const q = String(name || '').trim();
    if (!q) throw new NamePriceError('要给一个名字');
    const data = await this.get(`/api/check?q=${encodeURIComponent(q)}`);
    if (!data || data.ok === false) {
      const reason = (data && (data.reason || (data.errors || []).join('; '))) || '查不了这个名字';
      throw new NamePriceError(reason, 400, reason);
    }
    return data as Report;
  }

  /** 查重:这个名字是不是已经是某个品牌了。 */
  async dedup(name: string): Promise<Dedup> {
    const q = String(name || '').trim();
    if (!q) throw new NamePriceError('要给一个名字');
    return (await this.get(`/api/dedup?q=${encodeURIComponent(q)}`)) as Dedup;
  }

  /** 品牌库里跟这个名字最像的几个。 */
  async brands(name: string, limit = 5): Promise<BrandHit[]> {
    const q = String(name || '').trim();
    if (!q) throw new NamePriceError('要给一个名字');
    const data = await this.get(`/api/brands?q=${encodeURIComponent(q)}&limit=${limit}`);
    return (data && (data.items || data.brands || [])) as BrandHit[];
  }

  /**
   * 一次查几个名字,并排着给。
   *
   * 裸名字(不带后缀)本身就会一次查好几个后缀 —— 那种情况下
   * 返回的是每个后缀各自的报告。
   */
  async compare(names: string[]): Promise<Report[]> {
    const list = names.map((n) => String(n || '').trim()).filter(Boolean);
    if (!list.length) throw new NamePriceError('至少给一个名字');
    return Promise.all(list.map((n) => this.check(n)));
  }

  /** 报告页的地址 —— 给人看的完整报告在那儿。 */
  pageUrl(name: string): string {
    const root = this.baseUrl.replace(/\/api$/, '');
    return `${root}/${encodeURIComponent(String(name || '').trim())}`;
  }

  private async get(path: string): Promise<any> {
    const url = `${this.baseUrl}${path}${path.includes('?') ? '&' : '?'}lang=${this.lang}`;
    const ac = new AbortController();
    const timer = setTimeout(() => ac.abort(), this.timeout);
    try {
      const res = await this.fetchImpl(url, {
        headers: { accept: 'application/json' },
        signal: ac.signal,
      });
      const text = await res.text();
      let json: any = null;
      try {
        json = JSON.parse(text);
      } catch {
        throw new NamePriceError(`接口回的不是 JSON(${res.status})`, res.status);
      }
      if (!res.ok && (!json || json.ok !== false)) {
        throw new NamePriceError(`接口报了 ${res.status}`, res.status);
      }
      return json;
    } catch (e: any) {
      if (e instanceof NamePriceError) throw e;
      if (e?.name === 'AbortError') throw new NamePriceError('超时了', undefined, 'timeout');
      throw new NamePriceError(`连不上 ${url}:${e?.message || e}`);
    } finally {
      clearTimeout(timer);
    }
  }
}

export default NamePrice;
