use std::collections::HashMap;

use anyhow::bail;
use serde_json::Value;

use crate::grafana::models::Field;

pub struct ValueTable {
    data: Vec<Vec<Value>>,
    field_column: HashMap<String, usize>,
}

impl ValueTable {
    pub fn new(schema: Vec<Field>, data: Vec<Vec<Value>>) -> Result<Self, anyhow::Error> {
        if schema.is_empty() || schema.len() != data.len() {
            bail!("Schema/data is empty or does not have the same size")
        }

        let mut field_column = HashMap::new();

        for (i, field) in schema.into_iter().enumerate() {
            field_column.insert(field.name, i);
        }

        Ok(Self { data, field_column })
    }

    pub fn get_value(&self, row_id: usize, field_name: &str) -> Result<&Value, anyhow::Error> {
        let column_id = *self
            .field_column
            .get(field_name)
            .ok_or_else(|| anyhow::anyhow!("value was not found"))?;

        Ok(&self.data[column_id][row_id])
    }

    pub fn num_rows(&self) -> usize {
        self.data[0].len()
    }
}
