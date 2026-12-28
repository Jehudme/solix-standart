# `Exceptions`

> [!NOTE]
> Package: `solix.core` · Source: `src/core/Exceptions.slx`

## Overview

`Exceptions.slx` defines 17 standard exception classes used across the entire Solix standard library. They split into two inheritance branches rooted at the VM-provided base types:

- **`RuntimeException` subclasses** (unchecked/programming & contract errors): argument validation, invalid object state, parsing/format errors, missing map keys, missing collection elements, and unsupported operations.
- **`Exception` subclasses** (operational/external errors): I/O, missing files or directories, end-of-stream, timeouts, security violations, cryptographic failures, and subprocess failures.

Most exception classes provide constructor overloads accepting both raw `string` and boxed [`String`](String.md) messages, as well as an optional `Exception cause` for chaining. Passing a `null` boxed `String` message safely substitutes `""` instead of throwing.

### Inheritance Hierarchy

```text
Exception (VM base)
├── IOException
│   ├── FileNotFoundException      (adds public String target_path)
│   ├── DirectoryNotFoundException (adds public String target_path)
│   └── EndOfStreamException
├── TimeoutException
├── SecurityException
├── CryptoException
├── ProcessException               (adds public int32 process_exit_code)
└── RuntimeException (VM base)
    ├── IllegalArgumentException   (adds public string parameter_name)
    │   ├── ArgumentNullException
    │   ├── ArgumentOutOfRangeException
    │   └── NumberFormatException
    ├── InvalidOperationException
    ├── FormatException
    ├── KeyNotFoundException
    ├── UnsupportedOperationException
    └── NoSuchElementException
```

> [!WARNING]
> **Known constructor quirks in `src/core/Exceptions.slx`:**
> - `ArgumentNullException(string parameter_name)` and `ArgumentOutOfRangeException(string parameter_name)` pass `parameter_name` as the exception **message** (not just the `parameter_name` field), rather than a descriptive default message. Prefer the two-argument `(parameter_name, message)` overloads so both the message and `parameter_name` are clear.
> - `FormatException` declares `public FormatException(string message)` **twice** in source instead of having a `FormatException(String message)` overload. Pass a raw `string` (or `msg.data`) when constructing `FormatException` with a message.
> - `FileNotFoundException(string target_path, string message)` and `DirectoryNotFoundException(string target_path, string message)` wrap `target_path` in `new String(target_path)`, which safely turns `null` into `""`.

---

## Argument & Numeric Validation Exceptions

### `IllegalArgumentException`

```solix
public class IllegalArgumentException extends RuntimeException
```

Thrown when a method receives an argument value that violates its contract.

- **Public field:** `public string parameter_name` — Name of the offending parameter (defaults to `""`).
- **Constructors:**
  - `IllegalArgumentException()` — Default message `"Illegal argument provided."`, empty `parameter_name`.
  - `IllegalArgumentException(string message)` — Custom raw message, empty `parameter_name`.
  - `IllegalArgumentException(String message)` — Custom boxed message (`""` if `null`), empty `parameter_name`.
  - `IllegalArgumentException(string parameter_name, string message)` — Sets both `parameter_name` and message.
  - `IllegalArgumentException(String parameter_name, String message)` — Boxed variant; `null` arguments safely become `""`.
  - `IllegalArgumentException(string message, Exception cause)` — Message and chained underlying `cause`.
  - `IllegalArgumentException(String message, Exception cause)` — Boxed message (`""` if `null`) and chained `cause`.

### `ArgumentNullException`

```solix
public class ArgumentNullException extends IllegalArgumentException
```

Thrown when a required non-null reference argument is `null`.

- **Inherited field:** `public string parameter_name`
- **Constructors:**
  - `ArgumentNullException()` — Default message `"Argument cannot be null."`, empty `parameter_name`.
  - `ArgumentNullException(string parameter_name)` — Sets `parameter_name` and passes it as the message (see warning above).
  - `ArgumentNullException(string parameter_name, string message)` — Sets both `parameter_name` and message.
  - `ArgumentNullException(String parameter_name, String message)` — Boxed variant; `null` arguments safely become `""`.

### `ArgumentOutOfRangeException`

```solix
public class ArgumentOutOfRangeException extends IllegalArgumentException
```

Thrown when an argument lies outside its valid domain (e.g., negative factorial input, inverted `clamp` bounds).

- **Inherited field:** `public string parameter_name`
- **Constructors:**
  - `ArgumentOutOfRangeException()` — Default message `"Argument was out of the range of valid values."`, empty `parameter_name`.
  - `ArgumentOutOfRangeException(string parameter_name)` — Sets `parameter_name` and passes it as the message (see warning above).
  - `ArgumentOutOfRangeException(string parameter_name, string message)` — Sets both `parameter_name` and message.
  - `ArgumentOutOfRangeException(String parameter_name, String message)` — Boxed variant; `null` arguments safely become `""`.

