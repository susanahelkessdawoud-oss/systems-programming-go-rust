// Susanah Elkess Dawoud
fn main() {
    // The three runs (37.0, 22.0, 5.0) are shown in one program.
    // To do them as separate runs, keep one celsius variable and change only its value.
    let temperatures: [f64; 3] = [37.0, 22.0, 5.0];

    for celsius in temperatures {
        let fahrenheit = celsius * 9.0 / 5.0 + 32.0;
        println!("{} C is {:.1} F", celsius, fahrenheit);

        let label = if celsius >= 30.0 {
            "Hot"
        } else if celsius >= 20.0 {
            "Warm"
        } else if celsius >= 10.0 {
            "Mild"
        } else {
            "Cold"
        };
        println!("Label: {}", label);
    }

    // Rust refuses "let count = 0; count = count + 1;" (error E0384) because
    // variables are immutable by default, so they cannot be changed unless declared with mut.
    let mut count = 0;
    count = count + 1;
    println!("Counter is now {}", count);
}
