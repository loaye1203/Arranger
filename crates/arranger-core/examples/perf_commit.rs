//! Commit-path benchmark: single-object batch latency, undo latency and
//! resident memory growth across document sizes, with and without a large
//! embedded photo-like image. Synthetic, reproducible input; no files written.
//!
//! cargo run -p arranger-core --release --example perf_commit [-- edits]
use arranger_core::{Command, Document, Geometry, Object, Operation, Resource, Service, Style, command::ObjectPatch};
use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};
use std::time::Instant;

fn rss_mib() -> f64 {
    let out = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .expect("ps");
    String::from_utf8_lossy(&out.stdout).trim().parse::<f64>().unwrap_or(0.) / 1024.
}

fn object(id: &str, i: usize, geometry: Geometry) -> Object {
    Object {
        id: id.into(),
        page_id: "page-1".into(),
        parent_id: None,
        x_mm: (i % 60) as f64 * 3.,
        y_mm: (i / 60) as f64 * 3.,
        width_mm: 2.,
        height_mm: 2.,
        transform: [1., 0., 0., 1., 0., 0.],
        style: Style::default(),
        visible: true,
        locked: false,
        clip: None,
        geometry,
    }
}

/// Deterministic noise compresses poorly, like a photograph.
fn photo_png(side: u32) -> Vec<u8> {
    let mut state = 0x2545_f491_u32;
    let raw: Vec<u8> = (0..side * side * 3)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state as u8
        })
        .collect();
    let mut png = vec![];
    PngEncoder::new(&mut png).write_image(&raw, side, side, ExtendedColorType::Rgb8).unwrap();
    png
}

fn batch(service: &Service, operations: Vec<Operation>) {
    let revision = service.snapshot("doc").unwrap().revision;
    service
        .command(Command::Batch {
            document_id: "doc".into(),
            expected_revision: revision,
            unit: "mm".into(),
            operations,
        })
        .unwrap();
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn scenario(name: &str, objects: usize, texts: usize, image: Option<&Resource>, edits: usize) {
    let service = Service::new();
    service
        .command(Command::DocumentNew { document_id: "doc".into(), width_mm: 210., height_mm: 297., unit: "mm".into() })
        .unwrap();
    let mut ops: Vec<Operation> = (0..objects)
        .map(|i| Operation::ObjectCreate { object: object(&format!("r{i}"), i, Geometry::Rect { radius_mm: 0. }) })
        .collect();
    ops.extend((0..texts).map(|i| Operation::ObjectCreate {
        object: object(
            &format!("t{i}"),
            i,
            Geometry::Text {
                content: format!("Label {i} 标签"),
                font_family: "sans-serif".into(),
                font_size_mm: 3.,
                text_path: None,
                layout: Default::default(),
            },
        ),
    }));
    if let Some(resource) = image {
        ops.push(Operation::ResourcePut { resource_id: "photo".into(), resource: resource.clone() });
        ops.push(Operation::ObjectCreate {
            object: object(
                "img",
                0,
                Geometry::Image { resource_id: "photo".into(), clip_mm: None, fit: Default::default() },
            ),
        });
    }
    let start = Instant::now();
    batch(&service, ops);
    let setup = start.elapsed().as_secs_f64() * 1e3;
    let before = rss_mib();
    let mut commit = vec![];
    for k in 0..edits {
        let start = Instant::now();
        batch(
            &service,
            vec![Operation::ObjectUpdate {
                object_id: format!("r{}", k % objects),
                patch: ObjectPatch { x_mm: Some(k as f64 * 0.01), ..Default::default() },
            }],
        );
        commit.push(start.elapsed().as_secs_f64() * 1e3);
    }
    let after = rss_mib();
    let mut undo = vec![];
    for _ in 0..edits.min(20) {
        let revision = service.snapshot("doc").unwrap().revision;
        let start = Instant::now();
        service.command(Command::Undo { document_id: "doc".into(), expected_revision: revision }).unwrap();
        undo.push(start.elapsed().as_secs_f64() * 1e3);
    }
    let doc: std::sync::Arc<Document> = service.snapshot("doc").unwrap().document;
    let start = Instant::now();
    let _ = doc.hash();
    let hash_ms = start.elapsed().as_secs_f64() * 1e3;
    let start = Instant::now();
    doc.validate().unwrap();
    let validate_ms = start.elapsed().as_secs_f64() * 1e3;
    eprintln!("{name}: hash {hash_ms:.2} ms, validate {validate_ms:.2} ms");
    println!(
        "{{\"scenario\":\"{name}\",\"objects\":{},\"edits\":{edits},\"setup_batch_ms\":{setup:.1},\"commit_median_ms\":{:.3},\"undo_median_ms\":{:.3},\"rss_before_mib\":{before:.1},\"rss_after_mib\":{after:.1},\"rss_growth_mib\":{:.1}}}",
        doc.objects.len(),
        median(commit),
        median(undo),
        after - before
    );
}

fn main() {
    let edits = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(100);
    let photo = Resource::image(&photo_png(1600)).unwrap();
    eprintln!("photo PNG: {:.2} MiB encoded", photo_bytes(&photo) as f64 / 1048576.);
    scenario("300-objects", 300, 30, None, edits);
    scenario("3000-objects", 3000, 300, None, edits);
    scenario("300-objects+photo", 300, 30, Some(&photo), edits);
    scenario("3000-objects+photo", 3000, 300, Some(&photo), edits);
}

fn photo_bytes(r: &Resource) -> usize {
    r.data_base64.len() / 4 * 3
}
