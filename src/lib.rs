//! Minimal, typed Rust client for the [Ignav Flight Prices & Booking Links API](https://ignav.com).
//!
//! Compare one-way, round-trip, open-jaw, and multi-city flight prices, scan up to 31 departure
//! dates with fare calendars, resolve IATA airport codes, and retrieve external airline booking
//! links.
//!
//! # Documentation & Resources
//!
//! - [Ignav Homepage](https://ignav.com)
//! - [API Quickstart](https://ignav.com/docs/quickstart)
//! - [API Reference](https://ignav.com/docs/api-reference)
//! - [Cheapest Dates Guide](https://ignav.com/docs/cheapest-dates)
//! - [Booking Links Guide](https://ignav.com/docs/booking-links)
//! - [Error Reference](https://ignav.com/docs/errors)
//! - [Pricing](https://ignav.com/pricing)
//! - [Rust SDK Guides](https://docs.page/gusgordon/ignav-rs)
//!
//! # Quickstart
//!
//! Set `IGNAV_API_KEY` in your environment and run a search:
//!
//! ```no_run
//! use ignav::{BookingLinksRequest, IgnavClient, OneWayRequest};
//!
//! fn main() -> Result<(), ignav::IgnavError> {
//!     let client = IgnavClient::from_env()?;
//!
//!     let req = OneWayRequest {
//!         max_stops: Some(0),
//!         ..OneWayRequest::new("SFO", "JFK", "2027-02-18")
//!     };
//!     let search = client.one_way(&req)?;
//!
//!     if let Some(first) = search.itineraries.first() {
//!         println!(
//!             "{} {:.2} (id: {})",
//!             first.price.currency, first.price.amount, first.ignav_id
//!         );
//!         let links = client.booking_links(&BookingLinksRequest::by_id(&first.ignav_id))?;
//!         for link in links.all_links() {
//!             println!("{} -> {}", link.provider_name, link.url);
//!         }
//!     }
//!     Ok(())
//! }
//! ```

mod client;
mod error;
mod types;

pub use client::{IgnavClient, DEFAULT_BASE_URL, DEFAULT_TIMEOUT};
pub use error::{ApiErrorDetail, IgnavError};
pub use types::{
    Airport, BaggageAllowance, BaggagePricing, BaggagePricingStatus, BookingItinerary,
    BookingLegDirection, BookingLink, BookingLinkSpecificity, BookingLinksRequest,
    BookingLinksResponse, BookingOption, BookingOptionsResponse, CabinClass, CheapestDate,
    CheapestDateStatus, CheapestDatesRequest, CheapestDatesResponse, DepartureDateRange,
    FareSearchRequest, FareSearchResponse, HealthResponse, Itinerary, Leg, OneWayRequest, Price,
    PriceStatus, ProviderType, RoundTripRequest, SearchBookingItinerary, SearchBookingOption,
    SearchBookingOptionsResponse, SearchItinerary, SearchLeg, SearchLegInput, SearchResponse,
    Segment, TimeRange,
};
