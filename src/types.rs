use serde::{Deserialize, Serialize};

/// Response from `GET /api/health`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthResponse {
    /// Always `true` when the API process is serving requests.
    pub ok: bool,
    /// Deployed release identifier.
    pub release: String,
}

/// Airport entry returned by `GET /api/airports`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Airport {
    /// 3-letter IATA airport code (for example `"SFO"`).
    pub code: String,
    /// Full airport name.
    pub name: String,
    /// City served by the airport.
    pub city: String,
    /// Country name.
    pub country: String,
}

/// Cabin class preference for fare searches and calendars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CabinClass {
    Economy,
    PremiumEconomy,
    Business,
    First,
}

/// Verification status of a quoted fare amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PriceStatus {
    Verified,
    Unverified,
}

/// Monetary fare amount and currency.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Price {
    pub amount: f64,
    pub currency: String,
    pub status: PriceStatus,
}

/// Per-adult baggage allowance reported on an itinerary, when available.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BaggageAllowance {
    #[serde(default)]
    pub carry_on: Option<u32>,
    #[serde(default)]
    pub checked: Option<u32>,
}

/// How requested baggage fees are reflected in a returned price.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaggagePricingStatus {
    Estimated,
    ReportedIncluded,
    Unknown,
}

/// Party-total baggage pricing metadata returned when `carry_on_bags` or `checked_bags` is requested.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaggagePricing {
    /// Requested party total of carry-on bags.
    pub carry_on_bags: u32,
    /// Requested party total of checked bags.
    pub checked_bags: u32,
    /// Whether bag fees are estimated in the price, reported included, or unknown.
    pub status: BaggagePricingStatus,
}

/// Inclusive airport-local hour bounds (`0..=23`); the full latest hour is included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TimeRange {
    /// Earliest departure hour (`0..=23`, origin airport local time).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earliest_hour: Option<u8>,
    /// Latest departure hour (`0..=23`, origin airport local time; full hour included).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_hour: Option<u8>,
    /// Earliest arrival hour (`0..=23`, destination airport local time).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrival_earliest_hour: Option<u8>,
    /// Latest arrival hour (`0..=23`, destination airport local time; full hour included).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrival_latest_hour: Option<u8>,
}

/// Individual flight segment inside a [`Leg`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Segment {
    #[serde(default)]
    pub marketing_carrier_code: Option<String>,
    #[serde(default)]
    pub flight_number: Option<String>,
    #[serde(default)]
    pub operating_carrier_name: Option<String>,
    pub departure_airport: String,
    pub departure_time_local: String,
    #[serde(default)]
    pub departure_timezone: Option<String>,
    #[serde(default)]
    pub departure_time_utc: Option<String>,
    pub arrival_airport: String,
    pub arrival_time_local: String,
    #[serde(default)]
    pub arrival_timezone: Option<String>,
    #[serde(default)]
    pub arrival_time_utc: Option<String>,
    pub duration_minutes: u32,
    #[serde(default)]
    pub aircraft: Option<String>,
}

/// Ordered sequence of flight segments for one direction or trip leg.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Leg {
    #[serde(default)]
    pub carrier: Option<String>,
    #[serde(default)]
    pub duration_minutes: Option<u32>,
    pub segments: Vec<Segment>,
}

/// Request body for `POST /api/fares/one-way`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OneWayRequest {
    /// 3-letter IATA origin airport or metro code (for example `"SFO"` or `"NYC"`).
    pub origin: String,
    /// 3-letter IATA destination airport or metro code (for example `"JFK"` or `"LON"`).
    pub destination: String,
    /// Departure date in `YYYY-MM-DD` format.
    pub departure_date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adults: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infants_in_seat: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infants_on_lap: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cabin_class: Option<CabinClass>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_stops: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked_bags: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carry_on_bags: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_price: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub departure_time_range: Option<TimeRange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub airlines_include: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub airlines_exclude: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_mixed_carriers: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_third_party: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
}

