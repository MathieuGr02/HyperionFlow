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
    // Default time column used during windowing operations.
    // Default is the ingestion time set at the source of the pipeline
    pub default_time_column: &'static str,
    // Default current timestamp column name.
    pub current_timestamp_column: &'static str,
}

impl Default for RuntimeVisitor {
    fn default() -> Self {
        Self {
            default_time_column: "_ingestion_time",
            current_timestamp_column: "_processing_time",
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
            alias: Some(Identifier::from(self.current_timestamp_column)),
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
                    column.replace(Identifier::from(self.default_time_column));
                }
            }
            Window::TumbleWindow {
                column,
                size: _,
                unit: _,
            } => {
                if column.is_none() {
                    column.replace(Identifier::from(self.default_time_column));
                }
            }
        }
        Ok(())
    }

    fn visit_aggregate_mut(&mut self, _aggregate: &Aggregate) -> Result<Self::Output, Self::Error> {
        Ok(())
    }
}
