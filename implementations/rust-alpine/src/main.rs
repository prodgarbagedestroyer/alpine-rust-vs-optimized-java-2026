use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::time::{sleep, Duration};
use uuid::Uuid;

static START_TIME: std::sync::LazyLock<Instant> = std::sync::LazyLock::new(Instant::now);

pub type SharedState = Arc<AppState>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OrderItem {
    product_id: String,
    quantity: i32,
    price_cents: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CreateOrderRequest {
    customer_id: String,
    items: Vec<OrderItem>,
    shipping_address: String,
}

#[derive(Clone, Debug, Serialize)]
struct OrderResponse {
    order_id: String,
    customer_id: String,
    items: Vec<OrderItem>,
    shipping_address: String,
    total_cents: i64,
    status: String,
    created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    cancelled_at: Option<String>,
}

#[derive(Clone, Debug)]
struct Order {
    order_id: String,
    customer_id: String,
    items: Vec<OrderItem>,
    shipping_address: String,
    total_cents: i64,
    status: String,
    created_at: DateTime<Utc>,
    cancelled_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
struct ListQuery {
    limit: Option<usize>,
    offset: Option<usize>,
}

#[derive(Debug, Serialize)]
struct OrderListResponse {
    orders: Vec<OrderResponse>,
    total: usize,
    limit: usize,
    offset: usize,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: String,
    uptime_ms: u128,
}

#[derive(Debug, Serialize)]
struct StatsResponse {
    total_orders: u64,
    avg_processing_ms: f64,
    uptime_seconds: u64,
}

#[derive(Debug, Serialize)]
struct CancelResponse {
    order_id: String,
    status: String,
    cancelled_at: String,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
}

pub struct AppState {
    pub orders: RwLock<HashMap<String, Order>>,
    pub order_counter: AtomicU64,
    pub total_processing_ms: AtomicU64,
    pub processed_count: AtomicU64,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            orders: RwLock::new(HashMap::new()),
            order_counter: AtomicU64::new(0),
            total_processing_ms: AtomicU64::new(0),
            processed_count: AtomicU64::new(0),
        }
    }
}

fn to_order_response(order: &Order) -> OrderResponse {
    OrderResponse {
        order_id: order.order_id.clone(),
        customer_id: order.customer_id.clone(),
        items: order.items.clone(),
        shipping_address: order.shipping_address.clone(),
        total_cents: order.total_cents,
        status: order.status.clone(),
        created_at: order.created_at.to_rfc3339(),
        cancelled_at: order.cancelled_at.map(|t| t.to_rfc3339()),
    }
}

fn validate_order(req: &CreateOrderRequest) -> Result<(), (StatusCode, Json<ErrorResponse>)> {
    if req.customer_id.len() < 3 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "customer_id must be at least 3 characters".into(),
            }),
        ));
    }
    if req.items.is_empty() || req.items.len() > 10 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "items must have between 1 and 10 items".into(),
            }),
        ));
    }
    for item in &req.items {
        if item.quantity < 1 || item.quantity > 100 {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    error: "item quantity must be between 1 and 100".into(),
                }),
            ));
        }
        if item.price_cents <= 0 {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    error: "item price_cents must be greater than 0".into(),
                }),
            ));
        }
    }
    if req.shipping_address.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "shipping_address is required".into(),
            }),
        ));
    }
    Ok(())
}

async fn emit_confirmation(state: SharedState, processing_ms: u64) {
    sleep(Duration::from_millis(50)).await;
    state.total_processing_ms.fetch_add(processing_ms, Ordering::Relaxed);
    state.processed_count.fetch_add(1, Ordering::Relaxed);
}

pub async fn health(State(state): State<SharedState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".into(),
        uptime_ms: START_TIME.elapsed().as_millis(),
    })
}

pub async fn create_order(
    State(state): State<SharedState>,
    Json(req): Json<CreateOrderRequest>,
) -> Result<(StatusCode, Json<OrderResponse>), (StatusCode, Json<ErrorResponse>)> {
    validate_order(&req)?;

    let total_cents: i64 = req.items.iter().map(|i| i.price_cents * i.quantity as i64).sum();
    let order_id = Uuid::new_v4().to_string();
    let now = Utc::now();

    let order = Order {
        order_id: order_id.clone(),
        customer_id: req.customer_id.clone(),
        items: req.items.clone(),
        shipping_address: req.shipping_address.clone(),
        total_cents,
        status: "confirmed".into(),
        created_at: now,
        cancelled_at: None,
    };

    let processing_start = Instant::now();
    state.orders.write().insert(order_id.clone(), order);
    state.order_counter.fetch_add(1, Ordering::Relaxed);
    let processing_ms = processing_start.elapsed().as_millis() as u64;

    let state_clone = state.clone();
    tokio::spawn(async move {
        emit_confirmation(state_clone, processing_ms).await;
    });

    let response = to_order_response(
        state.orders.read().get(&order_id).unwrap(),
    );

    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn get_order(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<Json<OrderResponse>, (StatusCode, Json<ErrorResponse>)> {
    let orders = state.orders.read();
    match orders.get(&id) {
        Some(order) => Ok(Json(to_order_response(order))),
        None => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "order not found".into(),
            }),
        )),
    }
}