impl OneWayRequest {
    /// Creates a one-way fare search request with required route and departure date.
    pub fn new(
        origin: impl Into<String>,
        destination: impl Into<String>,
        departure_date: impl Into<String>,
    ) -> Self {
        Self {
            origin: origin.into(),
            destination: destination.into(),
            departure_date: departure_date.into(),
            adults: None,
            children: None,
            infants_in_seat: None,
            infants_on_lap: None,
            cabin_class: None,
            max_stops: None,
            checked_bags: None,
            carry_on_bags: None,
            max_price: None,
            departure_time_range: None,
            airlines_include: None,
            airlines_exclude: None,
            allow_mixed_carriers: None,
            allow_third_party: None,
            market: None,
        }
    }
}

/// Request body for `POST /api/fares/round-trip`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundTripRequest {
    /// 3-letter IATA origin airport or metro code.
    pub origin: String,
    /// 3-letter IATA destination airport or metro code.
    pub destination: String,
    /// Outbound departure date in `YYYY-MM-DD` format.
    pub departure_date: String,
    /// Inbound return date in `YYYY-MM-DD` format.
    pub return_date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adults: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infants_in_seat: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infants_on_lap: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cabin_class: Option<CabinClass>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_stops: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked_bags: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carry_on_bags: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_price: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub departure_time_range: Option<TimeRange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_time_range: Option<TimeRange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub airlines_include: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub airlines_exclude: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_mixed_carriers: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_third_party: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
}

impl RoundTripRequest {
    /// Creates a round-trip fare search request with required route and dates.
    pub fn new(
        origin: impl Into<String>,
        destination: impl Into<String>,
        departure_date: impl Into<String>,
        return_date: impl Into<String>,
    ) -> Self {
        Self {
            origin: origin.into(),
            destination: destination.into(),
            departure_date: departure_date.into(),
            return_date: return_date.into(),
            adults: None,
            children: None,
            infants_in_seat: None,
            infants_on_lap: None,
            cabin_class: None,
            max_stops: None,
            checked_bags: None,
            carry_on_bags: None,
            max_price: None,
            departure_time_range: None,
            return_time_range: None,
            airlines_include: None,
            airlines_exclude: None,
            allow_mixed_carriers: None,
            allow_third_party: None,
            market: None,
        }
    }
}

/// Itinerary returned by `POST /api/fares/one-way` and `POST /api/fares/round-trip`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Itinerary {
    pub price: Price,
    pub outbound: Leg,
    #[serde(default)]
    pub inbound: Option<Leg>,
    #[serde(default)]
    pub cabin_class: Option<String>,
    #[serde(default)]
    pub bags: Option<BaggageAllowance>,
    #[serde(default)]
    pub baggage_pricing: Option<BaggagePricing>,
    #[serde(default)]
    pub has_mixed_carriers: Option<bool>,
    /// Opaque itinerary handoff token for `POST /api/fares/booking-links`.
    pub ignav_id: String,
}

/// Response from `POST /api/fares/one-way` and `POST /api/fares/round-trip`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FareSearchResponse {
    pub origin: String,
    pub destination: String,
    pub departure_date: String,
    #[serde(default)]
    pub return_date: Option<String>,
    pub itineraries: Vec<Itinerary>,
    /// UTC timestamp when Ignav finished retrieving this result, or `None` when unknown.
    #[serde(default)]
    pub observed_at: Option<String>,
}

/// One ordered flight leg inside [`FareSearchRequest::legs`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchLegInput {
    pub origin: String,
    pub destination: String,
    pub departure_date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_stops: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub departure_time_range: Option<TimeRange>,
}

impl SearchLegInput {
    /// Creates a flight leg input for `POST /api/fares/search`.
    pub fn new(
        origin: impl Into<String>,
        destination: impl Into<String>,
        departure_date: impl Into<String>,
    ) -> Self {
        Self {
            origin: origin.into(),
            destination: destination.into(),
            departure_date: departure_date.into(),
            max_stops: None,
            departure_time_range: None,
        }
    }
}

