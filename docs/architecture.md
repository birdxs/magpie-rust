# Architecture

Kestrel runs as one process with one configured HTTP(S) upstream. It listens on
`127.0.0.1:8787` by default and logs the bound address to stderr.

1. `GET /healthz` and `HEAD /healthz` are served locally. The endpoint reports process liveness and makes no upstream request.
2. For proxy requests, Kestrel checks the request-body byte limit before forwarding. It tracks exact duplicates within a configurable window. Requests with `X-Kestrel-Task-Id` also draw from an in-memory request-count and input-byte budget scoped to the task ID and the client's credentials (`Authorization` and `x-api-key`).
3. Kestrel sends accepted requests to the configured upstream, preserving the client's `Authorization` and `x-api-key` and removing the Kestrel task header. Connection failures can be retried within the configured attempt limits. Upstream HTTP errors pass through.
4. SSE events retain their original byte order. An empty `tool_calls` completion or an upstream disconnect interrupts the response. Streaming responses are never retried after delivery starts.

The stderr JSON events report request admission and response usage. Logs omit
queries, bodies, authorization headers, raw task IDs, and model text. Kestrel
doesn't read secret files or send telemetry. Response bytes and any token
counts reported by the upstream are usage observations. Budget enforcement
uses request-body bytes and request counts.

All budget and duplicate state resets on restart. See the
[support matrix](support-matrix.md) for limits and the
[configuration reference](../README.md#configuration) for defaults.
