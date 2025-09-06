// use bpaf::{short, Bpaf, Parser};
use rand::{distr::Alphanumeric, rng, Rng};
use std::env;
use std::path::PathBuf;
use std::process::Command;

// #[derive(Bpaf, Clone, Debug)]
// #[bpaf(options, version)]
// #[allow(dead_code)]
// struct Opts {
//     current: PathBuf,
// }

fn generate_secure_random_string(length: usize) -> String {
    rng()
        .sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

fn main() {
    let current_dir_path = env::current_dir().unwrap();
    let random_file_leafname = generate_secure_random_string(10);

    let mut scratch_file_path = PathBuf::new();
    scratch_file_path.push(current_dir_path);
    scratch_file_path.push(random_file_leafname);
    scratch_file_path.set_extension("txt");

    let command = match env::var_os("EDITOR") {
        Some(val) => val,
        None => "vim".into()
    };

    println!("{:?}", scratch_file_path);

    let mut child = Command::new(command)
        .arg(scratch_file_path)
        .spawn()
        .expect("failed to execute child");

    let exit_code = child.wait().expect("failed to wait on child");

    assert!(exit_code.success());
}
