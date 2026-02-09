// src/testes.rs

// Importamos tudo o que está no módulo pai (super)
use super::*;

#[test]
fn deve_somar_dois_numeros_corretamente() {
    let resultado = somar(2, 2);
    assert_eq!(resultado, 4);
}

#[test]
fn deve_falhar_com_valores_errados() {
    let resultado = somar(10, 5);
    assert_ne!(resultado, 20); // Verifica se NÃO é igual a 20
}
