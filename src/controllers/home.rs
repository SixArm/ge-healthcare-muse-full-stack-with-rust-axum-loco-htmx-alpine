use loco_rs::{
    controller::views::{engines::TeraView, ViewEngine},
    prelude::*,
};

use crate::views;

pub fn routes() -> Routes {
    Routes::new()
        .prefix("")
        .add("/", get(index))
}

async fn index(ViewEngine(v): ViewEngine<TeraView>) -> Result<impl IntoResponse> {
    views::home::index(v)
}
