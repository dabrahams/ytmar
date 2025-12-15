use home::home_dir;
use native_messaging::host::get_message;
use std::{fs::{File, OpenOptions}, path::Path};
use serde_json;
use serde::{Serialize, Deserialize};
//use std::path::Path;
use tokio;
#[derive(Deserialize)]
struct In { ping: String }

#[derive(Serialize)]
struct Out { pong: String }

#[derive(serde::Serialize)]
struct Manifest {
    name: String,
    description: String,
    path: String,
    //`type` is already a keyword, hence the `r#`.
    r#type: String,
    allowed_extensions: [String; 1],
}
fn make_manifest() {
    let home: String = home_dir()
        .expect("Unable to find home directory")
        .into_os_string()
        .into_string()
        .unwrap();
    let json: Manifest = Manifest {  
        path: String::from(home.clone() + "/ytmarServer/bin/ytmarServer"), // not final
        name: String::from("ytmarServer"),
        description: String::from("Server for Youtube Music AutoRipper"),
        allowed_extensions: [String::from("@ytmarClient")],
        r#type: String::from("stdio"),
    };
    let json_path_to_be: String = home + "/.mozilla/native-messaging-hosts/ytmarServer.json";
    let json_path: &Path = Path::new(&json_path_to_be);
    if !json_path.exists(){
        let _ = File::create(&json_path);
        let json_writer: File = OpenOptions::new()
            .write(true)
            .open(json_path)
            .unwrap();
        let _ = serde_json::to_writer_pretty(&json_writer, &json);
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    make_manifest();
    let msg = get_message().await?;
    eprintln!("got: {msg}");
    Ok(())
}
