```rust
fn main() {
    const FIRST_DAY: usize = 0;
    const LAST_GIFT: usize = 0;

    let days = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
        "tenth", "eleventh", "twelfth",
    ];

    let gifts = [
        "a Partridge in a Pear Tree",
        "two Turtle Doves",
        "three French Hens",
        "four Calling Birds",
        "five Golden Rings",
        "six Geese a-Laying",
        "seven Swans a-Swimming",
        "eight Maids a-Milking",
        "nine Ladies Dancing",
        "ten Lords a-Leaping",
        "eleven Pipers Piping",
        "twelve Drummers Drumming",
    ];

    let mut song_lyrics = String::with_capacity(3000);

    for day in FIRST_DAY..days.len() {
        song_lyrics.push_str(&format!(
            "On the {} day of Christmas, my true love sent to me: ",
            days[day]
        ));

        for gift in (FIRST_DAY..=day).rev() {
            // Adiciona "and " antes do último item, se não for o primeiro dia
            if day > FIRST_DAY && gift == LAST_GIFT {
                song_lyrics.push_str("and ");
            }

            song_lyrics.push_str(gifts[gift]);

            // Pontuação: vírgula entre itens, ponto final no último
            if gift > LAST_GIFT {
                song_lyrics.push_str(", ");
            } else {
                song_lyrics.push_str(".\n");
            }
        }
        // Linha em branco opcional para separar as estrofes
        song_lyrics.push('\n');
    }

    print!("{}", song_lyrics);
    println!("*** end ***");
}
