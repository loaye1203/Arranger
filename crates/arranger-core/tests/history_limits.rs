//! Commit-path resource sharing and bounded undo history.
use arranger_core::{
    Command, Geometry, Object, Operation, Resource, Service, Style, command::ObjectPatch, engine::UNDO_LIMIT, resource,
};
use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};
use std::sync::Arc;

fn png(side: u32, seed: u8) -> Vec<u8> {
    let raw: Vec<u8> = (0..side * side * 3).map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed)).collect();
    let mut out = vec![];
    PngEncoder::new(&mut out).write_image(&raw, side, side, ExtendedColorType::Rgb8).unwrap();
    out
}
fn object(id: &str, geometry: Geometry) -> Object {
    Object {
        id: id.into(),
        page_id: "page-1".into(),
        parent_id: None,
        x_mm: 10.,
        y_mm: 10.,
        width_mm: 20.,
        height_mm: 20.,
        transform: [1., 0., 0., 1., 0., 0.],
        style: Style::default(),
        visible: true,
        locked: false,
        clip: None,
        geometry,
    }
}
fn batch(service: &Service, operations: Vec<Operation>) -> arranger_core::Result<serde_json::Value> {
    let revision = service.snapshot("doc")?.revision;
    service.command(Command::Batch {
        document_id: "doc".into(),
        expected_revision: revision,
        unit: "mm".into(),
        operations,
    })
}
fn moved(x: f64) -> Operation {
    Operation::ObjectUpdate { object_id: "rect".into(), patch: ObjectPatch { x_mm: Some(x), ..Default::default() } }
}
fn service() -> Service {
    let service = Service::new();
    service
        .command(Command::DocumentNew { document_id: "doc".into(), width_mm: 100., height_mm: 100., unit: "mm".into() })
        .unwrap();
    batch(&service, vec![Operation::ObjectCreate { object: object("rect", Geometry::Rect { radius_mm: 0. }) }])
        .unwrap();
    service
}

#[test]
fn undo_history_is_bounded_and_drops_oldest_steps() {
    let service = service();
    for k in 0..UNDO_LIMIT + 5 {
        batch(&service, vec![moved(k as f64)]).unwrap();
    }
    let snap = service.snapshot("doc").unwrap();
    assert_eq!(snap.undo_depth, UNDO_LIMIT);
    for _ in 0..UNDO_LIMIT {
        let revision = service.snapshot("doc").unwrap().revision;
        service.command(Command::Undo { document_id: "doc".into(), expected_revision: revision }).unwrap();
    }
    let oldest = service.snapshot("doc").unwrap();
    // The 6 oldest of 106 committed states were dropped: x of the 5th move remains.
    assert_eq!(oldest.document.object("rect").unwrap().x_mm, 4.);
    let error =
        service.command(Command::Undo { document_id: "doc".into(), expected_revision: oldest.revision }).unwrap_err();
    assert_eq!(error.code, "NOTHING_TO_UNDO");
    assert_eq!(oldest.redo_depth, UNDO_LIMIT);
    // Restored states keep their original hash identity.
    assert_eq!(oldest.document.hash(), oldest.document_hash);
}

#[test]
fn edits_share_image_bytes_across_history() {
    let service = service();
    let resource = Resource::image(&png(64, 7)).unwrap();
    batch(
        &service,
        vec![
            Operation::ResourcePut { resource_id: "photo".into(), resource },
            Operation::ObjectCreate {
                object: object(
                    "img",
                    Geometry::Image { resource_id: "photo".into(), clip_mm: None, fit: Default::default() },
                ),
            },
        ],
    )
    .unwrap();
    let before = service.snapshot("doc").unwrap();
    for k in 0..10 {
        batch(&service, vec![moved(k as f64)]).unwrap();
    }
    let after = service.snapshot("doc").unwrap();
    assert!(Arc::ptr_eq(
        &before.document.resources["photo"].data_base64,
        &after.document.resources["photo"].data_base64
    ));
    assert_eq!(after.document.hash(), after.document_hash);
}

#[test]
fn verified_bytes_never_vouch_for_a_different_digest_or_mime() {
    let good = Resource::image(&png(16, 3)).unwrap();
    resource::validate(&good).unwrap();
    // Same shared allocation, but altered metadata: must be fully rechecked.
    let mut wrong_hash = good.clone();
    wrong_hash.sha256 = "0".repeat(64);
    assert_eq!(resource::validate(&wrong_hash).err().unwrap().code, "INVALID_RESOURCE");
    let mut wrong_mime = good.clone();
    wrong_mime.mime = "image/jpeg".into();
    assert_eq!(resource::validate(&wrong_mime).err().unwrap().code, "INVALID_RESOURCE");
    // Replacing the bytes creates a new allocation that is checked again.
    let mut replaced = good.clone();
    replaced.data_base64 = "broken base64".into();
    assert_eq!(resource::validate(&replaced).err().unwrap().code, "INVALID_RESOURCE");
    // The original stays valid; repeated checks hit the shared fast path.
    for _ in 0..3 {
        resource::validate(&good).unwrap();
    }
}
