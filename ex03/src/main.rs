fn main() {
    let num = 5;
    let mut aux = 5;
    {
        let num = num + 3; // This shadows the outer `num` 
        println!("Inner scope num: {}", num); // Outputs 8
        aux = aux + 3; // This shadows the outer `aux`
        println!("Inner scope aux: {}", aux); // Outputs 8
        {
            let num = num * 2;
            aux = aux * 2;
            println!("Inner inner scope num: {}", num); // Outputs 10
            println!("Inner inner scope aux: {}", aux); // Outputs 10
        }

    }
    println!("Outer scope num: {}", num); // Outputs 5
    println!("Outer scope aux: {}", aux); // Outputs 5
}
