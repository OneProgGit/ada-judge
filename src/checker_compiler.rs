use std::{
    env,
    path::{Path, PathBuf},
    process::Stdio,
};

use aj_models::{
    errors::{AdaJudgeError, InvalidProblem},
    testing::Language,
};
use tokio::process::Command;
use tools::host::ToHostExt;

#[allow(clippy::too_many_lines)]
pub async fn compile_checker(
    problem_path: &Path,
    checker_path: &Path,
    checker_lang: &Language,
) -> Result<(), AdaJudgeError> {
    let sandbox_image = env::var("SANDBOX_IMAGE").map_err(|_| AdaJudgeError::Internal)?;

    let compile_cmd = match checker_lang {
        Language::C => "clang",
        Language::Cpp => "clang++",
        Language::Go => "go",
        Language::Rust => "rustc",
        Language::Python => "pyinstaller",
        Language::FreePascal => "fpc",
        Language::Unknown => return Err(AdaJudgeError::BadRequest),
    };
    let checker_source_path = PathBuf::from("env")
        .join(checker_path)
        .to_string_lossy()
        .to_string();
    let checker_path = PathBuf::from("env")
        .join("checker")
        .to_string_lossy()
        .to_string();

    let compilation_result = Command::new("docker")
        .args([
            "run",
            "--rm",
            "--init",
            "--network",
            "none",
            "--cpus",
            "0.5",
            "--pids-limit",
            "128",
            "--cap-drop",
            "ALL",
            "-i",
            "--security-opt",
            "no-new-privileges",
            "-v",
            &format!(
                "{}:/sandbox/env",
                problem_path
                    .to_host()
                    .map_err(|_| AdaJudgeError::Internal)?
                    .display()
            ),
            "-w",
            "/sandbox",
            &sandbox_image,
        ])
        .args(match checker_lang {
            Language::C | Language::Cpp => vec![
                compile_cmd,
                "-O2",
                "-pipe",
                "-flto",
                "-s",
                &checker_source_path,
                "-o",
                &checker_path,
            ],
            Language::Go => vec![
                compile_cmd,
                "build",
                "-o",
                &checker_path,
                &checker_source_path,
            ],
            Language::Rust => vec![
                compile_cmd,
                &checker_source_path,
                "-O",
                "-C",
                "lto",
                "-o",
                &checker_path,
            ],
            Language::Python => vec![
                compile_cmd,
                "--onefile",
                "-n",
                "run",
                "--distpath",
                "/sandbox/env",
                "--workpath",
                "/sandbox/build",
                "--specpath",
                "/sandbox/build",
                &checker_source_path,
            ],
            Language::FreePascal => vec![compile_cmd, "-O2", &checker_source_path],
            Language::Unknown => unreachable!(),
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|error| {
            tracing::error!(%error, "failed to run checker compilation sandbox");
            AdaJudgeError::InvalidProblem(InvalidProblem::CheckerCompilationError {
                error: String::new(),
            })
        })?;

    match compilation_result.status.code() {
        Some(0) => Ok(()),
        code => {
            let compilation_log = format!(
                "{}{}",
                String::from_utf8_lossy(&compilation_result.stdout),
                String::from_utf8_lossy(&compilation_result.stderr)
            );
            tracing::warn!(
                ?code,
                stderr = %compilation_log,
                "checker compilation failed"
            );
            Err(AdaJudgeError::InvalidProblem(
                InvalidProblem::CheckerCompilationError {
                    error: compilation_log,
                },
            ))
        }
    }
}
