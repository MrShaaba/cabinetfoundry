use cutledger::polygon::*;
fn request() -> NestRequest {
    serde_json::from_str(include_str!("../examples/polygons.json")).unwrap()
}
#[test]
fn rotated_l_shape_roundtrip() {
    let r = request();
    let p = nest(&r).unwrap();
    assert_eq!(p.placements[0].rotation, 90);
    assert_eq!(p.part_area_twice, 12);
    assert_eq!(p.unused_area_twice, 12);
    verify_nest(
        &r,
        &serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap(),
    )
    .unwrap();
}
#[test]
fn grain_and_rotation_cannot_be_faked() {
    let mut r = request();
    r.parts[0].allowed_rotations = vec![0];
    assert!(nest(&r).is_err());
    r = request();
    r.grain = Some("x".into());
    assert!(nest(&r).is_err());
    let mut p = nest(&request()).unwrap();
    p.placements[0].rotation = 0;
    assert!(verify_nest(&request(), &p).is_err());
}
#[test]
fn reject_self_intersections_and_extreme_coordinates() {
    let mut r = request();
    r.parts[0].vertices = vec![
        Point { x: 0, y: 0 },
        Point { x: 4, y: 4 },
        Point { x: 0, y: 4 },
        Point { x: 4, y: 0 },
    ];
    assert!(nest(&r).is_err());
    r.parts[0].vertices[0].x = i64::MAX;
    assert!(nest(&r).is_err());
}
#[test]
fn independent_checker_catches_overlap_and_allows_touching() {
    let mut r = request();
    r.stock.width = 6;
    r.parts.push(r.parts[0].clone());
    r.parts[1].id = "second".into();
    let mut p = nest(&r).unwrap();
    verify_nest(&r, &p).unwrap();
    p.placements[1].x = p.placements[0].x;
    p.placements[1].y = p.placements[0].y;
    p.placements[1].vertices = p.placements[0].vertices.clone();
    assert!(verify_nest(&r, &p).unwrap_err().contains("overlapping"));
}
#[test]
fn rejects_out_of_bounds_and_area_tampering() {
    let r = request();
    let mut p = nest(&r).unwrap();
    p.unused_area_twice += 1;
    assert!(verify_nest(&r, &p).is_err());
    p = nest(&r).unwrap();
    p.placements[0].x = i64::MAX;
    assert!(verify_nest(&r, &p).is_err());
}
#[test]
fn orientation_independent_and_concave_geometry() {
    let mut r = request();
    r.parts[0].vertices.reverse();
    let p = nest(&r).unwrap();
    verify_nest(&r, &p).unwrap();
    assert_eq!(p.part_area_twice, 12);
}

#[test]
fn verifier_checks_concave_interiors_not_bounding_boxes() {
    let r: NestRequest=serde_json::from_str(r#"{"units":"mm","stock":{"id":"S","width":4,"height":4},"grain":null,"parts":[{"id":"L","vertices":[{"x":0,"y":0},{"x":4,"y":0},{"x":4,"y":1},{"x":1,"y":1},{"x":1,"y":4},{"x":0,"y":4}],"allowed_rotations":[0],"grain":null},{"id":"square","vertices":[{"x":0,"y":0},{"x":3,"y":0},{"x":3,"y":3},{"x":0,"y":3}],"allowed_rotations":[0],"grain":null}]}"#).unwrap();
    assert!(nest(&r).is_err()); // documented conservative search misses this feasible interlock
    let p = NestPlan {
        schema_version: 2,
        algorithm: "bounding-box-first-fit-quarter-turns".into(),
        part_area_twice: 32,
        unused_area_twice: 0,
        placements: vec![
            Placement {
                id: "L".into(),
                rotation: 0,
                x: 0,
                y: 0,
                vertices: r.parts[0].vertices.clone(),
            },
            Placement {
                id: "square".into(),
                rotation: 0,
                x: 1,
                y: 1,
                vertices: r.parts[1]
                    .vertices
                    .iter()
                    .map(|p| Point {
                        x: p.x + 1,
                        y: p.y + 1,
                    })
                    .collect(),
            },
        ],
    };
    verify_nest(&r, &p).unwrap();
}

#[test]
fn cli_refuses_existing_output_and_invalid_requests() {
    use std::{
        fs,
        process::Command,
        time::{SystemTime, UNIX_EPOCH},
    };
    let dir = std::env::temp_dir().join(format!(
        "cutledger-test-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let input = dir.join("input.json");
    let output = dir.join("out.json");
    fs::write(&input, serde_json::to_vec(&request()).unwrap()).unwrap();
    fs::write(&output, "preserve me").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_cutledger"))
        .arg("nest")
        .arg(&input)
        .arg(&output)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert_eq!(fs::read_to_string(&output).unwrap(), "preserve me");
    fs::remove_file(&output).unwrap();
    let mut r = request();
    r.parts[0].allowed_rotations = vec![0];
    fs::write(&input, serde_json::to_vec(&r).unwrap()).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_cutledger"))
        .arg("nest")
        .arg(&input)
        .arg(&output)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(!output.exists());
    fs::remove_dir_all(dir).unwrap();
}
