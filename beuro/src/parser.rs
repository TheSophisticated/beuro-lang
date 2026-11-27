use crate::nodes::{ExpressionType, NodeDeclare, NodeProgram, NodeStatement, StatementType};
use crate::nodes::{NodeExit, NodeExpr};
use crate::token::{Token, TokenType};

use std::process;

pub struct Parser {
    tokens: Vec<Token>,
    idx: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, idx: 0 }
    }

    fn parse_expression(&mut self) -> Option<NodeExpr> {
        if self.look_ahead(0).is_some() {
            if self.look_ahead(0).unwrap().token_type == TokenType::IntLit {
                Some(NodeExpr {
                    expr_type: ExpressionType::IntLit(self.consume_token()),
                })
            } else if self.look_ahead(0).unwrap().token_type == TokenType::Identifier {
                Some(NodeExpr {
                    expr_type: ExpressionType::Identifier(self.consume_token()),
                })
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn parse_statement(&mut self) -> Option<NodeStatement> {
        let mut statement_node: Option<NodeStatement> = None;

        //Parse Return Statement
        if self.look_ahead(0).is_some()
            && self.look_ahead(0).unwrap().token_type == TokenType::Return
            && self.look_ahead(1).is_some()
            && self.look_ahead(1).unwrap().token_type == TokenType::OpenParenthesis
        {
            //Parse Expression inside conclude
            let node_exit: Option<NodeExit> = self.parse_exit();
            if node_exit.is_some() {
                statement_node = Some(NodeStatement {
                    statement_type: StatementType::NodeStatmentExit(node_exit.unwrap()),
                })
            } else {
                println!("Invalid Conclude!");
                process::exit(1);
            }
        }
        //Parse Variable Declare Statement
        else if self.look_ahead(0).is_some()
            && self.look_ahead(0).unwrap().token_type == TokenType::Declare
            && self.look_ahead(1).is_some()
            && self.look_ahead(1).unwrap().token_type == TokenType::Identifier
            && self.look_ahead(2).is_some()
            && self.look_ahead(2).unwrap().token_type == TokenType::Equal
        {
            self.consume_token();
            let identifier_token: Token = self.consume_token();
            self.consume_token();

            let node_expression: Option<NodeExpr> = self.parse_expression();
            if node_expression.is_some() {
                let node_declare = NodeDeclare {
                    identifier: identifier_token,
                    expression: node_expression.unwrap(),
                };

                statement_node = Some(NodeStatement {
                    statement_type: StatementType::NodeStatementDeclare(node_declare),
                })
            } else {
                println!("Invalid Expression");
                process::exit(1);
            }

            if self.look_ahead(0).is_some()
                && self.look_ahead(0).unwrap().token_type == TokenType::Semi
            {
                self.consume_token();
            } else {
                println!("Expected ';'");
                process::exit(1);
            }
        }

        statement_node
    }

    pub fn parse_exit(&mut self) -> Option<NodeExit> {
        let mut exit_node: Option<NodeExit> = None;

        if self.look_ahead(0).is_some() {
            if self.look_ahead(0).unwrap().token_type == TokenType::Return
                && self.look_ahead(1).is_some()
                && self.look_ahead(1).unwrap().token_type == TokenType::OpenParenthesis
            {
                self.consume_token();
                self.consume_token();

                //Parse Expression inside conclude
                let node_expr: Option<NodeExpr> = self.parse_expression();
                if node_expr.is_some() {
                    exit_node = Some(NodeExit {
                        expr: node_expr.unwrap(),
                    })
                } else {
                    println!("Invalid Expression!");
                    process::exit(1);
                }

                //Parse Closing Parenthesis
                if self.look_ahead(0).is_some()
                    && self.look_ahead(0).unwrap().token_type == TokenType::CloseParenthesis
                {
                    self.consume_token();
                } else {
                    println!("Expected ')'");
                    process::exit(1);
                }

                //Parse Semi
                if !self.look_ahead(0).is_some()
                    || self.look_ahead(0).unwrap().token_type != TokenType::Semi
                {
                    println!("Statement Ending without Semicolon");
                    process::exit(1);
                } else if self.look_ahead(0).unwrap().token_type == TokenType::Semi {
                    self.consume_token();
                }
            } else if self.look_ahead(0).unwrap().token_type != TokenType::Return {
                println!("Conclude Not Found!");
                process::exit(1);
            } else if self.look_ahead(1).is_none()
                || (self.look_ahead(1).is_some()
                    && self.look_ahead(1).unwrap().token_type != TokenType::OpenParenthesis)
            {
                println!("Expected '('");
                process::exit(1);
            }
        }

        exit_node
    }

    pub fn parse_program(&mut self) -> Option<NodeProgram> {
        let mut node_program: NodeProgram = NodeProgram {
            statements: Vec::new(),
        };

        while self.look_ahead(0).is_some() {
            let statement: Option<NodeStatement> = self.parse_statement();
            if statement.is_some() {
                node_program.statements.push(statement.unwrap());
            } else {
                println!("Invalid Statement!");
                process::exit(1);
            }
        }

        Some(node_program)
    }

    fn consume_token(&mut self) -> Token {
        let result = self.tokens[self.idx].clone();
        self.idx += 1;

        result
    }

    fn look_ahead(&mut self, ahead: usize) -> Option<Token> {
        if self.idx + ahead >= self.tokens.len() {
            None
        } else {
            Some(self.tokens[self.idx + ahead].clone())
        }
    }
}
