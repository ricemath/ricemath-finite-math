# Ada package

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

The package `Ricemath_Finite_Math` in `ada/` is a native Ada 2022 port of the public functions of the Rust crate. It has no C code and no call into Rust.

## In plain words

The library does the calculations of money and of tables of numbers. It tells you what a savings plan will be worth, what a loan payment is, how much interest you pay, how an asset loses value, and how a chain of states moves in time. It checks every input and gives you an error value for a bad input. It does not raise an exception for a bad input.

## Install

From a source checkout, add the project file to your own project file:

```ada
with "ricemath_finite_math/ada/ricemath_finite_math.gpr";
```

You need a GNAT compiler with Ada 2022 support. The library has no other dependency.

## Use

Most packages are generic over a floating-point type. Make one instance for `Float` or `Long_Float`. Then call the functions of the instance.

```ada
with Ricemath_Finite_Math;
with Ricemath_Finite_Math.Tvm;

package Time_Value is new Ricemath_Finite_Math.Tvm (Long_Float);
```

The result of a scalar function is a record `Scalar_Result` with the fields `Value` and `Err`. Read `Value` only when `Err.Kind = Ok`. The matrix and chain functions are procedures. They write the result in the `Output` buffer and give the error in the `Err` argument.

The names of the parameters differ from the Rust names. `pmt` is `Payment`, `pv` is `Present_Value` or `Pv`, `fv` is `Future_Value` or `Fv`, and `when` is `W`. The type `When_Kind` has the values `End_Of_Period` and `Begin_Of_Period`. The list of inputs of each function below uses the Rust names. The Ada call shows the Ada names.

Matrices are one flat array in row-major order: element `(i, j)` of a matrix with `cols` columns is at index `i*cols+j`. The arrays of the matrix packages start at index 0. The caller makes the `Output` and `Work` arrays.

Cash received is positive. Cash paid is negative. A rate is a decimal rate per period: 5 % is `0.05`. The library works on floating-point numbers only. It has no money type. Rounding to cents is the work of the caller.

## Errors

The type `Error` has a `Kind`. The function `Message` gives the text of the error. The texts are those of the Rust `Display`.

| Kind | Text |
|---|---|
| `Invalid_Input` | `invalid input {name}: {reason}` |
| `Length_Mismatch` | `slice {name} has length {found}, the dimensions need {expected}` |
| `Singular` | `the matrix is singular` |
| `No_Value` | `no value: {reason}` |
| `No_Solution` | `no solution: {reason}` |

## Example

The code below is the file `ada/examples/savings_demo.adb`. It computes the value of a savings plan, the payment of a loan of that amount, and one error case. The program `ada/examples/savings.adb` prints the report. Build it with `gprbuild -P ada/examples/examples.gpr`. An AUnit test keeps the code and its output equal to this document.

<!-- code of ada/examples/savings_demo.adb -->

```ada
with Ada.Long_Float_Text_IO;
with Ricemath_Finite_Math;
with Ricemath_Finite_Math.Tvm;

package body Savings_Demo is

   use Ricemath_Finite_Math;

   package Time_Value is new Ricemath_Finite_Math.Tvm (Long_Float);

   LF : constant Character := ASCII.LF;

   function Money (X : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 2, Exp => 0);
      for I in Buffer'Range loop
         if Buffer (I) /= ' ' then
            return Buffer (I .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Money;

   function Report return String is
      Monthly : constant Long_Float := 0.05 / 12.0;
      Saved   : constant Time_Value.Scalar_Result :=
        Time_Value.Fv (Monthly, 120.0, -100.0, -100.0, End_Of_Period);
   begin
      if Saved.Err.Kind /= Ok then
         return Message (Saved.Err) & LF;
      end if;
      declare
         Back : constant Time_Value.Scalar_Result :=
           Time_Value.Pmt (Monthly, 120.0, Saved.Value, 0.0, End_Of_Period);
         Bad  : constant Time_Value.Scalar_Result :=
           Time_Value.Fv (-2.0, 120.0, -100.0, 0.0, End_Of_Period);
      begin
         if Back.Err.Kind /= Ok then
            return Message (Back.Err) & LF;
         end if;
         return
           "future value: " & Money (Saved.Value) & LF
           & "payment: " & Money (Back.Value) & LF
           & "error kind: " & Error_Kind'Image (Bad.Err.Kind) & LF
           & Message (Bad.Err) & LF;
      end;
   end Report;

end Savings_Demo;
```

<!-- expected output of ada/examples/savings.adb -->

```text
future value: 15692.93
payment: -166.45
error kind: INVALID_INPUT
invalid input rate: must be finite and greater than -1
```

## Functions

Each section has the plain words, the Ada call, the units and limits of the inputs, the result, the errors and an example. In the examples, `R` is a `Scalar_Result`, `Output` and `Work` are arrays of the right length, and `Err` is an `Error`.

### `Fv`

**In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.

**Call:** in the package `Ricemath_Finite_Math.Tvm`, instantiated for `Float` or `Long_Float`.

