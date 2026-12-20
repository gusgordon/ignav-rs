use crate::error::IgnavError;
use crate::types::{
    Airport, BookingLinksRequest, BookingLinksResponse, CheapestDatesRequest,
    CheapestDatesResponse, FareSearchRequest, FareSearchResponse, HealthResponse, OneWayRequest,
    RoundTripRequest, SearchResponse,
};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::env;
use std::fmt;
use std::time::Duration;

/// Default Ignav API base URL.
pub const DEFAULT_BASE_URL: &str = "https://ignav.com";

/// Default request timeout (60 seconds).
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

const USER_AGENT: &str = concat!("ignav-rs/", env!("CARGO_PKG_VERSION"));

/// Synchronous HTTP client for the Ignav Flight Prices & Booking Links API.
#[derive(Clone)]
pub struct IgnavClient {
    api_key: Option<String>,
    base_url: String,
    timeout: Duration,
    agent: ureq::Agent,
}

impl fmt::Debug for IgnavClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IgnavClient")
            .field(
                "api_key",
                &self.api_key.as_ref().map(|_| "[REDACTED]"),
            )
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .finish()
    }
}

impl IgnavClient {
    /// Creates a client authenticated with the provided Ignav API key.
    ///
    /// Returns [`IgnavError::MissingApiKey`] if `api_key` is empty or whitespace-only.
    pub fn new(api_key: impl Into<String>) -> Result<Self, IgnavError> {
        let trimmed = api_key.into().trim().to_owned();
        if trimmed.is_empty() {
            return Err(IgnavError::MissingApiKey);
        }
        Ok(Self::build(Some(trimmed), DEFAULT_BASE_URL, DEFAULT_TIMEOUT))
    }

    /// Creates a client by reading the `IGNAV_API_KEY` environment variable.
    ///
    /// Returns [`IgnavError::MissingApiKey`] if `IGNAV_API_KEY` is unset or empty.
    pub fn from_env() -> Result<Self, IgnavError> {
        let key = env::var("IGNAV_API_KEY").map_err(|_| IgnavError::MissingApiKey)?;
        Self::new(key)
    }

    /// Creates an unauthenticated client suitable for calling [`Self::health`].
    ///
    /// Authenticated endpoints will return [`IgnavError::MissingApiKey`].
    pub fn unauthenticated() -> Self {
        Self::build(None, DEFAULT_BASE_URL, DEFAULT_TIMEOUT)
    }

    /// Overrides the API base URL (for example pointing at a local mock server in tests).
    ///
    /// Trailing slashes and a trailing `/api` suffix are normalized automatically.
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = normalize_base_url(&base_url.into());
        self
    }

    /// Overrides the overall HTTP request timeout.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self.agent = build_agent(timeout);
        self
    }

    /// Returns the normalized base URL configured on this client.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Checks API process liveness (`GET /api/health`).
    ///
    /// Unauthenticated and unmetered.
    pub fn health(&self) -> Result<HealthResponse, IgnavError> {
        let url = format!("{}/api/health", self.base_url);
        let req = self
            .agent
            .get(&url)
            .set("Accept", "application/json")
            .set("User-Agent", USER_AGENT);
        send_and_parse(req)
    }

    /// Resolves airport IATA codes by code, name, city, or country (`GET /api/airports`).
    ///
    /// `query` must be at least 2 characters. `limit` defaults to 10 on the server (max 20).
    pub fn search_airports(
        &self,
        query: &str,
        limit: Option<u8>,
    ) -> Result<Vec<Airport>, IgnavError> {
        let api_key = self.require_api_key()?;
        let url = format!("{}/api/airports", self.base_url);
        let mut req = self
            .agent
            .get(&url)
            .set("Accept", "application/json")
            .set("User-Agent", USER_AGENT)
            .set("X-Api-Key", api_key)
            .query("q", query);
        if let Some(lim) = limit {
            let lim_str = lim.to_string();
            req = req.query("limit", &lim_str);
        }
        send_and_parse(req)
    }

    /// Searches one-way flights (`POST /api/fares/one-way`).
    pub fn one_way(&self, request: &OneWayRequest) -> Result<FareSearchResponse, IgnavError> {
        self.post_json("/api/fares/one-way", request)
    }

    /// Searches round-trip flights (`POST /api/fares/round-trip`).
    pub fn round_trip(&self, request: &RoundTripRequest) -> Result<FareSearchResponse, IgnavError> {
        self.post_json("/api/fares/round-trip", request)
    }

    /// Searches 1 to 4 ordered flight legs (`POST /api/fares/search`).
    ///
    /// Supports one-way, round-trip, open-jaw, and multi-city trips.
    pub fn search(&self, request: &FareSearchRequest) -> Result<SearchResponse, IgnavError> {
        self.post_json("/api/fares/search", request)
    }

    /// Compares lowest fares across up to 31 departure dates (`POST /api/fares/cheapest-dates`).
    pub fn cheapest_dates(
        &self,
        request: &CheapestDatesRequest,
    ) -> Result<CheapestDatesResponse, IgnavError> {
        self.post_json("/api/fares/cheapest-dates", request)
    }

    /// Looks up airline-direct (and optionally third-party) booking links
    /// (`POST /api/fares/booking-links`).
    pub fn booking_links(
        &self,
        request: &BookingLinksRequest,
    ) -> Result<BookingLinksResponse, IgnavError> {
        self.post_json("/api/fares/booking-links", request)
    }

    fn build(api_key: Option<String>, base_url: &str, timeout: Duration) -> Self {
        Self {
            api_key,
            base_url: normalize_base_url(base_url),
            timeout,
            agent: build_agent(timeout),
        }
    }

    fn require_api_key(&self) -> Result<&str, IgnavError> {
        self.api_key.as_deref().ok_or(IgnavError::MissingApiKey)
    }

    fn post_json<Req: Serialize, Resp: DeserializeOwned>(
        &self,
        path: &str,
        body: &Req,
    ) -> Result<Resp, IgnavError> {
        let api_key = self.require_api_key()?;
        let payload = serde_json::to_string(body)?;
        let url = format!("{}{path}", self.base_url);
        let req = self
            .agent
            .post(&url)
            .set("Accept", "application/json")
            .set("Content-Type", "application/json")
            .set("User-Agent", USER_AGENT)
            .set("X-Api-Key", api_key);
        match req.send_string(&payload) {
            Ok(resp) => parse_ok_response(resp),
            Err(err) => Err(map_ureq_error(err)),
        }
    }
}

fn build_agent(timeout: Duration) -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(timeout).build()
}

fn normalize_base_url(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    trimmed
        .strip_suffix("/api")
        .unwrap_or(trimmed)
        .trim_end_matches('/')
        .to_owned()
}

fn send_and_parse<Resp: DeserializeOwned>(req: ureq::Request) -> Result<Resp, IgnavError> {
    match req.call() {
        Ok(resp) => parse_ok_response(resp),
        Err(err) => Err(map_ureq_error(err)),
    }
}

fn parse_ok_response<Resp: DeserializeOwned>(resp: ureq::Response) -> Result<Resp, IgnavError> {
    let body = resp
        .into_string()
        .map_err(|err| IgnavError::Transport(err.to_string()))?;
    Ok(serde_json::from_str(&body)?)
}

fn map_ureq_error(err: ureq::Error) -> IgnavError {
    match err {
        ureq::Error::Status(status, resp) => {
            let body = resp.into_string().unwrap_or_default();
            IgnavError::from_http_response(status, &body)
        }
        ureq::Error::Transport(transport) => IgnavError::Transport(transport.to_string()),
    }
}
