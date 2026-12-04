#[derive(Debug)]
pub enum Scan {
    SQLScan(SQLScan),
    MQLScan(MQLScan),
    CypherScan(CypherScan),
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