```ada
function Fv (Rate, Nper, Payment, Present_Value : Real; W : When_Kind) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period, in your currency; finite.
- `pv`: amount at the start, in your currency; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The future value, in your currency.

**Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large for the float type. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Tvm (Long_Float);
R := P.Fv (0.05 / 12.0, 120.0, -100.0, -100.0, End_Of_Period);
```

### `Pv`

**In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.

**Call:** in the package `Ricemath_Finite_Math.Tvm`, instantiated for `Float` or `Long_Float`.

```ada
function Pv (Rate, Nper, Payment, Future_Value : Real; W : When_Kind) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period; finite.
- `fv`: amount at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The present value, in your currency.

**Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Tvm (Long_Float);
R := P.Pv (0.05 / 12.0, 120.0, -100.0, 0.0, End_Of_Period);
```

### `Pmt`

**In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.

**Call:** in the package `Ricemath_Finite_Math.Tvm`, instantiated for `Float` or `Long_Float`.

```ada
function Pmt (Rate, Nper, Present_Value, Future_Value : Real; W : When_Kind) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, greater than 0.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The payment in each period, in your currency.

**Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. It also fails when the result is too large. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Tvm (Long_Float);
R := P.Pmt (0.05 / 12.0, 120.0, 10_000.0, 0.0, End_Of_Period);
```

### `Nper`

**In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.

**Call:** in the package `Ricemath_Finite_Math.Periods_Rate`, instantiated for `Float` or `Long_Float`.

```ada
function Nper (Rate, Payment, Present_Value, Future_Value : Real; W : When_Kind) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The number of periods. It can have a fraction.

**Errors:** An input is not finite, or `rate` is -1 or less. It gives no value when the payment is 0 at a rate of 0, or when the logarithm has no real answer. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Periods_Rate (Long_Float);
R := P.Nper (0.05 / 12.0, -200.0, 10_000.0, 0.0, End_Of_Period);
```

### `Rate`

**In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.

**Call:** in the package `Ricemath_Finite_Math.Periods_Rate`, instantiated for `Float` or `Long_Float`.

```ada
function Rate (Nper, Payment, Present_Value, Future_Value : Real; W : When_Kind) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `nper`: number of periods; finite, greater than 0.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The rate for one period, as a decimal.

**Errors:** An input is not finite, or `nper` is 0 or below. It gives no solution when the search finds no root. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Periods_Rate (Long_Float);
R := P.Rate (120.0, -100.0, 10_000.0, 0.0, End_Of_Period);
```

### `Ipmt`

**In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.

**Call:** in the package `Ricemath_Finite_Math.Payment_Parts`, instantiated for `Float` or `Long_Float`.

```ada
function Ipmt (Rate : Real; Per : Numbers.Count; Nper, Pv, Fv : Real; W : When_Kind) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The interest part of payment number `per`.

**Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Payment_Parts (Long_Float);
R := P.Ipmt (0.05 / 12.0, 1, 120.0, 10_000.0, 0.0, End_Of_Period);
```

### `Ppmt`

**In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.

**Call:** in the package `Ricemath_Finite_Math.Payment_Parts`, instantiated for `Float` or `Long_Float`.

```ada
function Ppmt (Rate : Real; Per : Numbers.Count; Nper, Pv, Fv : Real; W : When_Kind) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The principal part of payment number `per`.

**Errors:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Payment_Parts (Long_Float);
R := P.Ppmt (0.05 / 12.0, 1, 120.0, 10_000.0, 0.0, End_Of_Period);
```

### `Npv`

**In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.

**Call:** in the package `Ricemath_Finite_Math.Cash_Flows`, instantiated for `Float` or `Long_Float`.

```ada
function Npv (Rate : Real; Values : Vector) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per step; finite, greater than -1.
- `values`: the amounts; at least one, all finite.

**Result:** The net present value, in your currency.

**Errors:** `rate` is not finite or is -1 or less, `values` is empty, or an amount is not finite. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Cash_Flows (Long_Float);
R := P.Npv (0.1, (-1_000.0, 400.0, 500.0, 600.0));
```

### `Irr`

**In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.

**Call:** in the package `Ricemath_Finite_Math.Cash_Flows`, instantiated for `Float` or `Long_Float`.

```ada
function Irr (Values : Vector) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `values`: the amounts; at least two, all finite, with both a negative and a positive amount.

**Result:** The internal rate of return per time step, as a decimal.

**Errors:** Fewer than two amounts, or an amount is not finite. It gives no solution when all amounts have one sign, or when the search finds no root. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Cash_Flows (Long_Float);
R := P.Irr ((-1_000.0, 400.0, 500.0, 600.0));
```

### `Mirr`

**In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.

**Call:** in the package `Ricemath_Finite_Math.Cash_Flows`, instantiated for `Float` or `Long_Float`.

