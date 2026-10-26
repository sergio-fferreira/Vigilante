use diesel::prelude::*;
use serde::Serialize;

use crate::db::models::common::*;

#[derive(Queryable, Selectable, Identifiable, Serialize)]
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
    pub owner_id: Option<i32>,
}

#[derive(Queryable, Serialize)]
pub struct IncidentSummaryDTO {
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
    pub owner: Option<String>,
    pub alert_count: i64,
    pub entity_count: i64,
}

#[derive(Queryable, Serialize)]
#[diesel(table_name = crate::db::schema::incidents)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct IncidentDTO {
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
    pub owner: Option<String>,
}

#[derive(Insertable)]
#[diesel(table_name = crate::db::schema::incidents)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NewIncident<'a> {
    pub title: &'a str,
    pub severity: Severity,
}
