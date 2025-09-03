use chrono::{NaiveDateTime, Utc};
use sqlx::{Error, PgPool};
use uuid::Uuid;
use crate::models::{Task, User};

pub async fn get_user_by_username(pool: &PgPool, username: &str) -> Result<Option<User>, Error> {
    sqlx::query_as!(
        User,
        r#"
        SELECT id, username, password_hash
        FROM users
        WHERE username = $1
        "#,
        username
    )
    .fetch_optional(pool)
    .await
}

pub async fn get_user_by_id(pool: &PgPool, user_id: Uuid) -> Result<Option<User>, Error> {
    sqlx::query_as!(
        User,
        r#"
        SELECT id, username, password_hash
        FROM users
        WHERE id = $1
        "#,
        user_id
    )
    .fetch_optional(pool)
    .await
}


pub async fn create_user(
    pool: &PgPool,
    username: &str,
    password_hash: &str,
) -> Result<User, Error> {
    let id = Uuid::new_v4();
    sqlx::query!(
        "INSERT INTO users (id, username, password_hash) VALUES ($1, $2, $3)",
        id,
        username,
        password_hash
    )
    .execute(pool)
    .await?;

    match get_user_by_username(pool, username).await? {
        Some(user) => Ok(user),
        None => Err(Error::RowNotFound),
    }
}

pub async fn create_task(pool: &PgPool, user_id: Uuid, title: &str) -> Result<Task, Error> {
    let id = Uuid::new_v4();
    let created_at = Utc::now().naive_utc();
    sqlx::query_as!(
        Task,
        r#"
        INSERT INTO tasks (id, user_id, title, done, created_at)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, user_id, title, done, created_at
        "#,
        id,
        user_id,
        title,
        false,
        created_at
    )
    .fetch_one(pool)
    .await
}

pub async fn get_tasks(pool: &PgPool, user_id: Uuid) -> Result<Vec<Task>, Error> {
    sqlx::query_as!(
        Task,
        r#"
        SELECT id, user_id, title, done, created_at
        FROM tasks
        WHERE user_id = $1
        "#,
        user_id
    )
    .fetch_all(pool)
    .await
}