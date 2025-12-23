use home::home_dir;
use native_messaging::host::get_message;
use serde_json;
use std::io::Write;
use std::process::Command;
use std::{
    fs::{self, File, OpenOptions},
    path::Path,
};
use tokio;

/// Returns the user's home directory.
fn get_home() -> String {
    let home: String = home_dir()
        .expect("Unable to find home directory")
        .into_os_string()
        .into_string()
        .unwrap();
    return home;
}

/// A Firefox native messaging API [Manifest](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_manifests).
#[derive(serde::Serialize)]
struct NativeManifest {
    
    /// The name of the executable to which we connect.
    name: String,

    /// Descriptive text that may be shown to a user.
    description: String,

    /// The path to the executable to which we connect.
    /// 
    /// The required relationship to `name` is not well documented.
    path: String,

    //`type` is already a keyword, hence the `r#`.
    /// Connection method; always `"stdio"`.
    r#type: String,

    /// The browser extensions allowed to communicate with the executable.
    allowed_extensions: [String; 1],

}

/// Returns the result of applying body to `p` (as a `Path`) if there's no file
/// or directory there, and `None` otherwise.
fn if_path_does_not_exist<R>(p: String, body: fn(&Path)->R) -> Option<R> {
    let p_ = Path::new(&p);
    if !p_.exists() {
        Some(body(&p_))
    }
    else { None }
}

// Prepares the filesystem for .
fn demand_requisite_files() {
    
    let manifest = NativeManifest {
        // FIXME: shouldn't assume we know where this executable will land.
        path: get_home() + "/ytmarServer/bin/ytmarServer",
        name: "ytmarServer".to_string(),
        description: "Server for Youtube Music AutoRipper".to_string(),
        allowed_extensions: ["@ytmarClient".to_string()],
        r#type: "stdio".to_string(),
    };

    // FIXME: all errors are unhandled.
    if let Some(f) = if_path_does_not_exist(get_home() + "/.mozilla/native-messaging-hosts/ytmarServer.json", |p| {
        let _ = File::create(&p);
        OpenOptions::new().write(true).open(p).unwrap()
    }) {
        serde_json::to_writer_pretty(&f, &manifest);
    }
/*
    let json_path_to_be: String = get_home() + "/.mozilla/native-messaging-hosts/ytmarServer.json";
    let json_path: &Path = Path::new(&json_path_to_be);
    if !json_path.exists() {
        let _ = File::create(&json_path);
        let json_writer: File = OpenOptions::new().write(true).open(json_path).unwrap();
        let _ = serde_json::to_writer_pretty(&json_writer, &manifest);
    }
   */  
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
    eprintln!("****{msg}****");
    Ok(msg)
}

// Returns the given `String` minus surrounding double quotes and anything after an ampersand as a `&str`.
fn trim_url(url: &String) -> &str {
    let r: Vec<&str> = url.trim_start_matches('"').split_terminator('&').collect();
    return r[0];
}

#[tokio::main]
async fn main() {
    demand_requisite_files();

    let single_binding: String = get_home() + "/.config/ytmar/latestURL";
    let single_url_path: &Path = Path::new(&single_binding);
    let bulk_binding: String = get_home() + "/.config/ytmar/URLHistory";
    let bulk_path: &Path = Path::new(&bulk_binding);
    let url_binding = receive_url().await.unwrap();
    let url = trim_url(&url_binding);
    let latest_url: String = fs::read_to_string(single_url_path).unwrap();
    let url_history: String = fs::read_to_string(bulk_path).unwrap();
    eprintln!("!!!!!!!!!!!");
    let mut write_location: File = OpenOptions::new().append(true).open(&bulk_path).unwrap();
    eprintln!("XXXXXXXXX");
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
