# ricemath-finite-math for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

## What it does

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with loans, savings, interest, the value of equipment, matrices and chances that change over time. The Java package `com.ricemath.finitemath` gives you all of them as static methods of the class `FiniteMath`. Each method has a `double` form and a `float` form.

The package needs Java 22 or newer. It uses the Foreign Function and Memory API of Java to call the C library `ricemath_finite_math_capi`. It uses no other package.

## Install

Install with Maven (the jar includes the C library):

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-finite-math</artifactId>
  <version>0.1.2</version>
</dependency>
```

Install with Gradle:

```groovy
implementation 'com.ricemath:ricemath-finite-math:0.1.2'
```

If the registry does not have this version, build it from the source:

Run Java with `--enable-native-access=ALL-UNNAMED`. The jar supports Linux (glibc),
macOS on x86_64 and aarch64, and Windows on x86_64. Windows aarch64 is not bundled.
The resource directories are `native/linux-x86_64`, `native/linux-aarch64`,
`native/macos-x86_64`, `native/macos-aarch64` and `native/windows-x86_64`.
The loader extracts its library to a private temporary directory, then unloads and
removes it when the process exits normally. Forced termination can leave temporary files.

For a custom build, set `-Dricemath.finite-math.lib=/full/path/to/library` or
`RICEMATH_FINITE_MATH_LIB`. The loader tries the property, the environment variable,
the bundled resource, then the system library path. If no library loads, its error
names the platform resource and the property to set.

To build from the source, run these steps in the repository root:

1. `cargo build --release -p ricemath-finite-math-capi`
2. `javac --release 22 -d out/classes $(find java/src/main/java -name '*.java')`
3. `jar --create --file out/ricemath-finite-math.jar -C out/classes .`
4. Run Java with `-Dricemath.finite-math.lib=<full path of the C library in target/release/>` and `--enable-native-access=ALL-UNNAMED`.

Java 22 or newer is needed. `bash java/ci.sh package` builds the Maven jar with resources
staged under `java/src/main/resources/native/`; the offline gate uses `jar` directly.

The Maven workflow builds the five libraries on real runners, collects them in one
jar, and replays that jar on each platform. A manual run only builds and tests.
Publication requires a pushed `v<version>` tag matching Cargo and the POM, after
all replays pass, with the `maven-central` environment. Its secrets are
`MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD` (Central user-token credentials),
`MAVEN_GPG_KEY` (base64-encoded signing key for the Maven GPG BC signer) and
`MAVEN_GPG_PASSPHRASE`. Missing secrets stop publication with a named error;
an existing version on Maven Central is left alone. Sources, javadoc and signatures
are attached during publication. No credentials belong in the repository.

## A complete example

```java
import com.ricemath.finitemath.FiniteMath;
import com.ricemath.finitemath.FiniteMathException;
import com.ricemath.finitemath.Period;
import com.ricemath.finitemath.When;

public class Example {
    public static void main(String[] args) {
        // A loan of 200000 at 6 % a year, paid every month for 30 years.
        double payment = FiniteMath.pmt(0.06 / 12, 360, 200000.0, 0.0, When.END);
        System.out.printf("Monthly payment: %.2f%n", payment);

        Period[] table = FiniteMath.schedule(0.06 / 12, 360, 200000.0);
        Period first = table[0];
        System.out.printf("Payment 1: interest %.2f, principal %.2f, balance %.2f%n",
                first.interest(), first.principal(), first.balance());

        try {
            FiniteMath.pmt(-1.0, 360, 200000.0, 0.0, When.END);
        } catch (FiniteMathException e) {
            System.out.println("Error kind: " + e.kind());
            System.out.println("Input: " + e.field());
            System.out.println("Reason: " + e.reason());
        }
    }
}
```

Run it with `java --enable-native-access=ALL-UNNAMED -cp ricemath-finite-math-0.1.2.jar:. Example`. It prints:

```text
Monthly payment: -1199.10
Payment 1: interest 1000.00, principal 199.10, balance 199800.90
Error kind: INVALID_INPUT
Input: rate
Reason: must be finite and greater than -1
```

Money that you pay out is negative, so the payment is negative. A rate is a decimal for one period: 0.005 means 0.5 % a month. A period count and a rate must use the same step.

## How to read an error

A method throws `FiniteMathException` (an unchecked exception) when the library rejects an input. The exception has these methods:

- `kind()`: the `ErrorKind`: `INVALID_INPUT`, `LENGTH_MISMATCH`, `SINGULAR`, `NO_VALUE`, `NO_SOLUTION`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `field()`: the name of the input that the library names, for example `rate`.
- `reason()`: a short text.
- `position()`: the place of the argument in the call of the C function, or -1.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()`: extra numbers; each is empty when the library did not set it.
- `function()`: the Java method that failed.

