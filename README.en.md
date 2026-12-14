# nameprice

> A good idea starts with a good name. NamePrice tells you whether a name is usable and what it might be worth.
>
> **中文** — see [`README.md`](README.md).

Live: <https://x-cmd.com/nameprice/> · Command line, SDKs and an agent skill · MIT

**What this is**: a *reference*, not a verdict. Trademark law, registry rules and platform
policies are theirs; every report says where each answer came from.

## Install

Command line (Node 18+, no runtime dependencies):

```bash
npx nameprice zoom.us            # for humans
npx nameprice zoom.us --json     # for scripts and agents
npm i -g nameprice              # install it as a command
```

Rust:

```bash
cargo install nameprice
```

Same thing in two languages: the `nameprice` package on npm and the `nameprice` crate on crates.io.
Full details at <https://x-cmd.com/nameprice/cli>.

## As a library

```ts
import { NamePrice } from 'nameprice';

const np = new NamePrice();          // talks to the live API
const report = await np.check('zoom.us');

report.advice?.title;                // "avoid this name"
report.valuation.quality;            // name quality, 0–100
report.valuation.price;              // registration cost (a fact, not a market price)
report.trademark?.level;             // high / medium / low
```

```rust
use nameprice::NamePrice;

let np = NamePrice::new();
let report = np.check("zoom.us").await?;
println!("{:?}", report.advice.map(|a| a.title));
```

More in [`sdk-js/README.md`](sdk-js/README.md) and [`sdk-rust/README.md`](sdk-rust/README.md).

## For agents

`skills/nameprice/` is a [ClawHub](https://clawhub.ai)-format skill — drop it into your agent and
it will pull itself out whenever a name needs a check. It spells out when to use it, how to
use it (CLI / API / report page), what each section of the report means, and a few easy
mistakes to avoid (an empty price is not the same as free).

## What's in this repo

```
├── sdk-js/               npm package: SDK + command line
├── sdk-rust/             crates.io crate: SDK + command line
└── skills/nameprice/     the agent skill (ClawHub format)
```

The site itself — pages, Worker, scoring engine — lives in another repo:
`nameprice/nameprice-saas` (private).

## Test

```sh
cd sdk-js && npm test        # the npm package
cd sdk-rust && cargo test    # the Rust crate
```

## License

MIT.
