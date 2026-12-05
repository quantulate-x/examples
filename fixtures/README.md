# Fixtures

The examples currently construct circuits with the typed QCI Rust API.

There is intentionally no JSON fixture format here: QCI JSON compatibility was explicitly excluded from the platform design. A stable human-readable fixture format or Cap'n Proto interchange schema should be introduced through the platform RFC/specification process before examples start depending on it.

When such a format is accepted, fixtures should include an explicit schema version and conformance tests against QCI validation.
