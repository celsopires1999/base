```rust
/// Calcula o n-ésimo número de Fibonacci
///
/// # Arguments
/// * `n` - Posição na sequência de Fibonacci (0-indexado)
///
/// # Examples
/// ```
/// assert_eq!(fibo(0), 0);
/// assert_eq!(fibo(1), 1);
/// assert_eq!(fibo(10), 55);
/// ```
fn fibo(n: u32) -> u32 {
    // Usamos 'match' para tratar casos especiais de forma clara e segura
    match n {
        // Casos base: Fibonacci começa com 0 e 1
        0 => 0,
        1 => 1,
        // Para qualquer número maior que 1, calculamos iterativamente
        _ => {
            // (2..=n) cria um intervalo de 2 até n (inclusive)
            // fold() acumula valores: começamos com (0, 1) e vamos calculando
            // |(prev, curr), _| representa os valores anteriores ignorando o contador
            // (curr, prev + curr) atualiza: curr vira prev, e a soma vira curr
            // .1 extrai o segundo elemento da tupla final (o resultado)
            (2..=n)
                .fold((0, 1), |(prev, curr), _| (curr, prev + curr))
                .1
        }
    }
}

fn main() {
    // Imprime o 10º número de Fibonacci
    println!("{}", fibo(10));
}
