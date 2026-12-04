#[derive(Debug)]
pub enum Print {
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
