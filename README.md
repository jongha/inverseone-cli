# inverseone

```
  _                                                
 (_)_ ____   _____ _ __ ___  ___  ___  _ __   ___  
 | | '_ \ \ / / _ \ '__/ __|/ _ \/ _ \| '_ \ / _ \ 
 | | | | \ V /  __/ |  \__ \  __/ (_) | | | |  __/ 
 |_|_| |_|\_/ \___|_|  |___/\___|\___/|_| |_|\___| 
                                                     
    market data for contrarian minds
```

> Stock quotes, world indices, FX rates and commodities — all from your terminal.

No API key. No config file. Just install and go.

```
$ inverseone quote AAPL 005930.KS

[
  {
    "symbol": "AAPL",
    "name": "애플",
    "price": 258.9,
    "change": 5.4,
    "change_percent": 2.13,
    "currency": "USD",
    "market": "NASDAQ"
  },
  {
    "symbol": "005930.KS",
    "name": "삼성전자",
    "price": 203500.0,
    "change": -7000.0,
    "change_percent": -3.33,
    "currency": "KRW",
    "market": "KOSPI"
  }
]
```

## Install

```sh
cargo install inverseone
```

Or build from source:

```sh
git clone https://github.com/jongha/inverseone-cli.git
cd inverseone-cli
cargo install --path .
```

## Commands

### `quote` — Stock prices

Query one or more stocks at once. Supports both Korean (KRX) and global markets.

```sh
inverseone quote AAPL                # Apple (NASDAQ)
inverseone quote 005930.KS           # Samsung Electronics (KOSPI)
inverseone quote AAPL MSFT GOOGL     # multiple symbols
inverseone quote 005930.KS 000660.KS # multiple KRX stocks
```

### `search` — Find symbols

Don't know the symbol? Search by company name in English or Korean.

```sh
$ inverseone search 삼성전자

[
  {
    "symbol": "005930.KS",
    "name": "삼성전자",
    "type": "Equity",
    "exchange": "코스피"
  },
  {
    "symbol": "005935.KS",
    "name": "삼성전자우",
    "type": "Equity",
    "exchange": "코스피"
  }
]
```

Search results return symbols ready to use with `inverseone quote`.

### `index` — World market indices

```sh
inverseone index                   # all major indices
inverseone index KOSPI DJI SPX     # pick specific ones
```

```
$ inverseone index

[
  { "code": "KOSPI",  "name": "KOSPI",                "price": 5801.91,  "change": -70.43,   "change_percent": -1.2  },
  { "code": "KOSDAQ", "name": "KOSDAQ",               "price": 1075.02,  "change": -14.83,   "change_percent": -1.36 },
  { "code": ".DJI",   "name": "Dow Jones Industrial", "price": 47909.92, "change": 1325.46,  "change_percent": 2.85  },
  { "code": ".INX",   "name": "S&P 500",              "price": 6782.81,  "change": 165.96,   "change_percent": 2.51  },
  { "code": ".IXIC",  "name": "NASDAQ Composite",     "price": 22635.0,  "change": 617.15,   "change_percent": 2.8   },
  { "code": ".N225",  "name": "Nikkei 225",           "price": 55926.9,  "change": -381.52,  "change_percent": -0.68 },
  { "code": ".HSI",   "name": "Hang Seng",            "price": 25678.94, "change": -214.08,  "change_percent": -0.83 },
  { "code": ".SSEC",  "name": "Shanghai Composite",   "price": 3963.97,  "change": -31.02,   "change_percent": -0.78 },
  { "code": ".FTSE",  "name": "FTSE 100",             "price": 10608.88, "change": 260.09,   "change_percent": 2.51  },
  { "code": ".GDAXI", "name": "DAX",                  "price": 24080.63, "change": 1159.04,  "change_percent": 5.06  }
]
```

