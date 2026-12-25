//! Linear programming by the two-phase simplex method in exact fractions.
//!
//! Problem: maximize or minimize `c'x` subject to `a_i'x (<=, >= or =) b_i` and `x >= 0`, with `m`
//! rows and `n` variables, `1 <= m, n <= 64`. The numbers are [`Frac`] values: a fraction of two
//! `i128` integers. Every operation is checked: an overflow is [`Error::NoValue`], never a wrong
//! result. The caller gives the work memory (see [`lp_work_len`]); nothing is allocated.
//!
//! Method (written from general knowledge, no source code read): make every `b_i >= 0`; add a slack
//! for `<=`, a surplus and an artificial variable for `>=`, an artificial variable for `=`; phase 1
//! minimizes the sum of the artificial variables (a minimum above 0 is `Infeasible`); phase 2 uses the
//! true objective. Pivot rule: Bland's rule, so the method ends on degenerate problems.
//!
//! Dual values: `y_i` is the change of the optimal objective for a unit rise of `b_i` (the shadow
//! price). For maximization with `<=` rows `y_i >= 0`; for minimization with `>=` rows `y_i >= 0`.
//! Reduced cost: `r_j = c_j - sum_i y_i a_ij` (in the sense of the problem as given).
//! Strong duality: `sum b_i y_i` equals the objective.

use core::cmp::Ordering;

use crate::Error;
use crate::input::{at, at_mut};

/// The largest number of rows or variables.
pub const MAX_DIM: usize = 64;
const PIVOT_LIMIT: usize = 200_000;

fn overflow() -> Error {
    Error::NoValue {
        reason: "exact fraction overflow",
    }
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.wrapping_abs();
    b = b.wrapping_abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn u128_to_f64(u: u128) -> f64 {
    let b = u.to_le_bytes();
    let mut r = 0.0_f64;
    for k in (0..4).rev() {
        let w = b
            .get(4 * k..4 * k + 4)
            .and_then(|s| <[u8; 4]>::try_from(s).ok())
            .map_or(0, u32::from_le_bytes);
        r = r * 4_294_967_296.0 + f64::from(w);
    }
    r
}

/// An exact fraction `num / den` in lowest terms with `den > 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frac {
    num: i128,
    den: i128,
}

impl Frac {
    /// The fraction 0.
    pub const ZERO: Self = Self { num: 0, den: 1 };
    /// The fraction 1.
    pub const ONE: Self = Self { num: 1, den: 1 };

    /// Make `num / den` in lowest terms.
    ///
    /// # Usage
    /// Build the data of a linear program.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::Frac;
    /// let h = Frac::new(2, 4).unwrap();
    /// assert_eq!((h.num(), h.den()), (1, 2));
    /// ```
    /// # See also
    /// [`Frac::from_int`].
    /// # Errors
    /// [`Error::InvalidInput`] when `den` is 0; [`Error::NoValue`] for `i128::MIN`.
    ///
    /// # References
    ///
    /// Method: `docs/methods/simplex.md#frac-new`.
    pub fn new(num: i128, den: i128) -> Result<Self, Error> {
        if den == 0 {
            return Err(Error::InvalidInput {
                name: "den",
                reason: "must not be 0",
            });
        }
        if num == i128::MIN || den == i128::MIN {
            return Err(overflow());
        }
        let g = gcd(num, den);
        let (mut n, mut d) = (num / g, den / g);
        if d < 0 {
            n = -n;
            d = -d;
        }
        Ok(Self { num: n, den: d })
    }

    /// The whole number `n` as a fraction.
    ///
    /// # Usage
    /// Build whole-number data.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::Frac;
    /// assert_eq!(Frac::from_int(3).den(), 1);
    /// ```
    /// # See also
    /// [`Frac::new`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/simplex.md#frac-from_int`.
    #[must_use]
    pub fn from_int(n: i64) -> Self {
        Self {
            num: i128::from(n),
            den: 1,
        }
    }

    /// The numerator (sign of the fraction).
    /// # Usage
    /// Read the numerator.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::Frac;
    /// assert_eq!(Frac::new(1, 2).unwrap().num(), 1);
    /// ```
    /// # See also
    /// [`Frac::den`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/simplex.md#frac-num`.
    #[must_use]
    pub fn num(&self) -> i128 {
        self.num
    }

    /// The denominator (more than 0).
    /// # Usage
    /// Read the denominator.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::Frac;
    /// assert_eq!(Frac::new(1, 2).unwrap().den(), 2);
    /// ```
    /// # See also
    /// [`Frac::num`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/simplex.md#frac-den`.
    #[must_use]
    pub fn den(&self) -> i128 {
        self.den
    }

