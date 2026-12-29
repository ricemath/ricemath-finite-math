# First steps with pyrmathfinitemath

This notebook shows the Python package `pyrmathfinitemath`. The package does ready-made calculations for loans, savings and cash flows. You give it numbers. It gives you the result. You do not write the formulas.

Money that you receive is positive. Money that you pay out is negative. Use one currency in each calculation. Rates are fractions per period, so 6 % a year is 0.06, and 0.06 / 12 per month.

Install the package, import it and print its version. Run this cell first.

```python
%pip install -q pyrmathfinitemath==0.1.2
import pyrmathfinitemath as fm

fm.__version__
```

## Task 1: loan payment, present value and future value

You borrow 2500 (currency units) for 12 months. The yearly rate is 8.24 %, so the monthly rate is 0.0824 / 12. `pmt` gives the payment for each month in currency units. The payment is negative, because you pay it out.

```python
rate = 0.0824 / 12
payment = fm.pmt(rate, 12, 2500, 0)
print(f"Payment per month: {payment:.2f}")
# pv gives the loan amount that this payment repays.
# fv gives what is left after the last payment. It must be near 0.
present = fm.pv(rate, 12, payment, 0)
future = fm.fv(rate, 12, payment, 2500)
print(f"Loan amount: {present:.2f}")
print(f"Left after 12 months is near 0: {abs(future) < 1e-6}")
```

## Task 2: loan amortization schedule

`schedule` lists each payment of the same loan. Each line has the payment, the interest, the part that repays the loan (principal) and the balance that is still due. All amounts are in currency units. `ipmt` and `ppmt` give the interest and the principal of one payment.

```python
rows = fm.schedule(rate, 12, 2500)
for row in rows[:3]:
    print(row.number, f"{row.payment:.2f}", f"{row.interest:.2f}", f"{row.principal:.2f}", f"{row.balance:.2f}")
interest1 = fm.ipmt(rate, 1, 12, 2500, 0)
principal1 = fm.ppmt(rate, 1, 12, 2500, 0)
print(f"Interest in payment 1: {interest1:.2f}")
print(f"Total interest: {sum(row.interest for row in rows):.2f}")
```

## Task 3: net present value and internal rate of return

An investment costs 40000 now. It pays 5000, 8000, 12000 and 30000 at the end of years 1 to 4. `npv` gives the value today of all the money, in currency units, for a yearly discount rate. `irr` gives the yearly rate at which the net present value is 0. `mirr` is the same with a finance rate and a reinvestment rate.

```python
flows = [-40000, 5000, 8000, 12000, 30000]
npv_8 = fm.npv(0.08, flows)
npv_5 = fm.npv(0.05, flows)
print(f"NPV at 8 %: {npv_8:.2f}")
print(f"NPV at 5 %: {npv_5:.2f}")
small = [-100, 39, 59, 55, 20]
irr_small = fm.irr(small)
print(f"IRR per year: {irr_small:.4f}")
big = [-120000, 39000, 30000, 21000, 37000]
mirr_big = fm.mirr(big, 0.08, 0.10)
print(f"MIRR per year: {mirr_big:.4f}")
```

## A result with an uncertainty

A rate is often an estimate. A measured number has a value (`nominal`) and a standard deviation (`std_dev`) in the same unit. Give such a number to `pmt`, and the result has a `std_dev` too. The package asks only for a few operations, so a small class is enough.

```python
class Measured:
    def __init__(self, nominal, std_dev):
        self.nominal = nominal
        self.std_dev = std_dev

    def __sub__(self, other):
        return Measured(self.nominal - other, self.std_dev)

    def __radd__(self, other):
        return Measured(other + self.nominal, self.std_dev)

    def __rmul__(self, other):
        return Measured(other * self.nominal, abs(other) * self.std_dev)


plain = fm.pmt(0.01, 12, 1000, 0)
measured = fm.pmt(Measured(0.01, 0.002), 12, 1000, 0)
print(f"plain: {plain:.9f}")
print(f"uncertain: {measured.nominal:.9f} +/- {measured.std_dev:.9f}")
```

## An error and how to read it

A call with a bad input raises an error. The message names the input that is wrong. Here the number of periods is 0, and a payment needs at least one period. Catch the error with `except`.

```python
try:
    fm.pmt(0.01, 0, 1000, 0)
except fm.InvalidInputError as error:
    print(type(error).__name__)
    print(error)
```

## A table of values

Use a loop to make a table. This table shows the monthly payment on a loan of 10000 for 60 months, for three yearly rates. If matplotlib is installed, the next cell also draws a picture. The cell prints nothing, and the notebook does not store the picture.

```python
print("rate per year | payment per month")
for yearly in (0.04, 0.06, 0.08):
    value = fm.pmt(yearly / 12, 60, 10000, 0)
    print(f"{yearly:13.2f} | {value:17.2f}")

try:
    import matplotlib.pyplot as plt

    rates = [r / 100 for r in range(1, 13)]
    plt.plot(rates, [-fm.pmt(r / 12, 60, 10000, 0) for r in rates])
    plt.xlabel("rate per year")
    plt.ylabel("payment per month")
    plt.close()
except ImportError:
    pass
```

## Exercise

You borrow 3000 for 18 months at 6 % a year. Find the payment for each month. Try it first. Then run the next cell to see the answer.

```python
answer = fm.pmt(0.06 / 12, 18, 3000, 0)
print(f"Payment per month: {answer:.2f}")
```

## Learn more

- [Function index](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md#function-index): all functions with signatures and units.
- [Guide: loan payment, future value and present value](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/loan-payment-future-value-present-value.md)
- [Guide: loan amortization schedule](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/loan-amortization-schedule.md)
- [Guide: net present value and IRR](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/net-present-value-and-irr.md)
- [Source code](https://github.com/ricemath/ricemath-finite-math)
