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
    fn test_simple_tokenization() {
        let expression = "1 + 2";
        let expected = Ok(vec![Token::Number(1.0), Token::Add, Token::Number(2.0)]);
        assert_eq!(tokenize(expression), expected);
    }

    #[test]
    fn test_tokenize_invalid_chars() {
        assert!(tokenize("dsf").is_err());
        assert!(tokenize("+ R").is_err());
        assert!(tokenize("+ =").is_err());
        assert!(tokenize("+ 9&").is_err());
    }
}
