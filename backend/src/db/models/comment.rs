use diesel::prelude::*;
use serde::Serialize;

#[derive(Queryable, Selectable, Identifiable)]
#[diesel(table_name = crate::db::schema::comments)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Comment {
    pub id: i32,
    #[diesel(
        serialize_as = jiff_diesel::Timestamp,
        deserialize_as = jiff_diesel::Timestamp
    )]
    pub created: jiff::Timestamp,
    pub body: String,
    pub incident_id: i32,
    pub user_id: Option<i32>,
}

#[derive(Queryable, Serialize)]
pub struct CommentDTO {
    #[diesel(
        serialize_as = jiff_diesel::Timestamp,
        deserialize_as = jiff_diesel::Timestamp
    )]
    pub created: jiff::Timestamp,
    pub body: String,
    pub user: Option<String>,
}

#[derive(Insertable)]
#[diesel(table_name = crate::db::schema::comments)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NewComment<'a> {
    pub body: &'a str,
    pub incident_id: i32,
    pub user_id: Option<i32>,
}
