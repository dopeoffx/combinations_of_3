fn main() {
    println!("Hello, world!");

    let a = [1, 2, 3, 4, 5, 6];


    if a.len() < 3 {
        println!("Not enough elements");
        return;
    } else if a.len() > 6 {
        let a = &a[..5];
    }

    let a_len = a.len();

    for i in  0..a_len {
        for j in 1..a_len {
            for k in 2..a_len {
                println!("[{i}, {j}, {k}]")
            }
        }
    }
}
