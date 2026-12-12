//! Time one large creation batch (rectangles, then texts).
//!   cargo run -p arranger-core --release --locked --offline --example perf_batch [-- big]
use arranger_core::{Command, Geometry, Object, Operation, Service, Style};
use std::time::Instant;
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
fn run(name: &str, ops: Vec<Operation>) {
    let s = Service::new();
    s.command(Command::DocumentNew { document_id: "d".into(), width_mm: 210., height_mm: 297., unit: "mm".into() })
        .unwrap();
    let t = Instant::now();
    s.command(Command::Batch { document_id: "d".into(), expected_revision: 0, unit: "mm".into(), operations: ops })
        .unwrap();
    println!("{name}: {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
}
fn rects(n: usize) -> Vec<Operation> {
    (0..n)
        .map(|i| Operation::ObjectCreate { object: object(&format!("r{i}"), i, Geometry::Rect { radius_mm: 0. }) })
        .collect()
}
fn texts(n: usize) -> Vec<Operation> {
    (0..n)
        .map(|i| Operation::ObjectCreate {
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
        })
        .collect()
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("big") {
        run("20000 rects", rects(20000));
        return;
    }
    run("1000 rects", rects(1000));
    run("3000 rects", rects(3000));
    run("10000 rects", rects(10000));
    run("100 texts", texts(100));
    run("300 texts", texts(300));
    run("1000 texts", texts(1000));
}
