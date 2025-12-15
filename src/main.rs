use home::home_dir;
use native_messaging::host::get_message;
use std::{fs::{File, OpenOptions}, path::Path};
use serde_json;
//use serde::Serialize;
//use std::path::Path;
use tokio;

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
        path: String::from(home.clone() + "/ytmar-server/bin/ytmar-server"), // not final
        name: String::from("ytmar-server"),
        description: String::from("Server for Youtube Music AutoRipper"),
        allowed_extensions: [String::from("ytmar-server")],
        r#type: String::from("stdio"),
    };
    let json_path_to_be: String = home + "/ytmar-server/bin/ytmar-server.json";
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
async fn main() {
    make_manifest();
    let url: String = get_message().await.unwrap();
    println!("{:?}", url);
}
