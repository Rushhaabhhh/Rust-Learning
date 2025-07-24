//! Capstone 5: Arithmetic Expression Compiler & Stack Bytecode Virtual Machine.
//!
//! Pipeline:
//! `Source (&str)` -> `Lexer (Tokens)` -> `Pratt Parser (AST)` -> `Compiler (Vec<Op>)` -> `Stack VM (f64)`

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Number(f64),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
}

#[derive(Debug, PartialEq)]
pub enum VmError {
    UnexpectedChar(char),
    InvalidNumber(String),
    UnexpectedToken(String),
    UnexpectedEof,
    DivisionByZero,
    StackUnderflow,
    TrailingStackValues,
}

/// Stage 1: Lexer turning source text into a stream of `Token`s.
pub fn tokenize(src: &str) -> Result<Vec<Token>, VmError> {
    let mut tokens = Vec::new();
    let mut chars = src.chars().peekable();

    while let Some(&ch) = chars.peek() {
        match ch {
            c if c.is_whitespace() => {
                chars.next();
            }
            '+' => {
                chars.next();
                tokens.push(Token::Plus);
            }
            '-' => {
                chars.next();
                tokens.push(Token::Minus);
            }
            '*' => {
                chars.next();
                tokens.push(Token::Star);
            }
            '/' => {
                chars.next();
                tokens.push(Token::Slash);
            }
            '(' => {
                chars.next();
                tokens.push(Token::LParen);
            }
            ')' => {
                chars.next();
                tokens.push(Token::RParen);
            }
            '0'..='9' | '.' => {
                let mut num = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_ascii_digit() || c == '.' {
                        num.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let val: f64 = num.parse().map_err(|_| VmError::InvalidNumber(num))?;
                tokens.push(Token::Number(val));
            }
            other => return Err(VmError::UnexpectedChar(other)),
        }
    }
    Ok(tokens)
}

#[derive(Debug, PartialEq)]
pub enum Expr {
    Number(f64),
    Neg(Box<Expr>),
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

/// Stage 2: Pratt Precedence Parser (`*`/`/` bind tighter than `+`/`-`, unary `-` binds tightest).
struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        let tok = self.tokens.get(self.pos)?.clone();
        self.pos += 1;
        Some(tok)
    }

    fn parse_expr(&mut self, min_bp: u8) -> Result<Expr, VmError> {
        let mut lhs = match self.next() {
            Some(Token::Number(n)) => Expr::Number(n),
            Some(Token::Minus) => {
                let rhs = self.parse_expr(5)?;
                Expr::Neg(Box::new(rhs))
            }
            Some(Token::LParen) => {
                let inner = self.parse_expr(0)?;
                match self.next() {
                    Some(Token::RParen) => inner,
                    Some(other) => return Err(VmError::UnexpectedToken(format!("{other:?}"))),
                    None => return Err(VmError::UnexpectedEof),
                }
            }
            Some(other) => return Err(VmError::UnexpectedToken(format!("{other:?}"))),
            None => return Err(VmError::UnexpectedEof),
        };

        while let Some(tok) = self.peek() {
            let Some((l_bp, r_bp, bin_op)) = infix_binding_power(tok) else {
                break;
            };
            if l_bp < min_bp {
                break;
            }
            self.next();
            let rhs = self.parse_expr(r_bp)?;
            lhs = Expr::Binary {
                op: bin_op,
                left: Box::new(lhs),
                right: Box::new(rhs),
            };
        }

        Ok(lhs)
    }
}

fn infix_binding_power(tok: &Token) -> Option<(u8, u8, BinOp)> {
    match tok {
        Token::Plus => Some((1, 2, BinOp::Add)),
        Token::Minus => Some((1, 2, BinOp::Sub)),
        Token::Star => Some((3, 4, BinOp::Mul)),
        Token::Slash => Some((3, 4, BinOp::Div)),
        _ => None,
    }
}

