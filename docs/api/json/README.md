# `solix.json`

JSON validation, raw-string-backed DOM inspection, RFC 6901 JSON Pointer queries, fluent object/array builders, and serialization.

## Modules

| Module | Public Declarations | Summary |
| :--- | :--- | :--- |
| [`JsonValue`](JsonValue.md) | `JsonException`, `JsonValue`, `JsonObject`, `JsonArray` | Validated JSON parsing (`[E0332]`), RFC 6901 pointer traversal, type predicates, safe fallback getters, insertion-ordered `JsonObject`, `JsonArray`, and compact/pretty serialization. |

> [!TIP]
> Use `JsonValue::parse(...)` instead of `new JsonValue(...)` for untrusted input—only `parse` validates syntax and throws `JsonException`.
> When distinguishing JSON `null` from missing object keys, remember that `has("key")` returns `true` for `{"key": null}` and `false` only when the key is absent.
