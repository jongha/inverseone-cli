use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderValue, USER_AGENT};
use std::time::Duration;

use crate::model::{Index, Quote, SearchResult};

const CRUMB_URL: &str = "https://query2.finance.yahoo.com/v1/test/getcrumb";
const QUOTE_URL: &str = "https://query1.finance.yahoo.com/v7/finance/quote";
const SEARCH_URL: &str = "https://query1.finance.yahoo.com/v1/finance/search";

pub struct YahooClient {
    client: Client,
    crumb: String,
}

impl YahooClient {
    pub fn new() -> Result<Self, String> {
        let mut headers = HeaderMap::new();
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static(
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36"
            ),
        );

        let client = Client::builder()
            .cookie_store(true)
            .default_headers(headers)
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| format!("failed to create HTTP client: {e}"))?;

        // Visit Yahoo Finance to establish cookies
        client
            .get("https://finance.yahoo.com/")
            .send()
            .map_err(|e| format!("failed to reach Yahoo Finance: {e}"))?;

        // Fetch crumb
        let crumb = client
            .get(CRUMB_URL)
            .send()
            .map_err(|e| format!("failed to fetch crumb: {e}"))?
            .text()
            .map_err(|e| format!("failed to read crumb response: {e}"))?;

        if crumb.is_empty() || crumb.contains("<!DOCTYPE") {
            return Err("failed to obtain valid crumb from Yahoo Finance".into());
        }

        Ok(Self { client, crumb })
    }

    pub fn quote(&self, symbols: &[String]) -> Result<Vec<Quote>, String> {
        let symbols_param = symbols.join(",");
        let url = format!(
            "{}?symbols={}&crumb={}",
            QUOTE_URL, symbols_param, self.crumb
        );

        let resp: serde_json::Value = self
            .client
            .get(&url)
            .send()
            .map_err(|e| format!("quote request failed: {e}"))?
            .json()
            .map_err(|e| format!("failed to parse quote response: {e}"))?;

        let results = resp["quoteResponse"]["result"]
            .as_array()
            .cloned()
            .unwrap_or_default();

        let quotes: Vec<Quote> = results
            .iter()
            .filter_map(|item| {
                Some(Quote {
                    symbol: item["symbol"].as_str()?.to_string(),
                    name: item["shortName"].as_str().unwrap_or("").to_string(),
                    price: item["regularMarketPrice"].as_f64()?,
                    change: item["regularMarketChange"].as_f64().unwrap_or(0.0),
                    change_percent: item["regularMarketChangePercent"].as_f64().unwrap_or(0.0),
                    currency: item["currency"].as_str().unwrap_or("").to_string(),
                    market: item["fullExchangeName"].as_str().unwrap_or("").to_string(),
                })
            })
            .collect();

        Ok(quotes)
    }

    pub fn index(&self, codes: &[String]) -> Result<Vec<Index>, String> {
        // Convert index codes to Yahoo symbols
        let symbols: Vec<String> = codes.iter().map(|c| resolve_yahoo_index(c)).collect();
        let symbols_param = symbols.join(",");
        let url = format!(
            "{}?symbols={}&crumb={}",
            QUOTE_URL, symbols_param, self.crumb
        );

        let resp: serde_json::Value = self
            .client
            .get(&url)
            .send()
            .map_err(|e| format!("index request failed: {e}"))?
            .json()
            .map_err(|e| format!("failed to parse index response: {e}"))?;

        let results = resp["quoteResponse"]["result"]
            .as_array()
            .cloned()
            .unwrap_or_default();

        let indices: Vec<Index> = results
            .iter()
            .filter_map(|item| {
                Some(Index {
                    code: item["symbol"].as_str()?.to_string(),
                    name: item["shortName"].as_str().unwrap_or("").to_string(),
                    price: item["regularMarketPrice"].as_f64()?,
                    change: item["regularMarketChange"].as_f64().unwrap_or(0.0),
                    change_percent: item["regularMarketChangePercent"].as_f64().unwrap_or(0.0),
                    market: item["fullExchangeName"].as_str().unwrap_or("").to_string(),
                })
            })
            .collect();

        Ok(indices)
    }

    pub fn market(&self, codes: &[String]) -> Result<Vec<Index>, String> {
        // Yahoo can fetch FX and commodities as regular quotes
        let symbols: Vec<String> = codes.iter().map(|c| resolve_yahoo_market(c)).collect();
        let symbols_param = symbols.join(",");
        let url = format!(
            "{}?symbols={}&crumb={}",
            QUOTE_URL, symbols_param, self.crumb
        );

        let resp: serde_json::Value = self
            .client
            .get(&url)
            .send()
            .map_err(|e| format!("market request failed: {e}"))?
            .json()
            .map_err(|e| format!("failed to parse market response: {e}"))?;

        let results = resp["quoteResponse"]["result"]
            .as_array()
            .cloned()
            .unwrap_or_default();

        let indices: Vec<Index> = results
            .iter()
            .filter_map(|item| {
                Some(Index {
                    code: item["symbol"].as_str()?.to_string(),
                    name: item["shortName"].as_str().unwrap_or("").to_string(),
                    price: item["regularMarketPrice"].as_f64()?,
                    change: item["regularMarketChange"].as_f64().unwrap_or(0.0),
                    change_percent: item["regularMarketChangePercent"].as_f64().unwrap_or(0.0),
                    market: item["currency"].as_str().unwrap_or("").to_string(),
                })
            })
            .collect();

        Ok(indices)
    }

    pub fn search(&self, query: &str) -> Result<Vec<SearchResult>, String> {
        let url = format!(
            "{}?q={}&crumb={}",
            SEARCH_URL, query, self.crumb
        );

        let resp: serde_json::Value = self
            .client
            .get(&url)
            .send()
            .map_err(|e| format!("search request failed: {e}"))?
            .json()
            .map_err(|e| format!("failed to parse search response: {e}"))?;

        let items = resp["quotes"]
            .as_array()
            .cloned()
            .unwrap_or_default();

        let results: Vec<SearchResult> = items
            .iter()
            .filter_map(|item| {
                Some(SearchResult {
                    symbol: item["symbol"].as_str()?.to_string(),
                    name: item["shortname"].as_str().unwrap_or("").to_string(),
                    kind: item["quoteType"].as_str().unwrap_or("").to_string(),
                    exchange: item["exchange"].as_str().unwrap_or("").to_string(),
                })
            })
            .collect();

        Ok(results)
    }
}

