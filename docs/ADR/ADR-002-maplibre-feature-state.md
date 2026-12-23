# ADR-002: MapLibre GL JS with Static Geometry & `setFeatureState` Diffs

- **Status**: Accepted
- **Decision**: Render strategic polygons with MapLibre GL JS (WebGL). Load GeoJSON geometry once into MapLibre's GPU source; never store geometry in React/Zustand state. Apply turn ownership/color/mode updates via `map.setFeatureState(...)`. Support `Projection::Mercator | Globe | Planar` in `pax-contracts`.
- **Rationale**: Eliminates main-thread re-serialization freezes and DOM thrashing while preserving future planar/fantasy map support.
