// @generated automatically by Diesel CLI.

pub mod sql_types {
    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "entity_type"))]
    pub struct EntityType;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "severity"))]
    pub struct Severity;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "status"))]
    pub struct Status;
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::Severity;

    alerts (id) {
        id -> Int4,
        incident_id -> Int4,
        timestamp -> Timestamptz,
        title -> Text,
        severity -> Severity,
    }
}

diesel::table! {
    alerts_entities (alert_id, entity_id) {
        alert_id -> Int4,
        entity_id -> Int4,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::EntityType;

    entities (id) {
        id -> Int4,
        name -> Text,
        #[sql_name = "type"]
        type_ -> EntityType,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::Severity;
    use super::sql_types::Status;

    incidents (id) {
        id -> Int4,
        created -> Timestamptz,
        updated -> Timestamptz,
        title -> Text,
        severity -> Severity,
        status -> Status,
        notes -> Nullable<Text>,
    }
}

diesel::table! {
    incidents_entities (incident_id, entity_id) {
        incident_id -> Int4,
        entity_id -> Int4,
    }
}

diesel::joinable!(alerts -> incidents (incident_id));
diesel::joinable!(alerts_entities -> alerts (alert_id));
diesel::joinable!(alerts_entities -> entities (entity_id));
diesel::joinable!(incidents_entities -> entities (entity_id));
diesel::joinable!(incidents_entities -> incidents (incident_id));

diesel::allow_tables_to_appear_in_same_query!(
    alerts,
    alerts_entities,
    entities,
    incidents,
    incidents_entities,
);
