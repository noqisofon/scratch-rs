use bpaf::Bpaf;
use rand::{Rng, distr::Alphanumeric, rng};
use std::env;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[cfg(target_os = "windows")]
const DEFAULT_EDITOR: &str = "edit";

#[cfg(not(target_os = "windows"))]
const DEFAULT_EDITOR: &str = "vim";

#[cfg(target_os = "windows")]
const DEFAULT_VISUAL: &str = "notepad";

#[cfg(not(target_os = "windows"))]
const DEFAULT_VISUAL: &str = "gvim";

#[allow(dead_code)]
#[derive(Bpaf, Clone, Debug)]
#[bpaf(options, version)]
struct Options {
    #[bpaf(short('b'), long, fallback(10))]
    bytes: usize,
    #[bpaf(short('C'), long, fallback(PathBuf::from(".")))]
    current: PathBuf,
    #[bpaf(short('e'), long, fallback(".txt".to_string()))]
    extension: String,
    #[bpaf(long, fallback(false))]
    visual: bool,
}

fn generate_secure_random_string(length: usize) -> String {
    rng()
        .sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

fn main() {
    let opts = options().run();

    let random_file_leafname = generate_secure_random_string(opts.bytes);

    let mut scratch_file_path = if opts.current == PathBuf::from(".") {
        env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    } else {
        opts.current
    };
    scratch_file_path.push(random_file_leafname);
    scratch_file_path.set_extension(opts.extension.trim_start_matches('.'));

    println!("Created: {:?}", scratch_file_path);

    // エディタを決定する
    let (env_key, default_command) = if opts.visual {
        ("VISUAL", DEFAULT_VISUAL)
    } else {
        ("EDITOR", DEFAULT_EDITOR)
    };

    let editor = env::var_os(env_key).unwrap_or_else(|| default_command.into());

    // 実行
    let mut child = if opts.visual {
        Command::new(&editor)
            .arg(&scratch_file_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|err| {
                eprintln!("Error: Failed to launch editor {:?}: {}", editor, err);
                std::process::exit(1);
            })
    } else {
        Command::new(&editor)
            .arg(&scratch_file_path)
            .spawn()
            .unwrap_or_else(|err| {
                eprintln!("Error: Failed to launch editor {:?}: {}", editor, err);
                std::process::exit(1);
            })
    };

    if !opts.visual {
        let status = child.wait().unwrap_or_else(|err| {
            eprintln!("Error: Failed to wait for editor: {}", err);
            std::process::exit(1);
        });

        if !status.success() {
            eprintln!("Editor exited with non-zero status.");
        }
    }
}
