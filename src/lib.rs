use std::error::Error;
use std::fs;

pub struct Config {
    query : String,
    file_path : String
}

impl Config { 
    //return new configuration
    pub fn build(args : &[String])->Result<Config , &'static str>{
        
        if args.len() < 3 {
            return  Err("Not enough arguments");
            
        }
        let query = args[1].clone();
        let file_path = args[2].clone();

        return  Ok(Config { query: query, file_path: file_path });
    }
}

pub fn exec(config :Config)-> Result<(), Box<dyn Error>>{
    let content = fs::read_to_string(config.file_path).expect("Something went wrong");
    for line in search(&config.query, &content){
        print!("{}", line);
    }
    Ok(())
}

//this fn returns a borrowed value so we need to specify
//lifetime of the borrowed value that wether it is content or query
//in our case it is content so add a lifetime to content
pub fn search<'a>(query: &str,content : &'a str) ->  Vec<&'a str>{
    let mut results = Vec::new();

    for line in content.lines(){
        //contains is CASE SENSITIVE
        if line.contains(query){
            results.push(line);
        }
    }

    return results;
}
