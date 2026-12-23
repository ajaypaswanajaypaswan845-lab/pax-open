# ADR-007: Copyright-Safe Public Hub, License Redlines & Isolated Private Import

- **Status**: Accepted (Updated in S1)
- **Decision**:
  1. **Public Scenario License Allowlist**: All public scenarios in `data/scenarios/` MUST declare `ContentLicense` (`PublicDomain`, `Cc0`, `CcBy`, or `Original`).
  2. **Map & Asset Source Allowlist**: Allowed data/asset sources are `nvkelso/natural-earth-vector` (Public Domain), `wmgeolab/geoBoundaries` (CC-BY), `aourednik/historical-basemaps`, `Azgaar/Fantasy-Map-Generator`, `lipis/flag-icons` (MIT), and `Azgaar/Armoria` (MIT + CC0).
  3. **Strict License Blocklist**:
     - **NO AGPL-3.0 code copying**: Never copy code from AGPL-3.0 repositories (e.g., `Open-Historia`, `OpenFrontIO`) into this MIT repository.
     - **NO GADM redistribution**: Never bundle GADM datasets due to commercial/redistribution restrictions.
  4. **Private Book/Novel Import**: Any future text/book import feature must remain strictly isolated to private, non-shareable user saves.
- **Rationale**: Preserves clean MIT commercial viability and eliminates IP/copyleft contamination.
