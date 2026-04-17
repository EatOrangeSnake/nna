use crate::add;

#[test]
fn main () {
    let a = vec![7u32, 7, 7];
    let b = vec![4u32, 5, 6];
    let r: Vec<u32> = add!(a, b, u8);
    dbg!(r);
}
