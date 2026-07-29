mod definitions;
mod executor;
mod lexer;
mod parser;

pub fn parse_string(input: &str) -> Result<definitions::Expression, definitions::ParseError> {
    let tokens = lexer::tokenize(input);
    let mut parser = definitions::Parser::new(tokens);
    parser.parse()
}

pub fn eval_string(input: &str) -> Result<f64, definitions::CalcError> {
    let expr = parse_string(input).map_err(definitions::CalcError::Parse)?;
    executor::execute(expr).map_err(definitions::CalcError::Eval)
}
