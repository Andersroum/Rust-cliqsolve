mod common;
use common::{Fraction, SquareRoot, simplify_fraction};
use std::{env, fmt::Display};

enum QuadraticResult {
    OneReal {
        x: Fraction,
    },
    TwoReal {
        first_part: Fraction,
        sqrt_part: SquareRoot,
    },
    Complex {
        first_part: Fraction,
        second_part: Fraction,
        inside_sqrt: Fraction,
    },
}

impl Display for QuadraticResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QuadraticResult::OneReal { x } => {
                write!(f, "{}", x)
            }
            QuadraticResult::TwoReal {
                first_part,
                sqrt_part,
            } => {
                write!(f, "{} ± {}", first_part, sqrt_part)
            }
            QuadraticResult::Complex {
                first_part,
                second_part,
                inside_sqrt,
            } => {
                if inside_sqrt.numerator == inside_sqrt.denominator {
                    if second_part.denominator == 1 {
                        write!(f, "{} ± {}i", first_part, second_part)
                    } else {
                        write!(f, "{} ± ({})i", first_part, second_part)
                    }
                } else {
                    if second_part.denominator == 1 {
                        write!(f, "{} ± {}i√{}", first_part, second_part, inside_sqrt)
                    } else {
                        write!(f, "{} ± ({})i√{}", first_part, second_part, inside_sqrt)
                    }
                }
            }
        }
    }
}

fn print_help() {
    println!("Rust intelligent qsolver");
    println!("Solve equations in the form ax^2 + bx +c\n");
    println!("USAGE:");
    println!("      cargo run -- <a> <b> <c>");
    println!("      *a,b and c must be numbers\n");
    println!("FLAGS:");
    println!("      'help' / 'h' / '--help' / '-h'  print this message\n");
    println!("EXAMPLES:");
    println!("         cargo run -- 1 -5 6      with non decimal numbers");
    println!("         cargo run -- 6 5.34 8.3  with decimal numbers too ");
}

fn exact_decimal(x: &str) -> Result<Fraction, &'static str> {
    let (before, after): (&str, &str) = match x.split_once(".") {
        Some((a, b)) => (a, b),
        None => return Err("Failed to convert one of your inputs"),
    };
    let k: u32 = after.len() as u32;
    let denominator: i128 = 10i128.pow(k);

    let numerator: String = format!("{}{}", before, after);
    let numerator: i128 = numerator
        .parse::<i128>()
        .map_err(|_| "Failed to convert one of your inputs")?;

    Ok(simplify_fraction(numerator, denominator))
}

fn contains_dot(x: String) -> Result<Fraction, &'static str> {
    match x.parse::<f64>() {
        Ok(num) => Ok(Fraction::try_from(num))?,
        Err(_) => Err("Failed to convert one of your inputs"),
    }
}

fn maybe_number(x: String) -> Result<Fraction, &'static str> {
    match x.parse::<i128>() {
        Ok(num) => Ok(Fraction::new(num, 1)),
        Err(_) => Err("Failed to convert one of your inputs"),
    }
}

fn trasform(x: String) -> Result<Fraction, &'static str> {
    if let Some((num, den)) = x.split_once("/") {
        let num = num
            .parse::<i128>()
            .map_err(|_| "Failed to convert one of your inputs")?;
        let den = den
            .parse::<i128>()
            .map_err(|_| "Failed to convert one of your inputs")?;

        if den == 0 {
            Err("The denominator cannot be zero")
        } else {
            Ok(Fraction::new(num, den))
        }
    } else if let Some((_, after)) = x.split_once(".") {
        if after.len() > 10 {
            contains_dot(x)
        } else {
            exact_decimal(&x)
        }
    } else {
        maybe_number(x)
    }
}

fn construct_result(
    a: Fraction,
    b: Fraction,
    c: Fraction,
) -> Result<QuadraticResult, &'static str> {
    if a.numerator == 0 {
        return Err("a cannot be zero");
    }

    let neg_four: Fraction = Fraction::new(-4, 1);
    let neg_one: Fraction = Fraction::new(-1, 1);
    let two: Fraction = Fraction::new(2, 1);

    let det: Fraction = (&b * &b) + (&neg_four * &a * &c);
    let den: Fraction = two * a;
    let first_part: Fraction = (neg_one * b) / &den;

    let square_root: SquareRoot = det.square_root();
    let outside: Fraction = square_root.outside;
    let inside: Fraction = square_root.inside;

    let second_part = outside / den;

    if det.numerator == 0 {
        Ok(QuadraticResult::OneReal { x: first_part })
    } else if det.numerator < 0 {
        Ok(QuadraticResult::Complex {
            first_part,
            second_part,
            inside_sqrt: inside,
        })
    } else {
        Ok(QuadraticResult::TwoReal {
            first_part,
            sqrt_part: SquareRoot {
                outside: second_part,
                inside,
            },
        })
    }
}

fn main() -> Result<(), &'static str> {
    let args: Vec<String> = env::args().skip(1).take(3).collect();

    match args.first().map(|s| s.as_str()) {
        Some("help") | Some("--help") | Some("-h") | Some("h") => {
            print_help();
            return Ok(());
        }

        None => {
            return Err("No arguments were entered.Run with 'help' for more informations");
        }
        _ if args.len() != 3 => {
            return Err("Entered arguments are not enough");
        }

        _ => {}
    }
    let args: [String; 3] = args.try_into().unwrap();

    let [a, b, c] = args;

    let a: Fraction = trasform(a)?;
    let b: Fraction = trasform(b)?;
    let c: Fraction = trasform(c)?;

    let result: QuadraticResult = construct_result(a, b, c)?;

    match result {
        QuadraticResult::OneReal { x: _ } => {
            println!("this quadratic has one real solution:");
            println!("      {}", result)
        }
        QuadraticResult::TwoReal {
            first_part: _,
            sqrt_part: _,
        } => {
            println!("this quadratic has two real solutions:");
            println!("      {}", result)
        }
        QuadraticResult::Complex {
            first_part: _,
            second_part: _,
            inside_sqrt: _,
        } => {
            println!("this quadratic has complex solutions:");
            println!("      {}", result)
        }
    }

    Ok(())
}