    /// The nearest `f64` (rounded; for display).
    ///
    /// # Usage
    /// Show an exact result as a float.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::Frac;
    /// assert_eq!(Frac::new(3, 2).unwrap().to_f64(), 1.5);
    /// ```
    /// # See also
    /// [`Frac::from_f64`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/simplex.md#frac-to_f64`.
    #[must_use]
    pub fn to_f64(&self) -> f64 {
        u128_to_f64(self.num.unsigned_abs()).copysign(if self.num < 0 { -1.0 } else { 1.0 })
            / u128_to_f64(self.den.unsigned_abs())
    }

    /// The exact fraction of a finite `f64` (denominator a power of 2).
    ///
    /// # Usage
    /// Whole numbers, halves and quarters are safe; floats with many binary digits can overflow.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::Frac;
    /// let q = Frac::from_f64(0.75).unwrap();
    /// assert_eq!((q.num(), q.den()), (3, 4));
    /// ```
    /// # See also
    /// [`Frac::to_f64`].
    /// # Errors
    /// [`Error::InvalidInput`] for NaN or infinity; [`Error::NoValue`] when the value does not fit.
    ///
    /// # References
    ///
    /// Method: `docs/methods/simplex.md#frac-from_f64`.
    pub fn from_f64(x: f64) -> Result<Self, Error> {
        if !x.is_finite() {
            return Err(Error::InvalidInput {
                name: "x",
                reason: "must be finite",
            });
        }
        if x == 0.0 {
            return Ok(Self::ZERO);
        }
        let bits = x.to_bits();
        let sign: i128 = if bits >> 63 == 1 { -1 } else { 1 };
        let exp_bits = ((bits >> 52) & 0x7ff) as i32;
        let frac_bits = bits & ((1u64 << 52) - 1);
        let (mut m, mut e) = if exp_bits == 0 {
            (i128::from(frac_bits), -1074)
        } else {
            (i128::from(frac_bits | (1u64 << 52)), exp_bits - 1075)
        };
        let tz = i32::try_from(m.trailing_zeros()).map_err(|_| overflow())?;
        m >>= tz;
        e += tz;
        if e >= 0 {
            if e > 70 {
                return Err(overflow());
            }
            Ok(Self {
                num: sign * (m << e),
                den: 1,
            })
        } else {
            if -e > 125 {
                return Err(overflow());
            }
            Ok(Self {
                num: sign * m,
                den: 1i128 << (-e),
            })
        }
    }

    fn is_zero(&self) -> bool {
        self.num == 0
    }

    fn neg(self) -> Self {
        Self {
            num: -self.num,
            den: self.den,
        }
    }

    fn add(self, o: Self) -> Result<Self, Error> {
        let g = gcd(self.den, o.den);
        let (da, db) = (self.den / g, o.den / g);
        let n = self
            .num
            .checked_mul(db)
            .and_then(|x| o.num.checked_mul(da).and_then(|y| x.checked_add(y)))
            .ok_or_else(overflow)?;
        let d = self.den.checked_mul(db).ok_or_else(overflow)?;
        Self::new(n, d)
    }

    fn sub(self, o: Self) -> Result<Self, Error> {
        self.add(o.neg())
    }

    fn mul(self, o: Self) -> Result<Self, Error> {
        let g1 = gcd(self.num, o.den).max(1);
        let g2 = gcd(o.num, self.den).max(1);
        let n = (self.num / g1)
            .checked_mul(o.num / g2)
            .ok_or_else(overflow)?;
        let d = (self.den / g2)
            .checked_mul(o.den / g1)
            .ok_or_else(overflow)?;
        Self::new(n, d)
    }

    fn div(self, o: Self) -> Result<Self, Error> {
        // o is never 0 where this is called.
        let inv = if o.num < 0 {
            Self {
                num: -o.den,
                den: -o.num,
            }
        } else {
            Self {
                num: o.den,
                den: o.num,
            }
        };
        self.mul(inv)
    }

    fn cmp(&self, o: &Self) -> Result<Ordering, Error> {
        let l = self.num.checked_mul(o.den).ok_or_else(overflow)?;
        let r = o.num.checked_mul(self.den).ok_or_else(overflow)?;
        Ok(l.cmp(&r))
    }
}

/// Maximize or minimize.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    /// Maximize `c'x`.
    Maximize,
    /// Minimize `c'x`.
    Minimize,
}