pub async fn list_orders(
    State(state): State<SharedState>,
    Query(params): Query<ListQuery>,
) -> Json<OrderListResponse> {
    let limit = params.limit.unwrap_or(20).min(100);
    let offset = params.offset.unwrap_or(0);

    let orders = state.orders.read();
    let total = orders.len();
    let ordered: Vec<_> = orders.values().collect();
    let page: Vec<_> = ordered
        .iter()
        .skip(offset)
        .take(limit)
        .map(|o| to_order_response(o))
        .collect();

    Json(OrderListResponse {
        orders: page,
        total,
        limit,
        offset,
    })
}

pub async fn cancel_order(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<Json<CancelResponse>, (StatusCode, Json<ErrorResponse>)> {
    let mut orders = state.orders.write();
    match orders.get_mut(&id) {
        Some(order) => {
            if order.status == "cancelled" {
                return Err((
                    StatusCode::CONFLICT,
                    Json(ErrorResponse {
                        error: "order already cancelled".into(),
                    }),
                ));
            }
            order.status = "cancelled".into();
            order.cancelled_at = Some(Utc::now());
            Ok(Json(CancelResponse {
                order_id: order.order_id.clone(),
                status: order.status.clone(),
                cancelled_at: order.cancelled_at.unwrap().to_rfc3339(),
            }))
        }
        None => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "order not found".into(),
            }),
        )),
    }
}

