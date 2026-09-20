use diesel::prelude::*;

#[derive(Debug, diesel_derive_enum::DbEnum)]
#[db_enum(existing_type_path = "crate::db::schema::sql_types::Severity")]
pub enum Severity {
    Informational,
    Low,
    Medium,
    High,
}

#[derive(Debug, diesel_derive_enum::DbEnum)]
#[db_enum(existing_type_path = "crate::db::schema::sql_types::Status")]
pub enum Status {
    New,
    Investigating,
    ClosedFalsePositive,
    ClosedTruePositive,
}

#[derive(Queryable, Selectable)]
#[diesel(table_name = crate::db::schema::incidents)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Incident {
    pub id: i32,
    #[diesel(
        serialize_as = jiff_diesel::Timestamp,
        deserialize_as = jiff_diesel::Timestamp
    )]
    pub created: jiff::Timestamp,
    #[diesel(
        serialize_as = jiff_diesel::Timestamp,
        deserialize_as = jiff_diesel::Timestamp
    )]
    pub updated: jiff::Timestamp,
    pub title: String,
    pub severity: Severity,
    pub status: Status,
    pub notes: Option<String>,
}

#[derive(Insertable)]
#[diesel(table_name = crate::db::schema::incidents)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NewIncident {
    pub title: String,
    pub severity: Severity,
    pub status: Status,
    pub notes: Option<String>,
}
