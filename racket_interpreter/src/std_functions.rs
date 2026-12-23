use crate::{Evaluation, Function};
use std::{
    collections::HashMap,
    process::{self, ExitCode},
};

/// Returns a HashMap that maps Racket standard function names to their implementation.
/// For instance, "+" maps to std_functions::add.
/// When adding a new standard function, be sure to also add it to this list!
pub fn get_identifiers() -> HashMap<&'static str, Function> {
    let mut map: HashMap<&'static str, Function> = HashMap::new();
    map.insert("+", add);
    map.insert("-", subtract);
    map.insert("*", multiply);
    map.insert("/", divide);
    map.insert("modulo", modulo);
    map.insert("equal?", equal);
    map.insert("=", equal);
    map.insert("<", less_than);
    map.insert("<=", less_than_or_equal);
    map.insert(">", greater_than);
    map.insert(">=", greater_than_or_equal);
    map.insert("min", min);
    map.insert("max", max);
    map.insert("abs", abs);
    map.insert("exit", exit);
    map
}

/// (+ arg1 arg2 ... argz)
/// (add arg1 arg2 ... argz)
///NOTE: When calling, exclude operands
pub fn add(args: &[String]) -> Evaluation {
    let mut sum: i64 = 0;

    if args.is_empty() {
        return Ok(sum.to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => {
                return Err(format!(
                    "Could not parse String to i64 when adding. String: {}",
                    arg
                ));
            }
        };
        sum += n;
    }
    Ok(sum.to_string())
}

/// (- arg1 arg2 ... argz)
/// (subtract arg1 arg2 ... argz)
pub fn subtract(args: &[String]) -> Evaluation {
    let mut difference: i64 = 0;
    let mut difference_usable: bool = false;

    if args.is_empty() {
        return Err("Racket - function requires at least one argument.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => {
                return Err(format!(
                    "Could not parse String to i64 when subtracting. String: {}",
                    arg
                ));
            }
        };
        if args.len() == 1 {
            difference = difference - n;
            break;
        }

        if difference_usable {
            difference -= n;
        } else {
            difference = n;
            difference_usable = true;
        }
    }
    Ok(difference.to_string())
}

/// (* arg1 arg2 ... argz)
/// (multiply arg1 arg2 ... argz)
pub fn multiply(args: &[String]) -> Evaluation {
    let mut product: i64 = 1;

    if args.is_empty() {
        return Ok(product.to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => {
                return Err(format!(
                    "Could not parse String to i64 when multiplying. String: {}",
                    arg
                ));
            }
        };
        product *= n;
    }
    Ok(product.to_string())
}

/// (/ arg1 arg2 ... argz)
/// (divide arg1 arg2 ... argz)
pub fn divide(args: &[String]) -> Evaluation {
    let mut quotient: i64 = 0;

    if args.is_empty() {
        return Err("Racket / function requires at least one argument.".to_string());
    }

    let mut quotient_usable: bool = false;
    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => {
                return Err(format!(
                    "Could not parse String to i64 when dividing. String: {}",
                    arg
                ));
            }
        };

        if n == 0 {
            return Err("Division by zero is not allowed.".to_string());
        } else if args.len() == 1 {
            return Ok(format!("1/{}", n));
        } else if quotient_usable {
            quotient /= n;
        } else {
            quotient = n;
            quotient_usable = true;
        }
    }
    Ok(quotient.to_string())
}

/// (modulo arg1 arg2 ... argz)
pub fn modulo(args: &[String]) -> Evaluation {
    let mut remainder: i64 = 0;
    let mut remainder_usable: bool = false;

    if args.len() < 2 {
        return Err("Racket modulo function requires at least two arguments.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => {
                return Err(format!(
                    "Could not parse String to i64 when calculating modulo. String: {}",
                    arg
                ));
            }
        };

        if n == 0 {
            return Err("Modulo by zero is not allowed.".to_string());
        }

        if remainder_usable {
            remainder %= n;
        } else {
            remainder = n;
            remainder_usable = true;
        }
    }
    Ok(remainder.to_string())
}

pub fn equal(args: &[String]) -> Evaluation {
    let mut prev: i64 = 0;
    let mut prev_usable: bool = false;

    if args.is_empty() {
        return Err("Racket = function requires at least one argument.".to_string());
    }

    if args.len() == 1 {
        return Ok("#t".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => {
                return Err(format!(
                    "Could not parse String to i64 when comparing = equality. String: {}",
                    arg
                ));
            }
        };
        if prev_usable {
            if prev != n {
                return Ok("#f".to_string());
            }
        } else {
            prev = n;
            prev_usable = true;
        }
    }
    Ok("#t".to_string())
}

pub fn less_than(args: &[String]) -> Evaluation {
    let mut prev: i64 = 0;
    let mut prev_usable: bool = false;

    if args.len() < 2 {
        return Err("Racket < function requires at least two arguments.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => {
                return Err(format!(
                    "Could not parse String to i64 when comparing <. String: {}",
                    arg
                ));
            }
        };
        if prev_usable {
            if prev >= n {
                return Ok("#f".to_string());
            }
        } else {
            prev = n;
            prev_usable = true;
        }
    }
    Ok("#t".to_string())
}