fn resolve_yahoo_market(input: &str) -> String {
    match input.to_uppercase().as_str() {
        "USDKRW" | "USD" | "FX_USDKRW" => "USDKRW=X",
        "JPYKRW" | "JPY" | "FX_JPYKRW" => "JPYKRW=X",
        "EURKRW" | "EUR" | "FX_EURKRW" => "EURKRW=X",
        "CNYKRW" | "CNY" | "FX_CNYKRW" => "CNYKRW=X",
        "EURUSD" | "FX_EURUSD" => "EURUSD=X",
        "GBPUSD" | "GBP" | "FX_GBPUSD" => "GBPUSD=X",
        "USDJPY" | "FX_USDJPY" => "USDJPY=X",
        "DXY" | "USDX" | "DOLLAR" => "DX-Y.NYB",
        "WTI" | "OIL" | "CRUDE" | "OIL_CL" => "CL=F",
        "GOLD" | "GC" | "CMDT_GC" => "GC=F",
        "GASOLINE" | "GSL" | "OIL_GSL" => "RB=F",
        other => return other.to_string(),
    }
    .to_string()
}

fn resolve_yahoo_index(input: &str) -> String {
    match input.to_uppercase().as_str() {
        "KOSPI" => "^KS11",
        "KOSDAQ" => "^KQ11",
        "DJI" | "DOW" | ".DJI" => "^DJI",
        "SPX" | "SP500" | "S&P500" | ".SPX" => "^GSPC",
        "IXIC" | "NASDAQ" | "NDX" | ".IXIC" => "^IXIC",
        "N225" | "NIKKEI" | ".N225" => "^N225",
        "HSI" | "HANGSENG" | ".HSI" => "^HSI",
        "SSEC" | "SHANGHAI" | ".SSEC" => "000001.SS",
        "FTSE" | "FTSE100" | ".FTSE" => "^FTSE",
        "GDAXI" | "DAX" | ".GDAXI" => "^GDAXI",
        other => return other.to_string(),
    }
    .to_string()
}