### `NumberFormatException`

```solix
public class NumberFormatException extends IllegalArgumentException
```

Thrown when parsing a string as an integer or floating-point number fails or overflows the target type's range (e.g., `String::parse_int`, `String::parse_double`).

- **Inherited field:** `public string parameter_name`
- **Constructors:**
  - `NumberFormatException()` — Default message `"Input string was not in a valid numeric format."`.
  - `NumberFormatException(string message)` / `NumberFormatException(String message)` — Custom message (`""` if boxed `null`).
  - `NumberFormatException(string message, Exception cause)` / `NumberFormatException(String message, Exception cause)` — Custom message with chained `cause`.

---

## State, Format & Collection Exceptions

### `InvalidOperationException`

```solix
public class InvalidOperationException extends RuntimeException
```

Thrown when an operation is illegal given the object's current state (e.g., calling `Result::unwrap()` on an `Err` result).

- **Constructors:**
  - `InvalidOperationException()` — Default message `"Operation is not valid due to the current state of the object."`.
  - `InvalidOperationException(string message)` / `InvalidOperationException(String message)` — Custom message (`""` if boxed `null`).
  - `InvalidOperationException(string message, Exception cause)` / `InvalidOperationException(String message, Exception cause)` — Custom message with chained `cause`.

### `FormatException`

```solix
public class FormatException extends RuntimeException
```

Thrown when input data does not conform to an expected textual or binary format.

- **Constructors:**
  - `FormatException()` — Default message `"Invalid format."`.
  - `FormatException(string message)` — Custom raw message (note: declared twice in source; no `String` single-arg overload exists).
  - `FormatException(string message, Exception cause)` / `FormatException(String message, Exception cause)` — Custom message with chained `cause`.

### `KeyNotFoundException`

```solix
public class KeyNotFoundException extends RuntimeException
```

Thrown when a lookup key is absent from a map or dictionary.

- **Constructors:**
  - `KeyNotFoundException()` — Default message `"The given key was not present in the dictionary or map."`.
  - `KeyNotFoundException(string message)` / `KeyNotFoundException(String message)` — Custom message (`""` if boxed `null`).
  - `KeyNotFoundException(string message, Exception cause)` / `KeyNotFoundException(String message, Exception cause)` — Custom message with chained `cause`.

### `UnsupportedOperationException`

```solix
public class UnsupportedOperationException extends RuntimeException
```

Thrown when a requested method or capability is not supported by an implementation (e.g., mutating a read-only view).

- **Constructors:**
  - `UnsupportedOperationException()` — Default message `"Specified method is not supported."`.
  - `UnsupportedOperationException(string message)` / `UnsupportedOperationException(String message)` — Custom message (`""` if boxed `null`).
  - `UnsupportedOperationException(string message, Exception cause)` / `UnsupportedOperationException(String message, Exception cause)` — Custom message with chained `cause`.

### `NoSuchElementException`

```solix
public class NoSuchElementException extends RuntimeException
```

Thrown when attempting to retrieve an element that does not exist (e.g., `Optional::get()` on an empty `Optional`, or advancing an exhausted iterator).

- **Constructors:**
  - `NoSuchElementException()` — Default message `"No such element exists in the collection or iterator."`.
  - `NoSuchElementException(string message)` / `NoSuchElementException(String message)` — Custom message (`""` if boxed `null`).
  - `NoSuchElementException(string message, Exception cause)` / `NoSuchElementException(String message, Exception cause)` — Custom message with chained `cause`.

---

## I/O & Filesystem Exceptions

### `IOException`

```solix
public class IOException extends Exception
```

Base exception for general input/output failures across files, streams, and devices.

- **Constructors:**
  - `IOException()` — Default message `"I/O error occurred."`.
  - `IOException(string message)` / `IOException(String message)` — Custom message (`""` if boxed `null`).
  - `IOException(string message, Exception cause)` / `IOException(String message, Exception cause)` — Custom message with chained `cause`.

### `FileNotFoundException`

```solix
public class FileNotFoundException extends IOException
```

Thrown when an attempt to access a file fails because the file does not exist.

- **Public field:** `public String target_path` — The path that could not be located (initialized to `new String("")` when omitted or `null`).
- **Constructors:**
  - `FileNotFoundException()` — Default message `"File not found."`, empty `target_path`.
  - `FileNotFoundException(string message)` / `FileNotFoundException(String message)` — Custom message (`""` if boxed `null`), empty `target_path`.
  - `FileNotFoundException(string target_path, string message)` — Stores `new String(target_path)` and message.
  - `FileNotFoundException(String target_path, String message)` — Stores `target_path` (or `""` if `null`) and message (`""` if `null`).
  - `FileNotFoundException(char[] target_path, string message)` — Builds `target_path` from a character array and sets message.

