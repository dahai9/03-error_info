use axum::{
    response::{IntoResponse, Response},
    routing::get,
};
use backtrace::Backtrace;
use error_code::ToErrorInfo;
use http::StatusCode;
use thiserror::Error;
use tokio::net::TcpListener;
use tracing::{info, warn};
#[allow(unused)]
#[derive(Error, Debug, ToErrorInfo)]
#[error_info(app_type = "StatusCode", prefix = "0A")]
enum MyError {
    #[error_info(code = "IP", app_code = "400")]
    #[error("invalid parameter: {0}")]
    InvalidParam(String),
    #[error_info(
        code = "SE",
        app_code = "500",
        client_msg = "we have some problems please try again later"
    )]
    #[error("server error:\n {0}")]
    ServerError(String),
    #[error_info(code = "NF", app_code = "404")]
    #[error("not found: {0}")]
    NotFound(String),
    #[error_info(code = "UN", app_code = "401")]
    #[error("other error")]
    Other,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let app = axum::Router::new().route("/", get(index_handler));
    let addr = "0.0.0.0:8080";
    info!("server listen on {}", addr);
    let listener = TcpListener::bind(addr).await?;
    axum::serve(listener, app.into_make_service()).await?;

    Ok(())
}
async fn index_handler() -> Result<String, MyError> {
    let bt = Backtrace::new();
    Err(MyError::ServerError(format!("{bt:?}")))
}
impl IntoResponse for MyError {
    fn into_response(self) -> Response {
        let info = self.to_error_info().unwrap();
        let status = info.app_code;
        if status.is_server_error() {
            warn!("{:?}", info);
        } else {
            info!("{:?}", info);
        }
        Response::builder()
            .status(status)
            .body(info.to_string().into())
            .unwrap()
    }
}
