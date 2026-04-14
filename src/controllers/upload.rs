use axum::extract::Multipart;
use loco_rs::{
    controller::views::{engines::TeraView, ViewEngine},
    prelude::*,
};

use crate::muse;
use crate::views;

const MAX_FILE_SIZE: usize = 10 * 1024 * 1024; // 10 MB

pub fn routes() -> Routes {
    Routes::new()
        .prefix("upload")
        .add("/", post(handle_upload))
}

async fn handle_upload(
    ViewEngine(v): ViewEngine<TeraView>,
    mut multipart: Multipart,
) -> Result<Response> {
    // Extract file bytes from multipart
    let mut file_bytes: Option<Vec<u8>> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| Error::Message(e.to_string()))?
    {
        if field.name() == Some("file") {
            let data = field
                .bytes()
                .await
                .map_err(|e| Error::Message(e.to_string()))?;
            file_bytes = Some(data.to_vec());
            break;
        }
    }

    let bytes = match file_bytes {
        Some(b) => b,
        None => {
            return views::upload::error(
                v,
                "No file was uploaded. Please select a MUSE XML file.",
            )
        }
    };

    // Validation 1: non-empty
    if bytes.is_empty() {
        return views::upload::error(v, "File is empty. Please select a MUSE XML file.");
    }

    // Validation 2: size limit
    if bytes.len() > MAX_FILE_SIZE {
        return views::upload::error(
            v,
            &format!(
                "File exceeds {} MB limit. Your file is {:.1} MB.",
                MAX_FILE_SIZE / (1024 * 1024),
                bytes.len() as f64 / (1024.0 * 1024.0)
            ),
        );
    }

    // Validation 3: parse UTF-8
    let xml = match String::from_utf8(bytes) {
        Ok(s) => s,
        Err(_) => {
            return views::upload::error(
                v,
                "File is not valid UTF-8 text. Please upload a MUSE XML file.",
            );
        }
    };

    // Validation 4: parse MUSE XML
    let context = match muse::parse_and_build_context(&xml) {
        Ok(ctx) => ctx,
        Err(e) => {
            return views::upload::error(
                v,
                &format!("File is not a valid GE MUSE XML file. {e}"),
            );
        }
    };

    views::upload::results(v, context)
}