| Alias | Index |
|-------|-------|
| `KOSPI` | KOSPI Composite |
| `KOSDAQ` | KOSDAQ Composite |
| `DJI`, `DOW` | Dow Jones Industrial |
| `SPX`, `SP500` | S&P 500 |
| `IXIC`, `NASDAQ` | NASDAQ Composite |
| `N225`, `NIKKEI` | Nikkei 225 |
| `HSI`, `HANGSENG` | Hang Seng |
| `SSEC`, `SHANGHAI` | Shanghai Composite |
| `FTSE` | FTSE 100 |
| `DAX`, `GDAXI` | DAX |

### `market` — Exchange rates & commodities

```sh
inverseone market                     # show defaults
inverseone market USDKRW GOLD WTI    # pick specific ones
```

```
$ inverseone market

[
  { "code": "FX_USDKRW", "name": "USD/KRW",           "price": 1482.3,  "change": 1.3,    "change_percent": 0.09   },
  { "code": "FX_JPYKRW", "name": "JPY/KRW (100 JPY)", "price": 933.26,  "change": -0.65,  "change_percent": -0.07  },
  { "code": "FX_EURKRW", "name": "EUR/KRW",           "price": 1728.44, "change": 1.22,   "change_percent": 0.07   },
  { "code": "FX_CNYKRW", "name": "CNY/KRW",           "price": 216.84,  "change": 0.08,   "change_percent": 0.04   },
  { "code": "FX_USDX",   "name": "Dollar Index",      "price": 98.92,   "change": -0.76,  "change_percent": -0.76  },
  { "code": "OIL_CL",    "name": "WTI Crude Oil",     "price": 94.41,   "change": -18.54, "change_percent": -16.41 },
  { "code": "CMDT_GC",   "name": "Gold",              "price": 4777.2,  "change": 92.5,   "change_percent": 1.97   }
]
```

| Alias | Item |
|-------|------|
| `USDKRW`, `USD` | US Dollar / Korean Won |
| `JPYKRW`, `JPY` | Japanese Yen / Korean Won |
| `EURKRW`, `EUR` | Euro / Korean Won |
| `CNYKRW`, `CNY` | Chinese Yuan / Korean Won |
| `EURUSD` | Euro / US Dollar |
| `GBPUSD`, `GBP` | British Pound / US Dollar |
| `USDJPY` | US Dollar / Japanese Yen |
| `DXY`, `DOLLAR` | US Dollar Index |
| `WTI`, `OIL` | WTI Crude Oil |
| `GOLD`, `GC` | Gold |
| `GASOLINE`, `GSL` | Gasoline |

## Use as a library

Add to your `Cargo.toml`:

```toml
[dependencies]
inverseone = "0.1"
```

```rust
use inverseone::Client;

fn main() -> Result<(), String> {
    let client = Client::new()?;

    // Stock quotes
    let quotes = client.quote(&["AAPL".into(), "005930.KS".into()])?;
    for q in &quotes {
        println!("{}: ${} ({:+.2}%)", q.symbol, q.price, q.change_percent);
    }

    // World indices
    let indices = client.index(&["KOSPI".into(), "DJI".into()])?;
    for idx in &indices {
        println!("{}: {} ({:+.2}%)", idx.name, idx.price, idx.change_percent);
    }

    // FX & commodities
    let market = client.market(&["USDKRW".into(), "GOLD".into()])?;
    for m in &market {
        println!("{}: {} ({:+.2}%)", m.name, m.price, m.change_percent);
    }

    Ok(())
}
```

All JSON output is structured — pipe it to `jq`, feed it to scripts, or deserialize it in your own tools.

## How it works

inverseone fetches live data from Yahoo Finance. If Yahoo is unreachable (e.g. network restrictions in some regions), it automatically falls back to Naver Finance. No configuration needed.

## Links

- [inverseone.com](https://inverseone.com)
- [GitHub](https://github.com/jongha/inverseone-cli)
- [crates.io](https://crates.io/crates/inverseone)

## License

[MIT](LICENSE)
