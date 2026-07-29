use super::definitions;

pub fn execute(expr: definitions::Expression) -> Result<f64, definitions::EvalError> {
    eval_expr(&expr)
}

fn eval_expr(expr: &definitions::Expression) -> Result<f64, definitions::EvalError> {
    match expr {
        definitions::Expression::Number(n) => Ok(*n),
        definitions::Expression::Unary { op, child } => {
            let value = eval_expr(child)?;
            eval_unary(*op, value)
        }
        definitions::Expression::Binary { op, left, right } => {
            let l = eval_expr(left)?;
            let r = eval_expr(right)?;
            eval_binary(*op, l, r)
        }
    }
}

fn eval_unary(op: definitions::UnaryOp, child: f64) -> Result<f64, definitions::EvalError> {
    match op {
        definitions::UnaryOp::Negate => Ok(-child),
        definitions::UnaryOp::Identity => Ok(child),
    }
}

fn eval_binary(
    op: definitions::BinaryOp,
    left: f64,
    right: f64,
) -> Result<f64, definitions::EvalError> {
    match op {
        definitions::BinaryOp::Add => Ok(left + right),
        definitions::BinaryOp::Subtract => Ok(left - right),
        definitions::BinaryOp::Multiply => Ok(left * right),
        definitions::BinaryOp::Divide => {
            if right == 0.0 {
                Err(definitions::EvalError::DivisionByZero)
            } else {
                Ok(left / right)
            }
        }
        definitions::BinaryOp::Power => Ok(left.powf(right)),
    }
}
