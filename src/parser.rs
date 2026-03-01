use crate::token::Token;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse(tokens: &[Token]) -> Result<f64, String> {
        let mut parser = Parser::new(tokens.to_vec());
        parser.parse_expression()
    }

    pub fn parse_expression(&mut self) -> Result<f64, String> {
        let mut left = self.parse_term()?;
        loop {
            match self.current_token() {
                Some(&Token::Add) => {
                    self.advance();
                    let right = self.parse_term()?;
                    left = left + right;
                }
                Some(&Token::Subtract) => {
                    self.advance();
                    let right = self.parse_term()?;
                    left = left - right;
                }
                _ => break,
            }
        }

        Ok(left)
    }

    pub fn parse_term(&mut self) -> Result<f64, String> {
        // Для умножения и деления
        let mut result: Result<f64, String> = self.parse_factor();
        result
    }

    pub fn parse_factor(&mut self) -> Result<f64, String> {
        match self.current_token() {
            Some(&Token::Number(num)) => {
                self.advance();
                Ok(num)
            }
            Some(token) => Err(format!("Ожидалось число, а найден {:?}", token)),
            None => Err("Неожиданный конец выражения".to_string()),
        }
    }

    pub fn current_token(&mut self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) {
        self.pos += 1;
    }
}

// ---------------------------Tests---------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::tokenize;

    fn assert_parses_to(expression: &str, expected: f64) {
        let tokens = tokenize(expression).unwrap();
        let mut parser = Parser::new(tokens);
        assert_eq!(parser.parse_expression(), Ok(expected));
    }

    fn assert_fails(expression: &str) {
        match tokenize(expression) {
            Ok(tokens) => {
                let mut parser = Parser::new(tokens);
                assert!(
                    parser.parse_expression().is_err(),
                    "Парсер должен был вернуть ошибку для: {}",
                    expression
                );
            }
            Err(_) => {}
        }
    }

    #[test]
    fn test_simple_operations() {
        assert_parses_to("5.0", 5.0);
        assert_parses_to("5.0 + 2.0", 7.0);
        assert_parses_to("5 + 2", 7.0);
        assert_parses_to("5.0 - 2.0", 3.0);
        assert_parses_to("5 - 2", 3.0);

        assert_parses_to(" 5.0", 5.0);
        assert_parses_to("5.0 + 2.0 ", 7.0);
        assert_parses_to("5   + 2", 7.0);
        assert_parses_to("5.0 -   2.0", 3.0);
        assert_parses_to(" 5  - 2  ", 3.0);

        assert_parses_to("5.0-2.0", 3.0);
        assert_parses_to("5-2", 3.0);
    }

    #[test]
    fn test_chained_operations() {
        assert_parses_to("5.0 + 2.0 - 4.0", 3.0);
        assert_parses_to("10 - 3 - 2", 5.0);
    }

    #[test]
    fn test_negative_results() {
        assert_parses_to("3.0 - 10.0", -7.0);
        assert_parses_to("2 - 3 - 4", -5.0);
    }

    #[test]
    fn test_error_cases() {
        assert_fails("+ 5");
        assert_fails("ываыва");
        assert_fails("+ в");
        assert_fails("5 +");
        assert_fails("5 + - 2");
    }
}
