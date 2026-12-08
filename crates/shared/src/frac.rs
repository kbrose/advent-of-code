use std::ops::{DivAssign, Mul, Sub, SubAssign};

// Note: since we're going to be guaranteeing a specific format
// (reduced form, negative numerator if needed), then deriving
// PartialEq and Eq are valid!
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fraction {
    num: i64,
    den: i64,
}

impl Fraction {
    pub fn new(num: i64, den: i64) -> Option<Fraction> {
        if den == 0 {
            None
        } else {
            Some(Fraction::new_unchecked(num, den))
        }
    }

    // Does not check for den == 0, beware!
    #[inline(always)]
    pub fn new_unchecked(mut num: i64, mut den: i64) -> Fraction {
        let is_neg = (num < 0) ^ (den < 0);
        num = num.abs();
        den = den.abs();

        let gcd = compute_gcd(num, den);
        num /= gcd;
        den /= gcd;
        Fraction {
            num: if is_neg { -(num) } else { num },
            den: den,
        }
    }

    pub fn whole_number(num: i64) -> Fraction {
        Fraction { num, den: 1 }
    }

    pub fn is_zero(&self) -> bool {
        self.num == 0
    }

    pub fn is_negative(&self) -> bool {
        self.num < 0
    }

    pub fn integral(&self) -> Option<i64> {
        if self.den == 1 { Some(self.num) } else { None }
    }
}

impl Mul for Fraction {
    type Output = Fraction;

    #[inline]
    fn mul(self, rhs: Self) -> Self::Output {
        // Short-circuit zero since that comes up a lot in RREF, where
        // this code is used.
        if self.is_zero() || rhs.is_zero() {
            Fraction { num: 0, den: 1 }
        } else {
            Fraction::new_unchecked(self.num * rhs.num, self.den * rhs.den)
        }
    }
}

impl DivAssign for Fraction {
    fn div_assign(&mut self, rhs: Self) {
        // (a/b) / (c/d) = (a/b) * (d/c) = (ad)/(bc)
        if rhs.is_zero() {
            panic!("Division by zero");
        }
        if !self.is_zero() {
            *self = Fraction::new_unchecked(self.num * rhs.den, self.den * rhs.num);
        }
    }
}

impl Sub for Fraction {
    type Output = Fraction;

    fn sub(self, rhs: Self) -> Self::Output {
        if rhs.is_zero() {
            self
        } else if self.is_zero() {
            Fraction {
                num: -rhs.num,
                den: rhs.den,
            }
        } else {
            Fraction::new_unchecked(self.num * rhs.den - rhs.num * self.den, self.den * rhs.den)
        }
    }
}

impl SubAssign for Fraction {
    fn sub_assign(&mut self, rhs: Self) {
        if !rhs.is_zero() {
            if self.is_zero() {
                *self = Fraction {
                    num: -rhs.num,
                    den: rhs.den,
                }
            } else {
                *self = *self - rhs;
            }
        }
    }
}

