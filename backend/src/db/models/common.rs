use enum_convert::EnumFrom;
use serde::{Deserialize, Serialize};
use strum::EnumString;

use crate::config::vigilante::Severity as SeverityConfig;

#[derive(
    Debug, diesel_derive_enum::DbEnum, EnumString, Serialize, EnumFrom, Hash, Eq, PartialEq,
)]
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

#[derive(
    Debug, diesel_derive_enum::DbEnum, EnumString, Serialize, Deserialize, Hash, Eq, PartialEq,
)]
#[db_enum(existing_type_path = "crate::db::schema::sql_types::Status")]
#[db_enum(value_style = "PascalCase")]
pub enum Status {
    New,
    Investigating,
    ClosedFalsePositive,
    ClosedTruePositive,
}

diesel::allow_columns_to_appear_in_same_group_by_clause!(
    crate::db::schema::incidents::id,
    crate::db::schema::incidents::created,
    crate::db::schema::incidents::updated,
    crate::db::schema::incidents::title,
    crate::db::schema::incidents::severity,
    crate::db::schema::incidents::status,
    crate::db::schema::users::login,
);
