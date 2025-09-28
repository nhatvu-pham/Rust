fn main() {
    let mut v1 = vec![1, 2, 3];
    // mutable iterator
    let mut v1_iter = v1.iter_mut();
    let mut_elem = v1_iter.next();
    *(mut_elem.unwrap()) = 3;
    for val in v1.iter() {
        println!("{}", val);
    }
}
