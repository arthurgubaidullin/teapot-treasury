use axum::{Router, response::Html, routing::get};

async fn hello_world() -> Html<&'static str> {
    Html("<h1>Hello, Teapot Treasury!</h1>")
}

pub fn router() -> Router {
    Router::new().route("/", get(hello_world))
}
