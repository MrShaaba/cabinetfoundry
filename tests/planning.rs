use cutledger::*;
fn example() -> Request {
    serde_json::from_str(include_str!("../docs/synthetic-example.json")).unwrap()
}
#[test]
fn conservation_roundtrip() {
    let r = example();
    let p = plan(&r).unwrap();
    assert_eq!(p.part_area, 160000);
    assert_eq!(p.part_area + p.waste_area + p.offcut_area, 600000);
    let q: Plan = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    verify(&r, &q).unwrap();
}
#[test]
fn rejects_corrupted_overlap() {
    let r = example();
    let mut p = plan(&r).unwrap();
    p.placements[1].x = p.placements[0].x;
    p.placements[1].y = p.placements[0].y;
    assert!(verify(&r, &p).is_err());
}
#[test]
fn impossible_does_not_mutate() {
    let mut r = example();
    r.parts[1].width = 2000;
    let before = serde_json::to_string(&r).unwrap();
    assert!(plan(&r).is_err());
    assert_eq!(before, serde_json::to_string(&r).unwrap());
}
#[test]
fn invalid_and_duplicate() {
    let mut r = example();
    r.parts[0].width = 0;
    assert!(plan(&r).is_err());
    let mut r = example();
    r.parts[1].id = r.parts[0].id.clone();
    assert!(plan(&r).is_err());
}
#[test]
fn exact_fit_and_zero_kerf() {
    let mut r = example();
    r.parts = vec![Part {
        id: "P".into(),
        width: 1000,
        height: 600,
    }];
    let p = plan(&r).unwrap();
    assert!(p.cuts.is_empty());
    assert!(p.offcuts.is_empty());
    r = example();
    r.kerf = 0;
    verify(&r, &plan(&r).unwrap()).unwrap();
}
#[test]
fn kerf_cannot_fit() {
    let mut r = example();
    r.parts = vec![Part {
        id: "P".into(),
        width: 999,
        height: 600,
    }];
    assert!(plan(&r).is_err());
}
#[test]
fn generated_partitions() {
    for width in 10..35 {
        for height in 10..35 {
            let r = Request {
                units: "mm".into(),
                stock: Stock {
                    id: "S".into(),
                    width,
                    height,
                },
                parts: vec![Part {
                    id: "P".into(),
                    width: width / 2,
                    height: height / 2,
                }],
                kerf: 1,
                rotation: false,
            };
            verify(&r, &plan(&r).unwrap()).unwrap();
        }
    }
}

#[test]
fn missing_cut_rejected() {
    let r = example();
    let mut p = plan(&r).unwrap();
    p.cuts.remove(0);
    assert!(verify(&r, &p).is_err());
}
#[test]
fn forged_cut_parent_rejected() {
    let r = example();
    let mut p = plan(&r).unwrap();
    p.cuts[0].parent.height -= 1;
    assert!(verify(&r, &p).is_err());
}

#[test]
fn malicious_plan_dimensions_are_rejected() {
    let r = example();
    let mut p = plan(&r).unwrap();
    p.cuts[0].removed.width = u64::MAX;
    p.cuts[0].removed.height = u64::MAX;
    assert!(verify(&r, &p).is_err());
}

#[test]
fn reserved_identifiers_fail_at_input() {
    let mut r = example();
    r.parts[0].id = "kerf:1".into();
    assert!(plan(&r).unwrap_err().contains("colon is reserved"));
}
#[test]
fn maximum_input_id_produces_valid_offcuts() {
    let mut r = example();
    r.stock.id = "s".repeat(64);
    verify(&r, &plan(&r).unwrap()).unwrap();
    r.stock.id = "s".repeat(65);
    assert!(plan(&r).is_err());
}
