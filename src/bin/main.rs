use ge_healthcare_muse_full_stack_with_rust_axum_loco_htmx_alpine::app::App;
use loco_rs::cli;

#[tokio::main]
async fn main() -> loco_rs::Result<()> {
    cli::main::<App>().await
}
