# `JsonValue`

> [!NOTE]
> Package: `solix.json` · Source: `src/json/JsonValue.slx`

## Overview

`src/json/JsonValue.slx` provides the entire `solix.json` JSON API through four public classes:

- [`JsonException`](JsonValue.md#class-jsonexception) — exception thrown on invalid or null JSON syntax during parsing.
- [`JsonValue`](JsonValue.md#class-jsonvalue) — raw-JSON-backed DOM node supporting validation (`parse`), RFC 6901 JSON Pointer queries (`query`), keyed/indexed access (`get`, `has`), type inspection, decoding, fallback getters, and serialization (`stringify`).
- [`JsonObject`](JsonValue.md#class-jsonobject) — mutable, insertion-ordered fluent object builder backed by `HashMap<String, JsonValue>` and `List<String>`.
- [`JsonArray`](JsonValue.md#class-jsonarray) — mutable fluent array builder backed by `List<JsonValue>`.

### Representation & Validation Model

- `JsonValue` holds the serialized JSON text directly in its public `raw_json` field (`String`) and delegates parsing, pointer traversal, type inspection, key extraction, string escaping/unescaping, and pretty-printing to native runtime helpers.
- There are no OS resources, streams, or close semantics—all types are purely in-memory values.
- **Constructors vs. `parse()`:** `new JsonValue(raw)` stores `raw` **without** validating syntax (coercing `null` to `"null"`). Always use `JsonValue::parse(...)` for untrusted input.
- Builders (`JsonObject`, `JsonArray`) serialize with `StringBuilder` and re-parse through `JsonValue::parse(...)` inside `to_json_value()` (and therefore `stringify()`).

### `null` vs. Missing Keys

> [!WARNING]
> Distinguish **JSON `null`** from a **missing key** carefully:
> - On `{"a": null}`, `val.get("a")` returns a **non-null** `JsonValue` whose `is_null()` is `true`, so `val.has("a")` returns **`true`**.
> - On `{"b": 1}`, `val.get("a")` returns Solix **`null`**, so `val.has("a")` returns **`false`**.
> - Fallback getters (`get_string_or`, `get_int64_or`, `get_float64_or`, `get_bool_or`) return the fallback both when a key is **missing** and when its value has a **different JSON type** (including JSON `null`).

### JSON Pointer Escaping (RFC 6901)

> [!TIP]
> - `get(string key)` / `get(String key)` automatically escape `~` as `~0` and `/` as `~1` before delegating to `query("/" + escaped_key)`.
> - `query(pointer_path)` passes `pointer_path` straight to the native RFC 6901 engine—when calling `query` directly on keys containing `~` or `/`, escape them manually (`~` → `~0`, `/` → `~1`).

---

## Class `JsonException`

```solix
public class JsonException extends Exception
```

Exception thrown when `JsonValue::parse(...)` encounters a `null` input or invalid JSON syntax (error code `[E0332]`).

### Constructors

| Constructor | Behavior |
| :--- | :--- |
| `public JsonException()` | Initializes with default message `"JSON error"`. |
| `public JsonException(string message)` | Initializes with `message`. |
| `public JsonException(String message)` | Initializes with `message.data`, or `""` if `message == null`. |

---

## Class `JsonValue`

```solix
public class JsonValue
```

### Fields

#### `raw_json`

```solix
public String raw_json;
```

Underlying JSON text represented by this value. Initialized to `"null"` if `null` is passed to the constructors.

### Constructors

#### `JsonValue(string raw)`
#### `JsonValue(String raw)`

Stores `raw` directly without running syntax validation. If `raw` is `null`, stores `new String("null")`.

> [!WARNING]
> Do not pass unvalidated user input directly to `new JsonValue(...)`. Prefer `JsonValue::parse(...)`, which validates syntax and throws `JsonException` (`[E0332]`) on malformed JSON.

---

### Static Parsing & Encoding Methods

#### `parse(string json_text)`
#### `parse(String json_text)`

```solix
public static JsonValue parse(string json_text)
public static JsonValue parse(String json_text)
```

Validates `json_text` with `native_parse_and_validate` and returns a `JsonValue` wrapping it.

- **Returns:** Validated `JsonValue`.
- **Throws:** `JsonException` with `[E0332]` if `json_text` is `null`, `json_text.data == null`, or validation fails. (The `string` overload wraps `null` as `""`, which fails syntax validation and still throws `[E0332]`.)

#### `encode_json_string(string raw_text)`

```solix
public static String encode_json_string(string raw_text)
```

Encodes `raw_text` as a JSON-quoted, properly escaped string literal via `native_encode_string`. If `raw_text` is `null`, encodes `""`.

---

### Serialization

#### `stringify()`
#### `stringify(bool pretty)`

```solix
public String stringify()
public String stringify(bool pretty)
```

Formats `raw_json` using `native_stringify`.

- **Parameters:**
  - `pretty` — When `true`, outputs indented human-readable JSON; default `false` emits compact JSON.
- **Returns:** Formatted JSON `String`. Returns `"null"` if `raw_json == null || raw_json.data == null`.

---

### Navigation & Membership

#### `query(string pointer_path)`
#### `query(String pointer_path)`

```solix
public JsonValue query(string pointer_path)
public JsonValue query(String pointer_path)
```

Evaluates an RFC 6901 JSON Pointer against this value via `native_pointer_query`.

- **Parameters:**
  - `pointer_path` — Pointer string (e.g., `"/users/0/name"`). Caller is responsible for escaping `~` as `~0` and `/` as `~1`.
- **Returns:** Matching `JsonValue`, or Solix `null` if `pointer_path` is `null`, `raw_json` is `null`, or the path does not resolve.

#### `get(string key)`
#### `get(String key)`

```solix
public JsonValue get(string key)
public JsonValue get(String key)
```

Looks up an object member by `key`, escaping `~` → `~0` and `/` → `~1` and calling `query("/" + escaped_key)`.

- **Returns:** Member `JsonValue` (which may have `is_null() == true` for JSON `null`), or Solix `null` if missing or `key`/`raw_json` is `null`.

#### `get(int32 index)`

```solix
public JsonValue get(int32 index)
```

Looks up an array element by calling `query("/" + index)`.

- **Returns:** Element `JsonValue`, or Solix `null` if out of bounds or not an array.

#### `has(string key)`
#### `has(String key)`

```solix
public bool has(string key)
public bool has(String key)
```

Returns `this.get(key) != null`. Returns `true` for keys explicitly mapped to JSON `null`, and `false` for absent keys.

---

### Type Inspection & Structure

Type predicates inspect `native_type_kind(raw_json.data)` (`0`=null, `1`=bool, `2`=number, `3`=string, `4`=array, `5`=object). When `raw_json == null || raw_json.data == null`, `is_null()` returns `true` and all other predicates return `false`.

| Method | Return | Description |
| :--- | :--- | :--- |
| `is_null()` | `bool` | `true` for JSON `null` (or null `raw_json` / `data`). |
| `is_bool()` | `bool` | `true` for JSON `true` or `false`. |
| `is_boolean()` | `bool` | Alias for `is_bool()`. |
| `is_number()` | `bool` | `true` for JSON numbers (integer or floating-point). |
| `is_string()` | `bool` | `true` for JSON strings. |
| `is_array()` | `bool` | `true` for JSON arrays. |
| `is_object()` | `bool` | `true` for JSON objects. |

#### `size()`

```solix
public int32 size()
```

Returns the number of elements (for arrays) or entries (for objects) via `native_size`. Returns `0` if `raw_json == null || raw_json.data == null`.

#### `keys()`

```solix
public String[] keys()
```

Returns the object's key names as a `String[]` via `native_keys`. Returns an empty array if `raw_json == null || raw_json.data == null` or if `native_keys` returns `null`.

---

### Value Extraction

#### `as_string()`

```solix
public String as_string()
```

Decodes the underlying value via `native_decode_string`. Returns `""` if `raw_json == null || raw_json.data == null`.

#### `as_int64()`

```solix
public int64 as_int64()
```

Calls `this.as_string().to_int64()`.

- **Throws:** `NumberFormatException` if the decoded text is not a valid 64-bit integer.

#### `as_float64()`

```solix
public float64 as_float64()
```

Calls `this.as_string().to_float64()`.

- **Throws:** `NumberFormatException` if the decoded text is not a valid 64-bit float.

#### `as_bool()` and `as_boolean()`

```solix
public bool as_bool()
public bool as_boolean()
```

Calls `this.as_string().to_bool()`. `as_boolean()` is an alias for `as_bool()`.

---

### Safe Fallback Getters

Each helper looks up `key` via `this.get(key)` and checks the expected JSON type before converting.

| Method | Type Check | Missing / Wrong Type Behavior |
| :--- | :--- | :--- |
| `get_string_or(string key, string fallback)` | `found != null && found.is_string()` | Returns `new String(fallback)` (or `""` if `fallback == null`). |
| `get_string_or(String key, String fallback)` | `found != null && found.is_string()` | Returns `fallback` (or `""` if `fallback == null`). |
| `get_int64_or(string key, int64 fallback)` | `found != null && found.is_number()` | Returns `fallback`. (`string` key overload only.) |
| `get_float64_or(string key, float64 fallback)` | `found != null && found.is_number()` | Returns `fallback`. (`string` key overload only.) |
| `get_bool_or(string key, bool fallback)` | `found != null && found.is_bool()` | Returns `fallback`. (`string` key overload only.) |

> [!WARNING]
> `get_int64_or` checks `found.is_number()` and then calls `found.as_int64()`. If the stored JSON number is a float (e.g., `3.14`), `is_number()` is `true` and `to_int64()` may throw `NumberFormatException`.

---

## Class `JsonObject`

```solix
public class JsonObject
```

Mutable, insertion-ordered JSON object builder backed by `HashMap<String, JsonValue>` and `List<String>`.

### Constructor

#### `JsonObject()`

Creates an empty `JsonObject`.

### Methods

#### `size()` / `is_empty()`

```solix
public int32 size()
public bool is_empty()
```

Returns the entry count (`ordered_keys.size()`) and whether the object has zero keys.

#### `has(string key)`

```solix
public bool has(string key)
```

Returns `true` if `key` is present (even if its value is JSON `null`). Returns `false` if `key == null` or absent.

#### `get(string key)`

```solix
public JsonValue get(string key)
```

Returns the stored `JsonValue` for `key`, or Solix `null` if `key == null` or absent.

#### `remove(string key)`

```solix
public bool remove(string key)
```

Removes `key` from both the backing map and the ordered key list. Returns `false` if `key == null` or not present; `true` if removed.

#### `set(...)`

Fluent setters returning `this` for chaining. If `key == null`, each overload silently returns `this`. Overwriting an existing key updates its value while preserving its original insertion position.

| Overload | Null / Special Value Handling |
| :--- | :--- |
| `set(string key, JsonValue value)` | Stores `new JsonValue("null")` if `value == null`. |
| `set(string key, string value)` | Encodes via `JsonValue::encode_json_string(value)`; `null` → JSON `null`. |
| `set(string key, String value)` | Delegates to `string` overload; `null` or `data == null` → JSON `null`. |
| `set(string key, int32 value)` | Stores numeric literal via `new String(value)`. |
| `set(string key, int64 value)` | Stores numeric literal via `new String(value)`. |
| `set(string key, float64 value)` | Coerces `NaN`, `+Infinity`, and `-Infinity` to JSON `null`. |
| `set(string key, bool value)` | Stores boolean literal via `new String(value)`. |
| `set(string key, JsonObject nested_object)` | Calls `nested_object.to_json_value()`; `null` → JSON `null`. |
| `set(string key, JsonArray nested_array)` | Calls `nested_array.to_json_value()`; `null` → JSON `null`. |

#### `set_null(string key)`

```solix
public JsonObject set_null(string key)
```

Explicitly stores JSON `null` under `key` and returns `this`.

#### `stringify()` / `stringify(bool pretty)`

```solix
public String stringify()
public String stringify(bool pretty)
```

Calls `this.to_json_value().stringify(pretty)`.

#### `to_json_value()`

```solix
public JsonValue to_json_value()
```

Serializes all entries in insertion order into a `StringBuilder` and re-parses the output through `JsonValue::parse(...)`.

> [!WARNING]
> Because `to_json_value()` validates the assembled JSON via `JsonValue::parse(...)`, inserting a manually constructed `JsonValue` with malformed `raw_json` will cause `to_json_value()` and `stringify()` to throw `JsonException` (`[E0332]`).

---

## Class `JsonArray`

```solix
public class JsonArray
```

Mutable JSON array builder backed by `List<JsonValue>`.

### Constructor

#### `JsonArray()`

Creates an empty `JsonArray`.

### Methods

#### `size()` / `is_empty()`

```solix
public int32 size()
public bool is_empty()
```

Returns the element count and whether the array is empty.

#### `get(int32 index)`

```solix
public JsonValue get(int32 index)
```

Returns the `JsonValue` at `index` from the backing `List<JsonValue>`.

#### `add(...)`

Fluent appenders returning `this` for chaining.

| Overload | Null / Special Value Handling |
| :--- | :--- |
| `add(JsonValue value)` | Appends `new JsonValue("null")` if `value == null`. |
| `add(string value)` | Encodes via `JsonValue::encode_json_string(value)`; `null` → JSON `null`. |
| `add(String value)` | Delegates to `string` overload; `null` or `data == null` → JSON `null`. |
| `add(int32 value)` | Appends numeric literal. |
| `add(int64 value)` | Appends numeric literal. |
| `add(float64 value)` | Coerces `NaN`, `+Infinity`, and `-Infinity` to JSON `null`. |
| `add(bool value)` | Appends boolean literal. |
| `add(JsonObject nested_object)` | Appends `nested_object.to_json_value()`; `null` → JSON `null`. |
| `add(JsonArray nested_array)` | Appends `nested_array.to_json_value()`; `null` → JSON `null`. |

#### `add_null()`

```solix
public JsonArray add_null()
```

Appends JSON `null` and returns `this`.

#### `stringify()` / `stringify(bool pretty)`

```solix
public String stringify()
public String stringify(bool pretty)
```

Calls `this.to_json_value().stringify(pretty)`.

#### `to_json_value()`

```solix
public JsonValue to_json_value()
```

Serializes all elements into a `StringBuilder` and validates/returns the result through `JsonValue::parse(...)`. Throws `JsonException` (`[E0332]`) if an unvalidated invalid `JsonValue` was added.

---

## Usage Example

```solix
import solix.json.JsonValue;
import solix.json.JsonObject;
import solix.json.JsonArray;
import solix.json.JsonException;
import solix.io.Console;
import solix.core.String;

JsonArray tags = new JsonArray().add("io").add("json");
JsonObject doc = new JsonObject()
    .set("name", "solix")
    .set("version", 1)
    .set("a/b", true)
    .set("tags", tags)
    .set_null("deprecated");

String encoded = doc.stringify(true);

try {
    JsonValue parsed = JsonValue::parse(encoded);
    Console::println(parsed.get_string_or("name", "unknown")); // "solix"
    Console::println(parsed.has("deprecated"));               // true (JSON null)
    Console::println(parsed.has("missing"));                  // false
    Console::println(parsed.get("a/b").as_bool());            // true (auto-escaped)
    Console::println(parsed.query("/tags/1").as_string());    // "json"
} catch (JsonException ex) {
    Console::error(ex.to_string());
}
```
