\# Quarantine — Old P2 Pre-P1 (sandbox prototype)



\## Status

\- This material is quarantined.

\- No code from this set is merged into Core.

\- Purpose: record what exists, why it is out-of-scope, and what could be reused later in a dedicated sandbox/profile repository.



\## Inventory (as provided)

\### sandbox/Dockerfile

\- Python 3.12 slim image

\- Installs: fastapi, uvicorn, pydantic, httpx

\- Runs: uvicorn sandbox.agent\_app:app



\### sandbox/docker-compose.yml

\- Two services (agent\_a, agent\_b)

\- Exposes ports 8001/8002

\- Uses env vars AGENT\_ID and PEER\_INBOX\_URL

\- Mounts volumes + logs folder



\### src/iacp\_core/protocol.py

\- Pydantic Message model with:

&nbsp; - message\_id (UUID default)

&nbsp; - ts (UTC timestamp default)

&nbsp; - sender/receiver/intent/payload



\### sandbox/agent\_app.py

\- FastAPI app implementing:

&nbsp; - /health, /caps, /handshake, /send, /inbox

&nbsp; - defaults assignment (uuid, timestamp, version, headers trace-id)

&nbsp; - audit logging to JSONL (disk IO)

&nbsp; - peer calls via httpx (network IO)

&nbsp; - intent router: ping/echo/whoami/caps + error



\## Why it is out-of-scope for Core (mechanical)

\- Uses stateful defaults (uuid/timestamp), and mutates message by filling missing fields.

\- Performs IO (disk logs) and network calls (httpx).

\- Implements semantics (intents, routing, capability negotiation).

\- Implements transport (HTTP API), which belongs to Profiles/sandbox, not Core.



\## Potential reuse (non-Core)

\- Candidate material for a separate sandbox repo or a Profile implementation:

&nbsp; - agent harness + docker-compose

&nbsp; - HTTP transport adapter

&nbsp; - logging/audit instrumentation

\- Any reuse must remain explicitly outside Core validator.



\## Risks if reused incorrectly

\- Leakage of “smart behavior” (defaulting, coercion, inference) into Core.

\- Hidden correlation (trace-id propagation, reply\_to linkage).

\- Non-determinism (timestamps/UUIDs).