The error stops only the call. Your program goes on, and you can call the next method. A method never gives you a status code as a number. An array of the wrong length gives `LENGTH_MISMATCH` before the C library runs. A `null` value for an array or for `when` gives a `NullPointerException`.

## Memory and threads

Each call uses its own confined arena and keeps no memory after it returns. The methods keep no state, so you can call them from many threads at the same time.

## Callbacks

No function of the C library takes a callback, so no method takes a functional interface.

## Plain calls do not change

Plain calls do not change. A call with `double` or `float` arguments keeps its signature, its return type, its result bits and its error messages. It needs no new argument and no new dependency, and it runs no uncertainty code.

## Measured inputs and uncertainty

When an input comes from a measurement, give it as a `Measured` value: a number and its standard deviation. The standard deviation is in the same unit as the number. It is finite and not negative; a bad one throws `FiniteMathException` with the kind `INVALID_STD_DEV`. Use `Measured.exact(x)` for an input with no uncertainty (standard deviation 0). A measured call returns an `UncertainResult` with `value()`, `stdDev()`, `gradient()` (one partial derivative for each real input, in the plain order) and `warnings()`.

The plain call and the measured call side by side:

```java
double plain = FiniteMath.pmt(0.06 / 12, 360, 200000.0, 0.0, When.END);

UncertainResult measured = FiniteMath.pmt(
        new Measured(0.06 / 12, 0.0002),   // rate, standard deviation 0.0002
        Measured.exact(360),               // nper, exact
        new Measured(200000.0, 1000.0),    // pv, standard deviation 1000
        Measured.exact(0.0),               // fv, exact
        When.END);
System.out.println(plain + " and " + measured.value() + " +/- " + measured.stdDev());
```

The `value()` of the measured call has the bits of the plain call. `stdDev()` is the propagated standard deviation, in the unit of the result.

A warning has a `kind()` and the `input()` that it concerns. The kind `near_limit` means that an input is close to a corner or to the limit of its range: the result is given, but treat the standard deviation with care. When the library cannot give the outputs, `isAvailable()` is false and `unavailableReason()` says why; `value()`, `stdDev()` and `gradient()` then throw `FiniteMathException` with the kind `UNAVAILABLE_OUTPUT`. A point where the plain function fails throws the same kind of error as the plain call, and the error names the input.

Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Functions

Names are in lowerCamelCase. A `uint32` input is a Java `long` in the range 0 to 4294967295. A slice is a `double[]` or a `float[]`. The text of each function below says what it does, what it needs and what it gives.

## Loans and savings over time

These functions use the sign rule: money that you pay out is negative, and money that you receive is positive. Each `rate` is the rate for one period (for example, the yearly rate divided by 12 for monthly payments), written as a decimal (0.05 means 5 %). `when` is `When.END` (pay at the end of each period, the default) or `When.BEGIN` (pay at the start).

### fv

