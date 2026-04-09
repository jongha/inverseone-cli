use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderValue, USER_AGENT};
use std::time::Duration;

use crate::model::{Index, Quote, SearchResult};

const DOMESTIC_API: &str = "https://m.stock.naver.com/api/stock";
const DOMESTIC_INDEX_API: &str = "https://m.stock.naver.com/api/index";
const GLOBAL_API: &str = "https://api.stock.naver.com/stock";
const GLOBAL_INDEX_API: &str = "https://api.stock.naver.com/index";
const MARKET_API: &str = "https://api.stock.naver.com/marketindex";
const SEARCH_API: &str = "https://ac.stock.naver.com/ac";

pub struct NaverClient {
    client: Client,
}

impl NaverClient {
    pub fn new() -> Result<Self, String> {
        let mut headers = HeaderMap::new();
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static(
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
            ),
        );

        let client = Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| format!("failed to create HTTP client: {e}"))?;

        Ok(Self { client })
    }

    pub fn quote(&self, symbols: &[String]) -> Result<Vec<Quote>, String> {
        let mut quotes = Vec::new();
        for symbol in symbols {
            match self.fetch_one(symbol) {
                Ok(Some(q)) => quotes.push(q),
                Ok(None) => {}
                Err(e) => eprintln!("warning: {symbol}: {e}"),
            }
        }
        Ok(quotes)
    }

    fn fetch_one(&self, symbol: &str) -> Result<Option<Quote>, String> {
        // Korean domestic stock (.KS, .KQ)
        if let Some(code) = symbol.strip_suffix(".KS").or_else(|| symbol.strip_suffix(".KQ")) {
            return self.fetch_domestic(code, symbol);
        }

        // Global stock with exchange suffix (.HK, .T, .L, etc.) — use reutersCode directly
        if symbol.contains('.') {
            return self.fetch_global(symbol, symbol);
        }

        // No suffix — assume US stock, try NASDAQ (.O) then NYSE (.N)
        for suffix in &[".O", ".N"] {
            let code = format!("{symbol}{suffix}");
            if let Ok(Some(q)) = self.fetch_global(&code, symbol) {
                return Ok(Some(q));
            }
        }
        Ok(None)
    }

    fn fetch_domestic(&self, code: &str, original: &str) -> Result<Option<Quote>, String> {
        let url = format!("{}/{}/basic", DOMESTIC_API, code);
        let resp: serde_json::Value = self
            .client
            .get(&url)
            .send()
            .map_err(|e| format!("naver request failed: {e}"))?
            .json()
            .map_err(|e| format!("failed to parse naver response: {e}"))?;

        let name = json_str(&resp, "stockName");
        if name.is_empty() {
            return Ok(None);
        }

        Ok(Some(Quote {
            symbol: original.to_string(),
            name,
            price: json_num(&resp, "closePrice"),
            change: json_num(&resp, "compareToPreviousClosePrice"),
            change_percent: json_num(&resp, "fluctuationsRatio"),
            currency: "KRW".to_string(),
            market: resp
                .pointer("/stockExchangeType/name")
                .and_then(|v| v.as_str())
                .unwrap_or("KRX")
                .to_string(),
        }))
    }

    fn fetch_global(&self, code: &str, original: &str) -> Result<Option<Quote>, String> {
        let url = format!("{}/{}/basic", GLOBAL_API, code);
        let resp: serde_json::Value = self
            .client
            .get(&url)
            .send()
            .map_err(|e| format!("naver request failed: {e}"))?
            .json()
            .map_err(|e| format!("failed to parse naver response: {e}"))?;

        let name = json_str(&resp, "stockName");
        if name.is_empty() {
            return Ok(None);
        }

        Ok(Some(Quote {
            symbol: original.to_string(),
            name,
            price: json_num(&resp, "closePrice"),
            change: json_num(&resp, "compareToPreviousClosePrice"),
            change_percent: json_num(&resp, "fluctuationsRatio"),
            currency: resp
                .pointer("/currencyType/name")
                .and_then(|v| v.as_str())
                .unwrap_or("USD")
                .to_string(),
            market: resp
                .pointer("/stockExchangeType/name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
        }))
    }

    pub fn index(&self, codes: &[String]) -> Result<Vec<Index>, String> {
        let mut indices = Vec::new();
        for code in codes {
            let naver_code = resolve_index_code(code);
            match self.fetch_index(&naver_code) {
                Ok(Some(idx)) => indices.push(idx),
                Ok(None) => eprintln!("warning: unknown index: {code}"),
                Err(e) => eprintln!("warning: {code}: {e}"),
            }
        }
        Ok(indices)
    }

    fn fetch_index(&self, code: &str) -> Result<Option<Index>, String> {
        let is_domestic = matches!(code, "KOSPI" | "KOSDAQ" | "KPI200");
        let url = if is_domestic {
            format!("{}/{}/basic", DOMESTIC_INDEX_API, code)
        } else {
            format!("{}/{}/basic", GLOBAL_INDEX_API, code)
        };

        let resp: serde_json::Value = self
            .client
            .get(&url)
            .send()
            .map_err(|e| format!("index request failed: {e}"))?
            .json()
            .map_err(|e| format!("failed to parse index response: {e}"))?;

        // Domestic uses "stockName", global uses "indexName"
        let name = json_str(&resp, "stockName");
        let name = if name.is_empty() {
            json_str(&resp, "indexName")
        } else {
            name
        };
        if name.is_empty() {
            return Ok(None);
        }

        let market = resp
            .pointer("/stockExchangeType/name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        Ok(Some(Index {
            code: code.to_string(),
            name: english_index_name(code).unwrap_or(name),
            price: json_num(&resp, "closePrice"),
            change: json_num(&resp, "compareToPreviousClosePrice"),
            change_percent: json_num(&resp, "fluctuationsRatio"),
            market,
        }))
    }

    pub fn search(&self, query: &str) -> Result<Vec<SearchResult>, String> {
        let url = format!("{}?q={}&target=stock", SEARCH_API, query);
        let resp: serde_json::Value = self
            .client
            .get(&url)
            .send()
            .map_err(|e| format!("naver search failed: {e}"))?
            .json()
            .map_err(|e| format!("failed to parse naver search: {e}"))?;

        let items = resp["items"]
            .as_array()
            .cloned()
            .unwrap_or_default();

        let results: Vec<SearchResult> = items
            .iter()
            .filter_map(|item| {
                let code = item["code"].as_str()?;
                let name = item["name"].as_str().unwrap_or("");
                let reuters = item["reutersCode"].as_str().unwrap_or("");
                let type_code = item["typeCode"].as_str().unwrap_or("");
                let type_name = item["typeName"].as_str().unwrap_or("");

                let symbol = match type_code {
                    "KOSPI" => format!("{code}.KS"),
                    "KOSDAQ" => format!("{code}.KQ"),
                    // US stocks: no suffix needed (quote handler tries .O/.N)
                    "NASDAQ" | "NYSE" | "AMEX" => code.to_string(),
                    // Other global: use reutersCode (e.g. 2812.HK, 164A.T)
                    _ if !reuters.is_empty() => reuters.to_string(),
                    _ => code.to_string(),
                };

                Some(SearchResult {
                    symbol,
                    name: name.to_string(),
                    kind: "Equity".to_string(),
                    exchange: type_name.to_string(),
                })
            })
            .collect();

        Ok(results)
    }

    pub fn market(&self, codes: &[String]) -> Result<Vec<Index>, String> {
        let mut results = Vec::new();

        // Separate exchange codes from commodity codes
        let mut fx_codes = Vec::new();
        let mut commodity_codes = Vec::new();
        for code in codes {
            let resolved = resolve_market_code(code);
            if resolved.starts_with("FX_") && resolved != "FX_USDX" {
                fx_codes.push((code.clone(), resolved));
            } else {
                commodity_codes.push((code.clone(), resolved));
            }
        }

        // Fetch exchange rates via JSON API
        for (original, naver_code) in &fx_codes {
            match self.fetch_exchange(naver_code) {
                Ok(Some(idx)) => results.push(idx),
                Ok(None) => eprintln!("warning: unknown market code: {original}"),
                Err(e) => eprintln!("warning: {original}: {e}"),
            }
        }

        // Fetch commodities by scraping the main page
        if !commodity_codes.is_empty() {
            match self.fetch_commodities(&commodity_codes) {
                Ok(items) => results.extend(items),
                Err(e) => eprintln!("warning: commodity fetch failed: {e}"),
            }
        }

        Ok(results)
    }

    fn fetch_exchange(&self, code: &str) -> Result<Option<Index>, String> {
        let url = format!("{}/exchange/{}", MARKET_API, code);

        let resp: serde_json::Value = self
            .client
            .get(&url)
            .send()
            .map_err(|e| format!("exchange request failed: {e}"))?
            .json()
            .map_err(|e| format!("failed to parse exchange response: {e}"))?;

        let info = &resp["exchangeInfo"];
        let reuters = json_str(info, "reutersCode");
        let name = json_str(info, "name");
        if name.is_empty() {
            return Ok(None);
        }

        Ok(Some(Index {
            code: reuters.clone(),
            name: english_market_name(&reuters).unwrap_or(name),
            price: json_num(info, "closePrice"),
            change: json_num(info, "fluctuations"),
            change_percent: json_num(info, "fluctuationsRatio"),
            market: json_str(info, "unit"),
        }))
    }

    fn fetch_commodities(
        &self,
        codes: &[(String, String)],
    ) -> Result<Vec<Index>, String> {
        let html = self
            .client
            .get("https://finance.naver.com/marketindex/")
            .send()
            .map_err(|e| format!("failed to fetch marketindex page: {e}"))?
            .text()
            .map_err(|e| format!("failed to read marketindex page: {e}"))?;

        let mut results = Vec::new();
        for (original, resolved) in codes {
            let css_class = match resolved.as_str() {
                "OIL_CL" => "head wti",
                "CMDT_GC" => "head gold_inter",
                "OIL_GSL" => "head gasoline",
                "GOLD_KR" => "head gold_domestic",
                "FX_USDX" => "head usd_idx",
                _ => {
                    eprintln!("warning: unknown commodity: {original}");
                    continue;
                }
            };

            if let Some(idx) = parse_commodity_section(&html, css_class, resolved) {
                results.push(idx);
            }
        }
        Ok(results)
    }
}

