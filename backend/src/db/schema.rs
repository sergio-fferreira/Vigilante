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
    comments (id) {
        id -> Int4,
        created -> Timestamptz,
        body -> Text,
        incident_id -> Int4,
        user_id -> Nullable<Int4>,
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
        owner_id -> Nullable<Int4>,
    }
}

diesel::table! {
    notes (id) {
        id -> Int4,
        body -> Text,
        incident_id -> Int4,
        user_id -> Int4,
    }
}

diesel::table! {
    users (id) {
        id -> Int4,
        login -> Text,
    }
}

diesel::joinable!(alerts -> incidents (incident_id));
diesel::joinable!(alerts_entities -> alerts (alert_id));
diesel::joinable!(alerts_entities -> entities (entity_id));
diesel::joinable!(comments -> incidents (incident_id));
diesel::joinable!(comments -> users (user_id));
diesel::joinable!(incidents -> users (owner_id));
diesel::joinable!(notes -> incidents (incident_id));
diesel::joinable!(notes -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(
    alerts,
    alerts_entities,
    comments,
    entities,
    incidents,
    notes,
    users,
);