/// Request body for `POST /api/fares/search` (one-way, round-trip, open-jaw, or multi-city).
///
/// Provide either `legs` (1 to 4 ordered legs) or top-level `origin`, `destination`,
/// `departure_date` (and optional `return_date`). Do not combine both.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FareSearchRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legs: Option<Vec<SearchLegInput>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub departure_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_stops: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub departure_time_range: Option<TimeRange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_time_range: Option<TimeRange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adults: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infants_in_seat: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infants_on_lap: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cabin_class: Option<CabinClass>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked_bags: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carry_on_bags: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_price: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub airlines_include: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub airlines_exclude: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_mixed_carriers: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_third_party: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
}

impl FareSearchRequest {
    /// Creates a multi-leg (open-jaw or multi-city) search request from 1 to 4 ordered legs.
    pub fn from_legs(legs: Vec<SearchLegInput>) -> Self {
        Self {
            legs: Some(legs),
            ..Self::default()
        }
    }

    /// Creates a one-way search request using top-level shorthand route fields.
    pub fn one_way(
        origin: impl Into<String>,
        destination: impl Into<String>,
        departure_date: impl Into<String>,
    ) -> Self {
        Self {
            origin: Some(origin.into()),
            destination: Some(destination.into()),
            departure_date: Some(departure_date.into()),
            ..Self::default()
        }
    }

    /// Creates a round-trip search request using top-level shorthand route fields.
    pub fn round_trip(
        origin: impl Into<String>,
        destination: impl Into<String>,
        departure_date: impl Into<String>,
        return_date: impl Into<String>,
    ) -> Self {
        Self {
            origin: Some(origin.into()),
            destination: Some(destination.into()),
            departure_date: Some(departure_date.into()),
            return_date: Some(return_date.into()),
            ..Self::default()
        }
    }
}

/// Echoed route leg metadata in [`SearchResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchLeg {
    pub origin: String,
    pub destination: String,
    pub departure_date: String,
}

/// Multi-leg itinerary returned by `POST /api/fares/search`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchItinerary {
    pub price: Price,
    pub legs: Vec<Leg>,
    #[serde(default)]
    pub cabin_class: Option<String>,
    #[serde(default)]
    pub bags: Option<BaggageAllowance>,
    #[serde(default)]
    pub baggage_pricing: Option<BaggagePricing>,
    #[serde(default)]
    pub has_mixed_carriers: Option<bool>,
    #[serde(default)]
    pub ignav_id: Option<String>,
}

/// Response from `POST /api/fares/search`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchResponse {
    pub legs: Vec<SearchLeg>,
    pub itineraries: Vec<SearchItinerary>,
    /// UTC timestamp when Ignav finished retrieving this result, or `None` when unknown.
    #[serde(default)]
    pub observed_at: Option<String>,
}

/// Inclusive departure date window (1 to 31 dates) for `POST /api/fares/cheapest-dates`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepartureDateRange {
    /// First departure date (`YYYY-MM-DD`).
    pub start: String,
    /// Last departure date (`YYYY-MM-DD`), inclusive.
    pub end: String,
}

impl DepartureDateRange {
    /// Creates an inclusive departure date range.
    pub fn new(start: impl Into<String>, end: impl Into<String>) -> Self {
        Self {
            start: start.into(),
            end: end.into(),
        }
    }
}

/// Request body for `POST /api/fares/cheapest-dates`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheapestDatesRequest {
    pub origin: String,
    pub destination: String,
    pub departure_date_range: DepartureDateRange,
    /// Omit for one-way calendars; set `0..=365` for round-trip stay length in days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stay_days: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adults: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infants_in_seat: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infants_on_lap: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cabin_class: Option<CabinClass>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_stops: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carry_on_bags: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked_bags: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_price: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub departure_time_range: Option<TimeRange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_time_range: Option<TimeRange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
}

