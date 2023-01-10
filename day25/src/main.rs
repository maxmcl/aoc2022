use std::env;
use std::fmt;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

type Decimal = i64;

const BASE: Decimal = 5;

#[derive(Debug)]
enum SnafuDigit {
    Two,
    One,
    Zero,
    Minus,
    DoubleMinus,
}

impl SnafuDigit {
    fn get_multiplier(&self) -> Decimal {
        use SnafuDigit::*;
        match self {
            Two => 2,
            One => 1,
            Zero => 0,
            Minus => -1,
            DoubleMinus => -2,
        }
    }

    fn get_value(&self, power: u32) -> Decimal {
        self.get_multiplier() * BASE.pow(power)
    }
}

impl fmt::Display for SnafuDigit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use SnafuDigit::*;
        let symbol = match self {
            Two => '2',
            One => '1',
            Zero => '0',
            Minus => '-',
            DoubleMinus => '=',
        };
        write!(f, "{}", symbol)
    }
}

#[derive(Default)]
struct SnafuNumber {
    digits: Vec<SnafuDigit>,
}

fn find_max_power(decimal: &Decimal) -> (u32, SnafuDigit) {
    let mut power = 0;

    loop {
        for digit in [SnafuDigit::Two, SnafuDigit::One] {
            let rem = (decimal - digit.get_value(power)).abs();
            let max_value: Decimal = (0..power).map(|power| 2 * BASE.pow(power)).sum();
            if rem <= max_value {
                return (power, digit);
            }
        }

        power += 1;
    }
}

impl SnafuNumber {
    fn to_decimal(&self) -> Decimal {
        self.digits
            .iter()
            .rev()
            .enumerate()
            .map(|(power, digit)| digit.get_value(power as u32))
            .sum()
    }

    fn from_decimal(mut decimal: Decimal) -> Self {
        let mut out = Self::default();

        let (max_power, first_digit) = find_max_power(&decimal);

        decimal -= first_digit.get_value(max_power);

        out.digits.push(first_digit);

        const DIGITS: [SnafuDigit; 5] = [
            SnafuDigit::Two,
            SnafuDigit::DoubleMinus,
            SnafuDigit::One,
            SnafuDigit::Minus,
            SnafuDigit::Zero,
        ];

        for power in (0..max_power).rev() {
            println!("{out}");
            let mut found = false;
            for digit in DIGITS {
                let rem = (decimal - digit.get_value(power)).abs();
                let max_value: Decimal = (0..power).map(|power| 2 * BASE.pow(power)).sum();
                if rem <= max_value {
                    found = true;
                    decimal -= digit.get_value(power);
                    out.digits.push(digit);
                    break;
                }
            }
            if !found {
                panic!("Failed to convert {} to SNAFU", decimal);
            }
        }

        out
    }
}

impl fmt::Display for SnafuNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SNAFU number: ")?;
        self.digits
            .iter()
            .for_each(|digit| write!(f, "{}", digit).expect("Failed to format SnafuNumber"));
        Ok(())
    }
}

impl From<String> for SnafuNumber {
    fn from(line: String) -> Self {
        let mut temp = Self::default();

        for value in line.chars() {
            use SnafuDigit::*;
            temp.digits.push(match value {
                '2' => Two,
                '1' => One,
                '0' => Zero,
                '-' => Minus,
                '=' => DoubleMinus,
                _ => panic!("Invalid value: {}", value),
            });
        }

        temp
    }
}

fn prepare() -> Vec<SnafuNumber> {
    let reader = BufReader::new(
        File::open(env::args().nth(1).expect("usage: <bin> <filename>"))
            .expect("Failed to open file"),
    );

    reader
        .lines()
        .map(|line| SnafuNumber::from(line.expect("Invalid line")))
        .collect()
}

fn main() {
    let numbers = prepare();

    let sum: Decimal = numbers
        .into_iter()
        .map(|number| {
            let decimal = number.to_decimal();
            println!("{} => {}", number, decimal);

            decimal
        })
        .sum();

    println!("Decimal sum: {}", sum);
    println!("{}", SnafuNumber::from_decimal(sum));
}