/// The relation of a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    /// `a_i'x <= b_i`.
    Le,
    /// `a_i'x >= b_i`.
    Ge,
    /// `a_i'x = b_i`.
    Eq,
}

/// The outcome of a solve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LpStatus {
    /// An optimum was found.
    Optimal,
    /// No `x >= 0` satisfies all rows.
    Infeasible,
    /// The objective is not bounded.
    Unbounded,
}

/// The exact result. Arrays hold `n` (variables) or `m` (rows) valid entries; the rest is 0.
/// For `Infeasible` and `Unbounded` only `status` and `pivots` are meaningful.
#[derive(Clone, Copy, Debug)]
pub struct LpResult {
    /// Status.
    pub status: LpStatus,
    /// Number of variables.
    pub n: usize,
    /// Number of rows.
    pub m: usize,
    /// The solution.
    pub x: [Frac; MAX_DIM],
    /// The objective value `c'x`.
    pub objective: Frac,
    /// Slack of each row: `b_i - a_i'x` (so `>= 0` for `<=` rows, `<= 0` for `>=` rows, 0 for `=`).
    pub slack: [Frac; MAX_DIM],
    /// Dual values (shadow prices) of each row.
    pub dual: [Frac; MAX_DIM],
    /// Reduced cost `c_j - sum_i y_i a_ij` of each variable.
    pub reduced_cost: [Frac; MAX_DIM],
    /// The final basis: column index of the basic variable of each row. Columns `0..n` are the
    /// variables, then slack and surplus columns, then artificial columns (a redundant row).
    pub basis: [usize; MAX_DIM],
    /// Number of pivots (both phases).
    pub pivots: usize,
    /// A non-basic variable has reduced cost 0 at the optimum.
    pub alternative_optima: bool,
}

/// A view of the tableau for a teaching tool.
#[derive(Clone, Copy, Debug)]
pub struct Tableau<'a> {
    cells: &'a [Frac],
    basis: &'a [Frac],
    stride: usize,
    m: usize,
    cols: usize,
    phase: u8,
}

impl Tableau<'_> {
    /// Number of constraint rows (the cost row is row `m`).
    /// # Usage
    /// Read the row count of a tableau.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::*;
    /// let f = Frac::from_int;
    /// let mut work = [Frac::ZERO; 16];
    /// let mut seen = 0;
    /// lp_solve_steps(Sense::Maximize, &[f(1)], &[f(1)], &[Relation::Le], &[f(2)], &mut work,
    ///     |t, _e, _l| { seen = t.rows(); }).unwrap();
    /// assert_eq!(seen, 1);
    /// ```
    /// # See also
    /// [`Tableau::cols`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/simplex.md#tableau-rows`.
    #[must_use]
    pub fn rows(&self) -> usize {
        self.m
    }
    /// Number of columns without the right-hand side.
    /// # Usage
    /// Read the column count of a tableau.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::*;
    /// let f = Frac::from_int;
    /// let mut work = [Frac::ZERO; 16];
    /// let mut seen = 0;
    /// lp_solve_steps(Sense::Maximize, &[f(1)], &[f(1)], &[Relation::Le], &[f(2)], &mut work,
    ///     |t, _e, _l| { seen = t.cols(); }).unwrap();
    /// assert_eq!(seen, 2);
    /// ```
    /// # See also
    /// [`Tableau::rows`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/simplex.md#tableau-cols`.
    #[must_use]
    pub fn cols(&self) -> usize {
        self.cols
    }
    /// The phase, 1 or 2.
    /// # Usage
    /// Read the phase of a tableau.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::*;
    /// let f = Frac::from_int;
    /// let mut work = [Frac::ZERO; 16];
    /// let mut seen = 0;
    /// lp_solve_steps(Sense::Maximize, &[f(1)], &[f(1)], &[Relation::Le], &[f(2)], &mut work,
    ///     |t, _e, _l| { seen = usize::from(t.phase()); }).unwrap();
    /// assert_eq!(seen, 2);
    /// ```
    /// # See also
    /// [`Tableau::rows`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/simplex.md#tableau-phase`.
    #[must_use]
    pub fn phase(&self) -> u8 {
        self.phase
    }
    /// Entry of row `i` (row `rows()` is the cost row `c_j - z_j` of the minimization form) and
    /// column `j`; `j == cols()` is the right-hand side (in the cost row: minus the objective of the minimization form, so +36 for a maximum of 36).
    /// # Usage
    /// Read one entry of a tableau.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::*;
    /// let f = Frac::from_int;
    /// let mut work = [Frac::ZERO; 16];
    /// let mut seen = 0;
    /// lp_solve_steps(Sense::Maximize, &[f(1)], &[f(1)], &[Relation::Le], &[f(2)], &mut work,
    ///     |t, _e, _l| { seen = usize::from(t.get(0, 0) == f(1)); }).unwrap();
    /// assert_eq!(seen, 1);
    /// ```
    /// # See also
    /// [`Tableau::basis`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/simplex.md#tableau-get`.
    #[must_use]
    pub fn get(&self, i: usize, j: usize) -> Frac {
        self.cells
            .get(i * self.stride + j)
            .copied()
            .unwrap_or(Frac::ZERO)
    }
    /// The basic column of row `i`.
    /// # Usage
    /// Read the basic column of a row.
    /// # Examples
    /// ```
    /// use ricemath_finite_math::simplex::*;
    /// let f = Frac::from_int;
    /// let mut work = [Frac::ZERO; 16];
    /// let mut seen = 0;
    /// lp_solve_steps(Sense::Maximize, &[f(1)], &[f(1)], &[Relation::Le], &[f(2)], &mut work,
    ///     |t, _e, _l| { seen = t.basis(0); }).unwrap();
    /// assert_eq!(seen, 0);
    /// ```
    /// # See also
    /// [`Tableau::get`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/simplex.md#tableau-basis`.
    #[must_use]
    pub fn basis(&self, i: usize) -> usize {
        self.basis
            .get(i)
            .and_then(|f| usize::try_from(f.num).ok())
            .unwrap_or(0)
    }
}

