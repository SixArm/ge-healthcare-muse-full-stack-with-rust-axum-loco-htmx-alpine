use loco_rs::prelude::*;
use serde_json::Value;

pub fn results(v: impl ViewRenderer, data: Value) -> Result<Response> {
    format::render().view(&v, "upload/results.html", data)
}

pub fn error(v: impl ViewRenderer, message: &str) -> Result<Response> {
    format::render().view(&v, "upload/error.html", data!({"message": message}))
}
