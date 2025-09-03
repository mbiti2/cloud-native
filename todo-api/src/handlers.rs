use axum::{
    extract::{Extension, State},
    http::{Request, StatusCode},
    middleware::Next,
    response::{Json, Response},
    Json as AxumJson,
};
use bcrypt::{hash, verify};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    db::{create_task, create_user, get_tasks, get_user_by_username},
    jwt::Claims,
    models::{CreateTask, LoginUser, RegisterUser, Task},
};
use serde_json::{json, Value};

pub async fn register(
    State(pool): State<PgPool>,
    AxumJson(user): AxumJson<RegisterUser>,
) -> Result<Json<Value>, StatusCode> {
    if get_user_by_username(&pool, &user.username).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?.is_some() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let password_hash = hash(&user.password, 12).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    create_user(&pool, &user.username, &password_hash).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({"message": "User created"})))
}

pub async fn login(
    State(pool): State<PgPool>,
    AxumJson(user): AxumJson<LoginUser>,
) -> Result<Json<Value>, StatusCode> {
    let db_user = get_user_by_username(&pool, &user.username).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if let Some(u) = db_user {
        if verify(&user.password, &u.password_hash).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? {
            let token = crate::jwt::create_token(&u.id.to_string()).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            return Ok(Json(json!({ "token": token })));
        }
    }

    Err(StatusCode::UNAUTHORIZED)
}
pub async fn auth_middleware(
    State(_pool): State<PgPool>,
    Extension(claims): Extension<Claims>,
    mut req: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    if claims.sub.is_empty() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    req.extensions_mut().insert(claims);
    Ok(next.run(req).await)
}

#[axum_macros::debug_handler]
pub async fn create_task_handler(
    State(pool): State<PgPool>,
    Extension(claims): Extension<Claims>,
    AxumJson(task): AxumJson<CreateTask>,
) -> Result<Json<Task>, StatusCode> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let new_task = create_task(&pool, user_id, &task.title).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(new_task))
}

#[axum_macros::debug_handler]
pub async fn get_tasks_handler(
    State(pool): State<PgPool>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<Task>>, StatusCode> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let tasks = get_tasks(&pool, user_id).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(tasks))
}