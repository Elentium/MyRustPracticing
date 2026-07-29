use super::definitions;

impl definitions::Parser {
    pub fn new(tokens: definitions::Tokens) -> Self {
        definitions::Parser { tokens, pos: 0 }
    }

    pub fn peek_token(&self) -> Option<&definitions::Token> {
        self.tokens.get(self.pos)
    }

    pub fn advance(&mut self) {
        self.pos += 1;
    }

    fn classify_token(
        token: definitions::Token,
    ) -> Result<definitions::Token, definitions::ParseError> {
        match token {
            definitions::Token::Error | definitions::Token::Noop => {
                Err(definitions::ParseError::InvalidToken)
            }
            other => Ok(other),
        }
    }

    pub fn parse(&mut self) -> Result<definitions::Expression, definitions::ParseError> {
        if self.peek_token().is_none() {
            return Err(definitions::ParseError::UnexpectedEOF);
        }

        let expr = self.parse_expression()?;

        match self.peek_token() {
            None => Ok(expr),
            Some(token) => {
                let token = token.clone();
                Err(definitions::ParseError::UnexpectedToken(
                    Self::classify_token(token)?,
                ))
            }
        }
    }

    fn expect_rparen(&mut self) -> Result<(), definitions::ParseError> {
        match self.peek_token() {
            Some(definitions::Token::Rparen) => {
                self.advance();
                Ok(())
            }
            Some(token) => {
                let token = token.clone();
                Err(definitions::ParseError::UnexpectedToken(
                    Self::classify_token(token)?,
                ))
            }
            None => Err(definitions::ParseError::UnmatchedParentheses),
        }
    }

    fn match_add_or_sub(&mut self) -> Option<definitions::BinaryOp> {
        match self.peek_token() {
            Some(definitions::Token::Plus) => {
                self.advance();
                Some(definitions::BinaryOp::Add)
            }
            Some(definitions::Token::Minus) => {
                self.advance();
                Some(definitions::BinaryOp::Subtract)
            }
            _ => None,
        }
    }

    fn match_mul_or_div(&mut self) -> Option<definitions::BinaryOp> {
        match self.peek_token() {
            Some(definitions::Token::Mul) => {
                self.advance();
                Some(definitions::BinaryOp::Multiply)
            }
            Some(definitions::Token::Div) => {
                self.advance();
                Some(definitions::BinaryOp::Divide)
            }
            _ => None,
        }
    }

    fn match_pow(&mut self) -> Option<definitions::BinaryOp> {
        match self.peek_token() {
            Some(definitions::Token::Pow) => {
                self.advance();
                Some(definitions::BinaryOp::Power)
            }
            _ => None,
        }
    }

    fn parse_expression(&mut self) -> Result<definitions::Expression, definitions::ParseError> {
        let mut left = self.parse_term()?;

        while let Some(op) = self.match_add_or_sub() {
            let right = self.parse_term()?;

            left = definitions::Expression::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    pub fn parse_primary(&mut self) -> Result<definitions::Expression, definitions::ParseError> {
        let token = match self.peek_token() {
            Some(token) => Self::classify_token(token.clone())?,
            None => return Err(definitions::ParseError::UnexpectedEOF),
        };

        match token {
            definitions::Token::Number(val) => {
                self.advance();
                Ok(definitions::Expression::Number(val))
            }

            definitions::Token::Minus => {
                self.advance();
                let child = self.parse_primary()?;
                Ok(definitions::Expression::Unary {
                    op: definitions::UnaryOp::Negate,
                    child: Box::new(child),
                })
            }

            definitions::Token::Plus => {
                self.advance();
                let child = self.parse_primary()?;
                Ok(definitions::Expression::Unary {
                    op: definitions::UnaryOp::Identity,
                    child: Box::new(child),
                })
            }

            definitions::Token::Lparen => {
                self.advance();
                let expr = self.parse_expression()?;
                self.expect_rparen()?;
                Ok(expr)
            }

            other => Err(definitions::ParseError::UnexpectedToken(other)),
        }
    }

    pub fn parse_pow(&mut self) -> Result<definitions::Expression, definitions::ParseError> {
        let mut left = self.parse_primary()?;

        while let Some(op) = self.match_pow() {
            let right = self.parse_pow()?;

            left = definitions::Expression::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    pub fn parse_term(&mut self) -> Result<definitions::Expression, definitions::ParseError> {
        let mut left = self.parse_pow()?;

        while let Some(op) = self.match_mul_or_div() {
            let right = self.parse_pow()?;

            left = definitions::Expression::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }
}
