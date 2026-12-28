# `solix.core`

Core value wrappers, string types, foundational contracts, primitive utilities, and standard exception hierarchies for the Solix standard library.

## Modules

| Module | Primary Declarations | Summary |
| :--- | :--- | :--- |
| [`Exceptions`](Exceptions.md) | 17 standard exception classes | Checked (`Exception`) and unchecked (`RuntimeException`) errors covering arguments, state, formatting, I/O, lookups, timeouts, security, cryptography, and subprocesses. |
| [`Interfaces`](Interfaces.md) | `IStringable`, `IHashable`, `IEquatable<T>`, `IComparable<T>`, `ICloneable<T>` | Core behavioral contracts used by strings, collections, hashing, sorting, and formatting helpers. |
| [`Optional<T>`](Optional.md) | `Optional<T>` | Nullable-safe container representing either a present value or explicit absence, replacing raw `null` checks in return values. |
| [`Primitives`](Primitives.md) | `Primitives` and primitive type aliases | Numeric range constants, 32/64-bit bitwise operations, IEEE-754 bit reinterpretation, float classification, generic hashing, and ASCII character helpers. |
| [`Result<T, E>`](Result.md) | `Result<T, E>` | Explicit success-or-failure return wrapper carrying either an `Ok` value or an `Err` payload without throwing exceptions. |
| [`String`](String.md) | `String` | Immutable boxed string wrapper with searching, slicing, padding, splitting, formatting, parsing, UTF-8 conversion, and operator overloads. |
| [`StringBuilder`](StringBuilder.md) | `StringBuilder` | Mutable, dynamically resized character buffer for efficient incremental string construction and in-place edits. |

## Choosing the Right Type

- **Representing text:** Use raw `string` literals for lightweight constants; use [`String`](String.md) when you need methods, interfaces (`IHashable`, `IComparable<String>`), or collection storage; use [`StringBuilder`](StringBuilder.md) inside loops or when building output incrementally.
- **Representing absence or failure:** Use [`Optional<T>`](Optional.md) when a value may simply be missing with no error detail. Use [`Result<T, E>`](Result.md) when callers need structured error information without exception unwinding. Throw a subclass from [`Exceptions`](Exceptions.md) for contract violations or unrecoverable faults.
