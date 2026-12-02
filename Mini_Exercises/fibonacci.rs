// Return the nth Fibonacci number
fn fib(n: u32) -> u32 {
    if n < 2 {
        let i = 1;
        return i;
    } else {
        let mut i:u32 = 1;
        let mut j:u32 = 1;
        let mut v = Vec::new();
        let mut k:u32 = 0;
        v.push(i);
        v.push(j);
        for fib_i in 1..n{
            k = i+j;
            v.push(k);
            i = j;
            j = k;
        }
        
        return k;
    }
}

fn main() {
    let n = 5;
    println!("fib({n}) = {}", fib(n));
}