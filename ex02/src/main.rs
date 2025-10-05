fn main() {
    let x : i32 = 10;
    println!("O valor de x é: {}", x);
    {
        let y : i32 = 20;
        println!("O valor de y é: {}", x + y);
        let x: i32 = 5;
        println!("O valor de x é: {}", x);
        
    }
    println!("O valor de x é: {}", x);
}
