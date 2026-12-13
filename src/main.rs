use std::{io::Stdin, process::Command};

use rand::{RngExt, rngs::ThreadRng};

struct GameState {
    wins: u8,
    losses: u8,
    plays: u8,
    current_screen: u8,
}

fn screen_handler(state: &mut GameState) {
    match state.current_screen {
        0 => main_menu(state),
        1 => play_menu(state),
        2 => exit_menu(),
        _ => println!("Opção inválida"),
    }
}

fn main_menu(state: &mut GameState) {
    Command::new("clear")
        .status()
        .expect("Falha ao limpar tela");

    println!("Bem-vindo ao Jokenpo!");
    println!("Vitórias: {}", state.wins);
    println!("Derrotas: {}", state.losses);
    println!("Jogos: {}", state.plays);
    println!("Escolha uma opção:");
    println!("1. Jogar");
    println!("2. Sair");

    let input: Stdin = std::io::stdin();
    let mut inputed_value: String = String::new();

    input
        .read_line(&mut inputed_value)
        .expect("Não foi possível ler a entrada");

    let inputed_value: u8 = inputed_value
        .trim()
        .parse()
        .expect("Não foi possível realizar a conversão");

    state.current_screen = inputed_value;
}

fn play_menu(state: &mut GameState) {
    let movements: [&str; 4] = ["Pedra", "Papel", "Tesoura", "Voltar"];

    Command::new("clear")
        .status()
        .expect("Falha ao limpar tela");

    loop {
        println!("Escolha um dos movimentos");
        println!("1. Pedra");
        println!("2. Papel");
        println!("3. Tesoura");
        println!("4. Voltar ao menu");

        let input: Stdin = std::io::stdin();
        let mut inputed_value: String = String::new();

        input
            .read_line(&mut inputed_value)
            .expect("Não foi possível ler a entrada");

        let inputed_value: u8 = inputed_value
            .trim()
            .parse()
            .expect("Não foi possível realizar a conversão");
        let mut movement: &str = "";

        match inputed_value {
            1 => movement = "Pedra",
            2 => movement = "Papel",
            3 => movement = "Tesoura",
            4 => {
                state.current_screen = 0;
                return;
            }
            _ => println!("Opção inválida"),
        }

        let mut rng: ThreadRng = rand::rng();
        let movement_index: usize = rng.random_range(0..2);
        let cpu_movement = movements[movement_index];

        println!("Você escolheu {}", movement);
        println!("O computador escolheu {}", cpu_movement);
        if movement == cpu_movement {
            println!("Empate!");
        } else if movement == "Pedra" && cpu_movement == "Tesoura"
            || movement == "Tesoura" && cpu_movement == "Papel"
            || movement == "Papel" && cpu_movement == "Pedra"
        {
            println!("Você ganhou!");
            state.wins += 1;
        } else {
            println!("Você Perdeu!");
            state.losses += 1;
        }
        state.plays += 1;
    }
}

fn exit_menu() {
    std::process::exit(0);
}

fn main() {
    let mut state: GameState = GameState {
        wins: 0,
        losses: 0,
        plays: 0,
        current_screen: 0,
    };

    loop {
        screen_handler(&mut state);
    }
}
