//! Batches check each operation incrementally and the whole document once
//! before commit; results must match per-step (Begin/Execute) transactions.
use arranger_core::{Command, Geometry, Object, Operation, Service, Style, command::ObjectPatch};

fn object(id: &str, parent: Option<&str>, geometry: Geometry) -> Object {
    Object {
        id: id.into(),
        page_id: "page-1".into(),
        parent_id: parent.map(Into::into),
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
fn rect(id: &str, parent: Option<&str>) -> Operation {
    Operation::ObjectCreate { object: object(id, parent, Geometry::Rect { radius_mm: 0. }) }
}
fn group(id: &str) -> Operation {
    Operation::ObjectCreate { object: object(id, None, Geometry::Group) }
}
fn service() -> Service {
    let service = Service::new();
    service
        .command(Command::DocumentNew { document_id: "doc".into(), width_mm: 100., height_mm: 100., unit: "mm".into() })
        .unwrap();
    service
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
fn stepwise(service: &Service, operations: Vec<Operation>) -> arranger_core::Result<serde_json::Value> {
    let revision = service.snapshot("doc")?.revision;
    let begun = service.command(Command::Begin {
        document_id: "doc".into(),
        expected_revision: revision,
        unit: "mm".into(),
        lease_ms: 60_000,
    })?;
    let token = begun["transaction_id"].as_str().unwrap().to_owned();
    for operation in operations {
        service.command(Command::Execute { document_id: "doc".into(), transaction_id: token.clone(), operation })?;
    }
    service.command(Command::Commit { document_id: "doc".into(), transaction_id: token })
}
fn reparent(id: &str, parent: &str) -> Operation {
    Operation::ObjectReparent { object_id: id.into(), parent_id: Some(parent.into()) }
}

#[test]
fn batch_and_stepwise_transactions_produce_the_same_document() {
    let operations = || {
        let mut ops = vec![group("g")];
        for k in 0..50 {
            ops.push(rect(&format!("r{k}"), (k % 3 == 0).then_some("g")));
        }
        ops.push(Operation::ObjectUpdate {
            object_id: "r7".into(),
            patch: ObjectPatch { x_mm: Some(42.), ..Default::default() },
        });
        ops.push(Operation::ObjectDelete { object_id: "r8".into() });
        ops.push(reparent("r1", "g"));
        ops
    };
    let (a, b) = (service(), service());
    let ra = batch(&a, operations()).unwrap();
    let rb = stepwise(&b, operations()).unwrap();
    assert_eq!(ra["changed"], rb["changed"]);
    assert_eq!(ra["warnings"], rb["warnings"]);
    assert_eq!(a.snapshot("doc").unwrap().document.hash(), b.snapshot("doc").unwrap().document.hash());
}

#[test]
fn a_group_cycle_is_still_rejected_at_the_failing_operation() {
    let s = service();
    let before = s.snapshot("doc").unwrap();
    let error = batch(&s, vec![group("a"), group("b"), reparent("a", "b"), reparent("b", "a"), rect("late", None)])
        .unwrap_err();
    assert_eq!(error.code, "CYCLIC_GROUP");
    assert_eq!(error.failed_operation, Some(4)); // 1-based
    assert_eq!(error.rolled_back, Some(true));
    let after = s.snapshot("doc").unwrap();
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.document.hash(), before.document.hash());
}

#[test]
fn invalid_effects_on_unchanged_objects_roll_back_the_whole_batch() {
    let s = service();
    batch(&s, vec![rect("keep", None)]).unwrap();
    let before = s.snapshot("doc").unwrap();
    // Turning the group into a rectangle leaves its unchanged child with a
    // non-group parent. Only the batch-end check sees the child.
    let ops = || {
        vec![
            group("g"),
            rect("child", Some("g")),
            Operation::ObjectUpdate {
                object_id: "g".into(),
                patch: ObjectPatch { geometry: Some(Geometry::Rect { radius_mm: 0. }), ..Default::default() },
            },
        ]
    };
    let stepped = stepwise(&s, ops()).unwrap_err();
    let error = batch(&s, ops()).unwrap_err();
    assert_eq!(error.code, stepped.code);
    assert_eq!(error.rolled_back, Some(true));
    assert_eq!(error.failed_operation, None);
    let after = s.snapshot("doc").unwrap();
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.document.hash(), before.document.hash());
    // The session is usable again.
    batch(&s, vec![rect("next", None)]).unwrap();
}

#[test]
fn duplicate_ids_in_one_batch_are_rejected() {
    let s = service();
    let error = batch(&s, vec![rect("same", None), rect("same", None)]).unwrap_err();
    assert_eq!(error.code, "DUPLICATE_ID");
    assert_eq!(error.rolled_back, Some(true));
    assert!(s.snapshot("doc").unwrap().document.objects.is_empty());
}