/// Length of the work slice that [`lp_solve`] needs for `m` rows and `n` variables.
///
/// # Usage
/// Size the work slice.
/// # Examples
/// ```
/// use ricemath_finite_math::simplex::lp_work_len;
/// assert_eq!(lp_work_len(3, 2), 4 * 9 + 3);
/// ```
/// # See also
/// [`lp_solve`].
/// # Precision
/// Integer arithmetic only; there is no caller-type computation and nothing is rounded once or at all.
///
/// # References
///
/// Method: `docs/methods/simplex.md#lp_work_len`.
#[must_use]
pub fn lp_work_len(m: usize, n: usize) -> usize {
    (m + 1) * (n + 2 * m + 1) + m
}

struct Core<'a> {
    cells: &'a mut [Frac],
    basis: &'a mut [Frac],
    stride: usize,
    m: usize,
    cols: usize,
}

impl Core<'_> {
    fn at(&self, i: usize, j: usize) -> Result<Frac, Error> {
        at(self.cells, i * self.stride + j)
    }

    fn set(&mut self, i: usize, j: usize, v: Frac) -> Result<(), Error> {
        *at_mut(self.cells, i * self.stride + j)? = v;
        Ok(())
    }

    fn bas(&self, i: usize) -> Result<usize, Error> {
        usize::try_from(at(self.basis, i)?.num).map_err(|_| overflow())
    }

    fn set_bas(&mut self, i: usize, col: usize) -> Result<(), Error> {
        *at_mut(self.basis, i)? = Frac {
            num: i128::try_from(col).map_err(|_| overflow())?,
            den: 1,
        };
        Ok(())
    }

    fn view(&self, phase: u8) -> Tableau<'_> {
        Tableau {
            cells: self.cells,
            basis: self.basis,
            stride: self.stride,
            m: self.m,
            cols: self.cols,
            phase,
        }
    }

    fn pivot(&mut self, r: usize, c: usize) -> Result<(), Error> {
        let p = self.at(r, c)?;
        for j in 0..=self.cols {
            let v = self.at(r, j)?;
            if !v.is_zero() {
                self.set(r, j, v.div(p)?)?;
            }
        }
        for i in 0..=self.m {
            let f = self.at(i, c)?;
            if i == r || f.is_zero() {
                continue;
            }
            for j in 0..=self.cols {
                let pv = self.at(r, j)?;
                if !pv.is_zero() {
                    let v = self.at(i, j)?.sub(f.mul(pv)?)?;
                    self.set(i, j, v)?;
                }
            }
        }
        self.set_bas(r, c)
    }

    /// Set the cost row to `cost` and make the basic columns 0.
    fn set_costs(&mut self, cost: impl Fn(usize) -> Result<Frac, Error>) -> Result<(), Error> {
        for j in 0..self.cols {
            self.set(self.m, j, cost(j)?)?;
        }
        self.set(self.m, self.cols, Frac::ZERO)?;
        for i in 0..self.m {
            let cb = cost(self.bas(i)?)?;
            if cb.is_zero() {
                continue;
            }
            for j in 0..=self.cols {
                let v = self.at(self.m, j)?.sub(cb.mul(self.at(i, j)?)?)?;
                self.set(self.m, j, v)?;
            }
        }
        Ok(())
    }

    /// Bland: the smallest column below `allowed` with a negative cost.
    fn entering(&self, allowed: usize) -> Result<Option<usize>, Error> {
        for j in 0..allowed {
            if self.at(self.m, j)?.num < 0 {
                return Ok(Some(j));
            }
        }
        Ok(None)
    }

    /// Bland: the smallest ratio, ties by the smallest basic column.
    fn leaving(&self, c: usize) -> Result<Option<usize>, Error> {
        let mut leave: Option<(usize, Frac)> = None;
        for i in 0..self.m {
            let a = self.at(i, c)?;
            if a.num <= 0 {
                continue;
            }
            let ratio = self.at(i, self.cols)?.div(a)?;
            let better = match leave {
                None => true,
                Some((li, lr)) => match ratio.cmp(&lr)? {
                    Ordering::Less => true,
                    Ordering::Equal => self.bas(i)? < self.bas(li)?,
                    Ordering::Greater => false,
                },
            };
            if better {
                leave = Some((i, ratio));
            }
        }
        Ok(leave.map(|(i, _)| i))
    }

    /// Bland iterations over columns `0..allowed`. Returns false when unbounded.
    fn iterate<F: FnMut(&Tableau<'_>, Option<usize>, Option<usize>)>(
        &mut self,
        allowed: usize,
        phase: u8,
        pivots: &mut usize,
        on: &mut F,
    ) -> Result<bool, Error> {
        loop {
            let Some(c) = self.entering(allowed)? else {
                on(&self.view(phase), None, None);
                return Ok(true);
            };
            let Some(r) = self.leaving(c)? else {
                on(&self.view(phase), Some(c), None);
                return Ok(false);
            };
            on(&self.view(phase), Some(c), Some(r));
            if *pivots >= PIVOT_LIMIT {
                return Err(Error::NoValue {
                    reason: "pivot limit reached",
                });
            }
            *pivots += 1;
            self.pivot(r, c)?;
        }
    }
}

