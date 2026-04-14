use loco_rs::prelude::*;

pub fn routes() -> Routes {
    Routes::new()
        .prefix("upload")
        .add("/", post(handle_upload))
}

async fn handle_upload() -> Result<Response> {
    format::html("<p>Upload endpoint placeholder</p>")
}