impl CheapestDatesRequest {
    /// Creates a cheapest-dates fare calendar request spanning `start..=end`.
    pub fn new(
        origin: impl Into<String>,
        destination: impl Into<String>,
        start: impl Into<String>,
        end: impl Into<String>,
    ) -> Self {
        Self {
            origin: origin.into(),
            destination: destination.into(),
            departure_date_range: DepartureDateRange::new(start, end),
            stay_days: None,
            adults: None,
            children: None,
            infants_in_seat: None,
            infants_on_lap: None,
            cabin_class: None,
            max_stops: None,
            carry_on_bags: None,
            checked_bags: None,
            max_price: None,
            departure_time_range: None,
            return_time_range: None,
            market: None,
        }
    }
}

/// Whether a departure date in a cheapest-dates response had a qualifying fare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheapestDateStatus {
    Priced,
    NoPrice,
}

/// Single date entry in [`CheapestDatesResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheapestDate {
    pub departure_date: String,
    #[serde(default)]
    pub return_date: Option<String>,
    pub price: Option<Price>,
    pub status: CheapestDateStatus,
}

/// Response from `POST /api/fares/cheapest-dates`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheapestDatesResponse {
    pub origin: String,
    pub destination: String,
    pub dates: Vec<CheapestDate>,
    #[serde(default)]
    pub observed_at: Option<String>,
}

/// Request body for `POST /api/fares/booking-links`.
///
/// Use [`BookingLinksRequest::by_id`] with an `ignav_id` from a fare search (preferred),
/// or [`BookingLinksRequest::manual_one_way`] / [`BookingLinksRequest::manual_round_trip`]
/// for manual flight lookups.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BookingLinksRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignav_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub departure_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_carrier_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_flight_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_carrier_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_flight_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adults: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infants_in_seat: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infants_on_lap: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_third_party: Option<bool>,
}

impl BookingLinksRequest {
    /// Looks up booking links by opaque `ignav_id` returned from a fare search.
    pub fn by_id(ignav_id: impl Into<String>) -> Self {
        Self {
            ignav_id: Some(ignav_id.into()),
            ..Self::default()
        }
    }

    /// Creates a manual one-way booking link lookup by route, date, carrier, and flight number.
    pub fn manual_one_way(
        origin: impl Into<String>,
        destination: impl Into<String>,
        departure_date: impl Into<String>,
        outbound_carrier_code: impl Into<String>,
        outbound_flight_number: impl Into<String>,
    ) -> Self {
        Self {
            origin: Some(origin.into()),
            destination: Some(destination.into()),
            departure_date: Some(departure_date.into()),
            outbound_carrier_code: Some(outbound_carrier_code.into()),
            outbound_flight_number: Some(outbound_flight_number.into()),
            ..Self::default()
        }
    }

    /// Creates a manual round-trip booking link lookup.
    #[allow(clippy::too_many_arguments)]
    pub fn manual_round_trip(
        origin: impl Into<String>,
        destination: impl Into<String>,
        departure_date: impl Into<String>,
        outbound_carrier_code: impl Into<String>,
        outbound_flight_number: impl Into<String>,
        return_date: impl Into<String>,
        inbound_carrier_code: impl Into<String>,
        inbound_flight_number: impl Into<String>,
    ) -> Self {
        Self {
            return_date: Some(return_date.into()),
            inbound_carrier_code: Some(inbound_carrier_code.into()),
            inbound_flight_number: Some(inbound_flight_number.into()),
            ..Self::manual_one_way(
                origin,
                destination,
                departure_date,
                outbound_carrier_code,
                outbound_flight_number,
            )
        }
    }
}

/// Seller category of a booking link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderType {
    Airline,
    ThirdParty,
}

/// Whether a booking link preselects the exact flight or opens route/date search results.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookingLinkSpecificity {
    ExactFlight,
    SearchResults,
}

