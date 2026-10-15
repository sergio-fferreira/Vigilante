use enum_convert::EnumFrom;
use serde::{Deserialize, Serialize};

use crate::config::vigilante::Severity as SeverityConfig;

#[derive(Debug, diesel_derive_enum::DbEnum, Serialize, EnumFrom)]
#[db_enum(existing_type_path = "crate::db::schema::sql_types::Severity")]
#[db_enum(value_style = "PascalCase")]
#[enum_from(SeverityConfig)]
pub enum Severity {
    #[enum_from]
    Informational,
    #[enum_from]
    Low,
    #[enum_from]
    Medium,
    #[enum_from]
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
