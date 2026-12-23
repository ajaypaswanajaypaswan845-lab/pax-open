# ADR-006: REST + Axum SSE Streaming with Idempotency Keys

- **Status**: Accepted
- **Decision**: Use REST + `axum::response::Sse` rather than WebSockets. Require `Idempotency-Key` headers and optimistic turn locks on `Jump Forward`.
- **Rationale**: Decisional-pause gameplay needs unidirectional server streaming; idempotency keys prevent double-charging tokens on retries or double-clicks.
