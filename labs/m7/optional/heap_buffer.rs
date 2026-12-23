fn main() {
    let pass = String::from("A17");
    let before = pass.as_ptr();
    println!("before: ptr {before:p}, len {}, capacity {}", pass.len(), pass.capacity());

    let door = pass;
    let after = door.as_ptr();
    println!("after:  ptr {after:p}, len {}, capacity {}", door.len(), door.capacity());
    println!("same pointer: {}", before == after);

    let copy = door.clone();
    println!("clone has the same pointer: {}", copy.as_ptr() == door.as_ptr());
}
