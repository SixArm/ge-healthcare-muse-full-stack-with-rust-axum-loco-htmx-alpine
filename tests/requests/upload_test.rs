use assertables::*;
use axum_test::multipart::{MultipartForm, Part};
use ge_healthcare_muse_full_stack_with_rust_axum_loco_htmx_alpine::app::App;
use loco_rs::testing::prelude::*;

#[tokio::test]
async fn test_upload_valid_muse_xml() {
    request::<App, _, _>(|server, _ctx| async move {
        let xml = std::fs::read("fixtures/sample_muse.xml").unwrap();
        let part = Part::bytes(xml)
            .file_name("sample_muse.xml")
            .mime_type("application/xml");
        let form = MultipartForm::new().add_part("file", part);

        let response = server.post("/upload").multipart(form).await;

        assert_eq!(response.status_code(), 200);
        let body_str = response.text();
        assert_contains!(body_str, "Doe");
        assert_contains!(body_str, "ECG-2026-001");
        assert_contains!(body_str, "72");
    })
    .await;
}

#[tokio::test]
async fn test_upload_empty_file() {
    request::<App, _, _>(|server, _ctx| async move {
        let part = Part::bytes(vec![])
            .file_name("empty.xml")
            .mime_type("application/xml");
        let form = MultipartForm::new().add_part("file", part);

        let response = server.post("/upload").multipart(form).await;

        let body_str = response.text();
        assert_contains!(body_str, "empty");
    })
    .await;
}

#[tokio::test]
async fn test_upload_invalid_xml() {
    request::<App, _, _>(|server, _ctx| async move {
        let part = Part::bytes(b"this is not xml at all".as_slice())
            .file_name("garbage.xml")
            .mime_type("application/xml");
        let form = MultipartForm::new().add_part("file", part);

        let response = server.post("/upload").multipart(form).await;

        let body_str = response.text();
        assert_contains!(body_str, "not a valid");
    })
    .await;
}
