# ignav

Minimal, typed Rust client for the [Ignav Flight Prices & Booking Links API](https://ignav.com).

Search one-way, round-trip, open-jaw, and multi-city flights, compare lowest fares across up to 31 departure dates, resolve airport IATA codes, and retrieve external airline booking links with minimal dependencies (`serde`, `serde_json`, and `ureq` with rustls).

- **Rust Guides:** [docs.page/gusgordon/ignav-rs](https://docs.page/gusgordon/ignav-rs)
- **Rustdoc API Reference:** [gusgordon.github.io/ignav-rs](https://gusgordon.github.io/ignav-rs/)
- **Ignav API Docs:** [Quickstart](https://ignav.com/docs/quickstart) · [API Reference](https://ignav.com/docs/api-reference) · [Pricing](https://ignav.com/pricing)

## Install

Add `ignav` to your `Cargo.toml`:

```toml
[dependencies]
ignav = { git = "https://github.com/gusgordon/ignav-rs", tag = "v0.1.0" }
```

Create a free Ignav account and API key following the [Ignav quickstart](https://ignav.com/docs/quickstart) (your first 1,000 requests are free; see [Ignav pricing](https://ignav.com/pricing) for graduated usage rates), then export `IGNAV_API_KEY`:

```sh
export IGNAV_API_KEY="your_api_key"
```

## Quickstart

```rust
use ignav::{BookingLinksRequest, IgnavClient, OneWayRequest};

fn main() -> Result<(), ignav::IgnavError> {
    let client = IgnavClient::from_env()?;

    // 1. Resolve airport codes
    let airports = client.search_airports("san fran", Some(5))?;
    println!("Top airport match: {} ({})", airports[0].code, airports[0].name);

    // 2. Search nonstop one-way flights
    let request = OneWayRequest {
        max_stops: Some(0),
        adults: Some(2),
        carry_on_bags: Some(2),
        ..OneWayRequest::new("SFO", "JFK", "2027-02-18")
    };
    let search = client.one_way(&request)?;

    // 3. Look up airline booking links for the cheapest itinerary
    if let Some(best) = search.itineraries.first() {
        println!(
            "{} {:.2} ({})",
            best.price.currency, best.price.amount, best.ignav_id
        );
        let links = client.booking_links(&BookingLinksRequest::by_id(&best.ignav_id))?;
        for link in links.all_links() {
            println!("{} -> {}", link.provider_name, link.url);
        }
    }
    Ok(())
}
```

## Supported Endpoints

Every public endpoint documented in the [Ignav API reference](https://ignav.com/docs/api-reference) is supported:

| Method | Endpoint | Purpose |
| --- | --- | --- |
| `client.health()` | `GET /api/health` | Unauthenticated liveness and release check |
| `client.search_airports(q, limit)` | `GET /api/airports` | Resolve city, country, or airport names to IATA codes |
| `client.one_way(&req)` | `POST /api/fares/one-way` | One-way fare search with stops, bags, time, and airline filters |
| `client.round_trip(&req)` | `POST /api/fares/round-trip` | Round-trip fare search with outbound and return legs |
| `client.search(&req)` | `POST /api/fares/search` | Flexible 1–4 leg search (one-way, round-trip, open-jaw, multi-city) |
| `client.cheapest_dates(&req)` | `POST /api/fares/cheapest-dates` | Compare lowest fares across up to 31 departure dates ([guide](https://ignav.com/docs/cheapest-dates)) |
| `client.booking_links(&req)` | `POST /api/fares/booking-links` | Fetch airline-direct or optional OTA checkout URLs ([guide](https://ignav.com/docs/booking-links)) |

## Multi-City Search & Fare Calendars

Use `cheapest_dates` to scan up to 31 departure dates in a single request, then query an exact date or multi-leg route with `search`:

```rust
use ignav::{CheapestDateStatus, CheapestDatesRequest, FareSearchRequest, IgnavClient, SearchLegInput};

fn example() -> Result<(), ignav::IgnavError> {
    let client = IgnavClient::from_env()?;

    // Scan a week of 7-day round trips
    let calendar = client.cheapest_dates(&CheapestDatesRequest {
        stay_days: Some(7),
        max_stops: Some(1),
        ..CheapestDatesRequest::new("NYC", "LON", "2027-03-01", "2027-03-07")
    })?;
    for day in calendar.dates.iter().filter(|d| d.status == CheapestDateStatus::Priced) {
        let price = day.price.as_ref().unwrap();
        println!("{} -> {} {:.2}", day.departure_date, price.currency, price.amount);
    }

    // Open-jaw search: SFO -> JFK, returning BOS -> SFO
    let open_jaw = client.search(&FareSearchRequest::from_legs(vec![
        SearchLegInput::new("SFO", "JFK", "2027-02-18"),
        SearchLegInput {
            max_stops: Some(0),
            ..SearchLegInput::new("BOS", "SFO", "2027-02-25")
        },
    ]))?;
    println!("Found {} open-jaw itineraries", open_jaw.itineraries.len());
    Ok(())
}
```

## Error Handling

All API errors normalize Ignav's `{"error": {"type", "code", "message", "field"}}` envelope into `IgnavError::Api` with helper methods matching the [Ignav error reference](https://ignav.com/docs/errors):

```rust
use ignav::{IgnavClient, IgnavError, OneWayRequest};

fn handle_errors(client: &IgnavClient) {
    let req = OneWayRequest::new("SFO", "JFK", "2027-02-18");
    if let Err(err) = client.one_way(&req) {
        if err.is_retryable() {
            // Safe to retry with backoff (424 unable_to_complete_request, 503, transport)
            eprintln!("Retryable error: {err}");
        } else if let IgnavError::Api { status, code, field, message, .. } = err {
            // Do not retry 400/401/402/403/404, 424 unsupported_search, or 429 spend caps
            eprintln!("HTTP {status} ({code:?}, field={field:?}): {message}");
        }
    }
}
```

## Testing

The test suite runs completely offline against a local `std::net::TcpListener` mock server and makes zero live network calls:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo doc --no-deps
```

## License

MIT — see [LICENSE](LICENSE).
