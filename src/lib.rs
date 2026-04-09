pub mod model;
mod naver;
mod yahoo;

use model::{Index, Quote, SearchResult};

pub const DEFAULT_INDICES: &[&str] = naver::DEFAULT_INDICES;
pub const DEFAULT_MARKET: &[&str] = naver::DEFAULT_MARKET;

trait Provider {
    fn quote(&self, symbols: &[String]) -> Result<Vec<Quote>, String>;
    fn search(&self, query: &str) -> Result<Vec<SearchResult>, String>;
    fn index(&self, codes: &[String]) -> Result<Vec<Index>, String>;
    fn market(&self, codes: &[String]) -> Result<Vec<Index>, String>;
}

impl Provider for yahoo::YahooClient {
    fn quote(&self, symbols: &[String]) -> Result<Vec<Quote>, String> {
        self.quote(symbols)
    }
    fn search(&self, query: &str) -> Result<Vec<SearchResult>, String> {
        self.search(query)
    }
    fn index(&self, codes: &[String]) -> Result<Vec<Index>, String> {
        self.index(codes)
    }
    fn market(&self, codes: &[String]) -> Result<Vec<Index>, String> {
        self.market(codes)
    }
}

impl Provider for naver::NaverClient {
    fn quote(&self, symbols: &[String]) -> Result<Vec<Quote>, String> {
        self.quote(symbols)
    }
    fn search(&self, query: &str) -> Result<Vec<SearchResult>, String> {
        self.search(query)
    }
    fn index(&self, codes: &[String]) -> Result<Vec<Index>, String> {
        self.index(codes)
    }
    fn market(&self, codes: &[String]) -> Result<Vec<Index>, String> {
        self.market(codes)
    }
}

pub struct Client {
    inner: Box<dyn Provider>,
}

impl Client {
    /// Create a new client. Tries Yahoo Finance first, falls back to Naver Finance.
    pub fn new() -> Result<Self, String> {
        match yahoo::YahooClient::new() {
            Ok(c) => Ok(Self { inner: Box::new(c) }),
            Err(_) => {
                let c = naver::NaverClient::new()?;
                Ok(Self { inner: Box::new(c) })
            }
        }
    }

    pub fn quote(&self, symbols: &[String]) -> Result<Vec<Quote>, String> {
        self.inner.quote(symbols)
    }

    pub fn search(&self, query: &str) -> Result<Vec<SearchResult>, String> {
        self.inner.search(query)
    }

    pub fn index(&self, codes: &[String]) -> Result<Vec<Index>, String> {
        self.inner.index(codes)
    }

    pub fn market(&self, codes: &[String]) -> Result<Vec<Index>, String> {
        self.inner.market(codes)
    }
}