fn dot<'a>(
    a: impl Iterator<Item = &'a Frac>,
    x: impl Iterator<Item = &'a Frac>,
) -> Result<Frac, Error> {
    let mut s = Frac::ZERO;
    for (p, q) in a.zip(x) {
        if !p.is_zero() && !q.is_zero() {
            s = s.add(p.mul(*q)?)?;
        }
    }
    Ok(s)
}

fn status_only(status: LpStatus, n: usize, m: usize, pivots: usize) -> LpResult {
    LpResult {
        status,
        n,
        m,
        x: [Frac::ZERO; MAX_DIM],
        objective: Frac::ZERO,
        slack: [Frac::ZERO; MAX_DIM],
        dual: [Frac::ZERO; MAX_DIM],
        reduced_cost: [Frac::ZERO; MAX_DIM],
        basis: [0; MAX_DIM],
        pivots,
        alternative_optima: false,
    }
}

fn check_args(
    c: &[Frac],
    a: &[Frac],
    relations: &[Relation],
    b: &[Frac],
    work: &[Frac],
) -> Result<(), Error> {
    let (n, m) = (c.len(), b.len());
    if !(1..=MAX_DIM).contains(&n) {
        return Err(Error::InvalidInput {
            name: "c",
            reason: "needs 1 to 64 variables",
        });
    }
    if !(1..=MAX_DIM).contains(&m) {
        return Err(Error::InvalidInput {
            name: "b",
            reason: "needs 1 to 64 rows",
        });
    }
    if a.len() != m * n {
        return Err(Error::LengthMismatch {
            name: "a",
            expected: m * n,
            found: a.len(),
        });
    }
    if relations.len() != m {
        return Err(Error::LengthMismatch {
            name: "relations",
            expected: m,
            found: relations.len(),
        });
    }
    let need = lp_work_len(m, n);
    if work.len() < need {
        return Err(Error::LengthMismatch {
            name: "work",
            expected: need,
            found: work.len(),
        });
    }
    Ok(())
}

/// Column plan: variables, slack and surplus columns, artificial columns.
struct Plan {
    flip: [bool; MAX_DIM],
    rel: [Relation; MAX_DIM],
    init_col: [usize; MAX_DIM],
    art0: usize,
    cols: usize,
}

