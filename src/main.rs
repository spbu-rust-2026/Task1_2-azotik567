use std::io;

fn main() {
    let mut line: String = String::new();
    let mut sum: u128 = 0;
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
            let n: u128 = s.parse().unwrap(); // уже проверили, что все цифры — parse не упадёт
            if n == 0 {
                println!("NaN");
                return;
            }
            sum += n;
        } else {
            println!("NaN");
            return;
        }

        line.clear();
    }
}
