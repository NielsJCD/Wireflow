![Description of the image](assets/banners/banner_wireflow.png)

# Wireflow

## Description

The goal of this project is to develop a development environment application for microcontrollers using nodes.

## Database

Copy `.env.exemple` to `.env`, then start PostgreSQL with `docker compose up -d`.
The editable initial schema is [app/api/database/database.sql](app/api/database/database.sql). PostgreSQL
runs it automatically only when it creates a new, empty `area_data` volume.

For an existing database, apply the schema file with:

```sh
docker compose exec -T postgres sh -c \
  'psql -v ON_ERROR_STOP=1 -U "$POSTGRES_USER" -d "$POSTGRES_DB"' \
  < app/api/database/database.sql
```

The schema uses `IF NOT EXISTS` for its tables and indexes. To evolve an existing
table, add an appropriate `ALTER TABLE` statement to `app/api/database/database.sql` and run
the command above again. PostgreSQL does not rerun the initialization file
automatically for an existing volume, and editing `CREATE TABLE` alone does not
alter a table that already exists.

## ...