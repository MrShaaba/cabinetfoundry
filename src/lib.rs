use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stock {
    pub id: String,
    pub width: u64,
    pub height: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Part {
    pub id: String,
    pub width: u64,
    pub height: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Request {
    pub units: String,
    pub stock: Stock,
    pub parts: Vec<Part>,
    pub kerf: u64,
    #[serde(default)]
    pub rotation: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Rect {
    pub id: String,
    pub x: u64,
    pub y: u64,
    pub width: u64,
    pub height: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cut {
    pub axis: String,
    pub parent: Rect,
    pub removed: Rect,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plan {
    pub schema_version: u32,
    pub stock: Stock,
    pub units: String,
    pub kerf: u64,
    pub placements: Vec<Rect>,
    pub cuts: Vec<Cut>,
    pub offcuts: Vec<Rect>,
    pub part_area: u64,
    pub waste_area: u64,
    pub offcut_area: u64,
}
fn valid_id(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 128
}
fn valid_input_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
fn area(r: &Rect) -> u64 {
    r.width * r.height
}
fn overlap(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
}
fn validate_request(r: &Request) -> Result<(), String> {
    if r.units != "mm" || r.rotation {
        return Err("M1 requires units=mm and rotation=false".into());
    }
    if !valid_input_id(&r.stock.id) || r.parts.is_empty() || r.parts.len() > 1000 {
        return Err("Supply a valid 1..64-character stock ID (ASCII letters/digits/underscore/hyphen) and 1..1000 parts".into());
    }
    if r.kerf > 1_000_000 {
        return Err("Kerf is outside supported range".into());
    }
    let mut ids = BTreeSet::new();
    for (id, w, h) in std::iter::once((&r.stock.id, r.stock.width, r.stock.height))
        .chain(r.parts.iter().map(|p| (&p.id, p.width, p.height)))
    {
        if !valid_input_id(id) || !ids.insert(id) {
            return Err("Stock and part IDs must be unique, 1..64 ASCII letters/digits/underscore/hyphen; colon is reserved".into());
        }
        if w == 0 || h == 0 || w > 1_000_000 || h > 1_000_000 {
            return Err("Dimensions must be positive integers <= 1000000 mm".into());
        }
    }
    Ok(())
}
fn fits(size: u64, wanted: u64, kerf: u64) -> bool {
    size == wanted || (size >= wanted && size - wanted >= kerf)
}
/// Stable first-fit horizontal-strip guillotine heuristic. Never modifies the input.
pub fn plan(r: &Request) -> Result<Plan, String> {
    validate_request(r)?;
    let mut free = vec![Rect {
        id: format!("{}:root", r.stock.id),
        x: 0,
        y: 0,
        width: r.stock.width,
        height: r.stock.height,
    }];
    let mut placements = vec![];
    let mut cuts = vec![];
    let mut seq = 0;
    for p in &r.parts {
        let index = free
            .iter()
            .position(|f| fits(f.width, p.width, r.kerf) && fits(f.height, p.height, r.kerf))
            .ok_or_else(|| {
                format!(
                    "No feasible first-fit placement for {}; inventory is unchanged",
                    p.id
                )
            })?;
        let f = free.remove(index);
        let mut strip = f.clone();
        strip.height = p.height;
        if f.height > p.height {
            seq += 1;
            cuts.push(Cut {
                axis: "horizontal".into(),
                parent: f.clone(),
                removed: Rect {
                    id: format!("kerf:{seq}"),
                    x: f.x,
                    y: f.y + p.height,
                    width: f.width,
                    height: r.kerf,
                },
            });
            let rem = f.height - p.height - r.kerf;
            if rem > 0 {
                free.push(Rect {
                    id: format!("{}:offcut:{seq}", r.stock.id),
                    x: f.x,
                    y: f.y + p.height + r.kerf,
                    width: f.width,
                    height: rem,
                });
            }
        }
        if f.width > p.width {
            seq += 1;
            cuts.push(Cut {
                axis: "vertical".into(),
                parent: strip,
                removed: Rect {
                    id: format!("kerf:{seq}"),
                    x: f.x + p.width,
                    y: f.y,
                    width: r.kerf,
                    height: p.height,
                },
            });
            let rem = f.width - p.width - r.kerf;
            if rem > 0 {
                free.push(Rect {
                    id: format!("{}:offcut:{seq}", r.stock.id),
                    x: f.x + p.width + r.kerf,
                    y: f.y,
                    width: rem,
                    height: p.height,
                });
            }
        }
        placements.push(Rect {
            id: p.id.clone(),
            x: f.x,
            y: f.y,
            width: p.width,
            height: p.height,
        });
    }
    let output = Plan {
        schema_version: 1,
        stock: r.stock.clone(),
        units: r.units.clone(),
        kerf: r.kerf,
        part_area: placements.iter().map(area).sum(),
        waste_area: cuts.iter().map(|c| area(&c.removed)).sum(),
        offcut_area: free.iter().map(area).sum(),
        placements,
        cuts,
        offcuts: free,
    };
    verify(r, &output)?;
    Ok(output)
}
/// Independent geometric partition and requested-parts checker; does not call the planner.
pub fn verify(r: &Request, p: &Plan) -> Result<(), String> {
    validate_request(r)?;
    if p.schema_version != 1
        || p.units != r.units
        || p.kerf != r.kerf
        || p.stock.id != r.stock.id
        || p.stock.width != r.stock.width
        || p.stock.height != r.stock.height
    {
        return Err("Plan metadata differs from request".into());
    }
    if p.placements.len() != r.parts.len() {
        return Err("Incorrect part count".into());
    }
    let mut seen = BTreeSet::new();
    for placed in &p.placements {
        let expected = r
            .parts
            .iter()
            .find(|part| part.id == placed.id)
            .ok_or("Unexpected part")?;
        if !seen.insert(&placed.id)
            || placed.width != expected.width
            || placed.height != expected.height
        {
            return Err("Duplicate part or incorrect dimensions".into());
        }
    }
    let all: Vec<&Rect> = p
        .placements
        .iter()
        .chain(p.offcuts.iter())
        .chain(
            p.cuts
                .iter()
                .map(|c| &c.removed)
                .filter(|r| r.width > 0 && r.height > 0),
        )
        .collect();
    if all.len() > 5000 {
        return Err("Too many plan regions".into());
    }
    let mut region_ids = BTreeSet::new();
    for (i, a) in all.iter().enumerate() {
        if !valid_id(&a.id)
            || !region_ids.insert(&a.id)
            || a.width == 0
            || a.height == 0
            || a.x > r.stock.width
            || a.y > r.stock.height
            || a.width > r.stock.width - a.x
            || a.height > r.stock.height - a.y
        {
            return Err("Invalid, duplicate or out-of-bounds region".into());
        }
        for b in &all[..i] {
            if overlap(a, b) {
                return Err("Overlapping plan regions".into());
            }
        }
    }
    for c in &p.cuts {
        let a = &c.removed;
        let b = &c.parent;
        if b.width == 0
            || b.height == 0
            || b.x > r.stock.width
            || b.y > r.stock.height
            || b.width > r.stock.width - b.x
            || b.height > r.stock.height - b.y
        {
            return Err("Invalid cut parent".into());
        }
        let valid = match c.axis.as_str() {
            "horizontal" => {
                a.x == b.x
                    && a.width == b.width
                    && a.height == r.kerf
                    && a.y >= b.y
                    && a.y + a.height <= b.y + b.height
            }
            "vertical" => {
                a.y == b.y
                    && a.height == b.height
                    && a.width == r.kerf
                    && a.x >= b.x
                    && a.x + a.width <= b.x + b.width
            }
            _ => false,
        };
        if !valid {
            return Err("Cut is not a full-span kerf in its declared parent".into());
        }
    }
    // Replay cut geometry without using the placement algorithm. Every parent must
    // be a current free leaf; the final leaves must exactly match parts/offcuts.
    let mut leaves = vec![(0, 0, r.stock.width, r.stock.height)];
    for c in &p.cuts {
        let b = &c.parent;
        let a = &c.removed;
        let key = (b.x, b.y, b.width, b.height);
        let index = leaves
            .iter()
            .position(|v| *v == key)
            .ok_or("Cut parent is not an available leaf")?;
        leaves.remove(index);
        if c.axis == "horizontal" {
            let top = a.y - b.y;
            let bottom = b.y + b.height - a.y - a.height;
            if top > 0 {
                leaves.push((b.x, b.y, b.width, top));
            }
            if bottom > 0 {
                leaves.push((b.x, a.y + a.height, b.width, bottom));
            }
        } else {
            let left = a.x - b.x;
            let right = b.x + b.width - a.x - a.width;
            if left > 0 {
                leaves.push((b.x, b.y, left, b.height));
            }
            if right > 0 {
                leaves.push((a.x + a.width, b.y, right, b.height));
            }
        }
    }
    let mut expected: Vec<_> = p
        .placements
        .iter()
        .chain(p.offcuts.iter())
        .map(|a| (a.x, a.y, a.width, a.height))
        .collect();
    leaves.sort();
    expected.sort();
    if leaves != expected {
        return Err("Cut sequence does not yield the declared parts and offcuts".into());
    }
    let pa: u64 = p.placements.iter().map(area).sum();
    let wa: u64 = p.cuts.iter().map(|c| area(&c.removed)).sum();
    let oa: u64 = p.offcuts.iter().map(area).sum();
    if (pa, wa, oa) != (p.part_area, p.waste_area, p.offcut_area)
        || pa + wa + oa != r.stock.width * r.stock.height
    {
        return Err("Area conservation failed".into());
    }
    Ok(())
}

pub mod polygon;