pub const DEFAULT_MARKET: &[&str] = &[
    "USDKRW", "JPYKRW", "EURKRW", "CNYKRW", "DXY", "WTI", "GOLD",
];

fn resolve_market_code(input: &str) -> String {
    match input.to_uppercase().as_str() {
        "USDKRW" | "USD" => "FX_USDKRW",
        "JPYKRW" | "JPY" => "FX_JPYKRW",
        "EURKRW" | "EUR" => "FX_EURKRW",
        "CNYKRW" | "CNY" => "FX_CNYKRW",
        "EURUSD" => "FX_EURUSD",
        "GBPUSD" | "GBP" => "FX_GBPUSD",
        "USDJPY" => "FX_USDJPY",
        "DXY" | "USDX" | "DOLLAR" => "FX_USDX",
        "WTI" | "OIL" | "CRUDE" => "OIL_CL",
        "GOLD" | "GC" => "CMDT_GC",
        "GASOLINE" | "GSL" => "OIL_GSL",
        other => return other.to_string(),
    }
    .to_string()
}

fn parse_commodity_section(html: &str, css_class: &str, code: &str) -> Option<Index> {
    let marker = format!("class=\"{}\"", css_class);
    let pos = html.find(&marker)?;
    let section = &html[pos..pos + 500.min(html.len() - pos)];

    // Use English name for known commodities, fallback to scraped name
    let scraped_name = extract_between(section, "<span class=\"blind\">", "</span>")?;
    let name = match code {
        "OIL_CL" => "WTI Crude Oil",
        "CMDT_GC" => "Gold",
        "OIL_GSL" => "Gasoline",
        "GOLD_KR" => "Gold (Domestic)",
        "FX_USDX" => "Dollar Index",
        _ => scraped_name,
    };

    // Determine direction from point_up/point_dn
    let is_down = section.contains("point_dn");

    // Extract value: <span class="value">NUM</span>
    let price_str = extract_between(section, "class=\"value\">", "</span>")?;
    let price = parse_number(&price_str);

    // Extract change: <span class="change">NUM</span>
    let change_str = extract_between(section, "class=\"change\">", "</span>").unwrap_or_default();
    let change_abs = parse_number(&change_str);
    let change = if is_down { -change_abs } else { change_abs };

    let change_percent = if price != 0.0 {
        ((change / (price - change)) * 100.0 * 100.0).round() / 100.0
    } else {
        0.0
    };

    Some(Index {
        code: code.to_string(),
        name: name.to_string(),
        price,
        change,
        change_percent,
        market: "USD".to_string(),
    })
}