```ada
function Mirr (Values : Vector; Finance_Rate, Reinvest_Rate : Real) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `values`: the amounts; at least two, all finite, with both signs.
- `finance_rate`: decimal rate that you pay on money you borrow; finite, greater than -1.
- `reinvest_rate`: decimal rate that you earn on gains; finite, greater than -1.

**Result:** The modified internal rate of return per time step.

**Errors:** Fewer than two amounts, an amount or a rate is not finite, or a rate is -1 or less. It gives no solution when all amounts have one sign. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Cash_Flows (Long_Float);
R := P.Mirr ((-1_000.0, 400.0, 500.0, 600.0), 0.08, 0.05);
```

### `Simple_Interest`

**In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.

**Call:** in the package `Ricemath_Finite_Math.Interest`, instantiated for `Float` or `Long_Float`.

```ada
function Simple_Interest (Principal, Rate, Time : Real) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `principal`: starting amount; finite.
- `rate`: decimal rate per time unit; finite.
- `time`: number of time units; finite, 0 or more.

**Result:** The interest earned, in your currency.

**Errors:** An input is not finite or `time` is below 0. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Interest (Long_Float);
R := P.Simple_Interest (1_000.0, 0.05, 3.0);
```

### `Compound_Amount`

**In plain words:** Tells you how much money you have after interest is added to the amount again and again.

**Call:** in the package `Ricemath_Finite_Math.Interest`, instantiated for `Float` or `Long_Float`.

```ada
function Compound_Amount (Principal, Annual_Rate : Real; Periods_Per_Year : Count; Years : Real) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

**Errors:** An input is not finite, `years` is below 0, `periods_per_year` is 0, or the rate for one period is -1 or less. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Interest (Long_Float);
R := P.Compound_Amount (1_000.0, 0.05, 12, 3.0);
```

### `Continuous_Amount`

**In plain words:** Tells you how much money you have when interest is added at every moment.

**Call:** in the package `Ricemath_Finite_Math.Interest`, instantiated for `Float` or `Long_Float`.

```ada
function Continuous_Amount (Principal, Annual_Rate, Years : Real) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

**Errors:** An input is not finite or `years` is below 0. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Interest (Long_Float);
R := P.Continuous_Amount (1_000.0, 0.05, 3.0);
```

### `Effective_Rate`

**In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.

**Call:** in the package `Ricemath_Finite_Math.Interest`, instantiated for `Float` or `Long_Float`.

```ada
function Effective_Rate (Nominal_Rate : Real; Periods_Per_Year : Count) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `nominal_rate`: the quoted decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The effective yearly rate, as a decimal.

**Errors:** `nominal_rate` is not finite, `periods_per_year` is 0, or the rate for one period is -1 or less. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Interest (Long_Float);
R := P.Effective_Rate (0.05, 12);
```

### `Nominal_Rate`

**In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.

**Call:** in the package `Ricemath_Finite_Math.Interest`, instantiated for `Float` or `Long_Float`.

```ada
function Nominal_Rate (Effective_Rate : Real; Periods_Per_Year : Count) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `effective_rate`: the real decimal yearly rate; finite, greater than -1.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The quoted yearly rate, as a decimal.

**Errors:** `effective_rate` is not finite or is -1 or less, or `periods_per_year` is 0. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Interest (Long_Float);
R := P.Nominal_Rate (0.0512, 12);
```

### `Time_To_Multiple`

**In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.

**Call:** in the package `Ricemath_Finite_Math.Interest`, instantiated for `Float` or `Long_Float`.

```ada
function Time_To_Multiple (Rate, Multiple : Real) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per time unit; finite, greater than -1.
- `multiple`: the growth factor you want (2 means double); finite, greater than 0.

**Result:** The time, in the time unit of the rate.

**Errors:** `rate` is not finite or is -1 or less, or `multiple` is not finite or is 0 or below. It gives no value when `rate` is 0. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Interest (Long_Float);
R := P.Time_To_Multiple (0.07, 2.0);
```

### `Annuity_Pv`

**In plain words:** Tells you what a series of equal payments is worth today.

**Call:** in the package `Ricemath_Finite_Math.Annuity`, instantiated for `Float` or `Long_Float`.

```ada
function Annuity_Pv (Rate, Nper, Payment : Real; W : When_Kind) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The present value, in your currency.

**Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Annuity (Long_Float);
R := P.Annuity_Pv (0.05 / 12.0, 120.0, 100.0, End_Of_Period);
```

### `Annuity_Fv`

**In plain words:** Tells you how much a series of equal payments grows to by the end.

**Call:** in the package `Ricemath_Finite_Math.Annuity`, instantiated for `Float` or `Long_Float`.

```ada
function Annuity_Fv (Rate, Nper, Payment : Real; W : When_Kind) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The future value, in your currency.

**Errors:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Annuity (Long_Float);
R := P.Annuity_Fv (0.05 / 12.0, 120.0, 100.0, End_Of_Period);
```

### `Growing_Annuity_Pv`

**In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.

**Call:** in the package `Ricemath_Finite_Math.Annuity`, instantiated for `Float` or `Long_Float`.

