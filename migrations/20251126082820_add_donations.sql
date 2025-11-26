CREATE TABLE IF NOT EXISTS donations (
   id text not null primary key,
   from_person jsonb not null,
   amount integer not null
);