pub fn parse(src: &str) -> Result<Expr, VmError> {
    let tokens = tokenize(src)?;
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
    };
    let expr = parser.parse_expr(0)?;
    if let Some(extra) = parser.peek() {
        return Err(VmError::UnexpectedToken(format!("{extra:?}")));
    }
    Ok(expr)
}

/// Stage 3: Bytecode Instruction Set & Compiler.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Push(f64),
    Add,
    Sub,
    Mul,
    Div,
    Neg,
}

pub fn compile(expr: &Expr, out: &mut Vec<Op>) {
    match expr {
        Expr::Number(n) => out.push(Op::Push(*n)),
        Expr::Neg(inner) => {
            compile(inner, out);
            out.push(Op::Neg);
        }
        Expr::Binary { op, left, right } => {
            compile(left, out);
            compile(right, out);
            out.push(match op {
                BinOp::Add => Op::Add,
                BinOp::Sub => Op::Sub,
                BinOp::Mul => Op::Mul,
                BinOp::Div => Op::Div,
            });
        }
    }
}

/// Stage 4: Stack Virtual Machine executing compiled bytecode instructions.
pub fn execute(code: &[Op]) -> Result<f64, VmError> {
    let mut stack: Vec<f64> = Vec::new();
    for &op in code {
        match op {
            Op::Push(n) => stack.push(n),
            Op::Neg => {
                let v = stack.pop().ok_or(VmError::StackUnderflow)?;
                stack.push(-v);
            }
            Op::Add | Op::Sub | Op::Mul | Op::Div => {
                let rhs = stack.pop().ok_or(VmError::StackUnderflow)?;
                let lhs = stack.pop().ok_or(VmError::StackUnderflow)?;
                let res = match op {
                    Op::Add => lhs + rhs,
                    Op::Sub => lhs - rhs,
                    Op::Mul => lhs * rhs,
                    Op::Div => {
                        if rhs == 0.0 {
                            return Err(VmError::DivisionByZero);
                        }
                        lhs / rhs
                    }
                    _ => unreachable!(),
                };
                stack.push(res);
            }
        }
    }
    match stack.as_slice() {
        [] => Err(VmError::StackUnderflow),
        [value] => Ok(*value),
        _ => Err(VmError::TrailingStackValues),
    }
}

/// End-to-end helper: lex -> parse -> compile -> execute.
pub fn eval(src: &str) -> Result<f64, VmError> {
    let ast = parse(src)?;
    let mut bytecode = Vec::new();
    compile(&ast, &mut bytecode);
    execute(&bytecode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_precedence_parentheses_and_unary_negation() {
        assert_eq!(eval("2 + 3 * 4"), Ok(14.0));
        assert_eq!(eval("(2 + 3) * 4"), Ok(20.0));
        assert_eq!(eval("-(10 - 4) / 2 + 5"), Ok(2.0));
        assert_eq!(eval("10 - 3 - 2"), Ok(5.0)); // left-associative!
    }

    #[test]
    fn compiles_expected_rpn_bytecode_sequence() {
        let ast = parse("1 + 2 * 3").unwrap();
        let mut ops = Vec::new();
        compile(&ast, &mut ops);
        assert_eq!(
            ops,
            vec![
                Op::Push(1.0),
                Op::Push(2.0),
                Op::Push(3.0),
                Op::Mul,
                Op::Add
            ]
        );
    }

    #[test]
    fn bytecode_must_leave_exactly_one_result() {
        assert_eq!(
            execute(&[Op::Push(1.0), Op::Push(2.0)]),
            Err(VmError::TrailingStackValues)
        );
        assert_eq!(execute(&[Op::Add]), Err(VmError::StackUnderflow));
    }

    #[test]
    fn reports_syntax_and_runtime_errors_cleanly() {
        assert_eq!(eval("10 / 0"), Err(VmError::DivisionByZero));
        assert_eq!(eval("2 + @"), Err(VmError::UnexpectedChar('@')));
        assert_eq!(eval("(1 + 2"), Err(VmError::UnexpectedEof));
    }
}