```ada
function Growing_Annuity_Pv (Rate, Growth, Nper, Payment : Real) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth of the payment per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

**Errors:** An input is not finite, `rate` or `growth` is -1 or less, or `nper` is below 0. It gives no value when the result is not finite. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Annuity (Long_Float);
R := P.Growing_Annuity_Pv (0.06, 0.02, 10.0, 100.0);
```

### `Perpetuity`

**In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.

**Call:** in the package `Ricemath_Finite_Math.Annuity`, instantiated for `Float` or `Long_Float`.

```ada
function Perpetuity (Rate, Payment : Real; W : When_Kind) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than 0.
- `payment`: amount of each payment; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The present value, in your currency.

**Errors:** An input is not finite or `rate` is -1 or less. It gives no value when `rate` is 0 or below. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Annuity (Long_Float);
R := P.Perpetuity (0.04, 100.0, End_Of_Period);
```

### `Growing_Perpetuity`

**In plain words:** Tells you what a never-ending payment that grows each period is worth today.

**Call:** in the package `Ricemath_Finite_Math.Annuity`, instantiated for `Float` or `Long_Float`.

```ada
function Growing_Perpetuity (Rate, Growth, Payment : Real) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth per period; finite, greater than -1; less than `rate`.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

**Errors:** An input is not finite, or `rate` or `growth` is -1 or less. It gives no value when `rate` is not above `growth`. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Annuity (Long_Float);
R := P.Growing_Perpetuity (0.06, 0.02, 100.0);
```

### `Sinking_Fund_Payment`

**In plain words:** Tells you how much to save in each period to reach a target amount.

**Call:** in the package `Ricemath_Finite_Math.Annuity`, instantiated for `Float` or `Long_Float`.

```ada
function Sinking_Fund_Payment (Rate, Nper, Future_Value : Real; W : When_Kind) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, greater than 0.
- `future_value`: the target amount; finite.
- `when`: `When::End` or `When::Begin`.

**Result:** The payment in each period, in your currency.

**Errors:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Annuity (Long_Float);
R := P.Sinking_Fund_Payment (0.05 / 12.0, 120.0, 20_000.0, End_Of_Period);
```

### `Schedule`

**In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.

**Call:** in the package `Ricemath_Finite_Math.Amortization`, instantiated for `Float` or `Long_Float`.

```ada
procedure Schedule (Rate : Real; Nper : Count; Principal : Real; State : out Schedule_State; Err : out Error);
procedure Next_Period (State : in out Schedule_State; Item : out Period; Has_Value : out Boolean);
function Remaining (State : Schedule_State) return Count;
```

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** A `Schedule`, which gives one `Period` at a time. A `Period` has `number`, `payment`, `interest`, `principal` and `balance`.

**Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Amortization (Long_Float);
P.Schedule (0.05 / 12.0, 12, 10_000.0, State, Err);
while P.Remaining (State) > 0 loop
   P.Next_Period (State, Item, Has_Value);
end loop;
```

### `Balance_After`

**In plain words:** Tells you how much you still owe on a loan after some payments.

**Call:** in the package `Ricemath_Finite_Math.Amortization`, instantiated for `Float` or `Long_Float`.

```ada
function Balance_After (Rate : Real; Nper : Count; Principal : Real; K : Count) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.
- `k`: the number of payments made; a whole number from 0 to `nper`.

**Result:** The balance, in your currency. It is 0 when `k` equals `nper`.

**Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, `nper` is 0, or `k` is above `nper`. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Amortization (Long_Float);
R := P.Balance_After (0.05 / 12.0, 120, 10_000.0, 60);
```

### `Total_Interest`

**In plain words:** Tells you how much interest you pay over the whole life of a loan.

**Call:** in the package `Ricemath_Finite_Math.Amortization`, instantiated for `Float` or `Long_Float`.

```ada
function Total_Interest (Rate : Real; Nper : Count; Principal : Real) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The total interest, in your currency.

**Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Amortization (Long_Float);
R := P.Total_Interest (0.05 / 12.0, 120, 10_000.0);
```

### `Total_Paid`

**In plain words:** Tells you the total of all payments of a loan.

**Call:** in the package `Ricemath_Finite_Math.Amortization`, instantiated for `Float` or `Long_Float`.

```ada
function Total_Paid (Rate : Real; Nper : Count; Principal : Real) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The sum of all payments, in your currency.

**Errors:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Amortization (Long_Float);
R := P.Total_Paid (0.05 / 12.0, 120, 10_000.0);
```

### `Straight_Line`

**In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.

**Call:** in the package `Ricemath_Finite_Math.Depreciation`, instantiated for `Float` or `Long_Float`.

```ada
function Straight_Line (Cost, Salvage : Real; Life : Count) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.

**Result:** The depreciation of one period, in your currency.

**Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, or `life` is 0. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Depreciation (Long_Float);
R := P.Straight_Line (10_000.0, 1_000.0, 5);
```

### `Declining_Balance`

**In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.

**Call:** in the package `Ricemath_Finite_Math.Depreciation`, instantiated for `Float` or `Long_Float`.

```ada
function Declining_Balance (Cost, Salvage : Real; Life, Period : Count) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Depreciation (Long_Float);
R := P.Declining_Balance (10_000.0, 1_000.0, 5, 1);
```

### `Double_Declining_Balance`

**In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.

**Call:** in the package `Ricemath_Finite_Math.Depreciation`, instantiated for `Float` or `Long_Float`.

```ada
function Double_Declining_Balance (Cost, Salvage : Real; Life, Period : Count) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Depreciation (Long_Float);
R := P.Double_Declining_Balance (10_000.0, 1_000.0, 5, 1);
```

### `Sum_Of_Years_Digits`

**In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.

**Call:** in the package `Ricemath_Finite_Math.Depreciation`, instantiated for `Float` or `Long_Float`.

```ada
function Sum_Of_Years_Digits (Cost, Salvage : Real; Life, Period : Count) return Scalar_Result;
```

The call returns a `Scalar_Result`: read `Value` only when `Err.Kind = Ok`.

**Units and limits:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**Errors:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Depreciation (Long_Float);
R := P.Sum_Of_Years_Digits (10_000.0, 1_000.0, 5, 1);
```

### `Add`

**In plain words:** Adds two tables of numbers, cell by cell.

**Call:** in the package `Ricemath_Finite_Math.Matrix`, instantiated for `Float` or `Long_Float`.

```ada
procedure Add (Rows, Cols : Natural; A, B : Vector; Output : in out Vector; Err : out Error);
```

The matrix procedures write the result into `Output` and report a failure in `Err`.

**Units and limits:**

- `rows`, `cols`: the size of both matrices; 1 or more.
- `a`, `b`: the matrices; `rows * cols` finite numbers each.
- `out`: the result; `rows * cols` numbers.

**Result:** The sum is written to `out`.

**Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Matrix (Long_Float);
P.Add (2, 2, (1.0, 2.0, 3.0, 4.0), (4.0, 3.0, 2.0, 1.0), Output, Err);
```

### `Multiply`

**In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.

**Call:** in the package `Ricemath_Finite_Math.Matrix`, instantiated for `Float` or `Long_Float`.

```ada
procedure Multiply (M, K, P : Natural; A, B : Vector; Output : in out Vector; Err : out Error);
```

The matrix procedures write the result into `Output` and report a failure in `Err`.

**Units and limits:**

- `m`, `k`, `p`: `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns; each 1 or more.
- `a`, `b`: the matrices, finite.
- `out`: the result; `m * p` numbers.

**Result:** The product is written to `out`.

**Errors:** A size is 0 or too large, a list has the wrong length, or a number is not finite. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Matrix (Long_Float);
P.Multiply (2, 2, 2, (1.0, 2.0, 3.0, 4.0), (4.0, 3.0, 2.0, 1.0), Output, Err);
```

### `Power`

**In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.

**Call:** in the package `Ricemath_Finite_Math.Matrix`, instantiated for `Float` or `Long_Float`.

```ada
procedure Power (N : Natural; A : Vector; E : Exponent; Output, Work : in out Vector; Err : out Error);
```

The matrix procedures write the result into `Output` and report a failure in `Err`.

**Units and limits:**

- `n`: the size of the square matrix; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `e`: the power; a whole number, 0 or more.
- `out`: the result; `n * n` numbers.
- `work`: scratch space.

**Result:** The matrix to the power `e` is written to `out`.

**Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Matrix (Long_Float);
P.Power (2, (0.9, 0.1, 0.5, 0.5), 8, Output, Work, Err);
```

### `Determinant`

**In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.

**Call:** in the package `Ricemath_Finite_Math.Linsys`, instantiated for `Float` or `Long_Float`.

```ada
procedure Determinant (N : Natural; A : Vector; Work : in out Vector; Value : out Real; Err : out Error);
```

The matrix procedures write the result into `Output` and report a failure in `Err`.

**Units and limits:**

- `n`: the size; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `work`: scratch space.

**Result:** The determinant.

**Errors:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Linsys (Long_Float);
P.Determinant (2, (1.0, 2.0, 3.0, 4.0), Work, Value, Err);
```

### `Solve`

**In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.

**Call:** in the package `Ricemath_Finite_Math.Linsys`, instantiated for `Float` or `Long_Float`.

```ada
procedure Solve (N : Natural; A, B : Vector; X, Work : in out Vector; Err : out Error);
```

The matrix procedures write the result into `Output` and report a failure in `Err`.

**Units and limits:**

- `n`: the number of unknowns; 1 or more.
- `a`: the coefficient matrix; `n * n` finite numbers.
- `b`: the right-hand side; `n` finite numbers.
- `x`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The unknowns are written to `x`.

**Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular (it has no single answer). The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Linsys (Long_Float);
P.Solve (2, (2.0, 1.0, 1.0, 3.0), (3.0, 5.0), X, Work, Err);
```

### `Inverse`

**In plain words:** Finds the table that undoes another table.

**Call:** in the package `Ricemath_Finite_Math.Linsys`, instantiated for `Float` or `Long_Float`.

```ada
procedure Inverse (N : Natural; A : Vector; Output, Work : in out Vector; Err : out Error);
```

