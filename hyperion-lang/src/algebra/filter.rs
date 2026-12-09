use crate::expression_ast::LogicalExpression;

#[derive(Debug)]
pub struct Filter {
    pub expression: LogicalExpression,
}
