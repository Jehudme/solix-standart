# 05. JSON & Structured Data

> [!TIP]
> `solix.json.JsonValue` gives you a complete DOM parser, typed accessors, RFC 6901 JSON Pointer lookup, builders, and serializer without external dependencies.

## 1. Choosing Safe Accessors

When parsing untrusted or external JSON:
1. Parse the raw text with `JsonValue`.
2. Inspect the runtime kind using the DOM predicate methods (`is_object()`, `is_array()`, `is_string()`, `is_null()`, etc.) before extracting values.
3. Prefer JSON Pointer lookups when traversing nested documents, and remember to distinguish an explicit JSON `null` from a missing key.

> [!NOTE]
> Inside RFC 6901 JSON Pointers, `~` is escaped as `~0` and `/` is escaped as `~1`.

> [!WARNING]
> Always check predicates or key existence before reading a typed value from a `JsonValue` so malformed input does not throw unexpectedly.

See the full [`JsonValue` API Reference](../api/json/JsonValue.md) for every parser, builder, pointer, and serializer method with exact parameter details.
