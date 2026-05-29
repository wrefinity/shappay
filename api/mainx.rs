use axum::{
    routing::get,
    Router
};

async fn health_check()-> String{
    String::from("success");
}

fn create_app() -> Router {

    Router::new().route("/health", get(health_check));

}
#[tokio::main]
async fn main (){

    let app = create_app();

    let listener = tokio::net::TcpListener::bind("[IP_ADDRESS]").await.expect("failed to bind to address");
    axum::serve(listener, app).await.expect("failed to serve");

}