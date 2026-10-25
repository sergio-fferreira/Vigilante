DROP TRIGGER IF EXISTS set_incident_updated_timestamp ON incidents;
DROP FUNCTION IF EXISTS update_incident_timestamp();

DROP TABLE IF EXISTS alerts_entities;
DROP TABLE IF EXISTS notes;
DROP TABLE IF EXISTS comments;
DROP TABLE IF EXISTS entities;
DROP TABLE IF EXISTS alerts;
DROP TABLE IF EXISTS incidents;
DROP TABLE IF EXISTS users;

DROP TYPE IF EXISTS entity_type;
DROP TYPE IF EXISTS status;
DROP TYPE IF EXISTS severity;
