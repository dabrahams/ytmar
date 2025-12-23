use home::home_dir;
use native_messaging::host::get_message;
use serde_json;
use std::io::Write;
use std::process::{Command, exit};
use std::{
    fs::{self, File, OpenOptions},
    path::Path,
};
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

// Creates native manifest file and URL cache/history files, as well as the
// directories they go in, if they do not already exist.
fn make_requisite_files() {
    // Manifest JSON setup.
    let json: Manifest = Manifest {
        path: String::from(get_home() + "/ytmarServer/bin/ytmarServer"), // not final
        name: String::from("ytmarServer"),
        description: String::from("Server for Youtube Music AutoRipper"),
        allowed_extensions: [String::from("@ytmarClient")],
        r#type: String::from("stdio"),
    };
    let json_path_to_be: String = get_home() + "/.mozilla/native-messaging-hosts/ytmarServer.json";
    let json_path: &Path = Path::new(&json_path_to_be);
    if !json_path.exists() {
        let _ = File::create(&json_path);
        let json_writer: File = OpenOptions::new().write(true).open(json_path).unwrap();
        let _ = serde_json::to_writer_pretty(&json_writer, &json);
    }

    // ensure config dir exists.
    let config_dir_string: String = get_home() + "/.config/ytmar";
    let config_dir_path: &Path = Path::new(&config_dir_string);
    if !config_dir_path.exists() {
        let _ = fs::create_dir(config_dir_path);
    }

    // ensure single url storage exists.
    let single_binding: String = config_dir_string.clone() + "/latestURL";
    let single_url_path: &Path = Path::new(&single_binding);
    if !single_url_path.exists() {
        let _ = File::create(single_url_path);
    }

    // ensure bulk url storage exists
    let bulk_binding: String = config_dir_string.clone() + "/URLHistory";
    let bulk_url_path: &Path = Path::new(&bulk_binding);
    if !bulk_url_path.exists() {
        let _ = File::create(bulk_url_path);
    }
}

async fn receive_url() -> std::io::Result<String> {
    let msg = get_message().await?;
    eprintln!("ok");
    Ok(msg)
}

// Returns the given `String` minus surrounding double quotes and anything after an ampersand as a `&str`.
fn trim_url(url: &String) -> &str {
    let r: Vec<&str> = url.trim_start_matches('"').split_terminator('&').collect();
    return r[0];
}

#[tokio::main]
async fn main() {
    let single_binding: String = get_home() + "/.config/ytmar/latestURL";
    let single_url_path: &Path = Path::new(&single_binding);
    let bulk_binding: String = get_home() + "/.config/ytmar/URLHistory";
    let bulk_path: &Path = Path::new(&bulk_binding);
    make_requisite_files();
    let url_binding = receive_url().await.unwrap();
    let url = trim_url(&url_binding);
    //can't log  to stdout because native messaging captures it and thinks the url is nearly 300GB for some reason
    let latest_url: String = fs::read_to_string(single_url_path).unwrap();
    let url_history: String = fs::read_to_string(bulk_path).unwrap();
    let mut write_location: File = OpenOptions::new().append(true).open(&bulk_path).unwrap();

    // using this to avoid nested if, probably unnecessary at this scale.
    let mut is_latest: bool = true;
    if url != latest_url {
        let _ = fs::write(single_url_path, &url);
        is_latest = false;
    }
    if !is_latest && !url_history.contains(&url) {
        let download = Command::new("yt-dlp")
            .arg(&url)
            .arg("-t")
            .arg("mp3")
            .arg("--embed-metadata")
            .arg("-o")
            .arg(get_home() + "/Music/%(title)s - %(uploader)s.%(ext)s")
            .spawn();

        // avoids an inexplicable type error inside the  upcoming `match`.
        let mut should_write: bool = false;

        match download {
            // putting `Ok => writeln!(write_location, "{url}"),` here
            // causes aforementioned type error.
            Ok(_) => should_write = true,
            Err(e) => eprintln!("yt-dlp error: {e}"),
        }
        if should_write {
            let _ = writeln!(write_location, "{}", url);
        }
    }
}
