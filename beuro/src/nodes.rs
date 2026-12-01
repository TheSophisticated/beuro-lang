use crate::token::Token;

//Expression Types
#[derive(PartialEq)]
pub enum ExpressionType {
    IntLit(Token),
    Identifier(Token),
}

#[derive(PartialEq)]
pub enum FillType {
    FillApplication(NodeApplication),
    FillForm(NodeForm),
}

//Statement Types
#[derive(PartialEq)]
pub enum StatementType {
    NodeStatmentExit(NodeExit),
    NodeStatementDeclare(NodeDeclare),
    NodeStatementFill(NodeFill),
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
    pub app_identifier: Token,
    pub expression: NodeExpr,
}

#[derive(PartialEq)]
pub struct NodeFill {
    pub fill_type: FillType,
}

#[derive(PartialEq, Clone)]
pub struct NodeApplication {
    pub identifier: Token,
}

#[derive(PartialEq)]
pub struct NodeForm {
    pub identifier: Token,
}
