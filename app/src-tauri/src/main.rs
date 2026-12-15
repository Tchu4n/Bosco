// Sem console extra no Windows em release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(e) = bosco_app::rodar() {
        eprintln!("o Bosco não abriu: {e}");
        std::process::exit(1);
    }
}
