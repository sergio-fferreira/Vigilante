use serde::{Deserialize, Serialize};

#[derive(Debug, diesel_derive_enum::DbEnum, Serialize)]
#[db_enum(existing_type_path = "crate::db::schema::sql_types::Severity")]
#[db_enum(value_style = "PascalCase")]
pub enum Severity {
    Informational,
    Low,
    Medium,
    High,
}

#[derive(Debug, diesel_derive_enum::DbEnum, Serialize, Deserialize)]
#[db_enum(existing_type_path = "crate::db::schema::sql_types::Status")]
#[db_enum(value_style = "PascalCase")]
pub enum Status {
    New,
    Investigating,
    ClosedFalsePositive,
    ClosedTruePositive,
}
