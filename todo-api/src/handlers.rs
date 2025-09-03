use axum::{
    extract::{Extension, State},
    http::{Request, StatusCode},
    middleware::Next,
    response::{Json, Response},
    Json as AxumJson,
};
use bcrypt::verify;
use sqlx::PgPool;
use uuid::Uuid;
use crate::{
    db::{create_task, create_user, get_tasks, get_user_by_username, get_user_by_id},
    jwt::decode_token,
    models::{CreateTask, LoginUser, RegisterUser, Task},
};
use serde_json::{json, Value};

pub async fn register(
    State(pool): State<PgPool>,
    AxumJson(user): AxumJson<RegisterUser>,
) -> Result<Json<Value>, StatusCode> {
    if get_user_by_username(&pool, &user.username)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .is_some()
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    let password_hash = bcrypt::hash(&user.password, 12)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let new_user = create_user(&pool, &user.username, &password_hash)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(json!({ "message": "User created", "username": new_user.username })))
}

pub async fn login(
    State(pool): State<PgPool>,
    AxumJson(user): AxumJson<LoginUser>,
) -> Result<Json<Value>, StatusCode> {
    let db_user = get_user_by_username(&pool, &user.username)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if let Some(u) = db_user {
        if verify(&user.password, &u.password_hash)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        {
            let token = crate::jwt::create_token(&u.id.to_string())
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            return Ok(Json(json!({ "token": token })));
        }
    }

    Err(StatusCode::UNAUTHORIZED)
}

pub async fn auth_middleware(
    State(pool): State<PgPool>,
    mut req: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    let auth_header = req
        .headers()
        .get("Authorization")
        .ok_or(StatusCode::UNAUTHORIZED)?
        .to_str()
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?;
    
    let token_data = decode_token(token)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    let user_id = Uuid::parse_str(&token_data.sub)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    if get_user_by_id(&pool, user_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .is_none()
    {
        return Err(StatusCode::UNAUTHORIZED);
    }

    req.extensions_mut().insert(user_id);
    Ok(next.run(req).await)
}

#[axum_macros::debug_handler]
pub async fn create_task_handler(
    State(pool): State<PgPool>,
    Extension(user_id): Extension<Uuid>,
    AxumJson(task): AxumJson<CreateTask>,
) -> Result<Json<Task>, StatusCode> {
    let new_task = create_task(&pool, user_id, &task.title)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(new_task))
}

#[axum_macros::debug_handler]
pub async fn get_tasks_handler(
    State(pool): State<PgPool>,
    Extension(user_id): Extension<Uuid>,
) -> Result<Json<Vec<Task>>, StatusCode> {
    let tasks = get_tasks(&pool, user_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(tasks))
}