The matrix procedures write the result into `Output` and report a failure in `Err`.

**Units and limits:**

- `n`: the size; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `out`: the result; `n * n` numbers.
- `work`: scratch space.

**Result:** The inverse is written to `out`.

**Errors:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Linsys (Long_Float);
P.Inverse (2, (2.0, 1.0, 1.0, 3.0), Output, Work, Err);
```

### `Is_Row_Stochastic`

**In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.

**Call:** in the package `Ricemath_Finite_Math.Markov`, instantiated for `Float` or `Long_Float`.

```ada
procedure Is_Row_Stochastic (N : Natural; P : Vector; Tol : Real; Value : out Boolean; Err : out Error);
```

The matrix procedures write the result into `Output` and report a failure in `Err`.

**Units and limits:**

- `n`: the number of states; 1 or more.
- `p`: the matrix; `n * n` finite numbers.
- `tol`: the allowed error of a row sum; finite, 0 or more.

**Result:** `true` when the matrix is valid, `false` when it is not.

**Errors:** `n` is 0, a list has the wrong length, a number is not finite, or `tol` is below 0 or not finite. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package M is new Ricemath_Finite_Math.Markov (Long_Float);
M.Is_Row_Stochastic (2, (0.9, 0.1, 0.5, 0.5), 1.0e-12, Value, Err);
```

### `Distribution_After`

**In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.

**Call:** in the package `Ricemath_Finite_Math.Markov`, instantiated for `Float` or `Long_Float`.

```ada
procedure Distribution_After (N : Natural; P, Start : Vector; Steps : Natural; Output, Work : in out Vector; Err : out Error);
```

The matrix procedures write the result into `Output` and report a failure in `Err`.

**Units and limits:**

- `n`: the number of states; 1 or more.
- `p`: the transition matrix; `n * n` finite numbers.
- `start`: the chances at the start; `n` finite numbers.
- `steps`: the number of steps; a whole number, 0 or more.
- `out`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The chances after `steps` are written to `out`.

**Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. It does not check that `p` is valid. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package M is new Ricemath_Finite_Math.Markov (Long_Float);
M.Distribution_After (2, (0.9, 0.1, 0.5, 0.5), (1.0, 0.0), 10, Output, Work, Err);
```

### `Stationary_Distribution`

**In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.

**Call:** in the package `Ricemath_Finite_Math.Markov`, instantiated for `Float` or `Long_Float`.

```ada
procedure Stationary_Distribution (N : Natural; P : Vector; Output, Work : in out Vector; Err : out Error);
```

The matrix procedures write the result into `Output` and report a failure in `Err`.

**Units and limits:**

- `n`: the number of states; 1 or more.
- `p`: the transition matrix; `n * n` finite numbers.
- `out`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The long-term chances are written to `out`.

**Errors:** `n` is 0, a list has the wrong length, or a number is not finite. It fails when the system is singular, for example when the chain has more than one long-term answer. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package M is new Ricemath_Finite_Math.Markov (Long_Float);
M.Stationary_Distribution (2, (0.9, 0.1, 0.5, 0.5), Output, Work, Err);
```

### `Fundamental_Matrix`

**In plain words:** Tells you how often the chain visits each transient state before it stops.

**Call:** in the package `Ricemath_Finite_Math.Absorbing`, instantiated for `Float` or `Long_Float`.

```ada
procedure Fundamental_Matrix (T : Natural; Q : Vector; Output, Work : in out Vector; Err : out Error);
```

The matrix procedures write the result into `Output` and report a failure in `Err`.

**Units and limits:**

- `t`: the number of transient states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `out`: the result; `t * t` numbers.
- `work`: scratch space.

**Result:** The fundamental matrix is written to `out`.

**Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Absorbing (Long_Float);
P.Fundamental_Matrix (2, (0.5, 0.25, 0.25, 0.5), Output, Work, Err);
```

### `Expected_Steps`

**In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.

**Call:** in the package `Ricemath_Finite_Math.Absorbing`, instantiated for `Float` or `Long_Float`.

```ada
procedure Expected_Steps (T : Natural; Q : Vector; Output, Work : in out Vector; Err : out Error);
```

The matrix procedures write the result into `Output` and report a failure in `Err`.

**Units and limits:**

- `t`: the number of transient states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `out`: the result; `t` numbers.
- `work`: scratch space.

**Result:** The expected number of steps for each start state is written to `out`.

**Errors:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Absorbing (Long_Float);
P.Expected_Steps (2, (0.5, 0.25, 0.25, 0.5), Output, Work, Err);
```

### `Absorption_Probabilities`

**In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.

**Call:** in the package `Ricemath_Finite_Math.Absorbing`, instantiated for `Float` or `Long_Float`.

```ada
procedure Absorption_Probabilities (T, A : Natural; Q, R : Vector; Output, Work : in out Vector; Err : out Error);
```

The matrix procedures write the result into `Output` and report a failure in `Err`.

**Units and limits:**

