#[derive(Debug, Clone, Copy)]
pub struct Stats { pub average: f64, pub low: f64, pub samples: usize }

pub fn parse(input: &str) -> Result<Stats, String> {
    let mut lines = input.lines();
    let (index, _) = loop {
        let line = lines.next().ok_or("Столбец FPS не найден")?;
        if let Some(i) = line.split(',').position(|s| s.trim().eq_ignore_ascii_case("fps")) { break (i, line); }
    };
    let mut values: Vec<f64> = lines.filter_map(|line| line.split(',').nth(index)?.trim().parse::<f64>().ok()).filter(|v| v.is_finite() && *v > 0.0).collect();
    if values.len() < 2 { return Err("Недостаточно замеров".into()); }
    let average = values.iter().sum::<f64>() / values.len() as f64;
    values.sort_by(f64::total_cmp);
    let count = values.len().div_ceil(100);
    let low = values[..count].iter().sum::<f64>() / count as f64;
    Ok(Stats { average, low, samples: values.len() })
}

pub fn read(path: &str) -> Result<Stats, String> {
    let data = std::fs::read_to_string(path.trim()).map_err(|e| e.to_string())?;
    parse(&data)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_samples() {
        let s = parse("metadata\nfps,cpu_load\n30,50\n60,80\n90,90").unwrap();
        assert_eq!(s.average, 60.0);
        assert_eq!(s.low, 30.0);
    }
    #[test]
    fn rejects_missing_fps() { assert!(parse("cpu_load\n50").is_err()); }
}
