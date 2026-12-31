# Worked examples

Each example is a task from daily work. It shows the Rust and the Python code, and the printed result.

## Find the monthly payment on a car loan

A loan is 20 000 currency units. It has 60 monthly payments. The rate is 0.5 % a month (6 % a year), as a fraction of 0.005.

```rust
fn car_loan_monthly_payment() -> Result<(), ricemath_finite_math::Error> {
    use ricemath_finite_math::{When, pmt};
    let principal = 20_000.0_f64; // currency units
    let monthly_rate = 0.005_f64; // 6 % a year, as a fraction per month
    let months = 60.0_f64;
    let payment = -pmt(monthly_rate, months, principal, 0.0, When::End)?;
    println!("Payment per month: {payment:.2}");
    Ok(())
}
```

```python
import pyrmathfinitemath as fm

principal = 20000.0  # currency units
monthly_rate = 0.005  # 6 % a year, as a fraction per month
months = 60
payment = -fm.pmt(monthly_rate, months, principal, 0)
print(f"Payment per month: {payment:.2f}")
```

Printed result:

```text
Payment per month: 386.66
```

The borrower pays 386.66 currency units each month for 5 years.

## Find the yearly depreciation of a van

A van costs 30 000 currency units. Its salvage value is 3 000 currency units after 6 years. The value falls by the same amount each year.

```rust
fn van_straight_line_depreciation() -> Result<(), ricemath_finite_math::Error> {
    use ricemath_finite_math::straight_line;
    let cost = 30_000.0_f64; // currency units
    let salvage = 3_000.0_f64; // currency units
    let life = 6_u32; // years
    let per_year = straight_line(cost, salvage, life)?;
    println!("Depreciation per year: {per_year:.2}");
    Ok(())
}
```

```python
import pyrmathfinitemath as fm

cost = 30000.0  # currency units
salvage = 3000.0  # currency units
life = 6  # years
per_year = fm.straight_line(cost, salvage, life)
print(f"Depreciation per year: {per_year:.2f}")
```

Printed result:

```text
Depreciation per year: 4500.00
```

The accounts record 4 500.00 currency units of cost each year for 6 years.

## Find the balance of a savings account after 3 years

A deposit of 1 000 currency units earns 5 % a year. The interest is added 12 times a year.

```rust
fn savings_compound_growth() -> Result<(), ricemath_finite_math::Error> {
    use ricemath_finite_math::compound_amount;
    let principal = 1_000.0_f64; // currency units
    let apr = 0.05_f64; // nominal rate per year, as a fraction
    let balance = compound_amount(principal, apr, 12, 3.0)?;
    println!("Balance after 3 years: {balance:.2}");
    Ok(())
}
```

```python
import pyrmathfinitemath as fm

principal = 1000.0  # currency units
apr = 0.05  # nominal rate per year, as a fraction
balance = fm.compound_amount(principal, apr, 12, 3.0)
print(f"Balance after 3 years: {balance:.2f}")
```

Printed result:

```text
Balance after 3 years: 1161.47
```

The account holds 1 161.47 currency units. The interest is 161.47 currency units.

## Compare a card rate with a yearly rate

A card states 6 % a year. The interest is added 12 times a year. The yearly rate that a person pays is higher.

```rust
fn card_effective_annual_rate() -> Result<(), ricemath_finite_math::Error> {
    use ricemath_finite_math::effective_rate;
    let apr = 0.06_f64; // nominal rate per year, compounded monthly
    let ear = effective_rate(apr, 12)?;
    println!("Effective annual rate: {:.2} %", ear * 100.0);
    Ok(())
}
```

```python
import pyrmathfinitemath as fm

apr = 0.06  # nominal rate per year, compounded monthly
ear = fm.effective_rate(apr, 12)
print(f"Effective annual rate: {ear * 100:.2f} %")
```

Printed result:

```text
Effective annual rate: 6.17 %
```

The true yearly cost is 6.17 %, not 6 %.
