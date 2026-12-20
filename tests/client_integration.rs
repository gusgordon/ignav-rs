use ignav::{
    BaggagePricingStatus, BookingLegDirection, BookingLinkSpecificity, BookingLinksRequest,
    BookingLinksResponse, CabinClass, CheapestDateStatus, CheapestDatesRequest, FareSearchRequest,
    IgnavClient, IgnavError, OneWayRequest, PriceStatus, ProviderType, RoundTripRequest,
    SearchLegInput, TimeRange,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
struct CapturedRequest {
    method: String,
    target: String,
    headers: HashMap<String, String>,
    body: String,
}

struct MockResponse {
    status: u16,
    content_type: &'static str,
    body: String,
}

impl MockResponse {
    fn json(status: u16, body: Value) -> Self {
        Self {
            status,
            content_type: "application/json",
            body: body.to_string(),
        }
    }

    fn text(status: u16, body: impl Into<String>) -> Self {
        Self {
            status,
            content_type: "text/plain",
            body: body.into(),
        }
    }
}

struct MockServer {
    base_url: String,
    captured: Arc<Mutex<Vec<CapturedRequest>>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl MockServer {
    fn start<F>(expected_requests: usize, handler: F) -> Self
    where
        F: Fn(&CapturedRequest) -> MockResponse + Send + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock listener");
        let addr = listener.local_addr().expect("listener local addr");
        let captured = Arc::new(Mutex::new(Vec::new()));
        let captured_bg = Arc::clone(&captured);

        let handle = thread::spawn(move || {
            for _ in 0..expected_requests {
                let (mut stream, _) = listener.accept().expect("accept connection");
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .expect("set read timeout");

                let req = read_http_request(&mut stream);
                let resp = handler(&req);
                captured_bg.lock().unwrap().push(req);

                let reason = match resp.status {
                    200 => "OK",
                    400 => "Bad Request",
                    401 => "Unauthorized",
                    402 => "Payment Required",
                    403 => "Forbidden",
                    404 => "Not Found",
                    424 => "Failed Dependency",
                    429 => "Too Many Requests",
                    502 => "Bad Gateway",
                    503 => "Service Unavailable",
                    _ => "Status",
                };
                let raw = format!(
                    "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    resp.status,
                    reason,
                    resp.content_type,
                    resp.body.len(),
                    resp.body
                );
                stream.write_all(raw.as_bytes()).expect("write response");
                stream.flush().expect("flush response");
            }
        });

        Self {
            base_url: format!("http://{addr}"),
            captured,
            handle: Some(handle),
        }
    }

    fn requests(&self) -> Vec<CapturedRequest> {
        self.captured.lock().unwrap().clone()
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn read_http_request(stream: &mut std::net::TcpStream) -> CapturedRequest {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    reader.read_line(&mut request_line).expect("read request line");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_owned();
    let target = parts.next().unwrap_or_default().to_owned();

    let mut headers = HashMap::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).expect("read header line");
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some((name, value)) = trimmed.split_once(':') {
            headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_owned());
        }
    }

    let content_length: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut body_bytes = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body_bytes).expect("read request body");
    }
    let body = String::from_utf8(body_bytes).expect("utf-8 request body");

    CapturedRequest {
        method,
        target,
        headers,
        body,
    }
}

fn sample_segment(origin: &str, dest: &str, carrier: &str, flight_number: &str) -> Value {
    json!({
        "marketing_carrier_code": carrier,
        "flight_number": flight_number,
        "operating_carrier_name": "Example Air",
        "departure_airport": origin,
        "departure_time_local": "2027-02-18T08:15:00",
        "departure_timezone": "America/Los_Angeles",
        "departure_time_utc": "2027-02-18T16:15:00Z",
        "arrival_airport": dest,
        "arrival_time_local": "2027-02-18T16:45:00",
        "arrival_timezone": "America/New_York",
        "arrival_time_utc": "2027-02-18T21:45:00Z",
        "duration_minutes": 330,
        "aircraft": "Boeing 737 MAX 9"
    })
}

