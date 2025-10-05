
fn main() {
    /* let pequena: u8 = 10;
    let grande: u32 = pequena as u32;
     */
    /* print!("{} ", u8::MIN);
    print!("{}", u8::MAX); */
    let result = soma(10, 20);
    print!("{:#?} ", result);
    let toggle = par_impar(10);
    print!("{}", toggle);
    let mut i = 1;
    while i <= 10 {
        print!(" {}", i);
        i += 1;
    }
    for j in 1..10 {
        print!(" {}", j);
    }
}
fn soma(a: u8, b: u8) -> u8 {
   a + b
}
fn par_impar(n: u8) -> bool {
    /* if n % 2 == 0 {
        true
    } else {
        false
    } */
   let result = if n % 2 == 0 { true } else { false };
   result
}
/* fn fatorial(n: u32) -> u32 {
    if n == 0 {
        1
    } else {
        n * fatorial(n - 1)
    }
} */