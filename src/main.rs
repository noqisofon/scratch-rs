use bpaf::Bpaf;
use rand::{Rng, distr::Alphanumeric, rng};
use std::env;
use std::fs::File;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};

#[cfg(target_os = "windows")]
const DEFAULT_SCRATCH_TUI_EDITOR: &str = "edit";

#[cfg(not(target_os = "windows"))]
const DEFAULT_SCRATCH_TUI_EDITOR: &str = "vim";

#[cfg(target_os = "windows")]
const DEFAULT_SCRATCH_GUI_EDITOR: &str = "notepad";

#[cfg(not(target_os = "windows"))]
const DEFAULT_SCRATCH_GUI_EDITOR: &str = "gvim";

/// 名前が衝突した時に作り直す最大回数。
const MAX_ATTEMPTS: usize = 16;

#[derive(Bpaf)]
#[bpaf(options, version)]
struct Options {
    /// ファイル名のランダム部分の文字数 (1 以上)
    #[bpaf(
        short('l'),
        long("length"),
        argument("N"),
        guard(is_positive, "length must be at least 1"),
        fallback(10)
    )]
    length: usize,

    /// ファイルを作るディレクトリ
    #[bpaf(short('C'), long, argument("DIR"), fallback(PathBuf::from(".")))]
    current: PathBuf,

    /// ファイルの拡張子 (先頭の `.` はあってもなくてもよい。空文字なら拡張子なし)
    #[bpaf(
        short('e'),
        long,
        argument("EXT"),
        fallback(".md".to_string())
    )]
    extension: String,

    /// GUI エディタで開き、終了を待たない
    #[bpaf(long)]
    gui: bool,
}

fn is_positive(n: &usize) -> bool {
    *n > 0
}

fn random_leafname(length: usize) -> String {
    rng()
        .sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

/// `dir` の中にランダムな名前で空ファイルを実際に作り、そのパスを返す。
/// `create_new()` は既存ファイルがあると失敗するので、衝突したら名前を作り直す。
fn create_scratch_file(dir: &Path, length: usize, extension: &str) -> io::Result<PathBuf> {
    let extension = extension.trim_start_matches('.');

    for _ in 0..MAX_ATTEMPTS {
        let mut name = random_leafname(length);
        if !extension.is_empty() {
            name.push('.');
            name.push_str(extension);
        }

        let path = dir.join(name);
        match File::create_new(&path) {
            Ok(_) => return Ok(path),
            Err(err) if err.kind() == ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }

    Err(io::Error::new(
        ErrorKind::AlreadyExists,
        format!(
            "could not find an unused name after {MAX_ATTEMPTS} attempts (try larger --length)"
        ),
    ))
}

/// 環境変数 (なければデフォルト)からエディタのコマンドと引数を組み立てる。
/// `SCRATCH_TUI_EDITOR="code -w"` のように引数付きで指定されていても動くよう、シェル風に分割する。
fn editor_command(
    env_keys: &[&str],
    default_command: &str,
) -> Result<(String, Vec<String>), String> {
    let (source, raw) = env_keys
        .iter()
        .find_map(|env_key| {
            env::var(env_key)
                .ok()
                .filter(|value| !value.trim().is_empty())
                .map(|value| (format!("${env_key}"), value))
        })
        .unwrap_or_else(|| ("default editor".to_string(), default_command.to_string()));

    // Windows では `C:\Program Files\...\editor.exe` のような値を
    // シェル風に分割するとバックスラッシュが消えるので実在するパスならそのまま使う。
    if cfg!(target_os = "windows") && Path::new(&raw).is_file() {
        return Ok((raw, Vec::new()));
    }

    let mut words = shell_words::split(&raw)
        .map_err(|err| format!("cannot parse {source} ({raw:?}): {err}"))?;
    if words.is_empty() {
        return Err(format!("{source} is empty"));
    }
    let program = words.remove(0);
    Ok((program, words))
}

fn fail(message: impl std::fmt::Display) -> ! {
    eprintln!("Error: {message}");
    process::exit(1);
}

fn main() {
    let opts = options().run();

    // エディタを決定する
    let (env_keys, default_command): (&[&str], &str) = if opts.gui {
        (
            &["SCRATCH_GUI_EDITOR", "VISUAL"],
            DEFAULT_SCRATCH_GUI_EDITOR,
        )
    } else {
        (
            &["SCRATCH_TUI_EDITOR", "EDITOR"],
            DEFAULT_SCRATCH_TUI_EDITOR,
        )
    };
    let (program, args) = editor_command(env_keys, default_command).unwrap_or_else(|err| fail(err));

    // ファイルを作成する
    let dir = std::path::absolute(&opts.current).unwrap_or_else(|err| {
        fail(format_args!(
            "invalid directory {}: {err}",
            opts.current.display()
        ))
    });

    let scratch_file_path =
        create_scratch_file(&dir, opts.length, &opts.extension).unwrap_or_else(|err| {
            fail(format_args!(
                "failed to create scratch file in {}: {err}",
                dir.display()
            ))
        });

    println!("Created: {}", scratch_file_path.display());

    let mut command = Command::new(&program);
    command.args(&args).arg(&scratch_file_path);
    let launch_error = |err: io::Error| -> ! {
        // 開けなかった空ファイルは残さない
        let _ = std::fs::remove_file(&scratch_file_path);
        fail(format_args!("failed to launch editor {program:?}: {err}"));
    };

    // 実行
    if opts.gui {
        // GUI エディタは切り離して起動し、終了を待たずに抜ける
        if let Err(err) = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            launch_error(err);
        }
        return;
    }

    // 端末エディタは起動して終了まで待つ
    let status = command.status().unwrap_or_else(|err| launch_error(err));

    if !status.success() {
        eprintln!("Editor exited with {status}");
        // シグナルで落ちた場合などは終了コードが取れないので 1 にする
        process::exit(status.code().unwrap_or(1));
    }
}
