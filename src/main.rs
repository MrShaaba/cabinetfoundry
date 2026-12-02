use cutledger::{plan, verify, Plan, Request};
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        println!(
            "cutledger plan REQUEST.json [OUTPUT.json]\ncutledger verify REQUEST.json PLAN.json\ncutledger nest POLYGONS.json [OUTPUT.json]\ncutledger verify-nest POLYGONS.json PLAN.json"
        );
        return Ok(());
    }
    if args.len() < 2 || args.len() > 3 {
        return Err("Use cutledger --help".into());
    }
    if args[0] == "nest" || args[0] == "verify-nest" {
        use cutledger::polygon::{nest, verify_nest, NestPlan, NestRequest};
        let r: NestRequest = serde_json::from_str(&std::fs::read_to_string(&args[1])?)?;
        if args[0] == "verify-nest" {
            if args.len() != 3 {
                return Err("verify-nest requires request and plan".into());
            }
            let p: NestPlan = serde_json::from_str(&std::fs::read_to_string(&args[2])?)?;
            verify_nest(&r, &p)?;
            println!("Valid polygon placement, rotations, grain and area.");
        } else {
            let text = serde_json::to_string_pretty(&nest(&r)?)? + "\n";
            if let Some(path) = args.get(2) {
                use std::io::Write;
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(path)?
                    .write_all(text.as_bytes())?;
            } else {
                print!("{text}");
            }
        }
        return Ok(());
    }
    let request: Request = serde_json::from_str(&std::fs::read_to_string(&args[1])?)?;
    match args[0].as_str() {
        "plan" => {
            let result = plan(&request)?;
            let text = serde_json::to_string_pretty(&result)? + "\n";
            if let Some(path) = args.get(2) {
                use std::io::Write;
                let mut f = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(path)?;
                f.write_all(text.as_bytes())?;
            } else {
                print!("{text}");
            }
        }
        "verify" if args.len() == 3 => {
            let output: Plan = serde_json::from_str(&std::fs::read_to_string(&args[2])?)?;
            verify(&request, &output)?;
            println!("Valid: all requested parts, non-overlap, kerf and area conservation.");
        }
        _ => return Err("Use cutledger --help".into()),
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("cutledger: {e}");
        std::process::exit(2);
    }
}
