// TODO: Fix the compiler error in this function.
fn fill_vec(vec: Vec<i32>) -> Vec<i32> {
    let mut vec = vec;

    vec.push(88);

    vec
}

fn main() {
    // You can optionally experiment here.
    // let s = String::from("teste");
    // myprint(s);
    // println!("{s}");
}

// fn myprint(s: String) {
//     println!("{s}")
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_semantics1() {
        let vec0 = vec![22, 44, 66];
        let vec1 = fill_vec(vec0);
        // println!("{vec0:?}");
        assert_eq!(vec1, vec![22, 44, 66, 88]);
    }
}