pub async fn stats(State(state): State<SharedState>) -> Json<StatsResponse> {
    let total_orders = state.order_counter.load(Ordering::Relaxed);
    let processed = state.processed_count.load(Ordering::Relaxed);
    let total_proc = state.total_processing_ms.load(Ordering::Relaxed);
    let avg_processing_ms = if processed > 0 {
        total_proc as f64 / processed as f64
    } else {
        0.0
    };

    Json(StatsResponse {
        total_orders,
        avg_processing_ms,
        uptime_seconds: START_TIME.elapsed().as_secs() as u64,
    })
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("order_service=info,axum=warn")
        .init();

    let state = SharedState::new(AppState::new());

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/orders", post(create_order).get(list_orders))
        .route("/api/orders/{id}", get(get_order))
        .route("/api/orders/{id}/cancel", post(cancel_order))
        .route("/api/stats", get(stats))
        .with_state(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr: SocketAddr = format!("0.0.0.0:{}", port).parse().unwrap();

    tracing::info!("Starting Rust order service on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use serde_json::json;
    use tower::ServiceExt;

    fn make_app() -> Router {
        let state = SharedState::new(AppState::new());
        Router::new()
            .route("/health", get(health))
            .route("/api/orders", post(create_order).get(list_orders))
            .route("/api/orders/{id}", get(get_order))
            .route("/api/orders/{id}/cancel", post(cancel_order))
            .route("/api/stats", get(stats))
            .with_state(state)
    }

    async fn collect_body(body: Body) -> bytes::Bytes {
        body.collect().await.unwrap().to_bytes()
    }

    #[tokio::test]
    async fn test_health_endpoint() {
        let app = make_app();
        let response = app
            .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = collect_body(response.into_body()).await;
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["status"], "ok");
        assert!(json["uptime_ms"].as_u64().is_some());
    }

    #[tokio::test]
    async fn test_create_order_success() {
        let app = make_app();
        let body = json!({
            "customer_id": "cust123",
            "items": [{"product_id": "prod1", "quantity": 2, "price_cents": 1500}],
            "shipping_address": "123 Test St"
        });
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/orders")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
        let body = collect_body(response.into_body()).await;
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(json["order_id"].as_str().is_some());
        assert_eq!(json["status"], "confirmed");
        assert_eq!(json["total_cents"], 3000);
    }

    #[tokio::test]
    async fn test_create_order_validation_short_customer_id() {
        let app = make_app();
        let body = json!({
            "customer_id": "ab",
            "items": [{"product_id": "prod1", "quantity": 1, "price_cents": 100}],
            "shipping_address": "123 Test St"
        });
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/orders")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_create_order_validation_empty_items() {
        let app = make_app();
        let body = json!({
            "customer_id": "cust123",
            "items": [],
            "shipping_address": "123 Test St"
        });
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/orders")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_get_order_not_found() {
        let app = make_app();
        let response = app
            .oneshot(Request::builder().uri("/api/orders/nonexistent").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_create_and_get_order() {
        let app = make_app();
        let body = json!({
            "customer_id": "cust123",
            "items": [{"product_id": "prod1", "quantity": 3, "price_cents": 500}],
            "shipping_address": "456 Main Ave"
        });
        let resp = app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/orders")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        ).await.unwrap();
        assert_eq!(resp.status(), StatusCode::CREATED);
        let data = collect_body(resp.into_body()).await;
        let json: serde_json::Value = serde_json::from_slice(&data).unwrap();
        let order_id = json["order_id"].as_str().unwrap();

        let resp2 = app.oneshot(
            Request::builder().uri(format!("/api/orders/{}", order_id)).body(Body::empty()).unwrap(),
        ).await.unwrap();
        assert_eq!(resp2.status(), StatusCode::OK);
        let data2 = collect_body(resp2.into_body()).await;
        let json2: serde_json::Value = serde_json::from_slice(&data2).unwrap();
        assert_eq!(json2["order_id"], order_id);
        assert_eq!(json2["total_cents"], 1500);
    }

    #[tokio::test]
    async fn test_cancel_order() {
        let app = make_app();
        let body = json!({
            "customer_id": "cust123",
            "items": [{"product_id": "prod1", "quantity": 1, "price_cents": 999}],
            "shipping_address": "789 Oak Blvd"
        });
        let resp = app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/orders")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        ).await.unwrap();
        let data = collect_body(resp.into_body()).await;
        let json: serde_json::Value = serde_json::from_slice(&data).unwrap();
        let order_id = json["order_id"].as_str().unwrap();

        let resp2 = app.oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/orders/{}/cancel", order_id))
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();
        assert_eq!(resp2.status(), StatusCode::OK);
        let data2 = collect_body(resp2.into_body()).await;
        let json2: serde_json::Value = serde_json::from_slice(&data2).unwrap();
        assert_eq!(json2["status"], "cancelled");
    }

    #[tokio::test]
    async fn test_cancel_already_cancelled() {
        let app = make_app();
        let body = json!({
            "customer_id": "cust123",
            "items": [{"product_id": "prod1", "quantity": 1, "price_cents": 500}],
            "shipping_address": "321 Pine Rd"
        });
        let resp = app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/orders")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        ).await.unwrap();
        let data = collect_body(resp.into_body()).await;
        let json: serde_json::Value = serde_json::from_slice(&data).unwrap();
        let order_id = json["order_id"].as_str().unwrap();

        app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/orders/{}/cancel", order_id))
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();

        let resp2 = app.oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/orders/{}/cancel", order_id))
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();
        assert_eq!(resp2.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn test_list_orders() {
        let app = make_app();
        for _ in 0..5 {
            let body = json!({
                "customer_id": "cust123",
                "items": [{"product_id": "prod1", "quantity": 1, "price_cents": 100}],
                "shipping_address": "Address"
            });
            app.clone().oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/orders")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            ).await.unwrap();
        }
        let resp = app.oneshot(
            Request::builder().uri("/api/orders?limit=3&offset=0").body(Body::empty()).unwrap(),
        ).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let data = collect_body(resp.into_body()).await;
        let json: serde_json::Value = serde_json::from_slice(&data).unwrap();
        assert_eq!(json["total"], 5);
        assert_eq!(json["limit"], 3);
    }

    #[tokio::test]
    async fn test_stats_endpoint() {
        let app = make_app();
        let body = json!({
            "customer_id": "cust123",
            "items": [{"product_id": "prod1", "quantity": 1, "price_cents": 100}],
            "shipping_address": "Test Address"
        });
        app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/orders")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        ).await.unwrap();
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        let resp = app.oneshot(
            Request::builder().uri("/api/stats").body(Body::empty()).unwrap(),
        ).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let data = collect_body(resp.into_body()).await;
        let json: serde_json::Value = serde_json::from_slice(&data).unwrap();
        assert!(json["total_orders"].as_u64().unwrap() >= 1);
    }
}
