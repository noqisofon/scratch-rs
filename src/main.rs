use bpaf::Bpaf;
use rand::{Rng, distr::Alphanumeric, rng};
use std::env;
use std::path::PathBuf;
use std::process::Command;

#[allow(dead_code)]
#[derive(Bpaf, Clone, Debug)]
#[bpaf(options, version)]
struct Options {
    #[bpaf(short('b'), long, fallback(10))]
    bytes: i32,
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
    println!("{:#?}", opts);

    let current_dir_path = if opts.current == PathBuf::from(".") {
        env::current_dir().unwrap()
    } else {
        opts.current
    };

    let random_file_leafname = generate_secure_random_string(opts.bytes as usize);

    let mut scratch_file_path = PathBuf::new();
    scratch_file_path.push(current_dir_path);
    scratch_file_path.push(random_file_leafname);

    let extension = if opts.extension.starts_with(".") {
        opts.extension.replace(".", "")
    } else {
        opts.extension
    };
    scratch_file_path.set_extension(extension);

    println!("{:?}", scratch_file_path);

    if opts.visual {
        let command = match env::var_os("VISUAL") {
            Some(val) => val,
            None => "vim".into(),
        };

        Command::new(command)
            .arg(scratch_file_path)
            .spawn()
            .expect("failed to execute child");
    } else {
        let command = match env::var_os("EDITOR") {
            Some(val) => val,
            None => "vim".into(),
        };
        let mut child = Command::new(command)
            .arg(scratch_file_path)
            .spawn()
            .expect("failed to execute child");

        let exit_code = child.wait().expect("failed to wait on child");
        assert!(exit_code.success());
    }
}
