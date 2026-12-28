# `HttpClient`

> [!NOTE]
> Package: `solix.net` · Source: `src/net/HttpClient.slx`

## Class `HttpResponse`

```solix
public class HttpResponse
```

### Fields

```solix
public int32 status_code;
public String reason_phrase;
public String body;
```

### Public Methods & Constructors

```solix
public HttpResponse(;
public bool is_ok();
public String get_header(string header_name);
public String get_header(String header_name);
```

## Class `HttpClient`

```solix
public class HttpClient
```

### Public Methods & Constructors

```solix
public static String get(string url);
public static String get(String url);
public static HttpResponse get_response(string url);
public static HttpResponse get_response(String url);
public static HttpResponse post(string url, string body);
public static HttpResponse post(String url, String body);
public static HttpResponse put(string url, string body);
public static HttpResponse put(String url, String body);
public static HttpResponse delete(string url);
public static HttpResponse delete(String url);
public static HttpResponse request(string method, string url);
public static HttpResponse request(string method, string url, string body);
public static HttpResponse request(;
```
