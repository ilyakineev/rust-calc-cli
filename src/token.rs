#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Number(f64),
    Add,
    Subtract,
    Multiply,
    Divide,
    LeftParen,
    RightParen,
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens: Vec<Token> = vec![];

    let mut chars = input.chars().peekable();

    while let Some(&c) = chars.peek() {
        match c {
            '0'..='9' | '.' => {
                let mut num_str = String::new();
                while let Some(&c_inner) = chars.peek() {
                    if c_inner.is_digit(10) || c_inner == '.' {
                        num_str.push(c_inner);
                        chars.next();
                    } else {
                        break;
                    }
                }
                match num_str.parse::<f64>() {
                    Ok(num) => tokens.push(Token::Number(num)),
                    Err(_) => return Err(format!("Invalid number: {}", num_str)),
                }
            }
            '+' => {
                tokens.push(Token::Add);
                chars.next();
            }
            '-' => {
                tokens.push(Token::Subtract);
                chars.next();
            }
            '*' => {
                tokens.push(Token::Multiply);
                chars.next();
            }
            '/' => {
                tokens.push(Token::Divide);
                chars.next();
            }
            '(' => {
                tokens.push(Token::LeftParen);
                chars.next();
            }
            ')' => {
                tokens.push(Token::RightParen);
                chars.next();
            }
            ' ' | '\t' | '\n' | '\r' => {
                chars.next();
            }
            _ => {
                return Err(format!("Unknown character: {}", c));
            }
        }
    }

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_expression() {
        let expression = "5 + 3 * 2";
        let expected = Ok(vec![
            Token::Number(5.0),
            Token::Add,
            Token::Number(3.0),
            Token::Multiply,
            Token::Number(2.0),
        ]);
        assert_eq!(tokenize(expression), expected);
    }

    #[test]
    fn test_expression_with_parentheses() {
        let expression = "(5 + 3) * 2";
        let expected = Ok(vec![
            Token::LeftParen,
            Token::Number(5.0),
            Token::Add,
            Token::Number(3.0),
            Token::RightParen,
            Token::Multiply,
            Token::Number(2.0),
        ]);
        assert_eq!(tokenize(expression), expected);
    }

    #[test]
    fn test_expression_with_lots_of_whitespace() {
        let expression = "  \t 5   + \n 3  ";
        let expected = Ok(vec![Token::Number(5.0), Token::Add, Token::Number(3.0)]);
        assert_eq!(tokenize(expression), expected);
    }

    #[test]
    fn test_expression_without_whitespace() {
        let expression = "5+3*(2-1)/4";
        let expected = Ok(vec![
            Token::Number(5.0),
            Token::Add,
            Token::Number(3.0),
            Token::Multiply,
            Token::LeftParen,
            Token::Number(2.0),
            Token::Subtract,
            Token::Number(1.0),
            Token::RightParen,
            Token::Divide,
            Token::Number(4.0),
        ]);
        assert_eq!(tokenize(expression), expected);
    }

    #[test]
    fn test_floating_point_numbers() {
        let expression = "1.5 * .5"; // .5 - валидная запись для 0.5
        let expected = Ok(vec![
            Token::Number(1.5),
            Token::Multiply,
            Token::Number(0.5),
        ]);
        assert_eq!(tokenize(expression), expected);
    }

    #[test]
    fn test_unary_minus_imitation() {
        let expression = "-5 + 10";
        let expected = Ok(vec![
            Token::Subtract,
            Token::Number(5.0),
            Token::Add,
            Token::Number(10.0),
        ]);
        assert_eq!(tokenize(expression), expected);
    }

    #[test]
    fn test_invalid_character() {
        let expression = "5 & 4";
        assert!(tokenize(expression).is_err());
    }

    #[test]
    fn test_invalid_number() {
        let expression = "1.2.3";
        assert!(tokenize(expression).is_err());
    }

    #[test]
    fn test_number_followed_by_letter() {
        let expression = "12a + 5";
        assert!(tokenize(expression).is_err());
    }
}
