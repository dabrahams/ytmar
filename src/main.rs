use home::home_dir;
use native_messaging::host::get_message;
use std::{fs::{File, OpenOptions}, path::Path};
use serde_json;
use tokio;

// Returns the user's home directory as a `String`.
fn get_home() -> String {
    let home: String = home_dir()
        .expect("Unable to find home directory")
        .into_os_string()
        .into_string()
        .unwrap();
    return home;
}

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
    let json: Manifest = Manifest {  
        path: String::from(get_home() + "/ytmarServer/bin/ytmarServer"), // not final
        name: String::from("ytmarServer"),
        description: String::from("Server for Youtube Music AutoRipper"),
        allowed_extensions: [String::from("@ytmarClient")],
        r#type: String::from("stdio"),
    };
    let json_path_to_be: String = get_home() + "/.mozilla/native-messaging-hosts/ytmarServer.json";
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

async fn receive_url() -> std::io::Result<String> {
    let msg = get_message().await?;
    eprintln!("ok");
    Ok(msg)
}

#[tokio::main]
async fn main() {
    make_manifest();
    let url = receive_url().await.unwrap();
    //can't log this because native messaging captures stdout and thinks the url is nearly 300GB for some reason
}