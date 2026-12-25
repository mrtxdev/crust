pub fn print_logo() {
    println!(
        r#"
   ______ ____   __  __ _____ _______
  / ____// __ \ / / / // ___//_  __/
 / /    / /_/ // / / / \__ \  / /   
/ /___ / _, _// /_/ / ___/ / / /    
\____//_/ |_| \____/ /____/ /_/     
        [ .cst block engine ]
"#
    );
}

pub fn print_help() {
    print_logo();
    println!("Uso:");
    println!("  crust pack <arquivo> <saida.cst>          Empacota/salva um arquivo em .cst");
    println!("  crust archive <arquivo> <saida.cst>       Apelido para empacotar em .cst");
    println!("  crust -u <entrada.cst> [destino]          Descompacta/extrai um arquivo .cst");
    println!("  crust unpack <entrada.cst> [destino]      Apelido para extrair um .cst");
    println!("  crust -h | --help                         Mostra esta ajuda");
}