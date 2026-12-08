use hyperion_value::{Value, value::ValueType};
use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Default, Clone)]
pub struct Schema {
    columns: IndexMap<String, Field>,
}

impl Schema {
    pub fn deserialize_schema<'de, D>(deserializer: D) -> Result<Schema, D::Error>
    where
        D: Deserializer<'de>,
    {
        let columns: Vec<Field> = Vec::deserialize(deserializer)?;

        let mut schema = Schema::default();
        for column in columns {
            schema.add_field(column);
        }

        Ok(schema)
    }
}

impl Schema {
    pub fn add_field(&mut self, field: Field) {
        self.columns.insert(field.name.clone(), field);
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Field {
    name: String,
    data_type: ValueType,
    #[serde(default)]
    nullable: bool,
    #[serde(default)]
    default_value: Option<Value>,
}
