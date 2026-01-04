use error_chain::error_chain;
use std::io::Read;

error_chain! {
    foreign_links{
        HttpRequest(reqwest::Error);
        Io(std::io::Error);
    }
}

fn main()-> Result<()>{
    let mut res = reqwest::blocking::get("http://httpbin.org/get").chain_err(|| "Failed to make request")?;
    let mut body = String::new();
    res.read_to_string(&mut body)?;
    println!("Status: {}",res.status());
    println!("{}",body);
    Ok(())
}