use crate::value_types::SQLValueType;

impl std::fmt::Display for SQLValueType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            SQLValueType::Null => "NULL",
            SQLValueType::Bool => "BOOL",
            SQLValueType::Text => "TEXT",
            SQLValueType::Integer => "INTEGER",
            SQLValueType::Float => "FLOAT",
            SQLValueType::Bytes => "BYTEA",
            SQLValueType::Timestamp => "BIGINT",
        };

        write!(f, "{}", s)
    }
}
