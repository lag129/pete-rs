use rusqlite::types::Type;
use rusqlite::{Connection, Error, Result, Row, named_params};
use serde::Serialize;

pub const RECENT_LIMIT: usize = 6;
pub const SEARCH_LIMIT: usize = 10;

#[derive(Debug, Serialize)]
pub struct History {
    #[serde(skip)]
    pub id: i64,
    pub role: Role,
    pub content: String,

    #[serde(rename = "created_at")]
    pub timestamp: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Assistant,
}

pub fn create(conn: &Connection) -> Result<()> {
    conn.execute(
        r"CREATE TABLE IF NOT EXISTS history (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                role        TEXT NOT NULL,
                content     TEXT NOT NULL,
                created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        )",
        (),
    )?;

    Ok(())
}

pub fn get_recent(conn: &Connection) -> Result<Vec<History>> {
    let mut stmt = conn.prepare(
        r"SELECT id, role, content, created_at
                FROM (
                    SELECT id, role, content, created_at
                        FROM history
                        ORDER BY id DESC
                        LIMIT :recent)
                    ORDER BY id ASC;",
    )?;

    stmt.query_map(named_params! { ":recent": RECENT_LIMIT }, from_row)?
        .collect()
}

pub fn save(conn: &mut Connection, user: &str, assistant: &str) -> Result<()> {
    let tx = conn.transaction()?;

    tx.execute(
        "INSERT INTO history (role, content) VALUES ('user', ?1)",
        (user,),
    )?;
    tx.execute(
        "INSERT INTO history (role, content) VALUES ('assistant', ?1)",
        (assistant,),
    )?;

    tx.commit()
}

pub fn search_by_keyword(conn: &Connection, keyword: &str) -> Result<Vec<History>> {
    let escaped = keyword
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");

    let mut stmt = conn.prepare(
        r"SELECT id, role, content, created_at
                FROM history
                WHERE (content LIKE '%' || :keyword || '%' ESCAPE '\')
                    AND id NOT IN (
                        SELECT id
                            FROM history
                            ORDER BY id DESC
                            LIMIT :recent)
                ORDER BY id DESC
                LIMIT :limit;",
    )?;

    stmt.query_map(
        named_params! { ":keyword": escaped, ":recent": RECENT_LIMIT, ":limit": SEARCH_LIMIT },
        from_row,
    )?
    .collect()
}

fn from_row(row: &Row) -> Result<History> {
    Ok(History {
        id: row.get(0)?,
        role: match row.get::<_, String>(1)?.as_str() {
            "user" => Role::User,
            "assistant" => Role::Assistant,
            _ => {
                return Err(Error::FromSqlConversionFailure(
                    1,
                    Type::Text,
                    "unknown".into(),
                ));
            }
        },
        content: row.get(2)?,
        timestamp: row.get(3)?,
    })
}
