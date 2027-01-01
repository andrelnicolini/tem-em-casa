#![windows_subsystem = "windows"]

use std::path::PathBuf;

fn pasta_dos_dados() -> Option<PathBuf> {
    let var = |nome| std::env::var_os(nome).map(PathBuf::from);
    var("TEM_EM_CASA_DADOS")
        .or_else(|| var("APPDATA").map(|p| p.join("Tem em Casa")))
        .or_else(|| var("HOME").map(|p| p.join(".local/share/tem-em-casa")))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pasta = pasta_dos_dados().ok_or("não encontrei a pasta de dados do usuário")?;
    std::fs::create_dir_all(&pasta)?;
    // Duas janelas abertas gravariam uma por cima da outra: a segunda nem abre.
    let trava = std::fs::File::create(pasta.join("aberto"))?;
    if trava.try_lock().is_err() {
        return Ok(());
    }
    slint::ComponentHandle::run(&tem_em_casa::montar(&pasta)?)?;
    Ok(())
}
