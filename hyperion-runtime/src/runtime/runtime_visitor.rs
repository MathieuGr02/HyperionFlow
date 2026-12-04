use hyperion_lang::{
    algebra::{Aggregate, Filter, Print, Project, Scan, Window},
    ast::LogicalExpression,
    expression::{AliasExpression, Expression, Identifier, NullExpOp},
    visitor::AlgebraMutVisitor,
};

use crate::runtime::engine::EngineError;

/// The Runtime visitor.
///
/// Strictly used for the implementation of the [`AlgebraMutVisitor`] to alter the logical plan for the runtime
pub struct RuntimeVisitor {
    // Default time column used during windowing operations
    pub default_time_column: Identifier,
}

impl RuntimeVisitor {
    pub fn new(time_column: impl Into<String>) -> Self {
        Self {
            default_time_column: Identifier::new(time_column),
        }
    }
}

impl AlgebraMutVisitor for RuntimeVisitor {
    type Output = ();
    type Error = EngineError;

    fn visit_scan_mut(&mut self, _scan: &mut Scan) -> Result<Self::Output, Self::Error> {
        Ok(())
    }

    fn visit_print_mut(&mut self, _print: &mut Print) -> Result<Self::Output, Self::Error> {
        Ok(())
    }

    fn visit_project_mut(&mut self, project: &mut Project) -> Result<Self::Output, Self::Error> {
        // Inject the `_processing_time` field into the projection plan
        let logical = AliasExpression {
            expression: LogicalExpression::from(Expression::Nullary {
                op: NullExpOp::CurrentTimestamp,
            }),
            alias: Some(Identifier::from("_processing_time")),
        };
        project.expressions.push(logical);
        Ok(())
    }

    fn visit_filter_mut(&mut self, _filter: &mut Filter) -> Result<Self::Output, Self::Error> {
        Ok(())
    }

    fn visit_window_mut(&mut self, window: &mut Window) -> Result<Self::Output, Self::Error> {
        // Set the default time column
        match window {
            Window::CountWindow { column, size: _ } => {
                if column.is_none() {
                    column.replace(self.default_time_column.clone());
                }
            }
            Window::TumbleWindow {
                column,
                size: _,
                unit: _,
            } => {
                if column.is_none() {
                    column.replace(self.default_time_column.clone());
                }
            }
        }
        Ok(())
    }

    fn visit_aggregate_mut(&mut self, aggregate: &Aggregate) -> Result<Self::Output, Self::Error> {
        Ok(())
    }
}
