use axum::{Json, Router, extract::Path, http::{StatusCode}, routing::{get, post}};
use tower_http::{cors::CorsLayer};
use serde::{Deserialize, Serialize};
use rusqlite::{Connection, params};

#[tokio::main]
async fn main() {
    let conn = Connection::open("oleg.db").unwrap();
    conn.execute("INSERT OR IGNORE INTO role (id, name) VALUES (1, 'user'), (2, 'admin')", []).unwrap();
    let app = Router::new()
    .route("/log_in", post(log_in))
    .route("/sign_up", post(sign_up))
    .route("/users", get(get_users))
    .route("/users/{id}", get(get_users_by_id).put(update_user))
    .route("/equipment", get(get_equipment).post(create_equipment))
    .route("/equipment/{id}", get(get_equipment_by_id).put(update_equipment))
    .route("/requests", get(get_requests).post(create_request))
    .route("/requests/{id}", get(get_request_by_id).put(update_request))
    .route("/requests/{id}/comments", get(get_comments).post(create_comment))
    .route("/stats", get(get_stats))
    .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[derive(Serialize, Deserialize)]
struct SignUpData {
    login: String,
    password: String,
    full_name: String,
}

#[derive(Serialize, Deserialize)]
struct LogInData {
    login: String,
    password: String,
}

#[derive(Serialize, Deserialize)]
struct UserResponse {
    id: i32,
    role_id: i32,
    login: String,
    full_name: String,
}

#[derive(Serialize, Deserialize)]
struct UpdatePasswordData {
    password: String,
}

#[derive(Serialize, Deserialize)]
struct Equipment {
    id: i32,
    number: i32,
    model: String,
    type_id: i32,
    room_id: i32,
    user_id: i32,
    status_id: i32,
}

#[derive(Serialize, Deserialize)]
struct CreateEquipment {
    number: i32,
    model: String,
    type_id: i32,
    room_id: i32,
    user_id: i32,
    status_id: i32,
}

#[derive(Serialize, Deserialize)]
struct Request {
    id: i32,
    equipment_id: i32,
    room_id: i32,
    issue_id: i32,
    description: String,
    priority_id: i32,
    user_id: i32,
    status_id: i32,
    assignee_id: i32,
    date: String,
}

#[derive(Serialize, Deserialize)]
struct CreateRequest {
    equipment_id: i32,
    room_id: i32,
    issue_id: i32,
    description: String,
    priority_id: i32,
    user_id: i32,
    assignee_id: i32,
    date: String,
}

#[derive(Serialize, Deserialize)]
struct UpdateRequest {
    status_id: i32,
    assignee_id: i32,
}

#[derive(Serialize, Deserialize)]
struct Comment {
    id: i32,
    request_id: i32,
    user_id: i32,
    text: String,
    date: String,
}

#[derive(Serialize, Deserialize)]
struct CreateComment {
    user_id: i32,
    text: String,
    date: String,
}

#[derive(Serialize, Deserialize)]
struct Stats {
    total_equipment: i32,
    working_equipment: i32,
    total_requests: i32,
    new_requests: i32,
    in_progress_requests: i32,
}

//users
async fn log_in(Json(payload): Json<LogInData>) -> Result<(StatusCode, Json<UserResponse>), StatusCode> {
    let conn = Connection::open("oleg.db").unwrap();
    
    let result = conn.query_row(
        "SELECT id, role_id, login, full_name FROM users WHERE login = ?1 AND password = ?2", 
        [&payload.login, &payload.password], 
    |row| {
            Ok(UserResponse {
                id: row.get(0)?,
                role_id: row.get(1)?,
                login: row.get(2)?,
                full_name: row.get(3)?,
            })
        },
    );

    match result {
        Ok(user) => {
            println!("User '{}' logged in", user.login);
            Ok((StatusCode::OK, Json(user)))
        }
        Err(_) => {
            eprintln!("Login failed for '{}'", payload.login);
            Err(StatusCode::UNAUTHORIZED)
        }
    }
}

async fn sign_up(Json(payload): Json<SignUpData>) -> StatusCode {
    let conn = Connection::open("oleg.db").unwrap();

    match conn.execute(
        "INSERT INTO users (role_id, login, password, full_name) VALUES (1, ?1, ?2, ?3)",
    [&payload.login, &payload.password, &payload.full_name],
    ) {
        Ok(_) => {
            println!("User '{}' created", payload.login);
            StatusCode::CREATED
        }
        Err(err) => {
            eprintln!("Sign up error: {:?}", err);
            StatusCode::BAD_REQUEST
        }
    }
}

async fn get_users() -> Result<Json<Vec<UserResponse>>, StatusCode> {
    let mut users: Vec<UserResponse> = vec![];
    let conn = Connection::open("oleg.db").unwrap();

    let mut stmt = conn
        .prepare("SELECT id, role_id, login, full_name FROM users")
        .unwrap();

    let users_iter = stmt
    .query_map([], |row| {
        Ok(UserResponse {
            id: row.get(0)?,
            role_id: row.get(1)?,
            login: row.get(2)?,
            full_name: row.get(3)?,
        })
    })
    .unwrap();

    for user in users_iter {
        users.push(user.unwrap());
    }

    println!("Fetched {} users", users.len());
    Ok(Json(users))
}

async fn get_users_by_id(Path(id): Path<i32>) -> Result<(StatusCode, Json<UserResponse>), StatusCode> {
    let conn = Connection::open("oleg.db").unwrap();

    let result = conn.query_row(
        "SELECT id, role_id, login, full_name FROM users WHERE id = ?1", 
        params![id], 
    |row| {
            Ok(UserResponse {
                id: row.get(0)?,
                role_id: row.get(1)?,
                login: row.get(2)?,
                full_name: row.get(3)?,
            })
        },
    );

    match result {
        Ok(user) => {
            println!("Fetched user '{}'", user.login);
            Ok((StatusCode::OK, Json(user)))
        }
        Err(_) => {
            eprintln!("User with id {} not found", id);
            Err(StatusCode::NOT_FOUND)
        }
    }
}

async fn update_user(Path(id): Path<i32>, Json(payload): Json<UpdatePasswordData>) -> StatusCode {
    let conn = Connection::open("oleg.db").unwrap();

    let result = 
        conn.execute(
            "UPDATE users SET password = ?1 WHERE id = ?2",
            params![&payload.password, id],
        );

    match result {
        Ok(_) => {
            println!("User '{}' updated", id);
            StatusCode::OK
        }
        Err(err) => {
            eprintln!("Update user error: {:?}", err);
            StatusCode::BAD_REQUEST
        }
    }
}

//equipment
async fn get_equipment() -> Result<Json<Vec<Equipment>>, StatusCode> {
    let mut equipments: Vec<Equipment> = vec![];
    let conn = Connection::open("oleg.db").unwrap();

    let mut stmt = conn
        .prepare("SELECT id, number, model, type_id, room_id, user_id, status_id FROM equipment")
        .unwrap();

    let equipments_iter = stmt
    .query_map([], |row| {
        Ok(Equipment {
            id: row.get(0)?,
            number: row.get(1)?,
            model: row.get(2)?,
            type_id: row.get(3)?,
            room_id: row.get(4)?,
            user_id: row.get(5)?,
            status_id: row.get(6)?,
        })
    })
    .unwrap();

    for equipment in equipments_iter {
        equipments.push(equipment.unwrap());
    }

    println!("Fetched {} equipment", equipments.len());
    Ok(Json(equipments))
}

async fn create_equipment(Json(payload): Json<CreateEquipment>) -> StatusCode {
    let conn = Connection::open("oleg.db").unwrap();

    match conn.execute(
        "INSERT INTO equipment (number, model, type_id, room_id, user_id, status_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    params![&payload.number, &payload.model, &payload.type_id, &payload.room_id, &payload.user_id, &payload.status_id],
    ) {
        Ok(_) => {
            println!("Equipment '{}' created", payload.model);
            StatusCode::CREATED
        }
        Err(err) => {
            eprintln!("Equipment create error: {:?}", err);
            StatusCode::BAD_REQUEST
        }
    }
}

async fn get_equipment_by_id(Path(id): Path<i32>) -> Result<(StatusCode, Json<Equipment>), StatusCode> {
    let conn = Connection::open("oleg.db").unwrap();

    let result = conn.query_row(
        "SELECT id, number, model, type_id, room_id, user_id, status_id FROM equipment WHERE id = ?1", 
        params![id], 
    |row| {
            Ok(Equipment {
                id: row.get(0)?,
                number: row.get(1)?,
                model: row.get(2)?,
                type_id: row.get(3)?,
                room_id: row.get(4)?,
                user_id: row.get(5)?,
                status_id: row.get(6)?,
            })
        },
    );

    match result {
        Ok(equipment) => {
            println!("Fetched equipment '{}'", equipment.id);
            Ok((StatusCode::OK, Json(equipment)))
        }
        Err(_) => {
            eprintln!("Equipment with id {} not found", id);
            Err(StatusCode::NOT_FOUND)
        }
    }
}

async fn update_equipment(Path(id): Path<i32>, Json(payload): Json<CreateEquipment>) -> StatusCode {
    let conn = Connection::open("oleg.db").unwrap();

    let result = 
        conn.execute(
            "UPDATE equipment SET number = ?1, model = ?2, type_id = ?3, room_id = ?4, user_id = ?5, status_id = ?6 WHERE id = ?7",
            params![&payload.number, &payload.model, &payload.type_id, &payload.room_id, &payload.user_id, &payload.status_id , id],
        );

    match result {
        Ok(_) => {
            println!("Equipment '{}' updated", id);
            StatusCode::OK
        }
        Err(err) => {
            eprintln!("Update equipment error: {:?}", err);
            StatusCode::BAD_REQUEST
        }
    }
}

//requests
async fn get_requests() -> Result<Json<Vec<Request>>, StatusCode> {
    let mut requests: Vec<Request> = vec![];
    let conn = Connection::open("oleg.db").unwrap();

    let mut stmt = conn
        .prepare("SELECT id, equipment_id, room_id, issue_id, description, priority_id, user_id, status_id, assignee_id, date FROM request")
        .unwrap();

    let requests_iter = stmt
    .query_map([], |row| {
        Ok(Request {
            id: row.get(0)?,
            equipment_id: row.get(1)?,
            room_id: row.get(2)?,
            issue_id: row.get(3)?,
            description: row.get(4)?,
            priority_id: row.get(5)?,
            user_id: row.get(6)?,
            status_id: row.get(7)?,
            assignee_id: row.get(8)?,
            date: row.get(9)?,
        })
    })
    .unwrap();

    for request in requests_iter {
        requests.push(request.unwrap());
    }

    println!("Fetched {} request", requests.len());
    Ok(Json(requests))
}

async fn create_request(Json(payload): Json<CreateRequest>) -> StatusCode {
    let conn = Connection::open("oleg.db").unwrap();

    match conn.execute(
        "INSERT INTO request (equipment_id, room_id, issue_id, description, priority_id, user_id, status_id, assignee_id, date) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7, ?8)",
    params![&payload.equipment_id, &payload.room_id, &payload.issue_id, &payload.description, &payload.priority_id, &payload.user_id, &payload.assignee_id, &payload.date],
    ) {
        Ok(_) => {
            println!("Request created");
            StatusCode::CREATED
        }
        Err(err) => {
            eprintln!("Request create error: {:?}", err);
            StatusCode::BAD_REQUEST
        }
    }
}

async fn get_request_by_id(Path(id): Path<i32>) -> Result<(StatusCode, Json<Request>), StatusCode> {
    let conn = Connection::open("oleg.db").unwrap();

    let result = conn.query_row(
        "SELECT id, equipment_id, room_id, issue_id, description, priority_id, user_id, status_id, assignee_id, date FROM request WHERE id = ?1", 
        params![id], 
    |row| {
            Ok(Request { 
                id: row.get(0)?, 
                equipment_id: row.get(1)?, 
                room_id: row.get(2)?, 
                issue_id: row.get(3)?, 
                description: row.get(4)?, 
                priority_id: row.get(5)?, 
                user_id: row.get(6)?, 
                status_id: row.get(7)?, 
                assignee_id: row.get(8)?, 
                date: row.get(9)?, 
            })
        },
    );

    match result {
        Ok(request) => {
            println!("Fetched request '{}'", request.id);
            Ok((StatusCode::OK, Json(request)))
        }
        Err(_) => {
            eprintln!("Request with id {} not found", id);
            Err(StatusCode::NOT_FOUND)
        }
    }
}

async fn update_request(Path(id): Path<i32>, Json(payload): Json<UpdateRequest>) -> StatusCode {
    let conn = Connection::open("oleg.db").unwrap();

    let result = 
        conn.execute(
            "UPDATE request SET status_id = ?1, assignee_id = ?2 WHERE id = ?3",
            params![&payload.status_id, &payload.assignee_id, id],
        );

    match result {
        Ok(_) => {
            println!("Request '{}' updated", id);
            StatusCode::OK
        }
        Err(err) => {
            eprintln!("Update request error: {:?}", err);
            StatusCode::BAD_REQUEST
        }
    }
}

//comments
async fn get_comments(Path(id): Path<i32>) -> Result<Json<Vec<Comment>>, StatusCode> {
    let mut comments: Vec<Comment> = vec![];
    let conn = Connection::open("oleg.db").unwrap();

    let mut stmt = conn
        .prepare("SELECT id, request_id, user_id, text, date FROM comments WHERE request_id = ?1")
        .unwrap();

    let comments_iter = stmt
    .query_map(params![id], |row| {
        Ok(Comment {
            id: row.get(0)?,
            request_id: row.get(1)?,
            user_id: row.get(2)?,
            text: row.get(3)?,
            date: row.get(4)?,
        })
    })
    .unwrap();

    for comment in comments_iter {
        comments.push(comment.unwrap());
    }

    println!("Fetched {} comments", comments.len());
    Ok(Json(comments))
}

async fn create_comment(Path(id): Path<i32>, Json(payload): Json<CreateComment>) -> StatusCode {
    let conn = Connection::open("oleg.db").unwrap();

    match conn.execute(
        "INSERT INTO comments (request_id, user_id, text, date) VALUES (?1, ?2, ?3, ?4)",
    params![id, &payload.user_id, &payload.text, &payload.date],
    ) {
        Ok(_) => {
            println!("Comment created");
            StatusCode::CREATED
        }
        Err(err) => {
            eprintln!("Comment create error: {:?}", err);
            StatusCode::BAD_REQUEST
        }
    }
}

async fn get_stats() -> Result<Json<Stats>, StatusCode> {
    let conn = Connection::open("oleg.db").unwrap();

    let total_equipment: i32 = conn
        .query_row("SELECT COUNT(*) FROM equipment", [], |row| row.get(0))
        .unwrap_or(0);

    let working_equipment: i32 = conn
        .query_row("SELECT COUNT(*) FROM equipment WHERE status_id = 1", [], |row| row.get(0))
        .unwrap_or(0);

    let total_requests: i32 = conn
        .query_row("SELECT COUNT(*) FROM request", [], |row| row.get(0))
        .unwrap_or(0);

    let new_requests: i32 = conn
        .query_row("SELECT COUNT(*) FROM request WHERE status_id = 1", [], |row| row.get(0))
        .unwrap_or(0);

    let in_progress_requests: i32 = conn
        .query_row("SELECT COUNT(*) FROM request WHERE status_id = 3", [], |row| row.get(0))
        .unwrap_or(0);

    Ok(Json(Stats {
        total_equipment,
        working_equipment,
        total_requests,
        new_requests,
        in_progress_requests,
    }))
}

