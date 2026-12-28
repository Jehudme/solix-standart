# `Instant`

> [!NOTE]
> Package: `solix.time` · Source: `src/time/Instant.slx`

## Class `Instant`

```solix
public class Instant implements IStringable, IEquatable<Instant>, IComparable<Instant>, ICloneable<Instant>
```

### Fields

```solix
public int64 nanoseconds;
```

### Public Methods & Constructors

```solix
public Instant();
public Instant(int64 nanos);
public static Instant now();
public Duration elapsed();
public int64 elapsed_millis();
public Duration duration_since(Instant earlier_instant);
public int64 to_nanoseconds();
public Duration operator-(Instant earlier_instant);
public Instant operator+(Duration added_duration);
public Instant operator-(Duration subtracted_duration);
public bool equals(Instant other_instant);
public bool operator==(Instant other_instant);
public bool operator!=(Instant other_instant);
public int32 compare_to(Instant other_instant);
public bool operator<(Instant other_instant);
public bool operator<=(Instant other_instant);
public bool operator>(Instant other_instant);
public bool operator>=(Instant other_instant);
public Instant clone();
public String to_string();
```