/// Individual booking URL offered by an airline or third-party agency.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BookingLink {
    pub provider_name: String,
    #[serde(default)]
    pub provider_type: Option<ProviderType>,
    #[serde(default)]
    pub specificity: Option<BookingLinkSpecificity>,
    #[serde(default)]
    pub fare_name: Option<String>,
    #[serde(default)]
    pub price: Option<Price>,
    #[serde(default)]
    pub baggage_pricing: Option<BaggagePricing>,
    pub url: String,
}

/// Direction label covered by a [`BookingOption`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookingLegDirection {
    Outbound,
    Inbound,
}

/// Itinerary details returned in [`BookingOptionsResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BookingItinerary {
    pub price: Price,
    pub outbound: Leg,
    #[serde(default)]
    pub inbound: Option<Leg>,
    #[serde(default)]
    pub cabin_class: Option<String>,
    #[serde(default)]
    pub bags: Option<BaggageAllowance>,
    #[serde(default)]
    pub baggage_pricing: Option<BaggagePricing>,
    #[serde(default)]
    pub has_mixed_carriers: Option<bool>,
}

/// Purchase option covering one or both directions in [`BookingOptionsResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BookingOption {
    pub legs: Vec<BookingLegDirection>,
    pub links: Vec<BookingLink>,
}

/// Booking-link response for one-way, round-trip, and manual lookups.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BookingOptionsResponse {
    pub itinerary: BookingItinerary,
    pub booking_options: Vec<BookingOption>,
}

/// Itinerary details returned in [`SearchBookingOptionsResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchBookingItinerary {
    pub price: Price,
    pub legs: Vec<Leg>,
    #[serde(default)]
    pub cabin_class: Option<String>,
    #[serde(default)]
    pub bags: Option<BaggageAllowance>,
    #[serde(default)]
    pub baggage_pricing: Option<BaggagePricing>,
    #[serde(default)]
    pub has_mixed_carriers: Option<bool>,
}

/// Purchase option covering zero-based `leg_indexes` in [`SearchBookingOptionsResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchBookingOption {
    pub leg_indexes: Vec<usize>,
    pub links: Vec<BookingLink>,
}

/// Booking-link response for flexible multi-leg (`/api/fares/search`) itinerary lookups.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchBookingOptionsResponse {
    pub itinerary: SearchBookingItinerary,
    pub booking_options: Vec<SearchBookingOption>,
}

/// Response from `POST /api/fares/booking-links`.
///
/// One-way, round-trip, and manual lookups return [`BookingLinksResponse::Standard`].
/// Lookups for itineraries from `POST /api/fares/search` return [`BookingLinksResponse::Search`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BookingLinksResponse {
    Standard(BookingOptionsResponse),
    Search(SearchBookingOptionsResponse),
}

impl BookingLinksResponse {
    /// Returns the itinerary-level quoted price regardless of response variant.
    pub fn price(&self) -> &Price {
        match self {
            Self::Standard(resp) => &resp.itinerary.price,
            Self::Search(resp) => &resp.itinerary.price,
        }
    }

    /// Returns all booking links flattened across all booking option groups.
    pub fn all_links(&self) -> Vec<&BookingLink> {
        match self {
            Self::Standard(resp) => resp
                .booking_options
                .iter()
                .flat_map(|opt| opt.links.iter())
                .collect(),
            Self::Search(resp) => resp
                .booking_options
                .iter()
                .flat_map(|opt| opt.links.iter())
                .collect(),
        }
    }

    /// Returns the standard one-way/round-trip response if this is [`Self::Standard`].
    pub fn as_standard(&self) -> Option<&BookingOptionsResponse> {
        match self {
            Self::Standard(resp) => Some(resp),
            Self::Search(_) => None,
        }
    }

    /// Returns the multi-leg search response if this is [`Self::Search`].
    pub fn as_search(&self) -> Option<&SearchBookingOptionsResponse> {
        match self {
            Self::Search(resp) => Some(resp),
            Self::Standard(_) => None,
        }
    }
}
