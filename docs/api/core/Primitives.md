# `Primitives`

> [!NOTE]
> Package: `solix.core` · Source: `src/core/Primitives.slx`

## Class `Primitives`

```solix
public class Primitives
```

### Fields

```solix
public static int32 MIN_INT32 = -2147483647 - 1;
public static int32 MAX_INT32 = 2147483647;
public static int32 MIN_INT = -2147483647 - 1;
public static int32 MAX_INT = 2147483647;
public static int64 MIN_INT64 = -9223372036854775807L - 1L;
public static int64 MAX_INT64 = 9223372036854775807L;
```

### Public Methods & Constructors

```solix
public static int8 MIN_INT8 = (int8)-128;
public static int8 MAX_INT8 = (int8)127;
public static uint8 MIN_UINT8 = (uint8)0;
public static uint8 MAX_UINT8 = (uint8)255;
public static int16 MIN_INT16 = (int16)-32768;
public static int16 MAX_INT16 = (int16)32767;
public static uint16 MIN_UINT16 = (uint16)0;
public static uint16 MAX_UINT16 = (uint16)65535;
public static float64 NaN = Primitives::nan();
public static float64 POSITIVE_INFINITY = Primitives::pos_inf();
public static float64 NEGATIVE_INFINITY = Primitives::neg_inf();
public static float64 MIN_DOUBLE = Primitives::min_double();
public static float64 MAX_DOUBLE = Primitives::max_double();
public static int32 count_leading_zeros32(int32 value);
public static int32 count_trailing_zeros32(int32 value);
public static int32 bit_count32(int32 value);
public static int32 reverse_bytes32(int32 value);
public static int32 rotate_left32(int32 value, int32 distance);
public static int32 rotate_right32(int32 value, int32 distance);
public static int32 highest_one_bit32(int32 value);
public static int32 lowest_one_bit32(int32 value);
public static bool is_power_of_two32(int32 value);
public static int32 next_power_of_two32(int32 value);
public static int32 count_leading_zeros64(int64 value);
public static int32 count_trailing_zeros64(int64 value);
public static int32 bit_count64(int64 value);
public static int64 reverse_bytes64(int64 value);
public static int64 rotate_left64(int64 value, int32 distance);
public static int64 rotate_right64(int64 value, int32 distance);
public static bool is_power_of_two64(int64 value);
public static bool is_nan(float64 value);
public static bool is_infinite(float64 value);
public static bool is_finite(float64 value);
public static float64 nan();
public static float64 pos_inf();
public static float64 neg_inf();
public static float64 min_double();
public static float64 max_double();
public static int32 float_to_raw_bits(float64 value);
public static float64 raw_bits_to_float(int32 bits);
public static int64 double_to_raw_bits(float64 value);
public static float64 raw_bits_to_double(int64 bits);
public static int32 hash_any<T>(T value);
public static bool is_digit(char character);
public static bool is_letter(char character);
public static bool is_whitespace(char character);
public static bool is_upper_case(char character);
public static bool is_lower_case(char character);
public static char to_upper_case(char character);
public static char to_lower_case(char character);
```