fn make_plan(n: usize, relations: &[Relation], b: &[Frac]) -> Result<Plan, Error> {
    let mut p = Plan {
        flip: [false; MAX_DIM],
        rel: [Relation::Eq; MAX_DIM],
        init_col: [0; MAX_DIM],
        art0: 0,
        cols: 0,
    };
    let (mut ns, mut na) = (0, 0);
    for (i, (r, bi)) in relations.iter().zip(b).enumerate() {
        let flip = bi.num < 0;
        let nr = match (*r, flip) {
            (Relation::Le, true) => Relation::Ge,
            (Relation::Ge, true) => Relation::Le,
            (r, _) => r,
        };
        *at_mut(&mut p.flip, i)? = flip;
        *at_mut(&mut p.rel, i)? = nr;
        ns += usize::from(nr != Relation::Eq);
        na += usize::from(nr != Relation::Le);
    }
    p.art0 = n + ns;
    p.cols = p.art0 + na;
    let (mut si, mut ai) = (n, p.art0);
    for i in 0..relations.len() {
        let col = match at(&p.rel, i)? {
            Relation::Le => {
                si += 1;
                si - 1
            }
            Relation::Ge => {
                si += 1;
                ai += 1;
                ai - 1
            }
            Relation::Eq => {
                ai += 1;
                ai - 1
            }
        };
        *at_mut(&mut p.init_col, i)? = col;
    }
    Ok(p)
}

fn fill(core: &mut Core<'_>, a: &[Frac], b: &[Frac], p: &Plan, n: usize) -> Result<(), Error> {
    let mut si = n;
    for (i, row) in a.chunks_exact(n).enumerate() {
        let flip = at(&p.flip, i)?;
        for (j, v) in row.iter().enumerate() {
            core.set(i, j, if flip { v.neg() } else { *v })?;
        }
        let bi = at(b, i)?;
        core.set(i, p.cols, if flip { bi.neg() } else { bi })?;
        let col = at(&p.init_col, i)?;
        if at(&p.rel, i)? == Relation::Eq {
            core.set(i, col, Frac::ONE)?;
        } else {
            core.set(
                i,
                si,
                if col == si {
                    Frac::ONE
                } else {
                    Frac::ONE.neg()
                },
            )?;
            si += 1;
            if col != si - 1 {
                core.set(i, col, Frac::ONE)?;
            }
        }
        core.set_bas(i, col)?;
    }
    Ok(())
}

struct Problem<'a> {
    sense: Sense,
    c: &'a [Frac],
    a: &'a [Frac],
    b: &'a [Frac],
}

fn finish(core: &Core<'_>, pr: &Problem<'_>, p: &Plan, pivots: usize) -> Result<LpResult, Error> {
    let (n, m, cols) = (pr.c.len(), pr.b.len(), core.cols);
    let maxi = pr.sense == Sense::Maximize;
    let mut res = status_only(LpStatus::Optimal, n, m, pivots);
    for i in 0..m {
        let bc = core.bas(i)?;
        *at_mut(&mut res.basis, i)? = bc;
        if bc < n {
            *at_mut(&mut res.x, bc)? = core.at(i, cols)?;
        }
    }
    res.objective = dot(pr.c.iter(), res.x.iter())?;
    for (i, row) in pr.a.chunks_exact(n).enumerate() {
        let ax = dot(row.iter(), res.x.iter())?;
        *at_mut(&mut res.slack, i)? = at(pr.b, i)?.sub(ax)?;
        let y = core.at(m, at(&p.init_col, i)?)?.neg();
        *at_mut(&mut res.dual, i)? = if at(&p.flip, i)? == maxi { y } else { y.neg() };
    }
    for j in 0..n {
        let mut s = Frac::ZERO;
        for i in 0..m {
            let (aij, yi) = (at(pr.a, i * n + j)?, at(&res.dual, i)?);
            if !aij.is_zero() && !yi.is_zero() {
                s = s.add(yi.mul(aij)?)?;
            }
        }
        *at_mut(&mut res.reduced_cost, j)? = at(pr.c, j)?.sub(s)?;
    }
    let mut basic = [false; 3 * MAX_DIM + 1];
    for i in 0..m {
        *at_mut(&mut basic, at(&res.basis, i)?)? = true;
    }
    for (j, is_basic) in basic.iter().enumerate().take(p.art0) {
        if !is_basic && core.at(m, j)?.is_zero() {
            res.alternative_optima = true;
        }
    }
    Ok(res)
}

