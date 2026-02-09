use std::collections::HashMap;
use std::io::{self, Write};

macro_rules! double {
    ($x:expr) => {
        $x * 2
    };
}

pub fn uc1() {
    print!("Forneça um número de 1 a 9: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Falha ao ler entrada");

    match input.trim().parse::<u32>() {
        Ok(num) if num >= 1 && num <= 9 => {
            dbg!(double!(num));
        }
        _ => println!("Entrada inválida! Forneça um número entre 1 e 9."),
    }
}

macro_rules! create_var {
    ($name:ident) => {
        let $name = 42;
    };
}

pub fn uc2() {
    create_var!(my_number);
    dbg!(my_number);
}

macro_rules! greet {
    ($name:expr) => {
        println!("Hello, {}!", $name);
    };
    ($name:expr, $greeting:expr) => {
        println!("{}, {}!", $greeting, $name);
    };
}

pub fn uc3() {
    greet!("Bob");
    greet!("Bob", "Willkommen");
}

macro_rules! hashmap {
    ($($key:expr => $value:expr),* $(,)?) => {
        {
            let mut map = HashMap::new();
            $(map.insert($key, $value);)*
            map
        }
    };
}

pub fn uc4() {
    let map = hashmap!(
        "one" => 1,
        "two" => 2,
        "three" => 3,
    );

    dbg!(map["one"]);
    dbg!(map["two"]);
}

macro_rules! result_type {
    ($name:ident = Result<$ok:ty, $err:ty>) => {
        type $name = Result<$ok, $err>;
    };
}

pub fn uc5() {
    result_type!(MyResult = Result<i32, String>);

    fn example() -> MyResult {
        // Ok(42)
        Err("deu ruim".into())
    }

    match example() {
        Ok(val) => println!("Success: {val}"),
        Err(e) => println!("Error: {e}"),
    }
}

macro_rules! const_from_literal {
    ($name:ident, $lit: literal ) => {
        const $name: &str = stringify!($lit);
    };
}

pub fn uc6() {
    const_from_literal!(API_VERSION, "v1.0.0.");
    const_from_literal!(DEFAULT_PORT, 8080);

    println!("API version: {}", API_VERSION);
    println!("Default port: {}", DEFAULT_PORT);
}

macro_rules! use_and_call {
    ($path:path) => {{
        println!("Using: {}", stringify!($path));
    }};
}

pub fn uc7() {
    use_and_call!(std::collections::HashMap::new);
    use_and_call!(std::io::stdout);
}

macro_rules! benchmark {
    ($name:expr, $block:block) => {{
        let start = std::time::Instant::now();
        let result = $block;
        let duration = start.elapsed();
        println!("[{}] took {:?}", $name, duration);
        result
    }};
}

pub fn uc8() {
    let sum = benchmark!("calculate sum", {
        let mut total: i64 = 0;
        for i in 1..=100_000 {
            total += i;
        }
        total
    });

    println!("Result: {sum}")
}

macro_rules! retry {
    ($max_attempts:expr, $stmt:stmt) => {{
        let mut attempts = 0;
        loop {
            $stmt
            attempts += 1;
            if attempts >= $max_attempts {
                break;
            }
        }
    }}
}

pub fn uc9() {
    let mut counter = 0;

    retry!(3, {
        counter += 1;
        println!("Attempt: {counter}");
    })
}

macro_rules! struct_with_new {
    (
        $name:ident {
            $($field:ident: $type:ty),* $(,)?
        }) => {
            #[derive(Debug)]
            pub struct $name {
                $($field: $type), *
            }

            impl $name {
                pub fn new($($field: $type),*) -> Self {
                    Self {
                        $($field),*
                    }
                }

                $(
                    pub fn $field(&self) -> $type {
                        self.$field
                    }
                )*
            }
        };
}

pub fn uc10() {
    struct_with_new!(Point { x: f64, y: f64 });

    let point = Point::new(3.0, 4.0);

    println!("x: {}", point.x());
    println!("y: {}", point.y());

    dbg!(point);
}

macro_rules! kv {
    ($key:ident => $value:expr) => {
        (stringify!($key), $value)
    };
}

pub fn uc11() {
    let name = "Alyce";
    let age = 30;

    let pair1 = kv!(name => name);
    let pair2 = kv!(age => age);
    println!("Pair 1: {:?}", pair1);
    println!("Pair 2: {:?}", pair2);
}