/// Implement Euclid's algorithm
/// https://en.wikipedia.org/wiki/Euclidean_algorithm
/// Props to 2023 day 8
/// Note: assumes a and b are non-negative, and that at least one is non-zero
fn compute_gcd(mut a: i64, mut b: i64) -> i64 {
    if b < a {
        (a, b) = (b, a);
    }
    while b != 0 {
        let prev = b;
        b = a % b;
        a = prev;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gcd() {
        assert_eq!(compute_gcd(1, 1), 1);
        assert_eq!(compute_gcd(2, 2), 2);
        assert_eq!(compute_gcd(4, 2), 2);
    }

    #[test]
    fn test_new() {
        let f = Fraction::new(0, 1).unwrap();
        assert_eq!(f.num, 0);
        assert_eq!(f.den, 1);

        let f = Fraction::new(2, 4).unwrap();
        assert_eq!(f.num, 1);
        assert_eq!(f.den, 2);

        let f = Fraction::new(-2, -4).unwrap();
        assert_eq!(f.num, 1);
        assert_eq!(f.den, 2);

        assert_eq!(Fraction::new(2, -4), Fraction::new(-1, 2));
        assert_eq!(Fraction::new(100, 200), Fraction::new(1, 2));
        assert_eq!(Fraction::new(-40, 4), Fraction::new(-10, 1));

        assert_eq!(Fraction::new(1, 0), None);
    }

    #[test]
    fn test_is_zero() {
        assert!(Fraction::new(0, 1).unwrap().is_zero());
        assert!(!Fraction::new(-1, 1).unwrap().is_zero());
        assert!(!Fraction::new(1, 1).unwrap().is_zero());
    }

    #[test]
    fn test_is_negative() {
        assert!(!Fraction::new(0, 1).unwrap().is_negative());
        assert!(Fraction::new(-1, 1).unwrap().is_negative());
        assert!(!Fraction::new(1, 1).unwrap().is_negative());
    }

    #[test]
    fn test_integral() {
        assert_eq!(Fraction::new(0, 1).unwrap().integral(), Some(0));
        assert_eq!(Fraction::new(-1, 1).unwrap().integral(), Some(-1));
        assert_eq!(Fraction::new(1, 1).unwrap().integral(), Some(1));
        assert_eq!(Fraction::new(1, 2).unwrap().integral(), None);
    }

    #[test]
    fn test_mul() {
        let f1 = Fraction::new(0, 1).unwrap();
        let f2 = Fraction::new(1, 100).unwrap();
        let f3 = Fraction::new(-1, 2).unwrap();
        let f4 = Fraction::new(1, 7).unwrap();
        let f5 = Fraction::new(10, 1).unwrap();

        for fx in [f1, f2, f3, f4] {
            for fy in [f1, f2, f3, f4] {
                assert_eq!(fx * fy, fy * fx);
            }
        }

        assert_eq!(f1 * f2, Fraction::whole_number(0));
        assert_eq!(f1 * f3, Fraction::whole_number(0));

        assert_eq!(f2 * f3, Fraction::new(-1, 200).unwrap());

        assert_eq!(f2 * f2, Fraction::new(1, 10_000).unwrap());
        assert_eq!(f3 * f3, Fraction::new(1, 4).unwrap());

        assert_eq!(f2 * f4, Fraction::new(1, 700).unwrap());

        assert_eq!(f2 * f5, Fraction::new(1, 10).unwrap());
    }

    #[test]
    fn test_div_assign() {
        let f1 = Fraction::new(0, 1).unwrap();
        let f2 = Fraction::new(1, 100).unwrap();
        let f3 = Fraction::new(-1, 2).unwrap();
        let f4 = Fraction::new(1, 7).unwrap();
        let f5 = Fraction::new(10, 1).unwrap();

        let mut f = f1.clone();
        f /= f2;
        assert_eq!(f, f1);

        let mut f = f2.clone();
        f /= f2;
        assert_eq!(f, Fraction::whole_number(1));

        let mut f = f3.clone();
        f /= f3;
        assert_eq!(f, Fraction::whole_number(1));

        let mut f = f2.clone();
        f /= f3;
        assert_eq!(f, Fraction::new(-1, 50).unwrap());

        let mut f = f2.clone();
        f /= f4;
        assert_eq!(f, Fraction::new(7, 100).unwrap());

        let mut f = f2.clone();
        f /= f5;
        assert_eq!(f, Fraction::new(1, 1000).unwrap());
    }

    #[test]
    fn test_sub() {
        let f1 = Fraction::new(0, 1).unwrap();
        let f2 = Fraction::new(1, 100).unwrap();
        let f3 = Fraction::new(-1, 2).unwrap();
        let f4 = Fraction::new(1, 7).unwrap();
        let f5 = Fraction::new(10, 1).unwrap();

        assert_eq!(f1 - f2, Fraction::new(-1, 100).unwrap());
        assert_eq!(f2 - f1, f2);

        assert_eq!(f1 - f3, Fraction::new(1, 2).unwrap());
        assert_eq!(f2 - f3, Fraction::new(51, 100).unwrap());
        assert_eq!(f3 - f2, Fraction::new(-51, 100).unwrap());
        assert_eq!(f2 - f4, Fraction::new(-93, 700).unwrap());
        assert_eq!(f2 - f5, Fraction::new(-999, 100).unwrap());
        assert_eq!(
            Fraction::new(51, 100).unwrap() - Fraction::new(1, 100).unwrap(),
            Fraction::new(1, 2).unwrap()
        );
    }

    #[test]
    fn test_sub_assign() {
        let f1 = Fraction::new(0, 1).unwrap();
        let f2 = Fraction::new(1, 100).unwrap();
        let f3 = Fraction::new(-1, 2).unwrap();
        let f4 = Fraction::new(1, 7).unwrap();

        let mut f = f1.clone();
        f -= f2;
        assert_eq!(f, Fraction::new(-1, 100).unwrap());

        let mut f = f1.clone();
        f -= f3;
        assert_eq!(f, Fraction::new(1, 2).unwrap());

        let mut f = f2.clone();
        f -= f3;
        assert_eq!(f, Fraction::new(51, 100).unwrap());

        let mut f = f2.clone();
        f -= f4;
        assert_eq!(f, Fraction::new(-93, 700).unwrap());

        let mut f = Fraction::whole_number(-10);
        f -= Fraction::whole_number(12) * Fraction::whole_number(0);
        assert_eq!(f, Fraction::whole_number(-10));
    }
}
