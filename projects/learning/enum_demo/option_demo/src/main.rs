fn main() {
    let some_number = Some(5);
    let some_char = Some('e');

    let absent_number: Option<i32> = None; // must annotate the type because rust can not infer type of "None"
}
