use std::io;
fn main() {
    let mut sum: i32 = 0;
    let mut vec: Vec<i32> = Vec::new();
    let mut n = String::new();
    println!("Enter size of the vector ");
    io::stdin()
        .read_line(&mut n)
        .expect("Failed to read Input");
    let n: i32 = match n.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid Input");
            return;
        }
    };
    println!("Enter the values of vector ");
    for i in 0..n {
        println!("Enter element no {}", i + 1);
        let mut element = String::new();
        io::stdin()
            .read_line(&mut element)
            .expect("Failed to read Input");
        let element: i32 = match element.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid Input");
                return;
            }
        };
        vec.push(element);
        sum = sum + element;
    }
    println!("The elements of the vector are \n {:?}", vec);
    println!("The sum of varibles is {}", sum);
}
/*fn main() {
    let mut vec = vec![2, 5, 9, 12];
    vec.push(1);
    vec.push(2);
    vec.push(3);
    vec.push(4);
    vec.push(5);
    println!("{:?}", vec);
    println!("{:?}",even(&mut vec));
}
fn even(vec: &Vec<i32>) -> Vec<i32> {
    let mut new_vec = Vec::new();
    for val in vec {
        if val % 2 == 0 {
            new_vec.push(*val);
        }
    }
    return new_vec;
}*/