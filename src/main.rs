use std::{env, ffi::OsString, fs, path::Path, process::ExitCode};

const HELP: &str = "Byte Label — exact file-size limit checker\nUsage: byte-label \"200 KB\" FILE [FILE...]\n       byte-label --demo\nUnits: B, KB, MB, GB (decimal); KiB, MiB, GiB (binary).\nExit 0: all fit; 1: at least one exceeds; 2: invalid input or file error.";

fn parse_limit(input: &str) -> Result<u64, &'static str> {
    let input = input.trim();
    let split = input.find(|c: char| !c.is_ascii_digit() && c != '.')
        .ok_or("include an explicit unit such as B, KB or KiB")?;
    let (number, unit) = input.split_at(split);
    let multiplier: u128 = match unit.trim() {
        "B" => 1, "KB" => 1_000, "MB" => 1_000_000, "GB" => 1_000_000_000,
        "KiB" => 1_024, "MiB" => 1_048_576, "GiB" => 1_073_741_824,
        _ => return Err("unknown unit; use B, KB, MB, GB, KiB, MiB or GiB"),
    };
    let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
    if whole.is_empty() || !whole.bytes().all(|c| c.is_ascii_digit()) ||
        (number.contains('.') && fraction.is_empty()) ||
        !fraction.bytes().all(|c| c.is_ascii_digit()) || fraction.len() > 9 {
        return Err("use a non-negative decimal number with at most 9 fractional digits");
    }
    let scale = 10_u128.pow(fraction.len() as u32);
    let whole = whole.parse::<u128>().map_err(|_| "limit is too large")?;
    let frac = if fraction.is_empty() { 0 } else {
        fraction.parse::<u128>().map_err(|_| "invalid fraction")?
    };
    let numerator = whole.checked_mul(scale).and_then(|v| v.checked_add(frac))
        .and_then(|v| v.checked_mul(multiplier)).ok_or("limit is too large")?;
    if numerator % scale != 0 { return Err("limit must represent a whole number of bytes"); }
    u64::try_from(numerator / scale).map_err(|_| "limit is too large")
}

fn grouped(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push(','); }
        out.push(c);
    }
    out
}

fn bytes_label(n: u64) -> String {
    format!("{} {}", grouped(n), if n == 1 { "byte" } else { "bytes" })
}

fn report(name: &str, bytes: u64, limit: u64) -> String {
    let verdict = if bytes == limit { "FIT | exactly at limit".to_owned() }
        else if bytes < limit { format!("FIT | {} under", bytes_label(limit - bytes)) }
        else { format!("OVER | {} over", bytes_label(bytes - limit)) };
    format!("{name}: {} | {verdict}", bytes_label(bytes))
}

fn run(args: Vec<OsString>) -> u8 {
    if args.len() == 1 && args[0] == "--help" {
        println!("{HELP}");
        return 0;
    }
    if args.len() == 1 && args[0] == "--demo" {
        for label in ["200 KB", "200 KiB"] {
            let limit = parse_limit(label).expect("fixed demo limit");
            println!("{label} = {} bytes", grouped(limit));
            for n in [199_999, 200_000, 200_001, 204_800] {
                println!("  {}", report("example", n, limit));
            }
        }
        return 0;
    }
    if args.len() < 2 { eprintln!("{HELP}"); return 2; }
    let Some(label) = args[0].to_str() else { eprintln!("Limit must be UTF-8."); return 2; };
    let limit = match parse_limit(label) {
        Ok(n) => n,
        Err(msg) => { eprintln!("Invalid limit: {msg}"); return 2; }
    };
    println!("Limit: {} bytes ({label})", grouped(limit));
    let mut code = 0;
    for name in &args[1..] {
        let path = Path::new(name);
        match fs::metadata(path) {
            Ok(meta) if meta.is_file() => {
                println!("{}", report(&path.display().to_string(), meta.len(), limit));
                if meta.len() > limit { code = code.max(1); }
            }
            Ok(_) => { eprintln!("{}: not a regular file", path.display()); code = 2; }
            Err(err) => { eprintln!("{}: {err}", path.display()); code = 2; }
        }
    }
    code
}

fn main() -> ExitCode {
    ExitCode::from(run(env::args_os().skip(1).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decimal_binary_distinct() {
        assert_eq!(parse_limit("200 KB"), Ok(200_000));
        assert_eq!(parse_limit("200KiB"), Ok(204_800));
        assert_eq!(parse_limit("1 MB"), Ok(1_000_000));
        assert_eq!(parse_limit("1MiB"), Ok(1_048_576));
    }
    #[test]
    fn exact_fractional_units() {
        assert_eq!(parse_limit("0.2 MB"), Ok(200_000));
        assert_eq!(parse_limit("0.125 KiB"), Ok(128));
        assert_eq!(parse_limit("0 B"), Ok(0));
        assert!(parse_limit("0.1 B").is_err());
    }
    #[test]
    fn strict_grammar() {
        for bad in ["200", "-1 KB", "1e3 B", "1. KB", ".5 KB", "1.2.3 KB", "1 kb", "1 K", ""] {
            assert!(parse_limit(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn overflow() {
        assert_eq!(parse_limit("18446744073709551615 B"), Ok(u64::MAX));
        assert!(parse_limit("18446744073709551616 B").is_err());
        assert!(parse_limit("340282366920938463463374607431768211455 GB").is_err());
    }
    #[test]
    fn inclusive_limit_and_exact_margin() {
        assert_eq!(report("a", 200_000, 200_000), "a: 200,000 bytes | FIT | exactly at limit");
        assert!(report("a", 200_001, 200_000).contains("OVER | 1 byte over"));
        assert!(report("a", 199_999, 200_000).contains("FIT | 1 byte under"));
        assert_eq!(grouped(u64::MAX), "18,446,744,073,709,551,615");
    }
}