#[test]
fn health_endpoint_is_unauthenticated() {
    let server = MockServer::start(1, |req| {
        assert_eq!(req.method, "GET");
        assert_eq!(req.target, "/api/health");
        assert!(!req.headers.contains_key("x-api-key"));
        MockResponse::json(200, json!({"ok": true, "release": "2026.12.20-abc123"}))
    });

    let client = IgnavClient::unauthenticated().with_base_url(server.base_url.as_str());
    let health = client.health().expect("health response");
    assert!(health.ok);
    assert_eq!(health.release, "2026.12.20-abc123");
}

#[test]
fn search_airports_encodes_query_and_sends_api_key() {
    let server = MockServer::start(1, |req| {
        assert_eq!(req.method, "GET");
        assert_eq!(req.headers.get("x-api-key").map(String::as_str), Some("test_key_123"));
        assert!(req.target.starts_with("/api/airports?"));
        assert!(req.target.contains("q=san%20fran") || req.target.contains("q=san+fran"));
        assert!(req.target.contains("limit=5"));
        MockResponse::json(
            200,
            json!([
                {
                    "code": "SFO",
                    "name": "San Francisco International Airport",
                    "city": "San Francisco",
                    "country": "United States"
                }
            ]),
        )
    });

    let client = IgnavClient::new("test_key_123")
        .unwrap()
        .with_base_url(format!("{}/api/", server.base_url));
    let airports = client.search_airports("san fran", Some(5)).expect("airports");
    assert_eq!(airports.len(), 1);
    assert_eq!(airports[0].code, "SFO");
    assert_eq!(airports[0].city, "San Francisco");
}

#[test]
fn one_way_search_serializes_filters_and_parses_response() {
    let server = MockServer::start(1, |req| {
        assert_eq!(req.method, "POST");
        assert_eq!(req.target, "/api/fares/one-way");
        assert_eq!(req.headers.get("x-api-key").map(String::as_str), Some("sk_live_test"));
        assert_eq!(
            req.headers.get("content-type").map(String::as_str),
            Some("application/json")
        );

        let sent: Value = serde_json::from_str(&req.body).expect("json body");
        assert_eq!(sent["origin"], "SFO");
        assert_eq!(sent["destination"], "JFK");
        assert_eq!(sent["departure_date"], "2027-02-18");
        assert_eq!(sent["adults"], 2);
        assert_eq!(sent["cabin_class"], "premium_economy");
        assert_eq!(sent["max_stops"], 0);
        assert_eq!(sent["carry_on_bags"], 2);
        assert_eq!(sent["checked_bags"], 1);
        assert_eq!(sent["departure_time_range"]["earliest_hour"], 6);
        assert_eq!(sent["departure_time_range"]["latest_hour"], 12);
        assert_eq!(sent["airlines_include"], json!(["UA", "DL"]));
        assert_eq!(sent["allow_third_party"], false);
        assert!(sent.get("children").is_none());

        MockResponse::json(
            200,
            json!({
                "origin": "SFO",
                "destination": "JFK",
                "departure_date": "2027-02-18",
                "return_date": null,
                "observed_at": "2026-12-20T10:00:00Z",
                "itineraries": [
                    {
                        "price": {"amount": 498.5, "currency": "USD", "status": "verified"},
                        "outbound": {
                            "carrier": "UA",
                            "duration_minutes": 330,
                            "segments": [sample_segment("SFO", "JFK", "UA", "512")]
                        },
                        "inbound": null,
                        "cabin_class": "premium_economy",
                        "bags": {"carry_on": 1, "checked": 0},
                        "baggage_pricing": {
                            "carry_on_bags": 2,
                            "checked_bags": 1,
                            "status": "estimated"
                        },
                        "has_mixed_carriers": false,
                        "ignav_id": "itinerary_one_way_01"
                    }
                ]
            }),
        )
    });

    let client = IgnavClient::new("sk_live_test")
        .unwrap()
        .with_base_url(server.base_url.as_str());

    let req = OneWayRequest {
        adults: Some(2),
        cabin_class: Some(CabinClass::PremiumEconomy),
        max_stops: Some(0),
        carry_on_bags: Some(2),
        checked_bags: Some(1),
        departure_time_range: Some(TimeRange {
            earliest_hour: Some(6),
            latest_hour: Some(12),
            ..TimeRange::default()
        }),
        airlines_include: Some(vec!["UA".to_owned(), "DL".to_owned()]),
        allow_third_party: Some(false),
        ..OneWayRequest::new("SFO", "JFK", "2027-02-18")
    };

    let res = client.one_way(&req).expect("one-way response");
    assert_eq!(res.origin, "SFO");
    assert_eq!(res.observed_at.as_deref(), Some("2026-12-20T10:00:00Z"));
    assert_eq!(res.itineraries.len(), 1);
    let itin = &res.itineraries[0];
    assert_eq!(itin.price.amount, 498.5);
    assert_eq!(itin.price.status, PriceStatus::Verified);
    assert_eq!(itin.ignav_id, "itinerary_one_way_01");
    assert_eq!(
        itin.baggage_pricing.as_ref().map(|b| b.status),
        Some(BaggagePricingStatus::Estimated)
    );
    assert_eq!(itin.outbound.segments[0].flight_number.as_deref(), Some("512"));
}

