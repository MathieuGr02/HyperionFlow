/*pub enum Algebra {
    // Common algebra
    Scan,
    Project,
    Filter,
    Join,

    // Relational algebra
    Union,
    Different,
    Intersection,

    // Document algebra
    Unwind,

    // Graph algebra
    Path,
}
*/

use hyperion_value::Integer;
use pest::iterators::Pair;

use crate::{
    arena_tree::Ref,
    ast::{ASTError, LogicalExpression},
    expression::Target,
    parser::Rule,
};

#[derive(Debug)]
pub enum UnaryAlgebra {
    Filter(Filter),
    Project(Project),
    Window(Window),
}

#[derive(Debug)]
pub enum Window {
    /// `column`: Target time column to define select events
    /// Not set by the lang, responsiblity of the caller to set
    ///
    /// `size`: Number of events per window
    CountWindow {
        column: Option<Target>,
        size: Integer,
    },
    /// `column`: Target time column
    ///
    /// `size`: Time interval size of window
    TumbleWindow {
        column: Option<Target>,
        size: Integer,
    },
}

#[derive(Debug)]
pub struct Filter {
    pub expression: LogicalExpression,
}

#[derive(Debug)]
pub struct Project {
    pub expression: Vec<AliasExpression>,
}

#[derive(Debug)]
pub struct AliasExpression {
    pub expression: LogicalExpression,
    pub alias: Option<Target>,
}

impl AliasExpression {
    pub fn parse_pair(pair: Pair<'_, Rule>) -> Result<AliasExpression, ASTError> {
        let alias = match pair.as_rule() {
            Rule::TARGET => {
                let expr_ast = LogicalExpression::parse_pair(pair)?;
                AliasExpression {
                    expression: expr_ast,
                    alias: None,
                }
            }
            Rule::alias => {
                let mut rename_inner = pair.into_inner();
                let project_expr = rename_inner.next().unwrap();
                let target = rename_inner.next().unwrap();

                let project_expr = LogicalExpression::parse_pair(project_expr)?;
                let target = target.as_str();

                AliasExpression {
                    expression: project_expr,
                    alias: Some(Target {
                        inner: target.to_string(),
                    }),
                }
            }
            _ => return Err(ASTError::UnexpectedRule(pair.as_rule())),
        };

        Ok(alias)
    }
}

#[derive(Debug)]
pub enum BinaryAlgebra {
    Join(Join),
}

#[derive(Debug)]
pub struct Join {}

#[derive(Debug)]
pub enum StoreScan {
    SQLScan(SQLScan),
    MQLScan(MQLScan),
    CypherScan(CypherScan),
}

#[derive(Debug)]
pub enum StorePrint {
    SQLPrint(SQLPrint),
    MQLPrint(MQLPrint),
    CypherPrint(CypherPrint),
}

#[derive(Debug)]
pub struct SQLPrint {
    pub table: String,
}

#[derive(Debug)]
pub struct MQLPrint {
    pub collection: String,
}

#[derive(Debug)]
pub struct CypherPrint {
    pub graph: String,
}

#[derive(Debug)]
pub struct SQLScan {
    pub table: String,
}

#[derive(Debug)]
pub struct MQLScan {
    pub collection: String,
}

#[derive(Debug)]
pub struct CypherScan {}

#[derive(Debug)]
pub enum Algebra {
    /// Root node algebra.
    /// Represents the "printing" of data to a specific store
    Print {
        print: StorePrint,
        input: Ref,
    },
    /// Leaf node algebra.
    /// Represents the "scanning" of a specific store, i.e. the location of the data
    Scan(StoreScan),
    // Inner node unary algebra
    // Represents the algebra:
    // A
    // |
    // B
    Unary {
        alg: UnaryAlgebra,
        input: Ref,
    },
    // Inner node binary algebra
    // Represents the algebra:
    //  A
    // / \
    // B  C
    Binary {
        alg: BinaryAlgebra,
        left: Ref,
        right: Ref,
    },
    Aggregate {
        agg: Aggregate,
        input: Ref,
    },
}

#[derive(Debug)]
pub struct Aggregate {
    pub expr: AliasExpression,
    pub by: Vec<Target>,
}
