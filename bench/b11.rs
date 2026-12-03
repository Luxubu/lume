// b11: the same walks, each record borrowed with `iter().enumerate()`, as Rust is written.
use std::time::Instant;
#[derive(Clone)]
struct Person { #[allow(dead_code)] id: String, first: String, last: String, dob: String, #[allow(dead_code)] address: String }
fn main() {
    let n = 200000i64;
    let people: Vec<Person> = (0..n).map(|i| Person {
        id: format!("p-{}", i), first: format!("first-{}", i % 5000), last: format!("last-{}", i % 3000),
        dob: format!("19{}-0{}-1{}", 50 + i % 50, 1 + i % 9, i % 10), address: format!("{} Long Street Name, Apartment {}", i, i % 300),
    }).collect();
    let t0 = Instant::now();
    let (mut letters, mut kept, mut places) = (0i64, 0i64, 0i64);
    for round in 0..10i64 {
        letters += people.iter().enumerate().map(|(i, p)| p.last.chars().count() as i64 + i as i64 % 2).sum::<i64>();
        kept += people.iter().enumerate().filter(|(i, _)| *i as i64 % 100 == round).map(|(_, p)| p.dob.clone()).collect::<Vec<_>>().len() as i64;
        for (i, p) in people.iter().enumerate() {
            if p.first.chars().count() > 9 { places += i as i64; }
        }
    }
    let ms = t0.elapsed().as_millis();
    println!("{} letters, {} kept, {} places", letters, kept, places);
    println!("{} ms", ms);
}