#[test]
fn round_trip_search_parses_inbound_leg() {
    let server = MockServer::start(1, |req| {
        assert_eq!(req.method, "POST");
        assert_eq!(req.target, "/api/fares/round-trip");
        let sent: Value = serde_json::from_str(&req.body).unwrap();
        assert_eq!(sent["return_date"], "2027-02-25");
        assert_eq!(sent["return_time_range"]["arrival_latest_hour"], 21);

        MockResponse::json(
            200,
            json!({
                "origin": "SFO",
                "destination": "LHR",
                "departure_date": "2027-02-18",
                "return_date": "2027-02-25",
                "observed_at": "2026-12-20T10:05:00Z",
                "itineraries": [
                    {
                        "price": {"amount": 740.0, "currency": "USD", "status": "verified"},
                        "outbound": {
                            "carrier": "BA",
                            "duration_minutes": 620,
                            "segments": [sample_segment("SFO", "LHR", "BA", "286")]
                        },
                        "inbound": {
                            "carrier": "BA",
                            "duration_minutes": 655,
                            "segments": [sample_segment("LHR", "SFO", "BA", "285")]
                        },
                        "cabin_class": "economy",
                        "bags": {"carry_on": 1, "checked": 1},
                        "has_mixed_carriers": false,
                        "ignav_id": "itinerary_rt_01"
                    }
                ]
            }),
        )
    });

    let client = IgnavClient::new("sk_test")
        .unwrap()
        .with_base_url(server.base_url.as_str());

    let req = RoundTripRequest {
        return_time_range: Some(TimeRange {
            arrival_latest_hour: Some(21),
            ..TimeRange::default()
        }),
        ..RoundTripRequest::new("SFO", "LHR", "2027-02-18", "2027-02-25")
    };

    let res = client.round_trip(&req).expect("round-trip response");
    assert_eq!(res.return_date.as_deref(), Some("2027-02-25"));
    assert!(res.itineraries[0].inbound.is_some());
    assert_eq!(
        res.itineraries[0]
            .inbound
            .as_ref()
            .unwrap()
            .carrier
            .as_deref(),
        Some("BA")
    );
}

