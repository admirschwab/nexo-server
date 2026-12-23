use rusqlite::Connection;

pub fn init_database() -> Result<Connection, rusqlite::Error> {
    setup_database(Connection::open("nexo.db")?)
}

// Legt die Tabelle an, falls es sie noch nicht gibt (Tests verwenden eine Datenbank im Speicher)
pub fn setup_database(connection: Connection) -> Result<Connection, rusqlite::Error> {
    // Gelöschte Daten (z. B. nach `nexo unregister`) sofort mit Nullen überschreiben.
    // Ohne diese Einstellung blieben Public Key und Nickname als freier Speicher
    // in nexo.db lesbar, bis der Platz irgendwann neu belegt wird.
    connection.pragma_update(None, "secure_delete", true)?;

    connection.execute(
        "
        CREATE TABLE IF NOT EXISTS users (
            public_key TEXT PRIMARY KEY,
            nickname TEXT NOT NULL
        )
        ",
        [],
    )?;

    // Nicknames sind eindeutig, Groß-/Kleinschreibung wird ignoriert
    connection.execute(
        "
        CREATE UNIQUE INDEX IF NOT EXISTS users_nickname_unique
        ON users (nickname COLLATE NOCASE)
        ",
        [],
    )?;

    Ok(connection)
}
