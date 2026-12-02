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

use crate::{arena_tree::Ref, ast::LogicalExpression, expression::Target};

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
        column: Option<String>,
        size: Integer,
    },
    /// `column`: Target time column
    ///
    /// `size`: Time interval size of window
    TumbleWindow {
        column: Option<String>,
        size: Integer,
    },
}

#[derive(Debug)]
pub struct Filter {
    pub expression: LogicalExpression,
}

#[derive(Debug)]
pub struct Project {
    pub expression: Vec<ProjectExpression>,
}

#[derive(Debug)]
pub struct ProjectExpression {
    pub expression: LogicalExpression,
    pub alias: Option<Target>,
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
    pub expr: LogicalExpression,
    pub by: Vec<Target>,
}
