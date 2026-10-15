use std::collections::HashMap;

use anyhow::{Context, bail};
use serde_json::Value;

use crate::grafana::models::Field;

#[derive(Debug)]
pub struct ValueTable {
    pub rows: Vec<HashMap<String, Value>>,
}

impl ValueTable {
    pub fn new(schema: Vec<Field>, data: Vec<Vec<Value>>) -> Result<Self, anyhow::Error> {
        let labels_idx = schema
            .iter()
            .position(|f| f.name == "labels")
            .context("Field 'labels' not found in schema")?;

        let labels_column = data
            .into_iter()
            .nth(labels_idx)
            .context("Data column for 'labels' not found")?;

        let mut rows = Vec::with_capacity(labels_column.len());

        for val in labels_column {
            let map = match val {
                Value::Object(m) => m,
                _ => bail!("Expected JSON object in labels"),
            };
            rows.push(map.into_iter().collect());
        }

        Ok(Self { rows })
    }
}