- `t`: the number of transient states; 1 or more.
- `a`: the number of absorbing states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `r`: the exit matrix; `t * a` finite numbers.
- `out`: the result; `t * a` numbers.
- `work`: scratch space.

**Result:** The chances are written to `out`.

**Errors:** `t` or `a` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular. The error kind is `Invalid_Input`, `Length_Mismatch`, `Singular`, `No_Value` or `No_Solution`; `Message (Err)` gives the text.

**Example:**

```ada
package P is new Ricemath_Finite_Math.Absorbing (Long_Float);
P.Absorption_Probabilities (2, 1, (0.5, 0.25, 0.25, 0.5), (0.25, 0.25), Output, Work, Err);
```

## Linear programming

`Ricemath_Finite_Math.Simplex.Solve (Kind, C, A, Relations, B, Result, Err, On_Step)` finds the best value of a linear goal in exact fractions. `C` has n coefficients, `A` has m*n entries row by row, `B` has m limits; n and m are 1 to 64. `Result` has `Status`, `Objective`, `X`, `Slack`, `Dual`, `Reduced_Cost`, `Basis`, `Pivots` and `Alternative_Optima`. `On_Step` is an optional callback for each tableau. `Make`, `From_Int` and `From_Float` build `Frac` values; `Image` gives text such as `3/2`. A bad size gives `Invalid_Input` or `Length_Mismatch`; a fraction above 127 bits gives `No_Value`. The AUnit test `Simplex_Checks` replays `tests/data/simplex_cases.tsv`.

## Release notes

- **0.1.1 (in the repository, no tag yet):** the Ada package has all 42 functions, in `Float` and `Long_Float`. The version is the version of the Rust crate.
- Build the Ada package from a source checkout with the project file shown in Install.

## Measured inputs

Every call above stays as it is. A plain call with plain numbers does not change: same
signature, same errors, same result bits. This section is about the second form of a call.

A `Measured` is a value with a standard deviation (`Std_Dev`; zero means exact). A call with
`Measured` arguments has the same name and the same argument order. In this release the
measured calls exist for every function that has an uncertainty form in the C library: the
packages `Tvm`, `Periods_Rate`, `Payment_Parts`, `Annuity`, `Interest`, `Depreciation` and
`Amortization` (for example `Pmt`, `Fv`, `Rate`, `Ipmt`, `Annuity_Pv`, `Compound_Amount`,
`Declining_Balance`, `Total_Paid`).

```ada
Plain : constant I.Scalar_Result := I.Simple_Interest (1000.0, 0.05, 2.0);
R     : constant I.Measured_Result :=
  I.Simple_Interest ([1000.0, 10.0], [0.05, 0.001], [2.0, 0.0]);
--  Plain.Value = I.Meas.Value (R); I.Meas.Std_Dev (R) is the standard deviation.
--  R.Grad (1 .. R.Count) are the partial derivatives, in argument order.
--  I.Meas.Image (R.Note) is empty, or names the input that is near a limit.
```

A second example, with a plain call and a call with an uncertainty for `Total_Paid`
(`A` is an instance of `Amortization`; `Nper` stays plain):

```ada
Plain : constant A.Scalar_Result := A.Total_Paid (0.01, 12, 1000.0);
R     : constant A.Measured_Result :=
  A.Total_Paid ([0.01, 0.001], 12, [1000.0, 5.0]);
```

An optional last argument `Corr` is a symmetric correlation matrix with unit diagonal
(identity by default). A negative or nonfinite deviation gives an `Invalid_Input` error that
names `std_dev`. A nominal input that is out of range gives the same error as the plain call.
When a two-standard-deviation interval of an input leaves its range, the call still succeeds
and `R.Note` is `Near_Limit` with the input name. Reading `Value` or `Std_Dev` of an
unavailable output raises `Unavailable_Value`.

Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Bonds and day counts

The Ada packages `Ricemath_Finite_Math.Bonds` and `Ricemath_Finite_Math.Daycount` have all eight functions of [the note](expansion/bonds-and-day-counts.md). They are native ports of the Rust code, generic over a `Real` type (`Float` or `Long_Float`). This is mathematics, not advice: a contract can have other rules.

- `Bond` is a record: `Face`, `Coupon_Rate`, `Frequency`, `Periods`, `Redemption`, `Next_Coupon_Fraction`. `Bond_Price (B, Yield_Rate)` returns a `Price_Result` with `Dirty`, `Accrued` and `Clean`. `Bond_Yield (Dirty_Price, B)` returns the yearly yield in a `Scalar_Result`. `Bond_Duration (B, Yield_Rate)` returns `Macaulay`, `Modified`, `Convexity` and `Price_Change_1bp`.
- `Zero_Coupon_Price (Face, Yield_Rate, Frequency, Years)` and `Zero_Coupon_Yield (Price, Face, Frequency, Years)` handle a bond without coupons.
- A `Date` has `Year` (1 to 9999), `Month` and `Day`. `Days_Between (Start, End_Date)` gives whole days. `Day_Count_Factor (Start, End_Date, Method, Icma)` gives the exact `Numerator` and `Denominator` and the `Factor`. `Is_Leap_Year (Year)` tests a year. Only `Actual_Actual_Icma` reads `Icma` (`Present => True`, `Next_Coupon`, `Frequency`).
- Rates are decimals. Prices are in the currency of `Face`. Durations are in years.
- Every result record has an `Err` field. A bad input gives `Invalid_Input`. A price that no yield gives is `No_Solution`. A result that is not finite is `No_Value`. No exception crosses the call.
- `ada/tests/bonds_checks.adb` replays the reference files `bonds.tsv` and `daycount.tsv` of `tests/` with the bounds of the Rust test and tests one invalid input for each function.

