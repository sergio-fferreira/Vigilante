use diesel::prelude::*;

use crate::db::models::common::Severity;

#[derive(Queryable, Selectable)]
#[diesel(table_name = crate::db::schema::alerts)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Alert {
    pub id: i32,
    pub incident_id: i32,
    #[diesel(
        serialize_as = jiff_diesel::Timestamp,
        deserialize_as = jiff_diesel::Timestamp
    )]
    pub timestamp: jiff::Timestamp,
    pub title: String,
    pub severity: Severity,
}

#[derive(Insertable)]
#[diesel(table_name = crate::db::schema::alerts)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NewAlert<'a> {
    pub incident_id: i32,
    #[diesel(
        serialize_as = jiff_diesel::Timestamp,
        deserialize_as = jiff_diesel::Timestamp
    )]
    pub timestamp: jiff::Timestamp,
    pub title: &'a str,
    pub severity: Severity,
}
