// Importamos bibliotecas externas da standard library (std) e de crates
use std::io;       // Biblioteca padrão do Rust para entrada/saída (stdin, stdout)
use rand::Rng;     // Biblioteca rand (precisa estar em Cargo.toml) para gerar números aleatórios

// Função principal do programa (ponto de entrada)
fn main() {
    println!("=== Mini Projeto em Rust ===");

    // Chamando cada funcionalidade criada abaixo
    calculadora();       // Calculadora simples com entrada do usuário
    numero_aleatorio();  // Gera um número aleatório entre 1 e 100
    manipular_string();  // Demonstra manipulação de strings
    vetor_basico();      // Demonstra uso básico de vetores
}

// -------------------------
// 1. CALCULADORA SIMPLES
// -------------------------
fn calculadora() {
    println!("\n-- Calculadora --");

    // Criando variáveis mutáveis (mut) do tipo String para armazenar a entrada do usuário
    let mut entrada1 = String::new();
    let mut entrada2 = String::new();

    // Pedindo o primeiro número ao usuário
    println!("Digite o primeiro número:");
    io::stdin() // Lê da entrada padrão (teclado)
        .read_line(&mut entrada1) // Guarda a entrada dentro de entrada1
        .unwrap(); // Trata erro simples (unwrap encerra se der erro)

    // Convertendo a String lida para número (f64 = ponto flutuante de 64 bits)
    let n1: f64 = entrada1.trim().parse().unwrap();

    // Pedindo o segundo número
    println!("Digite o segundo número:");
    io::stdin().read_line(&mut entrada2).unwrap();
    let n2: f64 = entrada2.trim().parse().unwrap();

    // Operações matemáticas básicas
    println!("Soma: {}", n1 + n2);
    println!("Subtração: {}", n1 - n2);
    println!("Multiplicação: {}", n1 * n2);
    println!("Divisão: {}", n1 / n2);
}

// -------------------------
// 2. NÚMERO ALEATÓRIO
// -------------------------
fn numero_aleatorio() {
    println!("\n-- Número Aleatório --");

    // thread_rng() = gera um gerador de números aleatórios baseado na thread atual
    // gen_range(a..=b) = gera número entre "a" e "b" (inclusive)
    let numero = rand::thread_rng().gen_range(1..=100);

    println!("Número gerado: {}", numero);
}

// -------------------------
// 3. MANIPULAÇÃO DE STRING
// -------------------------
fn manipular_string() {
    println!("\n-- Manipulação de String --");

    // Criando uma string
    let texto = String::from("Rust é incrível!");

    // Mostrando a string original
    println!("Original: {}", texto);

    // Convertendo para maiúsculas
    println!("Maiúsculo: {}", texto.to_uppercase());

    // Convertendo para minúsculas
    println!("Minúsculo: {}", texto.to_lowercase());
}

// -------------------------
// 4. VETOR BÁSICO
// -------------------------
fn vetor_basico() {
    println!("\n-- Vetor Básico --");

    // Criando um vetor (vec!) com 5 números inteiros
    let numeros = vec![10, 20, 30, 40, 50];

    // Mostrando todo o vetor (o {:?} serve para imprimir formatos de debug)
    println!("Vetor: {:?}", numeros);

    // Acessando o primeiro elemento (índice 0)
    println!("Primeiro elemento: {}", numeros[0]);

    // Mostrando o tamanho do vetor
    println!("Tamanho do vetor: {}", numeros.len());
}
