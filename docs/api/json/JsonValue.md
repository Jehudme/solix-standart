# `JsonValue`

> [!NOTE]
> Package: `solix.json` · Source: `src/json/JsonValue.slx`

## Class `JsonException`

```solix
public class JsonException extends Exception
```

### Public Methods & Constructors

```solix
public JsonException();
public JsonException(string message);
public JsonException(String message);
```

## Class `JsonValue`

```solix
public class JsonValue
```

### Fields

```solix
public String raw_json;
```

### Public Methods & Constructors

```solix
public JsonValue(string raw);
public JsonValue(String raw);
public static JsonValue parse(string json_text);
public static JsonValue parse(String json_text);
public String stringify();
public String stringify(bool pretty);
public JsonValue query(string pointer_path);
public JsonValue query(String pointer_path);
public JsonValue get(string key);
public JsonValue get(String key);
public JsonValue get(int32 index);
public bool has(string key);
public bool has(String key);
public bool is_null();
public bool is_bool();
public bool is_boolean();
public bool is_number();
public bool is_string();
public bool is_array();
public bool is_object();
public int32 size();
public String[] keys();
public String as_string();
public int64 as_int64();
public float64 as_float64();
public bool as_bool();
public bool as_boolean();
public String get_string_or(string key, string fallback);
public String get_string_or(String key, String fallback);
public int64 get_int64_or(string key, int64 fallback);
public float64 get_float64_or(string key, float64 fallback);
public bool get_bool_or(string key, bool fallback);
public static String encode_json_string(string raw_text);
```

## Class `JsonObject`

```solix
public class JsonObject
```

### Public Methods & Constructors

```solix
public JsonObject();
public int32 size();
public bool is_empty();
public bool has(string key);
public JsonValue get(string key);
public bool remove(string key);
public JsonObject set(string key, JsonValue value);
public JsonObject set(string key, string value);
public JsonObject set(string key, String value);
public JsonObject set(string key, int32 value);
public JsonObject set(string key, int64 value);
public JsonObject set(string key, float64 value);
public JsonObject set(string key, bool value);
public JsonObject set(string key, JsonObject nested_object);
public JsonObject set(string key, JsonArray nested_array);
public JsonObject set_null(string key);
public String stringify();
public String stringify(bool pretty);
public JsonValue to_json_value();
```

## Class `JsonArray`

```solix
public class JsonArray
```

### Public Methods & Constructors

```solix
public JsonArray();
public int32 size();
public bool is_empty();
public JsonValue get(int32 index);
public JsonArray add(JsonValue value);
public JsonArray add(string value);
public JsonArray add(String value);
public JsonArray add(int32 value);
public JsonArray add(int64 value);
public JsonArray add(float64 value);
public JsonArray add(bool value);
public JsonArray add(JsonObject nested_object);
public JsonArray add(JsonArray nested_array);
public JsonArray add_null();
public String stringify();
public String stringify(bool pretty);
public JsonValue to_json_value();
```
