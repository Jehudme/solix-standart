# `Math`

> [!NOTE]
> Package: `solix.math` · Source: `src/math/Math.slx`

## Class `Math`

```solix
public class Math
```

### Fields

```solix
public static float64 PI = 3.141592653589793;
public static float64 EULER = 2.718281828459045;
public static float64 E_CONST = 2.718281828459045;
public static float64 TAU = 6.283185307179586;
public static float64 EPSILON = 0.000000000000001;
```

### Public Methods & Constructors

```solix
public static int32 abs(int32 target_val);
public static int32 min(int32 first_val, int32 second_val);
public static int32 max(int32 first_val, int32 second_val);
public static int32 clamp(int32 target_val, int32 min_val, int32 max_val);
public static int32 sign(int32 target_val);
public static int32 copy_sign(int32 magnitude, int32 sign_source);
public static int64 abs(int64 target_val);
public static int64 min(int64 first_val, int64 second_val);
public static int64 max(int64 first_val, int64 second_val);
public static int64 clamp(int64 target_val, int64 min_val, int64 max_val);
public static int32 sign(int64 target_val);
public static int64 copy_sign(int64 magnitude, int64 sign_source);
public static float64 abs(float64 target_val);
public static float64 min(float64 first_val, float64 second_val);
public static float64 max(float64 first_val, float64 second_val);
public static float64 clamp(float64 target_val, float64 min_val, float64 max_val);
public static int32 sign(float64 target_val);
public static float64 copy_sign(float64 magnitude, float64 sign_source);
public static int32 min_all<args...>(int32 first_val, args...);
public static int32 max_all<args...>(int32 first_val, args...);
public static float64 sqrt(float64 input_val);
public static float64 cbrt(float64 input_val);
public static float64 hypot(float64 first_coord, float64 second_coord);
public static float64 pow(float64 base_val, float64 exponent_val);
public static float64 exp(float64 input_val);
public static float64 log(float64 input_val);
public static float64 log10(float64 input_val);
public static float64 log2(float64 input_val);
public static float64 sin(float64 angle_radians);
public static float64 cos(float64 angle_radians);
public static float64 tan(float64 angle_radians);
public static float64 asin(float64 input_val);
public static float64 acos(float64 input_val);
public static float64 atan(float64 input_val);
public static float64 atan2(float64 y_coord, float64 x_coord);
public static float64 to_radians(float64 degrees_angle);
public static float64 to_degrees(float64 radians_angle);
public static float64 sinh(float64 input_val);
public static float64 cosh(float64 input_val);
public static float64 tanh(float64 input_val);
public static float64 floor(float64 input_val);
public static float64 ceil(float64 input_val);
public static float64 round(float64 input_val);
public static float64 trunc(float64 input_val);
public static int64 gcd(int64 first_val, int64 second_val);
public static int64 lcm(int64 first_val, int64 second_val);
public static int64 factorial(int32 target_number);
public static bool is_prime(int64 candidate);
```
