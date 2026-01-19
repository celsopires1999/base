// Teste usando recomendação do Gemini.

fn main() {
    let name = String::from("Celso Antero Pires");

    let fw = first_word(&name);

    println!("{}", fw);
    println!("{}", name);
}

fn first_word(s: &str) -> &str {
    let mut x = s.split_whitespace();
    let x1 = x.next();
    let x2 = x1.unwrap_or("");
    println!("{x2}");
    x2
    // let x = s.split_whitespace().next().unwrap_or("");

}
