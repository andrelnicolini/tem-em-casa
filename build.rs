fn main() {
    let mut config = slint_build::CompilerConfiguration::new();
    // Os testes de tela procuram os botões pelo texto e precisam desta informação.
    if std::env::var("PROFILE").is_ok_and(|p| p == "debug") {
        config = config.with_debug_info(true);
    }
    slint_build::compile_with_config("ui/app.slint", config).unwrap();
}
