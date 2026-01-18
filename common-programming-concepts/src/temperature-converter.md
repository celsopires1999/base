```rust
use std::fmt::Debug;
use std::io;

#[derive(Debug)]
enum Converter {
    Celsius,
    Fahrenheit,
}

impl Converter {
    fn unit(&self) -> &'static str {
        match self {
            Converter::Celsius => "Celsius",
            Converter::Fahrenheit => "Fahrenheit",
        }
    }
}

impl TryFrom<u32> for Converter {
    type Error = &'static str;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Converter::Celsius),
            2 => Ok(Converter::Fahrenheit),
            _ => Err("Invalid Option. Please choose 1 or 2!"),
        }
    }
}

fn main() {
    let choice = loop {
        let mut choice = String::new();

        println!("You want to convert?");
        println!("1 - Celsius to Fahrenheit");
        println!("2 - Fahrenheit to Celsius");

        io::stdin()
            .read_line(&mut choice)
            .expect("Failed to read choice");

        let choice: Result<Converter, _> = choice
            .trim()
            .parse::<u32>()
            .map_err(|_| "Plase, enter a valid number!")
            .and_then(|num| Converter::try_from(num));

        if let Err(_) = choice {
            continue;
        }

        break choice;
    };

    loop {
        let mut source = String::new();
        let prompt = match &choice {
            Ok(converter) => format!("Enter the temperature in {}", converter.unit()),
            Err(_) => "Enter the temperature".to_string(),
        };
        println!("{}", prompt);
        io::stdin()
            .read_line(&mut source)
            .expect("Failed to read source");

        let source = match source.trim().parse::<f32>() {
            Ok(v) => v,
            Err(_) => {
                println!("Please enter a number!");
                continue;
            }
        };

        match choice {
            Ok(Converter::Celsius) => {
                let fahrenheit = (9. / 5.) * source + 32.;
                println!("{} Celsius is {} Fahrenheit", source, fahrenheit);
            }
            Ok(Converter::Fahrenheit) => {
                let celsius = (source - 32.) * (5. / 9.);
                println!("{} Fahrenheit is {} Celsius", source, celsius);
            }
            Err(e) => {
                println!("Error: {}", e)
            }
        }

        break;
    }
    dbg!(&choice);
    println!("Thank you for using our service");
}
