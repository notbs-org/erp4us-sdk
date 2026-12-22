# nabs-values

Exact business values from ADR 0009, shared by every service so that a quantity or an amount
means the same everywhere.

```rust
use nabs_values::{Quantity, Rounding, UnitPrice, line_net};

let quantity: Quantity = serde_json::from_str(r#"{"value":"3","unit":"EA"}"#)?;
let price: UnitPrice = serde_json::from_str(
    r#"{"amount":"0.45","currency":"EUR","per":{"value":"100","unit":"EA"}}"#,
)?;
let net = line_net(&quantity, &price, Rounding::COMMERCIAL)?; // 0.01 EUR, rounded once
```

- `Decimal`: canonical text, at most 18 integer and 6 fractional digits; JSON numbers are rejected.
- `Quantity { value, unit }`, `Money { amount, currency }` (exact minor digits, e.g. `1.00`),
  `UnitPrice { amount, currency, per }` with a positive basis.
- `STANDARD_UNITS`: fixed unit codes (`EA` Stück/Piece, `CASE` Karton/Case, `KG`, `M2`, `H`, ...)
  with German and English names; `StandardUnit::find(code)?.name("de")`. Owners may register more.
- `FormattedText`: up to 2000 characters of a small Markdown subset (paragraphs, line breaks, bold,
  italic, bullet and numbered lists); HTML, links and images are rejected. `blocks()` returns the
  parsed text for printing. Clients that show it themselves run
  `contracts/examples/formatted-text-cases.json`.
- `ValueContext`: the units (with their maximum digits) and currencies a service accepts.
- `line_net` multiplies exactly and rounds once per line; sum lines with `Money::sum`.
  `percent_of` takes a percentage of a posted amount (document discount, tax) and rounds once.
- New amounts use `Rounding::COMMERCIAL` (half-up, ties away from zero: 0.125 → 0.13). `HalfEven`
  is only for checking amounts saved before; issued documents keep their saved amounts.
  Unit conversion is the owner's job: a price per `EA` does not apply to a quantity in `CASE`.

`tests/conformance.rs` runs the fixtures in `contracts/examples/wp1-business-values`.