## Licence

Licensed under the MIT licence or the Apache Licence 2.0, at your option.

## Dated cash flows

Present value and rate of return for cash flows on dates. This is mathematics, not advice. The generic package `Ricemath_Finite_Math.Dated (Real)` holds them. The plain call is `Xnpv (Rate, Amounts, Days)`: `Days` is a `Day_Vector` of whole day numbers, only the days after the first count, in a 365-day year. The result is a `Scalar_Result` in the unit of the amounts.

- `Npv_Dated`, `Xnpv`, `Xnpv_With`: present value.
- `Irr_Dated`, `Xirr`, and the procedure `Xirr_All (Amounts, Days, Low, High, Roots, Count, Err)`: the rate where the present value is 0.
- `Xnpv_U` and `Xirr_U`: an `Uncertain_Result` (`Value`, `Std_Dev`, `Err`) for independent inputs.

Errors are values: a day before the first day is `Invalid_Input` for `day_numbers`; no rate found is `No_Solution`; a short `Roots` is `Length_Mismatch` for `out`. `xnpv_dates` of Rust has no Ada function: it takes a Rust date record, so give `Xnpv` the day number.

```ada
package D is new Ricemath_Finite_Math.Dated (Long_Float);
Amounts : constant D.Vector := [-10000.0, 2750.0, 4250.0, 3250.0, 2750.0];
Days    : constant D.Day_Vector := [0, 60, 303, 411, 456];
V : constant D.Scalar_Result := D.Xnpv (0.09, Amounts, Days);
R : constant D.Scalar_Result := D.Xirr (Amounts, Days, 0.1);
```

<!-- expected output of the dated example -->

```text
dated xnpv 2086.647602
dated xirr 0.373363
```


## Whole loan and savings answers

Instantiate `Ricemath_Finite_Math.Whole_Task (Long_Float)` as `W`.
All four functions return records with `Err`; inspect `Err.Kind` before using
other fields. Amounts use one currency and are not rounded.

| Function | Result |
| --- | --- |
| `W.Loan_Summary (Principal, Rate_Percent_Per_Year, Payments_Per_Year, Payments, First_Payment)` | Payment, totals, first interest and principal, last date and schedule |
| `W.Loan_Compare (A, B)` | Payments, costs including fees, B-minus-A differences and cheaper loan |
| `W.Extra_Payment_Effect (Principal, Rate_Percent_Per_Year, Payments_Per_Year, Payments, Extra_Payment)` | Counts, interest before and after, savings and final payment |
| `W.Savings_Goal (Target, Start_Balance, Rate_Percent_Per_Year, Deposits_Per_Year, Deposits, W)` | Deposit, total deposits, start value, interest and whether start suffices |

The nominal annual percent must be finite and in 0..1000. Frequencies are 1,
2, 3, 4, 6, 12, 26 or 52; counts are 1..10000. Principal and target must be
positive; fees, extra payment and start balance must be nonnegative. Bad inputs
return `Invalid_Input` naming the field; nonfinite results return `No_Value`.
Dates use the Gregorian calendar, years 1..9999. Monthly dates stay anchored
to the first date, clipping the day to the destination month. Frequencies 26
and 52 use 14 and 7 days. A last date beyond 9999 returns `Invalid_Input`.
`Summary_Result.Schedule` is a `W.Loans.Schedule_State`; iterate it with
`W.Loans.Next_Period`.

For example, `W.Savings_Goal (10000.0, 0.0, 0.0, 12, 40)` returns a deposit
of 250.0 and zero interest. The methods reuse `Amortization` and `Annuity`;
see [the method derivations](methods/whole_task.md).

`Ricemath_Finite_Math.C_Status.Status_Name` returns the C status name.
`C_Status.Error_Kind_Name` decodes an argument-bearing code's low byte first.
Both accept `Interfaces.Integer_32` and return `"unknown"` for an unknown kind
or status. Native Ada errors continue to use `Message`.

## Technical notes

### Tests

The AUnit tests of `ada/tests/` replay the checked data of the repository in both `Float` and `Long_Float`. They also check this page. The gate requires `gprbuild` and fails if it is missing. Run them with `gprbuild -P ada/tests/ricemath_tests.gpr`, then run `target/ada/tests/test_runner` from `ada/tests`.

The test `tests/ada_uncertain_coverage.rs`, run by
`tools/gate.sh`, fails when a function with an uncertainty form has no Ada overload.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
