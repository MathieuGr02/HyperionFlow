use std::fmt::Display;

#[derive(Debug, Clone)]
pub enum BinExpOp {
    // Boolean expressions
    Eq,
    Geq,
    Leq,
    Between,
}

impl Display for BinExpOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            BinExpOp::Eq => "EQ",
            BinExpOp::Geq => "GEQ",
            BinExpOp::Leq => "LEQ",
            BinExpOp::Between => "BETWEEN",
        };

        write!(f, "{s}")
    }
}
