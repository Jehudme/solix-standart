# `solix.math`

Numeric constants, scalar mathematical functions, integer number theory utilities, and a fast deterministic pseudorandom number generator.

## Modules

| Module | Primary Declarations | Summary |
| :--- | :--- | :--- |
| [`Math`](Math.md) | `Math` | Mathematical constants (`PI`, `EULER`, `TAU`, `EPSILON`), bounds/clamping, variadic `min_all`/`max_all`, exponentials, logarithms, trigonometry, hyperbolics, rounding, and integer helpers (`gcd`, `lcm`, `factorial`, `is_prime`). |
| [`Random`](Random.md) | `Random` | Fast, seedable 64-bit SplitMix64 pseudorandom number generator producing integers, bounded ranges, unit floats, booleans, and byte buffers. |

## Choosing the Right Module

- Use **[`Math`](Math.md)** for deterministic scalar calculations and numeric bounds checks; use **[`solix.core.Primitives`](../core/Primitives.md)** for bit-level operations and IEEE-754 classification (`is_nan`, `is_infinite`, `is_finite`).
- Use **[`Random`](Random.md)** for simulations, games, sampling, and repeatable seeded test data—**never** for security tokens, passwords, or cryptographic keys.