pub fn less_than_or_equal(args: &[String]) -> Evaluation {
    let mut prev: i64 = 0;
    let mut prev_usable: bool = false;

    if args.len() < 2 {
        return Err("Racket <= function requires at least two arguments.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => {
                return Err(format!(
                    "Could not parse String to i64 when comparing <=. String: {}",
                    arg
                ));
            }
        };
        if prev_usable {
            if prev > n {
                return Ok("#f".to_string());
            }
        } else {
            prev = n;
            prev_usable = true;
        }
    }
    Ok("#t".to_string())
}

pub fn greater_than(args: &[String]) -> Evaluation {
    let mut prev: i64 = 0;
    let mut prev_usable: bool = false;

    if args.len() < 2 {
        return Err("Racket > function requires at least two arguments.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => {
                return Err(format!(
                    "Could not parse String to i64 when comparing >. String: {}",
                    arg
                ));
            }
        };
        if prev_usable {
            if prev <= n {
                return Ok("#f".to_string());
            }
        } else {
            prev = n;
            prev_usable = true;
        }
    }
    Ok("#t".to_string())
}

pub fn greater_than_or_equal(args: &[String]) -> Evaluation {
    let mut prev: i64 = 0;
    let mut prev_usable: bool = false;

    if args.len() < 2 {
        return Err("Racket >= function requires at least two arguments.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => {
                return Err(format!(
                    "Could not parse String to i64 when comparing >=. String: {}",
                    arg
                ));
            }
        };
        if prev_usable {
            if prev < n {
                return Ok("#f".to_string());
            }
        } else {
            prev = n;
            prev_usable = true;
        }
    }
    Ok("#t".to_string())
}

pub fn min(args: &[String]) -> Evaluation {
    let mut min: i64 = 0;
    let mut min_usable: bool = false;

    if args.is_empty() {
        return Err("Racket min function requires at least one argument.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => {
                return Err(format!(
                    "Could not parse String to i64 when finding min. String: {}",
                    arg
                ));
            }
        };
        if min_usable {
            if min > n {
                min = n;
            }
        } else {
            min = n;
            min_usable = true;
        }
    }
    Ok(min.to_string())
}

pub fn max(args: &[String]) -> Evaluation {
    let mut max: i64 = 0;
    let mut max_usable: bool = false;

    if args.is_empty() {
        return Err("Racket max function requires at least one argument.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => {
                return Err(format!(
                    "Could not parse String to i64 when finding max. String: {}",
                    arg
                ));
            }
        };
        if max_usable {
            if max < n {
                max = n;
            }
        } else {
            max = n;
            max_usable = true;
        }
    }
    Ok(max.to_string())
}

pub fn abs(args: &[String]) -> Evaluation {
    if args.len() != 1 {
        return Err("Racket abs function requires exactly one argument.".to_string());
    }

    let n: i64 = match args[0].parse::<i64>() {
        Ok(n) => n,
        Err(_) => {
            return Err(format!(
                "Could not parse String to i64 when finding absolute value. String: {}",
                args[0]
            ));
        }
    };
    Ok(n.abs().to_string())
}

pub fn exit(_: &[String]) -> Evaluation {
    process::exit(0)
}

#[cfg(test)]
mod std_functions_tests {
    use super::*;

    fn convert_to_int(input: String) -> i32 {
        input
            .trim()
            .parse()
            .expect(&format!("Failed to parse \"{}\" as an integer.", input))
    }

    #[test]
    fn can_do_basic_addition() {
        assert_eq!(
            convert_to_int(add(&["10".to_string(), "10".to_string()]).unwrap()),
            20
        );
    }

    #[test]
    fn can_do_complex_addition() {
        assert_eq!(
            convert_to_int(
                add(&[
                    "2".to_string(),
                    "3".to_string(),
                    "5".to_string(),
                    "10".to_string()
                ])
                .unwrap()
            ),
            20
        );
    }

    #[test]
    fn add_with_no_arguments() {
        assert_eq!(convert_to_int(add(&[]).unwrap()), 0);
    }

    #[test]
    fn add_with_one_argument() {
        assert_eq!(convert_to_int(add(&["20".to_string()]).unwrap()), 20);
    }

    #[test]
    fn add_with_non_integer_symbol() {
        assert!(add(&["x".to_string()]).is_err());
    }

    #[test]
    fn can_do_basic_subtraction() {
        assert_eq!(
            convert_to_int(subtract(&["30".to_string(), "10".to_string()]).unwrap()),
            20
        );
    }

    #[test]
    fn can_do_complex_subtraction() {
        assert_eq!(
            convert_to_int(
                subtract(&[
                    "40".to_string(),
                    "10".to_string(),
                    "5".to_string(),
                    "3".to_string(),
                    "2".to_string(),
                ])
                .unwrap()
            ),
            20
        );
    }

    #[test]
    fn subtract_with_no_arguments() {
        assert!(subtract(&[]).is_err());
    }

