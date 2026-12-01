use crate::nodes::FillType;
use crate::nodes::{ExpressionType, NodeExpr, NodeProgram, NodeStatement, StatementType};

use std::collections::HashMap;
use std::collections::HashSet;
use std::process;

struct Variable {
    stack_offset: isize,
}

pub struct CodeGenerator {
    program: NodeProgram,
    stack_size: isize,
    pub output: String,
    identifier_map: HashMap<String, Variable>,
    application_map: HashSet<String>,
}

impl CodeGenerator {
    pub fn new(program: NodeProgram) -> Self {
        Self {
            program,
            stack_size: 0,
            output: String::new(),
            identifier_map: HashMap::new(),
            application_map: HashSet::new(),
        }
    }

    fn generate_expr(&mut self, expr: &NodeExpr) {
        if let ExpressionType::IntLit(token) = &expr.expr_type {
            self.output.push_str(&format!(
                concat!("    mov rax, {}\n"),
                token.token_value.clone().unwrap()
            ));
            self.push(String::from("rax"));
        } else if let ExpressionType::Identifier(token) = &expr.expr_type {
            if !self
                .identifier_map
                .contains_key(&token.token_value.clone().unwrap())
            {
                println!(
                    "Undeclared Identifier!: {}",
                    &token.token_value.clone().unwrap()
                );
                process::exit(1);
            } else {
                let var = self.identifier_map.get(&token.token_value.clone().unwrap());
                let s = format!(
                    "QWORD [rsp + {}]",
                    (self.stack_size - var.unwrap().stack_offset) * 8
                );
                self.push(s);
            }
        }
    }

    fn generate_statement(&mut self, statement: &NodeStatement) {
        if let StatementType::NodeStatmentExit(exit_node) = &statement.statement_type {
            self.generate_expr(&exit_node.expr);

            self.output.push_str("    mov rax, 60\n");
            self.pop(String::from("rdi"));
            self.output.push_str("    syscall");
        }
        //Check for Declare Statement
        else if let StatementType::NodeStatementDeclare(declare_node) = &statement.statement_type
        {
            if !self
                .application_map
                .contains(&declare_node.app_identifier.token_value.clone().unwrap())
            {
                println!(
                    "Unfilled Form: {} when declaring variable!",
                    declare_node.app_identifier.token_value.clone().unwrap()
                );
                process::exit(1);
            }

            //Remove Form from map so they have to fill it again
            self.application_map
                .remove(&declare_node.app_identifier.token_value.clone().unwrap());

            //Check if Identifier already exists
            if self
                .identifier_map
                .contains_key(&declare_node.identifier.token_value.clone().unwrap())
            {
                println!(
                    "Identifier Alread Exists: {}",
                    declare_node.identifier.token_value.clone().unwrap()
                );
                process::exit(1);
            }

            self.generate_expr(&declare_node.expression);
            self.identifier_map.insert(
                declare_node.identifier.token_value.clone().unwrap(),
                Variable {
                    stack_offset: self.stack_size,
                },
            );
        } else if let StatementType::NodeStatementFill(fill_node) = &statement.statement_type {
            if let FillType::FillApplication(app_node) = &fill_node.fill_type {
                if self
                    .application_map
                    .contains(&app_node.identifier.token_value.clone().unwrap())
                {
                    println!(
                        "Application Already Exists: {}\n",
                        app_node.identifier.token_value.clone().unwrap(),
                    );
                    process::exit(1);
                }

                self.application_map
                    .insert(app_node.identifier.token_value.clone().unwrap());
            } else if let FillType::FillForm(form_node) = &fill_node.fill_type {
                if self
                    .application_map
                    .contains(&form_node.identifier.token_value.clone().unwrap())
                {
                    println!(
                        "Form Already Exists: {}\n",
                        form_node.identifier.token_value.clone().unwrap(),
                    );
                    process::exit(1);
                }

                self.application_map
                    .insert(form_node.identifier.token_value.clone().unwrap());
            }
        }
    }

    pub fn generate_asm(&mut self) {
        self.output.push_str("global _start\n_start:\n");
        let statements = std::mem::take(&mut self.program.statements);

        for statement in statements {
            self.generate_statement(&statement);
        }
    }

    fn push(&mut self, reg: String) {
        self.output
            .push_str(&format!(concat!("    push {}\n"), reg));
        self.stack_size += 1;
    }

    fn pop(&mut self, reg: String) {
        self.output.push_str(&format!(concat!("    pop {}\n"), reg));
        self.stack_size -= 1;
    }
}