fn solve_core<F: FnMut(&Tableau<'_>, Option<usize>, Option<usize>)>(
    sense: Sense,
    c: &[Frac],
    a: &[Frac],
    relations: &[Relation],
    b: &[Frac],
    work: &mut [Frac],
    on: &mut F,
) -> Result<LpResult, Error> {
    check_args(c, a, relations, b, work)?;
    let (n, m) = (c.len(), b.len());
    let need = lp_work_len(m, n);
    let stride = n + 2 * m + 1;
    let (cells, rest) = work
        .get_mut(..need)
        .ok_or_else(overflow)?
        .split_at_mut((m + 1) * stride);
    cells.fill(Frac::ZERO);
    let p = make_plan(n, relations, b)?;
    let mut core = Core {
        cells,
        basis: rest,
        stride,
        m,
        cols: p.cols,
    };
    fill(&mut core, a, b, &p, n)?;
    let mut pivots = 0usize;
    if p.cols > p.art0 {
        let art0 = p.art0;
        core.set_costs(|j| Ok(if j >= art0 { Frac::ONE } else { Frac::ZERO }))?;
        core.iterate(p.cols, 1, &mut pivots, on)?;
        if core.at(m, p.cols)?.num != 0 {
            return Ok(status_only(LpStatus::Infeasible, n, m, pivots));
        }
        // Drive artificial variables out of the basis; a row with no real entry is redundant.
        for i in 0..m {
            if core.bas(i)? < p.art0 {
                continue;
            }
            for j in 0..p.art0 {
                if !core.at(i, j)?.is_zero() {
                    on(&core.view(1), Some(j), Some(i));
                    pivots += 1;
                    core.pivot(i, j)?;
                    break;
                }
            }
        }
    }
    // Phase 2, in the minimization form.
    let maxi = sense == Sense::Maximize;
    core.set_costs(|j| {
        if j >= n {
            Ok(Frac::ZERO)
        } else {
            let v = at(c, j)?;
            Ok(if maxi { v.neg() } else { v })
        }
    })?;
    if !core.iterate(p.art0, 2, &mut pivots, on)? {
        return Ok(status_only(LpStatus::Unbounded, n, m, pivots));
    }
    finish(&core, &Problem { sense, c, a, b }, &p, pivots)
}

/// Solve a linear program exactly.
///
/// `c` has `n` entries, `a` is row-major `m * n`, `relations` and `b` have `m` entries, and `work`
/// has at least [`lp_work_len`]`(m, n)` entries (its content is overwritten). `x >= 0` is implied.
///
/// # Usage
/// Shadow prices are in `dual`; see the module text for the sign rules.
/// # Examples
/// ```
/// use ricemath_finite_math::simplex::*;
/// let f = Frac::from_int;
/// let c = [f(3), f(5)];
/// let a = [f(1), f(0), f(0), f(2), f(3), f(2)];
/// let rel = [Relation::Le; 3];
/// let b = [f(4), f(12), f(18)];
/// let mut work = [Frac::ZERO; 64];
/// let r = lp_solve(Sense::Maximize, &c, &a, &rel, &b, &mut work).unwrap();
/// assert_eq!(r.status, LpStatus::Optimal);
/// assert_eq!(r.objective, f(36));
/// assert_eq!(r.x[1], f(6));
/// ```
/// # See also
/// [`lp_solve_steps`], [`lp_solve_f64`].
/// # Errors
/// [`Error::InvalidInput`] when `n` or `m` is outside 1 to 64; [`Error::LengthMismatch`] for `a`,
/// `relations` or `work`; [`Error::NoValue`] when an `i128` operation overflows.
/// # Precision
/// The result is exact: there is no caller-type computation in floats, and nothing is rounded once or at all (an `i128` overflow is an error).
///
/// # References
///
/// Method: `docs/methods/simplex.md#lp_solve`.
/// Not complete: an algorithm of this repository (two-phase simplex with Bland's rule); no source was read and the section has no full derivation yet.
pub fn lp_solve(
    sense: Sense,
    c: &[Frac],
    a: &[Frac],
    relations: &[Relation],
    b: &[Frac],
    work: &mut [Frac],
) -> Result<LpResult, Error> {
    solve_core(sense, c, a, relations, b, work, &mut |_, _, _| {})
}

