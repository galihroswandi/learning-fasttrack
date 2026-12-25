fn main() {
    println!("u8     : {}", std::mem::size_of::<u8>());
    println!("u64    : {}", std::mem::size_of::<u64>());
    println!("f64    : {}", std::mem::size_of::<f64>());
    println!("f32    : {}", std::mem::size_of::<f32>());
    println!("&str   : {}", std::mem::size_of::<&str>());
    println!("string : {}", std::mem::size_of::<String>());

    let mut s = String::from("kri_alpha");
    println!("{} {}", s.len(), s.capacity());
    s.push_str("0_1");
    println!("{} {}", s.len(), s.capacity());
    s.push_str("0_2");
    println!("{} {}", s.len(), s.capacity());
}
