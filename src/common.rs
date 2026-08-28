use std::{
    fmt::Display,
    ops::{Add, Div, Mul, Sub},
};

/// Returns the greatest common divisor of `x` and `y` using the Euclidean algorithm.
///
/// At each step the smaller value is replaced by the remainder of dividing the
/// larger by the smaller, until the remainder is zero; the last non-zero remainder
/// is the gcd. If either input is `0`, the other is returned. The result is always
/// non-negative.
pub fn find_gcd(x: &i128, y: &i128) -> i128 {
    let mut num1 = *x;
    let mut num2 = *y;

    while num2 != 0 {
        let rem = num1 % num2;
        num1 = num2;
        num2 = rem;
    }

    num1.abs()
}

/// Returns the least common multiple of `x` and `y`.
///
/// Uses `lcm(a, b) = |a| / gcd(a, b) * b` to avoid overflow that a
/// direct `|a*b| / gcd(a, b)` could cause with `i128`.
pub fn find_lcm(x: &i128, y: &i128) -> i128 {
    x.abs() / find_gcd(x, y) * y.abs()
}

/// Reduces a fraction by dividing `num` and `den` by their gcd,
/// and normalizes the sign so the denominator is always non-negative.
pub fn simplify_fraction(num: i128, den: i128) -> Fraction {
    let gcd = find_gcd(&num, &den);

    let num = num / gcd;
    let den = den / gcd;

    if den < 0 {
        let num = -num;
        let den = -den;

        return Fraction {
            numerator: num,
            denominator: den,
        };
    }
    Fraction {
        numerator: num,
        denominator: den,
    }
}

/// Represents a square root in simplified form `outside * √inside`,
/// where `inside` has no perfect-square factors remaining. Used for
/// quadratic solutions in `qsolve`.
#[derive(Debug, PartialEq)]
pub struct SquareRoot {
    pub outside: Fraction,
    pub inside: Fraction,
}

impl Display for SquareRoot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.inside.numerator == self.inside.denominator {
            if self.outside.denominator == 1 {
                write!(f, "{}", self.outside.numerator)
            } else {
                write!(f, "({})", self.outside)
            }
        } else {
            if self.outside.denominator == 1 {
                write!(f, "{}√{}", self.outside.numerator, self.inside)
            } else {
                write!(f, "({})√{}", self.outside, self.inside)
            }
        }
    }
}

/// Factors the largest perfect square out of `num`, returning `(outside, inside)`
/// such that `sqrt(num) = outside * sqrt(inside)` and `inside` has no remaining
/// square factor. Stops after a bounded number of iterations to stay fast, so a very
/// large square factor may occasionally remain unfactored.
///
/// Example: `8 -> (2, 2)` because `sqrt(8) = 2 * sqrt(2)`.
fn find_square(num: i128) -> (i128, i128) {
    let mut inside: i128 = num.abs();
    let mut outside: i128 = 1;

    // pull out every factor of 4 at once (covers all powers of 2)
    while inside % 4 == 0 {
        inside /= 4;
        outside *= 2;
    }

    // remaining `inside` is odd, so only odd divisors matter
    let mut iterations: u16 = 0;
    let mut i: i128 = 3;
    while i <= inside / i {
        let i_sq: i128 = i * i;
        while inside % i_sq == 0 {
            inside /= i_sq;
            outside *= i;
        }
        iterations += 1;
        i += 2;

        if iterations > 2500 {
            break;
        }
    }
    (outside, inside)
}

#[derive(Debug, PartialEq, Clone)]
pub struct Fraction {
    pub numerator: i128,
    pub denominator: i128,
}

/// Converts a decimal to an exact `Fraction` using the continued-fraction algorithm.
///
/// Repeatedly takes the floor `a` of the number, then replaces the number with
/// `1 / (num - floor(num))`, collecting the `a`s (coefficients). Once the remainder
/// is zero, it rebuilds the fraction by working backwards through the coefficients
/// and simplifies with the simplify_fraction function.
///
/// Example: `0.4` → coefficients `[0, 2, 2]` → `2/5`.
//impl TryFrom<f64> for Fraction {
//    type Error = &'static str;
//    fn try_from(num: f64) -> Result<Self, Self::Error> {
//        //handle cases where x is either infinite or NaN
//        if !num.is_finite() {
//            return Err("invalid input: x is infinite/NaN");
//        }
//        let mut num: f64 = num;
//        let mut a = num.floor();
//        let mut continued: Vec<i128> = vec![a as i128];
//        let mut iterations = 0;
//
//        loop {
//            let remainder = num - num.floor();
//
//            //to not loop forewer
//            if remainder < 1e-10 || iterations > 15 {
//                break;
//            }
//
//            num = (1.0) / remainder;
//            a = num.floor();
//            continued.push(a as i128);
//
//            iterations += 1;
//        }
//
//        let mut numerator: i128 = *continued.last().unwrap();
//        let mut denominator: i128 = 1;
//
//        for i in continued.iter().rev().skip(1) {
//            let new_den = numerator;
//            let new_numerator = numerator * i + denominator;
//
//            numerator = new_numerator;
//            denominator = new_den;
//        }
//
//        Ok(Fraction::new(numerator, denominator))
//    }
//}

