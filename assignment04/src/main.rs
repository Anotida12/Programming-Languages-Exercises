#[derive(Debug, PartialEq)]
enum Either<L, R> {
    Left(L),
    Right(R),
}

// 1. Methods of Either
impl<L, R> Either<L, R> {
    fn new(x: R) -> Either<L, R> {
        Either::Right(x)
    }

    fn map<U>(self, f: fn(R) -> U) -> Either<L, U> {
        match self {
            Either::Left(l) => Either::Left(l),
            Either::Right(r) => Either::Right(f(r)),
        }
    }

    fn flat_map<U>(self, f: fn(R) -> Either<L, U>) -> Either<L, U> {
        match self {
            Either::Left(l) => Either::Left(l),
            Either::Right(r) => f(r),
        }
    }
}

// 2. divide and reciprocal
fn divide(a: f64, b: f64) -> Either<String, f64> {
    if b == 0.0 {
        Either::Left(format!("cannot divide {} by 0", a))
    } else {
        Either::Right(a / b)
    }
}

fn reciprocal(x: f64) -> Either<String, f64> {
    divide(1.0, x)
}

// 3. sqrt
fn sqrt(x: f64) -> Either<String, f64> {
    if x < 0.0 {
        Either::Left(format!("cannot take the square root of {}", x))
    } else {
        Either::Right(x.sqrt())
    }
}

fn main() {
    let cases = [
        (1.0, 16.0, Either::Right(4.0)),
        (8.0, 0.0, Either::Left(String::from("cannot divide 8 by 0"))),
        (0.0, 5.0, Either::Left(String::from("cannot divide 1 by 0"))),
        (-1.0, 4.0, Either::Left(String::from("cannot take the square root of -4"))),
    ];

    for (a, b, expected) in cases {
        let result = divide(a, b).flat_map(reciprocal).flat_map(sqrt);
        assert_eq!(result, expected);
        println!("a = {}, b = {} => {:?}", a, b, result);
    }
}