**Java:** `FiniteMath.fv(double rate, double nper, double pmt, double pv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period, in your currency; finite.
- `pv`: amount at the start, in your currency; finite.
- `when`: `When.END` or `When.BEGIN`.

**Result:** The future value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large for the float type.

**Method:** Closed form of compound growth, with a stable form when the rate is near 0.

### pv

**Java:** `FiniteMath.pv(double rate, double nper, double pmt, double fv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, 0 or more.
- `pmt`: payment in each period; finite.
- `fv`: amount at the end; finite.
- `when`: `When.END` or `When.BEGIN`.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It also fails when the result is too large.

**Method:** Closed form of discounting, with a stable form when the rate is near 0.

### pmt

**Java:** `FiniteMath.pmt(double rate, double nper, double pv, double fv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of periods; finite, greater than 0.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When.END` or `When.BEGIN`.

**Result:** The payment in each period, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below. It also fails when the result is too large.

**Method:** Solves the time value of money equation for the payment.

## Number of periods and rate

These functions find an unknown number of periods or an unknown rate. The sign rule of the first group applies.

### nper

**Java:** `FiniteMath.nper(double rate, double pmt, double pv, double fv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When.END` or `When.BEGIN`.

**Result:** The number of periods. It can have a fraction.

**It fails when:** An input is not finite, or `rate` is -1 or less. It gives no value when the payment is 0 at a rate of 0, or when the logarithm has no real answer.

**Method:** Solves the time value of money equation for the number of periods with a logarithm.

### rate

**Java:** `FiniteMath.rate(double nper, double pmt, double pv, double fv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.

**Inputs:**

- `nper`: number of periods; finite, greater than 0.
- `pmt`: payment in each period; finite.
- `pv`: amount at the start; finite.
- `fv`: amount at the end; finite.
- `when`: `When.END` or `When.BEGIN`.

**Result:** The rate for one period, as a decimal.

**It fails when:** An input is not finite, or `nper` is 0 or below. It gives no solution when the search finds no root.

**Method:** Searches for the root of the time value of money equation on a grid, then refines it.

## Interest and principal in a payment

These functions split one payment of a loan into interest and principal. The sign rule applies.

### ipmt

**Java:** `FiniteMath.ipmt(double rate, long per, double nper, double pv, double fv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `When.END` or `When.BEGIN`.

**Result:** The interest part of payment number `per`.

**It fails when:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`.

**Method:** Takes the balance before the payment and multiplies it by the rate.

### ppmt

**Java:** `FiniteMath.ppmt(double rate, long per, double nper, double pv, double fv, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `per`: the payment number; a whole number from 1 to `nper`.
- `nper`: number of periods; finite, greater than 0.
- `pv`: loan amount; finite.
- `fv`: amount left at the end; finite.
- `when`: `When.END` or `When.BEGIN`.

**Result:** The principal part of payment number `per`.

**It fails when:** An input is not finite, `rate` is -1 or less, `nper` is 0 or below, or `per` is outside 1 to `nper`.

**Method:** Takes the whole payment and subtracts the interest part.

## Cash flows

A cash flow list holds amounts at equal time steps. The first amount is today. A negative amount is a payment, and a positive amount is a receipt.

### npv

**Java:** `FiniteMath.npv(double rate, double[] values)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.

**Inputs:**

- `rate`: decimal rate per step; finite, greater than -1.
- `values`: the amounts; at least one, all finite.

**Result:** The net present value, in your currency.

**It fails when:** `rate` is not finite or is -1 or less, `values` is empty, or an amount is not finite.

**Method:** Divides each amount by the growth factor of its time step and adds them.

### irr

**Java:** `FiniteMath.irr(double[] values)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both a negative and a positive amount.

**Result:** The internal rate of return per time step, as a decimal.

**It fails when:** Fewer than two amounts, or an amount is not finite. It gives no solution when all amounts have one sign, or when the search finds no root.

**Method:** Searches for the rate where the net present value is 0.

### mirr

**Java:** `FiniteMath.mirr(double[] values, double financeRate, double reinvestRate)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.

**Inputs:**

- `values`: the amounts; at least two, all finite, with both signs.
- `finance_rate`: decimal rate that you pay on money you borrow; finite, greater than -1.
- `reinvest_rate`: decimal rate that you earn on gains; finite, greater than -1.

**Result:** The modified internal rate of return per time step.

**It fails when:** Fewer than two amounts, an amount or a rate is not finite, or a rate is -1 or less. It gives no solution when all amounts have one sign.

**Method:** Compares the grown receipts with the discounted payments and takes a root.

## Interest and rates

Rates are decimals (0.05 means 5 %). Match the time unit of the rate and the time.

### simple_interest

**Java:** `FiniteMath.simpleInterest(double principal, double rate, double time)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.

**Inputs:**

- `principal`: starting amount; finite.
- `rate`: decimal rate per time unit; finite.
- `time`: number of time units; finite, 0 or more.

**Result:** The interest earned, in your currency.

**It fails when:** An input is not finite or `time` is below 0.

**Method:** Multiplies principal, rate and time.

### compound_amount

**Java:** `FiniteMath.compoundAmount(double principal, double annualRate, long periodsPerYear, double years)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how much money you have after interest is added to the amount again and again.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

**It fails when:** An input is not finite, `years` is below 0, `periods_per_year` is 0, or the rate for one period is -1 or less.

**Method:** Raises the growth factor of one period to the number of periods.

### continuous_amount

**Java:** `FiniteMath.continuousAmount(double principal, double annualRate, double years)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how much money you have when interest is added at every moment.

**Inputs:**

- `principal`: starting amount; finite.
- `annual_rate`: decimal yearly rate; finite.
- `years`: time in years; finite, 0 or more.

**Result:** The total amount, in your currency.

**It fails when:** An input is not finite or `years` is below 0.

**Method:** Multiplies the principal by the exponential of rate times years.

### effective_rate

**Java:** `FiniteMath.effectiveRate(double nominalRate, long periodsPerYear)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.

**Inputs:**

- `nominal_rate`: the quoted decimal yearly rate; finite.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The effective yearly rate, as a decimal.

**It fails when:** `nominal_rate` is not finite, `periods_per_year` is 0, or the rate for one period is -1 or less.

**Method:** Raises the growth factor of one period to the number of periods and subtracts 1.

### nominal_rate

**Java:** `FiniteMath.nominalRate(double effectiveRate, long periodsPerYear)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.

**Inputs:**

- `effective_rate`: the real decimal yearly rate; finite, greater than -1.
- `periods_per_year`: how many times a year interest is added; a whole number, 1 or more.

**Result:** The quoted yearly rate, as a decimal.

**It fails when:** `effective_rate` is not finite or is -1 or less, or `periods_per_year` is 0.

**Method:** Takes the root of the growth factor and scales the result.

### time_to_multiple

**Java:** `FiniteMath.timeToMultiple(double rate, double multiple)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.

**Inputs:**

- `rate`: decimal rate per time unit; finite, greater than -1.
- `multiple`: the growth factor you want (2 means double); finite, greater than 0.

**Result:** The time, in the time unit of the rate.

**It fails when:** `rate` is not finite or is -1 or less, or `multiple` is not finite or is 0 or below. It gives no value when `rate` is 0.

**Method:** Divides the logarithm of the multiple by the logarithm of the growth factor.

## Annuities

An annuity is a series of equal payments. `rate` is a decimal rate per period.

### annuity_pv

**Java:** `FiniteMath.annuityPv(double rate, double nper, double payment, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you what a series of equal payments is worth today.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `When.END` or `When.BEGIN`.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large.

**Method:** Sums the discounted payments with a closed form.

### annuity_fv

**Java:** `FiniteMath.annuityFv(double rate, double nper, double payment, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how much a series of equal payments grows to by the end.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: amount of each payment; finite.
- `when`: `When.END` or `When.BEGIN`.

**Result:** The future value, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is below 0. It gives no value when the result is too large.

**Method:** Sums the grown payments with a closed form.

### growing_annuity_pv

**Java:** `FiniteMath.growingAnnuityPv(double rate, double growth, double nper, double payment)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth of the payment per period; finite, greater than -1.
- `nper`: number of payments; finite, 0 or more.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, `rate` or `growth` is -1 or less, or `nper` is below 0. It gives no value when the result is not finite.

**Method:** Sums the discounted growing payments with a closed form.

### perpetuity

**Java:** `FiniteMath.perpetuity(double rate, double payment, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than 0.
- `payment`: amount of each payment; finite.
- `when`: `When.END` or `When.BEGIN`.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite or `rate` is -1 or less. It gives no value when `rate` is 0 or below.

**Method:** Divides the payment by the rate.

### growing_perpetuity

**Java:** `FiniteMath.growingPerpetuity(double rate, double growth, double payment)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you what a never-ending payment that grows each period is worth today.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `growth`: decimal growth per period; finite, greater than -1; less than `rate`.
- `payment`: the first payment; finite.

**Result:** The present value, in your currency.

**It fails when:** An input is not finite, or `rate` or `growth` is -1 or less. It gives no value when `rate` is not above `growth`.

**Method:** Divides the first payment by the rate minus the growth.

### sinking_fund_payment

**Java:** `FiniteMath.sinkingFundPayment(double rate, double nper, double futureValue, When when)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how much to save in each period to reach a target amount.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; finite, greater than 0.
- `future_value`: the target amount; finite.
- `when`: `When.END` or `When.BEGIN`.

**Result:** The payment in each period, in your currency.

**It fails when:** An input is not finite, `rate` is -1 or less, or `nper` is 0 or below.

**Method:** Divides the target by the growth factor of an annuity.

## Loan tables

These functions work on a loan that you pay back with equal payments. `nper` is a whole number of payments.

### schedule

**Java:** `FiniteMath.schedule(double rate, long nper, double principal)` returns `Period[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** An array of `Period` records, one for each payment. A `Period` has `number`, `payment`, `interest`, `principal` and `balance`. The `float` form gives `PeriodF32` records.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**Method:** Computes the level payment, then steps through the periods one by one.

### balance_after

**Java:** `FiniteMath.balanceAfter(double rate, long nper, double principal, long k)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how much you still owe on a loan after some payments.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.
- `k`: the number of payments made; a whole number from 0 to `nper`.

**Result:** The balance, in your currency. It is 0 when `k` equals `nper`.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, `nper` is 0, or `k` is above `nper`.

**Method:** Uses a closed form for the balance of a level-payment loan.

### total_interest

**Java:** `FiniteMath.totalInterest(double rate, long nper, double principal)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how much interest you pay over the whole life of a loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The total interest, in your currency.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**Method:** Multiplies the level payment by `nper` and subtracts the principal.

### total_paid

**Java:** `FiniteMath.totalPaid(double rate, long nper, double principal)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the total of all payments of a loan.

**Inputs:**

- `rate`: decimal rate per period; finite, greater than -1.
- `nper`: number of payments; a whole number, 1 or more.
- `principal`: loan amount; finite.

**Result:** The sum of all payments, in your currency.

**It fails when:** `rate` or `principal` is not finite, `rate` is -1 or less, or `nper` is 0.

**Method:** Multiplies the level payment by `nper`.

## Depreciation

Depreciation spreads the cost of an asset over its life. `salvage` is the value at the end of the life.

### straight_line

**Java:** `FiniteMath.straightLine(double cost, double salvage, long life)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.

**Result:** The depreciation of one period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, or `life` is 0.

**Method:** Subtracts the salvage from the cost and divides by the life.

### declining_balance

**Java:** `FiniteMath.decliningBalance(double cost, double salvage, long life, long period)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`.

**Method:** Uses the fixed rate that takes the cost down to the salvage.

### double_declining_balance

**Java:** `FiniteMath.doubleDecliningBalance(double cost, double salvage, long life, long period)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`.

**Method:** Takes twice the straight-line rate of the remaining value, and stops at the salvage.

### sum_of_years_digits

**Java:** `FiniteMath.sumOfYearsDigits(double cost, double salvage, long life, long period)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.

**Inputs:**

- `cost`: price of the asset; finite, greater than 0.
- `salvage`: value at the end of life; finite, from 0 to `cost`.
- `life`: number of periods; a whole number, 1 or more.
- `period`: the period you ask about; a whole number from 1 to `life`.

**Result:** The depreciation of that period, in your currency.

**It fails when:** `cost` is not finite or not above 0, `salvage` is outside 0 to `cost`, `life` is 0, or `period` is outside 1 to `life`.

**Method:** Multiplies the depreciable amount by the years left over the sum of all year numbers.

## Matrices

In Java you pass a matrix as a flat `double[]` (or `float[]`), row by row, together with its size. The method gives the result as a new array.

A matrix is a table of numbers. You pass it as one flat list, row by row. All sizes must be 1 or more. Each list must have exactly the right length. You pass an output list, and the function writes into it. Some functions also need a `work` list for scratch space.

### add

**Java:** `FiniteMath.add(int rows, int cols, double[] a, double[] b)` returns `double[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Adds two tables of numbers, cell by cell.

**Inputs:**

- `rows`, `cols`: the size of both matrices; 1 or more.
- `a`, `b`: the matrices; `rows * cols` finite numbers each.
- `out`: the result; `rows * cols` numbers.

**Result:** The sum is written to `out`.

**It fails when:** A size is 0 or too large, a list has the wrong length, or a number is not finite.

**Method:** Adds each pair of cells.

### multiply

**Java:** `FiniteMath.multiply(int m, int k, int p, double[] a, double[] b)` returns `double[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.

**Inputs:**

- `m`, `k`, `p`: `a` has `m` rows and `k` columns, `b` has `k` rows and `p` columns; each 1 or more.
- `a`, `b`: the matrices, finite.
- `out`: the result; `m * p` numbers.

**Result:** The product is written to `out`.

**It fails when:** A size is 0 or too large, a list has the wrong length, or a number is not finite.

**Method:** Takes the sum of products of each row of `a` with each column of `b`.

### power

**Java:** `FiniteMath.power(int n, double[] a, long e)` returns `double[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.

**Inputs:**

- `n`: the size of the square matrix; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `e`: the power; a whole number, 0 or more.
- `out`: the result; `n * n` numbers.
- `work`: scratch space.

**Result:** The matrix to the power `e` is written to `out`.

**It fails when:** `n` is 0 or too large, a list has the wrong length, or a number is not finite.

**Method:** Multiplies by repeated squaring.

## Linear systems

These functions work on a square matrix with `n` rows and `n` columns, in one flat list, row by row. They need a `work` list for scratch space.

### determinant

**Java:** `FiniteMath.determinant(int n, double[] a)` returns `double`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.

**Inputs:**

- `n`: the size; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `work`: scratch space.

**Result:** The determinant.

**It fails when:** `n` is 0 or too large, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows.

**Method:** Eliminates row by row with pivots and multiplies the pivots.

### solve

**Java:** `FiniteMath.solve(int n, double[] a, double[] b)` returns `double[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.

**Inputs:**

- `n`: the number of unknowns; 1 or more.
- `a`: the coefficient matrix; `n * n` finite numbers.
- `b`: the right-hand side; `n` finite numbers.
- `x`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The unknowns are written to `x`.

**It fails when:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular (it has no single answer).

**Method:** Eliminates with pivots, then solves backwards.

### inverse

**Java:** `FiniteMath.inverse(int n, double[] a)` returns `double[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Finds the table that undoes another table.

**Inputs:**

- `n`: the size; 1 or more.
- `a`: the matrix; `n * n` finite numbers.
- `out`: the result; `n * n` numbers.
- `work`: scratch space.

**Result:** The inverse is written to `out`.

**It fails when:** `n` is 0 or too large, a list has the wrong length, a number is not finite, or the matrix is singular.

**Method:** Eliminates with pivots on the matrix next to the identity matrix.

## Markov chains

A Markov chain is a set of states with a chance to move from each state to each other state. The transition matrix `p` has `n * n` numbers, row by row. Row `i` holds the chances to move from state `i`. Each row sums to 1.

### is_row_stochastic

**Java:** `FiniteMath.isRowStochastic(int n, double[] p, double tol)` returns `boolean`. The same method with `float` arguments gives the single precision form.

**In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.

**Inputs:**

- `n`: the number of states; 1 or more.
- `p`: the matrix; `n * n` finite numbers.
- `tol`: the allowed error of a row sum; finite, 0 or more.

**Result:** `true` when the matrix is valid, `false` when it is not.

**It fails when:** `n` is 0, a list has the wrong length, a number is not finite, or `tol` is below 0 or not finite.

**Method:** Checks each entry and compares each row sum with 1.

### distribution_after

**Java:** `FiniteMath.distributionAfter(int n, double[] p, double[] start, long steps)` returns `double[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.

**Inputs:**

- `n`: the number of states; 1 or more.
- `p`: the transition matrix; `n * n` finite numbers.
- `start`: the chances at the start; `n` finite numbers.
- `steps`: the number of steps; a whole number, 0 or more.
- `out`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The chances after `steps` are written to `out`.

**It fails when:** `n` is 0, a list has the wrong length, or a number is not finite. It gives no value when the arithmetic overflows. It does not check that `p` is valid.

**Method:** Multiplies the start vector by the matrix power.

### stationary_distribution

**Java:** `FiniteMath.stationaryDistribution(int n, double[] p)` returns `double[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.

**Inputs:**

- `n`: the number of states; 1 or more.
- `p`: the transition matrix; `n * n` finite numbers.
- `out`: the result; `n` numbers.
- `work`: scratch space.

**Result:** The long-term chances are written to `out`.

**It fails when:** `n` is 0, a list has the wrong length, or a number is not finite. It fails when the system is singular, for example when the chain has more than one long-term answer.

**Method:** Solves the balance equations together with the rule that the chances sum to 1.

## Absorbing chains

An absorbing chain has states that it never leaves. The matrix `q` holds the chances to move between the other states (transient states). The matrix `r` holds the chances to move from a transient state into an absorbing state.

### fundamental_matrix

**Java:** `FiniteMath.fundamentalMatrix(int t, double[] q)` returns `double[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how often the chain visits each transient state before it stops.

**Inputs:**

- `t`: the number of transient states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `out`: the result; `t * t` numbers.
- `work`: scratch space.

**Result:** The fundamental matrix is written to `out`.

**It fails when:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular.

**Method:** Inverts the identity matrix minus `q`.

### expected_steps

**Java:** `FiniteMath.expectedSteps(int t, double[] q)` returns `double[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.

**Inputs:**

- `t`: the number of transient states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `out`: the result; `t` numbers.
- `work`: scratch space.

**Result:** The expected number of steps for each start state is written to `out`.

**It fails when:** `t` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular.

**Method:** Sums each row of the fundamental matrix.

### absorption_probabilities

**Java:** `FiniteMath.absorptionProbabilities(int t, int a, double[] q, double[] r)` returns `double[]`. The same method with `float` arguments gives the single precision form.

**In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.

**Inputs:**

- `t`: the number of transient states; 1 or more.
- `a`: the number of absorbing states; 1 or more.
- `q`: the transient matrix; `t * t` finite numbers.
- `r`: the exit matrix; `t * a` finite numbers.
- `out`: the result; `t * a` numbers.
- `work`: scratch space.

**Result:** The chances are written to `out`.

**It fails when:** `t` or `a` is 0 or too large, a list has the wrong length, or a number is not finite. It fails when the matrix is singular.

**Method:** Multiplies the fundamental matrix by `r`.


## Functions without a Java method

These functions of the C header have no Java method. Each has a reason.

- `rm_finite_error_kind`: a status code never goes back to you as a number; the exception has the kind as an `ErrorKind`.

`FiniteMath.version()` gives the version of the C library.

## Dated cash flows

Present value and rate of return for cash flows on dates. Each method has a `double` and a `float` form.
A date can be a `java.time.LocalDate` (use `toLocalDate()` to cut a date-time to its day) or a 64-bit day number.
The C library takes day numbers; only the days after the first day count. A year has 365 days.
A day before the first day is an error (`ErrorKind.INVALID_INPUT`, field `day_numbers`).
This is mathematics, not advice.

- `FiniteMath.xnpv(rate, amounts, dates)`: present value of `amounts` at the `dates`, discounted to the first date. Result: a number in the unit of the amounts.
- `FiniteMath.xnpvWith(rate, amounts, dayNumbers, yearDays)`: the same with `yearDays` days in a year.
- `FiniteMath.xirr(amounts, dates, guess)`: the rate where the present value is 0, nearest to `guess` (0.1 is usual). It fails with `NO_SOLUTION` when the amounts do not have both signs or no rate is found.
- `FiniteMath.xirrAll(amounts, dayNumbers, low, high)`: all rates between `low` and `high`, at most 64.
- `FiniteMath.npvDated(rate, amounts, times)` and `FiniteMath.irrDated(amounts, times)`: the same with times in years.
- `FiniteMath.xnpvU(rate, rateStdDev, amounts, amountStdDevs, dayNumbers)` and `FiniteMath.xirrU(amounts, amountStdDevs, dayNumbers, guess)`: a `Measured` with the result and its standard deviation; the inputs are independent.

`xnpv_dates` of the Rust crate has no own method: `xnpv` with `LocalDate` dates does the same.

```java
double[] amounts = {-10000, 2750, 4250, 3250, 2750};
long[] days = {0, 60, 303, 411, 456};
System.out.printf("dated xnpv %.6f%n", FiniteMath.xnpv(0.09, amounts, days));
System.out.printf("dated xirr %.6f%n", FiniteMath.xirr(amounts, days, 0.1));
```

Output:

```text
dated xnpv 2086.647602
dated xirr 0.373363
```

## Release notes

- **Java 0.1.0:** First release of the Java package. It has all 42 functions, for `double` and `float`, and it replays the reference results of the library.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-finite-math/issues). The Java files are at https://github.com/ricemath/ricemath-finite-math/tree/main/java .

## Bonds and day counts

These methods are mathematics, not advice. The plain call comes first: `FiniteMath.bondPrice(face, couponRate, frequency, periods, redemption, nextCouponFraction, yieldRate)` gives a `Bonds.Price` (dirty, accrued, clean). `bondYield(dirtyPrice, face, couponRate, frequency, periods, redemption, nextCouponFraction)` gives the yield a year. `bondDuration(...)` takes the arguments of `bondPrice` and gives a `Bonds.Duration` (Macaulay, modified, convexity, price change for one basis point). `zeroCouponPrice(face, yieldRate, frequency, years)` and `zeroCouponYield(price, face, frequency, years)` price a bond that pays only its face value. `dayCountFactor(start, end, convention, nextCoupon, frequency)` gives a `Bonds.DayCount` (numerator, denominator, factor); a date is an `int[] {year, month, day}`, and `nextCoupon` and `frequency` are read only by `Bonds.Convention.ACTUAL_ACTUAL_ICMA` (pass `null` and 0 otherwise). `daysBetween(start, end)` gives the days, and `isLeapYear(year)` tells a leap year. Each method that takes numbers has a `float` form, except `dayCountFactorF32`, which is a separate name because its arguments have no float. Inputs are in your currency, decimal rates a year and years. A bad input throws `FiniteMathException` with the kind `INVALID_INPUT`. Example:

```java
Bonds.Price p = FiniteMath.bondPrice(100.0, 0.05, 2, 10, 100.0, 1.0, 0.04);
System.out.printf("%.6f %.6f%n", p.dirty(), p.clean());
```

Output:

```text
104.491293 104.491293
```

- `rm_finite_day_count_factor_f32`: offered as `FiniteMath.dayCountFactorF32`; its arguments have no float, so Java cannot tell it from `dayCountFactor` by the types.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Loan and savings summaries

These methods call the C library once and return immutable records in `WholeTask`.
Rates here are **percent a year** (6.4 means 6.4 %), rather than decimal rates per period.
Amounts are positive. All numeric inputs must be finite.

| Java method | Inputs | Result |
| --- | --- | --- |
| `FiniteMath.loanSummary(principal, ratePercentPerYear, paymentsPerYear, payments, firstDate)` | Amount borrowed, annual rate, frequency, payment count and `LocalDate` of the first payment | `WholeTask.LoanSummary`: payment, total paid, total interest, first interest and principal, last payment date |
| `FiniteMath.loanCompare(a, b)` | Two `WholeTask.LoanTerms(principal, ratePercentPerYear, paymentsPerYear, payments, fees)` records | `WholeTask.LoanComparison`: both payments and total costs, second minus first differences, and `WholeTask.Cheaper.FIRST`, `SECOND` or `EQUAL` |
| `FiniteMath.extraPaymentEffect(principal, ratePercentPerYear, paymentsPerYear, payments, extraPayment)` | Loan terms and a fixed extra amount each payment | `WholeTask.ExtraPaymentEffect`: regular payment, payment counts before and after, payments saved, interest before and after, interest saved and last payment amount |
| `FiniteMath.savingsGoal(target, startBalance, ratePercentPerYear, depositsPerYear, deposits, when)` | Target, initial balance, annual rate, frequency, count and `When` | `WholeTask.SavingsGoal`: deposit, total deposits, future value of the starting balance, interest earned and whether the target needs no deposits |

Principal and target must be above zero. The rate is from 0 to 1000 percent.
Payment and deposit frequencies are 1, 2, 3, 4, 6, 12, 26 or 52 a year; counts are from 1 to 10000.
Fees, the extra payment and the starting balance must be nonnegative.
Dates have years from 1 to 9999. Monthly dates count from the first payment date and clamp
at month end; frequencies 26 and 52 use steps of 14 and 7 days.
Use `FiniteMath.schedule` separately for a payment table. These records contain no schedule.
Invalid values throw `FiniteMathException`; null records, dates and timing throw `NullPointerException`.
For measured inputs use the existing measured payment, total-interest and total-paid methods.

## C error names

`FiniteMath.errorKindName(int code)` returns the C error kind name, such as `invalid_input`.
It masks encoded argument bits, as the C helper does. `FiniteMath.statusName(int status)` returns
the exact raw status name, including `ok` for zero and `unknown` for an unrecognized or encoded status.
These helpers also accept values obtained by a caller from another C binding. Ordinary Java
calculations still throw `FiniteMathException` and do not return numeric status codes.

The C ratio and integer forms have separate language tasks:

- `rm_finite_annuity_fv_i64`: the forms of this language come with its own task.
- `rm_finite_annuity_fv_ratio`: the forms of this language come with its own task.
- `rm_finite_annuity_pv_i64`: the forms of this language come with its own task.
- `rm_finite_annuity_pv_ratio`: the forms of this language come with its own task.
- `rm_finite_balance_after_i64`: the forms of this language come with its own task.
- `rm_finite_balance_after_ratio`: the forms of this language come with its own task.
- `rm_finite_compound_amount_i64`: the forms of this language come with its own task.
- `rm_finite_compound_amount_ratio`: the forms of this language come with its own task.
- `rm_finite_continuous_amount_i64`: the forms of this language come with its own task.
- `rm_finite_continuous_amount_ratio`: the forms of this language come with its own task.
- `rm_finite_declining_balance_i64`: the forms of this language come with its own task.
- `rm_finite_declining_balance_ratio`: the forms of this language come with its own task.
- `rm_finite_double_declining_balance_i64`: the forms of this language come with its own task.
- `rm_finite_double_declining_balance_ratio`: the forms of this language come with its own task.
- `rm_finite_effective_rate_i64`: the forms of this language come with its own task.
- `rm_finite_effective_rate_ratio`: the forms of this language come with its own task.
- `rm_finite_fv_i64`: the forms of this language come with its own task.
- `rm_finite_fv_ratio`: the forms of this language come with its own task.
- `rm_finite_growing_annuity_pv_i64`: the forms of this language come with its own task.
- `rm_finite_growing_annuity_pv_ratio`: the forms of this language come with its own task.
- `rm_finite_growing_perpetuity_i64`: the forms of this language come with its own task.
- `rm_finite_growing_perpetuity_ratio`: the forms of this language come with its own task.
- `rm_finite_ipmt_i64`: the forms of this language come with its own task.
- `rm_finite_ipmt_ratio`: the forms of this language come with its own task.
- `rm_finite_nominal_rate_i64`: the forms of this language come with its own task.
- `rm_finite_nominal_rate_ratio`: the forms of this language come with its own task.
- `rm_finite_nper_i64`: the forms of this language come with its own task.
- `rm_finite_nper_ratio`: the forms of this language come with its own task.
- `rm_finite_perpetuity_i64`: the forms of this language come with its own task.
- `rm_finite_perpetuity_ratio`: the forms of this language come with its own task.
- `rm_finite_pmt_i64`: the forms of this language come with its own task.
- `rm_finite_pmt_ratio`: the forms of this language come with its own task.
- `rm_finite_ppmt_i64`: the forms of this language come with its own task.
- `rm_finite_ppmt_ratio`: the forms of this language come with its own task.
- `rm_finite_pv_i64`: the forms of this language come with its own task.
- `rm_finite_pv_ratio`: the forms of this language come with its own task.
- `rm_finite_rate_i64`: the forms of this language come with its own task.
- `rm_finite_rate_ratio`: the forms of this language come with its own task.
- `rm_finite_simple_interest_i64`: the forms of this language come with its own task.
- `rm_finite_simple_interest_ratio`: the forms of this language come with its own task.
- `rm_finite_sinking_fund_payment_i64`: the forms of this language come with its own task.
- `rm_finite_sinking_fund_payment_ratio`: the forms of this language come with its own task.
- `rm_finite_straight_line_i64`: the forms of this language come with its own task.
- `rm_finite_straight_line_ratio`: the forms of this language come with its own task.
- `rm_finite_sum_of_years_digits_i64`: the forms of this language come with its own task.
- `rm_finite_sum_of_years_digits_ratio`: the forms of this language come with its own task.
- `rm_finite_time_to_multiple_i64`: the forms of this language come with its own task.
- `rm_finite_time_to_multiple_ratio`: the forms of this language come with its own task.
- `rm_finite_total_interest_i64`: the forms of this language come with its own task.
- `rm_finite_total_interest_ratio`: the forms of this language come with its own task.
- `rm_finite_total_paid_i64`: the forms of this language come with its own task.
- `rm_finite_total_paid_ratio`: the forms of this language come with its own task.
- `rm_finite_zero_coupon_price_i64`: the forms of this language come with its own task.
- `rm_finite_zero_coupon_price_ratio`: the forms of this language come with its own task.
- `rm_finite_zero_coupon_yield_i64`: the forms of this language come with its own task.
- `rm_finite_zero_coupon_yield_ratio`: the forms of this language come with its own task.