    #[test]
    fn subtract_with_one_argument() {
        assert_eq!(convert_to_int(subtract(&["-20".to_string()]).unwrap()), 20);
    }

    #[test]
    fn subtract_with_non_integer_symbol() {
        assert!(subtract(&["x".to_string()]).is_err());
    }

    #[test]
    fn can_do_basic_multiplication() {
        assert_eq!(
            convert_to_int(multiply(&["4".to_string(), "5".to_string()]).unwrap()),
            20
        );
    }

    #[test]
    fn can_do_complex_multiplication() {
        assert_eq!(
            convert_to_int(multiply(&["2".to_string(), "2".to_string(), "5".to_string()]).unwrap()),
            20
        );
    }

    #[test]
    fn multiply_with_no_arguments() {
        assert_eq!(convert_to_int(multiply(&[]).unwrap()), 1);
    }

    #[test]
    fn multiply_with_one_argument() {
        assert_eq!(convert_to_int(multiply(&["20".to_string()]).unwrap()), 20);
    }

    #[test]
    fn multiply_with_non_integer_symbol() {
        assert!(multiply(&["x".to_string()]).is_err());
    }

    #[test]
    fn can_do_basic_division() {
        assert_eq!(
            convert_to_int(divide(&["40".to_string(), "2".to_string()]).unwrap()),
            20
        );
    }

    #[test]
    fn can_do_complex_division() {
        assert_eq!(
            convert_to_int(divide(&["80".to_string(), "2".to_string(), "2".to_string()]).unwrap()),
            20
        );
    }

    #[test]
    fn divide_with_no_arguments() {
        assert!(divide(&[]).is_err());
    }

    #[test]
    fn divide_with_one_argument() {
        assert_eq!(divide(&["20".to_string()]).unwrap(), "1/20");
    }

    #[test]
    fn divide_with_non_integer_symbol() {
        assert!(divide(&["x".to_string()]).is_err());
    }

    #[test]
    fn can_do_basic_modulo() {
        assert_eq!(
            convert_to_int(modulo(&["120".to_string(), "50".to_string()]).unwrap()),
            20
        );
    }

    #[test]
    fn can_do_complex_modulo() {
        assert_eq!(
            convert_to_int(modulo(&["100".to_string(), "80".to_string()]).unwrap()),
            20
        );
    }

    #[test]
    fn modulo_with_no_arguments() {
        assert!(modulo(&[]).is_err());
    }

    #[test]
    fn modulo_with_one_argument() {
        assert!(modulo(&["20".to_string()]).is_err());
    }

    #[test]
    fn modulo_with_non_integer_symbol() {
        assert!(modulo(&["x".to_string(), "50".to_string()]).is_err());
    }

    #[test]
    fn can_do_basic_min() {
        assert_eq!(
            convert_to_int(min(&["20".to_string(), "30".to_string()]).unwrap()),
            20
        );
    }

    #[test]
    fn can_do_complex_min() {
        assert_eq!(
            convert_to_int(
                min(&[
                    "20".to_string(),
                    "21".to_string(),
                    "22".to_string(),
                    "23".to_string(),
                    "24".to_string(),
                ])
                .unwrap()
            ),
            20
        );
    }

    #[test]
    fn min_with_no_arguments() {
        assert!(min(&[]).is_err());
    }

    #[test]
    fn min_with_one_argument() {
        assert_eq!(convert_to_int(min(&["20".to_string()]).unwrap()), 20);
    }

    #[test]
    fn min_with_non_integer_symbol() {
        assert!(min(&["x".to_string()]).is_err());
    }

    #[test]
    fn can_do_basic_max() {
        assert_eq!(
            convert_to_int(max(&["20".to_string(), "5".to_string()]).unwrap()),
            20
        );
    }

    #[test]
    fn can_do_complex_max() {
        assert_eq!(
            convert_to_int(
                max(&[
                    "5".to_string(),
                    "6".to_string(),
                    "7".to_string(),
                    "8".to_string(),
                    "20".to_string(),
                ])
                .unwrap()
            ),
            20
        );
    }

    #[test]
    fn max_with_no_arguments() {
        assert!(max(&[]).is_err());
    }

    #[test]
    fn max_with_one_argument() {
        assert_eq!(convert_to_int(max(&["20".to_string()]).unwrap()), 20);
    }

    #[test]
    fn max_with_non_integer_symbol() {
        assert!(max(&["x".to_string()]).is_err());
    }

    #[test]
    fn can_do_basic_abs() {
        assert_eq!(convert_to_int(abs(&["-20".to_string()]).unwrap()), 20);
    }

    #[test]
    fn can_do_complex_abs() {
        assert_eq!(convert_to_int(abs(&["20".to_string()]).unwrap()), 20);
    }

    #[test]
    fn abs_with_no_arguments() {
        assert!(abs(&[]).is_err());
    }

    #[test]
    fn abs_with_one_argument() {
        assert_eq!(convert_to_int(abs(&["-20".to_string()]).unwrap()), 20);
    }

    #[test]
    fn abs_with_non_integer_symbol() {
        assert!(abs(&["x".to_string()]).is_err());
    }
}
