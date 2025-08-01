use std::env;
use std::process;
use minigrep::{Config, exec};

fn main() {
    //reading argrs from the cli
    let args  :Vec<String>= env::args().collect();

    let build_config = Config::build(&args);

    match  build_config {
        Ok(config)=> {
           if let Err(e) =  exec(config){
                println!("Application error {}" , e);
                process::exit(1)
           };
        },  
        Err(message)=> { 
            print!("Error:  {}", message); 
            process::exit(1);
    }
    }
}


 