use super::definitions;

pub fn tokenize(str: &str) -> definitions::Tokens {
    let mut tokens: definitions::Tokens = vec![];

    let mut is_num = false;
    let mut is_after_decimal_point = false;
    let mut after_point_multiplier = 0.0;
    let mut num: f64 = 0.0;

    for c in str.chars() {
        match c {
            '0'..'9' => {
                is_num = true;
                let digit = c.to_digit(10).unwrap() as f64;
                if is_after_decimal_point {
                    num += digit * after_point_multiplier;
                    after_point_multiplier *= 0.1;
                } else {
                    num *= 10.0;
                    num += digit;
                }
                continue;
            }
            '.' => {
                if !is_num {
                    tokens.push(definitions::Token::Error);
                } else {
                    if is_after_decimal_point {
                        tokens.push(definitions::Token::Error);
                    } else {
                        is_after_decimal_point = true;
                        after_point_multiplier = 0.1;
                    }
                }
                continue;
            }
            _ => {
                if is_num {
                    tokens.push(definitions::Token::Number(num));
                    is_num = false;
                    is_after_decimal_point = false;
                    after_point_multiplier = 0.0;
                    num = 0.0;
                }
            }
        }

        let token = match c {
            '+' => definitions::Token::Plus,
            '-' => definitions::Token::Minus,
            '*' => definitions::Token::Mul,
            '/' => definitions::Token::Div,
            '(' => definitions::Token::Lparen,
            ')' => definitions::Token::Rparen,
            '^' => definitions::Token::Pow,
            ' ' | '\t' | '\n' => definitions::Token::Noop,
            _ => definitions::Token::Error,
        };

        if !matches!(token, definitions::Token::Noop) {
            tokens.push(token);
        }
    }

    if is_num {
        tokens.push(definitions::Token::Number(num));
    }

    tokens
}
