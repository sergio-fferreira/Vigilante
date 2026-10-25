use diesel::prelude::*;

#[derive(Queryable, Selectable, Identifiable)]
#[diesel(table_name = crate::db::schema::notes)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Note {
    pub id: i32,
    pub body: String,
    pub incident_id: i32,
    pub user_id: i32,
}

#[derive(Insertable)]
#[diesel(table_name = crate::db::schema::notes)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NewNote<'a> {
    pub body: &'a str,
    pub incident_id: i32,
    pub user_id: Option<i32>,
}