### `DirectoryNotFoundException`

```solix
public class DirectoryNotFoundException extends IOException
```

Thrown when an attempt to access a directory fails because it does not exist.

- **Public field:** `public String target_path` — The missing directory path (initialized to `new String("")` when omitted or `null`).
- **Constructors:**
  - `DirectoryNotFoundException()` — Default message `"Directory not found."`, empty `target_path`.
  - `DirectoryNotFoundException(string message)` / `DirectoryNotFoundException(String message)` — Custom message (`""` if boxed `null`), empty `target_path`.
  - `DirectoryNotFoundException(string target_path, string message)` — Stores `new String(target_path)` and message.
  - `DirectoryNotFoundException(String target_path, String message)` — Stores `target_path` (or `""` if `null`) and message (`""` if `null`).
  - `DirectoryNotFoundException(char[] target_path, string message)` — Builds `target_path` from a character array and sets message.
  - `DirectoryNotFoundException(string message, Exception cause)` / `DirectoryNotFoundException(String message, Exception cause)` — Custom message with chained `cause`, empty `target_path`.

### `EndOfStreamException`

```solix
public class EndOfStreamException extends IOException
```

Thrown when reading past the end of a stream or binary buffer.

- **Constructors:**
  - `EndOfStreamException()` — Default message `"Attempted to read past the end of the stream."`.
  - `EndOfStreamException(string message)` / `EndOfStreamException(String message)` — Custom message (`""` if boxed `null`).
  - `EndOfStreamException(string message, Exception cause)` / `EndOfStreamException(String message, Exception cause)` — Custom message with chained `cause`.

---

## System, Timeout, Security & Crypto Exceptions

### `TimeoutException`

```solix
public class TimeoutException extends Exception
```

Thrown when a blocking or asynchronous operation exceeds its allotted time limit.

- **Constructors:**
  - `TimeoutException()` — Default message `"The operation timed out."`.
  - `TimeoutException(string message)` / `TimeoutException(String message)` — Custom message (`""` if boxed `null`).
  - `TimeoutException(string message, Exception cause)` / `TimeoutException(String message, Exception cause)` — Custom message with chained `cause`.

### `SecurityException`

```solix
public class SecurityException extends Exception
```

Thrown when a security policy check or permission boundary is violated.

- **Constructors:**
  - `SecurityException()` — Default message `"Security violation detected."`.
  - `SecurityException(string message)` / `SecurityException(String message)` — Custom message (`""` if boxed `null`).
  - `SecurityException(string message, Exception cause)` / `SecurityException(String message, Exception cause)` — Custom message with chained `cause`.

### `CryptoException`

```solix
public class CryptoException extends Exception
```

Thrown when a cryptographic operation fails (e.g., invalid key, corrupted ciphertext, or digest failure).

- **Constructors:**
  - `CryptoException()` — Default message `"Cryptographic operation failed."`.
  - `CryptoException(string message)` / `CryptoException(String message)` — Custom message (`""` if boxed `null`).
  - `CryptoException(string message, Exception cause)` / `CryptoException(String message, Exception cause)` — Custom message with chained `cause`.

### `ProcessException`

```solix
public class ProcessException extends Exception
```

Thrown when launching, monitoring, or waiting on an external subprocess fails.

- **Public field:** `public int32 process_exit_code` — Exit code returned by the subprocess, or `-1` when unavailable/unspecified.
- **Constructors:**
  - `ProcessException()` — Default message `"Process operation failed."`, `process_exit_code = -1`.
  - `ProcessException(string message)` / `ProcessException(String message)` — Custom message (`""` if boxed `null`), `process_exit_code = -1`.
  - `ProcessException(string message, int32 process_exit_code)` — Custom message and explicit exit code.
  - `ProcessException(String message, int32 process_exit_code)` — Boxed message (`""` if `null`) and explicit exit code.

## Example

```solix
import solix.core.ArgumentOutOfRangeException;
import solix.core.FileNotFoundException;
import solix.core.ProcessException;
import solix.core.String;

public class ExceptionDemo {
    public static void set_port(int32 port) {
        if (port < 1 || port > 65535) {
            throw new ArgumentOutOfRangeException("port", "Port must be between 1 and 65535.");
        }
    }

    public static void main() {
        try {
            ExceptionDemo::set_port(70000);
        } catch (ArgumentOutOfRangeException ex) {
            String bad = new String(ex.parameter_name); // "port"
        }

        try {
            throw new FileNotFoundException("/etc/missing.conf", "Config file is missing");
        } catch (FileNotFoundException ex) {
            String missing_path = ex.target_path; // "/etc/missing.conf"
        }

        try {
            throw new ProcessException("Build command failed", 2);
        } catch (ProcessException ex) {
            int32 code = ex.process_exit_code; // 2
        }
    }
}
```