/// Converts a decimal to an exact `Fraction` using the continued-fraction algorithm.
///
/// Repeatedly takes the floor `a` of the number, then replaces the number with
/// `1 / (num - floor(num))`, collecting the `a`s (coefficients). Once the remainder
/// is zero, it rebuilds the fraction by working backwards through the coefficients
/// and simplifies with the simplify_fraction function.
///
/// Example: `0.4` → coefficients `[0, 2, 2]` → `2/5`.
impl TryFrom<f64> for Fraction {
    type Error = &'static str;
    fn try_from(num: f64) -> Result<Self, Self::Error> {
        //handle cases where x is either infinite or NaN
        if !num.is_finite() {
            return Err("invalid input: x is infinite/NaN");
        }
        let mut x: f64 = num;
        let a: i128 = x.floor() as i128;

        let mut c0 = (a, 1);

        if x - x.floor() < 1e-10 {
            return Ok(Fraction::new(c0.0, c0.1));
        }

        x = 1.0 / (x - x.floor());
        let a1: i128 = x.floor() as i128;

        let mut c1 = (a * a1 + 1, a1);

        let mut iterations: u8 = 0;

        loop {
            let remainder = x - x.floor();

            //to not loop forewer
            if remainder < 1e-10 || iterations > 15 {
                break;
            }

            x = 1.0 / remainder;
            let a = x.floor() as i128;

            let new_top = c1.0 * a + c0.0;
            let new_bot = c1.1 * a + c0.1;

            c0 = c1;
            c1 = (new_top, new_bot);

            iterations += 1;
        }
        Ok(Fraction::new(c1.0, c1.1))
    }
}

impl Fraction {
    pub fn new(num: i128, den: i128) -> Fraction {
        simplify_fraction(num, den)
    }

    pub fn square_root(&self) -> SquareRoot {
        let fract: Fraction = simplify_fraction(self.numerator, self.denominator);

        let (outside_num, inside_num) = find_square(fract.numerator);
        let (outside_den, inside_den) = find_square(fract.denominator);

        let outside: Fraction = Fraction::new(outside_num, outside_den);
        let inside: Fraction = Fraction::new(inside_num, inside_den);

        SquareRoot { outside, inside }
    }

    fn impl_mul(&self, other: &Fraction) -> Fraction {
        let gcd1 = find_gcd(&self.numerator, &other.denominator);
        let gcd2 = find_gcd(&self.denominator, &other.numerator);

        let num: i128 = (self.numerator / gcd1) * (other.numerator / gcd2);
        let den: i128 = (self.denominator / gcd2) * (other.denominator / gcd1);

        if den < 0 {
            let num = -num;
            let den = -den;

            return Fraction::new(num, den);
        }

        Fraction::new(num, den)
    }

    fn impl_div(&self, other: &Fraction) -> Fraction {
        let reciprocal: Fraction = Fraction::new(other.denominator, other.numerator);
        self * &reciprocal
    }
}

impl Display for Fraction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.denominator == 1 {
            write!(f, "{}", self.numerator)
        } else {
            write!(f, "{}/{}", self.numerator, self.denominator)
        }
    }
}

impl Add for Fraction {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        //if their denominator is the same,return the sum of their numerators and the denominator
        if self.denominator == other.denominator {
            return simplify_fraction(self.numerator + other.numerator, self.denominator);
        }

        //find the lcm and return the sum
        let lcm: i128 = find_lcm(&self.denominator, &other.denominator);

        let num: i128 =
            (lcm / self.denominator) * self.numerator + (lcm / other.denominator) * other.numerator;
        let den: i128 = lcm;

        simplify_fraction(num, den)
    }
}

impl Sub for Fraction {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        //same procediment as for addition.you just subtract
        if self.denominator == other.denominator {
            return simplify_fraction(self.numerator - other.numerator, self.denominator);
        }
        let lcm: i128 = find_lcm(&self.denominator, &other.denominator);

        let num: i128 =
            (lcm / self.denominator) * self.numerator - (lcm / other.denominator) * other.numerator;
        let den: i128 = lcm;

        simplify_fraction(num, den)
    }
}

impl Mul for Fraction {
    type Output = Self;

    fn mul(self, other: Self) -> Self::Output {
        self.impl_mul(&other)
    }
}

impl Mul for &Fraction {
    type Output = Fraction;

    fn mul(self, other: Self) -> Self::Output {
        self.impl_mul(other)
    }
}

impl Mul<&Fraction> for Fraction {
    type Output = Fraction;

    fn mul(self, other: &Fraction) -> Self::Output {
        self.impl_mul(other)
    }
}

impl Div for Fraction {
    type Output = Self;

    fn div(self, other: Self) -> Self::Output {
        self.impl_div(&other)
    }
}

impl Div<&Fraction> for Fraction {
    type Output = Fraction;

    fn div(self, other: &Self) -> Self::Output {
        self.impl_div(other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result1 = find_gcd(&84, &48);
        assert_eq!(result1, 12);

        let result2 = find_lcm(&7, &12);
        assert_eq!(result2, 84);

        let fract2: Fraction = Fraction {
            numerator: 14,
            denominator: 8,
        };
        let fract3: Fraction = Fraction {
            numerator: 3,
            denominator: 10,
        };
        let result4: Fraction = fract2 + fract3;
        assert_eq!(
            result4,
            Fraction {
                numerator: 41,
                denominator: 20,
            }
        );
        assert_eq!(Fraction::try_from(0.4).unwrap(), Fraction::new(2, 5));
    }
}