macro_rules! create_array {
    ($($item:expr),* $(,)?) => {
        [$($item),*]
    };
}

pub fn uc12() {
    let arr1 = create_array!(1, 2, 3);
    let arr2 = create_array!(4, 5, 6,);

    println!("Array 1: {:?}", arr1);
    println!("Array 2: {:?}", arr2);
}

macro_rules! tuple {
    ($($item:expr),* $(,)?) => {
        ($($item),*)
    };
}

pub fn uc13() {
    let t1 = tuple!(1, 2,);
    let t2 = tuple!(1, 2, 3);
    println!("Tuple 1: {:?}", t1);
    println!("Tuple 2: {:?}", t2);
}

// log!(INFO, "Application Started");
// log!(ERROR, "Failed to connect: {}", "timeout");
macro_rules! log {
    ($level:ident, $($arg:expr),* $(,)?) => {
        println!("[{}] {}", stringify!($level), format!($($arg),*));
    };
}

// min!(5, 2, 8, 1);
macro_rules! min {
    ($first:expr, $($rest:expr),+ $(,)?) => {
        {
            let mut min_val = $first;
            $(if $rest < min_val {min_val = $rest; })*
            min_val
        }
    };
}

pub fn uc14() {
    log!(INFO, "Application Started");
    log!(ERROR, "Failed to connect: {}", "timeout");
    log!(ERROR, "Failed to connect: {} {}", "timeout", 201);

    dbg!(min!(5, 2, 8, 1));
}

macro_rules! set {
    ($($item:expr),* $(,)?) => {
        {
            use std::collections::HashSet;
            let mut s = HashSet::new();
            $(s.insert($item);)*
            s
        }
    };
    ($($item:expr);* $(;)?) => {
        {
            use std::collections::HashSet;
            let mut s = HashSet::new();
            $(s.insert($item);)*
            s
        }
    };
    ($($item:expr)=>* $(=>)?) => {
        {
            use std::collections::HashSet;
            let mut s = HashSet::new();
            $(s.insert($item);)*
            s
        }
    };
}

pub fn uc15() {
    let set1 = set!(1, 2, 3, 4);
    let set2 = set!(5; 6; 7; 8);
    let set3 = set!(9=> 10=> 11=> 12=>);

    dbg!(set1);
    dbg!(set2);
    dbg!(set3);
}

macro_rules! matrix {
    ($([$($item:expr),* $(,)?]),* $(,)?) => {
        vec![
            $(vec![$($item),*]),*
        ]
    };
}

pub fn uc16() {
    let m = matrix!([1, 2, 3], [4, 5, 6], [7, 8, 9]);

    println!("Matrix:");
    for row in &m {
        println!("   {:?}", row);
    }
}

// Multiple repetions

pub fn uc17() {
    // hashmap macro was defined in previous videos as well.
    let config = hashmap!(
        "host" => "localhost",
        "port" => "8080",
        "timeout" => "30",
    );
    println!("Config: {:?}", config);
    dbg!(config["host"]);
}

macro_rules! call_with_log {
    ($name:ident($($arg:expr),* $(,)?)) => {
        {
            println!("Calling {} with {} args", stringify!($name), {
                let mut count = 0;
                $(let _ = $arg; count += 1;)*
                count
            });
            $name($($arg),*)
        }
    };
}

