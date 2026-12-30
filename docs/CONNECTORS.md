# Live connectors

Browser adapters in the evidence card:
- USBR RISE result API (Lake Mead elevation item 6123)
- USGS NWIS instantaneous values (Colorado River below Hoover Dam)
- Open-Meteo forecast precipitation near Hoover Dam
- ENTSO-E Transparency Platform (user token, one request, never stored)

Hardening: localStorage cache with provenance timestamp, 60-second
rate-limit guard, stale-cache fallback labelled as stale, offline
queue retaining failed requests with error/timestamp, and staging of
the latest RISE level for EnKF data assimilation. Live behaviour
depends on network/CORS/service availability and must be confirmed on
the user's device; failures are shown, not silently replaced.
