use loco_rs::prelude::*;

pub fn routes() -> Routes {
    Routes::new()
        .prefix("")
        .add("/", get(index))
}

async fn index() -> Result<Response> {
    format::html("<h1>GE HealthCare MUSE</h1>")
}
