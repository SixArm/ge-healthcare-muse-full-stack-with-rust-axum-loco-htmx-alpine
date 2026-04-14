use loco_rs::prelude::*;

pub fn index(v: impl ViewRenderer) -> Result<impl IntoResponse> {
    format::render().view(&v, "home/index.html", data!({}))
}
