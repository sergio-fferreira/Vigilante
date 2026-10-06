use diesel::prelude::*;
use serde::Serialize;
use strum::EnumString;

#[derive(Queryable, Selectable, Serialize)]
#[diesel(table_name = crate::db::schema::entities)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Entity {
    pub id: i32,
    pub name: String,
    #[serde(rename = "type")]
    pub type_: EntityType,
}

#[derive(Insertable)]
#[diesel(table_name = crate::db::schema::entities)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NewEntity<'a> {
    pub name: &'a str,
    pub type_: EntityType,
}

#[derive(Debug, diesel_derive_enum::DbEnum, EnumString, Serialize)]
#[db_enum(existing_type_path = "crate::db::schema::sql_types::EntityType")]
#[db_enum(value_style = "PascalCase")]
pub enum EntityType {
    User,
    Email,
    #[db_enum(rename = "IP")]
    IP,
    Hostname,
    #[db_enum(rename = "URL")]
    URL,
    Hash,
}
