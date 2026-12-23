# Security & Copyright Policy

## Reporting Security Vulnerabilities

Do **not** open a public GitHub issue for security vulnerabilities (API key leakage, SSRF, SQL injection, path traversal). Report privately via GitHub Security Advisories.

## Secrets Hygiene

- Never commit `.env` files, LLM API keys, or GitHub Personal Access Tokens.
- User BYOK API keys must only be passed at runtime via headers/environment variables and must never appear in logs or traces.

## Copyright / DMCA Takedown Policy

Public scenarios in `data/scenarios/` must contain only public-domain historical facts/texts, CC-licensed materials, or original works. To request removal of infringing content, open an issue labeled `legal:takedown` with the exact file path and proof of ownership.
