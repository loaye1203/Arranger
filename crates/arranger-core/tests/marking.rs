use arranger_core::Service;
use serde_json::{Value, json};
use std::fs;

fn cmd(s: &Service, v: Value) -> arranger_core::Result<Value> {
    s.command(serde_json::from_value(v).unwrap())
}
fn fixture() -> Service {
    let s = Service::new();
    cmd(&s, json!({"type":"document_new","document_id":"main","width_mm":100,"height_mm":60,"unit":"mm"})).unwrap();
    let mut ops = vec![];
    for (id, geometry) in [
        ("ring", json!({"kind":"path","d":"M0 0H20V10H0Z M5 2H15V8H5Z","fill_rule":"evenodd"})),
        ("open", json!({"kind":"path","d":"M0 0L5 5L10 0"})),
        ("text", json!({"kind":"text","content":"O8","font_family":"Arial","font_size_mm":6})),
        ("curve", json!({"kind":"ellipse"})),
    ] {
        ops.push(json!({"type":"object_create","object":{"id":id,"page_id":"page-1","x_mm":10,"y_mm":10,"width_mm":20,"height_mm":10,"geometry":geometry}}));
    }
    cmd(&s, json!({"type":"batch","document_id":"main","expected_revision":0,"unit":"mm","operations":ops})).unwrap();
    s
}
fn output(s: &Service, name: &str, fmt: &str, ids: Value) -> arranger_core::Result<Vec<u8>> {
    let dir = std::env::temp_dir().join(format!("arranger-marking-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.{fmt}"));
    cmd(
        s,
        json!({"type":"export","format":fmt,"page_id":"page-1","document_id":"main","path":path,"object_ids":ids,"overwrite":true}),
    )?;
    Ok(fs::read(path).unwrap())
}
#[test]
fn pen_lifts_holes_and_page_units() {
    let s = fixture();
    let before = s.snapshot("main").unwrap();
    let bytes = output(&s, "ring", "plt", json!(["ring", "open"])).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        [
            "IN;PA;SP1;",
            "PU400,2000;PD1200,2000;PD1200,1600;PD400,1600;PD400,2000;PU;",
            "PU600,1920;PD1000,1920;PD1000,1680;PD600,1680;PD600,1920;PU;",
            "PU400,2000;PD600,1800;PD800,2000;PU;",
            "SP0;"
        ]
    );
    let after = s.snapshot("main").unwrap();
    assert_eq!(before.document_hash, after.document_hash);
    assert_eq!(before.undo_depth, after.undo_depth);
    assert_eq!(before.revision, after.revision);
}
#[test]
fn wmf_physical_size_records_holes_and_open_toolpath() {
    let bytes = output(&fixture(), "ring", "wmf", json!(["ring", "open"])).unwrap();
    let words: Vec<_> = bytes.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect();
    assert_eq!(&words[..8], &[0xcdd7, 0x9ac6, 0, 0, 0, 2000, 1000, 2540]);
    assert_eq!(words[..11].iter().fold(0, |v, w| v ^ w), 0);
    assert_eq!(&words[11..14], &[1, 9, 0x300]);
    assert_eq!(words[14] as usize + 11, words.len());
    let mut pos = 20;
    let mut largest = 0;
    let mut draws = vec![];
    while pos < words.len() {
        let n = words[pos] as usize;
        assert!(n >= 3);
        largest = largest.max(n);
        let record = &words[pos + 2..pos + n];
        match record[0] {
            0x0538 => {
                assert_eq!(&record[1..4], &[2, 5, 5]);
                draws.push(record[0])
            }
            0x0325 => {
                assert_eq!(record, &[0x0325, 3, 0, 0, 500, 500, 1000, 0]);
                draws.push(record[0])
            }
            0 => assert_eq!(pos + n, words.len()),
            _ => {}
        }
        pos += n;
    }
    assert_eq!(largest, words[17] as usize);
    assert_eq!(draws, [0x0538, 0x0325]);
}
#[test]
fn outline_text_and_curves_and_protect_existing_output() {
    let s = fixture();
    for fmt in ["plt", "wmf"] {
        let text = output(&s, "glyphs", fmt, json!(["text"])).unwrap();
        assert!(text.len() > 250);
        let all = output(&s, "all", fmt, Value::Null).unwrap();
        assert!(all.len() > text.len());
        for ids in [json!([]), json!(["ring", "ring"]), json!(["missing"])] {
            assert!(output(&s, "all", fmt, ids).is_err());
            assert_eq!(
                fs::read(std::env::temp_dir().join(format!("arranger-marking-{}/all.{fmt}", std::process::id())))
                    .unwrap(),
                all
            );
        }
    }
}

#[test]
fn group_selection_transforms_once_and_rejects_transparency() {
    let s = fixture();
    cmd(&s,json!({"type":"batch","document_id":"main","expected_revision":1,"unit":"mm","operations":[
        {"type":"object_create","object":{"id":"group","geometry":{"kind":"group"},"page_id":"page-1","x_mm":3,"y_mm":5,"width_mm":20,"height_mm":10}},
        {"type":"object_create","object":{"id":"child","parent_id":"group","geometry":{"kind":"rect"},"page_id":"page-1","x_mm":2,"y_mm":1,"width_mm":10,"height_mm":5}},
        {"type":"object_create","object":{"id":"alpha","geometry":{"kind":"ellipse"},"page_id":"page-1","width_mm":10,"height_mm":5,"style":{"fill":"#ff0000","stroke":"none","stroke_width_mm":0,"opacity":0.5}}}
    ]})).unwrap();
    let data = output(&s, "group", "plt", json!(["group", "child"])).unwrap();
    let text = String::from_utf8(data).unwrap();
    assert_eq!(text.matches("PU200,2160;").count(), 1);
    assert_eq!(text.matches("PD").count(), 4);
    assert_eq!(output(&s, "alpha", "wmf", Value::Null).unwrap_err().code, "MARKING_UNSUPPORTED");
}

