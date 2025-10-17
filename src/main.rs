use axum::{
    routing::{
        get,
        post,
        delete,
    },
    Router,
    extract::{
        Path,
        State,
    },
    http::StatusCode,
    response::Json,
};
use serde::{
    Deserialize,
    Serialize,
};
use uuid::Uuid;
use std::sync::{
    Arc,
    Mutex,
};


type AppState = Arc<Mutex<Vec<Task>>>;


#[derive(Debug, Clone, Serialize, Deserialize)]
struct Task {
    id: Uuid,
    description: String,
    done: bool,
}


#[derive(Deserialize)]
struct CreateTaskPayload {
    description: String,
}


async fn get_tasks(State(state): State<AppState>) -> Json<Vec<Task>> {
    let tasks = state.lock().unwrap();
    Json(tasks.clone())
}


async fn delete_task(State(state): State<AppState>, Path(task_id): Path<Uuid>) -> StatusCode {
    let mut tasks = state.lock().unwrap();
    let initial_len = tasks.len();

    tasks.retain(|task| task.id != task_id);

    if tasks.len() < initial_len {
        StatusCode::NO_CONTENT
    }
    else {
        StatusCode::NOT_FOUND
    }
}


async fn create_task(
    State(state): State<AppState>,
    Json(payload): Json<CreateTaskPayload>,
) -> (StatusCode, Json<Task>) {
    let mut tasks = state.lock().unwrap();

    let new_task = Task {
        id: Uuid::new_v4(),
        description: payload.description,
        done: false,
    };

    tasks.push(new_task.clone());
    
    (StatusCode::CREATED, Json(new_task))
}





#[tokio::main]
async fn main() {
    let state = AppState::new(Mutex::new(Vec::new()));

    let app = Router::new()
        .route("/tasks", get(get_tasks)
                                            .post(create_task))
        .route("/tasks/:id", delete(delete_task))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("API Server listening on port 3000");
    axum::serve(listener, app).await.unwrap();
}