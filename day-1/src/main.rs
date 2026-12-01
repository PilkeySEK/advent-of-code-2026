use std::{collections::HashMap, fs::read_to_string};

fn main() {
    let input = read_to_string("day-1/input.txt").unwrap();
    let ids = parse_ids(&input);
    let most_common = find_most_common_ids(ids.clone());
    println!("most common: {}", multiply_ids(most_common));
    let least_common = find_least_common_ids(ids);
    println!("least common: {}", multiply_ids(least_common));
}

fn parse_ids(str: &str) -> Vec<u16> {
    str.lines()
        .map(|line| line.trim().parse().unwrap())
        .collect()
}

fn find_most_common_ids(ids: Vec<u16>) -> [(u16, usize); 3] {
    let mut id_map = HashMap::new();
    for id in ids {
        let entry = id_map.entry(id);
        *entry.or_insert(0) += 1;
    }
    let max_1 = id_map
        .iter()
        .max_by(|(_k1, v1), (_k2, v2)| v1.cmp(v2))
        .map(|(k, v)| (*k, *v))
        .unwrap();
    id_map.remove(&max_1.0);
    let max_2 = id_map
        .iter()
        .max_by(|(_k1, v1), (_k2, v2)| v1.cmp(v2))
        .map(|(k, v)| (*k, *v))
        .unwrap();
    id_map.remove(&max_2.0);
    let max_3 = id_map
        .iter()
        .max_by(|(_k1, v1), (_k2, v2)| v1.cmp(v2))
        .map(|(k, v)| (*k, *v))
        .unwrap();
    id_map.remove(&max_3.0);
    [(max_1.0, max_1.1), (max_2.0, max_2.1), (max_3.0, max_3.1)]
}

fn find_least_common_ids(ids: Vec<u16>) -> [(u16, usize); 3] {
    let mut id_map = HashMap::new();
    for id in ids {
        let entry = id_map.entry(id);
        *entry.or_insert(0) += 1;
    }
    let max_1 = id_map
        .iter()
        .min_by(|(_k1, v1), (_k2, v2)| v1.cmp(v2))
        .map(|(k, v)| (*k, *v))
        .unwrap();
    id_map.remove(&max_1.0);
    let max_2 = id_map
        .iter()
        .min_by(|(_k1, v1), (_k2, v2)| v1.cmp(v2))
        .map(|(k, v)| (*k, *v))
        .unwrap();
    id_map.remove(&max_2.0);
    let max_3 = id_map
        .iter()
        .min_by(|(_k1, v1), (_k2, v2)| v1.cmp(v2))
        .map(|(k, v)| (*k, *v))
        .unwrap();
    id_map.remove(&max_3.0);
    [(max_1.0, max_1.1), (max_2.0, max_2.1), (max_3.0, max_3.1)]
}

fn multiply_ids<const N: usize>(ids: [(u16, usize); N]) -> u64 {
    ids.into_iter().fold(1, |acc, (k, _v)| acc * u64::from(k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex_1_most_common() {
        let ids = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;
        let ids = parse_ids(ids);
        let most_common = find_most_common_ids(ids);
        dbg!(most_common);
        assert_eq!(multiply_ids(most_common), 186276);
    }

    #[test]
    fn ex_1_least_common() {
        let ids = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;
        let ids = parse_ids(ids);
        let least_common = find_least_common_ids(ids);
        dbg!(least_common);
        assert_eq!(multiply_ids(least_common), 193050);
    }
}
