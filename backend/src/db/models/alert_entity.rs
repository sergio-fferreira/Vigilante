use diesel::prelude::*;

// #[derive(Queryable, Selectable)]
// #[diesel(table_name = crate::db::schema::alerts_entities)]
// #[diesel(check_for_backend(diesel::pg::Pg))]
// pub struct AlertEntity {
//     pub alert_id: i32,
//     pub entity_id: i32,
// }

#[derive(Insertable)]
#[diesel(table_name = crate::db::schema::alerts_entities)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NewAlertEntity {
    pub alert_id: i32,
    pub entity_id: i32,
}
