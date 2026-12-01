use std::io;

fn main() {
    let mut line: String = String::new();
    let mut sum: u64 = 0;
    loop {
        let bite = io::stdin().read_line(&mut line).unwrap();
        if bite == 0 {
            println!("{}", sum);
            return;
        }
        let s: &str = line.trim();
        if s.is_empty() {
            line.clear();
            continue; // пропускаем пустую строку
        }
        if s == "-1" {
            println!("{}", sum);
            return;
        }
        if !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) {
            match s.parse::<u64>() {
                Ok(n) if n > 0 => match sum.checked_add(n) {
                    Some(x) => sum = x,
                    None => {
                        println!("NaN");
                        return;
                    }
                },
                _ => {
                    println!("NaN");
                    return;
                }
            }
        } else {
            println!("NaN");
            return;
        }

        line.clear();
    }
}
