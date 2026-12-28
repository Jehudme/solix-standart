# `Interfaces`

> [!NOTE]
> Package: `solix.core` · Source: `src/core/Interfaces.slx`

## Overview

`Interfaces.slx` defines the five foundational behavioral contracts shared across `solix.core`, `solix.collections`, `solix.time`, and user-defined classes. Implementing these interfaces lets custom types plug directly into built-in formatting (`String::from_any`), generic hashing (`Primitives::hash_any`), hash-based maps/sets, ordered containers, and cloning utilities.

Because Solix interfaces are pure contracts with no state or backing storage, implementing them adds zero memory overhead to an object beyond normal virtual dispatch.

### When to Implement Each Interface

- Implement **`IStringable`** whenever a type has a human-readable or diagnostic representation, so `String::from_any` and `String::format` produce meaningful output instead of a default object description.
- Implement **`IHashable`** together with **`IEquatable<T>`** for any key type stored in hash-based collections (such as `HashMap` or `HashSet`). Two equal objects must always return the same hash code.
- Implement **`IComparable<T>`** when a type has a natural total ordering for sorting or ordered collections (such as `TreeMap` or `TreeSet`).
- Implement **`ICloneable<T>`** when callers need an explicit copy of an object's state.

> [!WARNING]
> Solix interfaces cannot enforce the semantic invariants between methods at compile time. In particular, if you implement `IHashable` and `IEquatable<T>`, you are responsible for ensuring `a.equals(b)` implies `a.hash_code() == b.hash_code()`, and for handling `other == null` safely in `equals` and `compare_to`.

## Declarations

### `IStringable`

```solix
public interface IStringable
```

Contract for objects that can render themselves as a boxed `solix.core.String`.

#### Methods

- **`String to_string()`** — Returns a `String` representation of the implementing instance. Callers such as `String::from_any` invoke this method automatically when an object implements `IStringable`.

---

### `IHashable`

```solix
public interface IHashable
```

Contract for objects that compute a 32-bit hash code for bucketing and lookup.

#### Methods

- **`int32 hash_code()`** — Computes and returns a 32-bit signed integer hash summarizing the object's significant state. `Primitives::hash_any<T>` checks `value instanceof IHashable` and delegates directly to this method.

> [!NOTE]
> `hash_code()` may return negative values or `0`. Consumers that require non-negative bucket indices must mask or adjust the result themselves.

---

### `IEquatable<T>`

```solix
public interface IEquatable<T>
```

Generic contract for value-based equality comparisons.

- **Type parameter `T`:** The type this object can be compared against for equality (typically the implementing class itself).

#### Methods

- **`bool equals(T other)`** — Returns `true` if the current instance is logically equal to `other`, and `false` otherwise. Implementations should gracefully return `false` when `other` is `null`.

---

### `IComparable<T>`

```solix
public interface IComparable<T>
```

Generic contract for natural ordering comparisons.

- **Type parameter `T`:** The type this object can be ordered against (typically the implementing class itself).

#### Methods

- **`int32 compare_to(T other)`** — Compares this instance to `other` and returns:
  - A negative integer if `this` is ordered before `other`
  - `0` if `this` and `other` have equivalent sort order
  - A positive integer if `this` is ordered after `other`

> [!TIP]
> Standard library implementations (such as `String`, `Duration`, `Instant`, and `DateTime`) treat `null` as less than any non-null instance and return `1` when `other == null`. Follow the same convention in custom types for consistency.

---

### `ICloneable<T>`

```solix
public interface ICloneable<T>
```

Generic contract for duplicating an object instance.

- **Type parameter `T`:** The type returned by `clone()` (typically the implementing class itself).

#### Methods

- **`T clone()`** — Returns a shallow or deep copy of the current instance as specified by the implementing type. For immutable value wrappers (like `String`, `Duration`, `Instant`, and `DateTime`), returning a new instance with identical state is standard.

## Example

```solix
import solix.core.IStringable;
import solix.core.IEquatable;
import solix.core.IHashable;
import solix.core.IComparable;
import solix.core.ICloneable;
import solix.core.String;

public class Point implements IStringable, IEquatable<Point>, IHashable, IComparable<Point>, ICloneable<Point> {
    public int32 x;
    public int32 y;

    public Point(int32 x, int32 y) {
        this.x = x;
        this.y = y;
    }

    public String to_string() {
        return String::format("({}, {})", this.x, this.y);
    }

    public bool equals(Point other) {
        if (other == null) {
            return false;
        }
        return this.x == other.x && this.y == other.y;
    }

    public int32 hash_code() {
        return (this.x * 31) + this.y;
    }

    public int32 compare_to(Point other) {
        if (other == null) {
            return 1;
        }
        if (this.x != other.x) {
            return this.x - other.x;
        }
        return this.y - other.y;
    }

    public Point clone() {
        return new Point(this.x, this.y);
    }
}
```
