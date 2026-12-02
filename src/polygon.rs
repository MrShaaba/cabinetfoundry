//! Bounded integer polygon nesting. Placement is conservative bounding-box first-fit;
//! verification triangulates exact polygons and never calls the search.
use crate::{valid_input_id, Stock};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shape {
    pub id: String,
    pub vertices: Vec<Point>,
    pub allowed_rotations: Vec<u16>,
    pub grain: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NestRequest {
    pub units: String,
    pub stock: Stock,
    pub grain: Option<String>,
    pub parts: Vec<Shape>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placement {
    pub id: String,
    pub rotation: u16,
    pub x: i64,
    pub y: i64,
    pub vertices: Vec<Point>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NestPlan {
    pub schema_version: u32,
    pub algorithm: String,
    pub placements: Vec<Placement>,
    pub part_area_twice: i64,
    pub unused_area_twice: i64,
}
fn cross(a: &Point, b: &Point, c: &Point) -> i128 {
    (b.x - a.x) as i128 * (c.y - a.y) as i128 - (b.y - a.y) as i128 * (c.x - a.x) as i128
}
fn on(a: &Point, b: &Point, p: &Point) -> bool {
    cross(a, b, p) == 0
        && p.x >= a.x.min(b.x)
        && p.x <= a.x.max(b.x)
        && p.y >= a.y.min(b.y)
        && p.y <= a.y.max(b.y)
}
fn intersect(a: &Point, b: &Point, c: &Point, d: &Point) -> bool {
    let (u, v, w, z) = (
        cross(a, b, c),
        cross(a, b, d),
        cross(c, d, a),
        cross(c, d, b),
    );
    (u.signum() != v.signum() && w.signum() != z.signum() && u != 0 && v != 0 && w != 0 && z != 0)
        || on(a, b, c)
        || on(a, b, d)
        || on(c, d, a)
        || on(c, d, b)
}
fn area2(v: &[Point]) -> i64 {
    v.iter()
        .zip(v.iter().cycle().skip(1))
        .take(v.len())
        .map(|(a, b)| a.x * b.y - a.y * b.x)
        .sum::<i64>()
        .abs()
}
fn validate_shape(v: &[Point]) -> Result<(), String> {
    if v.len() < 3
        || v.len() > 128
        || v.iter()
            .any(|p| p.x < 0 || p.y < 0 || p.x > 1000 || p.y > 1000)
    {
        return Err("polygons need 3..128 vertices in 0..1000 mm".into());
    }
    let n = v.len();
    for i in 0..n {
        if cross(&v[i], &v[(i + 1) % n], &v[(i + 2) % n]) == 0 {
            return Err("duplicate or collinear polygon vertices".into());
        }
        for j in i + 1..n {
            if j == i + 1 || (i == 0 && j == n - 1) {
                continue;
            }
            if intersect(&v[i], &v[(i + 1) % n], &v[j], &v[(j + 1) % n]) {
                return Err("self-intersecting polygon".into());
            }
        }
    }
    if area2(v) == 0 {
        return Err("zero area polygon".into());
    }
    Ok(())
}
fn grain(g: &Option<String>) -> Result<(), String> {
    if g.as_deref().is_some_and(|s| s != "x" && s != "y") {
        Err("grain must be x, y or null".into())
    } else {
        Ok(())
    }
}
fn validate(r: &NestRequest) -> Result<(), String> {
    if r.units != "mm"
        || r.stock.width == 0
        || r.stock.height == 0
        || r.stock.width > 1000
        || r.stock.height > 1000
        || !valid_input_id(&r.stock.id)
        || r.parts.is_empty()
        || r.parts.len() > 100
    {
        return Err("nesting requires mm, stock sides 1..1000, and 1..100 parts".into());
    }
    grain(&r.grain)?;
    let mut ids = BTreeSet::new();
    ids.insert(&r.stock.id);
    for p in &r.parts {
        if !valid_input_id(&p.id) || !ids.insert(&p.id) {
            return Err("invalid or duplicate part ID".into());
        }
        validate_shape(&p.vertices)?;
        grain(&p.grain)?;
        if p.grain.is_some() && r.grain.is_none() {
            return Err("part grain requires stock grain".into());
        }
        if p.allowed_rotations.is_empty()
            || p.allowed_rotations
                .iter()
                .any(|v| ![0, 90, 180, 270].contains(v))
        {
            return Err("allowed_rotations must contain quarter turns".into());
        }
    }
    Ok(())
}
fn permitted(p: &Shape, r: &NestRequest, angle: u16) -> bool {
    p.allowed_rotations.contains(&angle)
        && match (&p.grain, &r.grain) {
            (Some(a), Some(b)) => {
                if angle % 180 == 0 {
                    a == b
                } else {
                    a != b
                }
            }
            _ => true,
        }
}
fn rotated(p: &Shape, angle: u16, x: i64, y: i64) -> Vec<Point> {
    let mut v: Vec<Point> = p
        .vertices
        .iter()
        .map(|p| match angle {
            0 => p.clone(),
            90 => Point { x: -p.y, y: p.x },
            180 => Point { x: -p.x, y: -p.y },
            _ => Point { x: p.y, y: -p.x },
        })
        .collect();
    let minx = v.iter().map(|p| p.x).min().unwrap();
    let miny = v.iter().map(|p| p.y).min().unwrap();
    for p in &mut v {
        p.x += x - minx;
        p.y += y - miny;
    }
    v
}
fn bounds(v: &[Point]) -> (i64, i64, i64, i64) {
    (
        v.iter().map(|p| p.x).min().unwrap(),
        v.iter().map(|p| p.y).min().unwrap(),
        v.iter().map(|p| p.x).max().unwrap(),
        v.iter().map(|p| p.y).max().unwrap(),
    )
}
pub fn nest(r: &NestRequest) -> Result<NestPlan, String> {
    validate(r)?;
    let mut placed: Vec<Placement> = vec![];
    for p in &r.parts {
        let mut result = None;
        let mut xs = vec![0];
        let mut ys = vec![0];
        for q in &placed {
            let (_, _, x, y) = bounds(&q.vertices);
            xs.push(x);
            ys.push(y);
        }
        xs.sort();
        xs.dedup();
        ys.sort();
        ys.dedup();
        'search: for y in &ys {
            for x in &xs {
                let mut rotations = p.allowed_rotations.clone();
                rotations.sort();
                rotations.dedup();
                for angle in rotations {
                    if !permitted(p, r, angle) {
                        continue;
                    }
                    let v = rotated(p, angle, *x, *y);
                    let (a, b, c, d) = bounds(&v);
                    if c > r.stock.width as i64 || d > r.stock.height as i64 {
                        continue;
                    }
                    if placed.iter().any(|q| {
                        let (e, f, g, h) = bounds(&q.vertices);
                        a < g && e < c && b < h && f < d
                    }) {
                        continue;
                    }
                    result = Some(Placement {
                        id: p.id.clone(),
                        rotation: angle,
                        x: *x,
                        y: *y,
                        vertices: v,
                    });
                    break 'search;
                }
            }
        }
        placed.push(result.ok_or_else(|| {
            format!(
                "no conservative placement for {}; not a proof of infeasibility",
                p.id
            )
        })?);
    }
    let parts = r.parts.iter().map(|p| area2(&p.vertices)).sum();
    let output = NestPlan {
        schema_version: 2,
        algorithm: "bounding-box-first-fit-quarter-turns".into(),
        placements: placed,
        part_area_twice: parts,
        unused_area_twice: 2 * (r.stock.width * r.stock.height) as i64 - parts,
    };
    verify_nest(r, &output)?;
    Ok(output)
}
fn in_triangle(p: &Point, a: &Point, b: &Point, c: &Point) -> bool {
    let v = [cross(a, b, p), cross(b, c, p), cross(c, a, p)];
    v.iter().all(|v| *v >= 0) || v.iter().all(|v| *v <= 0)
}
fn triangles(v: &[Point]) -> Result<Vec<[Point; 3]>, String> {
    let mut ids: Vec<usize> = (0..v.len()).collect();
    let signed: i64 = v
        .iter()
        .zip(v.iter().cycle().skip(1))
        .take(v.len())
        .map(|(a, b)| a.x * b.y - a.y * b.x)
        .sum();
    if signed < 0 {
        ids.reverse();
    }
    let mut out = vec![];
    while ids.len() > 3 {
        let mut ear = None;
        for j in 0..ids.len() {
            let (a, b, c) = (
                ids[(j + ids.len() - 1) % ids.len()],
                ids[j],
                ids[(j + 1) % ids.len()],
            );
            if cross(&v[a], &v[b], &v[c]) <= 0 {
                continue;
            }
            if ids
                .iter()
                .any(|i| *i != a && *i != b && *i != c && in_triangle(&v[*i], &v[a], &v[b], &v[c]))
            {
                continue;
            }
            out.push([v[a].clone(), v[b].clone(), v[c].clone()]);
            ear = Some(j);
            break;
        }
        ids.remove(ear.ok_or("cannot triangulate polygon")?);
    }
    out.push([v[ids[0]].clone(), v[ids[1]].clone(), v[ids[2]].clone()]);
    Ok(out)
}
fn triangle_overlap(a: &[Point; 3], b: &[Point; 3]) -> bool {
    for t in [a, b] {
        for i in 0..3 {
            let p = &t[i];
            let q = &t[(i + 1) % 3];
            let project =
                |v: &Point| (q.y - p.y) as i128 * v.x as i128 - (q.x - p.x) as i128 * v.y as i128;
            let aa = a.map(|ref v| project(v));
            let bb = b.map(|ref v| project(v));
            if aa.iter().max().unwrap() <= bb.iter().min().unwrap()
                || bb.iter().max().unwrap() <= aa.iter().min().unwrap()
            {
                return false;
            }
        }
    }
    true
}
pub fn verify_nest(r: &NestRequest, p: &NestPlan) -> Result<(), String> {
    validate(r)?;
    if p.schema_version != 2 || p.placements.len() != r.parts.len() {
        return Err("incorrect schema or part count".into());
    }
    let mut seen = BTreeSet::new();
    let mut all: Vec<[Point; 3]> = vec![];
    for q in &p.placements {
        let part = r
            .parts
            .iter()
            .find(|p| p.id == q.id)
            .ok_or("unexpected part")?;
        if !seen.insert(&q.id)
            || !permitted(part, r, q.rotation)
            || q.x < 0
            || q.y < 0
            || q.x > r.stock.width as i64
            || q.y > r.stock.height as i64
            || q.vertices != rotated(part, q.rotation, q.x, q.y)
        {
            return Err("invalid placement, geometry or grain rotation".into());
        }
        if q.vertices.iter().any(|v| {
            v.x < 0 || v.y < 0 || v.x > r.stock.width as i64 || v.y > r.stock.height as i64
        }) {
            return Err("polygon outside stock".into());
        }
        let tris = triangles(&q.vertices)?;
        if tris
            .iter()
            .any(|a| all.iter().any(|b| triangle_overlap(a, b)))
        {
            return Err("overlapping polygon interiors".into());
        }
        all.extend(tris);
    }
    let area = r.parts.iter().map(|p| area2(&p.vertices)).sum::<i64>();
    if p.part_area_twice != area
        || p.unused_area_twice != 2 * (r.stock.width * r.stock.height) as i64 - area
    {
        return Err("area accounting mismatch".into());
    }
    Ok(())
}