#[test]
fn flexible_search_supports_open_jaw_legs() {
    let server = MockServer::start(1, |req| {
        assert_eq!(req.method, "POST");
        assert_eq!(req.target, "/api/fares/search");
        let sent: Value = serde_json::from_str(&req.body).unwrap();
        assert_eq!(sent["legs"].as_array().unwrap().len(), 2);
        assert_eq!(sent["legs"][0]["origin"], "SFO");
        assert_eq!(sent["legs"][1]["origin"], "BOS");
        assert_eq!(sent["legs"][1]["max_stops"], 0);
        assert!(sent.get("origin").is_none());

        MockResponse::json(
            200,
            json!({
                "legs": [
                    {"origin": "SFO", "destination": "JFK", "departure_date": "2027-02-18"},
                    {"origin": "BOS", "destination": "SFO", "departure_date": "2027-02-25"}
                ],
                "observed_at": "2026-12-20T10:10:00Z",
                "itineraries": [
                    {
                        "price": {"amount": 412.0, "currency": "USD", "status": "verified"},
                        "legs": [
                            {
                                "carrier": "UA",
                                "duration_minutes": 330,
                                "segments": [sample_segment("SFO", "JFK", "UA", "101")]
                            },
                            {
                                "carrier": "UA",
                                "duration_minutes": 385,
                                "segments": [sample_segment("BOS", "SFO", "UA", "202")]
                            }
                        ],
                        "cabin_class": "economy",
                        "has_mixed_carriers": false,
                        "ignav_id": "search_open_jaw_01"
                    }
                ]
            }),
        )
    });

    let client = IgnavClient::new("sk_test")
        .unwrap()
        .with_base_url(server.base_url.as_str());

    let req = FareSearchRequest::from_legs(vec![
        SearchLegInput::new("SFO", "JFK", "2027-02-18"),
        SearchLegInput {
            max_stops: Some(0),
            ..SearchLegInput::new("BOS", "SFO", "2027-02-25")
        },
    ]);

    let res = client.search(&req).expect("search response");
    assert_eq!(res.legs.len(), 2);
    assert_eq!(res.itineraries[0].legs.len(), 2);
    assert_eq!(
        res.itineraries[0].ignav_id.as_deref(),
        Some("search_open_jaw_01")
    );
}

#[test]
fn cheapest_dates_parses_priced_and_no_price_days() {
    let server = MockServer::start(1, |req| {
        assert_eq!(req.method, "POST");
        assert_eq!(req.target, "/api/fares/cheapest-dates");
        let sent: Value = serde_json::from_str(&req.body).unwrap();
        assert_eq!(sent["departure_date_range"]["start"], "2027-02-18");
        assert_eq!(sent["departure_date_range"]["end"], "2027-02-20");
        assert_eq!(sent["stay_days"], 7);

        MockResponse::json(
            200,
            json!({
                "origin": "NYC",
                "destination": "LON",
                "observed_at": "2026-12-20T10:12:00Z",
                "dates": [
                    {
                        "departure_date": "2027-02-18",
                        "return_date": "2027-02-25",
                        "price": {"amount": 540.0, "currency": "USD", "status": "unverified"},
                        "status": "priced"
                    },
                    {
                        "departure_date": "2027-02-19",
                        "return_date": "2027-02-26",
                        "price": null,
                        "status": "no_price"
                    }
                ]
            }),
        )
    });

    let client = IgnavClient::new("sk_test")
        .unwrap()
        .with_base_url(server.base_url.as_str());

    let req = CheapestDatesRequest {
        stay_days: Some(7),
        max_stops: Some(1),
        ..CheapestDatesRequest::new("NYC", "LON", "2027-02-18", "2027-02-20")
    };

    let res = client.cheapest_dates(&req).expect("cheapest dates");
    assert_eq!(res.dates.len(), 2);
    assert_eq!(res.dates[0].status, CheapestDateStatus::Priced);
    assert_eq!(res.dates[0].price.as_ref().unwrap().amount, 540.0);
    assert_eq!(res.dates[0].price.as_ref().unwrap().status, PriceStatus::Unverified);
    assert_eq!(res.dates[1].status, CheapestDateStatus::NoPrice);
    assert!(res.dates[1].price.is_none());
}

