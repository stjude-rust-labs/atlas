use std::{collections::HashMap, io};

pub fn normalize_map(
    feature_lengths: &HashMap<String, u32>,
    counts: &HashMap<String, u32>,
) -> io::Result<HashMap<String, f64>> {
    let mut feature_names: Vec<_> = counts.keys().collect();
    feature_names.sort();

    let feature_lengths: Vec<_> = feature_names
        .iter()
        .map(|name| {
            feature_lengths.get(*name).copied().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("missing feature length for {name}"),
                )
            })
        })
        .collect::<io::Result<_>>()?;

    let counts: Vec<_> = feature_names.iter().map(|name| counts[*name]).collect();

    let fpkms = normalize(&feature_lengths, &counts)?;

    Ok(feature_names
        .into_iter()
        .zip(fpkms)
        .map(|(name, value)| (name.into(), value))
        .collect())
}

pub fn normalize(feature_lengths: &[u32], counts: &[u32]) -> io::Result<Vec<f64>> {
    if feature_lengths.len() != counts.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "feature lengths and counts have different lengths",
        ));
    }

    if feature_lengths.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "feature length is zero",
        ));
    }

    let sum = counts.iter().copied().map(f64::from).sum();

    if sum == 0.0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "count sum is zero",
        ));
    }

    Ok(feature_lengths
        .iter()
        .zip(counts)
        .map(|(length, count)| calculate_fpkm(f64::from(*count), f64::from(*length), sum))
        .collect())
}

fn calculate_fpkm(count: f64, length: f64, sum: f64) -> f64 {
    count * 1e9 / (length * sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_approx_eq(a: f64, b: f64) {
        const EPSILON: f64 = 1e-9;
        assert!((a - b).abs() < EPSILON);
    }

    #[test]
    fn test_normalize() -> io::Result<()> {
        let feature_lengths = [17711, 10946, 233];

        let counts = [610, 2, 6765];
        let sum = 610.0 + 2.0 + 6765.0;

        let values = normalize(&feature_lengths, &counts)?;

        let expected = 610.0 * 1e9 / (17711.0 * sum);
        assert_approx_eq(values[0], expected);

        let expected = 2.0 * 1e9 / (10946.0 * sum);
        assert_approx_eq(values[1], expected);

        let expected = 6765.0 * 1e9 / (233.0 * sum);
        assert_approx_eq(values[2], expected);

        Ok(())
    }

    #[test]
    fn test_normalize_with_zero_count_feature() -> io::Result<()> {
        let feature_lengths = [17711, 10946, 233];
        let counts = [610, 0, 6765];
        let sum = 610.0 + 6765.0;

        let values = normalize(&feature_lengths, &counts)?;

        assert_approx_eq(values[0], 610.0 * 1e9 / (17711.0 * sum));
        assert_eq!(values[1], 0.0);
        assert_approx_eq(values[2], 6765.0 * 1e9 / (233.0 * sum));

        Ok(())
    }

    #[test]
    fn test_normalize_with_mismatched_lengths() {
        let result = normalize(&[17711, 10946], &[610]);

        assert!(matches!(
            result,
            Err(e) if e.kind() == io::ErrorKind::InvalidInput
        ));
    }

    #[test]
    fn test_normalize_with_zero_feature_length() {
        let result = normalize(&[17711, 0], &[610, 2]);

        assert!(matches!(
            result,
            Err(e) if e.kind() == io::ErrorKind::InvalidInput
        ));
    }

    #[test]
    fn test_normalize_with_all_zero_counts() {
        let result = normalize(&[17711, 10946], &[0, 0]);

        assert!(matches!(
            result,
            Err(e) if e.kind() == io::ErrorKind::InvalidInput
        ));
    }

    #[test]
    fn test_normalize_map_with_missing_feature_length() {
        let feature_lengths = HashMap::from([(String::from("a"), 17711)]);
        let counts = HashMap::from([(String::from("a"), 610), (String::from("b"), 2)]);

        let result = normalize_map(&feature_lengths, &counts);

        assert!(matches!(
            result,
            Err(e) if e.kind() == io::ErrorKind::InvalidInput
        ));
    }

    #[test]
    fn test_normalize_map_with_zero_count_feature() -> io::Result<()> {
        let feature_lengths = HashMap::from([
            (String::from("a"), 17711),
            (String::from("b"), 10946),
            (String::from("c"), 233),
        ]);
        let counts = HashMap::from([
            (String::from("a"), 610),
            (String::from("b"), 0),
            (String::from("c"), 6765),
        ]);
        let sum = 610.0 + 6765.0;

        let values = normalize_map(&feature_lengths, &counts)?;

        assert_approx_eq(values["a"], 610.0 * 1e9 / (17711.0 * sum));
        assert_eq!(values["b"], 0.0);
        assert_approx_eq(values["c"], 6765.0 * 1e9 / (233.0 * sum));

        Ok(())
    }
}