fn extract_between<'a>(s: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let start_pos = s.find(start)? + start.len();
    let end_pos = s[start_pos..].find(end)? + start_pos;
    Some(s[start_pos..end_pos].trim())
}

fn parse_number(s: &str) -> f64 {
    s.replace([',', '+', '%'], "")
        .trim()
        .parse()
        .unwrap_or(0.0)
}

/// Default world indices shown when `inverseone index` is called with no arguments.
pub const DEFAULT_INDICES: &[&str] = &[
    "KOSPI", "KOSDAQ", ".DJI", ".INX", ".IXIC", ".N225", ".HSI", ".SSEC", ".FTSE", ".GDAXI",
];

/// Map user-friendly alias to Naver reutersCode.
fn resolve_index_code(input: &str) -> String {
    match input.to_uppercase().as_str() {
        "KOSPI" => "KOSPI",
        "KOSDAQ" => "KOSDAQ",
        "DJI" | "DOW" => ".DJI",
        "SPX" | "SP500" | "S&P500" | "INX" => ".INX",
        "IXIC" | "NASDAQ" | "NDX" => ".IXIC",
        "N225" | "NIKKEI" => ".N225",
        "HSI" | "HANGSENG" => ".HSI",
        "SSEC" | "SHANGHAI" => ".SSEC",
        "FTSE" | "FTSE100" => ".FTSE",
        "GDAXI" | "DAX" => ".GDAXI",
        other => return other.to_string(),
    }
    .to_string()
}

