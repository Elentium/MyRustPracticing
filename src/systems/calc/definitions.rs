#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Noop,
    Number(f64),
    Plus,
    Minus,
    Mul,
    Div,
    Lparen,
    Rparen,
    Error,
    Pow,
}

pub type Tokens = Vec<Token>;

#[derive(Clone, Copy, Debug)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
}

#[derive(Clone, Copy, Debug)]
pub enum UnaryOp {
    Negate,
    Identity,
}

#[derive(Debug)]
pub enum Expression {
    Number(f64),

    Unary {
        op: UnaryOp,
        child: Box<Expression>,
    },

    Binary {
        op: BinaryOp,
        left: Box<Expression>,
        right: Box<Expression>,
    },
}

pub struct Parser {
    pub tokens: Tokens,
    pub pos: usize,
}

#[derive(Debug)]
pub enum ParseError {
    UnexpectedToken(Token),

    UnexpectedEOF,

    UnmatchedParentheses,

    InvalidToken,
}

#[derive(Debug)]
pub enum EvalError {
    DivisionByZero,
}

#[derive(Debug)]
pub enum CalcError {
    Parse(ParseError),
    Eval(EvalError),
}