/// Like [`lp_solve`], and calls `on_tableau(&tableau, entering, leaving)` before each pivot and at
/// the end (with `None, None`). `entering` is a column, `leaving` a row. When the problem is
/// unbounded the last call has `leaving == None` and `entering` set.
///
/// # Usage
/// Show each tableau of a textbook solution.
/// # Examples
/// ```
/// use ricemath_finite_math::simplex::*;
/// let f = Frac::from_int;
/// let mut work = [Frac::ZERO; 16];
/// let mut calls = 0;
/// let r = lp_solve_steps(Sense::Maximize, &[f(1)], &[f(1)], &[Relation::Le], &[f(2)],
///     &mut work, |_t, _e, _l| calls += 1).unwrap();
/// assert_eq!(r.objective, f(2));
/// assert_eq!(calls, 2);
/// ```
/// # See also
/// [`lp_solve`].
/// # Errors
/// As [`lp_solve`].
/// # Precision
/// As [`lp_solve`]: exact, no caller-type computation in floats, and nothing is rounded once or at all.
///
/// # References
///
/// Method: `docs/methods/simplex.md#lp_solve_steps`.
/// Not complete: an algorithm of this repository (two-phase simplex with Bland's rule); no source was read and the section has no full derivation yet.
pub fn lp_solve_steps<F: FnMut(&Tableau<'_>, Option<usize>, Option<usize>)>(
    sense: Sense,
    c: &[Frac],
    a: &[Frac],
    relations: &[Relation],
    b: &[Frac],
    work: &mut [Frac],
    mut on_tableau: F,
) -> Result<LpResult, Error> {
    solve_core(sense, c, a, relations, b, work, &mut on_tableau)
}

/// The result of [`lp_solve_f64`]: the floats are the nearest `f64` of each exact value.
#[cfg(feature = "std")]
#[derive(Clone, Debug)]
pub struct LpResultF64 {
    /// Status.
    pub status: LpStatus,
    /// The solution.
    pub x: Vec<f64>,
    /// Objective value.
    pub objective: f64,
    /// Slack of each row.
    pub slack: Vec<f64>,
    /// Dual values of each row.
    pub dual: Vec<f64>,
    /// Reduced costs.
    pub reduced_cost: Vec<f64>,
    /// Final basis.
    pub basis: Vec<usize>,
    /// Pivot count.
    pub pivots: usize,
    /// Alternative optima exist.
    pub alternative_optima: bool,
}

/// Solve with float data: each float becomes its exact fraction, the solve is exact, and the
/// answer is returned as floats. Needs the `std` feature (it allocates the work memory).
///
/// Inputs with few binary digits (whole numbers, halves, quarters) are safe; general floats such
/// as `0.1` have a denominator of `2^55` and can overflow the `i128` type ([`Error::NoValue`]).
///
/// # Usage
/// A quick entry for float data.
/// # Examples
/// ```
/// use ricemath_finite_math::simplex::*;
/// let r = lp_solve_f64(Sense::Maximize, &[1.0], &[1.0], &[Relation::Le], &[2.5]).unwrap();
/// assert_eq!(r.objective, 2.5);
/// ```
/// # See also
/// [`lp_solve`].
/// # Errors
/// [`Error::InvalidInput`] for a non-finite input; the errors of [`lp_solve`].
/// # Precision
/// The input conversion is exact and the solve is exact; the caller-type computation is `f64` only in the output, and each result is rounded once (two rounded integers divided, so within 2 ulp).
///
/// # References
///
/// Method: `docs/methods/simplex.md#lp_solve_f64`.
/// Not complete: an algorithm of this repository (two-phase simplex with Bland's rule); no source was read and the section has no full derivation yet.
#[cfg(feature = "std")]
pub fn lp_solve_f64(
    sense: Sense,
    c: &[f64],
    a: &[f64],
    relations: &[Relation],
    b: &[f64],
) -> Result<LpResultF64, Error> {
    let conv = |v: &[f64]| {
        v.iter()
            .map(|&x| Frac::from_f64(x))
            .collect::<Result<Vec<_>, _>>()
    };
    let (cf, af, bf) = (conv(c)?, conv(a)?, conv(b)?);
    let mut work = vec![Frac::ZERO; lp_work_len(b.len().min(MAX_DIM), c.len().min(MAX_DIM))];
    let r = lp_solve(sense, &cf, &af, relations, &bf, &mut work)?;
    let fl = |v: &[Frac], k: usize| v.iter().take(k).map(Frac::to_f64).collect::<Vec<_>>();
    Ok(LpResultF64 {
        status: r.status,
        x: fl(&r.x, r.n),
        objective: r.objective.to_f64(),
        slack: fl(&r.slack, r.m),
        dual: fl(&r.dual, r.m),
        reduced_cost: fl(&r.reduced_cost, r.n),
        basis: r.basis.iter().take(r.m).copied().collect(),
        pivots: r.pivots,
        alternative_optima: r.alternative_optima,
    })
}
