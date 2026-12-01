// b9: the same index with std's HashMap, keys owned as Lume's are.
use std::collections::HashMap;
use std::time::Instant;
fn main() {
    let keys: Vec<String> = (0..400000i64).map(|i| format!("customer-{}-{}", i * 7919 % 1000003, i)).collect();
    let t0 = Instant::now();
    let mut m: HashMap<String, i64> = HashMap::new();
    for (i, k) in keys.iter().enumerate() {
        m.insert(k.clone(), i as i64);
    }
    let mut odd = 0i64;
    for k in &keys {
        odd += m.get(k.as_str()).copied().unwrap_or(0) % 2;
    }
    let ms = t0.elapsed().as_millis();
    println!("{} keys, {} odd", m.len(), odd);
    println!("{} ms", ms);
}
