use assert_cmd::Command;
use predicates::prelude::*;
use std::io::{Read, Write};
use std::net::TcpListener;

/// mock 服务器：单次请求返回指定 shell 脚本内容
fn mock_script(body: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let body = body.to_string();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 4096];
        let _ = stream.read(&mut buf);
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
    });
    format!("http://{addr}/miniconda")
}

/// 假安装器脚本：-p 前缀创建 bin/conda（模拟静默安装落地）
fn fake_installer() -> String {
    "#!/bin/bash\nprefix=\"\"\nargs=(\"$@\")\ni=0\nwhile [ $i -lt ${#args[@]} ]; do\n  if [ \"${args[$i]}\" = \"-p\" ]; then prefix=\"${args[$((i+1))]}\"; fi\n  i=$((i+1))\ndone\nmkdir -p \"$prefix/bin\"\ncat > \"$prefix/bin/conda\" <<'EOFBIN'\n#!/bin/sh\necho \"mock-conda $*\" >> \"$HOME/mock-conda.log\"\nif [ \"$1\" = \"init\" ]; then\n  case \"$SHELL\" in\n    */zsh) rc=\"$HOME/.zshrc\" ;;\n    *) rc=\"$HOME/.bashrc\" ;;\n  esac\n  printf '\\n# >>> conda initialize >>>\\n# managed by conda\\n# <<< conda initialize <<<\\n' >> \"$rc\"\n  exit 0\nfi\necho \"mock-conda $*\" >> \"$HOME/mock-conda.log\"\nexit 0\nEOFBIN\nchmod +x \"$prefix/bin/conda\"\necho mock-conda-installer-done\n".to_string()
}

#[test]
fn conda_install_non_tty_defaults_miniconda_and_injects() {
    let base = mock_script(&fake_installer());
    let home = tempfile::tempdir().unwrap();
    let root = home.path().join("devkit");
    Command::cargo_bin("cli")
        .unwrap()
        .env("HOME", home.path())
        .env("DEVKIT_ROOT", &root)
        .env("SHELL", "/bin/zsh")
        .env("NO_PROXY", "127.0.0.1")
        .env("DEVKIT_CONDA_BASE_URL", &base)
        .args(["install", "conda"])
        .assert()
        .success()
        .stdout(predicate::str::contains("mock-conda-installer-done"))
        .stdout(predicate::str::contains("安装完成"));
    let rc = std::fs::read_to_string(home.path().join(".zshrc")).unwrap();
    // conda init 块（模拟 installer 自带 conda 管理的块）
    assert!(rc.contains("conda initialize"));
    // cli 统一块注入 CONDA_HOME 与 PATH
    assert!(rc.contains(&format!(
        "export CONDA_HOME=\"{}\"",
        root.join("conda").display()
    )));
    assert!(rc.contains(&format!(
        "export PATH=\"{}/bin:$PATH\"",
        root.join("conda/miniconda").display()
    )));
    // 注册到 config.json，cli list 可显示
    let config: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("config.json")).unwrap()).unwrap();
    assert_eq!(config["installed"]["conda"][0], "miniconda");
    assert_eq!(config["active"]["conda"], "miniconda");
    // current/conda 链接就位
    let link = std::fs::read_link(root.join("current/conda")).unwrap();
    assert_eq!(link, std::path::Path::new("../conda/miniconda"));
    // ToS 与 auto_activate_base 已执行；conda init 使用位置参数（conda 26 无 -b）
    let log = std::fs::read_to_string(home.path().join("mock-conda.log")).unwrap();
    assert!(log.contains("init zsh"));
    assert!(!log.contains("init -b"));
    assert!(log.contains("config --set auto_activate_base false"));
    assert!(log
        .contains("tos accept --override-channels --channel https://repo.anaconda.com/pkgs/main"));
    assert!(
        log.contains("tos accept --override-channels --channel https://repo.anaconda.com/pkgs/r")
    );
}

#[test]
fn conda_install_detects_existing_installation() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path().join("devkit");
    // 完整安装标志：conda 二进制已就位
    std::fs::create_dir_all(root.join("conda/miniconda/bin")).unwrap();
    std::fs::write(root.join("conda/miniconda/bin/conda"), "").unwrap();
    Command::cargo_bin("cli")
        .unwrap()
        .env("HOME", home.path())
        .env("DEVKIT_ROOT", &root)
        .env("SHELL", "/bin/zsh")
        .args(["install", "conda"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("已安装"));
}

#[test]
fn conda_install_warns_and_continues_on_residual() {
    // 上次安装失败留下的残留（有目录但 conda 二进制未就位）
    let base = mock_script(&fake_installer());
    let home = tempfile::tempdir().unwrap();
    let root = home.path().join("devkit");
    std::fs::create_dir_all(root.join("conda/miniconda")).unwrap();
    Command::cargo_bin("cli")
        .unwrap()
        .env("HOME", home.path())
        .env("DEVKIT_ROOT", &root)
        .env("SHELL", "/bin/zsh")
        .env("NO_PROXY", "127.0.0.1")
        .env("DEVKIT_CONDA_BASE_URL", &base)
        .args(["install", "conda"])
        .assert()
        .success()
        .stdout(predicate::str::contains("未完成的安装残留"))
        .stdout(predicate::str::contains("mock-conda-installer-done"))
        .stdout(predicate::str::contains("安装完成"));
}

#[test]
fn conda_install_failure_hints_cleanup() {
    // 安装器执行失败：错误信息应包含退出码与清理指引
    let base = mock_script("#!/bin/bash\necho mock-conda-fail\nexit 1\n");
    let home = tempfile::tempdir().unwrap();
    let root = home.path().join("devkit");
    Command::cargo_bin("cli")
        .unwrap()
        .env("HOME", home.path())
        .env("DEVKIT_ROOT", &root)
        .env("SHELL", "/bin/zsh")
        .env("NO_PROXY", "127.0.0.1")
        .env("DEVKIT_CONDA_BASE_URL", &base)
        .args(["install", "conda"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("退出码 1"))
        .stderr(predicate::str::contains("rm -rf"));
}

#[test]
fn conda_install_reports_missing_binary_after_success() {
    // 安装器"成功"退出但未落地 conda 二进制：应报错并给出清理指引
    let base = mock_script("#!/bin/bash\necho mock-conda-no-bin\n");
    let home = tempfile::tempdir().unwrap();
    let root = home.path().join("devkit");
    Command::cargo_bin("cli")
        .unwrap()
        .env("HOME", home.path())
        .env("DEVKIT_ROOT", &root)
        .env("SHELL", "/bin/zsh")
        .env("NO_PROXY", "127.0.0.1")
        .env("DEVKIT_CONDA_BASE_URL", &base)
        .args(["install", "conda"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("未找到 conda"))
        .stderr(predicate::str::contains("rm -rf"));
}
