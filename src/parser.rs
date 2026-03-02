use crate::token::Token;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse(&mut self) -> Result<f64, String> {
        let result = self.parse_expression()?;

        if let Some(token) = self.current_token() {
            return Err(format!(
                "Unexpected token at end of expression: {:?}",
                token
            ));
        }

        Ok(result)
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
        let mut left = self.parse_factor()?;

        loop {
            match self.current_token() {
                Some(&Token::Multiply) => {
                    self.advance();
                    let right = self.parse_factor()?;
                    left = left * right;
                }
                Some(&Token::Divide) => {
                    self.advance();
                    let right = self.parse_factor()?;
                    if right == 0.0 {
                        return Err("Division by zero".to_string());
                    }
                    left = left / right;
                }
                _ => break,
            }
        }

        Ok(left)
    }

    pub fn parse_factor(&mut self) -> Result<f64, String> {
        match self.current_token() {
            Some(&Token::Number(num)) => {
                self.advance();
                Ok(num)
            }
            Some(&Token::LeftParen) => {
                self.advance();
                let result = self.parse_expression()?;
                if self.current_token() != Some(&Token::RightParen) {
                    return Err("Missing closing parenthesis".to_string());
                }
                self.advance();
                Ok(result)
            }
            Some(token) => Err(format!("Expected a number but found {:?}", token)),
            None => Err("Unexpected end of expression".to_string()),
        }
    }

    pub fn current_token(&self) -> Option<&Token> {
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
        assert_eq!(parser.parse(), Ok(expected));
    }

    fn assert_fails(expression: &str) {
        match tokenize(expression) {
            Ok(tokens) => {
                let mut parser = Parser::new(tokens);
                assert!(
                    parser.parse().is_err(),
                    "Parser should have returned an error for: {}",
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
        assert_fails("5 +");
        assert_fails("5 + - 2");
        assert_fails("dsf");
        assert_fails("+ R");
        assert_fails("+ =");
        assert_fails("+ 9&");
        assert_fails("10 / 0");
    }

    #[test]
    fn test_terms() {
        assert_parses_to("3 * 5", 15.0);
        assert_parses_to("10 / 2", 5.0);
    }

    #[test]
    fn test_precedence() {
        assert_parses_to("2 + 3 * 4", 14.0);
        assert_parses_to("5 * 2 + 3", 13.0);
        assert_parses_to("20 - 10 / 2", 15.0);
        assert_parses_to("10 / 2 - 3", 2.0);
        assert_parses_to("10 / 2 * 3", 15.0);
    }

    #[test]
    fn test_parentheses() {
        assert_parses_to("(2 + 3) * 4", 20.0);
        assert_parses_to("2 * (3 + 4)", 14.0);
        assert_parses_to("10 / (2 + 3)", 2.0);
        assert_fails("(2 + 3");
        assert_fails("2 + 3)");
    }
}