fn english_index_name(code: &str) -> Option<String> {
    let name = match code {
        "KOSPI" => "KOSPI",
        "KOSDAQ" => "KOSDAQ",
        ".DJI" => "Dow Jones Industrial",
        ".INX" => "S&P 500",
        ".IXIC" => "NASDAQ Composite",
        ".N225" => "Nikkei 225",
        ".HSI" => "Hang Seng",
        ".SSEC" => "Shanghai Composite",
        ".FTSE" => "FTSE 100",
        ".GDAXI" => "DAX",
        _ => return None,
    };
    Some(name.to_string())
}

fn english_market_name(code: &str) -> Option<String> {
    let name = match code {
        "FX_USDKRW" => "USD/KRW",
        "FX_JPYKRW" => "JPY/KRW (100 JPY)",
        "FX_EURKRW" => "EUR/KRW",
        "FX_CNYKRW" => "CNY/KRW",
        "FX_EURUSD" => "EUR/USD",
        "FX_GBPUSD" => "GBP/USD",
        "FX_USDJPY" => "USD/JPY",
        _ => return None,
    };
    Some(name.to_string())
}

/// Extract a string value from JSON, handling both string and number types.
fn json_str(v: &serde_json::Value, key: &str) -> String {
    match &v[key] {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

/// Extract a numeric value from JSON, handling both number and comma-formatted string types.
fn json_num(v: &serde_json::Value, key: &str) -> f64 {
    match &v[key] {
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0),
        serde_json::Value::String(s) => s
            .replace([',', '+', '%'], "")
            .trim()
            .parse()
            .unwrap_or(0.0),
        _ => 0.0,
    }
}
