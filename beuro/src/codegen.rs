use crate::nodes::{ExpressionType, NodeExpr, NodeProgram, NodeStatement, StatementType};

pub struct CodeGenerator {
    program: NodeProgram,
    pub output: String,
}

impl CodeGenerator {
    pub fn new(program: NodeProgram) -> Self {
        Self {
            program,
            output: String::new(),
        }
    }

    fn generate_expr(&mut self, expr: &NodeExpr) {
        if let ExpressionType::IntLit(token) = &expr.expr_type {
            self.output.push_str(&format!(
                concat!("    mov rax, {}\n", "    push rax\n",),
                token.token_value.clone().unwrap()
            ));
        }
    }

    fn generate_statement(&mut self, statement: &NodeStatement) {
        if let StatementType::NodeStatmentExit(exit_node) = &statement.statement_type {
            self.generate_expr(&exit_node.expr);

            self.output
                .push_str(concat!("    mov rax, 60\n", "    pop rdi\n", "    syscall"));
        }
    }

    pub fn generate_asm(&mut self) {
        self.output.push_str("global _start\n_start:\n");
        let statements = std::mem::take(&mut self.program.statements);

        for statement in statements {
            self.generate_statement(&statement);
            // self.output.push_str(&asm);
        }
    }
}
