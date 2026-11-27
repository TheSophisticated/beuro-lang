use crate::token::Token;

//Expression Types
#[derive(PartialEq)]
pub enum ExpressionType {
    IntLit(Token),
    Identifier(Token),
}

//Statement Types
#[derive(PartialEq)]
pub enum StatementType {
    NodeStatmentExit(NodeExit),
    NodeStatementDeclare(NodeDeclare),
}

#[derive(PartialEq)]
pub struct NodeExpr {
    pub expr_type: ExpressionType,
}

pub struct NodeProgram {
    pub statements: Vec<NodeStatement>,
}

pub struct NodeStatement {
    pub statement_type: StatementType,
}

#[derive(PartialEq)]
pub struct NodeExit {
    pub expr: NodeExpr,
}

#[derive(PartialEq)]
pub struct NodeDeclare {
    pub identifier: Token,
    pub expression: NodeExpr,
}
