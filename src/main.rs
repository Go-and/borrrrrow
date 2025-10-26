fn main() {
    let s = String::from("Hello");
    
    // Неизменяемое заимствование
    let len = calculate_length(&s);
    println!("Длина '{}': {}", s, len); // s все еще доступен
}

fn calculate_length(s: &String) -> usize {
    s.len()
    // Здесь s выходит из области видимости, но так как это заимствование,
    // владение не передается и исходная строка не освобождается
}