#[test]
fn booking_links_supports_standard_search_and_manual_responses() {
    let server = MockServer::start(3, |req| {
        assert_eq!(req.method, "POST");
        assert_eq!(req.target, "/api/fares/booking-links");
        let sent: Value = serde_json::from_str(&req.body).unwrap();

        if sent.get("ignav_id").and_then(Value::as_str) == Some("itinerary_one_way_01") {
            MockResponse::json(
                200,
                json!({
                    "itinerary": {
                        "price": {"amount": 289.0, "currency": "USD", "status": "verified"},
                        "outbound": {
                            "carrier": "UA",
                            "duration_minutes": 330,
                            "segments": [sample_segment("SFO", "JFK", "UA", "512")]
                        },
                        "inbound": null,
                        "cabin_class": "economy",
                        "has_mixed_carriers": false
                    },
                    "booking_options": [
                        {
                            "legs": ["outbound"],
                            "links": [
                                {
                                    "provider_name": "United Airlines",
                                    "provider_type": "airline",
                                    "specificity": "exact_flight",
                                    "fare_name": "Economy",
                                    "price": {"amount": 289.0, "currency": "USD", "status": "verified"},
                                    "url": "https://www.united.com/example-checkout"
                                }
                            ]
                        }
                    ]
                }),
            )
        } else if sent.get("ignav_id").and_then(Value::as_str) == Some("search_open_jaw_01") {
            MockResponse::json(
                200,
                json!({
                    "itinerary": {
                        "price": {"amount": 412.0, "currency": "USD", "status": "verified"},
                        "legs": [
                            {
                                "carrier": "UA",
                                "duration_minutes": 330,
                                "segments": [sample_segment("SFO", "JFK", "UA", "101")]
                            },
                            {
                                "carrier": "UA",
                                "duration_minutes": 385,
                                "segments": [sample_segment("BOS", "SFO", "UA", "202")]
                            }
                        ],
                        "cabin_class": "economy",
                        "has_mixed_carriers": false
                    },
                    "booking_options": [
                        {
                            "leg_indexes": [0, 1],
                            "links": [
                                {
                                    "provider_name": "United Airlines",
                                    "provider_type": "airline",
                                    "specificity": "search_results",
                                    "url": "https://www.united.com/example-open-jaw"
                                }
                            ]
                        }
                    ]
                }),
            )
        } else {
            assert_eq!(sent["outbound_carrier_code"], "UA");
            assert_eq!(sent["inbound_flight_number"], "202");
            assert_eq!(sent["allow_third_party"], true);
            MockResponse::json(
                200,
                json!({
                    "itinerary": {
                        "price": {"amount": 0.0, "currency": "USD", "status": "unverified"},
                        "outbound": {"carrier": "UA", "duration_minutes": null, "segments": []},
                        "inbound": {"carrier": "UA", "duration_minutes": null, "segments": []}
                    },
                    "booking_options": [
                        {
                            "legs": ["outbound", "inbound"],
                            "links": [
                                {
                                    "provider_name": "Example OTA",
                                    "provider_type": "third_party",
                                    "specificity": "search_results",
                                    "url": "https://example-ota.test/book"
                                }
                            ]
                        }
                    ]
                }),
            )
        }
    });

    let client = IgnavClient::new("sk_test")
        .unwrap()
        .with_base_url(server.base_url.as_str());

    let standard = client
        .booking_links(&BookingLinksRequest::by_id("itinerary_one_way_01"))
        .expect("standard booking links");
    let std_resp = standard.as_standard().expect("standard variant");
    assert_eq!(std_resp.booking_options[0].legs, vec![BookingLegDirection::Outbound]);
    assert_eq!(
        std_resp.booking_options[0].links[0].provider_type,
        Some(ProviderType::Airline)
    );
    assert_eq!(
        std_resp.booking_options[0].links[0].specificity,
        Some(BookingLinkSpecificity::ExactFlight)
    );
    assert_eq!(standard.price().amount, 289.0);
    assert_eq!(standard.all_links().len(), 1);

    let multi = client
        .booking_links(&BookingLinksRequest::by_id("search_open_jaw_01"))
        .expect("search booking links");
    let search_resp = multi.as_search().expect("search variant");
    assert_eq!(search_resp.booking_options[0].leg_indexes, vec![0, 1]);
    assert_eq!(search_resp.itinerary.legs.len(), 2);

    let manual_req = BookingLinksRequest {
        allow_third_party: Some(true),
        ..BookingLinksRequest::manual_round_trip(
            "SFO",
            "JFK",
            "2027-02-18",
            "UA",
            "101",
            "2027-02-25",
            "UA",
            "202",
        )
    };
    let manual = client.booking_links(&manual_req).expect("manual booking links");
    assert!(matches!(manual, BookingLinksResponse::Standard(_)));
    assert_eq!(manual.price().status, PriceStatus::Unverified);
    assert_eq!(
        manual.all_links()[0].provider_type,
        Some(ProviderType::ThirdParty)
    );
    assert_eq!(server.requests().len(), 3);
}

