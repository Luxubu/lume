// b10: the same pairs read from a Vec by reference, as Rust is written.
use std::time::Instant;
struct Person { #[allow(dead_code)] id: String, first: String, last: String, dob: String, #[allow(dead_code)] address: String }
fn alike(a: &Person, b: &Person) -> bool { a.last == b.last || a.dob == b.dob }
fn main() {
    let n = 200000i64;
    let people: Vec<Person> = (0..n).map(|i| Person {
        id: format!("p-{}", i), first: format!("first-{}", i % 5000), last: format!("last-{}", i % 3000),
        dob: format!("19{}-0{}-1{}", 50 + i % 50, 1 + i % 9, i % 10), address: format!("{} Long Street Name, Apartment {}", i, i % 300),
    }).collect();
    let t0 = Instant::now();
    let (mut same, mut letters) = (0i64, 0i64);
    for k in 0..2000000i64 {
        let i = (k * 7919 % n) as usize;
        let j = ((i as i64 + 150 * (k % 6)) % n) as usize;
        letters += people[i].first.chars().count() as i64;
        if alike(&people[i], &people[j]) { same += 1; }
    }
    let ms = t0.elapsed().as_millis();
    println!("{} alike, {} letters", same, letters);
    println!("{} ms", ms);
}