fn styled(geometry: Value, fill: &str, width: f64, transform: [f64; 6], scale: bool) -> Vec<Vec<u16>> {
    let s = Service::new();
    cmd(&s, json!({"type":"document_new","document_id":"main","width_mm":200,"height_mm":100,"unit":"mm"})).unwrap();
    cmd(&s, json!({"type":"batch","document_id":"main","expected_revision":0,"unit":"mm","operations":[
        {"type":"object_create","object":{"id":"sample","geometry":geometry,"page_id":"page-1",
         "x_mm":10,"y_mm":10,"width_mm":40,"height_mm":20,"transform":transform,
         "style":{"fill":fill,"stroke":"#000000","stroke_width_mm":width,"opacity":1,
                  "stroke_scale_with_object":scale}}}
    ]})).unwrap();
    let name = format!("wmf-{}", std::thread::current().name().unwrap().replace(':', "_"));
    let data = output(&s, &name, "wmf", Value::Null).unwrap();
    let words: Vec<_> = data.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
    assert_eq!(words[..11].iter().fold(0, |a, x| a ^ x), 0);
    let mut i = 20;
    let mut records = Vec::new();
    while i < words.len() {
        let n = words[i] as usize + ((words[i + 1] as usize) << 16);
        assert!(n >= 3);
        records.push(words[i + 2..i + n].to_vec());
        i += n;
    }
    records
}

const IDENTITY: [f64; 6] = [1., 0., 0., 1., 0., 0.];

#[test]
fn wmf_white_black_and_closed_pens() {
    for (fill, rgb) in [("#ffffff", [65535, 255]), ("#000000", [0, 0])] {
        for width in [0., 0.0254, 0.0762, 0.1524, 0.25, 0.3527] {
            let r = styled(json!({"kind":"rect"}), fill, width, IDENTITY, true);
            assert!(r.iter().any(|v| v[0] == 0x2fc && v[1] == 0 && v[2..4] == rgb));
            assert_eq!(r.iter().filter(|v| v[0] == 0x324).count(), if width == 0. { 1 } else { 2 });
            assert!(!r.iter().any(|v| v[0] == 0x325));
            if width > 0. {
                let pen = r.iter().find(|v| v[0] == 0x2fa && v[1] == 0).unwrap();
                let extent = r.iter().find(|v| v[0] == 0x20c).unwrap();
                assert!((40. * f64::from(pen[2]) / f64::from(extent[2]) - width).abs() < 0.001);
            }
        }
    }
}

#[test]
fn wmf_one_point_boundary_and_open_caps() {
    let ellipse = styled(json!({"kind":"ellipse"}), "none", 0.3527, IDENTITY, true);
    assert!(ellipse.iter().any(|v| v[0] == 0x324 && v[1] == 129)); // includes closing point
    for width in [0.3528, 0.5, 1.] {
        for (kind, count) in [("rect", 5), ("ellipse", 67)] {
            let r = styled(json!({"kind":kind}), "#ffffff", width, IDENTITY, true);
            let bands = r.iter().find(|v| v[0] == 0x538).unwrap();
            assert_eq!(bands[1], 8);
            assert_eq!(bands[2..10], [count; 8]);
            assert!(!r.iter().any(|v| v[0] == 0x2fa && v[1] == 0));
        }
    }
    let line = json!({"kind":"path","d":"M0 20L40 0"});
    let thin = styled(line.clone(), "none", 0.3527, IDENTITY, true);
    assert!(thin.iter().any(|v| v[0] == 0x325 && v[1] == 2));
    let thick = styled(line, "none", 0.3528, IDENTITY, true);
    assert!(thick.iter().any(|v| v[0] == 0x324 && v[1] == 5));
    assert!(!thick.iter().any(|v| v[0] == 0x325));
}

#[test]
fn wmf_transformed_pen_and_compound_paths() {
    let path = json!({"kind":"path","d":"M0 0H40V20H0Z M5 5H35V15H5Z","fill_rule":"evenodd"});
    let zoom = [2., 0., 0., 2., 0., 0.];
    let fixed = styled(path.clone(), "#ffffff", 0.25, zoom, false);
    assert!(fixed.iter().any(|v| v[0] == 0x538 && v[1] == 2));
    assert_eq!(fixed.iter().filter(|v| v[0] == 0x324).count(), 2);
    for m in [zoom, [1., 0., 0., 0.8, 0., 0.]] {
        let expanded = styled(path.clone(), "#ffffff", 0.25, m, true);
        assert_eq!(expanded.iter().filter(|v| v[0] == 0x538).count(), 2);
        assert!(!expanded.iter().any(|v| v[0] == 0x2fa && v[1] == 0));
    }
}