fn greet(name: &str) {
    println!("Hello, {}", name);
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn uc18() {
    call_with_log!(greet("Alyce"));
    println!("Result: {}", call_with_log!(add(1, 2)));
    println!("Result: {}", call_with_log!(add(3, 4,)));
}

// macro_rules! hello {
//     () => {
//         hello!("world")
//     };

//     ($name:literal) => {{
//         let mut output = String::from("Hello, ");
//         output.push_str($name);
//         output
//     }};

//     ($name:literal, $($rest:literal),+) => {
//         {
//             let mut output = hello!($name);
//             $(
//                 output.push_str(" and ");
//                 output.push_str($rest);
//             )+
//             output
//         }
//     };
// }

// macro_rules! hello {
//     () => {
//         hello!("world")
//     };

//     ($name:literal  $(, $rest:literal)* $(,)? ) => {
//         {
//             let mut output = String::from("Hello, ");
//             output.push_str($name);
//             $(
//                 output.push_str(" and ");
//                 output.push_str($rest);
//             )*
//             output
//         }
//     };
// }

macro_rules! hello {
    ($($names:literal),* $(,)?) => {
        {
            let names = [$($names, )*];

            use std::iter::Peekable;
            use std::slice::Iter;
            let mut names_iter: Peekable<Iter<&str>> = names.iter().peekable();

            let mut output = String::from("Hello, ");
            output.push_str(names_iter.next().unwrap_or(&"world"));

            while let Some(next_name) = names_iter.next() {
                match names_iter.peek() {
                    Some(_) => output.push_str(", "),
                    None => output.push_str(" and "),
                }
                output.push_str(next_name);
            }

            output.push_str("!");
            output
        }
    };
}

pub fn uc19() {
    let m = hello!("Yuki");
    dbg!(m);

    let m = hello!();
    dbg!(m);

    let m = hello!("Yuki", "Daniel", "Indra");
    dbg!(m);

    let m = hello!("Yuki", "Daniel", "Indra",);
    dbg!(m);
}

macro_rules! ver_codigo {
    // Captura uma sequência de Token Trees
    ($($tokens:tt)*) => {
        {
            // stringify! converte os tokens de volta para texto para o log
            println!("A executar o código: {}", stringify!($($tokens)*));

            // Aqui os tokens são "despejados" literalmente como código Rust
            $($tokens)*
        }
    };
}

pub fn uc20() {
    // Exemplo 1: Passando uma expressão matemática
    let resultado = ver_codigo!(10 + 20);
    println!("Resultado: {}", resultado);

    println!("---");

    // Exemplo 2: Passando uma chamada de função e um bloco
    ver_codigo!({
        let x = 5;
        let y = 10;
        println!("A soma de x e y é {}", x + y);
    });
}

use std::time::Instant;

macro_rules! avaliar {
    // Captura uma única expressão e dá-lhe o nome de $e
    ($e:expr) => {{
        let inicio = Instant::now();

        // Executamos a expressão e guardamos o resultado
        let resultado = $e;

        let duracao = inicio.elapsed();

        println!("---");
        println!("Expressão: {}", stringify!($e));
        println!("Tempo de execução: {:?}", duracao);
        println!("---");

        // Devolvemos o resultado para quem chamou a macro
        resultado
    }};
}

pub fn uc21() {
    // Exemplo 1: Uma expressão matemática simples
    let conta = avaliar!(10 * 10 * 10);
    println!("O resultado da conta é: {}", conta);

    // Exemplo 2: Uma expressão mais complexa (um bloco de código)
    // Nota: blocos { } também são considerados expressões em Rust!
    let soma_lenta = avaliar!({
        let mut s: u64 = 0;
        for i in 1..1_000_000 {
            s += i;
        }
        s
    });

    println!("Soma total: {}", soma_lenta);
}

macro_rules! executar_se {
    // $cond:expr -> Captura a condição (ex: x > 10)
    // $bloco:block -> Captura obrigatoriamente um bloco { ... }
    ($cond:expr, $bloco:block) => {
        if $cond {
            println!("--- Condição atendida! Executando bloco ---");
            $bloco
            println!("--- Execução finalizada ---");
        } else {
            println!("--- Condição falsa: bloco ignorado ---");
        }
    };
}

pub fn uc22() {
    let temperatura = 35;

    // Uso da macro com um :block
    executar_se!(temperatura > 30, {
        let mensagem = "Ligar o ar condicionado";
        println!("Ação: {}", mensagem);
    });

    // Se tentasses passar algo que não é um bloco (sem as chaves),
    // o Rust daria um erro de compilação.
}

macro_rules! antes_e_depois {
    // Captura uma única instrução completa
    ($s:stmt) => {
        println!("[LOG] Iniciando instrução...");

        // Inserimos a instrução capturada
        $s

        println!("[LOG] Instrução finalizada.");
    };
}

pub fn uc23() {
    // Exemplo 1: Uma declaração de variável (let é um statement)
    antes_e_depois!(let x = 10 + 20);
    // Aqui x já existe e pode ser usado
    println!("Valor de x: {}", x);

    println!("---");

    // Exemplo 2: Uma chamada de função com ponto e vírgula
    antes_e_depois!(println!("Estou a executar no meio do log!"));
}

macro_rules! verificar_tipo {
    // Captura um caminho completo para um tipo
    ($p:path) => {
        println!(
            "O caminho capturado foi: '{}' e ele ocupa {} bytes na memória.",
            stringify!($p),
            std::mem::size_of::<$p>()
        );
    };
}

mod meu_modulo {
    #[allow(dead_code)]
    pub struct DadosOtimizados {
        pub id: u32,
        pub ativo: bool,
    }
}

pub fn uc24() {
    // Exemplo 1: Caminho simples (nativo)
    verificar_tipo!(u64);

    // Exemplo 2: Caminho da biblioteca padrão (com ::)
    verificar_tipo!(std::collections::VecDeque<i32>);

    // Exemplo 3: Caminho de um módulo personalizado
    verificar_tipo!(meu_modulo::DadosOtimizados);
}

macro_rules! criar_e_logar {
    // $n:ident -> nome da variável
    // $t:ty    -> o tipo (pode ser complexo)
    // $v:expr  -> o valor inicial
    ($n:ident, $t:ty, $v:expr) => {
        let $n: $t = $v;
        println!(
            "Variável [{}] criada com o tipo [{}] e valor: {:?}",
            stringify!($n),
            stringify!($t),
            $n
        );
    };
}

pub fn uc25() {
    // Exemplo 1: Tipo simples (que também seria um path)
    criar_e_logar!(idade, i32, 25);

    // Exemplo 2: Uma referência (o :path falharia aqui por causa do '&')
    criar_e_logar!(nome, &str, "Gemini");

    // Exemplo 3: Um array (o :path falharia por causa dos '[]')
    criar_e_logar!(matriz, [i32; 3], [10, 20, 30]);

    // Exemplo 4: Uma tupla (tipo complexo)
    criar_e_logar!(coordenadas, (f64, f64), (40.71, -74.00));
}

macro_rules! criar_constante {
    // $v:vis   -> Captura pub, pub(crate) ou vazio
    // $n:ident -> Nome da constante
    // $val:expr -> Valor da constante
    ($v:vis, $n:ident, $val:expr) => {
        $v const $n: i32 = $val;
    };
}

mod module_for_vis {
    // Exemplo 1: Constante Pública
    criar_constante!(pub, VERSAO_GLOBAL, 1);

    // Exemplo 2: Constante Privada (espaço vazio antes da vírgula)
    // Nota: O Rust entende que o vazio coincide com :vis
    // criar_constante!( , SEGREDO_INTERNO, 999);
}

pub fn uc26() {
    // Podemos aceder à constante pública
    println!("Versão: {}", module_for_vis::VERSAO_GLOBAL);

    // Se tentasses aceder a module_for_vis::SEGREDO_INTERNO,
    // o compilador daria erro de visibilidade!
}

macro_rules! gerar_wrapper {
    // Captura um nome para o parâmetro (ex: 'a) e o nome da struct
    ($lt:lifetime, $nome:ident, $tipo:ty) => {
        // Aqui definimos o parâmetro genérico.
        // Não podemos passar 'static aqui!
        struct $nome<$lt> {
            valor: &$lt $tipo,
        }

        impl<$lt> $nome<$lt> {
            fn novo(v: &$lt $tipo) -> Self {
                $nome { valor: v }
            }
        }
    };
}

pub fn uc27() {
    // 1. Criamos a definição da struct usando um nome permitido ('a)
    gerar_wrapper!('a, Referencia, str);

    // 2. Agora sim, podemos usar um dado 'static com esta struct!
    // O Rust entende que 'static preenche o requisito de 'a
    // let texto: &'static str = "Sou estático!";
    let texto: &str = "Sou estático!";
    let r = Referencia::novo(texto);

    println!("Valor: {}", r.valor);
}

macro_rules! adicionar_atributo {
    // $atrib:meta -> Captura o conteúdo de um atributo
    // $nome:ident  -> Nome da struct
    ($atrib:meta, $nome:ident) => {
        // Usamos o que foi capturado dentro de #[...]
        #[$atrib]
        #[allow(dead_code)]
        struct $nome {
            id: u32,
            nome: String,
        }
    };
}

pub fn uc28() {
    // Exemplo 1: Passando o atributo 'derive(Debug)'
    adicionar_atributo!(derive(Debug), Usuario);

    let u = Usuario {
        id: 1,
        nome: "Alice".to_string(),
    };

    // Como o atributo foi aplicado, o {:?} funciona!
    println!("Dados do utilizador: {:?}", u);

    // Exemplo 2: Passando um atributo de permissão
    // 'allow(dead_code)' evita que o compilador reclame se a struct não for usada
    adicionar_atributo!(allow(dead_code), Produto);
}