#[test]
fn parses_all_api_error_statuses_and_retryability() {
    let cases = [
        (
            400,
            "invalid_request",
            "invalid_airport_code",
            "origin must be a supported 3-letter airport or metro IATA code.",
            Some("origin"),
            false,
        ),
        (401, "auth_error", "invalid_api_key", "Invalid API key.", None, false),
        (
            402,
            "billing_error",
            "payment_required",
            "Add a payment method to continue.",
            None,
            false,
        ),
        (
            403,
            "auth_error",
            "email_not_verified",
            "Verify your email address first.",
            None,
            false,
        ),
        (
            404,
            "not_found",
            "itinerary_not_found",
            "No usable booking links found.",
            None,
            false,
        ),
        (
            424,
            "upstream_error",
            "unable_to_complete_request",
            "Temporary upstream failure.",
            None,
            true,
        ),
        (
            424,
            "upstream_error",
            "unsupported_search",
            "Requested date is out of range.",
            Some("departure_date"),
            false,
        ),
        (
            429,
            "billing_error",
            "monthly_spend_limit_reached",
            "Monthly spend limit reached.",
            None,
            false,
        ),
        (
            503,
            "billing_error",
            "billing_period_unavailable",
            "Billing period temporarily unavailable.",
            None,
            true,
        ),
    ];

    for (status, err_type, code, message, field, expected_retryable) in cases {
        let server = MockServer::start(1, move |_| {
            MockResponse::json(
                status,
                json!({
                    "error": {
                        "type": err_type,
                        "code": code,
                        "message": message,
                        "field": field
                    }
                }),
            )
        });

        let client = IgnavClient::new("sk_test")
            .unwrap()
            .with_base_url(server.base_url.as_str());
        let err = client
            .one_way(&OneWayRequest::new("SFO", "JFK", "2027-02-18"))
            .unwrap_err();

        assert_eq!(err.status(), Some(status));
        assert_eq!(err.error_type(), Some(err_type));
        assert_eq!(err.code(), Some(code));
        assert_eq!(err.field(), field);
        assert_eq!(err.is_retryable(), expected_retryable, "status={status} code={code}");
        assert!(err.to_string().contains(code));
        assert!(err.to_string().contains(message));
    }

    // Non-JSON proxy error fallback
    let server = MockServer::start(1, |_| MockResponse::text(502, "Bad Gateway"));
    let client = IgnavClient::new("sk_test")
        .unwrap()
        .with_base_url(server.base_url.as_str());
    let err = client
        .one_way(&OneWayRequest::new("SFO", "JFK", "2027-02-18"))
        .unwrap_err();
    assert_eq!(err.status(), Some(502));
    assert_eq!(err.code(), None);
    assert!(err.to_string().contains("Bad Gateway"));
}

#[test]
fn client_key_validation_env_and_debug_redaction() {
    assert!(matches!(IgnavClient::new("   "), Err(IgnavError::MissingApiKey)));

    let unauth = IgnavClient::unauthenticated();
    assert!(matches!(
        unauth.search_airports("SFO", None),
        Err(IgnavError::MissingApiKey)
    ));

    let client = IgnavClient::new("sk_super_secret_value")
        .unwrap()
        .with_base_url("https://ignav.com/api/")
        .with_timeout(Duration::from_secs(15));
    assert_eq!(client.base_url(), "https://ignav.com");
    let debug = format!("{client:?}");
    assert!(!debug.contains("sk_super_secret_value"));
    assert!(debug.contains("[REDACTED]"));

    let prev = std::env::var("IGNAV_API_KEY").ok();
    std::env::remove_var("IGNAV_API_KEY");
    assert!(matches!(IgnavClient::from_env(), Err(IgnavError::MissingApiKey)));

    std::env::set_var("IGNAV_API_KEY", "sk_from_env_123");
    let from_env = IgnavClient::from_env().expect("client from env");
    assert_eq!(from_env.base_url(), "https://ignav.com");

    match prev {
        Some(v) => std::env::set_var("IGNAV_API_KEY", v),
        None => std::env::remove_var("IGNAV_API_KEY"),
    }
}
